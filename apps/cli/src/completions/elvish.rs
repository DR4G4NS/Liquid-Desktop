use clap::{Command, ValueHint};
use clap_complete::{Generator, Shell};
use std::io::{self, Write};

// Each argument's type depends on its owning command. Keep this information in
// the generated script so pressing Tab never starts Liquid or contacts the daemon.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

fn write_hints(command: &Command, path: &str, output: &mut dyn Write) -> io::Result<()> {
    writeln!(output, "        &{}=[", quoted(path))?;
    for arg in command.get_arguments() {
        if !arg.get_action().takes_values() || arg.is_hide_set() {
            continue;
        }
        let kind = match arg.get_value_hint() {
            ValueHint::DirPath => "[dir]".to_owned(),
            ValueHint::FilePath | ValueHint::AnyPath | ValueHint::ExecutablePath => {
                "[file]".to_owned()
            }
            _ => {
                let mut spec = String::from("[values");
                for value in arg
                    .get_possible_values()
                    .into_iter()
                    .filter(|v| !v.is_hide_set())
                {
                    spec.push(' ');
                    spec.push_str(&quoted(value.get_name()));
                }
                spec.push(']');
                spec
            }
        };
        if let Some(index) = arg.get_index() {
            writeln!(output, "            &'#{index}'={kind}")?;
            if arg
                .get_num_args()
                .is_some_and(|range| range.max_values() == usize::MAX)
            {
                writeln!(output, "            &'#rest'={kind}")?;
            }
        }
        for flag in arg.get_long_and_visible_aliases().into_iter().flatten() {
            writeln!(
                output,
                "            &{}={kind}",
                quoted(&format!("--{flag}"))
            )?;
        }
        for flag in arg.get_short_and_visible_aliases().into_iter().flatten() {
            writeln!(
                output,
                "            &{}={kind}",
                quoted(&format!("-{flag}"))
            )?;
        }
    }
    writeln!(output, "        ]")?;
    for child in command.get_subcommands() {
        for name in child.get_name_and_visible_aliases() {
            write_hints(child, &format!("{path};{name}"), output)?;
        }
    }
    Ok(())
}

pub(super) fn write(command: &Command, output: &mut dyn Write) -> io::Result<()> {
    // Keep clap_complete's native labels, aliases and localized descriptions
    // for commands and flags. Its Elvish generator doesn't complete values.
    Shell::Elvish.try_generate(command, output)?;
    let name = command.get_bin_name().unwrap_or(command.get_name());
    writeln!(
        output,
        "{{\n    var prior = $edit:completion:arg-completer[{}]",
        quoted(name)
    )?;
    writeln!(output, "    var hints = [")?;
    write_hints(command, name, output)?;
    writeln!(
        output,
        "    ]\n    set edit:completion:arg-completer[{}] = {{|@words|",
        quoted(name)
    )?;
    writeln!(output, "        var path = [{}]", quoted(name))?;
    output.write_all(COMPLETE.as_bytes())
}

const COMPLETE: &str = r#"        var key = $path[0]
        var spec = []
        var positional = 1
        var options = $true
        for word $words[1..-1] {
            if (> (count $spec) 0) {
                set spec = []
            } elif (and $options (eq $word '--')) {
                set options = $false
            } elif (and $options (str:has-prefix $word '-') (has-key $hints[$key] $word)) {
                set spec = $hints[$key][$word]
            } elif (and $options (str:has-prefix $word '-')) {
                continue
            } elif (and $options (== $positional 1) (has-key $hints $key';'$word)) {
                set path = [$@path $word]
                set key = $key';'$word
            } else {
                set positional = (+ $positional 1)
            }
        }
        var value = $words[-1]
        var prefix = ''
        if (== (count $spec) 0) {
            var pair = [(str:split &max=2 '=' $value)]
            if (and $options (str:has-prefix $value '-') (== (count $pair) 2) (has-key $hints[$key] $pair[0])) {
                set spec = $hints[$key][$pair[0]]
                set prefix = $pair[0]'='
                set value = $pair[1]
            } elif (and $options (str:has-prefix $value '-')) {
                $prior $@path $value
                return
            } elif (has-key $hints[$key] '#'$positional) {
                set spec = $hints[$key]['#'$positional]
            } elif (has-key $hints[$key] '#rest') {
                set spec = $hints[$key]['#rest']
            } elif (and $options (== $positional 1)) {
                $prior $@path $value
                return
            } else {
                return
            }
        }
        if (eq $spec[0] values) {
            for candidate $spec[1..] {
                edit:complex-candidate $prefix$candidate &code-suffix=' '
            }
        } else {
            var complete-path = $edit:complete-filename~
            if (eq $spec[0] dir) { set complete-path = $edit:complete-dirname~ }
            $complete-path $value | each {|c|
                edit:complex-candidate $prefix$c[stem] &code-suffix=$c[code-suffix] &display=$c[display]
            }
        }
    }
}
"#;
