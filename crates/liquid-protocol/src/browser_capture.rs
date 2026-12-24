//! Browser/daemon handoff. A prepared offer has no job and cannot be started from a queue.
use crate::{JobState, Problem, Uuid, Verification};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const MAX_BROWSER_NUMBER: u64 = (1 << 53) - 1;
pub const MAX_CAPTURE_TICKETS: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureIdentity {
    pub binding_id: Uuid,
    pub capture_id: Uuid,
    pub browser_instance: Uuid,
    pub download_id: u64,
}

impl CaptureIdentity {
    pub fn valid(&self) -> bool {
        !self.binding_id.is_nil()
            && !self.capture_id.is_nil()
            && !self.browser_instance.is_nil()
            && self.download_id <= MAX_BROWSER_NUMBER
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureOffer {
    pub url: String,
    pub directory: PathBuf,
    pub filename: String,
    pub sha256: String,
    pub size: u64,
}

impl std::fmt::Debug for CaptureOffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CaptureOffer")
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// Format an already-redacted HTTP origin for display. Never render a query,
/// user info, path, fragment or an unrecognised URL scheme as a provider.
pub fn source_label(origin: &str) -> &str {
    let Some(authority) = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
    else {
        return "—";
    };
    let host = authority.split(['/', '?', '#']).next().unwrap_or_default();
    if host.is_empty() || host.contains('@') {
        return "—";
    }
    let host = host.strip_prefix("www.").unwrap_or(host);
    service_name(host).unwrap_or(host)
}

/// Only show the service name while editing. Never echo an arbitrary host,
/// path or query from a pasted URL outside its input.
pub fn public_service(input: &str) -> Option<&'static str> {
    if input.len() > 16_384 {
        return None;
    }
    let url = url::Url::parse(input).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    let host = url.host_str()?.trim_end_matches('.');
    service_name(host.strip_prefix("www.").unwrap_or(host))
}

/// Prepare a read-only collection form from a public landing page. This
/// performs no I/O. The user reviews the API URL before resolving it and
/// the daemon independently validates the origin and every returned file.
pub fn public_collection(input: &str) -> Option<String> {
    if input.len() > 8192 || input.contains(['\\', '\r', '\n', '\t']) {
        return None;
    }
    let url = url::Url::parse(input).ok()?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let segment = |s: &str| {
        !s.is_empty()
            && s.len() <= 255
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
    };
    let path = url.path().strip_suffix('/').unwrap_or(url.path());
    let mut parts = path.strip_prefix('/')?.split('/');
    match url.host_str()? {
        "archive.org" => {
            if parts.next()? != "details" {
                return None;
            }
            let id = parts.next()?;
            (segment(id)
                && id.len() <= 100
                && id.as_bytes()[0].is_ascii_alphanumeric()
                && parts.next().is_none())
            .then(|| url.to_string())
        }
        "github.com" => {
            let (owner, repo) = (parts.next()?, parts.next()?);
            if !segment(owner) || !segment(repo) || parts.next()? != "releases" {
                return None;
            }
            let revision = match parts.next()? {
                "latest" => "latest".to_owned(),
                "tag" => {
                    let tag = parts.next()?;
                    if !segment(tag) {
                        return None;
                    }
                    format!("tags/{tag}")
                }
                _ => return None,
            };
            parts
                .next()
                .is_none()
                .then(|| format!("https://api.github.com/repos/{owner}/{repo}/releases/{revision}"))
        }
        _ => None,
    }
}

pub fn service_name(host: &str) -> Option<&'static str> {
    Some(match host {
        "mediafire.com" | "m.mediafire.com" | "mfi.re" => "MediaFire",
        "drive.google.com" => "Google Drive",
        "mega.nz" | "mega.co.nz" | "mega.app" => "MEGA",
        "dropbox.com" => "Dropbox",
        "pixeldrain.com" => "Pixeldrain",
        "github.com" | "raw.githubusercontent.com" => "GitHub",
        "archive.org" => "Internet Archive",
        "1drv.ms" | "onedrive.live.com" => "OneDrive",
        _ if host.ends_with(".files.1drv.com") || host.ends_with(".files.live.com") => "OneDrive",
        "sharepoint.com" => "SharePoint",
        _ if host.ends_with(".sharepoint.com") => "SharePoint",
        "gofile.io" => "GoFile",
        _ if host.ends_with(".gofile.io") => "GoFile",
        "1fichier.com" => "1fichier",
        _ if host.ends_with(".1fichier.com") => "1fichier",
        _ => return None,
    })
}

/// A user-initiated picker or F3 may request the name of a public file.
/// The daemon validates the entire link before making a metadata request.
pub fn remote_filename_hint(input: &str) -> bool {
    if input.contains('#') {
        return mega_link(input);
    }
    if input.len() > 8192 {
        return false;
    }
    let Ok(url) = url::Url::parse(input) else {
        return false;
    };
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    match url.host_str().unwrap_or_default() {
        "1drv.ms" => url.path() != "/" && !url.path().starts_with("/f/"),
        host if host == "onedrive.live.com" || host.ends_with(".sharepoint.com") => {
            url.path().starts_with("/:") && !url.path().starts_with("/:f:/")
        }
        "1fichier.com" | "www.1fichier.com" => url.path() == "/" && url.query().is_some(),
        _ => false,
    }
}
pub fn mega_link(input: &str) -> bool {
    input.len() <= 8192
        && url::Url::parse(input.trim()).is_ok_and(|url| {
            let host = url.host_str().unwrap_or_default().trim_end_matches('.');
            matches!(
                host.strip_prefix("www.").unwrap_or(host),
                "mega.nz" | "mega.co.nz" | "mega.app"
            ) && (url.path() == "/"
                || url.path().starts_with("/file/")
                || url.path().starts_with("/folder/"))
        })
}

/// A hint for a file picker, never an authorization to write. A MediaFire
/// page often puts a literal /file after the name. Credentials and keys
/// must never become a local filename. Reject deceptive direction overrides.
pub fn suggested_filename(input: &str) -> Option<String> {
    if input.len() > 16_384 || input.contains(['\\', '\r', '\n', '\0', '\t']) {
        return None;
    }
    let url = url::Url::parse(input.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let mut path = url.path_segments()?;
    let host = url.host_str()?.trim_end_matches('.');
    let host = host.strip_prefix("www.").unwrap_or(host);
    let segment = match host {
        "mediafire.com" | "m.mediafire.com" => {
            let parts = path.collect::<Vec<_>>();
            match parts.as_slice() {
                ["file" | "download" | "view", _, "file"]
                | ["file" | "download" | "view", _, "file", ""] => return None,
                ["file" | "download" | "view", _, name]
                | ["file" | "download" | "view", _, name, "file" | ""]
                | ["file" | "download" | "view", _, name, "file", ""] => *name,
                _ => return None,
            }
        }
        // A handle, /view or /uc is not a name for the user's file.
        "mega.nz" | "mega.co.nz" | "mega.app" | "drive.google.com" | "mfi.re"
        | "pixeldrain.com" => return None,
        _ if service_name(host) == Some("GoFile") => match path.collect::<Vec<_>>().as_slice() {
            ["download", "direct" | "web", _, name] => *name,
            _ => return None,
        },
        _ if matches!(
            service_name(host),
            Some("OneDrive" | "SharePoint" | "1fichier")
        ) =>
        {
            // The last component can be a bearer token, not a file name.
            return None;
        }
        _ => path.next_back()?,
    };
    decoded_filename(segment)
}

/// Decode a single leaf only after the caller has excluded credentials and IDs.
pub fn decoded_filename(segment: &str) -> Option<String> {
    let name = percent_encoding::percent_decode_str(segment)
        .decode_utf8()
        .ok()?;
    if !valid_filename(&name) {
        return None;
    }
    Some(name.into_owned())
}

pub fn valid_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 240
        && !name.starts_with(['.', ' '])
        && !name.chars().any(|ch| {
            matches!(
                ch, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                    | '\u{2066}'..='\u{2069}' | '\u{feff}'
            )
        })
        && !name.ends_with([' ', '.'])
        && !name
            .chars()
            .any(|c| c.is_control() || "/\\:<>|\"?*".contains(c))
        && !crate::file_identity::is_windows_reserved_name(name)
}

pub fn invalid() -> Problem {
    Problem::new(
        "capture_invalid",
        "La oferta del navegador no es válida",
        "Continúa la descarga en el navegador",
    )
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum CaptureAction {
    Offer { offer: CaptureOffer },
    Start { browser_paused: bool },
    Status,
    Release,
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapturePhase {
    Absent,
    Prepared,
    Starting,
    Active,
    Releasing,
    Released,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureJob {
    pub id: Uuid,
    pub state: JobState,
    pub verification: Verification,
    pub local_sha256: Option<String>,
    pub expected_sha256: Option<String>,
    pub received: u64,
    pub total: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureStatus {
    pub identity: CaptureIdentity,
    pub phase: CapturePhase,
    pub job: Option<CaptureJob>,
}

#[cfg(test)]
mod filename_hint_tests {
    use super::{source_label, suggested_filename};

    #[test]
    fn service_labels_do_not_disclose_links_or_label_lookalike_hosts() {
        assert_eq!(
            source_label("https://github.com/a/b/blob/main/demo"),
            "GitHub"
        );
        assert_eq!(
            source_label("https://pixeldrain.com/u/abcd?token=private"),
            "Pixeldrain"
        );
        assert_eq!(
            source_label("https://archive.org/download/item"),
            "Internet Archive"
        );
        assert_eq!(
            source_label("https://archive.org.test/#key"),
            "archive.org.test"
        );
        assert_eq!(source_label("https://user:pass@example.org/"), "—");
        assert_eq!(source_label("ftp://user:pass@example.org/"), "—");
    }

    #[test]
    fn hosted_names_hide_share_ids_and_recognize_only_service_hosts() {
        for (source, name) in [
            ("https://1drv.ms/b/c/abcdef/do-not-echo?e=key", "OneDrive"),
            (
                "https://onedrive.live.com/:x:/g/personal/id/token",
                "OneDrive",
            ),
            (
                "https://tenant.sharepoint.com/:b:/s/site/token",
                "SharePoint",
            ),
            ("https://gofile.io/d/secret", "GoFile"),
            ("https://1fichier.com/?secret", "1fichier"),
            ("https://o-7.1fichier.com/private", "1fichier"),
        ] {
            assert_eq!(source_label(source), name);
            assert_eq!(super::public_service(source), Some(name));
            assert_eq!(suggested_filename(source), None);
        }
        assert_eq!(
            suggested_filename(
                "https://cold-eu-agl-1.gofile.io/download/direct/id/hello%20world.txt?key=secret"
            )
            .as_deref(),
            Some("hello world.txt")
        );
        for host in [
            "go.gofile.io.test",
            "1drv.ms.test",
            "fakesharepoint.com",
            "x1fichier.com",
        ] {
            assert_eq!(super::public_service(&format!("https://{host}/")), None);
        }
    }

    #[test]
    fn name_lookup_is_explicit_and_restricted_to_public_file_pages() {
        for s in [
            "https://1drv.ms/x/c/id/token",
            "https://a.sharepoint.com/:b:/s/site/token",
            "https://1fichier.com/?id123456",
        ] {
            assert!(super::remote_filename_hint(s));
        }
        for s in [
            "https://1drv.ms/f/c/id/token",
            "https://a.sharepoint.com/:f:/s/site/token",
            "http://1fichier.com/?id123456",
            "https://1drv.ms.evil.test/x",
            "https://a.sharepoint.com:4040/:b:/s/site/token",
            "https://user@1drv.ms/x/c/id/token",
            "https://gofile.io/d/abc",
            "https://1fichier.com/hlp.html",
        ] {
            assert!(!super::remote_filename_hint(s));
        }
        assert_eq!(super::decoded_filename("subdir%2Ffile.txt"), None);
        assert_eq!(
            super::decoded_filename("report%20Q2.pdf").as_deref(),
            Some("report Q2.pdf")
        );
    }

    #[test]
    fn only_unambiguous_public_landing_pages_prepare_a_collection() {
        for (page, target) in [
            (
                "https://archive.org/details/xfetch",
                "https://archive.org/details/xfetch",
            ),
            (
                "https://github.com/a/b/releases/tag/v1.2-rc",
                "https://api.github.com/repos/a/b/releases/tags/v1.2-rc",
            ),
            (
                "https://github.com/a/b/releases/latest/",
                "https://api.github.com/repos/a/b/releases/latest",
            ),
        ] {
            assert_eq!(super::public_collection(page).as_deref(), Some(target));
            for suffix in ["?key=secret", "#secret", "/another"] {
                assert_eq!(super::public_collection(&format!("{page}{suffix}")), None);
            }
        }
        for file in [
            "http://archive.org/details/xfetch",
            "https://archive.org/download/xfetch/file",
            "https://github.com/a/b/releases/download/v1/file",
            "https://github.com/a/b/blob/main/file",
            "https://github.com/a/b/releases/tag/a%2Fb",
            "https://user@github.com/a/b/releases/latest",
            "https://archive.org.test/details/id",
            "https://github.com:8443/a/b/releases/latest",
        ] {
            assert_eq!(super::public_collection(file), None);
        }
    }

    #[test]
    fn service_hint_never_reprints_an_unrecognised_source() {
        assert_eq!(
            super::public_service("https://www.DropBox.com/s/a?key=b"),
            Some("Dropbox")
        );
        for url in [
            "https://github.com.invalid/x",
            "https://name@mega.nz/",
            "https://secret.other/",
            "https://drive.google.com:99",
            "file:///data",
        ] {
            assert_eq!(super::public_service(url), None);
        }
    }

    #[test]
    fn picker_suggests_only_the_decoded_leaf() {
        assert_eq!(
            suggested_filename(
                "https://origin.invalid/subdir/Gu%C3%ADa%20de%20viaje.pdf?download=secret#hash"
            )
            .as_deref(),
            Some("Guía de viaje.pdf")
        );
        assert_eq!(
            suggested_filename("http://example.test/音楽.mp3").as_deref(),
            Some("音楽.mp3")
        );
    }

    #[test]
    fn shared_links_never_offer_a_handle_key_or_control_path() {
        assert_eq!(
            suggested_filename("https://www.mediafire.com/file/abcd/Mi%20libro.pdf/file?d=1")
                .as_deref(),
            Some("Mi libro.pdf")
        );
        for url in [
            "https://mediafire.com/file/token/..%2Fetc/file",
            "https://mediafire.com/file/token/file/",
            "https://mega.nz/file/abcdefgh#key",
            "https://mega.co.nz/#!abcdefgh!key",
            "https://drive.google.com/file/d/private/view",
            "https://pixeldrain.com/u/abcd1234",
            "https://pixeldrain.com/api/file/abcd1234",
        ] {
            assert_eq!(suggested_filename(url), None);
        }
    }

    #[test]
    fn picker_does_not_offer_an_invalid_or_disguised_path() {
        for text in [
            "https://example.invalid/?name=private.zip",
            "https://example.invalid/%2Ehidden",
            "file:///file.txt",
            "https://example.invalid/NUL.txt",
            "https://name:pass@example.invalid/a",
            "https://example.invalid/a%2Fb",
            "https://example.invalid/a%5Cb",
            "https://example.invalid/%FF",
            "https://example.invalid/a%0Db.txt",
            "https://example.invalid/%E2%80%AEtxt.exe",
            "https://example.invalid/secret.txt%3Adata",
            "https://example.invalid/a\nb.txt",
        ] {
            assert_eq!(suggested_filename(text), None);
        }
        assert_eq!(suggested_filename(&"a".repeat(16_385)), None);
    }
}
