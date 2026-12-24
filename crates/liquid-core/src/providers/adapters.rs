use super::*;
use serde::Deserialize;
use std::collections::HashSet;

pub(super) const MAX_DOCUMENT: usize = 256 * 1024;
const MAX_ITEMS: usize = 128;
pub(super) trait Resolver {
    fn requires_document(&self) -> bool;
    fn decode(&self, source: &Url, body: &[u8], at: u64) -> Resolution;
}
pub(super) trait Backend {
    fn direct(&self, source: &Url) -> Result<ResolvedItem, Problem>;
}
pub(super) struct Adapter(pub ProviderFamily);
#[derive(Deserialize)]
struct Manifest {
    sdk: u16,
    items: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    id: String,
    name: String,
    url: String,
    sha256: Option<String>,
    bytes: Option<u64>,
    expires_unix: Option<u64>,
}
fn valid_text(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && !s.chars().any(char::is_control)
}
impl Resolver for Adapter {
    fn requires_document(&self) -> bool {
        matches!(self.0, ProviderFamily::Collection | ProviderFamily::Session)
    }
    fn decode(&self, source: &Url, body: &[u8], at: u64) -> Resolution {
        let github = self.0 == ProviderFamily::Collection && github_release_api(source);
        let doc: Manifest = if github {
            decode_github(body)?
        } else {
            serde_json::from_slice(body).map_err(|_| {
                problem(
                    "provider_manifest",
                    "El origen no devolvió un descriptor JSON de Liquid",
                    "Comprueba que sea un endpoint de resolución compatible",
                )
            })?
        };
        if doc.sdk != PROVIDER_SDK_VERSION {
            return Err(problem(
                "provider_sdk_version",
                "Versión de adaptador incompatible",
                "Utiliza un descriptor compatible con el SDK instalado",
            ));
        }
        if doc.items.is_empty()
            || doc.items.len() > MAX_ITEMS
            || (self.0 == ProviderFamily::Session && doc.items.len() != 1)
        {
            return Err(invalid());
        }
        let mut ids = HashSet::new();
        let mut items = Vec::new();
        for entry in doc.items {
            if !valid_text(&entry.id, 256)
                || !ids.insert(entry.id.clone())
                || !valid_text(&entry.name, 255)
                || entry.name.contains(['/', '\\'])
                || matches!(entry.name.as_str(), "." | "..")
            {
                return Err(invalid());
            }
            let url = endpoint(&entry.url)?;
            if url.origin() != source.origin() && !(github && github_release_asset(source, &url)) {
                return Err(problem(
                    "provider_asset_scope",
                    "El activo apunta a otro origen",
                    "Revisa el origen antes de añadir el enlace por separado",
                ));
            }
            let sha256 = entry
                .sha256
                .as_deref()
                .map(liquid_protocol::normalize_sha256)
                .transpose()?;
            if self.0 == ProviderFamily::Session
                && (sha256.is_none() || entry.expires_unix.is_none())
            {
                return Err(invalid());
            }
            if entry.expires_unix.is_some_and(|end| end <= at) {
                return Err(problem(
                    "provider_expired",
                    "El proveedor devolvió un enlace caducado",
                    "Renueva el enlace en el origen y vuelve a resolver",
                ));
            }
            items.push(ResolvedItem {
                id: entry.id,
                name: entry.name,
                url: url.to_string(),
                sha256,
                bytes: entry.bytes,
                backend: ProviderBackend::NativeHttp,
                expires_unix: entry.expires_unix,
            });
        }
        Ok(ProviderReply::Resolution { items })
    }
}
impl Backend for Adapter {
    fn direct(&self, url: &Url) -> Result<ResolvedItem, Problem> {
        let backend = if self.0 == ProviderFamily::Media {
            ProviderBackend::Media
        } else {
            ProviderBackend::NativeHttp
        };
        // A rejected path segment can be a share key or an unsafe local name.
        let name = liquid_protocol::browser_capture::suggested_filename(url.as_str())
            .unwrap_or_else(|| "download".to_owned());
        // A URL query can be a bearer credential. Expose only a digest as a stable direct-resource key.
        use sha2::{Digest, Sha256};
        let id = bytes_hex(&Sha256::digest(url.as_str()));
        Ok(ResolvedItem {
            id,
            name,
            url: url.to_string(),
            backend,
            sha256: None,
            bytes: None,
            expires_unix: None,
        })
    }
}

/// https://archive.org/developers/items.html and /developers/md-read.html.
/// The public record describes the files. Its storage hosts and temporary
/// locations are deliberately ignored in favor of stable archival URLs.
pub(super) struct ArchiveItem<'a> {
    id: &'a str,
    pub metadata: Url,
}

impl<'a> ArchiveItem<'a> {
    pub(super) fn public(source: &'a Url, authenticated: bool) -> Result<Option<Self>, Problem> {
        if source.origin().ascii_serialization() != "https://archive.org"
            || source.query().is_some()
            || source.fragment().is_some()
            || !source.username().is_empty()
            || source.password().is_some()
        {
            return Ok(None);
        }
        let Some(path) = source
            .path()
            .strip_prefix("/details/")
            .or_else(|| source.path().strip_prefix("/metadata/"))
        else {
            return Ok(None);
        };
        let id = path.strip_suffix('/').unwrap_or(path);
        if id.is_empty()
            || id.len() > 100
            || !id.as_bytes()[0].is_ascii_alphanumeric()
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Ok(None);
        }
        if authenticated {
            return Err(invalid());
        }
        let mut metadata = source.clone();
        metadata.set_path(&format!("/metadata/{id}"));
        Ok(Some(Self { id, metadata }))
    }

    pub(super) fn decode(&self, body: &[u8]) -> Resolution {
        use serde_json::Value;
        let record: Value = serde_json::from_slice(body).map_err(|_| invalid())?;
        let restricted = |node: &Value| {
            [
                "private",
                "access-restricted",
                "access-restricted-item",
                "is_dark",
            ]
            .iter()
            .any(|key| node.get(key).is_some_and(|v| v != false && v != "false"))
        };
        let metadata = &record["metadata"];
        let files = record["files"].as_array().ok_or_else(invalid)?;
        if metadata["identifier"] != self.id
            || restricted(&record)
            || restricted(metadata)
            || files.len() > MAX_ITEMS
        {
            return Err(invalid());
        }
        let direct = Adapter(ProviderFamily::Direct);
        let mut ids = HashSet::new();
        let mut items = Vec::new();
        for file in files {
            if restricted(file) {
                continue;
            }
            let name = file["name"].as_str().ok_or_else(invalid)?;
            if !liquid_protocol::browser_capture::valid_filename(name) {
                continue;
            }
            let mut url = self.metadata.clone();
            url.path_segments_mut()
                .map_err(|_| invalid())?
                .clear()
                .extend(["download", self.id, name]);
            let mut item = direct.direct(&url)?;
            if !ids.insert(item.id.clone()) || item.name != name {
                return Err(invalid());
            }
            item.bytes = match file.get("size") {
                None => None,
                Some(Value::String(value)) => Some(value.parse().map_err(|_| invalid())?),
                Some(value) => Some(value.as_u64().ok_or_else(invalid)?),
            };
            items.push(item);
        }
        if items.is_empty() {
            return Err(invalid());
        }
        Ok(ProviderReply::Resolution { items })
    }
}

pub(super) fn retry_delay(value: Option<&str>, at: u64) -> Result<u64, Problem> {
    let Some(value) = value else { return Ok(60) };
    if value.as_bytes().iter().all(u8::is_ascii_digit) && !value.is_empty() {
        return value
            .parse::<u64>()
            .map(|s| s.max(1))
            .map_err(|_| invalid());
    }
    Ok(httpdate::parse_http_date(value)
        .ok()
        .and_then(|d| d.duration_since(UNIX_EPOCH).ok())
        .map_or(60, |d| d.as_secs().saturating_sub(at).max(1)))
}

fn github_release_api(source: &Url) -> bool {
    if source.origin().ascii_serialization() != "https://api.github.com" {
        return false;
    }
    let p: Vec<_> = source.path_segments().into_iter().flatten().collect();
    matches!(p.as_slice(),["repos",owner,repo,"releases",id] if !owner.is_empty() && !repo.is_empty() && !id.is_empty())
        || matches!(p.as_slice(),["repos",owner,repo,"releases","tags",tag] if !owner.is_empty() && !repo.is_empty() && !tag.is_empty())
}
fn github_release_asset(source: &Url, asset: &Url) -> bool {
    if asset.origin().ascii_serialization() != "https://github.com" || asset.query().is_some() {
        return false;
    }
    let path: Vec<_> = asset.path_segments().into_iter().flatten().collect();
    let endpoint: Vec<_> = source.path_segments().into_iter().flatten().collect();
    matches!(path.as_slice(),[owner,repo,"releases","download",tag,name] if *owner==endpoint[1] && *repo==endpoint[2] && !tag.is_empty() && !name.is_empty())
}
fn decode_github(body: &[u8]) -> Result<Manifest, Problem> {
    #[derive(Deserialize)]
    struct Release {
        assets: Vec<Asset>,
    }
    #[derive(Deserialize)]
    struct Asset {
        id: u64,
        name: String,
        size: u64,
        browser_download_url: String,
        digest: Option<String>,
        state: String,
    }
    let release: Release = serde_json::from_slice(body).map_err(|_| invalid())?;
    let items = release
        .assets
        .into_iter()
        .filter(|a| a.state == "uploaded")
        .map(|a| {
            let sha256 = match a.digest {
                None => None,
                Some(digest) => Some(
                    digest
                        .strip_prefix("sha256:")
                        .ok_or_else(invalid)?
                        .to_owned(),
                ),
            };
            Ok(Entry {
                id: a.id.to_string(),
                name: a.name,
                url: a.browser_download_url,
                bytes: Some(a.size),
                sha256,
                expires_unix: None,
            })
        })
        .collect::<Result<Vec<_>, Problem>>()?;
    Ok(Manifest {
        sdk: PROVIDER_SDK_VERSION,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn archive_metadata_is_public_and_bound_to_one_item() {
        for path in ["details/sample.Id-1_", "metadata/sample.Id-1_/"] {
            let source = Url::parse(&format!("https://archive.org/{path}")).unwrap();
            let item = ArchiveItem::public(&source, false).unwrap().unwrap();
            assert_eq!(
                item.metadata.as_str(),
                "https://archive.org/metadata/sample.Id-1_"
            );
            assert!(ArchiveItem::public(&source, true).is_err());
        }
        for other in [
            "https://archive.org.evil.invalid/details/sample",
            "http://archive.org/details/sample",
            "https://user@archive.org/details/sample",
            "https://archive.org:8443/details/sample",
            "https://archive.org/download/sample/file.txt",
            "https://archive.org/details/sample?secret=private",
            "https://archive.org/details/sample#page",
            "https://archive.org/details/sample/page/n1",
            "https://archive.org/metadata/sample/files",
            "https://archive.org/details/a%2fb",
            "https://archive.org/details/-abc",
        ] {
            assert!(
                ArchiveItem::public(&Url::parse(other).unwrap(), false)
                    .unwrap()
                    .is_none()
            );
        }
    }

    #[test]
    fn archive_files_keep_their_original_name_without_following_metadata_urls() {
        let source = Url::parse("https://archive.org/details/sample").unwrap();
        let item = ArchiveItem::public(&source, false).unwrap().unwrap();
        let record = json!({
            "metadata": {"identifier": "sample"},
            "server": "evil.invalid",
            "files": [
                {"name": "Mi año #1%.pdf", "size": "320", "sha1": "external", "url": "https://evil.invalid"},
                {"name": "cover.png", "size": 15},
                {"name": "index.xml"},
                {"name": "private.mp4", "private": "true"},
                {"name": "private.txt", "private": true},
                {"name": "../test"},
                {"name": "nested/test.txt"},
                {"name": "NUL.txt"}
            ]
        });
        let ProviderReply::Resolution { items } =
            item.decode(record.to_string().as_bytes()).unwrap()
        else {
            panic!()
        };
        assert_eq!(items.len(), 3);
        assert_eq!(
            items[0].url,
            "https://archive.org/download/sample/Mi%20a%C3%B1o%20%231%25.pdf"
        );
        assert_eq!(items[0].name, "Mi año #1%.pdf");
        assert_eq!(items[0].bytes, Some(320));
        assert!(items[0].sha256.is_none());
        assert_eq!(items[1].bytes, Some(15));
        assert_eq!(items[2].bytes, None);
    }

    #[test]
    fn archive_rejects_other_items_restrictions_duplicates_and_oversized_lists() {
        let source = Url::parse("https://archive.org/metadata/sample").unwrap();
        let item = ArchiveItem::public(&source, false).unwrap().unwrap();
        let record = json!({"metadata":{"identifier":"sample"}, "files":[{"name":"data.csv"}]});
        for (node, flag) in [
            ("/metadata", "access-restricted-item"),
            ("", "is_dark"),
            ("/files/0", "private"),
        ] {
            let mut restricted = record.clone();
            restricted.pointer_mut(node).unwrap()[flag] = true.into();
            assert!(item.decode(restricted.to_string().as_bytes()).is_err());
        }
        let mut other = record.clone();
        other["metadata"]["identifier"] = "different".into();
        assert!(item.decode(other.to_string().as_bytes()).is_err());
        for count in [0, 2, MAX_ITEMS + 1] {
            let mut invalid = record.clone();
            invalid["files"] = (0..count)
                .map(|i| {
                    if count == 2 {
                        json!({"name":"same.txt"})
                    } else {
                        json!({"name":format!("{i}.txt")})
                    }
                })
                .collect();
            assert!(item.decode(invalid.to_string().as_bytes()).is_err());
        }
    }

    #[test]
    fn direct_resolution_does_not_restore_unsafe_or_private_name_hints() {
        let direct = Adapter(ProviderFamily::Direct);
        for input in [
            "https://drive.google.com/file/d/private-key",
            "https://www.mediafire.com/file/private-key",
            "https://example.org/CON.txt",
            "https://example.org/%2E%2E%2Fname",
        ] {
            let item = direct.direct(&Url::parse(input).unwrap()).unwrap();
            assert_eq!(item.name, "download");
        }
    }
}
