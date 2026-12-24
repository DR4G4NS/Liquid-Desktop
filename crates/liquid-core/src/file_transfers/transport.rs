//! libcurl's protocol engines own the FTP control/data sockets and SFTP packets.
//! Only the bounded data pipe feeds the daemon's shared byte accounting.
use super::*;
#[cfg(windows)]
use crate::sidecars::windows::{PipeOutput as ChildStdout, PipeProcess as Child};
use liquid_protocol::providers::SecretToken;
#[cfg(not(windows))]
use std::process::Stdio;
use std::time::Duration;
#[cfg(windows)]
use tokio::fs::File as ChildStdin;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
#[cfg(not(windows))]
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use zeroize::Zeroizing;

fn unavailable() -> Problem {
    #[cfg(windows)]
    return err(
        "file_backend_unavailable",
        "No se pudo validar curl 8 o el protocolo elegido",
        "Comprueba los protocolos de curl. Para SFTP configura curl con libssh2 y verifica LIQUID_WINDOWS_CURL_SHA256",
    );
    #[cfg(not(windows))]
    err(
        "file_backend_unavailable",
        "El curl de sistema carece del protocolo o la versión requerida",
        "Instala curl 8.0 o posterior con FTP, TLS y libssh2 según el origen",
    )
}

#[cfg(not(windows))]
fn binary() -> Result<PathBuf, Problem> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let path = PathBuf::from("/usr/bin/curl");
        let real = path.canonicalize().map_err(|_| unavailable())?;
        if real.is_file()
            && path.ancestors().chain(real.ancestors()).all(|p| {
                p.metadata()
                    .is_ok_and(|m| m.uid() == 0 && m.mode() & 0o022 == 0)
            })
        {
            return Ok(real);
        }
    }
    Err(unavailable())
}

#[cfg(not(windows))]
async fn spawn(dir: &Path, config: bool) -> Result<(Transfer, ChildStdin), Problem> {
    let mut cmd = Command::new(binary()?);
    cmd.kill_on_drop(true)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("LC_ALL", "C")
        .env("HOME", dir)
        .env("CURL_HOME", dir)
        .current_dir(dir)
        .arg("--disable")
        .stderr(Stdio::null());
    #[cfg(target_os = "linux")]
    {
        let parent = std::process::id() as libc::pid_t;
        // SAFETY: only prctl and getppid run between fork and exec. Comparing the
        // captured parent closes the race where it died before installing the signal.
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::getppid() != parent {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                Ok(())
            });
        }
    }
    if config {
        cmd.args(["--config", "-"]);
    } else {
        cmd.arg("--version");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| unavailable())?;
    let stdin = child.stdin.take().ok_or_else(unavailable)?;
    let body = child.stdout.take().ok_or_else(unavailable)?;
    Ok((Transfer { child, body }, stdin))
}

#[cfg(windows)]
async fn spawn(dir: &Path, config: bool) -> Result<(Transfer, ChildStdin), Problem> {
    let cwd = dir.to_owned();
    let (child, input, body) =
        tokio::task::spawn_blocking(move || crate::sidecars::windows::curl(&cwd, config))
            .await
            .map_err(|_| unavailable())?
            .map_err(|_| unavailable())?;
    Ok((Transfer { child, body }, input))
}

pub(super) async fn capabilities(dir: &Path) -> Result<FileCapabilities, Problem> {
    let (Transfer { mut child, body }, input) = spawn(dir, false).await?;
    drop(input);
    tokio::time::timeout(Duration::from_secs(4), async {
        let mut text = Vec::new();
        body.take(8193)
            .read_to_end(&mut text)
            .await
            .map_err(|_| unavailable())?;
        if text.len() > 8192 || !child.wait().await.map_err(|_| unavailable())?.success() {
            return Err(unavailable());
        }
        let text = std::str::from_utf8(&text).map_err(|_| unavailable())?;
        let first = text.lines().next().ok_or_else(unavailable)?;
        let version = first
            .strip_prefix("curl ")
            .and_then(|l| l.split_ascii_whitespace().next())
            .filter(|v| {
                v.len() < 32
                    && v.split('.')
                        .next()
                        .and_then(|v| v.parse::<u32>().ok())
                        .is_some_and(|n| n >= 8)
            })
            .ok_or_else(unavailable)?
            .to_owned();
        let schemes = text
            .lines()
            .find_map(|l| l.strip_prefix("Protocols: "))
            .ok_or_else(unavailable)?;
        let supports = |p: &str| schemes.split_ascii_whitespace().any(|s| s == p);
        let sftp_pinning = supports("sftp")
            && first
                .split_ascii_whitespace()
                .any(|w| w.starts_with("libssh2/"));
        let protocols = ["ftp", "ftps", "sftp"]
            .into_iter()
            .filter(|s| supports(s) && (*s != "sftp" || sftp_pinning))
            .map(str::to_owned)
            .collect();
        Ok(FileCapabilities {
            version,
            protocols,
            passive_ftp: supports("ftp"),
            sftp_pinning,
            verified_publication: cfg!(any(windows, target_os = "linux")),
        })
    })
    .await
    .map_err(|_| unavailable())?
}

pub(super) fn validate(source: &FileSource) -> Result<Url, Problem> {
    let url = Url::parse(&source.url).map_err(|_| invalid())?;
    if source.url.len() > 8192
        || source.url.chars().any(char::is_control)
        || !matches!(url.scheme(), "ftp" | "ftps" | "sftp")
        || !url.has_host()
        || url.port() == Some(0)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path().ends_with('/')
        || url.path().is_empty()
    {
        return Err(invalid());
    }
    // curl has special FTP ";type=" and wildcard URL syntax. Always request one binary file.
    let lower = url.path().to_ascii_lowercase();
    if [";type=", "%0a", "%0d", "%00"]
        .iter()
        .any(|s| lower.contains(s))
    {
        return Err(invalid());
    }
    let username = source.username.as_deref().unwrap_or("anonymous");
    if username.is_empty()
        || username.len() > 255
        || username.contains(':')
        || username.chars().any(char::is_control)
    {
        return Err(invalid());
    }
    for path in [&source.ca_file, &source.ssh_key].into_iter().flatten() {
        if !path.is_absolute()
            || path
                .to_str()
                .is_none_or(|s| s.len() > 4096 || s.chars().any(char::is_control))
        {
            return Err(invalid());
        }
    }
    if url.scheme() == "sftp" {
        let pin = source
            .ssh_host_sha256
            .as_deref()
            .and_then(|s| s.strip_prefix("SHA256:").or(Some(s)))
            .unwrap_or("")
            .trim_end_matches('=');
        if pin.len() != 43
            || !pin
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'))
        {
            return Err(err(
                "file_host_pin_required",
                "SFTP exige la huella SHA-256 de la clave del servidor",
                "Comprueba la huella con el administrador antes de introducirla",
            ));
        }
        if source.username.is_none() || (source.account.is_none() && source.ssh_key.is_none()) {
            return Err(err(
                "file_login_required",
                "SFTP requiere usuario y autorización",
                "Elige una cuenta para este origen o indica una clave privada local",
            ));
        }
    } else if source.ssh_host_sha256.is_some() || source.ssh_key.is_some() {
        return Err(invalid());
    }
    if source.account.is_some() && source.username.is_none() {
        return Err(invalid());
    }
    if url.scheme() != "ftps" && (source.ca_file.is_some() || source.explicit_tls) {
        return Err(invalid());
    }
    if source.explicit_tls && url.port().is_none() {
        return Err(err(
            "file_explicit_port",
            "AUTH TLS requiere un puerto explícito en la URL ftps://",
            "Indica el puerto del servicio, habitualmente 21",
        ));
    }
    if url.scheme() == "ftp"
        && source.account.is_some()
        && !matches!(url.host(), Some(url::Host::Ipv4(ip)) if ip.is_loopback())
        && !matches!(url.host(),Some(url::Host::Ipv6(ip)) if ip.is_loopback())
    {
        return Err(err(
            "file_cleartext_credentials",
            "FTP transmitiría la credencial sin cifrar",
            "Usa FTPS o SFTP",
        ));
    }
    Ok(url)
}

fn option(config: &mut String, key: &str, value: &str) -> Result<(), Problem> {
    if value.chars().any(char::is_control) {
        return Err(invalid());
    }
    config.push_str(key);
    config.push_str(" = \"");
    for ch in value.chars() {
        if matches!(ch, '\\' | '"') {
            config.push('\\')
        }
        config.push(ch);
    }
    config.push_str("\"\n");
    Ok(())
}

pub(super) struct Transfer {
    pub child: Child,
    pub body: ChildStdout,
}
pub(super) async fn start(
    dir: &Path,
    source: &FileSource,
    url: &Url,
    secret: Option<&SecretToken>,
    at: u64,
    rate: Option<u64>,
) -> Result<Transfer, Problem> {
    let caps = capabilities(dir).await?;
    if !caps.protocols.iter().any(|p| p == url.scheme()) {
        return Err(unavailable());
    }
    let mut config = Zeroizing::new(String::from(
        "silent\nshow-error\ngloboff\nconnect-timeout = 12\nmax-time = 86400\nspeed-limit = 1\nspeed-time = 60\n",
    ));
    let scheme = if source.explicit_tls {
        "ftp"
    } else {
        url.scheme()
    };
    option(&mut config, "proto", &format!("={scheme}"))?;
    let transport_url = if source.explicit_tls {
        url.as_str().replacen("ftps:", "ftp:", 1)
    } else {
        url.to_string()
    };
    option(&mut config, "url", &transport_url)?;
    if scheme == "ftp" || scheme == "ftps" {
        config.push_str("ftp-pasv\nftp-skip-pasv-ip\n");
    }
    if url.scheme() == "ftps" {
        config.push_str("ssl-reqd\ntlsv1.2\n");
        if let Some(ca) = &source.ca_file {
            option(&mut config, "cacert", ca.to_str().ok_or_else(invalid)?)?;
        }
    }
    let mut credential =
        Zeroizing::new(source.username.as_deref().unwrap_or("anonymous").to_owned());
    credential.push(':');
    if source.ssh_key.is_none() {
        if let Some(secret) = secret {
            credential.push_str(secret.expose())
        } else if source.username.is_none() {
            credential.push_str("liquid@invalid.example")
        }
    }
    option(&mut config, "user", &credential)?;
    if let Some(key) = &source.ssh_key {
        option(&mut config, "key", key.to_str().ok_or_else(invalid)?)?;
        if let Some(secret) = secret {
            option(&mut config, "pass", secret.expose())?;
        }
    }
    if let Some(pin) = &source.ssh_host_sha256 {
        let bare = pin
            .strip_prefix("SHA256:")
            .unwrap_or(pin)
            .trim_end_matches('=');
        option(&mut config, "hostpubsha256", &format!("{bare}="))?;
    }
    if let Some(rate) = rate {
        option(&mut config, "limit-rate", &rate.to_string())?;
    }
    if at != 0 {
        option(&mut config, "continue-at", &at.to_string())?;
    }
    let (transfer, mut stdin) = spawn(dir, true).await?;
    // Running curl receives credentials only over its private stdin. curl's stderr is discarded.
    tokio::time::timeout(Duration::from_secs(5), async {
        stdin.write_all(config.as_bytes()).await?;
        stdin.flush().await
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(|_| unavailable())?;
    drop(stdin);
    Ok(transfer)
}
pub(super) fn exit_error(code: Option<i32>) -> Problem {
    match code {
        Some(9 | 67) => err(
            "file_authentication",
            "El servidor rechazó la autorización",
            "Comprueba usuario, contraseña o clave y reanuda",
        ),
        Some(19 | 78) => err(
            "file_not_found",
            "El servidor no encontró el archivo",
            "Comprueba la ruta y sus permisos",
        ),
        Some(31 | 33 | 36) => err(
            "file_resume_unsupported",
            "El servidor no aceptó el offset de reanudación",
            "Reinicia desde cero después de revisar el parcial",
        ),
        Some(51 | 60 | 77 | 90) => err(
            "file_peer_identity",
            "No se pudo verificar la identidad del servidor",
            "Comprueba la CA de FTPS o la huella SSH por un canal independiente",
        ),
        Some(35 | 64) => err(
            "file_tls",
            "Falló la negociación del canal TLS",
            "Comprueba el modo implícito o AUTH TLS, el puerto y el certificado",
        ),
        Some(1 | 4) => unavailable(),
        _ => err(
            "file_transport",
            "La sesión de archivos terminó antes de confirmar la transferencia",
            "Comprueba el servidor y reintenta desde el último punto durable",
        ),
    }
}
