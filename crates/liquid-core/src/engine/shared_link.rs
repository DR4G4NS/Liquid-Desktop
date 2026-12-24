//! Public single-file links. The engine owns all requests, redirect limits and
//! byte accounting. A landing page is never itself a successful download.
use super::hosting::{is_html, unavailable};
use base64::{Engine as _, engine::general_purpose};
use html5ever::tokenizer::{
    BufferQueue, StartTag, TagToken, Token, TokenSink, TokenSinkResult, Tokenizer, states::RawKind,
};
use liquid_protocol::{Problem, storage::MAX_HTTP_URL_BYTES};
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE, HeaderMap};
use url::Url;

pub(super) enum SharedLink {
    MediaFire { key: String },
    Dropbox,
    Microsoft(super::microsoft::Microsoft),
    GoFile(super::gofile::GoFile),
    OneFichier(super::onefichier::OneFichier),
    GoogleDrive { id: String },
    Pixeldrain { endpoint: String },
    GitHubBlob { endpoint: String },
}

impl SharedLink {
    pub(super) fn parse(url: &Url) -> Result<Option<(Self, Url)>, Problem> {
        let host = url.host_str().unwrap_or_default();
        let path = url.path();
        let (link, mut target) = match host {
            "mediafire.com" | "www.mediafire.com" | "m.mediafire.com" => {
                if path.starts_with("/folder/") {
                    return Err(folder());
                }
                let Some(key) = mediafire_key(url) else {
                    return Ok(None);
                };
                let key = token(key)?;
                // The short, legacy and preview URLs all identify the same
                // public page. Never send a user-supplied query to another host.
                let target = if path.starts_with("/file/") || path.starts_with("/file_premium/") {
                    url.clone()
                } else {
                    Url::parse(&format!("https://www.mediafire.com/file/{key}"))
                        .map_err(|_| invalid())?
                };
                (Self::MediaFire { key }, target)
            }
            host if mediafire_cdn(host) => {
                let key = token(cdn_key(url).ok_or_else(invalid)?)?;
                (Self::MediaFire { key }, url.clone())
            }
            "dropbox.com" | "www.dropbox.com" => {
                if path.starts_with("/scl/fo/") || path.starts_with("/sh/") {
                    return Err(folder());
                }
                let Some(file) = path
                    .strip_prefix("/scl/fi/")
                    .or_else(|| path.strip_prefix("/s/"))
                else {
                    return Ok(None);
                };
                if file.is_empty() || file.starts_with('/') {
                    return Err(invalid());
                }
                // https://help.dropbox.com/share/force-download
                // Keep the share's rlkey and other parameters, replacing both
                // preview modes and duplicate download flags with one dl=1.
                // Decode only to recognize the flags. Re-serializing every
                // query pair would change signed values and bare parameters.
                let query = url
                    .query()
                    .into_iter()
                    .flat_map(|query| query.split('&'))
                    .filter(|part| {
                        !part.is_empty()
                            && !url::form_urlencoded::parse(part.as_bytes())
                                .next()
                                .is_some_and(|(key, _)| matches!(key.as_ref(), "dl" | "raw"))
                    })
                    .chain(["dl=1"])
                    .collect::<Vec<_>>()
                    .join("&");
                let mut target = url.clone();
                target.set_query(Some(&query));
                (Self::Dropbox, target)
            }
            "pixeldrain.com" if path.starts_with("/u/") => {
                // https://pixeldrain.com/api · GET /file/{id}?download
                // The API can return a ZIP for comma-separated IDs. Only
                // accept a single ID and leave access challenges to the user.
                let id = &path[3..];
                let id = token(id.strip_suffix('/').unwrap_or(id))?;
                let target = Url::parse(&format!("https://pixeldrain.com/api/file/{id}?download"))
                    .map_err(|_| invalid())?;
                (
                    Self::Pixeldrain {
                        endpoint: target.to_string(),
                    },
                    target,
                )
            }
            "archive.org"
                if url.port().is_none()
                    && url.query().is_none()
                    && path.strip_prefix("/details/").is_some_and(|rest| {
                        let id = rest.strip_suffix('/').unwrap_or(rest);
                        !id.is_empty() && !id.contains('/')
                    }) =>
            {
                return Err(Problem::new(
                    "archive_file_required",
                    "El enlace de Internet Archive abre una colección",
                    "Pega el enlace de un archivo o elige Colección en Enlaces",
                ));
            }
            "github.com" => {
                let mut segments = path.trim_start_matches('/').splitn(4, '/');
                let (Some(owner), Some(repo), Some("blob")) =
                    (segments.next(), segments.next(), segments.next())
                else {
                    return Ok(None);
                };
                let rest = segments.next().ok_or_else(invalid)?;
                if [owner, repo].iter().any(|part| {
                    part.is_empty()
                        || !part.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_')
                        })
                }) || !rest.contains('/')
                    || rest.split('/').any(str::is_empty)
                {
                    return Err(invalid());
                }
                // The raw host serves a file directly. Keep the exact escaped
                // path and never forward the web view's query to another host.
                let target = Url::parse(&format!(
                    "https://raw.githubusercontent.com/{owner}/{repo}/{rest}"
                ))
                .map_err(|_| invalid())?;
                (
                    Self::GitHubBlob {
                        endpoint: target.to_string(),
                    },
                    target,
                )
            }
            "drive.google.com" => {
                if path.contains("/folders/") || path.starts_with("/folderview") {
                    return Err(folder());
                }
                let id = if let Some(file) = path.strip_prefix("/file/") {
                    let file = match file.strip_prefix("u/") {
                        Some(rest) => rest.split_once('/').ok_or_else(invalid)?.1,
                        None => file,
                    };
                    if query_value(url, "id")?.is_some() {
                        return Err(invalid());
                    }
                    let rest = file.strip_prefix("d/").ok_or_else(invalid)?;
                    token(rest.split('/').next().unwrap_or_default())?
                } else if matches!(path, "/open" | "/uc") {
                    token(&query_value(url, "id")?.ok_or_else(invalid)?)?
                } else {
                    return Ok(None);
                };
                let mut target =
                    Url::parse("https://drive.google.com/uc").map_err(|_| invalid())?;
                target
                    .query_pairs_mut()
                    .append_pair("export", "download")
                    .append_pair("id", &id);
                if let Some(key) = query_value(url, "resourcekey")? {
                    target
                        .query_pairs_mut()
                        .append_pair("resourcekey", &token(&key)?);
                }
                (Self::GoogleDrive { id }, target)
            }
            "drive.usercontent.google.com" if path == "/download" => {
                let id = token(&query_value(url, "id")?.ok_or_else(invalid)?)?;
                (Self::GoogleDrive { id }, url.clone())
            }
            _ => {
                if let Some((link, target)) = super::microsoft::Microsoft::parse(url)? {
                    (Self::Microsoft(link), target)
                } else if let Some((link, target)) = super::gofile::GoFile::parse(url)? {
                    (Self::GoFile(link), target)
                } else if let Some((link, target)) = super::onefichier::OneFichier::parse(url)? {
                    (Self::OneFichier(link), target)
                } else {
                    return Ok(None);
                }
            }
        };
        super::validate_url(url)?;
        if url.port().is_some() {
            return Err(invalid());
        }
        target.set_scheme("https").map_err(|_| invalid())?;
        target.set_fragment(None);
        if !link.allows(&target) {
            return Err(outside_scope());
        }
        Ok(Some((link, target)))
    }

    /// Check every Location before contacting it, including same-host moves.
    pub(super) fn allows(&self, url: &Url) -> bool {
        if url.scheme() != "https"
            || url.port().is_some()
            || url.fragment().is_some_and(|value| !value.is_empty())
            || super::validate_url(url).is_err()
        {
            return false;
        }
        let host = url.host_str().unwrap_or_default();
        match self {
            Self::MediaFire { key } => match host {
                "mediafire.com" | "www.mediafire.com" | "m.mediafire.com" => {
                    mediafire_key(url) == Some(key.as_str())
                }
                _ => mediafire_cdn(host) && cdn_key(url) == Some(key.as_str()),
            },
            Self::Microsoft(link) => link.allows(url),
            Self::GoFile(link) => link.allows(url),
            Self::OneFichier(link) => link.allows(url),
            Self::Dropbox => {
                matches!(
                    host,
                    "dropbox.com" | "www.dropbox.com" | "dl.dropboxusercontent.com"
                ) || host.ends_with(".dl.dropboxusercontent.com")
                    || (host.ends_with(".dropbox.com") && url.path().starts_with("/s/dl/"))
            }
            Self::GoogleDrive { id } => {
                matches!(
                    (host, url.path()),
                    ("drive.google.com", "/uc") | ("drive.usercontent.google.com", "/download")
                ) && query_value(url, "id").is_ok_and(|value| value.as_ref() == Some(id))
            }
            Self::Pixeldrain { endpoint } | Self::GitHubBlob { endpoint } => {
                url.as_str() == endpoint
            }
        }
    }

    pub(super) fn follow_html(&self, page: &Url, bytes: &[u8]) -> Result<Url, Problem> {
        if !self.allows(page) {
            return Err(outside_scope());
        }
        // Drive and Dropbox send files directly or via redirects. Never submit
        // forms for access, safety warnings, sign-in or CAPTCHA challenges.
        if !matches!(self, Self::MediaFire { .. })
            || mediafire_cdn(page.host_str().unwrap_or_default())
            || bytes.len() > 1024 * 1024
        {
            return Err(unavailable());
        }
        let html = std::str::from_utf8(bytes).map_err(|_| unavailable())?;
        let mut tokenizer = Tokenizer::new(DownloadButton::default(), Default::default());
        let mut queue = BufferQueue::default();
        queue.push_back(html.into());
        let _ = tokenizer.feed(&mut queue);
        tokenizer.end();
        let button = tokenizer.sink;
        if button.ambiguous {
            return Err(unavailable());
        }
        let href = button.href.ok_or_else(unavailable)?;
        let target = page.join(&href).map_err(|_| unavailable())?;
        if !mediafire_cdn(target.host_str().unwrap_or_default()) || !self.allows(&target) {
            return Err(outside_scope());
        }
        Ok(target)
    }

    /// Status and representation validation still belong to the transport.
    /// An error page can be a perfectly valid HTTP 200.
    pub(super) fn accepts_file(&self, url: &Url, headers: &HeaderMap) -> bool {
        if !self.allows(url)
            || is_html(headers)
            || (matches!(self, Self::MediaFire { .. })
                && !mediafire_cdn(url.host_str().unwrap_or_default()))
        {
            return false;
        }
        if let Self::OneFichier(link) = self {
            return link.accepts_file(url, headers);
        }
        if let Self::GoFile(link) = self {
            return link.accepts_file(url, headers);
        }
        let mut types = headers.get_all(CONTENT_TYPE).iter();
        if let Some(value) = types.next() {
            let Ok(value) = value.to_str() else {
                return false;
            };
            if value.contains(',') || types.next().is_some() {
                return false;
            }
            if let Self::Microsoft(link) = self
                && link.accepts_inline(url, value)
            {
                return true;
            }
            // GitHub's raw endpoint normally omits Content-Disposition.
            // Only that exact URL can provide an inline, typed file.
            if matches!(self, Self::GitHubBlob { .. }) {
                return value
                    .split(';')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .split_once('/')
                    .is_some_and(|(kind, subtype)| {
                        !kind.is_empty()
                            && !subtype.is_empty()
                            && !subtype.contains('/')
                            && !kind.contains(char::is_whitespace)
                            && !subtype.contains(char::is_whitespace)
                    });
            }
        } else if matches!(self, Self::GitHubBlob { .. }) {
            return false;
        }
        // A non-ASCII filename in the parameters need not invalidate the
        // ASCII disposition token. Don't decode or expose the filename here.
        let mut dispositions = headers.get_all(CONTENT_DISPOSITION).iter();
        dispositions.next().is_some_and(|value| {
            value
                .as_bytes()
                .split(|byte| *byte == b';')
                .next()
                .is_some_and(|kind| kind.trim_ascii().eq_ignore_ascii_case(b"attachment"))
        }) && dispositions.next().is_none()
    }
}

fn mediafire_key(url: &Url) -> Option<&str> {
    let mut parts = url.path_segments()?;
    match parts.next()? {
        "file" | "file_premium" | "view" | "download" => Some(parts.next().unwrap_or_default()),
        "" | "download.php" => {
            let first = url.query()?.split('&').next()?;
            Some(first.strip_prefix("quickkey=").unwrap_or(first))
        }
        _ => None,
    }
}

fn mediafire_cdn(host: &str) -> bool {
    host.strip_prefix("download")
        .and_then(|label| label.strip_suffix(".mediafire.com"))
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
}

fn cdn_key(url: &Url) -> Option<&str> {
    let mut parts = url.path_segments()?;
    parts.next_back().filter(|name| !name.is_empty())?;
    parts.next_back()
}

fn query_value(url: &Url, name: &str) -> Result<Option<String>, Problem> {
    let mut pairs = url.query_pairs().filter(|(key, _)| key == name);
    let value = pairs.next().map(|(_, value)| value.into_owned());
    if pairs.next().is_some() {
        return Err(invalid());
    }
    Ok(value)
}

fn token(text: &str) -> Result<String, Problem> {
    if !(1..=256).contains(&text.len())
        || !text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(invalid());
    }
    Ok(text.to_owned())
}

#[derive(Default)]
struct DownloadButton {
    href: Option<String>,
    ambiguous: bool,
}

impl TokenSink for DownloadButton {
    type Handle = ();

    fn process_token(&mut self, token: Token, _: u64) -> TokenSinkResult<()> {
        let TagToken(tag) = token else {
            return TokenSinkResult::Continue;
        };
        if tag.kind != StartTag {
            return TokenSinkResult::Continue;
        }
        match tag.name.as_ref() {
            "script" => return TokenSinkResult::RawData(RawKind::ScriptData),
            "style" | "iframe" | "xmp" | "noembed" | "noscript" | "noframes" => {
                return TokenSinkResult::RawData(RawKind::Rawtext);
            }
            "textarea" | "title" => return TokenSinkResult::RawData(RawKind::Rcdata),
            "plaintext" => return TokenSinkResult::Plaintext,
            "a" => (),
            _ => return TokenSinkResult::Continue,
        }
        let attr = |name: &str| {
            tag.attrs
                .iter()
                .find(|a| a.name.local.as_ref() == name)
                .map(|a| a.value.as_ref())
        };
        // Markers are independent of the localized text. Old pages used the
        // class pair without an id. Ordinary ads and share links are ignored.
        let classes = attr("class").unwrap_or_default();
        if attr("id") != Some("downloadButton")
            && !(attr("id").is_none()
                && classes.split_ascii_whitespace().any(|c| c == "input")
                && classes.split_ascii_whitespace().any(|c| c == "popsok"))
        {
            return TokenSinkResult::Continue;
        }
        let href = attr("data-scrambled-url")
            .filter(|data| !data.is_empty() && data.len() <= MAX_HTTP_URL_BYTES.div_ceil(3) * 4)
            .and_then(|data| {
                general_purpose::STANDARD
                    .decode(data)
                    .or_else(|_| general_purpose::STANDARD_NO_PAD.decode(data))
                    .ok()
            })
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .or_else(|| {
                attr("href")
                    .filter(|v| v.len() <= MAX_HTTP_URL_BYTES)
                    .map(str::to_owned)
            });
        if let Some(href) = href {
            self.ambiguous |= self.href.as_ref().is_some_and(|previous| previous != &href);
            self.href = Some(href);
        }
        TokenSinkResult::Continue
    }
}

pub(super) fn invalid() -> Problem {
    Problem::new(
        "shared_link_invalid",
        "El enlace de descarga no es válido",
        "Copia el enlace completo del archivo",
    )
}
pub(super) fn folder() -> Problem {
    Problem::new(
        "shared_link_folder",
        "El enlace abre una carpeta",
        "Copia el enlace de cada archivo que quieras descargar",
    )
}
fn outside_scope() -> Problem {
    Problem::new(
        "shared_link_scope",
        "El enlace no lleva al archivo compartido",
        "Copia un enlace nuevo desde el servicio original",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }
    fn parse(s: &str) -> (SharedLink, Url) {
        SharedLink::parse(&url(s)).unwrap().unwrap()
    }
    fn attachment() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_DISPOSITION,
            "Attachment; filename=\"test.txt\"".parse().unwrap(),
        );
        headers.insert(CONTENT_TYPE, "text/plain".parse().unwrap());
        headers
    }

    #[test]
    fn mediafire_uses_the_file_button_not_ads_script_text_or_the_page_itself() {
        let (link, page) = parse("https://www.mediafire.com/file/abc123/test.txt/file");
        let html = br#"
            <a href="https://download1.mediafire.com/ad/abc123/ads.txt">Download</a>
            <script>const ad = '<a id="downloadButton" href="//outside.invalid">';</script>
            <!-- <a id="downloadButton" href="//outside.invalid"> -->
            <A HREF="//download2292.mediafire.com/path/abc123/test.txt?a=1&amp;b=2"
               ID=downloadButton class='input popsok'>Descargar</A>"#;
        let file = link.follow_html(&page, html).unwrap();
        assert_eq!(
            file.as_str(),
            "https://download2292.mediafire.com/path/abc123/test.txt?a=1&b=2"
        );
        assert!(link.accepts_file(&file, &attachment()));
        assert!(!link.accepts_file(&page, &attachment()));
        assert!(link.follow_html(&file, html).is_err());
    }

    #[test]
    fn mediafire_short_preview_and_legacy_links_support_encoded_and_old_buttons() {
        let target = "https://download3.mediafire.com/t/abc123/test.txt";
        let encoded = general_purpose::STANDARD.encode(target);
        let button = format!(
            r#"<a id="downloadButton" data-scrambled-url="{encoded}" href="javascript:void(0)">"#
        );
        for original in [
            "http://mediafire.com/?abc123",
            "https://www.mediafire.com/download.php?abc123",
            "https://www.mediafire.com/download/abc123/test.txt",
            "https://www.mediafire.com/view/abc123/test.txt/file",
            "https://www.mediafire.com/file/abc123",
        ] {
            let (link, page) = parse(original);
            assert_eq!(page.as_str(), "https://www.mediafire.com/file/abc123");
            assert_eq!(
                link.follow_html(&page, button.as_bytes()).unwrap().as_str(),
                target
            );
            let legacy = format!("<a href='{target}' class='popsok input'>");
            assert_eq!(
                link.follow_html(&page, legacy.as_bytes()).unwrap().as_str(),
                target
            );
        }
    }

    #[test]
    fn mediafire_rejects_other_files_ambiguous_buttons_and_unsafe_targets() {
        let (link, page) = parse("https://www.mediafire.com/file/abc");
        for target in [
            "https://download1.mediafire.com.evil.invalid/tmp/abc/test.txt",
            "https://download1.mediafire.com/tmp/different/test.txt",
            "https://user@download1.mediafire.com/tmp/abc/test.txt",
            "https://download1.mediafire.com:8443/tmp/abc/test.txt",
            "http://download1.mediafire.com/tmp/abc/test.txt",
            "https://download1.other.mediafire.com/tmp/abc/test.txt",
            "https://127.0.0.1/tmp/abc/test.txt",
        ] {
            assert!(!link.allows(&url(target)));
            let html = format!("<a id='downloadButton' href='{target}?secret=private'>");
            let error = link.follow_html(&page, html.as_bytes()).unwrap_err();
            assert_eq!(error.code, "shared_link_scope");
            assert!(!error.to_string().contains("private"));
        }
        let ambiguous = br#"
            <a id="downloadButton" href="//download1.mediafire.com/t/abc/test.txt">
            <a id="downloadButton" href="//download2.mediafire.com/t/abc/test.txt">"#;
        assert!(link.follow_html(&page, ambiguous).is_err());
        assert!(
            link.follow_html(&page, b"<a id=downloadButton data-scrambled-url='!!!'>")
                .is_err()
        );
        assert!(
            link.follow_html(&page, &vec![b'x'; 1024 * 1024 + 1])
                .is_err()
        );
    }

    #[test]
    fn dropbox_replaces_preview_flags_and_preserves_the_share_key() {
        let (link, page) = parse(
            "https://www.dropbox.com/scl/fi/key/data.csv?dl=0&rlkey=A%2BB&raw=1&st=test&dl=1",
        );
        assert_eq!(page.query(), Some("rlkey=A%2BB&st=test&dl=1"));
        let (_, signed) =
            parse("https://dropbox.com/s/key/n?rlkey=a%2fb%20c%2B&t=~a+b&%64l=0&%72aw=1&bare&t=1");
        assert_eq!(
            signed.query(),
            Some("rlkey=a%2fb%20c%2B&t=~a+b&bare&t=1&dl=1")
        );
        let (_, legacy) = parse("http://dropbox.com/s/abc/data.csv");
        assert_eq!(legacy.as_str(), "https://dropbox.com/s/abc/data.csv?dl=1");
        let cdn = url("https://uc123.dl.dropboxusercontent.com/cd/token?dl=1#");
        assert!(link.accepts_file(&cdn, &attachment()));
        assert!(!link.allows(&url(
            "https://uc123.dl.dropboxusercontent.com.invalid/cd/token"
        )));
        assert!(
            link.follow_html(&page, b"<title>Dropbox - Error</title>")
                .is_err()
        );
    }

    #[test]
    fn pixeldrain_single_file_uses_only_the_documented_attachment_endpoint() {
        let (link, target) = parse("https://pixeldrain.com/u/AbcD12/?foo=private");
        assert_eq!(
            target.as_str(),
            "https://pixeldrain.com/api/file/AbcD12?download"
        );
        assert!(link.accepts_file(&target, &attachment()));
        assert!(!link.accepts_file(&target, &HeaderMap::new()));
        let mut headers = attachment();
        headers.insert(CONTENT_TYPE, "text/html; charset=utf-8".parse().unwrap());
        assert!(!link.accepts_file(&target, &headers));
        assert!(
            link.follow_html(&target, b"<form>challenge</form>")
                .is_err()
        );
        for other in [
            "http://pixeldrain.com/api/file/AbcD12?download",
            "https://pixeldrain.com/api/file/other?download",
            "https://pixeldrain.com/api/file/AbcD12/info",
            "https://pixeldrain.com.evil.invalid/api/file/AbcD12?download",
            "https://pixeldrain.com/u/AbcD12",
        ] {
            assert!(!link.allows(&url(other)));
        }
        for malformed in [
            "https://pixeldrain.com/u/",
            "https://pixeldrain.com/u/one,two",
            "https://pixeldrain.com/u/one%2Ctwo",
            "https://pixeldrain.com/u/one/two",
            "https://pixeldrain.com:8443/u/test",
            "https://user@pixeldrain.com/u/test",
        ] {
            assert!(SharedLink::parse(&url(malformed)).is_err());
        }
    }

    #[test]
    fn github_blob_keeps_the_path_and_accepts_only_typed_raw_content() {
        let (link, target) =
            parse("https://github.com/octo/test.repo/blob/main/a/b%20c.txt?raw=true&token=private");
        assert_eq!(
            target.as_str(),
            "https://raw.githubusercontent.com/octo/test.repo/main/a/b%20c.txt"
        );
        let mut headers = HeaderMap::new();
        assert!(!link.accepts_file(&target, &headers));
        headers.insert(CONTENT_TYPE, "text/plain; charset=utf-8".parse().unwrap());
        assert!(link.accepts_file(&target, &headers));
        for other in [
            "https://raw.githubusercontent.com/octo/test.repo/other/a/b%20c.txt",
            "https://raw.githubusercontent.com.invalid/octo/test.repo/main/a/b%20c.txt",
            "https://github.com/octo/test.repo/blob/main/a/b%20c.txt",
            "https://github.com/login",
        ] {
            assert!(!link.accepts_file(&url(other), &headers));
        }
        headers.append(CONTENT_TYPE, "application/octet-stream".parse().unwrap());
        assert!(!link.accepts_file(&target, &headers));
        for kind in ["", "text/html", "application/xhtml+xml", "text/", "unknown"] {
            headers.insert(CONTENT_TYPE, kind.parse().unwrap());
            assert!(!link.accepts_file(&target, &headers));
        }
        assert!(link.follow_html(&target, b"<html>Login</html>").is_err());
        for malformed in [
            "https://github.com/owner/repo/blob/main",
            "https://github.com/owner/repo/blob/main/",
            "https://github.com/owner/repo/blob//file",
            "https://github.com/owner%2Fother/repo/blob/main/file",
        ] {
            assert!(SharedLink::parse(&url(malformed)).is_err());
        }
    }

    #[test]
    fn drive_keeps_the_resource_key_and_file_identity_and_stops_on_warnings() {
        for path in [
            "file/d/ab-C_1/view",
            "file/u/0/d/ab-C_1/edit",
            "open?id=ab-C_1",
            "uc?id=ab-C_1",
        ] {
            let (link, page) = parse(&format!("https://drive.google.com/{path}"));
            assert_eq!(
                page.as_str(),
                "https://drive.google.com/uc?export=download&id=ab-C_1"
            );
            let cdn =
                url("https://drive.usercontent.google.com/download?id=ab-C_1&export=download");
            assert!(link.accepts_file(&cdn, &attachment()));
            assert!(!link.allows(&url(
                "https://drive.usercontent.google.com/download?id=other"
            )));
            assert!(!link.allows(&url("https://accounts.google.com/login")));
            assert!(
                link.follow_html(&cdn, b"<form id=download-form></form>")
                    .is_err()
            );
        }
        let (_, page) =
            parse("https://drive.google.com/file/d/abc/view?usp=sharing&resourcekey=0-xyz");
        assert_eq!(
            page.query(),
            Some("export=download&id=abc&resourcekey=0-xyz")
        );
        assert!(SharedLink::parse(&url("https://drive.google.com/open?id=abc&id=xyz")).is_err());
    }

    #[test]
    fn requests_for_files_reject_interstitials_and_folders_but_leave_other_origins_alone() {
        for page in [
            "https://archive.org/details/sample",
            "https://archive.org/details/sample/",
        ] {
            assert_eq!(
                SharedLink::parse(&url(page)).err().unwrap().code,
                "archive_file_required"
            );
        }
        for source in [
            "https://www.mediafire.com/folder/abc/demo",
            "https://drive.google.com/drive/u/0/folders/abc",
            "https://www.dropbox.com/scl/fo/abc/key",
        ] {
            assert_eq!(
                SharedLink::parse(&url(source)).err().unwrap().code,
                "shared_link_folder"
            );
        }
        for source in [
            "https://mediafire.com.example.org/file/abc",
            "https://notdropbox.com/s/test/data.csv",
            "https://example.org/file/d/abc/view",
            "https://pixeldrain.com/api/file/AbcD12/info",
            "https://pixeldrain.com.other.org/u/AbcD12",
            "https://github.com/octo/test/releases/download/v1/data.csv",
            "https://github.com/octo/test/tree/main",
            "https://raw.githubusercontent.com/octo/test/main/data.csv",
            "https://archive.org/download/sample/data.csv",
            "https://archive.org/metadata/sample",
            "https://archive.org/details/sample/data.csv",
            "https://archive.org.evil.invalid/details/sample",
        ] {
            assert!(SharedLink::parse(&url(source)).unwrap().is_none());
        }
        let (link, page) = parse("https://www.dropbox.com/s/key/data.csv");
        assert!(!link.accepts_file(&page, &HeaderMap::new()));
        let mut headers = attachment();
        headers.insert(CONTENT_TYPE, "TEXT/HTML; charset=utf-8".parse().unwrap());
        assert!(!link.accepts_file(&page, &headers));
        headers.append(CONTENT_TYPE, "application/octet-stream".parse().unwrap());
        assert!(!link.accepts_file(&page, &headers));
    }
}
