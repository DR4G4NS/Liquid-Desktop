use super::*;
use roxmltree::{Document, Node};
fn child<'a, 'b>(n: Node<'a, 'b>, tag: &str) -> Option<Node<'a, 'b>> {
    n.children().find(|x| x.has_tag_name(tag))
}
fn subbase(base: &Url, node: Node<'_, '_>) -> Result<Url, Problem> {
    match child(node, "BaseURL").and_then(|n| n.text()) {
        Some(p) => link(base, p.trim()),
        None => Ok(base.clone()),
    }
}
fn uint(v: &str) -> Result<u64, Problem> {
    v.parse().map_err(|_| bad())
}
fn br(v: Option<&str>) -> Result<Option<(u64, u64)>, Problem> {
    v.map(|s| {
        let (lo, hi) = s.split_once('-').ok_or_else(bad)?;
        let lo = uint(lo)?;
        Ok((
            lo,
            uint(hi)?
                .checked_sub(lo)
                .and_then(|n| n.checked_add(1))
                .ok_or_else(bad)?,
        ))
    })
    .transpose()
}
fn duration(v: &str) -> Result<u64, Problem> {
    let mut x = v.strip_prefix("PT").ok_or_else(bad)?;
    let mut duration = 0f64;
    for (suffix, factor) in [('H', 3600.), ('M', 60.), ('S', 1.)] {
        if let Some((v, tail)) = x.split_once(suffix) {
            let n = v.parse::<f64>().map_err(|_| bad())?;
            if !n.is_finite() || n < 0. {
                return Err(bad());
            }
            duration += n * factor;
            x = tail;
        }
    }
    if !x.is_empty() || duration <= 0. || duration > 86400. {
        return Err(limit());
    }
    Ok((duration * 1000.).round() as u64)
}
fn template(source: &str, id: &str, bw: &str, number: u64, time: u64) -> Result<String, Problem> {
    let mut out = String::new();
    let mut r = source;
    while let Some((prefix, t)) = r.split_once('$') {
        out.push_str(prefix);
        let (part, tail) = t.split_once('$').ok_or_else(bad)?;
        match part {
            "" => out.push('$'),
            "RepresentationID" => out.push_str(id),
            "Bandwidth" => out.push_str(bw),
            "Number" => out.push_str(&number.to_string()),
            "Time" => out.push_str(&time.to_string()),
            formatted => {
                let (var, width) = formatted
                    .split_once("%0")
                    .ok_or_else(super::super::unsupported)?;
                let width = uint(width.strip_suffix('d').ok_or_else(bad)?)?;
                if !(1..=16).contains(&width) {
                    return Err(limit());
                }
                let value = match var {
                    "Number" => number,
                    "Time" => time,
                    "Bandwidth" => uint(bw)?,
                    _ => return Err(super::super::unsupported()),
                };
                out.push_str(&format!("{value:0width$}", width = width as usize));
            }
        };
        r = tail;
        if out.len() > 8192 {
            return Err(limit());
        }
    }
    out.push_str(r);
    Ok(out)
}
pub(super) fn parse(base: &Url, text: &str, budget: &mut PlanBudget) -> Result<Manifest, Problem> {
    let doc = Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            nodes_limit: 30000,
            ..Default::default()
        },
    )
    .map_err(|_| bad())?;
    let root = doc.root_element();
    if !root.has_tag_name("MPD") {
        return Err(bad());
    }
    if root
        .descendants()
        .any(|n| n.has_tag_name("ContentProtection"))
    {
        return Err(super::super::protected());
    }
    if root.attribute("type").is_some_and(|s| s != "static")
        || root.descendants().any(|n| {
            n.has_tag_name("SegmentBase")
                || n.has_tag_name("SegmentTimeline")
                    && n.parent_element()
                        .is_some_and(|p| p.has_tag_name("SegmentList"))
                || n.attributes()
                    .any(|a| a.namespace() == Some("http://www.w3.org/1999/xlink"))
        })
    {
        return Err(super::super::unsupported());
    }
    let mut periods = root.children().filter(|n| n.has_tag_name("Period"));
    let period = periods.next().ok_or_else(bad)?;
    if periods.next().is_some() {
        return Err(super::super::unsupported());
    }
    let length = period
        .attribute("duration")
        .or(root.attribute("mediaPresentationDuration"))
        .map(duration)
        .transpose()?;
    let base = subbase(&subbase(base, root)?, period)?;
    let mut tracks = vec![];
    let mut count = 0;
    for a in period
        .children()
        .filter(|n| n.has_tag_name("AdaptationSet"))
    {
        let ab = subbase(&base, a)?;
        for rep in a.children().filter(|n| n.has_tag_name("Representation")) {
            let rb = subbase(&ab, rep)?;
            let id = rep.attribute("id").unwrap_or("");
            let bw = rep.attribute("bandwidth").unwrap_or("");
            let kind = rep
                .attribute("contentType")
                .or(a.attribute("contentType"))
                .or_else(|| {
                    rep.attribute("mimeType")
                        .or(a.attribute("mimeType"))
                        .and_then(|v| v.split('/').next())
                })
                .unwrap_or("all");
            let kind = match kind {
                "text" | "application" => "subtitle",
                "video" => "video",
                "audio" => "audio",
                _ => "all",
            };
            let tag = |name| {
                child(rep, name)
                    .or_else(|| child(a, name))
                    .or_else(|| child(period, name))
            };
            let mut segs = vec![];
            if let Some(n) = tag("SegmentList") {
                let scale = uint(n.attribute("timescale").unwrap_or("1"))?;
                if scale == 0 {
                    return Err(bad());
                }
                let duration = n
                    .attribute("duration")
                    .map(uint)
                    .transpose()?
                    .map(|x| x.saturating_mul(1000) / scale);
                let init = child(n, "Initialization")
                    .map(|i| {
                        Ok(Resource {
                            url: match i.attribute("sourceURL") {
                                Some(s) => link(&rb, s)?,
                                None => rb.clone(),
                            },
                            range: br(i.attribute("range"))?,
                        })
                    })
                    .transpose()?;
                let urls: Vec<_> = n
                    .children()
                    .filter(|n| n.has_tag_name("SegmentURL"))
                    .collect();
                if urls.is_empty() || urls.len() > MAX_SEGMENTS {
                    return Err(limit());
                }
                let dur = duration
                    .or_else(|| length.map(|ms| ms / urls.len() as u64))
                    .unwrap_or(0);
                for (i, s) in urls.into_iter().enumerate() {
                    let url = match s.attribute("media") {
                        Some(v) => link(&rb, v)?,
                        None => rb.clone(),
                    };
                    budget.push_segment(
                        &mut segs,
                        Segment {
                            sequence: i as u64,
                            period: 0,
                            init: init.clone(),
                            resource: Resource {
                                url,
                                range: br(s.attribute("mediaRange"))?,
                            },
                            key: None,
                            init_key: None,
                            duration_ms: dur,
                            gap: false,
                        },
                    )?;
                }
            } else if let Some(n) = tag("SegmentTemplate") {
                let ancestor = child(a, "SegmentTemplate");
                let attr = |k| {
                    n.attribute(k)
                        .or_else(|| ancestor.and_then(|node| node.attribute(k)))
                };
                let scale = uint(attr("timescale").unwrap_or("1"))?;
                let start = uint(attr("startNumber").unwrap_or("1"))?;
                if scale == 0 {
                    return Err(bad());
                }
                let media = attr("media").ok_or_else(bad)?;
                let init = attr("initialization")
                    .map(|s| {
                        Ok(Resource {
                            url: link(&rb, &template(s, id, bw, start, 0)?)?,
                            range: None,
                        })
                    })
                    .transpose()?;
                let mut times = vec![];
                let mut time = 0u64;
                if let Some(tl) = child(n, "SegmentTimeline")
                    .or_else(|| ancestor.and_then(|n| child(n, "SegmentTimeline")))
                {
                    for s in tl.children().filter(|x| x.has_tag_name("S")) {
                        let dur = uint(s.attribute("d").ok_or_else(bad)?)?;
                        if dur == 0 {
                            return Err(bad());
                        }
                        if let Some(t) = s.attribute("t") {
                            time = uint(t)?;
                        }
                        let repeats = uint(s.attribute("r").unwrap_or("0"))
                            .map_err(|_| super::super::unsupported())?;
                        if repeats >= MAX_SEGMENTS as u64
                            || times.len() + repeats as usize >= MAX_SEGMENTS
                        {
                            return Err(limit());
                        }
                        for _ in 0..=repeats {
                            times.push((time, dur));
                            time = time.checked_add(dur).ok_or_else(bad)?;
                        }
                    }
                } else {
                    let d = uint(attr("duration").ok_or_else(bad)?)?;
                    if d == 0 {
                        return Err(bad());
                    }
                    let total = length
                        .ok_or_else(bad)?
                        .checked_mul(scale)
                        .ok_or_else(bad)?
                        .div_ceil(1000);
                    let count = total.div_ceil(d);
                    if count > MAX_SEGMENTS as u64 {
                        return Err(limit());
                    }
                    for i in 0..count {
                        times.push((i * d, d));
                    }
                }
                for (i, (t, d)) in times.into_iter().enumerate() {
                    let num = start.checked_add(i as u64).ok_or_else(bad)?;
                    let url = link(&rb, &template(media, id, bw, num, t)?)?;
                    budget.push_segment(
                        &mut segs,
                        Segment {
                            sequence: num,
                            period: 0,
                            init: init.clone(),
                            resource: Resource { url, range: None },
                            key: None,
                            init_key: None,
                            duration_ms: d.checked_mul(1000).ok_or_else(bad)? / scale,
                            gap: false,
                        },
                    )?;
                }
            } else {
                return Err(super::super::unsupported());
            }
            if segs.is_empty() {
                return Err(bad());
            }
            count += segs.len();
            if tracks.len() >= 64 || count > MAX_SEGMENTS {
                return Err(limit());
            }
            let d = track(
                format!("dash-{}", tracks.len()),
                kind,
                format!("{kind} {id} {bw}"),
                a.attribute("lang").map(String::from),
            )?;
            budget.push_track(
                &mut tracks,
                Track {
                    descriptor: d,
                    playlist: None,
                    segments: segs,
                },
            )?;
        }
    }
    if tracks.is_empty() {
        return Err(bad());
    }
    Ok(Manifest {
        kind: "dash",
        live: false,
        refresh: 0,
        tracks,
    })
}
