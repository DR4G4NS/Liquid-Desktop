mod vault;
use super::{invalid, problem};
use liquid_protocol::{
    Problem, Uuid,
    providers::{ProviderAccount, SecretToken},
};
use rusqlite::{Connection, OptionalExtension, params};
use std::{collections::HashMap, path::PathBuf};

pub(super) struct Accounts {
    pub(super) db: Connection,
    vault: Option<vault::Key>,
    tokens: HashMap<Uuid, (Uuid, SecretToken)>,
}
#[derive(Clone)]
pub(super) struct Session {
    pub id: Uuid,
    pub revision: Uuid,
    pub token: SecretToken,
}
pub(super) fn storage(_: rusqlite::Error) -> Problem {
    problem(
        "provider_storage",
        "No se pudo consultar el almacén de cuentas",
        "Comprueba los permisos y el espacio del perfil",
    )
}
impl Accounts {
    pub fn open(dir: PathBuf) -> Result<Self, Problem> {
        let db = Connection::open(dir.join("provider-accounts.sqlite3")).map_err(storage)?;
        let version: i64 = db
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(storage)?;
        if version > 2 {
            return Err(problem(
                "provider_schema",
                "El catálogo de cuentas es de una versión posterior",
                "Abre el perfil con la versión correspondiente",
            ));
        }
        db.execute_batch("PRAGMA synchronous=FULL; BEGIN IMMEDIATE;
        CREATE TABLE IF NOT EXISTS accounts(id TEXT PRIMARY KEY, label TEXT NOT NULL, origin TEXT NOT NULL, UNIQUE(label,origin));
        CREATE TABLE IF NOT EXISTS waits(origin TEXT NOT NULL, account TEXT NOT NULL, until_s INTEGER NOT NULL, PRIMARY KEY(origin,account));
        CREATE TABLE IF NOT EXISTS plugins(id TEXT PRIMARY KEY, origin TEXT NOT NULL UNIQUE, signer TEXT NOT NULL, active BLOB NOT NULL, previous BLOB, high_version INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS plugin_health(id TEXT PRIMARY KEY,good BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS vault(id INTEGER PRIMARY KEY CHECK(id=1), salt BLOB NOT NULL CHECK(length(salt)=16), check_tag BLOB NOT NULL CHECK(length(check_tag)=28));
        CREATE TABLE IF NOT EXISTS credentials(account TEXT PRIMARY KEY,ciphertext BLOB NOT NULL CHECK(length(ciphertext) BETWEEN 28 AND 4124));
        PRAGMA user_version=2; COMMIT;").map_err(storage)?;
        Ok(Self {
            db,
            vault: None,
            tokens: HashMap::new(),
        })
    }
    pub fn list(&self) -> Result<Vec<ProviderAccount>, Problem> {
        let mut s = self
            .db
            .prepare("SELECT id,label,origin FROM accounts ORDER BY origin,label")
            .map_err(storage)?;
        let values = s
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?)))
            .map_err(storage)?;
        values
            .map(|row| {
                let (id, label, origin) = row.map_err(storage)?;
                Ok(ProviderAccount {
                    id: Uuid::parse_str(&id).map_err(|_| invalid())?,
                    label,
                    origin,
                })
            })
            .collect()
    }
    pub fn unlock_vault(&mut self, passphrase: SecretToken) -> Result<(), Problem> {
        let accounts = self.list()?;
        let tx = self.db.transaction().map_err(storage)?;
        let key = vault::Key::unlock(&tx, &passphrase)?;
        let mut restored = Vec::new();
        for account in accounts {
            if let Some(token) = key.token(&tx, account.id, &account.origin)? {
                restored.push((account.id, (Uuid::new_v4(), token)));
            }
        }
        tx.commit().map_err(storage)?;
        self.tokens.extend(restored);
        self.vault = Some(key);
        Ok(())
    }
    pub fn lock_vault(&mut self) {
        self.vault = None;
        self.tokens.clear();
    }
    pub fn authorize(
        &mut self,
        origin: String,
        label: String,
        token: SecretToken,
    ) -> Result<(), Problem> {
        if label.trim() != label
            || label.is_empty()
            || label.len() > 80
            || label.chars().any(char::is_control)
            || token.expose().is_empty()
            || token.expose().len() > 4096
            || !token.expose().bytes().all(|c| c.is_ascii_graphic())
        {
            return Err(invalid());
        }
        let accounts = self.list()?;
        let tx = self.db.transaction().map_err(storage)?;
        let id = match accounts
            .iter()
            .find(|a| a.label == label && a.origin == origin)
        {
            Some(a) => a.id,
            None if accounts.len() < 32 => {
                let id = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO accounts(id,label,origin)VALUES(?1,?2,?3)",
                    params![id.to_string(), label, origin],
                )
                .map_err(storage)?;
                id
            }
            None => {
                return Err(problem(
                    "provider_account_limit",
                    "Se alcanzó el límite de 32 cuentas",
                    "Retira una cuenta antes de añadir otra",
                ));
            }
        };
        if let Some(key) = &self.vault {
            key.save(&tx, id, &origin, &token)?;
        } else {
            tx.execute("DELETE FROM credentials WHERE account=?1", [id.to_string()])
                .map_err(storage)?;
        }
        tx.commit().map_err(storage)?;
        self.tokens.insert(id, (Uuid::new_v4(), token));
        Ok(())
    }
    pub fn forget(&mut self, id: Uuid) -> Result<(), Problem> {
        let tx = self.db.transaction().map_err(storage)?;
        tx.execute("DELETE FROM credentials WHERE account=?1", [id.to_string()])
            .map_err(storage)?;
        tx.execute("DELETE FROM accounts WHERE id=?1", [id.to_string()])
            .map_err(storage)?;
        tx.execute("DELETE FROM waits WHERE account=?1", [id.to_string()])
            .map_err(storage)?;
        tx.commit().map_err(storage)?;
        self.tokens.remove(&id);
        Ok(())
    }
    pub fn session(&self, id: Uuid, origin: &str) -> Result<Option<Session>, Problem> {
        let allowed = self
            .db
            .query_row(
                "SELECT origin FROM accounts WHERE id=?1",
                [id.to_string()],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(storage)?;
        if allowed.as_deref() != Some(origin) {
            return Err(problem(
                "provider_account_scope",
                "La cuenta no pertenece al origen",
                "Selecciona una cuenta de este origen",
            ));
        }
        Ok(self.tokens.get(&id).map(|(revision, token)| Session {
            id,
            revision: *revision,
            token: token.clone(),
        }))
    }
    pub fn current(&self, id: Uuid, revision: Uuid) -> bool {
        self.tokens
            .get(&id)
            .is_some_and(|(rev, _)| revision == *rev)
    }
    pub fn wait(
        &self,
        origin: &str,
        account: Option<Uuid>,
        now: u64,
    ) -> Result<Option<u64>, Problem> {
        let key = account.map(|id| id.to_string()).unwrap_or_default();
        let until = self
            .db
            .query_row(
                "SELECT until_s FROM waits WHERE origin=?1 AND account=?2",
                params![origin, key],
                |r| r.get::<_, i64>(0),
            )
            .optional()
            .map_err(storage)?;
        Ok(until
            .map(u64::try_from)
            .transpose()
            .map_err(|_| invalid())?
            .filter(|end| *end > now)
            .map(|end| end - now))
    }
    pub fn remember_wait(
        &self,
        origin: &str,
        account: Option<Uuid>,
        end: u64,
        now: u64,
    ) -> Result<(), Problem> {
        let key = account.map(|id| id.to_string()).unwrap_or_default();
        self.db
            .execute(
                "DELETE FROM waits WHERE until_s <= ?1",
                [i64::try_from(now).map_err(|_| invalid())?],
            )
            .map_err(storage)?;
        let count = self
            .db
            .query_row("SELECT COUNT(*) FROM waits", [], |r| r.get::<_, i64>(0))
            .map_err(storage)?;
        if count >= 128 && self.wait(origin, account, now)?.is_none() {
            return Err(problem(
                "provider_wait_limit",
                "Hay demasiados orígenes en espera",
                "Espera a que se libere una cuota",
            ));
        }
        self.db.execute("INSERT INTO waits(origin,account,until_s)VALUES(?1,?2,?3) ON CONFLICT(origin,account)DO UPDATE SET until_s=MAX(until_s,excluded.until_s)",params![origin,key,i64::try_from(end).map_err(|_|invalid())?]).map_err(storage)?;
        Ok(())
    }
}

pub(super) trait Authenticator {
    fn authorize_request(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder;
}
impl Authenticator for Session {
    fn authorize_request(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request.bearer_auth(self.token.expose())
    }
}
