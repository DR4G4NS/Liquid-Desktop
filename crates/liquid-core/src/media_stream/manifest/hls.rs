use super::*;
use std::collections::BTreeMap;
fn attrs(mut s: &str) -> Result<BTreeMap<&str, &str>, Problem> {
    let mut map = BTreeMap::new();
    while !s.is_empty() {
        let (name, tail) = s.split_once('=').ok_or_else(bad)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(bad());
        }
        let (val, next) = if let Some(quoted) = tail.strip_prefix('"') {
            let (v, r) = quoted.split_once('"').ok_or_else(bad)?;
            (
                v,
                if r.is_empty() {
                    ""
                } else {
                    r.strip_prefix(',').ok_or_else(bad)?
                },
            )
        } else {
            tail.split_once(',').unwrap_or((tail, ""))
        };
        if map.len() >= 64 || map.insert(name, val).is_some() {
            return Err(bad());
        }
        s = next;
    }
    Ok(map)
}
fn number(s: &str) -> Result<u64, Problem> {
    s.parse().map_err(|_| bad())
}
fn range(s: &str) -> Result<(Option<u64>, u64), Problem> {
    let (n, o) = s.split_once('@').unwrap_or((s, ""));
    let n = number(n)?;
    if n == 0 {
        return Err(bad());
    }
    Ok((if o.is_empty() { None } else { Some(number(o)?) }, n))
}
pub(super) fn parse(base: &Url, text: &str, budget: &mut PlanBudget) -> Result<Manifest, Problem> {
    let mut tracks = Vec::new();
    let mut segments: Vec<Segment> = Vec::new();
    let mut duration = None;
    let mut seq = 0_u64;
    let mut period = 0_u64;
    let mut slice = None;
    let mut init = None;
    let mut init_key = None;
    let mut gap = false;
    let mut key: Option<(Url, Option<[u8; 16]>)> = None;
    let mut target = 1;
    let mut ended = false;
    let mut variant = None;
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("#EXTM3U") {
        return Err(bad());
    }
    for line in lines.map(str::trim).filter(|l| !l.is_empty()) {
        if ended {
            return Err(bad());
        }
        if let Some(value) = line.strip_prefix("#EXT-X-STREAM-INF:") {
            if variant.is_some() {
                return Err(bad());
            }
            let a = attrs(value)?;
            variant = Some(
                a.get("RESOLUTION")
                    .or(a.get("BANDWIDTH"))
                    .copied()
                    .unwrap_or("video")
                    .to_owned(),
            );
        } else if let Some(value) = line.strip_prefix("#EXT-X-MEDIA:") {
            let a = attrs(value)?;
            let Some(uri) = a.get("URI") else { continue };
            let kind = match a.get("TYPE").copied() {
                Some("AUDIO") => "audio",
                Some("SUBTITLES") => "subtitle",
                _ => return Err(super::super::unsupported()),
            };
            let d = track(
                format!("hls-{}", tracks.len()),
                kind,
                a.get("NAME").copied().unwrap_or(kind).into(),
                a.get("LANGUAGE").map(|v| v.to_string()),
            )?;
            budget.push_track(
                &mut tracks,
                Track {
                    descriptor: d,
                    playlist: Some(link(base, uri)?),
                    segments: vec![],
                },
            )?;
        } else if let Some(v) = line.strip_prefix("#EXTINF:") {
            if duration.is_some() {
                return Err(bad());
            }
            let n: f64 = v
                .split(',')
                .next()
                .unwrap_or("")
                .parse()
                .map_err(|_| bad())?;
            if !n.is_finite() || n <= 0.0 || n > 86400.0 {
                return Err(limit());
            }
            duration = Some(((1000.0 * n).round() as u64).max(1));
        } else if let Some(v) = line.strip_prefix("#EXT-X-KEY:") {
            let a = attrs(v)?;
            key = match a.get("METHOD").copied() {
                Some("NONE") => None,
                Some("AES-128") if a.get("KEYFORMAT").is_none_or(|v| *v == "identity") => {
                    let iv = if let Some(hex) = a.get("IV") {
                        let h = hex.strip_prefix("0x").ok_or_else(bad)?;
                        if h.is_empty() || h.len() > 32 {
                            return Err(bad());
                        }
                        Some(
                            u128::from_str_radix(h, 16)
                                .map_err(|_| bad())?
                                .to_be_bytes(),
                        )
                    } else {
                        None
                    };
                    Some((link(base, a.get("URI").ok_or_else(bad)?)?, iv))
                }
                _ => return Err(super::super::protected()),
            };
        } else if let Some(v) = line.strip_prefix("#EXT-X-BYTERANGE:") {
            slice = Some(range(v)?);
        } else if let Some(v) = line.strip_prefix("#EXT-X-MAP:") {
            let a = attrs(v)?;
            init_key = key
                .as_ref()
                .map(|(u, iv)| {
                    Ok(Key {
                        url: u.clone(),
                        iv: iv.ok_or_else(bad)?,
                    })
                })
                .transpose()?;
            let br = if let Some(r) = a.get("BYTERANGE") {
                let (o, n) = range(r)?;
                Some((o.ok_or_else(bad)?, n))
            } else {
                None
            };
            init = Some(Resource {
                url: link(base, a.get("URI").ok_or_else(bad)?)?,
                range: br,
            });
        } else if let Some(v) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            if !segments.is_empty() {
                return Err(bad());
            }
            seq = number(v)?;
        } else if let Some(v) = line.strip_prefix("#EXT-X-DISCONTINUITY-SEQUENCE:") {
            if !segments.is_empty() {
                return Err(bad());
            }
            period = number(v)?;
        } else if line == "#EXT-X-DISCONTINUITY" {
            period = period.checked_add(1).ok_or_else(bad)?;
        } else if line == "#EXT-X-GAP" {
            gap = true;
        } else if let Some(v) = line.strip_prefix("#EXT-X-TARGETDURATION:") {
            target = number(v)?.clamp(1, 60);
        } else if line == "#EXT-X-ENDLIST" {
            ended = true;
        } else if [
            "#EXT-X-SESSION-KEY",
            "#EXT-X-SKIP",
            "#EXT-X-PART",
            "#EXT-X-DEFINE",
            "#EXT-X-I-FRAMES-ONLY",
            "#EXT-X-CONTENT-STEERING",
        ]
        .iter()
        .any(|p| line.starts_with(p))
        {
            return Err(super::super::unsupported());
        } else if !line.starts_with('#') {
            let url = link(base, line)?;
            if let Some(label) = variant.take() {
                let d = track(format!("hls-{}", tracks.len()), "video", label, None)?;
                budget.push_track(
                    &mut tracks,
                    Track {
                        descriptor: d,
                        playlist: Some(url),
                        segments: vec![],
                    },
                )?;
            } else {
                let br = if let Some((off, n)) = slice.take() {
                    let off = match off {
                        Some(x) => x,
                        None => segments
                            .last()
                            .filter(|s| s.resource.url == url)
                            .and_then(|s| s.resource.range)
                            .and_then(|(x, n)| x.checked_add(n))
                            .ok_or_else(bad)?,
                    };
                    off.checked_add(n).ok_or_else(bad)?;
                    Some((off, n))
                } else {
                    None
                };
                budget.push_segment(
                    &mut segments,
                    Segment {
                        sequence: seq,
                        period,
                        resource: Resource { url, range: br },
                        key: key.as_ref().map(|(u, iv)| Key {
                            url: u.clone(),
                            iv: iv.unwrap_or(u128::from(seq).to_be_bytes()),
                        }),
                        init: init.clone(),
                        init_key: init_key.clone(),
                        duration_ms: duration.take().ok_or_else(bad)?,
                        gap,
                    },
                )?;
                gap = false;
                seq = seq.checked_add(1).ok_or_else(bad)?;
            }
        }
        if segments.len() > MAX_SEGMENTS || tracks.len() > 64 {
            return Err(limit());
        }
    }
    if variant.is_some() || duration.is_some() || slice.is_some() || gap {
        return Err(bad());
    }
    if !tracks.is_empty() {
        if !segments.is_empty() {
            return Err(bad());
        }
        return Ok(Manifest {
            kind: "hls-master",
            live: false,
            refresh: target,
            tracks,
        });
    }
    if segments.is_empty() {
        return Err(bad());
    }
    budget.push_track(
        &mut tracks,
        Track {
            descriptor: track("media".into(), "all", "HLS".into(), None)?,
            playlist: None,
            segments,
        },
    )?;
    Ok(Manifest {
        kind: "hls",
        live: !ended,
        refresh: target,
        tracks,
    })
}
