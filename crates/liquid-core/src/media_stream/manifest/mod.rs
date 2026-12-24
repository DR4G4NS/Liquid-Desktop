use super::{bad, limit};
use liquid_protocol::{
    Problem,
    media_stream::{MediaManifest, MediaTrack},
};
use url::Url;
mod dash;
mod hls;
pub(super) const MAX_SEGMENTS: usize = 4096;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Resource {
    pub url: Url,
    pub range: Option<(u64, u64)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key {
    pub url: Url,
    pub iv: [u8; 16],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Segment {
    pub sequence: u64,
    pub period: u64,
    pub init: Option<Resource>,
    pub resource: Resource,
    pub key: Option<Key>,
    pub init_key: Option<Key>,
    pub duration_ms: u64,
    pub gap: bool,
}
#[derive(Clone, Debug)]
pub(super) struct Track {
    pub descriptor: MediaTrack,
    pub playlist: Option<Url>,
    pub segments: Vec<Segment>,
}
pub(super) struct Manifest {
    pub kind: &'static str,
    pub live: bool,
    pub refresh: u64,
    pub tracks: Vec<Track>,
}
impl Manifest {
    pub fn public(&self) -> MediaManifest {
        MediaManifest {
            kind: self.kind.into(),
            live: (self.kind != "hls-master").then_some(self.live),
            tracks: self.tracks.iter().map(|t| t.descriptor.clone()).collect(),
        }
    }
}
/// Tracks the expanded retained plan, including repeated absolute resource
/// URLs and slack for vector growth. The same allowance follows master/child
/// requests so the number of renditions cannot multiply the per-plan ceiling.
pub(super) struct PlanBudget {
    remaining: usize,
    segments: usize,
}
impl Default for PlanBudget {
    fn default() -> Self {
        Self {
            remaining: 8 << 20,
            segments: MAX_SEGMENTS,
        }
    }
}
impl PlanBudget {
    fn take(&mut self, n: usize) -> Result<(), Problem> {
        self.remaining = self.remaining.checked_sub(n).ok_or_else(limit)?;
        Ok(())
    }
    fn push_segment(&mut self, dst: &mut Vec<Segment>, entry: Segment) -> Result<(), Problem> {
        self.segments = self.segments.checked_sub(1).ok_or_else(limit)?;
        let size = 2 * std::mem::size_of::<Segment>()
            + entry.resource.url.as_str().len()
            + entry.init.as_ref().map_or(0, |r| r.url.as_str().len())
            + entry.key.as_ref().map_or(0, |r| r.url.as_str().len())
            + entry.init_key.as_ref().map_or(0, |r| r.url.as_str().len());
        self.take(size)?;
        dst.push(entry);
        Ok(())
    }
    fn push_track(&mut self, dst: &mut Vec<Track>, track: Track) -> Result<(), Problem> {
        let d = &track.descriptor;
        let size = 2 * std::mem::size_of::<Track>()
            + d.id.len()
            + d.kind.len()
            + d.label.len()
            + d.language.as_ref().map_or(0, String::len)
            + track.playlist.as_ref().map_or(0, |u| u.as_str().len());
        self.take(size)?;
        dst.push(track);
        Ok(())
    }
}
pub(super) fn parse(url: &Url, bytes: &[u8]) -> Result<Manifest, Problem> {
    parse_with_budget(url, bytes, &mut PlanBudget::default())
}
pub(super) fn parse_with_budget(
    url: &Url,
    bytes: &[u8],
    budget: &mut PlanBudget,
) -> Result<Manifest, Problem> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| bad())?
        .trim_start_matches('\u{feff}')
        .trim_start();
    if text.starts_with("#EXTM3U") {
        hls::parse(url, text, budget)
    } else {
        dash::parse(url, text, budget)
    }
}
fn link(base: &Url, relative: &str) -> Result<Url, Problem> {
    if relative.is_empty() || relative.len() > 8192 || relative.chars().any(char::is_control) {
        return Err(bad());
    }
    let u = base.join(relative).map_err(|_| bad())?;
    if u.as_str().len() > 8192
        || !matches!(u.scheme(), "http" | "https")
        || u.origin() != base.origin()
        || u.username() != ""
        || u.password().is_some()
        || u.fragment().is_some()
    {
        return Err(super::unsupported());
    }
    Ok(u)
}
fn track(
    id: String,
    kind: &str,
    label: String,
    language: Option<String>,
) -> Result<MediaTrack, Problem> {
    if id.len() > 128
        || label.len() > 256
        || language.as_ref().is_some_and(|v| v.len() > 32)
        || id.chars().chain(label.chars()).any(char::is_control)
    {
        return Err(limit());
    }
    Ok(MediaTrack {
        id,
        kind: kind.into(),
        label,
        language,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> Url {
        Url::parse("https://media.example/set/manifest").unwrap()
    }
    #[test]
    fn hls_keys_ranges_and_discontinuities_remain_attached_to_each_sequence() {
        let s=b"#EXTM3U\n#EXT-X-MEDIA-SEQUENCE:80\n#EXT-X-KEY:METHOD=AES-128,URI=\"k1\"\n#EXT-X-BYTERANGE:192@1000\n#EXTINF:1.25,\nfile\n#EXT-X-DISCONTINUITY\n#EXT-X-KEY:METHOD=AES-128,URI=\"k2\",IV=0x01\n#EXT-X-BYTERANGE:128\n#EXTINF:2,\nfile\n#EXT-X-ENDLIST\n";
        let m = parse(&base(), s).unwrap();
        let e = &m.tracks[0].segments;
        assert!(!m.live);
        assert_eq!(e[0].sequence, 80);
        assert_eq!(e[1].duration_ms, 2000);
        assert_eq!(e[1].period, 1);
        assert_eq!(e[0].key.as_ref().unwrap().iv, 80u128.to_be_bytes());
        assert_eq!(e[1].key.as_ref().unwrap().iv, 1u128.to_be_bytes());
        assert_eq!(e[1].resource.range, Some((1192, 128)));
        assert_ne!(
            e[0].key.as_ref().unwrap().url,
            e[1].key.as_ref().unwrap().url
        );
    }
    #[test]
    fn unrelated_ranges_drm_partial_and_foreign_origins_fail_closed() {
        for s in [
            "#EXT-X-BYTERANGE:16\n#EXTINF:1,\nfile",
            "#EXT-X-KEY:METHOD=SAMPLE-AES,URI=\"k\"\n#EXTINF:1,\nfile",
            "#EXTINF:1,\nhttps://other.example/private",
            "#EXTINF:1,\nblob:https://media.example/opaque",
            "#EXT-X-PART:DURATION=1,URI=\"a\"",
            "#EXT-X-BYTERANGE:16@8\n#EXTINF:1,\none\n#EXT-X-BYTERANGE:16\n#EXTINF:1,\ntwo",
        ] {
            assert!(
                parse(&base(), format!("#EXTM3U\n{s}\n").as_bytes()).is_err(),
                "{s}"
            );
        }
    }
    #[test]
    fn dash_timeline_template_and_initialization_use_correct_indices() {
        let m=parse(&base(),br#"<MPD type="static"><Period><AdaptationSet contentType="audio"><SegmentTemplate timescale="10" startNumber="7" initialization="init-$RepresentationID$" media="$Time$-$Number$"><SegmentTimeline><S t="10" d="5" r="2"/></SegmentTimeline></SegmentTemplate><Representation id="opus"/></AdaptationSet></Period></MPD>"#).unwrap();
        let e = &m.tracks[0].segments;
        assert_eq!(e.len(), 3);
        assert_eq!(e[2].sequence, 9);
        assert_eq!(e[2].resource.url.path(), "/set/20-9");
        assert_eq!(e[0].init.as_ref().unwrap().url.path(), "/set/init-opus");
        assert_eq!(e[1].duration_ms, 500);
    }
    #[test]
    fn repeated_uris_cannot_expand_hls_or_multiple_child_plans_past_the_budget() {
        let base = base();
        let long = "a".repeat(3900);
        let manifest = format!(
            "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"{long}\",IV=0x01\n#EXT-X-MAP:URI=\"{long}\"\n{}#EXT-X-ENDLIST\n",
            "#EXTINF:1,\npart\n".repeat(400)
        );
        let mut budget = PlanBudget::default();
        assert!(parse_with_budget(&base, manifest.as_bytes(), &mut budget).is_ok());
        assert!(
            matches!(parse_with_budget(&base,manifest.as_bytes(),&mut budget),Err(e) if e.code=="media_limit")
        );
        let text = format!(
            r#"<MPD><Period><AdaptationSet><Representation id="a"><SegmentTemplate media="fragment-$Number$" initialization="{long}"><SegmentTimeline><S d="3" r="4094"/></SegmentTimeline></SegmentTemplate></Representation></AdaptationSet></Period></MPD>"#
        );
        assert!(matches!(parse(&base,text.as_bytes()),Err(e) if e.code=="media_limit"));
    }
    #[test]
    fn dash_drm_dynamic_and_unbounded_repeat_are_explicitly_rejected() {
        for text in [
            r#"<MPD type="dynamic"/>"#,
            r#"<MPD><ContentProtection/></MPD>"#,
            r#"<MPD><Period><AdaptationSet><Representation><SegmentTemplate media="foo"><SegmentTimeline><S d="1" r="999999999"/></SegmentTimeline></SegmentTemplate></Representation></AdaptationSet></Period></MPD>"#,
        ] {
            assert!(parse(&base(), text.as_bytes()).is_err());
        }
    }
}
