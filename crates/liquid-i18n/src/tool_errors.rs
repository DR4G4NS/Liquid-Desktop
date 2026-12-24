//! Human-readable validation of shared tool forms. Machine clients retain the
//! original diagnostic through FormError's Display implementation.
use crate::{Arg, Locale, format, text, tool_label};
use liquid_protocol::tool_forms::{FormError, Tool};

pub fn tool_form_error(locale: Locale, tool: Tool, error: FormError) -> String {
    use FormError::*;
    let input = |id| tool.fields().iter().find(|field| field.id == id);
    let field_message = |key, id: &'static str| {
        let label = input(id).map_or(id, |f| tool_label(locale, f.label_key()));
        format(locale, key, &[("field", Arg::Text(label))])
    };
    let choices = |options: &str| {
        format(
            locale,
            "tools-input-choice",
            &[("options", Arg::Text(options))],
        )
    };
    match error {
        InvalidField(id) => {
            let mut message = field_message("tools-input-field", id);
            if let Some(field) = input(id).filter(|field| !field.choices.is_empty()) {
                message.push(' ');
                message.push_str(&choices(&field.choices.join(", ")));
            }
            message
        }
        InvalidUuid(id) => field_message("tools-input-uuid", id),
        InvalidNumber("interface") => field_message("tools-input-field", "interface"),
        InvalidNumber(id) => field_message("tools-input-number", id),
        AbsolutePath(id) | NativeAbsolutePath(id) => field_message("tools-input-path", id),
        RequestId => field_message("tools-input-uuid", "request-id"),
        Depth => field_message("tools-input-number", "depth"),
        TlsMode => choices("implicit, explicit"),
        Boolean => choices("true, false"),
        WorkflowDecision => choices("abort, retry, accept-unknown"),
        DiscoveryToggle => choices("on, off"),
        UploadKind => choices("s3, webdav"),
        YesNo => choices("yes, no"),
        ProviderFamily => choices("direct, collection, session, media"),
        NativeAccount => text(locale, "tools-input-native-account"),
        LocalCatalog => text(locale, "tools-input-local-catalog"),
        ShortPassphrase => text(locale, "tools-input-passphrase"),
        JsonArgs => text(locale, "tools-input-json-args"),
        TorrentSource => text(locale, "tools-input-torrent-source"),
        FileIndex => text(locale, "tools-input-file-index"),
        Peer | BindAddress => text(locale, "tools-input-ip-port"),
        InvalidForm | InvalidRegistration | UnknownFile | UnknownWorkflow | UnknownTorrent
        | UnknownSharing | UnknownUpload(_) | UnknownAutomation(_) => {
            text(locale, "tools-input-invalid-form")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_tool_errors_keep_translated_guidance_distinct_from_machine_diagnostics() {
        let candidate = "sensitive-🗝️";
        let error = Tool::VaultUnlock
            .checked_command(&Tool::VaultUnlock.values(&[("passphrase", "x")]))
            .unwrap_err();
        assert_eq!(error, FormError::ShortPassphrase);
        for locale in Locale::ALL {
            let hint = tool_form_error(locale, Tool::VaultUnlock, error);
            assert_eq!(hint, text(locale, "tools-input-passphrase"));
            assert!(hint.contains("12"));
            assert!(!hint.contains(candidate));
        }
        let values = Tool::SaveResolved.values(&[
            ("url", "https://fixture.invalid/x"),
            ("output", candidate),
            (
                "sha256",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
        ]);
        let error = Tool::SaveResolved.checked_command(&values).unwrap_err();
        assert!(matches!(error, FormError::NativeAbsolutePath("output")));
        let arabic = tool_form_error(Locale::Ar, Tool::SaveResolved, error);
        assert!(arabic.contains("مسار"));
        assert!(!arabic.contains(candidate));
        assert_eq!(
            Tool::SaveResolved.command(&values).unwrap_err(),
            error.to_string()
        );
    }
}
