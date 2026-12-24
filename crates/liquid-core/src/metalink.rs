//! Bounded RFC 5854 file import. Only whole-file SHA-256 is used for publication.
use crate::service::validate_new_url;
use liquid_protocol::{
    Problem,
    batch::{MAX_BATCH_ENTRIES, MAX_METALINK_URLS, MetalinkReference},
    normalize_sha256,
};
use roxmltree::Node;
use serde::{Deserialize, Serialize};

const NAMESPACE: &str = "urn:ietf:params:xml:ns:metalink";

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct MetalinkSources {
    pub sha256: String,
    pub mirrors: Vec<String>,
}

impl MetalinkSources {
    pub(crate) fn review(&self) -> Result<MetalinkReference, Problem> {
        if self.mirrors.len() >= MAX_METALINK_URLS || normalize_sha256(&self.sha256)? != self.sha256
        {
            return Err(invalid());
        }
        Ok(MetalinkReference {
            sha256: self.sha256.clone(),
            mirror_origins: self
                .mirrors
                .iter()
                .map(|url| validate_new_url(url).map(|(_, origin)| origin))
                .collect::<Result<_, _>>()?,
        })
    }
}

pub(crate) struct MetalinkFile {
    pub name: String,
    pub url: String,
    pub sources: MetalinkSources,
}

fn invalid() -> Problem {
    Problem::new(
        "invalid_metalink",
        "Manifiesto Metalink no admitido",
        "Usa Metalink 4 con nombres de archivo simples, un SHA-256 por archivo y de una a cinco URL HTTP(S) absolutas por archivo",
    )
}

fn value<'a>(node: Node<'a, '_>) -> Result<&'a str, Problem> {
    // Treat an interrupted text value as malformed, rather than accidentally
    // turning the first text run into a different URL or reference.
    let mut children = node.children();
    let text = children
        .next()
        .filter(Node::is_text)
        .and_then(|node| node.text());
    text.filter(|_| children.next().is_none())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(invalid)
}

fn parse_file(node: Node<'_, '_>) -> Result<MetalinkFile, Problem> {
    let name = node.attribute("name").ok_or_else(invalid)?;
    if name.is_empty()
        || name.len() > 255
        || name.trim() != name
        || name.ends_with('.')
        || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || name.chars().any(char::is_control)
        || liquid_protocol::file_identity::is_windows_reserved_name(name)
    {
        return Err(invalid());
    }
    let mut urls = Vec::new();
    let mut hash = None;
    for child in node.children().filter(Node::is_element) {
        if child.has_tag_name((NAMESPACE, "hash")) && child.attribute("type") == Some("sha-256") {
            if hash.is_some() {
                return Err(invalid());
            }
            hash = Some(normalize_sha256(value(child)?).map_err(|_| invalid())?);
        } else if child.has_tag_name((NAMESPACE, "url")) {
            if urls.len() == MAX_METALINK_URLS {
                return Err(invalid());
            }
            let priority = child
                .attribute("priority")
                .map(str::parse::<u32>)
                .transpose()
                .map_err(|_| invalid())?
                .unwrap_or(999_999);
            if !(1..=999_999).contains(&priority) {
                return Err(invalid());
            }
            let url = value(child)?;
            if url.chars().any(char::is_whitespace) || url.contains('\\') {
                return Err(invalid());
            }
            let (url, _) = validate_new_url(url).map_err(|_| invalid())?;
            urls.push((priority, url));
        }
    }
    // A missing priority is ordered last. Preserve XML order for ties.
    urls.sort_by_key(|(priority, _)| *priority);
    let mut urls = urls.into_iter().map(|(_, url)| url);
    let url = urls.next().ok_or_else(invalid)?;
    let mut mirrors = Vec::new();
    for candidate in urls {
        if candidate != url && !mirrors.contains(&candidate) {
            mirrors.push(candidate);
        }
    }
    Ok(MetalinkFile {
        name: name.to_owned(),
        url,
        sources: MetalinkSources {
            sha256: hash.ok_or_else(invalid)?,
            mirrors,
        },
    })
}

pub(crate) fn parse_root(root: Node<'_, '_>) -> Result<Vec<MetalinkFile>, Problem> {
    if !root.has_tag_name((NAMESPACE, "metalink")) {
        return Err(invalid());
    }
    let mut files = Vec::new();
    for file in root
        .children()
        .filter(|n| n.has_tag_name((NAMESPACE, "file")))
    {
        if files.len() == MAX_BATCH_ENTRIES {
            return Err(invalid());
        }
        files.push(parse_file(file)?);
    }
    if files.is_empty() {
        return Err(invalid());
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Result<Vec<MetalinkFile>, Problem> {
        parse_root(crate::batch::xml_document(input)?.root_element())
    }

    fn document(name: &str, elements: &str) -> String {
        format!(
            r#"<m:metalink xmlns:m="{NAMESPACE}"><m:file name="{name}">{elements}</m:file></m:metalink>"#
        )
    }

    #[test]
    fn whole_file_hash_and_priority_are_preserved_without_exposing_signed_queries() {
        let hash = "AB".repeat(32);
        let elements = format!(
            r#"<m:pieces type="sha-256"><m:hash>unused</m:hash></m:pieces>
            <m:hash type="sha-256">{hash}</m:hash><m:url>https://fallback.test/file?token=signed</m:url>
            <m:url priority="1">https://primary.test/path?x=%2B&amp;b=2</m:url>
            <m:url priority="1">https://second.test/file</m:url>"#
        );
        let files = parse(&document("café.bin", &elements)).unwrap();
        assert_eq!(files[0].name, "café.bin");
        assert_eq!(files[0].url, "https://primary.test/path?x=%2B&b=2");
        let review = files[0].sources.review().unwrap();
        assert_eq!(review.sha256, hash.to_lowercase());
        assert_eq!(
            review.mirror_origins,
            ["https://second.test", "https://fallback.test"]
        );
    }

    #[test]
    fn refuses_unsupported_documents_as_a_whole() {
        let hash = format!("<m:hash type=\"sha-256\">{}</m:hash>", "a".repeat(64));
        let url = "<m:url>https://example.test/file</m:url>";
        let fields = format!("{hash}{url}");
        for name in [
            "../file",
            r"C:\file",
            "/home/file",
            ".",
            "..",
            "CON.txt",
            "name:stream",
            "",
        ] {
            assert!(parse(&document(name, &fields)).is_err());
        }
        for elements in [
            url.to_owned(),
            hash.clone(),
            format!("{fields}{hash}"),
            format!("{hash}{}", url.repeat(6)),
            format!("{hash}<m:url>file:///tmp/file</m:url>"),
            format!("{hash}<m:url>http://user:pw@example.test/</m:url>"),
            format!("{hash}<m:url priority=\"0\">https://example.test</m:url>"),
            format!("{hash}<m:url>example.test/relative</m:url>"),
            format!("<m:pieces>{hash}</m:pieces>{url}"),
        ] {
            let err = parse(&document("file", &elements)).err().unwrap();
            assert_eq!(err.code, "invalid_metalink");
        }
        let valid = document("file", &fields);
        for input in [
            format!("<!DOCTYPE metalink>{valid}"),
            valid.replace(NAMESPACE, "unknown"),
            valid.repeat(2),
            valid.replace(
                "</m:metalink>",
                "<m:file name='missing-data'/></m:metalink>",
            ),
            valid.replace(
                "</m:metalink>",
                &format!("{}</m:metalink>", "<other/>".repeat(4096)),
            ),
            format!(
                r#"<m:metalink xmlns:m="{NAMESPACE}">{} </m:metalink>"#,
                format!("<m:file name='ok'>{fields}</m:file>").repeat(129)
            ),
        ] {
            assert!(parse(&input).is_err());
        }
    }
}
