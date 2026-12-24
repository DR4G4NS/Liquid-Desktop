//! A durable browser offer is independent of queue admission. Only Start may grant
//! an immutable Add key. Lookup through requests also survives a lost Add reply.
use super::*;
use liquid_protocol::browser_capture::{
    CaptureAction, CaptureIdentity, CaptureOffer, CapturePhase, MAX_CAPTURE_TICKETS, invalid,
    valid_filename,
};
use sha2::Digest;

const PREPARED: i64 = 0;
const STARTING: i64 = 1;
const RELEASING: i64 = 2;
const RELEASED: i64 = 3;

pub(crate) enum Change {
    Client(CaptureIdentity, CaptureAction),
    Settle(CaptureIdentity),
}

pub(crate) struct Ticket {
    pub phase: CapturePhase,
    pub key: Option<Uuid>,
    pub offer: Option<CaptureOffer>,
    pub job: Option<Uuid>,
}

fn empty(phase: CapturePhase) -> Ticket {
    Ticket {
        phase,
        key: None,
        offer: None,
        job: None,
    }
}

fn conflict() -> Problem {
    Problem::new(
        "capture_conflict",
        "La identidad ya pertenece a otra oferta",
        "Conserva la descarga original y revisa su captura",
    )
}

pub(super) fn create(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    tx.execute_batch("CREATE TABLE browser_captures(
        capture_id TEXT PRIMARY KEY NOT NULL CHECK(length(capture_id)=36),
        binding_id TEXT NOT NULL CHECK(length(binding_id)=36),
        browser_instance TEXT NOT NULL CHECK(length(browser_instance)=36),
        download_id INTEGER NOT NULL CHECK(download_id BETWEEN 0 AND 9007199254740991),
        phase INTEGER NOT NULL CHECK(phase BETWEEN 0 AND 3),
        request_key TEXT UNIQUE NOT NULL CHECK(length(request_key)=36),
        fingerprint TEXT NOT NULL CHECK(length(fingerprint) IN(0,64)),
        offer TEXT CHECK(length(CAST(offer AS BLOB))<=16384),
        CHECK ((phase=3 AND offer IS NULL) OR (phase<>3 AND offer IS NOT NULL AND length(fingerprint)=64)),
        UNIQUE(binding_id,browser_instance,download_id))").map_err(|_| store_error())
}

pub(super) fn upgrade(tx: &rusqlite::Transaction<'_>) -> Result<(), Problem> {
    create(tx)?;
    usage::install_capture_triggers(tx)
}

impl Store {
    pub(crate) async fn browser_capture(&self, change: Change) -> Result<Ticket, Problem> {
        match self.call(Operation::Capture(Box::new(change))).await? {
            Output::Capture(ticket) => Ok(*ticket),
            _ => unreachable!(),
        }
    }
}

fn encode(offer: &CaptureOffer) -> Result<(String, String), Problem> {
    let url = url::Url::parse(&offer.url).map_err(|_| invalid())?;
    if offer.url.len() > 8192
        || offer
            .url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
        || !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !offer.directory.is_absolute()
        || offer
            .directory
            .to_str()
            .is_none_or(|s| s.len() > 4096 || s.chars().any(char::is_control))
        || !valid_filename(&offer.filename)
        || offer.size == 0
        || offer.size > liquid_protocol::browser_capture::MAX_BROWSER_NUMBER
        || offer.sha256.len() != 64
        || !offer
            .sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(invalid());
    }
    let record = serde_json::to_string(offer).map_err(|_| invalid())?;
    if record.len() > 16384 {
        return Err(invalid());
    }
    Ok((
        sha2::Sha256::digest(record.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        record,
    ))
}

struct Row {
    binding: String,
    instance: String,
    number: i64,
    phase: i64,
    key: String,
    fingerprint: String,
    record: Option<String>,
    job: Option<String>,
}

fn read(tx: &Connection, id: &CaptureIdentity) -> Result<Option<Row>, Problem> {
    let row = tx.query_row("SELECT c.binding_id,c.browser_instance,c.download_id,c.phase,c.request_key,c.fingerprint,c.offer,r.job_id
        FROM browser_captures c LEFT JOIN requests r ON c.request_key=r.key WHERE c.capture_id=?1",
        [id.capture_id.to_string()], |r| Ok(Row { binding:r.get(0)?, instance:r.get(1)?, number:r.get(2)?,phase:r.get(3)?,key:r.get(4)?,fingerprint:r.get(5)?,record:r.get(6)?,job:r.get(7)?})).optional().map_err(|_| store_error())?;
    if let Some(row) = &row
        && (row.binding != id.binding_id.to_string()
            || row.instance != id.browser_instance.to_string()
            || row.number != id.download_id as i64)
    {
        return Err(conflict());
    }
    Ok(row)
}

fn view(row: Row) -> Result<Ticket, Problem> {
    let phase = match row.phase {
        PREPARED => CapturePhase::Prepared,
        STARTING if row.job.is_some() => CapturePhase::Active,
        STARTING => CapturePhase::Starting,
        RELEASING => CapturePhase::Releasing,
        RELEASED => return Ok(empty(CapturePhase::Released)),
        _ => return Err(store_error()),
    };
    Ok(Ticket {
        phase,
        key: Some(Uuid::parse_str(&row.key).map_err(|_| store_error())?),
        offer: row
            .record
            .map(|text| serde_json::from_str(&text))
            .transpose()
            .map_err(|_| store_error())?,
        job: row
            .job
            .map(|s| Uuid::parse_str(&s))
            .transpose()
            .map_err(|_| store_error())?,
    })
}

// Closed downloads retain one high-water mark per browser installation and
// binding. Existing outstanding offers below that mark remain addressable.
// A delayed, previously unseen lower ID safely stays with the browser.
fn closed_or_conflicts(tx: &Connection, id: &CaptureIdentity) -> Result<bool, Problem> {
    let p = params![
        id.binding_id.to_string(),
        id.browser_instance.to_string(),
        id.download_id as i64
    ];
    if tx.query_row("SELECT EXISTS(SELECT 1 FROM browser_captures WHERE binding_id=?1 AND browser_instance=?2 AND download_id=?3 AND phase<>3)",p,|r|r.get::<_,bool>(0)).map_err(|_|store_error())? {
        return Err(conflict());
    }
    tx.query_row("SELECT EXISTS(SELECT 1 FROM browser_captures WHERE binding_id=?1 AND browser_instance=?2 AND download_id>=?3 AND phase=3)",p,|r|r.get(0)).map_err(|_|store_error())
}

fn insert(
    tx: &Connection,
    id: &CaptureIdentity,
    phase: i64,
    payload: Option<(String, String)>,
) -> Result<(), Problem> {
    let count: i64 = tx
        .query_row("SELECT COUNT(*) FROM browser_captures", [], |r| r.get(0))
        .map_err(|_| store_error())?;
    if count >= MAX_CAPTURE_TICKETS as i64 {
        return Err(Problem::new(
            "capture_capacity",
            "El perfil alcanzó el límite de ofertas de navegador",
            "Resuelve las capturas pendientes o continúa con el navegador",
        ));
    }
    let (fingerprint, offer) = payload.map_or((String::new(), None), |(f, o)| (f, Some(o)));
    tx.execute("INSERT INTO browser_captures(capture_id,binding_id,browser_instance,download_id,phase,request_key,fingerprint,offer) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![id.capture_id.to_string(),id.binding_id.to_string(),id.browser_instance.to_string(),id.download_id as i64,phase,Uuid::new_v4().to_string(),fingerprint,offer]).map_err(|_|store_error())?;
    Ok(())
}

fn settle(tx: &Connection, id: &CaptureIdentity) -> Result<(), Problem> {
    tx.execute(
        "UPDATE browser_captures SET phase=3,offer=NULL WHERE capture_id=?1 AND phase<>3",
        [id.capture_id.to_string()],
    )
    .map_err(|_| store_error())?;
    tx.execute("DELETE FROM browser_captures WHERE binding_id=?1 AND browser_instance=?2 AND phase=3 AND download_id < (SELECT MAX(download_id) FROM browser_captures WHERE binding_id=?1 AND browser_instance=?2 AND phase=3)",params![id.binding_id.to_string(), id.browser_instance.to_string()]).map_err(|_|store_error())?;
    Ok(())
}

pub(super) fn apply(connection: &mut Connection, change: Change) -> Result<Ticket, Problem> {
    let (id, action) = match change {
        Change::Client(id, action) => (id, Some(action)),
        Change::Settle(id) => (id, None),
    };
    if !id.valid() {
        return Err(invalid());
    }
    let payload = match &action {
        Some(CaptureAction::Offer { offer }) => Some(encode(offer)?),
        _ => None,
    };
    let tx = budget::BudgetTx::new(connection, budget::Scope::Ordinary)?;
    let row = read(&tx, &id)?;
    if let Some(row) = &row {
        if row.phase == RELEASED {
            return Ok(empty(CapturePhase::Released));
        }
        match &action {
            Some(CaptureAction::Offer { .. })
                if Some(&row.fingerprint) != payload.as_ref().map(|p| &p.0) =>
            {
                return Err(conflict());
            }
            Some(CaptureAction::Start {
                browser_paused: true,
            }) if row.phase == PREPARED => {
                tx.execute(
                    "UPDATE browser_captures SET phase=1 WHERE capture_id=?1",
                    [id.capture_id.to_string()],
                )
                .map_err(|_| store_error())?;
            }
            Some(CaptureAction::Start {
                browser_paused: false,
            }) => return Err(invalid()),
            Some(CaptureAction::Release) if row.job.is_none() => {
                settle(&tx, &id)?;
                tx.commit()?;
                return Ok(empty(CapturePhase::Released));
            }
            Some(CaptureAction::Release) if row.phase != RELEASING => {
                tx.execute(
                    "UPDATE browser_captures SET phase=2 WHERE capture_id=?1",
                    [id.capture_id.to_string()],
                )
                .map_err(|_| store_error())?;
            }
            None => {
                settle(&tx, &id)?;
                tx.commit()?;
                return Ok(empty(CapturePhase::Released));
            }
            _ => (),
        }
    } else if closed_or_conflicts(&tx, &id)? {
        return Ok(empty(CapturePhase::Released));
    } else {
        match action {
            Some(CaptureAction::Offer { .. }) => insert(&tx, &id, PREPARED, payload)?,
            Some(CaptureAction::Release) => {
                insert(&tx, &id, RELEASED, None)?;
                settle(&tx, &id)?;
                tx.commit()?;
                return Ok(empty(CapturePhase::Released));
            }
            _ => return Ok(empty(CapturePhase::Absent)),
        }
    }
    let result = view(read(&tx, &id)?.ok_or_else(store_error)?)?;
    tx.commit()?;
    Ok(result)
}
