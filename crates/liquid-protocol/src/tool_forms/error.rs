/// A local form validation error. Arguments identify registered fields or operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FormError {
    #[error("Invalid form / Formulario inválido")]
    InvalidForm,
    #[error("Invalid field / Campo inválido: {0}")]
    InvalidField(&'static str),
    #[error("Invalid form registration / Formulario mal registrado")]
    InvalidRegistration,
    #[error("Invalid UUID / UUID inválido: {0}")]
    InvalidUuid(&'static str),
    #[error("Invalid number / Número inválido: {0}")]
    InvalidNumber(&'static str),
    #[error("Use an absolute path / Usa una ruta absoluta: {0}")]
    AbsolutePath(&'static str),
    #[error("Use an absolute path / Utiliza una ruta absoluta: {0}")]
    NativeAbsolutePath(&'static str),
    #[error("Choose a listed family / Elige una familia de la lista")]
    ProviderFamily,
    #[error("Use an account only with native manifests / La cuenta requiere un manifiesto nativo")]
    NativeAccount,
    #[error("The catalog is local / El catálogo es local")]
    LocalCatalog,
    #[error("Minimum 12 bytes / Mínimo 12 bytes")]
    ShortPassphrase,
    #[error("Invalid depth / Profundidad inválida")]
    Depth,
    #[error("TLS mode / Modo TLS: implicit, explicit")]
    TlsMode,
    #[error("Unknown file operation / Operación de archivo desconocida")]
    UnknownFile,
    #[error("Use a JSON string array / Usa una lista JSON de argumentos")]
    JsonArgs,
    #[error("Use true or false / Usa true o false")]
    Boolean,
    #[error("Use abort, retry, accept-unknown")]
    WorkflowDecision,
    #[error("Unknown workflow operation / Operación desconocida")]
    UnknownWorkflow,
    #[error("Choose a .torrent file or one magnet / Elige un archivo .torrent o un magnet")]
    TorrentSource,
    #[error("Invalid file index / Índice de archivo inválido")]
    FileIndex,
    #[error("Use IP:port or [IPv6]:port / Usa IP:puerto o [IPv6]:puerto")]
    Peer,
    #[error("Unknown torrent operation / Operación torrent desconocida")]
    UnknownTorrent,
    #[error("UUID inválido / Invalid UUID")]
    RequestId,
    #[error("Dirección IP y puerto no válidos / Invalid IP and port")]
    BindAddress,
    #[error("Usa on/off / Use on/off")]
    DiscoveryToggle,
    #[error("Operación LAN desconocida / Unknown LAN operation")]
    UnknownSharing,
    #[error("S3 / WebDAV")]
    UploadKind,
    #[error("yes / no")]
    YesNo,
    #[error("Operación desconocida / Unknown operation: {0}")]
    UnknownUpload(&'static str),
    #[error("Unknown operation / Operación desconocida: {0}")]
    UnknownAutomation(&'static str),
}

#[cfg(test)]
mod tests {
    use super::super::{Group, Tool};
    use super::FormError;

    fn operation(group: Group, id: &str) -> Tool {
        *Tool::all(group)
            .iter()
            .find(|tool| tool.id() == id)
            .unwrap()
    }

    fn reject(tool: Tool, values: &[String], expected: FormError, legacy: &str) {
        assert_eq!(tool.checked_command(values).unwrap_err(), expected);
        assert_eq!(tool.command(values).unwrap_err(), legacy);
    }

    #[test]
    fn input_constraints_return_registered_ids_without_disclosing_input() {
        reject(
            Tool::VaultLock,
            &["unexpected".into()],
            FormError::InvalidForm,
            "Invalid form / Formulario inválido",
        );
        for value in ["", "secret\u{1}value", &"密".repeat(2731)] {
            reject(
                Tool::VaultUnlock,
                &[value.to_owned()],
                FormError::InvalidField("passphrase"),
                "Invalid field / Campo inválido: passphrase",
            );
        }
        reject(
            Tool::VaultUnlock,
            &["short".into()],
            FormError::ShortPassphrase,
            "Minimum 12 bytes / Mínimo 12 bytes",
        );
        // Choices are checked at their declared field, before the operation-specific parser.
        for group in Group::ALL {
            for &tool in Tool::all(group) {
                for (index, field) in tool
                    .fields()
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !f.choices.is_empty())
                {
                    let mut values = tool.values(&[]);
                    for (f, v) in tool.fields().iter().zip(&mut values) {
                        if f.required && v.is_empty() {
                            *v = "fixture".into();
                        }
                    }
                    values[index] = "unregistered choice".into();
                    reject(
                        tool,
                        &values,
                        FormError::InvalidField(field.id),
                        &format!("Invalid field / Campo inválido: {}", field.id),
                    );
                }
            }
        }
    }

    #[test]
    fn syntax_and_domain_failures_keep_the_legacy_cli_diagnostic() {
        let temp = std::env::temp_dir();
        let absolute = temp.to_str().unwrap();
        type Overrides<'a> = &'a [(&'a str, &'a str)];
        let cases: &[(Tool, Overrides<'_>, FormError, &str)] = &[
            (
                Tool::Grab,
                &[("url", "fixture"), ("depth", "negative")],
                FormError::Depth,
                "Invalid depth / Profundidad inválida",
            ),
            (
                Tool::RetryJob,
                &[("id", "bad"), ("revision", "1")],
                FormError::InvalidUuid("id"),
                "Invalid UUID / UUID inválido: id",
            ),
            (
                Tool::Read,
                &[
                    ("id", "00000000-0000-0000-0000-000000000001"),
                    ("length", "-1"),
                ],
                FormError::InvalidNumber("length"),
                "Invalid number / Número inválido: length",
            ),
            (
                Tool::ReviewPlugin,
                &[("package", "relative"), ("trusted-key", "fixture")],
                FormError::NativeAbsolutePath("package"),
                "Use an absolute path / Utiliza una ruta absoluta: package",
            ),
            (
                Tool::Start,
                &[
                    ("url", "fixture"),
                    ("output", absolute),
                    ("format", "one"),
                    ("account", "id"),
                ],
                FormError::NativeAccount,
                "Use an account only with native manifests / La cuenta requiere un manifiesto nativo",
            ),
            (
                operation(Group::Torrents, "prepare"),
                &[],
                FormError::TorrentSource,
                "Choose a .torrent file or one magnet / Elige un archivo .torrent o un magnet",
            ),
            (
                operation(Group::Torrents, "start"),
                &[
                    ("id", "id"),
                    ("output", absolute),
                    ("snapshot", "copy"),
                    ("files", "1,abc"),
                ],
                FormError::FileIndex,
                "Invalid file index / Índice de archivo inválido",
            ),
            (
                operation(Group::Torrents, "start"),
                &[
                    ("id", "id"),
                    ("output", absolute),
                    ("snapshot", "copy"),
                    ("files", "1"),
                    ("peers", "peer"),
                ],
                FormError::Peer,
                "Use IP:port or [IPv6]:port / Usa IP:puerto o [IPv6]:puerto",
            ),
            (
                operation(Group::Sharing, "listen"),
                &[("address", "missing-port")],
                FormError::BindAddress,
                "Dirección IP y puerto no válidos / Invalid IP and port",
            ),
            (
                operation(Group::Workflows, "preview-command"),
                &[
                    ("rule", "test"),
                    ("program", absolute),
                    ("arguments", "[1]"),
                ],
                FormError::JsonArgs,
                "Use a JSON string array / Usa una lista JSON de argumentos",
            ),
            (
                operation(Group::Files, "start"),
                &[("url", "fixture"), ("output", "relative")],
                FormError::AbsolutePath("output"),
                "Use an absolute path / Usa una ruta absoluta: output",
            ),
        ];
        for &(tool, overrides, expected, legacy) in cases {
            reject(tool, &tool.values(overrides), expected, legacy);
        }
        let accepted = Tool::VaultUnlock.values(&[("passphrase", "秘密の合言葉")]);
        assert!(Tool::VaultUnlock.checked_command(&accepted).is_ok());
        let values = Tool::Read.values(&[
            ("id", "00000000-0000-0000-0000-000000000001"),
            ("offset", "9"),
        ]);
        let typed = serde_json::to_value(Tool::Read.checked_command(&values).unwrap()).unwrap();
        assert_eq!(
            typed,
            serde_json::to_value(Tool::Read.command(&values).unwrap()).unwrap()
        );
    }
}
