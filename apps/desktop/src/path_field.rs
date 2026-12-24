//! Native path dialogs are a convenience for editing a draft. The daemon
//! still owns validation, permissions and collision checks when it is submitted.
use crate::{locale::Language, theme::*};
use gpui_kit::assets::IconName as Glyph;
use gpui_kit::component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use gpui_kit::{prelude::*, *};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PathKind {
    File,
    Folder,
    NewPath,
}

pub(crate) struct PathField<'a> {
    pub id: &'static str,
    pub kind: PathKind,
    pub label: String,
    pub input: &'a Entity<InputState>,
    pub readonly: bool,
}

#[derive(Default)]
pub(crate) struct PathPicker {
    task: Option<Task<()>>,
    failed: Option<&'static str>,
}

pub(crate) fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub(crate) fn valid_selection(path: &Path) -> Option<&str> {
    path.to_str()
        .filter(|s| path.is_absolute() && s.len() <= 8192 && !s.chars().any(char::is_control))
}

/// Present a familiar path while preserving the exact native path for all I/O.
pub(crate) fn display_path(path: &Path) -> String {
    let value = path.to_string_lossy();
    #[cfg(windows)]
    if let Some(rest) = value.strip_prefix(r"\\?\") {
        if let Some(share) = rest.strip_prefix(r"UNC\") {
            return format!(r"\\{share}");
        }
        if rest.as_bytes().get(1) == Some(&b':') {
            return rest.to_owned();
        }
    }
    value.into_owned()
}

fn choose(
    kind: PathKind,
    initial: &str,
    cx: &App,
) -> impl Future<Output = Result<Option<PathBuf>, ()>> + use<> {
    let output = (kind == PathKind::NewPath).then(|| {
        let draft = Path::new(initial);
        let directory = draft
            .parent()
            .filter(|p| p.is_absolute())
            .map(Path::to_owned)
            .unwrap_or_else(home);
        cx.prompt_for_new_path(&directory, draft.file_name().and_then(|name| name.to_str()))
    });
    let input = output.is_none().then(|| {
        cx.prompt_for_paths(PathPromptOptions {
            files: kind == PathKind::File,
            directories: kind == PathKind::Folder,
            multiple: false,
            prompt: None,
        })
    });
    async move {
        if let Some(rx) = output {
            return rx.await.map_err(|_| ())?.map_err(|_| ());
        }
        let rx = input.ok_or(())?;
        let paths = rx.await.map_err(|_| ())?.map_err(|_| ())?;
        Ok(paths.and_then(|mut paths| paths.pop()))
    }
}

impl PathPicker {
    pub(crate) fn busy(&self) -> bool {
        self.task.is_some()
    }

    pub(crate) fn field<V: 'static>(
        &self,
        field: PathField<'_>,
        language: Language,
        owner: fn(&mut V) -> &mut Self,
        cx: &mut Context<V>,
    ) -> AnyElement {
        let PathField {
            id,
            label,
            input,
            kind,
            readonly,
        } = field;
        let weak = input.downgrade();
        let browse = liquid_i18n::text(language, "forms-gui-browse");
        let hint = format!("{browse} · {label}");
        let busy = self.busy();
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap_1()
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(color(TEXT_SECONDARY))
                    .when(language.is_rtl(), |d| d.text_right())
                    .whitespace_normal()
                    .child(label.clone()),
            )
            .child(
                field_frame(
                    input,
                    Input::new(input)
                        .id(id)
                        .accessibility_id(id)
                        .aria_label(label),
                )
                .readonly(readonly || busy)
                .when(!readonly, |r| {
                    r.addon(
                        trailing_action("path-action", false).child(
                            Button::new(SharedString::from(format!("browse-{id}")))
                                .small()
                                .ghost()
                                .text_color(color(PRIMARY))
                                .rounded(px(8.))
                                .w(px(34.))
                                .h(px(34.))
                                .icon(Glyph::FolderOpen)
                                .cursor_pointer()
                                .accessibility_label(hint.clone())
                                .tooltip(hint)
                                .disabled(busy)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    let picker = owner(this);
                                    let Some(editor) = weak.upgrade() else { return };
                                    if picker.busy() {
                                        return;
                                    }
                                    let initial = editor.read(cx).value().to_string();
                                    let response = choose(kind, &initial, cx);
                                    let target = editor.downgrade();
                                    picker.failed = None;
                                    picker.task =
                                        Some(cx.spawn_in(window, async move |this, cx| {
                                            let selection = response.await;
                                            let _ = this.update_in(cx, |this, window, cx| {
                                                let picker = owner(this);
                                                picker.task = None;
                                                cx.notify();
                                                let Some(editor) = target.upgrade() else {
                                                    return;
                                                };
                                                // The field or draft may have been replaced during the dialog.
                                                if editor.read(cx).value().as_ref() != initial {
                                                    return;
                                                }
                                                match selection {
                                                    Ok(None) => (),
                                                    Ok(Some(path))
                                                        if valid_selection(&path).is_some() =>
                                                    {
                                                        editor.update(cx, |field, cx| {
                                                            field.set_value(
                                                                path.to_string_lossy().into_owned(),
                                                                window,
                                                                cx,
                                                            );
                                                        });
                                                    }
                                                    _ => picker.failed = Some(id),
                                                }
                                            });
                                        }));
                                    cx.notify();
                                })),
                        ),
                    )
                }),
            )
            .when(self.failed == Some(id), |d| {
                let error = liquid_i18n::text(
                    language,
                    "forms-gui-could-not-open-the-file-picker-enter-the-path-in",
                );
                d.child(
                    div()
                        .id(SharedString::from(format!("picker-error-{id}")))
                        .role(accesskit::Role::Status)
                        .aria_label(error.clone())
                        .text_color(color(ERROR_TEXT))
                        .whitespace_normal()
                        .child(error),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::valid_selection;
    use std::path::Path;

    #[test]
    fn only_complete_representable_native_paths_reach_a_draft() {
        assert!(valid_selection(Path::new("relative.file")).is_none());
        let root = std::env::temp_dir();
        let path = root.join("Café 日本語 ١.zip");
        assert_eq!(valid_selection(&path), path.to_str());
        assert!(valid_selection(&root.join("bad\nname")).is_none());
        assert!(valid_selection(&root.join("a".repeat(8193))).is_none());
    }
}
