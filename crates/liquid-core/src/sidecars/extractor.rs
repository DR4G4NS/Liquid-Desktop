use super::*;
use serde_json::Value;
use url::Url;

/// The URL stays in the daemon. A client selects the opaque format ID.
pub struct ResolvedFormat {
    pub url: String,
    pub protocol: String,
}

fn public_http(value: &str) -> bool {
    value.len() <= 8192
        && Url::parse(value).is_ok_and(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.host().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        })
}
fn label(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
}
fn eligible(v: &Value) -> bool {
    v.get("has_drm").is_none_or(|d| d.is_null() || d == false)
        && v.get("url")
            .and_then(Value::as_str)
            .is_some_and(public_http)
        && v.get("cookies").is_none_or(|d| d.is_null() || d == "")
        && v.get("http_headers")
            .and_then(Value::as_object)
            .is_none_or(|h| {
                h.keys().all(|k| {
                    !["authorization", "cookie", "proxy-authorization"]
                        .iter()
                        .any(|n| k.eq_ignore_ascii_case(n))
                })
            })
}
pub(super) fn parse(bytes: &[u8]) -> Result<Vec<(FormatChoice, ResolvedFormat)>, Problem> {
    let data: Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if data
        .get("_type")
        .and_then(Value::as_str)
        .is_some_and(|t| t != "video")
    {
        return Err(invalid());
    }
    if data
        .get("has_drm")
        .is_some_and(|d| !d.is_null() && d != false)
    {
        return Err(problem("media_drm", "El recurso declara protección DRM"));
    }
    let mut found = Vec::new();
    for f in data
        .get("formats")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .chain(std::iter::once(&data))
    {
        if !eligible(f) {
            continue;
        }
        let Some(id) = f["format_id"].as_str().filter(|s| label(s, 96)) else {
            continue;
        };
        let Some(extension) = f["ext"].as_str().filter(|s| label(s, 16)) else {
            continue;
        };
        let proto = f["protocol"].as_str().unwrap_or("https");
        if !matches!(proto, "http" | "https" | "m3u8" | "m3u8_native") || f["fragments"].is_array()
        {
            continue;
        }
        if found
            .iter()
            .any(|(old, _): &(FormatChoice, ResolvedFormat)| old.id == id)
        {
            continue;
        }
        let kind = match (f["vcodec"].as_str(), f["acodec"].as_str()) {
            (Some("none"), _) => "audio",
            (_, Some("none")) => "video",
            _ => "all",
        };
        let dim = |name: &str| f[name].as_u64().and_then(|n| u32::try_from(n).ok());
        let url = f["url"].as_str().ok_or_else(invalid)?.to_owned();
        found.push((
            FormatChoice {
                id: id.into(),
                kind: kind.into(),
                extension: extension.into(),
                protocol: proto.into(),
                width: dim("width"),
                height: dim("height"),
                language: f["language"]
                    .as_str()
                    .filter(|s| label(s, 40))
                    .map(str::to_owned),
            },
            ResolvedFormat {
                url,
                protocol: proto.into(),
            },
        ));
        if found.len() > 128 {
            return Err(limit());
        }
    }
    if let Some(langs) = data["subtitles"].as_object() {
        for (lang, entries) in langs {
            if !label(lang, 40) {
                continue;
            }
            for (i, s) in entries.as_array().into_iter().flatten().enumerate() {
                if !eligible(s) {
                    continue;
                }
                let Some(extension) = s["ext"]
                    .as_str()
                    .filter(|t| matches!(*t, "vtt" | "srt" | "ass"))
                else {
                    continue;
                };
                let url = s["url"].as_str().ok_or_else(invalid)?;
                let proto = Url::parse(url).map_err(|_| invalid())?.scheme().to_owned();
                let id = format!("sub:{lang}:{extension}:{i}");
                found.push((
                    FormatChoice {
                        id,
                        kind: "subtitle".into(),
                        extension: extension.into(),
                        protocol: proto.clone(),
                        width: None,
                        height: None,
                        language: Some(lang.clone()),
                    },
                    ResolvedFormat {
                        url: url.into(),
                        protocol: proto,
                    },
                ));
                if found.len() > 128 {
                    return Err(limit());
                }
            }
        }
    }
    if found.is_empty() {
        return Err(problem(
            "media_no_formats",
            "El extractor no ofrece formatos públicos reproducibles sin DRM",
        ));
    }
    Ok(found)
}

async fn extract(
    url: &str,
    cancel: CancellationToken,
) -> Result<Vec<(FormatChoice, ResolvedFormat)>, Problem> {
    let _slot = prepare_slot()?;
    if !public_http(url) {
        return Err(invalid());
    }
    let dir = tempfile::tempdir().map_err(|_| io_error())?;
    let (binary, _) = executable(Tool::Ytdlp, dir.path(), &cancel).await?;
    #[cfg(windows)]
    let binary = super::windows::verify(&binary, &cancel).await?;
    let flags = run(
        &binary,
        &argv(&["--ignore-config", "--no-plugin-dirs", "--help"]),
        dir.path(),
        180 * 1024,
        Duration::from_secs(10),
        &cancel,
    )
    .await?;
    let flags = String::from_utf8_lossy(&flags);
    if !flags.contains("--no-plugin-dirs") {
        return Err(problem(
            "media_extractor_version",
            "Actualiza yt-dlp a una versión que permita desactivar los plugins",
        ));
    }
    let mut args = argv(&[
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-cache-dir",
        "--no-playlist",
        "--skip-download",
        "--dump-single-json",
        "--no-warnings",
        "--socket-timeout",
        "8",
        "--retries",
        "0",
        "--extractor-retries",
        "0",
    ]);
    for flag in ["--no-js-runtimes", "--no-remote-components"] {
        if flags.contains(flag) {
            args.push(flag.into());
        }
    }
    args.extend(argv(&["--", url]));
    let json = run(
        &binary,
        &args,
        dir.path(),
        2 * 1024 * 1024,
        Duration::from_secs(30),
        &cancel,
    )
    .await
    .map_err(|error| {
        if error.code == "media_unsupported" {
            problem(
                "media_extraction_failed",
                "El extractor no pudo resolver el recurso. Comprueba si exige sesión, DRM o un runtime JavaScript no habilitado",
            )
        } else {
            error
        }
    })?;
    parse(&json)
}
pub async fn formats(url: &str, cancel: CancellationToken) -> Result<Vec<FormatChoice>, Problem> {
    Ok(extract(url, cancel)
        .await?
        .into_iter()
        .map(|(f, _)| f)
        .collect())
}
pub async fn resolve_format(
    url: &str,
    format_id: &str,
    cancel: CancellationToken,
) -> Result<ResolvedFormat, Problem> {
    extract(url, cancel)
        .await?
        .into_iter()
        .find(|(f, _)| f.id == format_id)
        .map(|(_, r)| r)
        .ok_or_else(|| {
            problem(
                "media_format_changed",
                "El formato seleccionado ha cambiado. Vuelve a consultar los formatos",
            )
        })
}
