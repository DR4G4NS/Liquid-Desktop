use super::*;
use crate::scheduler::{PayloadBody, ScopeKey};
use liquid_protocol::{file_identity::LocalFileIdentity, queues::GENERAL_QUEUE_ID};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt},
};

pub(super) async fn run(
    service: &FileTransferService,
    mut r: Record,
    stop: CancellationToken,
) -> Result<(), Problem> {
    let result = match service.0.engine.external_job_permit(&stop).await {
        Ok(lease) => {
            let session = stop.child_token();
            let mut transfer = Box::pin(execute(service, &mut r, &session, lease.rate));
            tokio::select! {
                result = &mut transfer => result,
                _ = lease.changed.cancelled() => {
                    session.cancel();
                    match transfer.await {
                        Ok(()) => Ok(()),
                        Err(_) => Err(err("file_rate_changed", "El límite de red cambió durante la sesión",
                            "Reanuda con el nuevo presupuesto o reinicia si el parcial carece de referencia")),
                    }
                }
            }
        }
        Err(e) => Err(e),
    };
    if let Err(error) = result {
        if r.job.state != FileState::Ready {
            r.job.state = if stop.is_cancelled() || error.code == "file_rate_changed" {
                FileState::Paused
            } else {
                FileState::Failed
            };
        }
        r.job.error = (!stop.is_cancelled()).then_some(error);
        service.0.db.save(&r).await?;
    }
    Ok(())
}
async fn execute(
    service: &FileTransferService,
    r: &mut Record,
    stop: &CancellationToken,
    rate: Option<u64>,
) -> Result<(), Problem> {
    let engine = &service.0.engine;
    let url = transport::validate(&r.spec.source)?;
    if r.job.state != FileState::Ready {
        r.job.state = FileState::Running;
        r.job.error = None;
        service.0.db.save(r).await?;
        let request = engine.backend_admission(r.job.id, &url, &r.spec.output, 2, 1)?;
        let host = request.host;
        let (budget, limiter) = engine.backend_budget();
        let _reservation = budget
            .acquire(request, stop)
            .await
            .map_err(|_| capacity())?;
        let debit = limiter
            .register_body(host, ScopeKey(r.job.id), ScopeKey(GENERAL_QUEUE_ID), None)
            .map_err(|_| capacity())?;
        let mut snapshot = r.clone();
        let token = stop.clone();
        let (prepared, updated) = tokio::task::spawn_blocking(move || {
            let p = disk::prepare(&mut snapshot, &token)?;
            Ok::<_, Problem>((p, snapshot))
        })
        .await
        .map_err(|_| storage())??;
        *r = updated;
        service.0.db.save(r).await?;
        let secret = match r.spec.source.account {
            Some(id) => Some(service.0.providers.scoped_secret(id, &url).await?),
            None => None,
        };
        let at = r
            .job
            .durable_bytes
            .saturating_sub(prepared.tail.len() as u64);
        let mut transfer = transport::start(
            &service.0.dir,
            &r.spec.source,
            &url,
            secret.as_ref(),
            at,
            rate,
        )
        .await?;
        drop(secret);
        let mut sink = Sink {
            file: File::from_std(prepared.file),
            hash: prepared.hash,
            cursor: r.job.durable_bytes,
        };
        let received = consume(
            &mut transfer,
            &mut sink,
            &prepared.tail,
            &debit,
            &service.0.db,
            r,
            stop,
        )
        .await;
        if received.is_err() || stop.is_cancelled() {
            let _ = transfer.child.start_kill();
        }
        // Reap even on cancellation before acknowledging a pause or giving up the session permit.
        let status = tokio::select! {
            status=transfer.child.wait()=>status,
            _=stop.cancelled()=>{
                let _=transfer.child.start_kill();
                transfer.child.wait().await
            }
        }
        .map_err(|_| storage())?;
        sink.checkpoint(&service.0.db, r).await?;
        if stop.is_cancelled() {
            return Err(paused());
        }
        let verified_overlap = received?;
        if !status.success() {
            return Err(transport::exit_error(status.code()));
        }
        if !verified_overlap {
            return Err(changed());
        }
        if r.spec
            .expected_sha256
            .as_ref()
            .is_some_and(|s| s != &r.prefix_sha)
        {
            return Err(err(
                "file_sha256_mismatch",
                "El SHA-256 del archivo recibido difiere de la referencia",
                "Revisa el origen y la referencia; reinicia desde cero",
            ));
        }
        r.job.sha256 = Some(r.prefix_sha.clone());
        r.job.state = FileState::Ready;
        service.0.db.save(r).await?;
    }
    let _writer = engine
        .media_disk_writers(r.job.id, &r.stage, &r.spec.output, stop)
        .await?;
    let snapshot = r.clone();
    let token = stop.clone();
    tokio::task::spawn_blocking(move || disk::publish(&snapshot, &token))
        .await
        .map_err(|_| storage())??;
    r.job.state = FileState::Completed;
    r.job.error = None;
    r.job.reference_verified = r.spec.expected_sha256.is_some();
    if let Err(error) = service.0.db.save(r).await {
        // The link already exists. Preserve the publication receipt for a retry
        // after a full SQLite volume or a full postprocessing outbox.
        r.job.state = FileState::Ready;
        r.job.reference_verified = false;
        return Err(error);
    }
    if let Some(id) = r.identity.clone() {
        cleanup(r.stage.clone(), id).await;
    }
    Ok(())
}
async fn cleanup(path: PathBuf, id: LocalFileIdentity) {
    // A crash here leaves at most a second name for the verified inode. The final file remains intact.
    let _ = tokio::task::spawn_blocking(move || disk::release_stage(&path, &id)).await;
}
struct Sink {
    file: File,
    hash: Sha256,
    cursor: u64,
}
impl Sink {
    async fn checkpoint(&mut self, db: &Store, r: &mut Record) -> Result<(), Problem> {
        if r.job.durable_bytes != self.cursor {
            self.file.flush().await.map_err(|_| storage())?;
            self.file.sync_all().await.map_err(|_| storage())?;
            r.job.durable_bytes = self.cursor;
            r.prefix_sha = digest(&self.hash);
            db.save(r).await?;
        }
        Ok(())
    }
}
async fn consume(
    transfer: &mut transport::Transfer,
    sink: &mut Sink,
    overlap: &[u8],
    debit: &PayloadBody,
    db: &Store,
    r: &mut Record,
    stop: &CancellationToken,
) -> Result<bool, Problem> {
    let mut checked = 0;
    let mut buf = [0u8; disk::CHUNK];
    loop {
        let n = tokio::select! {biased; _=stop.cancelled()=>return Err(paused()),result=transfer.body.read(&mut buf)=>result.map_err(|_|storage())?};
        if n == 0 {
            break;
        }
        debit.charge(n as u32, stop).await.map_err(|_| paused())?;
        let prefix = (overlap.len() - checked).min(n);
        if buf[..prefix] != overlap[checked..checked + prefix] {
            return Err(changed());
        }
        checked += prefix;
        let fresh = &buf[prefix..n];
        let next = sink
            .cursor
            .checked_add(fresh.len() as u64)
            .ok_or_else(capacity)?;
        if next > r.spec.max_bytes {
            return Err(capacity());
        }
        sink.file.write_all(fresh).await.map_err(|_| storage())?;
        sink.hash.update(fresh);
        sink.cursor = next;
        if next - r.job.durable_bytes >= 1024 * 1024 {
            sink.checkpoint(db, r).await?;
        }
    }
    Ok(checked == overlap.len())
}
