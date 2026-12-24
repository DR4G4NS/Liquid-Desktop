use crate::{Language, emit_json, report_transport, safe_text};
use clap::{
    Arg, ArgAction, ArgMatches, Command as Parser, Error, FromArgMatches, Subcommand,
    error::ErrorKind,
};
use liquid_i18n::{tool_catalog_lines, tool_label, tool_reply_lines};
use liquid_protocol::{
    PROTOCOL_VERSION, Reply,
    client::Client,
    tool_forms::{Group, InputKind, Tool, allow_sensitive_reply, public_reply_for},
};
use std::io::{self, IsTerminal, Read, Write};

pub struct Invocation {
    tool: Tool,
    values: Vec<String>,
    from_stdin: Vec<usize>,
    selection: Option<CrawlSelection>,
    resource: Option<ResourceSelection>,
}

// Machine output preserves its existing diagnostic strings.
fn selection_error(locale: Option<Language>, key: &'static str, machine: &'static str) -> String {
    locale.map_or_else(|| machine.to_owned(), |lang| liquid_i18n::text(lang, key))
}

fn form_command(
    tool: Tool,
    values: &[String],
    locale: Option<Language>,
) -> Result<liquid_protocol::Command, String> {
    tool.checked_command(values).map_err(|error| match locale {
        Some(lang) => liquid_i18n::tool_form_error(lang, tool, error),
        None => error.to_string(),
    })
}

struct ResourceSelection {
    id: String,
    sha256: String,
    output: String,
    request_id: Option<String>,
}
impl ResourceSelection {
    fn command(
        &self,
        items: &[liquid_protocol::providers::ResolvedItem],
        locale: Option<Language>,
    ) -> Result<liquid_protocol::Command, String> {
        let hash = liquid_protocol::normalize_sha256(&self.sha256).map_err(|_| {
            selection_error(
                locale,
                "cli-input-hash",
                "Invalid SHA-256 / SHA-256 inválido",
            )
        })?;
        let item = items.iter().find(|i| i.id == self.id).ok_or_else(|| {
            selection_error(
                locale,
                "cli-input-resource-unavailable",
                "Resource unavailable / Recurso no disponible",
            )
        })?;
        if item.backend != liquid_protocol::providers::ProviderBackend::NativeHttp
            || item.sha256.as_ref() != Some(&hash)
        {
            return Err(selection_error(
                locale,
                "cli-input-changed-resource",
                "HTTP resource or expected SHA-256 changed. Review the resolution / Cambió el recurso HTTP o su SHA-256. Revisa la resolución",
            ));
        }
        let mut fields = vec![
            ("url", item.url.as_str()),
            ("output", self.output.as_str()),
            ("sha256", hash.as_str()),
        ];
        if let Some(id) = &self.request_id {
            fields.push(("request-id", id.as_str()));
        }
        form_command(
            Tool::SaveResolved,
            &Tool::SaveResolved.values(&fields),
            locale,
        )
    }
}

const RESOURCE_ARGS: [(&str, &str); 4] = [
    (
        "save-item",
        "tools-flag-reviewed-http-resource-id-to-save-as-a-held-j",
    ),
    ("expect-sha256", "tools-flag-reviewed-resource-sha-256"),
    ("output", "tools-flag-absolute-output-file"),
    (
        "request-id",
        "tools-flag-optional-uuid-to-replay-job-creation",
    ),
];

struct CrawlSelection {
    indexes: String,
    digest: String,
    directory: String,
    request_id: Option<String>,
}
impl CrawlSelection {
    fn command(
        &self,
        urls: &[String],
        locale: Option<Language>,
    ) -> Result<liquid_protocol::Command, String> {
        if self.digest != liquid_protocol::tool_forms::preview_digest(urls) {
            return Err(selection_error(
                locale,
                "cli-input-changed-preview",
                "Preview changed. Review the new scan / La vista previa cambió. Revisa la nueva exploración",
            ));
        }
        let mut selected = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for item in self.indexes.split(',') {
            let index = item
                .parse::<usize>()
                .ok()
                .and_then(|i| i.checked_sub(1))
                .ok_or_else(|| {
                    selection_error(
                        locale,
                        "cli-input-selection-index",
                        "Invalid selection / Selección inválida",
                    )
                })?;
            if !seen.insert(index) {
                return Err(selection_error(
                    locale,
                    "cli-input-duplicate-index",
                    "Duplicate selection / Selección duplicada",
                ));
            }
            selected.push(
                urls.get(index)
                    .ok_or_else(|| {
                        selection_error(
                            locale,
                            "cli-input-unknown-index",
                            "Unknown index / Índice desconocido",
                        )
                    })?
                    .as_str(),
            );
        }
        let input = selected.join("\n");
        let mut values = Tool::Metalink.values(&[("text", &input), ("directory", &self.directory)]);
        if let Some(id) = &self.request_id {
            let idx = Tool::Metalink
                .fields()
                .iter()
                .position(|f| f.id == "request-id")
                .expect("batch key");
            values[idx].clone_from(id);
        }
        form_command(Tool::Metalink, &values, locale)
    }
}
const CRAWL_ARGS: [(&str, &str); 4] = [
    (
        "select",
        "tools-flag-reviewed-one-based-indexes-comma-separated",
    ),
    ("if-preview", "tools-flag-exact-preview-sha-256"),
    ("directory", "tools-flag-existing-batch-directory"),
    (
        "request-id",
        "tools-flag-optional-uuid-to-replay-batch-creation",
    ),
];
impl Invocation {
    pub fn offline(&self) -> bool {
        self.tool == Tool::Catalog
    }
}
fn multiple_stdin(tool: Tool) -> bool {
    tool.fields()
        .iter()
        .filter(|f| matches!(f.kind, InputKind::Multiline | InputKind::Secret))
        .count()
        > 1
}
fn stdin_flag(id: &str) -> String {
    format!("{id}-stdin")
}

fn groups(mut parser: Parser, english: bool) -> Parser {
    for group in Group::ALL {
        let mut section = Parser::new(group.id())
            .about(tool_label(english, group.label_key()))
            .subcommand_required(true);
        for &tool in Tool::all(group) {
            let mut op = Parser::new(tool.id()).about(tool_label(english, tool.label_key()));
            for field in tool.fields() {
                if matches!(field.kind, InputKind::Secret | InputKind::Multiline) {
                    let flag = stdin_flag(field.id);
                    let help = if field.kind == InputKind::Secret {
                        "tools-cli-read-the-secret-from-piped-stdin"
                    } else {
                        "tools-cli-read-field-from-stdin"
                    };
                    op = op.arg(
                        Arg::new(flag.clone())
                            .long(flag)
                            .required(field.required)
                            .action(ArgAction::SetTrue)
                            .help(format!(
                                "{} · {}",
                                tool_label(english, field.label_key()),
                                tool_label(english, help)
                            )),
                    );
                } else {
                    let mut arg = Arg::new(field.id)
                        .long(field.id)
                        .action(ArgAction::Set)
                        .help(tool_label(english, field.label_key()));
                    arg = match field.kind {
                        InputKind::Directory => arg.value_hint(clap::ValueHint::DirPath),
                        InputKind::File => arg.value_hint(clap::ValueHint::FilePath),
                        _ => arg,
                    };
                    if field.default.is_empty() {
                        arg = arg.required(field.required);
                    } else {
                        arg = arg.default_value(field.default);
                    }
                    if !field.choices.is_empty() {
                        arg = arg.value_parser(clap::builder::PossibleValuesParser::new(
                            field.choices.iter().copied(),
                        ));
                    }
                    op = op.arg(arg);
                }
            }
            if multiple_stdin(tool) {
                op = op.after_help(tool_label(english, "tools-cli-pipe-json-object"));
            }
            if tool == Tool::Grab {
                for (key, msg) in CRAWL_ARGS {
                    let mut arg = Arg::new(key).long(key).help(tool_label(english, msg));
                    if key == "directory" {
                        arg = arg.value_hint(clap::ValueHint::DirPath);
                    }
                    if key == "select" {
                        arg = arg.requires_all(["directory", "if-preview"])
                    } else {
                        arg = arg.requires("select")
                    }
                    op = op.arg(arg);
                }
            }
            if tool == Tool::Resolve {
                for (key, msg) in RESOURCE_ARGS {
                    let mut arg = Arg::new(key).long(key).help(tool_label(english, msg));
                    if key == "output" {
                        arg = arg.value_hint(clap::ValueHint::FilePath);
                    }
                    op = op.arg(if key == "save-item" {
                        arg.requires_all(["expect-sha256", "output"])
                    } else {
                        arg.requires("save-item")
                    });
                }
            }
            section = section.subcommand(op);
        }
        parser = parser.subcommand(section);
    }
    parser
}
impl Subcommand for Invocation {
    fn augment_subcommands(cmd: Parser) -> Parser {
        groups(cmd, true)
    }
    fn augment_subcommands_for_update(cmd: Parser) -> Parser {
        groups(cmd, true)
    }
    fn has_subcommand(name: &str) -> bool {
        Group::ALL.iter().any(|g| g.id() == name)
    }
}
impl FromArgMatches for Invocation {
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, Error> {
        let (name, section) = matches
            .subcommand()
            .ok_or_else(|| Error::raw(ErrorKind::MissingSubcommand, "Missing group"))?;
        let group = Group::ALL
            .into_iter()
            .find(|g| g.id() == name)
            .ok_or_else(|| Error::raw(ErrorKind::InvalidSubcommand, "Invalid group"))?;
        let (name, args) = section
            .subcommand()
            .ok_or_else(|| Error::raw(ErrorKind::MissingSubcommand, "Missing operation"))?;
        let tool = *Tool::all(group)
            .iter()
            .find(|t| t.id() == name)
            .ok_or_else(|| Error::raw(ErrorKind::InvalidSubcommand, "Invalid operation"))?;
        let mut values = tool.values(&[]);
        let mut from_stdin = Vec::new();
        for (i, f) in tool.fields().iter().enumerate() {
            if matches!(f.kind, InputKind::Secret | InputKind::Multiline) {
                if args.get_flag(&stdin_flag(f.id)) {
                    from_stdin.push(i);
                }
            } else if let Some(value) = args.get_one::<String>(f.id) {
                values[i].clone_from(value);
            }
        }
        let selection = if tool == Tool::Grab {
            args.get_one::<String>("select")
                .map(|indexes| CrawlSelection {
                    indexes: indexes.clone(),
                    digest: args
                        .get_one::<String>("if-preview")
                        .expect("required with select")
                        .clone(),
                    directory: args
                        .get_one::<String>("directory")
                        .expect("required with select")
                        .clone(),
                    request_id: args.get_one::<String>("request-id").cloned(),
                })
        } else {
            None
        };
        let resource = if tool == Tool::Resolve {
            args.get_one::<String>("save-item")
                .map(|id| ResourceSelection {
                    id: id.clone(),
                    sha256: args
                        .get_one::<String>("expect-sha256")
                        .expect("required with save-item")
                        .clone(),
                    output: args
                        .get_one::<String>("output")
                        .expect("required with save-item")
                        .clone(),
                    request_id: args.get_one::<String>("request-id").cloned(),
                })
        } else {
            None
        };
        Ok(Self {
            resource,
            selection,
            tool,
            values,
            from_stdin,
        })
    }
    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}
pub fn localize_help(mut cmd: Parser, lang: Language) -> Parser {
    for g in Group::ALL {
        cmd = cmd.mut_subcommand(g.id(), |mut section| {
            section = section.about(tool_label(lang, g.label_key()));
            for &t in Tool::all(g) {
                section = section.mut_subcommand(t.id(), |mut action| {
                    for f in t.fields() {
                        let (key, descr) =
                            if matches!(f.kind, InputKind::Secret | InputKind::Multiline) {
                                let help = if f.kind == InputKind::Secret {
                                    "tools-cli-read-the-secret-from-piped-stdin"
                                } else {
                                    "tools-cli-read-field-from-stdin"
                                };
                                (
                                    stdin_flag(f.id),
                                    format!(
                                        "{} · {}",
                                        tool_label(lang, f.label_key()),
                                        tool_label(lang, help)
                                    ),
                                )
                            } else {
                                (f.id.to_owned(), tool_label(lang, f.label_key()).to_owned())
                            };
                        action = action.mut_arg(key, |arg| arg.help(descr));
                    }
                    if t == Tool::Resolve {
                        for (key, msg) in RESOURCE_ARGS {
                            action = action.mut_arg(key, |a| a.help(tool_label(lang, msg)));
                        }
                    }
                    if t == Tool::Grab {
                        for (key, msg) in CRAWL_ARGS {
                            action = action.mut_arg(key, |a| a.help(tool_label(lang, msg)));
                        }
                    }
                    if multiple_stdin(t) {
                        action = action.after_help(tool_label(lang, "tools-cli-pipe-json-object"));
                    }
                    action.about(tool_label(lang, t.label_key()))
                });
            }
            section
        });
    }
    cmd
}
fn fail(code: &str, t: &str, json: bool) -> u8 {
    if json {
        let _ = emit_json(
            &serde_json::json!({"schema_version":PROTOCOL_VERSION,"error":code,"action":t}),
        );
    } else {
        eprintln!("{}", safe_text(t));
    }
    2
}
fn read_fields(reader: impl Read, input: &mut Invocation) -> Result<(), &'static str> {
    let specs = input.tool.fields();
    let limit = |i: usize| {
        if specs[i].kind == InputKind::Secret {
            8192
        } else {
            liquid_protocol::batch::MAX_BATCH_TEXT_BYTES
        }
    };
    let slots = &input.from_stdin;
    let invalid = "tools-cli-input-exceeds-the-limit-or-is-not-utf-8";
    let max = if slots.len() == 1 {
        limit(slots[0])
    } else {
        liquid_protocol::MAX_FRAME
    };
    let mut text = String::new();
    reader
        .take((max + 1) as u64)
        .read_to_string(&mut text)
        .map_err(|_| invalid)?;
    if text.len() > max {
        return Err(invalid);
    }
    if let [i] = slots.as_slice() {
        if specs[*i].kind == InputKind::Secret && text.ends_with('\n') {
            text.pop();
            if text.ends_with('\r') {
                text.pop();
            }
        }
        input.values[*i] = text;
    } else {
        let error = "tools-cli-pipe-json-object";
        let mut fields: std::collections::BTreeMap<String, String> =
            serde_json::from_str(&text).map_err(|_| error)?;
        if fields.len() != slots.len() {
            return Err(error);
        }
        for &i in slots {
            let value = fields.remove(specs[i].id).ok_or(error)?;
            if value.len() > limit(i) {
                return Err(invalid);
            }
            input.values[i] = value;
        }
    }
    Ok(())
}
pub async fn execute(client: &Client, mut input: Invocation, json: bool, lang: Language) -> u8 {
    if input.tool == Tool::Catalog {
        if json {
            return u8::from(emit_json(&serde_json::json!({"schema_version":PROTOCOL_VERSION,"catalog_version":liquid_protocol::providers::CATALOG_VERSION,"providers":liquid_protocol::providers::PROVIDERS})).is_err());
        }
        return print_lines(tool_catalog_lines(lang));
    }
    if !input.from_stdin.is_empty() {
        let input_locale = if json { Language::En } else { lang };
        let stdin = io::stdin();
        if stdin.is_terminal() {
            return fail(
                "redirect_stdin",
                tool_label(input_locale, "tools-cli-redirect-standard-input"),
                json,
            );
        }
        if let Err(key) = read_fields(stdin.lock(), &mut input) {
            return fail("invalid_input", tool_label(input_locale, key), json);
        }
    }
    let human_locale = (!json).then_some(lang);
    let command = match form_command(input.tool, &input.values, human_locale) {
        Ok(command) => command,
        Err(error) => return fail("invalid_input", &error, json),
    };
    let selection = input.selection.take();
    let resource = input.resource.take();
    let origin = input.tool;
    drop(input);
    let mut reply = match client.call(command).await {
        Ok(r) => r,
        Err(e) => return report_transport(&e, json),
    };
    let follow_up = match (selection, resource, &reply) {
        (Some(selection), _, Reply::Discovery(report)) => {
            Some(selection.command(&report.urls, human_locale))
        }
        (
            _,
            Some(selection),
            Reply::Provider(liquid_protocol::providers::ProviderReply::Resolution { items }),
        ) => Some(selection.command(items, human_locale)),
        _ => None,
    };
    if let Some(result) = follow_up {
        let command = match result {
            Ok(c) => c,
            Err(e) => return fail("invalid_selection", &e, json),
        };
        reply = match client.call(command).await {
            Ok(r) => r,
            Err(e) => return report_transport(&e, json),
        };
    }
    print_reply_for(&reply, Some(origin), json, lang)
}
pub(super) fn print_tool_reply(reply: &Reply, json: bool, lang: Language) -> u8 {
    print_reply_for(reply, None, json, lang)
}
fn print_reply_for(reply: &Reply, origin: Option<Tool>, json: bool, lang: Language) -> u8 {
    if !allow_sensitive_reply(reply, origin) {
        return report_transport("Unexpected reply", json);
    }
    let exit = match reply {
        Reply::Provider(liquid_protocol::providers::ProviderReply::Interaction { .. }) => 3,
        Reply::Error(_) => 1,
        _ => 0,
    };
    if json {
        let Some(result) = public_reply_for(reply, origin) else {
            return report_transport("Unexpected reply", true);
        };
        if emit_json(&serde_json::json!({"schema_version":PROTOCOL_VERSION,"reply":result}))
            .is_err()
        {
            return 1;
        }
    } else if let Some(lines) = tool_reply_lines(reply, lang) {
        if print_lines(lines) != 0 {
            return 1;
        }
    } else {
        return report_transport("Unexpected reply", false);
    }
    exit
}
fn print_lines(lines: Vec<String>) -> u8 {
    let mut stdout = io::stdout().lock();
    for line in lines {
        if let Err(e) = writeln!(stdout, "{}", safe_text(&line)) {
            return u8::from(e.kind() != io::ErrorKind::BrokenPipe);
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};

    #[test]
    fn tool_flags_are_scoped_and_credentials_require_piped_input() {
        crate::Args::command().debug_assert();
        let parse = |args: &str| crate::Args::try_parse_from(args.split_whitespace());
        let invocation = parse("liquid providers vault-example").err().unwrap();
        assert_eq!(invocation.kind(), ErrorKind::InvalidSubcommand);
        assert!(parse("liquid providers authorize --label demo --origin https://example.invalid --token synthetic").is_err());
        assert!(parse("liquid providers authorize --label demo --origin https://example.invalid --token-stdin").is_ok());
        assert!(parse("liquid providers unlock-vault --passphrase-stdin").is_ok());
        assert!(
            parse("liquid media inspect --url http://example.invalid/index.m3u8 --token-stdin")
                .is_err()
        );
        let args=parse("liquid media start --url http://example.invalid/index.m3u8 --output /tmp/x.mkv --tracks audio,video").unwrap();
        let crate::Action::Tools(input) = args.command else {
            panic!("Wrong command")
        };
        assert_eq!(input.tool, Tool::Start);
        assert_eq!(
            Tool::Start
                .fields()
                .iter()
                .zip(input.values)
                .find(|(f, _)| f.id == "tracks")
                .unwrap()
                .1,
            "audio,video"
        );
    }
    #[test]
    fn multiple_piped_fields_are_named_bounded_and_never_command_line_secrets() {
        use liquid_protocol::tool_forms::{DomainOperation, Input};
        const FIELDS: &[Input] = &[
            Input::new("secret", InputKind::Secret, true, "", "tools-field-token"),
            Input::new(
                "contents",
                InputKind::Multiline,
                true,
                "",
                "tools-field-content",
            ),
        ];
        let tool = Tool::Domain(&DomainOperation {
            group: Group::Workflows,
            id: "test",
            label: "test",
            confirm: true,
            fields: FIELDS,
        });
        let mut input = Invocation {
            tool,
            values: tool.values(&[]),
            from_stdin: vec![0, 1],
            selection: None,
            resource: None,
        };
        read_fields(
            br#"{"contents":"two\nlines","secret":"fixture"}"#.as_slice(),
            &mut input,
        )
        .unwrap();
        assert_eq!(
            input.values,
            [
                "fixture",
                "two
lines"
            ]
        );
        for invalid in [r#"{"secret":"fixture"}"#, r#"{"unknown":"","contents":""}"#] {
            assert!(read_fields(invalid.as_bytes(), &mut input).is_err());
        }
        let large = serde_json::json!({"secret":"x".repeat(8193),"contents":""}).to_string();
        assert!(read_fields(large.as_bytes(), &mut input).is_err());
    }
}
