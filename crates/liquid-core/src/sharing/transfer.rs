use super::*;
use crate::scheduler::ScopeKey;
use liquid_protocol::queues::GENERAL_QUEUE_ID;
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
};
use url::Url;

pub(super) fn stage(output: &Path) -> PathBuf {
    output.with_file_name(format!(".liquid-peer-{}.part", Uuid::new_v4()))
}
pub(super) fn valid_offer(o: &Offer) -> bool {
    !o.id.is_nil()
        && !o.name.is_empty()
        && o.name.len() <= 192
        && !o.name.chars().any(forbidden_label_char)
        && o.bytes <= MAX_FILE
        && valid_id(&o.sha256)
}
pub(super) fn remote_error(code: &str) -> Problem {
    match code {
        "sharing_paused" => stopped(),
        "sharing_changed" => changed(),
        "sharing_limit" => limit(),
        "sharing_denied" => denied(),
        "sharing_storage" => io_error(),
        _ => network(),
    }
}
impl SharingService {
    pub(super) async fn serve(
        &self,
        sock: tokio::net::TcpStream,
        address: SocketAddr,
        discovery: bool,
        stop: &CancellationToken,
    ) -> Result<()> {
        let mut chan = wire::Channel::handshake(sock, &self.0.identity, false, None).await?;
        let req = chan.recv().await?;
        let fp = chan.fingerprint.clone();
        let reply = match req {
            wire::Request::Discover if discovery => Ok(wire::Response::Hello),
            wire::Request::Discover => Err(denied()),
            wire::Request::Offers => {
                let _review = self.0.auth.read().await;
                let offers = self
                    .0
                    .store
                    .run(move |db| {
                        store::peer(db, &fp)?;
                        let offers = store::grants(db)?
                            .into_iter()
                            .filter(|g| g.fingerprint == fp)
                            .map(|g| g.offer)
                            .collect();
                        Ok(wire::Response::Offers(offers))
                    })
                    .await;
                return chan
                    .send(&offers.unwrap_or_else(|e| wire::Response::Rejected(e.code)))
                    .await;
            }
            wire::Request::Get {
                grant,
                offset,
                expected,
            } => {
                if let Err(error) = self
                    .send_file(&mut chan, address, grant, offset, expected.as_deref(), stop)
                    .await
                {
                    chan.send(&wire::Response::Rejected(error.code)).await?;
                }
                return Ok(());
            }
        };
        chan.send(&reply.unwrap_or_else(|e| wire::Response::Rejected(e.code)))
            .await
    }
    async fn send_file(
        &self,
        chan: &mut wire::Channel,
        address: SocketAddr,
        grant: Uuid,
        offset: u64,
        expected: Option<&str>,
        stop: &CancellationToken,
    ) -> Result<()> {
        let _sending = self.0.send_barrier.read().await;
        let cancel = self.token()?;
        let fp = chan.fingerprint.clone();
        let (s, digests) = self
            .0
            .store
            .run(move |db| store::source(db, grant, &fp))
            .await?;
        let offer = &s.grant.offer;
        if offset > offer.bytes
            || (offset != offer.bytes && !offset.is_multiple_of(CHUNK as u64))
            || expected.is_some_and(|sha| sha != offer.sha256)
            || digests.len() != 32 * offer.bytes.div_ceil(CHUNK as u64) as usize
        {
            return Err(changed());
        }
        // A listening socket or an offer alone does not count as a transfer.
        let _sending = self.0.engine.background.sharing.token();
        let _job = self.0.engine.backend_job_permit(&cancel).await?;
        let id = Uuid::new_v4();
        let (scheduler, limiter) = self.0.engine.backend_budget();
        // Inbound ephemeral ports do not create distinct rate scopes.
        let url = Url::parse(&format!("liquid://{}/", SocketAddr::new(address.ip(), 1)))
            .map_err(|_| bad())?;
        let admission = self.0.engine.backend_admission(id, &url, &s.path, 3, 0)?;
        let host = admission.host;
        let _lease = scheduler
            .acquire(admission, &cancel)
            .await
            .map_err(|_| stopped())?;
        let debit = limiter
            .register_body(host, ScopeKey(id), ScopeKey(GENERAL_QUEUE_ID), None)
            .map_err(|_| limit())?;
        let (file, identity) = tokio::task::spawn_blocking(move || disk::regular(&s.path))
            .await
            .map_err(|_| io_error())??;
        if identity != s.identity || file.metadata().map_err(|_| io_error())?.len() != offer.bytes {
            return Err(changed());
        }
        let mut f = File::from_std(file);
        f.seek(std::io::SeekFrom::Start(offset))
            .await
            .map_err(|_| io_error())?;
        {
            let _authorization = self.0.auth.read().await;
            let fp = chan.fingerprint.clone();
            self.0
                .store
                .run(move |db| store::allowed(db, grant, &fp))
                .await?;
            chan.send(&wire::Response::File(offer.clone())).await?;
        }
        let lifetime = tokio::time::sleep(std::time::Duration::from_secs(
            offer.expires_at.saturating_sub(now()?),
        ));
        tokio::pin!(lifetime);
        let mut pos = offset;
        let mut buf = vec![1; CHUNK + 1];
        while pos < offer.bytes {
            if cancel.is_cancelled() || stop.is_cancelled() {
                return Err(stopped());
            }
            let size = (offer.bytes - pos).min(CHUNK as u64) as usize;
            tokio::select! {biased;
                _=cancel.cancelled()=>return Err(stopped()),
                _=&mut lifetime=>return Err(denied()),
                r=chan.ready()=>r?,
            }
            f.read_exact(&mut buf[1..=size])
                .await
                .map_err(|_| changed())?;
            let index = 32 * (pos as usize / CHUNK);
            if wire::digest(&buf[1..=size])[..] != digests[index..index + 32] {
                return Err(changed());
            }
            tokio::select! {biased;
                _=&mut lifetime=>return Err(denied()),
                r=chan.charge(&debit,size,&cancel)=>r?,
            }
            let _authorization = self.0.auth.read().await;
            let fp = chan.fingerprint.clone();
            self.0
                .store
                .run(move |db| store::allowed(db, grant, &fp))
                .await?;
            tokio::select! {biased;_=cancel.cancelled()=>return Err(stopped()),r=chan.write(&buf[..=size])=>r?}
            pos += size as u64;
        }
        Ok(())
    }
    pub(super) async fn receive(
        &self,
        d: &mut store::Download,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let _job = self.0.engine.backend_job_permit(cancel).await?;
        if d.view.total == Some(d.view.durable) {
            let _disk = self
                .0
                .engine
                .media_disk_writers(d.view.id, &d.stage, &d.view.output, cancel)
                .await?;
            return self.finish(d, cancel).await;
        }
        let fp = d.view.fingerprint.clone();
        let peer = self.0.store.run(move |db| store::peer(db, &fp)).await?;
        let addr = peer.address.ok_or_else(network)?;
        let url = Url::parse(&format!("liquid://{addr}/")).map_err(|_| bad())?;
        let (scheduler, limiter) = self.0.engine.backend_budget();
        let req = self
            .0
            .engine
            .backend_admission(d.view.id, &url, &d.view.output, 3, 1)?;
        let host = req.host;
        let _permit = scheduler
            .acquire(req, cancel)
            .await
            .map_err(|_| stopped())?;
        let debit = limiter
            .register_body(host, ScopeKey(d.view.id), ScopeKey(GENERAL_QUEUE_ID), None)
            .map_err(|_| limit())?;
        if d.identity.is_none() {
            // No payload is written until both the private stage identity and its path are durable.
            // A leftover name from a crash before this commit has no authority on retry.
            d.stage = stage(&d.view.output);
            self.persist(d).await?;
            let path = d.stage.clone();
            let (_, id) = tokio::task::spawn_blocking(move || disk::create(&path))
                .await
                .map_err(|_| io_error())??;
            d.identity = Some(id);
            if let Err(e) = self.persist(d).await {
                let owned = d.clone();
                let _ = tokio::task::spawn_blocking(move || disk::remove_owned(&owned)).await;
                d.identity = None;
                return Err(e);
            }
        }
        if d.view.total != Some(d.view.durable) {
            let (f, mut sha) = disk::resume_file(d.clone(), cancel.clone()).await?;
            let mut file = File::from_std(f);
            let mut chan = tokio::select! {biased;_=cancel.cancelled()=>return Err(stopped()),r=wire::Channel::connect(addr,&self.0.identity,Some(&peer.fingerprint))=>r?};
            chan.send(&wire::Request::Get {
                grant: d.view.grant,
                offset: d.view.durable,
                expected: d.view.sha256.clone(),
            })
            .await?;
            let offer = match chan.recv().await? {
                wire::Response::File(o)
                    if valid_offer(&o) && o.id == d.view.grant && o.expires_at > now()? =>
                {
                    o
                }
                wire::Response::Rejected(reason) => return Err(remote_error(&reason)),
                _ => return Err(denied()),
            };
            if d.view.total.is_some_and(|n| n != offer.bytes)
                || d.view.sha256.as_ref().is_some_and(|h| h != &offer.sha256)
            {
                return Err(changed());
            }
            d.view.total = Some(offer.bytes);
            d.view.sha256 = Some(offer.sha256);
            self.persist(d).await?;
            let mut written = d.view.durable;
            let received = async {
                while written < offer.bytes {
                    let n = (offer.bytes - written).min(CHUNK as u64) as usize;
                    let bytes = tokio::select! {
                        biased;
                        _ = cancel.cancelled() => return Err(stopped()),
                        result = chan.block(n) => result?,
                    };
                    if written + n as u64 == offer.bytes {
                        debit
                            .charge(n as u32, cancel)
                            .await
                            .map_err(|_| stopped())?;
                    } else {
                        chan.charge(&debit, n, cancel).await?;
                    }
                    file.write_all(&bytes).await.map_err(|_| io_error())?;
                    sha.update(&bytes);
                    written += n as u64;
                    if written - d.view.durable >= 256 * 1024 || written == offer.bytes {
                        file.flush().await.map_err(|_| io_error())?;
                        file.sync_data().await.map_err(|_| io_error())?;
                        d.view.durable = written;
                        d.prefix = hex(&sha.clone().finalize());
                        self.persist(d).await?;
                    }
                }
                Ok(())
            }
            .await;
            // Drain Tokio's last background write before acknowledging a pause.
            file.flush().await.map_err(|_| io_error())?;
            file.sync_all().await.map_err(|_| io_error())?;
            received?;
        }
        self.finish(d, cancel).await
    }
    async fn finish(&self, d: &mut store::Download, cancel: &CancellationToken) -> Result<()> {
        if cancel.is_cancelled() {
            return Err(stopped());
        }
        disk::publish(d.clone(), cancel.clone()).await?;
        d.view.state = TransferState::Completed;
        d.view.error = None;
        self.persist(d).await?;
        let owned = d.clone();
        let _ = tokio::task::spawn_blocking(move || disk::remove_owned(&owned)).await;
        Ok(())
    }
}
