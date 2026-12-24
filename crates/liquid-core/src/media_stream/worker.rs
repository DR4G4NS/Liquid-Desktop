use super::{
    disk,
    manifest::{Manifest, Segment, Track},
    net::{Fetch, MANIFEST_MAX, SEGMENT_MAX, whole},
    store::Entry,
    *,
};
use std::collections::{HashMap, HashSet};
use url::Url;

struct Plan {
    identity: Vec<String>,
    tracks: Vec<Track>,
    live: bool,
    refresh: u64,
    hash: String,
}
async fn playlist(
    f: &Fetch<'_>,
    url: &Url,
    budget: &mut manifest::PlanBudget,
) -> Result<(Manifest, String), Problem> {
    let b = f.get(&whole(url.clone()), MANIFEST_MAX).await?;
    Ok((
        manifest::parse_with_budget(url, &b.bytes, budget)?,
        disk::sha(&b.bytes),
    ))
}
async fn plan(f: &Fetch<'_>, url: &Url, ids: &[String], direct: bool) -> Result<Plan, Problem> {
    let mut budget = manifest::PlanBudget::default();
    let (mut m, mut h) = if direct {
        let d = MediaTrack {
            id: "media".into(),
            kind: "all".into(),
            label: "HTTP".into(),
            language: None,
        };
        let s = Segment {
            sequence: 0,
            period: 0,
            init: None,
            resource: whole(url.clone()),
            key: None,
            init_key: None,
            duration_ms: 0,
            gap: false,
        };
        (
            Manifest {
                kind: "http",
                live: false,
                refresh: 0,
                tracks: vec![Track {
                    descriptor: d,
                    playlist: None,
                    segments: vec![s],
                }],
            },
            disk::sha(url.as_str().as_bytes()),
        )
    } else {
        playlist(f, url, &mut budget).await?
    };
    let mut selected = Vec::new();
    if ids.is_empty() {
        let pos = m
            .tracks
            .iter()
            .position(|t| matches!(t.descriptor.kind.as_str(), "video" | "all"))
            .unwrap_or(0);
        selected.push(m.tracks.remove(pos));
    } else {
        for id in ids {
            let pos = m
                .tracks
                .iter()
                .position(|t| t.descriptor.id == *id)
                .ok_or_else(bad)?;
            selected.push(m.tracks.remove(pos));
        }
    }
    let mut live = m.live;
    let mut refresh = m.refresh;
    let mut identity = Vec::new();
    for track in &mut selected {
        let stable = serde_json::to_vec(&(
            &track.descriptor,
            track.playlist.as_ref().map(Url::as_str),
            url.as_str(),
        ))
        .map_err(|_| bad())?;
        identity.push(disk::sha(&stable));
        if let Some(url) = track.playlist.take() {
            if ids.is_empty() && track.descriptor.kind == "video" {
                track.descriptor.kind = "all".into();
            }
            let (mut child, hash) = playlist(f, &url, &mut budget).await?;
            if child.kind != "hls" || child.tracks.len() != 1 {
                return Err(unsupported());
            }
            h.push_str(&hash);
            let child_track = child.tracks.remove(0);
            track.segments = child_track.segments;
            live |= child.live;
            refresh = refresh.max(child.refresh);
        }
    }
    if selected.iter().map(|t| t.segments.len()).sum::<usize>() > manifest::MAX_SEGMENTS {
        return Err(limit());
    }
    Ok(Plan {
        identity,
        tracks: selected,
        live,
        refresh,
        hash: disk::sha(h.as_bytes()),
    })
}

fn signature(s: &Segment) -> String {
    let obj = serde_json::json!([
        s.resource.url.as_str(),
        s.resource.range,
        s.duration_ms,
        s.period,
        s.gap,
        s.init.as_ref().map(|r| (r.url.as_str(), r.range)),
        s.init_key.as_ref().map(|k| (k.url.as_str(), k.iv)),
        s.key.as_ref().map(|k| (k.url.as_str(), k.iv))
    ]);
    disk::sha(obj.to_string().as_bytes())
}
async fn aes(
    f: &Fetch<'_>,
    key: Option<&manifest::Key>,
) -> Result<Option<([u8; 16], [u8; 16])>, Problem> {
    if let Some(k) = key {
        let b = f.get(&whole(k.url.clone()), 16).await?;
        return Ok(Some((
            b.bytes.as_slice().try_into().map_err(|_| bad())?,
            k.iv,
        )));
    }
    Ok(None)
}
struct Capture<'a> {
    f: Fetch<'a>,
    store: &'a Store,
    r: &'a mut Record,
    entries: Vec<Entry>,
    initial: HashSet<(String, u64)>,
    maps: HashMap<String, (String, u64)>,
    max_bytes: u64,
    max_seconds: u32,
    source: Url,
    ids: Vec<String>,
    direct: bool,
}
impl Capture<'_> {
    async fn init_map(
        &mut self,
        s: &Segment,
        expected: Option<String>,
    ) -> Result<Option<(String, u64)>, Problem> {
        let Some(init) = &s.init else { return Ok(None) };
        let id = disk::sha(
            serde_json::to_string(&(
                s.period,
                init.url.as_str(),
                init.range,
                s.init_key.as_ref().map(|k| (k.url.as_str(), k.iv)),
            ))
            .map_err(|_| bad())?
            .as_bytes(),
        );
        if let Some(ready) = self.maps.get(&id) {
            return Ok(Some(ready.clone()));
        }
        let key = aes(&self.f, s.init_key.as_ref()).await?;
        let b = self
            .f
            .get(init, SEGMENT_MAX.min(self.max_bytes as usize))
            .await?;
        let counted = self.entries.iter().filter_map(|e| e.init.clone()).collect();
        let value = disk::put(
            self.f.dir,
            b,
            key,
            expected,
            self.max_bytes.saturating_sub(self.r.job.bytes),
            counted,
        )
        .await?;
        self.maps.insert(id, value.clone());
        Ok(Some(value))
    }
    async fn record(&mut self, t: &Track, s: &Segment, live: bool) -> Result<(), Problem> {
        let id = &t.descriptor.id;
        let signature = signature(s);
        let existing = self
            .entries
            .iter()
            .find(|e| e.track == *id && e.sequence == s.sequence)
            .cloned();
        if let Some(e) = existing {
            if e.signature != signature {
                return Err(changed());
            }
            if !self.initial.remove(&(id.clone(), s.sequence)) || e.gap {
                return Ok(());
            }
            // A strong validator may confirm the segment without a body after restart.
            // The init map and AES key can rotate independently at the same URL.
            let key = aes(&self.f, s.key.as_ref()).await?;
            let key_sha = key.map(|(k, _)| disk::sha(&k));
            if e.key_sha != key_sha {
                return Err(changed());
            }
            if self.init_map(s, e.init.clone()).await?.map(|r| r.0) != e.init {
                return Err(changed());
            }
            if let Some(b) = self
                .f
                .bytes(&s.resource, SEGMENT_MAX, e.etag.as_deref())
                .await?
            {
                let (digest, len) =
                    disk::put(self.f.dir, b, key, Some(e.name.clone()), e.length, vec![]).await?;
                if digest != e.name || len != e.length {
                    return Err(changed());
                }
            }
            return Ok(());
        }
        if self.entries.len() >= manifest::MAX_SEGMENTS {
            return Err(limit());
        }
        let last = self
            .entries
            .iter()
            .rev()
            .find(|e| e.track == *id)
            .map(|e| (e.sequence, e.period));
        if last.is_some_and(|(seq, _)| seq >= s.sequence) {
            return Err(changed());
        }
        let missing = last.map(|(seq, _)| s.sequence - seq - 1).unwrap_or(0);
        let mut entry = Entry {
            track: id.clone(),
            sequence: s.sequence,
            period: s.period,
            signature,
            name: String::new(),
            length: 0,
            etag: None,
            key_sha: None,
            init: None,
            duration: s.duration_ms,
            gap: s.gap,
        };
        let mut added = 0;
        if !s.gap {
            if let Some((digest, len)) = self.init_map(s, None).await? {
                if !self
                    .entries
                    .iter()
                    .any(|e| e.init.as_ref() == Some(&digest))
                {
                    added = len;
                }
                if self
                    .r
                    .job
                    .bytes
                    .checked_add(added)
                    .is_none_or(|n| n >= self.max_bytes)
                {
                    return Err(limit());
                }
                entry.init = Some(digest);
            }
            let key = aes(&self.f, s.key.as_ref()).await?;
            entry.key_sha = key.map(|(k, _)| disk::sha(&k));
            let allowance = self.max_bytes - self.r.job.bytes - added;
            let response = self
                .f
                .get(
                    &s.resource,
                    SEGMENT_MAX
                        .min(allowance.saturating_add(if key.is_some() { 16 } else { 0 }) as usize),
                )
                .await;
            match response {
                Err(e) if live && e.code == "media_object_missing" => {
                    entry.gap = true;
                }
                Err(e) => return Err(e),
                Ok(b) => {
                    entry.etag = b.tag.clone();
                    let (digest, len) =
                        disk::put(self.f.dir, b, key, None, allowance, vec![]).await?;
                    entry.name = digest;
                    entry.length = len;
                    added += len;
                }
            }
        }
        let mut next = self.r.clone();
        if last.is_some_and(|(_, period)| period != s.period) {
            next.job.discontinuities = next.job.discontinuities.saturating_add(1);
        }
        let p = next
            .job
            .tracks
            .iter_mut()
            .find(|p| p.id == *id)
            .ok_or_else(bad)?;
        p.bytes += entry.length;
        if !entry.gap {
            p.segments += 1;
            p.duration_ms = p
                .duration_ms
                .checked_add(entry.duration)
                .ok_or_else(limit)?;
            next.job.segments += 1;
        }
        p.state = "capturing".into();
        next.job.bytes += added;
        next.job.gaps = next
            .job
            .gaps
            .checked_add(missing)
            .and_then(|n| n.checked_add(u64::from(entry.gap)))
            .ok_or_else(limit)?;
        self.store.entry(&next, &entry).await?;
        *self.r = next;
        self.entries.push(entry);
        Ok(())
    }
    async fn capture(&mut self, mut p: Plan) -> Result<(), Problem> {
        let was_live = self.r.live_end_ms.is_some();
        loop {
            if self.f.cancel.is_cancelled() {
                return Err(paused());
            }
            if self.r.track_identity != p.identity {
                return Err(changed());
            }
            if self.r.manifest_hash.as_ref().is_some_and(|h| *h != p.hash) {
                return Err(changed());
            }
            let mut durations: HashMap<String, u64> = HashMap::new();
            for e in &self.entries {
                let duration = durations.entry(e.track.clone()).or_default();
                *duration = duration.checked_add(e.duration).ok_or_else(limit)?;
            }
            let steps = p
                .tracks
                .iter()
                .map(|track| track.segments.len())
                .max()
                .unwrap_or_default();
            for index in 0..steps {
                for track in &p.tracks {
                    let Some(s) = track.segments.get(index) else {
                        continue;
                    };
                    let id = &track.descriptor.id;
                    let known = self
                        .entries
                        .iter()
                        .any(|e| e.track == *id && e.sequence == s.sequence);
                    if !known && was_live {
                        let duration = durations.entry(id.clone()).or_default();
                        *duration = duration.checked_add(s.duration_ms).ok_or_else(limit)?;
                        if *duration > u64::from(self.max_seconds) * 1000 {
                            self.r.final_state = "limited".into();
                            return Ok(());
                        }
                    }
                    if let Err(e) = self.record(track, s, was_live).await {
                        if was_live && e.code == "media_limit" && self.r.job.segments > 0 {
                            self.r.final_state = "limited".into();
                            return Ok(());
                        }
                        return Err(e);
                    }
                }
            }
            if !p.live {
                return Ok(());
            }
            tokio::select! {_=self.f.cancel.cancelled()=>return Err(paused()),_=tokio::time::sleep(Duration::from_millis((500*p.refresh).clamp(250,10000)))=>{}}
            p = plan(&self.f, &self.source, &self.ids, self.direct).await?;
        }
    }
}
pub(super) async fn run(
    service: &MediaService,
    r: &mut Record,
    cancel: &CancellationToken,
) -> Result<(), Problem> {
    let _permit = service.0.engine.media_job_permit(cancel).await?;
    let MediaRequest::Start {
        url,
        account,
        format_id,
        tracks,
        max_bytes,
        max_seconds,
        ..
    } = r.request.clone()
    else {
        return Err(bad());
    };
    let id = r.job.id;
    let dir = service.0.root.join(r.stage_id.to_string());
    r.check_stage(&dir).await?;
    r.job.error = None;
    r.job.state = "running".into();
    service.0.db.save(r).await?;
    let entries = service.0.db.entries(id).await?;
    let now = || -> Result<u64, Problem> {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| io_error())?
            .as_millis()
            .try_into()
            .map_err(|_| io_error())
    };
    if r.live_end_ms
        .is_some_and(|end| now().is_ok_and(|current| current >= end))
        && !r.sealed
    {
        r.sealed = true;
        r.final_state = if r.job.gaps > 0 {
            "incomplete"
        } else {
            "limited"
        }
        .into();
        service.0.db.save(r).await?;
    }
    if !r.sealed {
        let (source, direct) = if let Some(format) = format_id {
            let gate = service.0.engine.external_metadata_until_capped()?;
            let selected = tokio::select! { biased; _ = gate.cancelled() => return Err(external_rate_limit()), result = crate::sidecars::resolve_format(&url,&format,cancel.clone()) => result? };
            (
                net::parse_url(&selected.url)?,
                matches!(selected.protocol.as_str(), "http" | "https"),
            )
        } else {
            (net::parse_url(&url)?, false)
        };
        let capture_cancel = cancel.child_token();
        let f = service.fetch(id, &dir, &capture_cancel, account).await?;
        let p = plan(&f, &source, &tracks, direct).await?;
        if p.live && r.live_end_ms.is_none() {
            r.job.live = true;
            r.live_end_ms = Some(now()?.saturating_add(1000 * u64::from(max_seconds)));
            service.0.db.save(r).await?;
        }
        let remaining = Duration::from_millis(
            r.live_end_ms
                .unwrap_or_default()
                .saturating_sub(now()?)
                .min(1000 * u64::from(max_seconds)),
        );
        if r.job.tracks.is_empty() {
            r.track_identity = p.identity.clone();
            r.job.tracks = p
                .tracks
                .iter()
                .map(|t| TrackProgress {
                    duration_ms: 0,
                    id: t.descriptor.id.clone(),
                    state: "pending".into(),
                    bytes: 0,
                    segments: 0,
                })
                .collect();
            r.kinds = p.tracks.iter().map(|t| t.descriptor.kind.clone()).collect();
            if !p.live {
                r.manifest_hash = Some(p.hash.clone());
            }
            service.0.db.save(r).await?;
        }
        if !r
            .job
            .tracks
            .iter()
            .map(|t| &t.id)
            .eq(p.tracks.iter().map(|t| &t.descriptor.id))
        {
            return Err(changed());
        }
        let initial = entries
            .iter()
            .map(|e| (e.track.clone(), e.sequence))
            .collect();
        let live = r.live_end_ms.is_some();
        let mut capture = Capture {
            f,
            store: &service.0.db,
            r,
            entries,
            initial,
            maps: HashMap::new(),
            max_bytes,
            max_seconds,
            ids: tracks,
            source,
            direct,
        };
        let timed_out = {
            let work = capture.capture(p);
            tokio::pin!(work);
            tokio::select! {
            result=&mut work=>{result?;false},
            _=tokio::time::sleep(remaining),if live=>{capture_cancel.cancel();if let Err(err)=work.await && err.code != "media_paused" {return Err(err)} true}
            }
        };
        if cancel.is_cancelled() {
            return Err(paused());
        }
        if timed_out {
            r.final_state = "limited".into();
        }
        r.sealed = true;
        if r.job.gaps > 0 {
            r.final_state = "incomplete".into();
        }
        service.0.db.save(r).await?;
    }
    if r.job.segments == 0 || r.job.tracks.iter().any(|t| t.segments == 0) {
        r.job.state = "incomplete".into();
        return service.0.db.save(r).await;
    }
    r.job.state = "remuxing".into();
    for t in &mut r.job.tracks {
        t.state = "downloaded".into();
    }
    service.0.db.save(r).await?;
    let entries = service.0.db.entries(id).await?;
    let _writers = service
        .0
        .engine
        .media_disk_writers(id, &dir, &r.job.output, cancel)
        .await?;
    let inputs = disk::assemble(
        dir,
        entries,
        r.job
            .tracks
            .iter()
            .map(|t| t.id.clone())
            .zip(r.kinds.clone())
            .collect(),
        cancel.clone(),
    )
    .await?;
    let result =
        crate::sidecars::remux(inputs.clone(), r.job.output.clone(), cancel.clone()).await?;
    r.job.local_sha256 = Some(result.sha256.clone());
    r.output_sha = Some(result.sha256);
    r.output_bytes = Some(result.bytes);
    r.job.state = r.final_state.clone();
    for t in &mut r.job.tracks {
        t.state = "muxed".into();
    }
    service.0.db.save(r).await?;
    // The completion receipt precedes cleanup of its publication witness.
    if let Err(e) = crate::sidecars::ack_remux(&inputs, &r.job.output).await {
        eprintln!("liquid: {}", e.code);
    }
    Ok(())
}

pub(super) async fn region(
    dir: &Path,
    r: &Record,
    entries: &[Entry],
    offset: u64,
    length: u32,
) -> Result<Option<MediaRegion>, Problem> {
    let Some(id) = r.job.tracks.first().map(|t| t.id.as_str()) else {
        return Ok(None);
    };
    let mut at = 0u64;
    let mut next_sequence = None;
    for e in entries.iter().filter(|e| e.track == id) {
        if e.gap || next_sequence.is_some_and(|next| next != e.sequence) {
            return Err(Problem::new(
                "media_region_gap",
                "Un hueco interrumpe la región progresiva",
                "Usa únicamente los bytes confirmados anteriores al hueco",
            ));
        }
        let end = at.checked_add(e.length).ok_or_else(limit)?;
        if offset < end {
            let path = disk::ts_region(dir, e).await?;
            return Ok(Some(MediaRegion {
                path,
                offset,
                file_offset: offset - at,
                length: u64::from(length).min(end - offset) as u32,
                available: end,
                finished: r.sealed,
            }));
        }
        at = end;
        next_sequence = e.sequence.checked_add(1);
    }
    Ok(None)
}
