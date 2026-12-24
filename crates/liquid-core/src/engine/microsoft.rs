//! Anonymous, single-file Microsoft sharing links. The public front end
//! sets a session cookie on a redirect to the file. No global cookie store.
use super::shared_link::{folder, invalid};
use liquid_protocol::Problem;
use reqwest::header::{HeaderMap, HeaderValue, SET_COOKIE};
use url::Url;

pub(super) const USER_AGENT: &str =
    concat!("Liquid/", env!("CARGO_PKG_VERSION"), " (download manager)");

pub(super) enum Microsoft {
    OneDrive,
    SharePoint(String),
    Direct(String),
}

fn sharepoint(host: &str) -> bool {
    host.strip_suffix(".sharepoint.com").is_some_and(|tenant| {
        !tenant.is_empty()
            && tenant
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

fn cdn(host: &str) -> bool {
    host.ends_with(".files.1drv.com") || host.ends_with(".files.live.com")
}

fn share(path: &str) -> bool {
    matches!(path.as_bytes(), [b'/', b':', b'a'..=b'z', b':', b'/', ..])
}

fn item(path: &str) -> bool {
    let leaf = path.rsplit('/').next().unwrap_or_default();
    leaf.rsplit_once('.').is_some_and(|(name, ext)| {
        !name.is_empty()
            && !ext.is_empty()
            && !matches!(
                ext.to_ascii_lowercase().as_str(),
                "aspx" | "html" | "htm" | "ashx"
            )
    })
}

fn endpoint(path: &str) -> bool {
    path == "/download"
        || path
            .to_ascii_lowercase()
            .ends_with("/_layouts/15/download.aspx")
}

impl Microsoft {
    pub(super) fn parse(url: &Url) -> Result<Option<(Self, Url)>, Problem> {
        let host = url.host_str().unwrap_or_default();
        let path = url.path();
        let link = match host {
            "1drv.ms" | "onedrive.live.com" => Self::OneDrive,
            _ if sharepoint(host) => Self::SharePoint(host.to_owned()),
            _ if cdn(host) => Self::Direct(host.to_owned()),
            _ => return Ok(None),
        };
        if path.starts_with("/:f:/") || (host == "1drv.ms" && path.starts_with("/f/")) {
            return Err(folder());
        }
        let mut target = url.clone();
        if share(path) || host == "1drv.ms" {
            // Do not decode and reserialize the share signature. In particular
            // '+' and '%20' need not be interchangeable for opaque parameters.
            let query = url
                .query()
                .into_iter()
                .flat_map(|s| s.split('&'))
                .filter(|pair| {
                    let key = pair.split('=').next().unwrap_or_default();
                    !pair.is_empty()
                        && !key.eq_ignore_ascii_case("web")
                        && !key.eq_ignore_ascii_case("download")
                })
                .chain(["download=1"])
                .collect::<Vec<_>>()
                .join("&");
            target.set_query(Some(&query));
        } else if host == "onedrive.live.com"
            && matches!(path, "/" | "/redir" | "/view.aspx")
            && url
                .query_pairs()
                .any(|(k, value)| k.eq_ignore_ascii_case("resid") && !value.is_empty())
        {
            target.set_path("/download");
        }
        if !link.allows(&target) {
            return Err(invalid());
        }
        Ok(Some((link, target)))
    }

    pub(super) fn allows(&self, url: &Url) -> bool {
        let host = url.host_str().unwrap_or_default();
        let path = url.path();
        if path.starts_with("/:f:/") || path == "/" {
            return false;
        }
        match self {
            Self::OneDrive => match host {
                "1drv.ms" => !path.starts_with("/f/"),
                "onedrive.live.com" => {
                    share(path) || endpoint(path) || path.starts_with("/personal/")
                }
                _ => cdn(host),
            },
            Self::SharePoint(tenant) => {
                host == tenant
                    && (share(path)
                        || endpoint(path)
                        || path.starts_with("/sites/")
                        || path.starts_with("/teams/")
                        || path.starts_with("/personal/")
                        || item(path))
            }
            Self::Direct(origin) => host == origin,
        }
    }

    pub(super) fn accepts_inline(&self, url: &Url, mime: &str) -> bool {
        let path = url.path();
        // Public Office documents and PDFs are often served inline. Reject
        // navigation pages and structured API errors even with status 200.
        if url.host_str() == Some("1drv.ms") || share(path) || !(item(path) || endpoint(path)) {
            return false;
        }
        let kind = mime
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let Some((major, sub)) = kind.split_once('/') else {
            return false;
        };
        !sub.is_empty()
            && !sub.contains(['/', ' ', '\t'])
            && (matches!(major, "image" | "audio" | "video" | "font")
                || (major == "application"
                    && !matches!(sub, "json" | "xml" | "x-www-form-urlencoded")
                    && !sub.ends_with("+json")
                    && !sub.ends_with("+xml"))
                || (major == "text"
                    && matches!(sub, "plain" | "csv" | "tab-separated-values")
                    && item(path)))
    }

    /// Only forward a single host-only, secure session cookie to the
    /// immediate Location of the same HTTPS origin. Never persist or replay
    /// it across retries, transfers, a move to a CDN, or a different tenant.
    pub(super) fn redirect_cookie(
        &self,
        from: &Url,
        to: &Url,
        headers: &HeaderMap,
    ) -> Option<HeaderValue> {
        if !share(from.path())
            || from.scheme() != "https"
            || from.origin() != to.origin()
            || !self.allows(from)
            || !self.allows(to)
            || !self.same_site(from, to)
            || !(item(to.path()) || endpoint(to.path()))
        {
            return None;
        }
        let mut cookies = headers
            .get_all(SET_COOKIE)
            .iter()
            .filter(|h| h.as_bytes().starts_with(b"FedAuth="));
        let mut parts = cookies.next()?.to_str().ok()?.split(';').map(str::trim);
        let pair = parts.next()?;
        let value = pair.strip_prefix("FedAuth=")?;
        if cookies.next().is_some()
            || value.is_empty()
            || pair.len() > 4096
            || !value
                .bytes()
                .all(|b| matches!(b, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e))
        {
            return None;
        }
        let (mut secure, mut root) = (false, false);
        for attr in parts {
            match attr.to_ascii_lowercase().as_str() {
                "secure" => secure = true,
                "path=/" => root = true,
                "httponly" | "samesite=none" | "samesite=lax" | "samesite=strict" | "" => {}
                _ => return None,
            }
        }
        if !secure || !root {
            return None;
        }
        let mut header = HeaderValue::from_str(pair).ok()?;
        header.set_sensitive(true);
        Some(header)
    }

    pub(super) fn suggested_name(&self, from: &Url, to: &Url) -> Option<String> {
        if !share(from.path())
            || from.origin() != to.origin()
            || !self.same_site(from, to)
            || !item(to.path())
            || endpoint(to.path())
        {
            return None;
        }
        liquid_protocol::browser_capture::decoded_filename(to.path_segments()?.next_back()?)
    }

    fn same_site(&self, from: &Url, to: &Url) -> bool {
        let mut parts = from.path().split('/').skip(2);
        let site = match (self, parts.next(), parts.next()) {
            (Self::OneDrive, Some("g"), Some("personal"))
                if from.host_str() == Some("onedrive.live.com") =>
            {
                parts.next().map(|id| ("personal", id))
            }
            (Self::SharePoint(_), Some("s"), Some(site)) => Some(("sites", site)),
            (Self::SharePoint(_), Some("t"), Some(team)) => Some(("teams", team)),
            (Self::SharePoint(_), Some("g"), Some("personal")) => {
                parts.next().map(|id| ("personal", id))
            }
            (Self::SharePoint(_), Some("r"), Some(root @ ("sites" | "teams" | "personal"))) => {
                parts.next().map(|site| (root, site))
            }
            _ => None,
        };
        let mut tail = to.path().split('/').skip(1);
        site.is_some_and(|(root, site)| {
            !site.is_empty()
                && tail.next() == Some(root)
                && tail.next().is_some_and(|id| site.eq_ignore_ascii_case(id))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::shared_link::SharedLink;
    use super::*;
    use reqwest::header::CONTENT_TYPE;

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn shared_documents_keep_their_signature_and_reject_folders_and_sign_in() {
        let start = url("https://1drv.ms/x/c/id/token?e=q%2F+%20&web=1&download=0&download=1");
        let (link, target) = SharedLink::parse(&start).unwrap().unwrap();
        assert_eq!(target.query(), Some("e=q%2F+%20&download=1"));
        let file = url("https://onedrive.live.com/personal/abcd/Documents/demo.xlsx?ga=1");
        assert!(link.allows(&file));
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static(
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ),
        );
        assert!(link.accepts_file(&file, &headers));
        assert!(!link.accepts_file(&target, &headers));
        for bad in [
            "https://login.live.com/",
            "https://onedrive.live.com.evil.test/file.pdf",
            "https://other.sharepoint.com/sites/foo/file.pdf",
            "http://onedrive.live.com/personal/id/document.pdf",
        ] {
            assert!(!link.allows(&url(bad)));
        }
        for folder in [
            "https://1drv.ms/f/c/id/a",
            "https://tenant.sharepoint.com/:f:/s/site/token",
        ] {
            assert!(
                matches!(SharedLink::parse(&url(folder)), Err(p) if p.code == "shared_link_folder")
            );
        }
    }

    #[test]
    fn only_the_expected_document_can_receive_a_host_only_session() {
        let start = url("https://tenant.sharepoint.com/:b:/s/site/token");
        let (link, target) = Microsoft::parse(&start).unwrap().unwrap();
        let file = url("https://tenant.sharepoint.com/sites/Site/docs/doc.pdf?ga=1");
        assert_eq!(
            link.suggested_name(&target, &file).as_deref(),
            Some("doc.pdf")
        );
        let mut headers = HeaderMap::new();
        let cookie =
            HeaderValue::from_static("FedAuth=example; path=/; SameSite=None; secure; HttpOnly");
        headers.insert(SET_COOKIE, cookie.clone());
        headers.append(SET_COOKIE, HeaderValue::from_static("other=local"));
        let value = link.redirect_cookie(&target, &file, &headers).unwrap();
        assert_eq!(value, "FedAuth=example");
        assert!(value.is_sensitive());
        for bad in [
            "https://tenant.sharepoint.com/sites/elsewhere/docs/doc.pdf",
            "https://tenant.sharepoint.com/sites/site/login.aspx",
            "https://other.sharepoint.com/sites/site/docs/doc.pdf",
            "http://tenant.sharepoint.com/sites/site/docs/doc.pdf",
        ] {
            assert!(link.redirect_cookie(&target, &url(bad), &headers).is_none());
            assert!(link.suggested_name(&target, &url(bad)).is_none());
        }
        headers.append(SET_COOKIE, cookie);
        assert!(link.redirect_cookie(&target, &file, &headers).is_none());
        for bad in [
            "FedAuth=foo; path=/",
            "FedAuth=foo; path=/sub; Secure",
            "FedAuth=foo; domain=sharepoint.com; path=/; Secure",
            "FedAuth=; Path=/; Secure",
            "FedAuth=foo; Path=/; Secure; Max-Age=0",
        ] {
            headers.insert(SET_COOKIE, HeaderValue::from_static(bad));
            assert!(link.redirect_cookie(&target, &file, &headers).is_none());
        }
    }

    #[test]
    fn sharepoint_is_bound_to_the_tenant_and_rejects_inline_error_payloads() {
        let file = url("https://example.sharepoint.com/sites/team/docs/sample.pdf?ga=1");
        let (link, _) = SharedLink::parse(&url("https://example.sharepoint.com/:b:/s/team/key"))
            .unwrap()
            .unwrap();
        assert!(!link.allows(&url(
            "https://other.sharepoint.com/sites/team/docs/sample.pdf"
        )));
        let mut headers = HeaderMap::new();
        for bad in [
            "application/json",
            "text/html",
            "application/problem+json",
            "application/xhtml+xml",
            "text/xml",
        ] {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static(bad));
            assert!(!link.accepts_file(&file, &headers));
        }
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/pdf"));
        assert!(link.accepts_file(&file, &headers));
        headers.append(CONTENT_TYPE, HeaderValue::from_static("text/html"));
        assert!(!link.accepts_file(&file, &headers));
    }
}
