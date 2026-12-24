//! Public download URLs supplied by the owner or the browser.
//! https://gofile.io/api distinguishes storage links from /d/ views.
//! The latter require an interactive browser or authorized API listing.
use liquid_protocol::Problem;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE, HeaderMap};
use url::Url;

pub(super) struct GoFile {
    // Pin both the download kind and the file. Do not copy the URL query
    // into the resolver, errors, or a synthesized cross-host request.
    path: String,
}

impl GoFile {
    pub(super) fn parse(url: &Url) -> Result<Option<(Self, Url)>, Problem> {
        let host = url.host_str().unwrap_or_default();
        let path = url.path();
        if matches!(host, "gofile.io" | "www.gofile.io")
            && (path == "/d" || path.starts_with("/d/"))
        {
            return Err(direct_required());
        }
        if !storage_host(host) || !path.starts_with("/download/") {
            return Ok(None);
        }
        super::validate_url(url)?;
        let (id, name) = path
            .strip_prefix("/download/direct/")
            .or_else(|| path.strip_prefix("/download/web/"))
            .and_then(|suffix| suffix.split_once('/'))
            .ok_or_else(direct_required)?;
        let name = name.to_ascii_lowercase();
        if id.len() != 36
            || uuid::Uuid::parse_str(id).is_err()
            || name.is_empty()
            || name.contains('/')
            || name.contains("%2f")
            || name.contains("%5c")
        {
            return Err(direct_required());
        }
        let link = Self {
            path: path.to_owned(),
        };
        let mut target = url.clone();
        target.set_scheme("https").map_err(|_| direct_required())?;
        if url.port().is_some() || !link.allows(&target) {
            return Err(direct_required());
        }
        Ok(Some((link, target)))
    }

    pub(super) fn allows(&self, url: &Url) -> bool {
        url.scheme() == "https"
            && url.port().is_none()
            && url.fragment().is_none()
            && super::validate_url(url).is_ok()
            && storage_host(url.host_str().unwrap_or_default())
            && url.path() == self.path
    }

    pub(super) fn accepts_file(&self, url: &Url, headers: &HeaderMap) -> bool {
        if !self.allows(url) || super::hosting::is_html(headers) {
            return false;
        }
        let mut types = headers.get_all(CONTENT_TYPE).iter();
        if let Some(value) = types.next()
            && (types.next().is_some() || !value.to_str().is_ok_and(|s| !s.contains(',')))
        {
            return false;
        }
        // A 200 without a file disposition could be an access page or an
        // API error. Raw filename bytes never become a local path here.
        let mut dispositions = headers.get_all(CONTENT_DISPOSITION).iter();
        let Some(disposition) = dispositions.next() else {
            return false;
        };
        let mut fields = disposition.as_bytes().split(|b| *b == b';');
        let kind = fields.next().unwrap_or_default().trim_ascii();
        dispositions.next().is_none()
            && (kind.eq_ignore_ascii_case(b"attachment")
                || (kind.eq_ignore_ascii_case(b"inline")
                    && fields.any(|param| {
                        let mut pair = param.splitn(2, |byte| *byte == b'=');
                        let key = pair.next().unwrap_or_default().trim_ascii();
                        (key.eq_ignore_ascii_case(b"filename")
                            || key.eq_ignore_ascii_case(b"filename*"))
                            && pair
                                .next()
                                .is_some_and(|value| !value.trim_ascii().is_empty())
                    })))
    }
}

fn storage_host(host: &str) -> bool {
    let Some(label) = host.strip_suffix(".gofile.io") else {
        return false;
    };
    // Legacy numbered servers and regional storage servers. Never allow
    // arbitrary subdomains such as API, upload or account endpoints.
    let Some(suffix) = label
        .strip_prefix("store")
        .or_else(|| label.strip_prefix("file"))
        .or_else(|| label.strip_prefix("cold"))
    else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if label == "store" || digits(suffix) {
        return true;
    }
    let Some(server) = suffix.strip_prefix('-') else {
        return false;
    };
    let Some((region, location)) = server.split_once('-') else {
        return digits(server);
    };
    let Some((site, n)) = location.split_once('-') else {
        return false;
    };
    region.len() == 2
        && site.len() == 3
        && digits(n)
        && region
            .bytes()
            .chain(site.bytes())
            .all(|b| b.is_ascii_lowercase())
}

fn direct_required() -> Problem {
    Problem::new(
        "gofile_direct_required",
        "GoFile requiere un enlace de descarga directa",
        "Abre GoFile en el navegador y copia el enlace de descarga del archivo",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(input: &str) -> Url {
        Url::parse(input).unwrap()
    }

    const PATH: &str = "/download/direct/11111111-2222-3333-4444-555555555555/example%20file.txt";

    #[test]
    fn storage_urls_preserve_the_query_and_pin_the_exact_file_at_every_hop() {
        let input = url(&format!("https://store.gofile.io{PATH}?a=%2F&b=a%20b"));
        let (link, target) = GoFile::parse(&input).unwrap().unwrap();
        assert_eq!(target, input);
        for host in [
            "store1",
            "store-7",
            "store-eu-par-12",
            "store-na-phx-1",
            "file-eu-par-1",
            "cold2",
        ] {
            assert!(link.allows(&url(&format!("https://{host}.gofile.io{PATH}"))));
        }
        for origin in [
            "https://store1.gofile.io.evil.invalid",
            "https://store1.other.gofile.io",
            "https://store-eu-par-1.gofile.io:8443",
            "https://user@store.gofile.io",
            "https://api.gofile.io",
            "https://upload.gofile.io",
            "http://store.gofile.io",
        ] {
            assert!(!link.allows(&url(&format!("{origin}{PATH}"))));
        }
        let web = url(&format!(
            "https://store7.gofile.io{}",
            PATH.replace("/direct/", "/web/")
        ));
        assert!(GoFile::parse(&web).unwrap().is_some());
        assert!(!link.allows(&web));
        assert!(!link.allows(&url(&input.as_str().replace("11111111", "22222222"))));
    }

    #[test]
    fn views_malformed_files_and_login_pages_cannot_be_published() {
        for input in [
            "https://gofile.io/d/ABCD1234?token=private",
            "https://www.gofile.io/d/ABC123",
            "https://store1.gofile.io/download/direct/invalid/name",
            "https://store1.gofile.io/download/web/11111111-2222-3333-4444-555555555555/a%2Fb",
        ] {
            let error = GoFile::parse(&url(input)).err().unwrap();
            assert_eq!(error.code, "gofile_direct_required");
            assert!(!error.to_string().contains("private"));
        }
        assert!(
            GoFile::parse(&url("https://gofile.io.example.org/d/abc"))
                .unwrap()
                .is_none()
        );
        let (link, target) = GoFile::parse(&url(&format!("https://store1.gofile.io{PATH}")))
            .unwrap()
            .unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, "application/json".parse().unwrap());
        assert!(!link.accepts_file(&target, &headers));
        headers.insert(CONTENT_DISPOSITION, "attachment".parse().unwrap());
        assert!(link.accepts_file(&target, &headers));
        headers.insert(
            CONTENT_DISPOSITION,
            "inline; filename=sample.txt".parse().unwrap(),
        );
        assert!(link.accepts_file(&target, &headers));
        headers.insert(CONTENT_TYPE, "text/html; charset=utf-8".parse().unwrap());
        assert!(!link.accepts_file(&target, &headers));
        headers.insert(CONTENT_TYPE, "text/plain".parse().unwrap());
        headers.append(CONTENT_DISPOSITION, "attachment".parse().unwrap());
        assert!(!link.accepts_file(&target, &headers));
    }
}
