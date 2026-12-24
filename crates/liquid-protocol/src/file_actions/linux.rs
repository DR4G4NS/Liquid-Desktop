//! Client-side desktop requests over the user's session bus.
//! Request handles are per call. No portal response can acknowledge another action.
use super::{FileAction, Problem, Uuid, invalid_path, problem};
use async_io::Timer;
use futures_lite::{StreamExt, future};
use std::{
    collections::HashMap,
    fs::File,
    path::Path,
    time::{Duration, Instant},
};
use zbus::{
    Connection, MatchRule, Message, MessageStream,
    connection::Builder,
    fdo::{DBusProxy, Error as BusError},
    message::Type,
    names::{OwnedUniqueName, WellKnownName},
    zvariant::{Fd, OwnedObjectPath, Value},
};

const DESKTOP: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const MANAGER: &str = "org.freedesktop.FileManager1";
const LIMIT: Duration = Duration::from_secs(12);

fn service_unavailable() -> Problem {
    problem(
        "file_action_service_unavailable",
        "El servicio de escritorio no está disponible",
        "Comprueba el portal de escritorio o el gestor de archivos de tu sesión",
    )
}

fn uncertain() -> Problem {
    problem(
        "file_action_outcome_unknown",
        "No se pudo confirmar la acción del escritorio",
        "Comprueba tus aplicaciones antes de volver a solicitar la acción",
    )
}

fn rejected() -> Problem {
    problem(
        "file_action_rejected",
        "El escritorio rechazó la acción",
        "Comprueba el servicio y la asociación del archivo antes de solicitar otra acción",
    )
}

fn call_error(error: zbus::Error) -> Problem {
    // Transport errors (including loss after delivery) cannot prove rejection.
    if let zbus::Error::MethodError(name, _, _) = error {
        match name.as_str() {
            "org.freedesktop.DBus.Error.UnknownMethod"
            | "org.freedesktop.DBus.Error.UnknownInterface"
            | "org.freedesktop.DBus.Error.UnknownObject"
            | "org.freedesktop.DBus.Error.ServiceUnknown"
            | "org.freedesktop.DBus.Error.NameHasNoOwner" => return service_unavailable(),
            "org.freedesktop.portal.Error.NotAllowed"
            | "org.freedesktop.DBus.Error.AccessDenied"
            | "org.freedesktop.DBus.Error.InvalidArgs" => return rejected(),
            _ => {}
        }
    }
    uncertain()
}

// A single deadline covers connect, activation, subscriptions, method call and
// response. The caller must distinguish an unsent operation from lost feedback.
async fn before<T>(
    deadline: Instant,
    operation: impl Future<Output = Result<T, Problem>>,
    timeout: fn() -> Problem,
) -> Result<T, Problem> {
    if Instant::now() >= deadline {
        return Err(timeout());
    }
    future::or(operation, async {
        Timer::at(deadline).await;
        Err(timeout())
    })
    .await
}

async fn owner(connection: &Connection, service: &'static str) -> Result<OwnedUniqueName, Problem> {
    let name = WellKnownName::try_from(service).map_err(|_| service_unavailable())?;
    let dbus = DBusProxy::new(connection)
        .await
        .map_err(|_| service_unavailable())?;
    match dbus.get_name_owner(name.clone().into()).await {
        Ok(owner) => Ok(owner),
        Err(BusError::NameHasNoOwner(_)) => {
            dbus.start_service_by_name(name.clone(), 0)
                .await
                .map_err(|_| service_unavailable())?;
            dbus.get_name_owner(name.into())
                .await
                .map_err(|_| service_unavailable())
        }
        Err(_) => Err(service_unavailable()),
    }
}

pub(super) fn dispatch(path: &Path, file: &File, action: FileAction) -> Result<(), Problem> {
    let deadline = Instant::now() + LIMIT;
    async_io::block_on(async {
        let (connection, owner) = before(
            deadline,
            async {
                let connection = Builder::session()
                    .map_err(|_| service_unavailable())?
                    .max_queued(8)
                    .build()
                    .await
                    .map_err(|_| service_unavailable())?;
                let service = if action == FileAction::RevealFile {
                    MANAGER
                } else {
                    DESKTOP
                };
                let owner = owner(&connection, service).await?;
                Ok((connection, owner))
            },
            service_unavailable,
        )
        .await?;
        if action == FileAction::RevealFile {
            let uri = reveal_uri(path)?;
            return before(
                deadline,
                async {
                    let reply = connection
                        .call_method(
                            Some(owner.as_str()),
                            "/org/freedesktop/FileManager1",
                            Some(MANAGER),
                            "ShowItems",
                            &([uri.as_str()].as_slice(), ""),
                        )
                        .await
                        .map_err(call_error)?;
                    check_reply(&reply, &owner)?;
                    reply.body().deserialize::<()>().map_err(|_| uncertain())
                },
                uncertain,
            )
            .await;
        }
        open(&connection, &owner, file, deadline).await
    })
}

fn reveal_uri(path: &Path) -> Result<url::Url, Problem> {
    // A consumer can normalize ".." while parsing the URI. Across a symlink
    // this can select a different object from the one whose handle we checked.
    if path
        .components()
        .any(|part| part == std::path::Component::ParentDir)
    {
        return Err(invalid_path());
    }
    url::Url::from_file_path(path).map_err(|_| invalid_path())
}

fn check_reply(message: &Message, owner: &OwnedUniqueName) -> Result<(), Problem> {
    if message.header().sender().map(|name| name.as_str()) != Some(owner.as_str())
        || message.body().len() > 64 * 1024
    {
        return Err(uncertain());
    }
    Ok(())
}

async fn open(
    connection: &Connection,
    owner: &OwnedUniqueName,
    file: &File,
    deadline: Instant,
) -> Result<(), Problem> {
    let token = format!("liquid_{}", Uuid::new_v4().simple());
    let sender = connection
        .unique_name()
        .and_then(|name| name.as_str().strip_prefix(':'))
        .ok_or_else(service_unavailable)?
        .replace('.', "_");
    let expected = format!("{PORTAL_PATH}/request/{sender}/{token}");
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(owner.as_str())
        .and_then(|r| r.path(expected.as_str()))
        .and_then(|r| r.interface("org.freedesktop.portal.Request"))
        .and_then(|r| r.member("Response"))
        .map_err(|_| service_unavailable())?
        .build();
    // Install the subscription before dispatch; the response may precede the method reply.
    let mut signals = before(
        deadline,
        async {
            MessageStream::for_match_rule(rule, connection, Some(2))
                .await
                .map_err(|_| service_unavailable())
        },
        service_unavailable,
    )
    .await?;
    before(
        deadline,
        async {
            let options = HashMap::from([("handle_token", Value::from(token.as_str()))]);
            let reply = connection
                .call_method(
                    Some(owner.as_str()),
                    PORTAL_PATH,
                    Some("org.freedesktop.portal.OpenURI"),
                    "OpenFile",
                    &("", Fd::from(file), options),
                )
                .await
                .map_err(call_error)?;
            check_reply(&reply, owner)?;
            let handle: OwnedObjectPath = reply.body().deserialize().map_err(|_| uncertain())?;
            if handle.as_str() != expected {
                return Err(uncertain());
            }
            let signal = signals
                .next()
                .await
                .ok_or_else(uncertain)?
                .map_err(|_| uncertain())?;
            check_reply(&signal, owner)?;
            let (response, _): (u32, HashMap<&str, Value<'_>>) =
                signal.body().deserialize().map_err(|_| uncertain())?;
            match response {
                0 => Ok(()),
                1 => Err(problem(
                    "file_action_cancelled",
                    "El portal canceló la solicitud",
                    "Solicita la acción de nuevo sólo si quieres abrir esta ubicación",
                )),
                2 => Err(rejected()),
                _ => Err(uncertain()),
            }
        },
        uncertain,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    #[test]
    fn reveal_uri_preserves_unix_bytes_and_rejects_parent_aliases() {
        let path = Path::new(OsStr::from_bytes(b"/tmp/f\xff%25#? x"));
        let uri = reveal_uri(path).unwrap();
        assert_eq!(uri.as_str(), "file:///tmp/f%FF%2525%23%3F%20x");
        assert_eq!(uri.to_file_path().unwrap(), path);
        assert_eq!(
            reveal_uri(Path::new("/tmp/link/../file")).unwrap_err().code,
            "invalid_artifact_path"
        );
    }
}
