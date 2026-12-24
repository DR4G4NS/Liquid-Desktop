//! Static shell setup from the same command graph as the parser. Never uses IPC.
mod elvish;
use crate::Language;
use clap::{Command, ValueHint};
use clap_complete::{Generator, Shell};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    process::ExitCode,
};

pub(super) fn localize_help(command: Command, language: Language) -> Command {
    let tr = |key| liquid_i18n::text(crate::downloads::locale(language), key);
    command.mut_subcommand("completions", |sub| {
        sub.about(tr("completion-cli-about"))
            .mut_arg("shell", |arg| arg.help(tr("completion-cli-shell")))
    })
}

fn write_script(
    mut command: Command,
    shell: Shell,
    language: Language,
    output: &mut dyn Write,
) -> io::Result<()> {
    command.build();
    match shell {
        Shell::PowerShell => write_powershell(&command, language, output)?,
        Shell::Elvish => elvish::write(&command, output)?,
        _ => shell.try_generate(&command, output)?,
    }
    output.flush()
}

// Only specialize spellings that mean DirPath everywhere they appear. All
// command/flag/value completions still come from clap_complete's static script.
fn directory_spellings(command: &Command, hints: &mut BTreeMap<String, bool>) {
    for arg in command.get_arguments() {
        let dir = arg.get_value_hint() == ValueHint::DirPath;
        for flag in arg
            .get_long_and_visible_aliases()
            .into_iter()
            .flatten()
            .map(|name| format!("--{name}"))
            .chain(
                arg.get_short_and_visible_aliases()
                    .into_iter()
                    .flatten()
                    .map(|c| format!("-{c}")),
            )
        {
            hints.entry(flag).and_modify(|v| *v &= dir).or_insert(dir);
        }
    }
    for child in command.get_subcommands() {
        directory_spellings(child, hints);
    }
}

fn powershell_literal(value: &str) -> String {
    let mut quoted = String::from("'");
    for ch in value.chars() {
        quoted.push(ch);
        // PowerShell treats these four typographic marks as single quotes too.
        if matches!(ch, '\'' | '\u{2018}'..='\u{201b}') {
            quoted.push(ch);
        }
    }
    quoted.push('\'');
    quoted
}

fn write_powershell(
    command: &Command,
    language: Language,
    output: &mut dyn Write,
) -> io::Result<()> {
    let mut script = Vec::new();
    Shell::PowerShell.try_generate(command, &mut script)?;
    let script = std::str::from_utf8(&script).map_err(io::Error::other)?;
    // clap_complete 4.6.11 exposes no hook inside its native completer.
    // Fail explicitly on a changed template rather than emitting a partial script.
    let marker = "    $commandElements = $commandAst.CommandElements";
    let (before, after) = script
        .split_once(marker)
        .filter(|(_, rest)| !rest.contains(marker))
        .ok_or_else(|| io::Error::other("unsupported PowerShell completion template"))?;
    let mut hints = BTreeMap::new();
    directory_spellings(command, &mut hints);
    let flags = hints
        .into_iter()
        .filter(|(_, dir)| *dir)
        .map(|(flag, _)| powershell_literal(&flag))
        .collect::<Vec<_>>()
        .join(",");
    let message = powershell_literal(&liquid_i18n::text(
        crate::downloads::locale(language),
        "completion-cli-no-directory-match",
    ));
    write!(
        output,
        "{before}    $directoryFlags = @({flags})\n    $noDirectoryMatch = {message}\n{POWERSHELL_DIRECTORIES}{marker}{after}"
    )
}

const POWERSHELL_DIRECTORIES: &str = r#"    $prior = $null
    $current = $null
    $afterDoubleDash = $false
    foreach ($el in $commandAst.CommandElements) {
        if ($el.Extent.StartOffset -ge $cursorPosition) { break }
        if ($el.Extent.EndOffset -ge $cursorPosition) { $current = $el; break }
        if ($el.Extent.Text -ceq '--') { $afterDoubleDash = $true }
        $prior = $el
    }
    $word = [string]$wordToComplete
    $prefix = ''
    $equals = $word.IndexOf('=')
    if ($equals -gt 0 -and $directoryFlags -ccontains $word.Substring(0,$equals)) {
        $prefix = $word.Substring(0,$equals+1)
        $word = $word.Substring($equals+1)
    }
    if (-not $afterDoubleDash -and ($prefix -or ($prior -and $directoryFlags -ccontains $prior.Extent.Text -and
                                                 -not $word.StartsWith('-')))) {
        $all = @([CompletionCompleters]::CompleteFilename($word))
        $folders = @($all.Where{ $_.ResultType -eq [CompletionResultType]::ProviderContainer })
        if ($folders.Count) {
            foreach ($f in $folders) {
                if ($prefix) { [CompletionResult]::new($prefix+$f.CompletionText,$f.ListItemText,$f.ResultType,$f.ToolTip) }
                else { $f }
            }
            return
        }
        if ($all.Count) {
            # An empty result would make PowerShell offer the regular files again.
            # Keep typed input exactly as-is; for an empty token the current
            # directory is itself a valid choice.
            if ($current) {
                $literal = $current.Extent.Text
                [CompletionResult]::new($literal,$noDirectoryMatch,[CompletionResultType]::Text,$noDirectoryMatch)
            } else {
                [CompletionResult]::new('.','.',[CompletionResultType]::ProviderContainer,'.')
            }
        }
        return
    }
"#;

pub(super) fn run(command: Command, shell: Shell, json: bool, language: Language) -> ExitCode {
    let tr = |key| liquid_i18n::text(crate::downloads::locale(language), key);
    if json {
        eprintln!("{}", tr("completion-cli-script-only"));
        return ExitCode::from(2);
    }
    match write_script(command, shell, language, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", tr("completion-cli-write-failed"));
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn static_scripts_offer_the_actual_nested_commands_and_options() {
        for (shell, marker) in [
            (Shell::Bash, "complete -F _liquid"),
            (Shell::Elvish, "arg-completer[liquid]"),
            (Shell::Fish, "complete -c liquid"),
            (
                Shell::PowerShell,
                "Register-ArgumentCompleter -Native -CommandName 'liquid'",
            ),
            (Shell::Zsh, "#compdef liquid"),
        ] {
            let mut out = Vec::new();
            write_script(
                crate::Args::command().bin_name("liquid"),
                shell,
                Language::En,
                &mut out,
            )
            .unwrap();
            let script = String::from_utf8(out).unwrap();
            for word in [
                marker,
                "profile-control",
                "open-directory",
                "preview-stamp",
                "completions",
            ] {
                assert!(script.contains(word), "{shell}: missing {word}");
            }
        }
    }
    #[test]
    fn tool_forms_preserve_the_directory_flags_shared_with_queues() {
        let mut cmd = crate::Args::command().bin_name("liquid");
        cmd.build();
        let mut map = BTreeMap::new();
        directory_spellings(&cmd, &mut map);
        for flag in ["--intake", "--directory", "--extract-to"] {
            assert_eq!(map.get(flag), Some(&true), "{flag}");
        }
        for flag in ["--program", "--output", "-o"] {
            assert_eq!(map.get(flag), Some(&false), "{flag}");
        }
    }

    #[test]
    fn a_file_option_elsewhere_does_not_become_directory_only() {
        use clap::Arg;
        let mut cmd = Command::new("demo")
            .subcommand(
                Command::new("create").arg(
                    Arg::new("location")
                        .long("location")
                        .visible_alias("folder")
                        .value_hint(ValueHint::DirPath),
                ),
            )
            .subcommand(
                Command::new("save").arg(
                    Arg::new("file")
                        .long("location")
                        .value_hint(ValueHint::FilePath),
                ),
            );
        cmd.build();
        let mut map = BTreeMap::new();
        directory_spellings(&cmd, &mut map);
        assert_eq!(map.get("--folder"), Some(&true));
        assert_eq!(map.get("--location"), Some(&false));
    }
    #[test]
    fn destination_errors_are_returned_without_panicking() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        assert_eq!(
            write_script(
                crate::Args::command().bin_name("liquid"),
                Shell::PowerShell,
                Language::Es,
                &mut Closed
            )
            .unwrap_err()
            .kind(),
            io::ErrorKind::BrokenPipe
        );
    }
}
