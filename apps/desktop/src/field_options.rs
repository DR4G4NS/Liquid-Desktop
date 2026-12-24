//! Native field intentions. Resolving their values and origins belongs to the daemon.
use crate::{
    locale::Language,
    options,
    path_field::{PathField, PathKind, PathPicker},
    theme::*,
};
use gpui_kit::component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use liquid_i18n::{Arg, Locale};
use liquid_protocol::{
    TransferMode, TransferPolicy,
    options::{
        JobOptionsPatch, Override, PolicyOrigins, PolicyOverrides, PolicyPatch, TransferOverrides,
    },
    queues::{OptionOrigin, QueueDestination},
};

fn locale(lang: Language) -> Locale {
    lang
}
fn ftext(lang: Language, key: &'static str) -> String {
    liquid_i18n::text(locale(lang), key)
}
fn fformat(lang: Language, key: &'static str, args: &[(&'static str, Arg<'_>)]) -> String {
    liquid_i18n::format(locale(lang), key, args)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldAction {
    Keep,
    Inherit,
    Set,
}
#[derive(Clone, Debug)]
pub enum EditorKind {
    Transfer,
    PolicyOnly,
    Defaults,
    Job {
        filename: String,
        allow_directory: bool,
    },
    PatchOnly,
}
impl EditorKind {
    fn keep(&self) -> bool {
        matches!(self, Self::Job { .. } | Self::PatchOnly)
    }
    fn inherit(&self) -> bool {
        !matches!(self, Self::Defaults)
    }
    fn directory(&self) -> bool {
        !matches!(self, Self::PolicyOnly | Self::PatchOnly)
    }
}
#[derive(Clone)]
pub struct Changed;
pub struct FieldBase {
    pub policy: TransferPolicy,
    pub directory: Option<std::path::PathBuf>,
    pub origins: Option<PolicyOrigins>,
    pub directory_origin: OptionOrigin,
}

pub struct FieldEditor {
    lang: Language,
    kind: EditorKind,
    readonly: bool,
    mode_action: FieldAction,
    streams_action: FieldAction,
    rate_action: FieldAction,
    directory_action: FieldAction,
    mode: TransferMode,
    streams: Entity<InputState>,
    rate: Entity<InputState>,
    directory: Entity<InputState>,
    clear_directory: bool,
    picker: PathPicker,
    base: TransferPolicy,
    base_directory: Option<std::path::PathBuf>,
    origins: Option<PolicyOrigins>,
    directory_origin: OptionOrigin,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Changed> for FieldEditor {}
impl FieldEditor {
    pub fn new(
        lang: Language,
        kind: EditorKind,
        overrides: &TransferOverrides,
        values: FieldBase,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let FieldBase {
            policy: base,
            directory,
            origins,
            directory_origin,
        } = values;
        let keep = kind.keep();
        let mode = match overrides.policy.mode {
            Override::Set(value) => value,
            Override::Inherit => base.mode,
        };
        let streams = match overrides.policy.max_streams {
            Override::Set(value) => value,
            Override::Inherit => base.max_streams,
        };
        let rate = match overrides.policy.bytes_per_second {
            Override::Set(value) => value,
            Override::Inherit => base.bytes_per_second,
        };
        let explicit_dir = match &overrides.directory {
            Override::Set(value) => value.clone(),
            Override::Inherit => directory.clone(),
        };
        let streams = options::input(streams.to_string(), window, cx);
        let rate = options::input(rate.map(|n| n.to_string()).unwrap_or_default(), window, cx);
        let path = options::input(
            explicit_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            window,
            cx,
        );
        let action = |inherit: bool| {
            if keep {
                FieldAction::Keep
            } else if inherit {
                FieldAction::Inherit
            } else {
                FieldAction::Set
            }
        };
        let subscriptions = vec![
            cx.subscribe(&streams, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.emit(Changed);
                    cx.notify();
                }
            }),
            cx.subscribe(&rate, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.emit(Changed);
                    cx.notify();
                }
            }),
            cx.subscribe(&path, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.emit(Changed);
                    cx.notify();
                }
            }),
        ];
        Self {
            lang,
            kind,
            readonly: false,
            mode_action: action(overrides.policy.mode.is_inherit()),
            streams_action: action(overrides.policy.max_streams.is_inherit()),
            rate_action: action(overrides.policy.bytes_per_second.is_inherit()),
            directory_action: action(overrides.directory.is_inherit()),
            mode,
            streams,
            rate,
            directory: path,
            picker: PathPicker::default(),
            clear_directory: matches!(overrides.directory, Override::Set(None)),
            base,
            base_directory: directory,
            origins,
            directory_origin,
            _subscriptions: subscriptions,
        }
    }
    pub fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.lang = lang;
        cx.notify();
    }
    pub fn apply_patch(
        &mut self,
        patch: &PolicyPatch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mode_action = patch_action(&patch.mode);
        self.streams_action = patch_action(&patch.max_streams);
        self.rate_action = patch_action(&patch.bytes_per_second);
        if let Some(Override::Set(mode)) = patch.mode {
            self.mode = mode;
        }
        if let Some(Override::Set(streams)) = patch.max_streams {
            self.streams.update(cx, |state, cx| {
                state.set_value(streams.to_string(), window, cx)
            });
        }
        if let Some(Override::Set(rate)) = patch.bytes_per_second {
            self.rate.update(cx, |state, cx| {
                state.set_value(rate.map(|n| n.to_string()).unwrap_or_default(), window, cx)
            });
        }
        cx.notify();
    }
    pub fn refresh_job_generation(&mut self, generation: u64, cx: &mut Context<Self>) {
        if let EditorKind::Job {
            allow_directory, ..
        } = &mut self.kind
        {
            *allow_directory = generation == 0;
        }
        cx.notify();
    }
    pub fn readonly(&mut self, value: bool, cx: &mut Context<Self>) {
        if self.readonly != value {
            self.readonly = value;
            cx.notify();
        }
    }
    pub fn set_base(
        &mut self,
        policy: TransferPolicy,
        directory: Option<std::path::PathBuf>,
        origins: Option<PolicyOrigins>,
        origin: OptionOrigin,
        cx: &mut Context<Self>,
    ) {
        if self.base != policy
            || self.base_directory != directory
            || self.origins != origins
            || self.directory_origin != origin
        {
            self.base = policy;
            self.base_directory = directory;
            self.origins = origins;
            self.directory_origin = origin;
            cx.notify();
        }
    }
    pub fn policy(&self, cx: &App) -> Result<PolicyOverrides, ()> {
        Ok(PolicyOverrides {
            mode: read_override(self.mode_action, self.mode)?,
            max_streams: if self.streams_action == FieldAction::Set {
                Override::Set(read_streams(&self.streams.read(cx).value())?)
            } else {
                read_override(self.streams_action, 1)?
            },
            bytes_per_second: if self.rate_action == FieldAction::Set {
                Override::Set(options::rate(&self.rate.read(cx).value())?)
            } else {
                read_override(self.rate_action, None)?
            },
        })
    }
    pub fn transfer(&self, cx: &App) -> Result<TransferOverrides, ()> {
        let value = TransferOverrides {
            policy: self.policy(cx)?,
            directory: match self.directory_action {
                FieldAction::Inherit => Override::Inherit,
                FieldAction::Set if self.clear_directory => Override::Set(None),
                FieldAction::Set => {
                    Override::Set(Some(self.directory.read(cx).value().trim().into()))
                }
                FieldAction::Keep => return Err(()),
            },
        };
        value.validate().map_err(|_| ())?;
        Ok(value)
    }
    pub fn patch(&self, cx: &App) -> Result<PolicyPatch, ()> {
        Ok(PolicyPatch {
            mode: read_patch(self.mode_action, self.mode),
            max_streams: if self.streams_action == FieldAction::Set {
                Some(Override::Set(read_streams(&self.streams.read(cx).value())?))
            } else {
                read_patch(self.streams_action, 1)
            },
            bytes_per_second: if self.rate_action == FieldAction::Set {
                Some(Override::Set(options::rate(&self.rate.read(cx).value())?))
            } else {
                read_patch(self.rate_action, None)
            },
        })
    }
    pub fn job_patch(&self, cx: &App) -> Result<JobOptionsPatch, ()> {
        let EditorKind::Job {
            filename,
            allow_directory,
        } = &self.kind
        else {
            return Err(());
        };
        let directory = job_directory_patch(
            self.directory_action,
            *allow_directory,
            filename,
            &self.directory.read(cx).value(),
        )?;
        Ok(JobOptionsPatch {
            policy: self.patch(cx)?,
            directory,
        })
    }
    fn choose(&mut self, field: usize, action: FieldAction, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        match field {
            0 => self.mode_action = action,
            1 => self.streams_action = action,
            2 => self.rate_action = action,
            _ => self.directory_action = action,
        };
        cx.emit(Changed);
        cx.notify();
    }
    fn heading(
        &self,
        id: &'static str,
        title: String,
        field: usize,
        current: FieldAction,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap_2()
            .when(self.lang.is_rtl(), |row| row.flex_row_reverse())
            .when(field > 0, |row| {
                row.pt_3().border_t_1().border_color(color(BORDER))
            })
            .child(
                text(id, title)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(TEXT))
                    .text_size(px(14.)),
            )
            // Global defaults have no parent and already edit a concrete value.
            .when(self.kind.inherit() || current != FieldAction::Set, |row| {
                row.child(self.actions(field, current, cx))
            })
    }

    fn actions(&self, field: usize, current: FieldAction, cx: &mut Context<Self>) -> Div {
        let field_label = ftext(
            self.lang,
            match field {
                0 => "forms-gui-mode",
                1 => "forms-gui-stream-ceiling-1-64",
                2 => "forms-gui-own-rate-cap-in-bytes-s",
                _ => "forms-gui-destination",
            },
        );
        let values = if self.kind.keep() {
            vec![FieldAction::Keep, FieldAction::Inherit, FieldAction::Set]
        } else if self.kind.inherit() {
            vec![FieldAction::Inherit, FieldAction::Set]
        } else {
            vec![FieldAction::Set]
        };
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(values.into_iter().enumerate().map(|(i, action)| {
                let id = SharedString::from(format!("field-{field}-{i}"));
                let label = field_action_label(self.lang, action);
                choice(Button::new(id.clone()), current == action)
                    .accessibility_id(id)
                    .accessibility_label(fformat(
                        self.lang,
                        "forms-gui-field-action",
                        &[
                            ("action", Arg::Message(&label)),
                            ("field", Arg::Message(&field_label)),
                        ],
                    ))
                    .small()
                    .label(label)
                    .disabled(self.readonly)
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(field, action, cx)))
            }))
    }
    fn origin(&self, field: usize) -> String {
        if matches!(field, 0) && self.mode_action == FieldAction::Keep
            || field == 1 && self.streams_action == FieldAction::Keep
            || field == 2 && self.rate_action == FieldAction::Keep
        {
            return ftext(
                self.lang,
                "forms-gui-applied-value-and-origin-the-daemon-will-keep-them",
            );
        }
        let Some(origins) = &self.origins else {
            return ftext(self.lang, "forms-gui-daemon-preview-pending");
        };
        options::origin_label(
            match field {
                0 => origins.mode,
                1 => origins.max_streams,
                _ => origins.bytes_per_second,
            },
            self.lang,
        )
    }
}
fn field_action_label(lang: Language, action: FieldAction) -> String {
    ftext(
        lang,
        match action {
            FieldAction::Keep => "forms-gui-keep-applied",
            FieldAction::Inherit => "forms-gui-reset-inherit",
            FieldAction::Set => "forms-gui-customize",
        },
    )
}
fn field_heading(lang: Language, label: &'static str, origin: &str) -> String {
    fformat(
        lang,
        "forms-gui-field-heading",
        &[
            ("label", Arg::Message(&ftext(lang, label))),
            ("origin", Arg::Message(origin)),
        ],
    )
}
fn read_override<T>(action: FieldAction, value: T) -> Result<Override<T>, ()> {
    match action {
        FieldAction::Inherit => Ok(Override::Inherit),
        FieldAction::Set => Ok(Override::Set(value)),
        FieldAction::Keep => Err(()),
    }
}
fn patch_action<T>(value: &Option<Override<T>>) -> FieldAction {
    match value {
        None => FieldAction::Keep,
        Some(Override::Inherit) => FieldAction::Inherit,
        Some(Override::Set(_)) => FieldAction::Set,
    }
}
fn job_directory_patch(
    action: FieldAction,
    allowed: bool,
    filename: &str,
    path: &str,
) -> Result<Option<QueueDestination>, ()> {
    if action == FieldAction::Keep {
        return Ok(None);
    }
    if !allowed {
        return Err(());
    }
    Ok(Some(match action {
        FieldAction::Inherit => QueueDestination::Inherited {
            name: filename.into(),
        },
        FieldAction::Set => QueueDestination::Explicit {
            path: path.trim().into(),
        },
        FieldAction::Keep => unreachable!(),
    }))
}
fn read_patch<T>(action: FieldAction, value: T) -> Option<Override<T>> {
    match action {
        FieldAction::Keep => None,
        FieldAction::Inherit => Some(Override::Inherit),
        FieldAction::Set => Some(Override::Set(value)),
    }
}
fn read_streams(value: &str) -> Result<u16, ()> {
    let value = value.trim();
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(());
    }
    let n = value.parse().map_err(|_| ())?;
    if !(1..=64).contains(&n) {
        return Err(());
    }
    Ok(n)
}
fn text(id: &'static str, value: impl Into<SharedString>) -> Stateful<Div> {
    let value = value.into();
    div()
        .id(id)
        .accessibility_id(id)
        .role(Role::Label)
        .aria_value(value.clone())
        .text_size(px(13.))
        .whitespace_normal()
        .text_color(color(TEXT_SECONDARY))
        .child(value)
}
impl Render for FieldEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .id("field-options")
            .p_4()
            .bg(color(PANEL))
            .rounded(px(12.))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_3()
            .min_w(px(0.))
            .child(self.heading(
                "mode-heading",
                field_heading(self.lang, "forms-gui-mode", &self.origin(0)),
                0,
                self.mode_action,
                cx,
            ));
        if self.mode_action == FieldAction::Set {
            panel = panel.child(
                div().flex().flex_wrap().gap_2().children(
                    [
                        TransferMode::Auto,
                        TransferMode::Sequential,
                        TransferMode::Manual,
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, mode)| {
                        choice(Button::new(("field-mode", i)), self.mode == mode)
                            .h(px(34.))
                            .px_4()
                            .label(options::mode_label(mode, self.lang))
                            .disabled(self.readonly)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.mode = mode;
                                cx.emit(Changed);
                                cx.notify();
                            }))
                    }),
                ),
            );
        } else {
            panel = panel.child(text(
                "mode-effective",
                options::mode_label(self.base.mode, self.lang),
            ));
        }
        panel = panel.child(self.heading(
            "streams-heading",
            field_heading(self.lang, "forms-gui-stream-ceiling-1-64", &self.origin(1)),
            1,
            self.streams_action,
            cx,
        ));
        panel = if self.streams_action == FieldAction::Set {
            panel.child(
                field_input(&self.streams)
                    .id("field-streams")
                    .aria_label(ftext(self.lang, "forms-gui-custom-stream-ceiling"))
                    .readonly(self.readonly),
            )
        } else {
            panel.child(text("streams-effective", self.base.max_streams.to_string()))
        };
        panel = panel.child(self.heading(
            "rate-heading",
            field_heading(
                self.lang,
                "forms-gui-own-rate-cap-in-bytes-s",
                &self.origin(2),
            ),
            2,
            self.rate_action,
            cx,
        ));
        panel =
            if self.rate_action == FieldAction::Set {
                panel
                .child(
                    field_input(&self.rate)
                        .id("field-rate")
                        .aria_label(ftext(
                            self.lang,
                            "forms-gui-custom-rate-empty-or-0-has-no-own-cap",
                        ))
                        .readonly(self.readonly),
                )
                .child(text("rate-help", ftext(
                    self.lang,
                    "forms-gui-empty-or-0-explicitly-removes-the-own-cap-aggregate-ceilings",
                )))
            } else {
                panel.child(text(
                    "rate-effective",
                    self.base
                        .bytes_per_second
                        .map(|n| {
                            fformat(
                                self.lang,
                                "forms-gui-rate-value",
                                &[("rate", Arg::Text(&n.to_string()))],
                            )
                        })
                        .unwrap_or_else(|| ftext(self.lang, "forms-gui-no-own-cap")),
                ))
            };
        if self.kind.directory() {
            let disabled = matches!(
                self.kind,
                EditorKind::Job {
                    allow_directory: false,
                    ..
                }
            );
            let directory_title = field_heading(
                self.lang,
                "forms-gui-destination",
                &options::origin_label(self.directory_origin, self.lang),
            );
            if disabled {
                panel = panel
                    .child(text("directory-heading", directory_title))
                    .child(text(
                        "directory-locked",
                        ftext(
                            self.lang,
                            "forms-gui-the-job-already-had-a-generation-its-destination-is-kept",
                        ),
                    ));
            } else {
                panel = panel.child(self.heading(
                    "directory-heading",
                    directory_title,
                    3,
                    self.directory_action,
                    cx,
                ));
                if self.directory_action == FieldAction::Set {
                    if !matches!(self.kind, EditorKind::Job { .. }) {
                        panel = panel.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .when(self.lang.is_rtl(), |r| r.flex_row_reverse())
                                .children(
                                    [
                                        (
                                            "field-directory-clear",
                                            "forms-gui-no-directory-do-not-inherit",
                                            true,
                                        ),
                                        (
                                            "field-directory-custom",
                                            "forms-gui-custom-destination",
                                            false,
                                        ),
                                    ]
                                    .map(
                                        |(id, label, clear)| {
                                            choice(Button::new(id), self.clear_directory == clear)
                                                .small()
                                                .label(ftext(self.lang, label))
                                                .disabled(self.readonly || self.picker.busy())
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    if this.clear_directory != clear {
                                                        this.clear_directory = clear;
                                                        cx.emit(Changed);
                                                        cx.notify();
                                                    }
                                                }))
                                        },
                                    ),
                                ),
                        );
                    }
                    if !self.clear_directory || matches!(self.kind, EditorKind::Job { .. }) {
                        let job = matches!(self.kind, EditorKind::Job { .. });
                        panel = panel.child(self.picker.field(
                            PathField {
                                id: "field-directory",
                                kind: if job {
                                    PathKind::NewPath
                                } else {
                                    PathKind::Folder
                                },
                                label: ftext(
                                    self.lang,
                                    if job {
                                        "forms-gui-full-destination-file-path"
                                    } else {
                                        "forms-gui-absolute-directory"
                                    },
                                ),
                                input: &self.directory,
                                readonly: self.readonly,
                            },
                            self.lang,
                            |this| &mut this.picker,
                            cx,
                        ));
                    }
                } else {
                    panel = panel.child(text(
                        "directory-effective",
                        self.base_directory
                            .as_ref()
                            .map(|p| liquid_i18n::display_value(&p.to_string_lossy()))
                            .unwrap_or_else(|| ftext(self.lang, "forms-gui-no-directory")),
                    ));
                    if self.directory_action != FieldAction::Keep {
                        panel = panel.child(
                            Button::new("keep-directory-after-refresh")
                                .ghost()
                                .label(ftext(
                                    self.lang,
                                    "forms-gui-keep-destination-and-retain-other-edited-fields",
                                ))
                                .disabled(self.readonly)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.choose(3, FieldAction::Keep, cx)
                                })),
                        );
                    }
                }
            }
        }
        panel
    }
}
#[cfg(test)]
mod tests {
    use super::{
        FieldAction, field_action_label, field_heading, job_directory_patch, patch_action,
        read_override, read_patch, read_streams,
    };
    use liquid_protocol::options::Override;
    #[test]
    fn localized_actions_keep_applied_inherited_and_explicit_no_cap_distinct() {
        use crate::locale::Language;
        for lang in [Language::Es, Language::En] {
            let labels = [FieldAction::Keep, FieldAction::Inherit, FieldAction::Set]
                .map(|action| field_action_label(lang, action));
            assert!(labels[0] != labels[1] && labels[1] != labels[2] && labels[0] != labels[2]);
            assert!(labels.iter().all(|label| !label.contains("forms-gui-")));
            assert_eq!(read_patch(FieldAction::Keep, None::<u64>), None);
            assert_eq!(
                read_patch(FieldAction::Inherit, None::<u64>),
                Some(Override::Inherit)
            );
            assert_eq!(
                read_patch(FieldAction::Set, None::<u64>),
                Some(Override::Set(None))
            );
            let value = field_heading(lang, "forms-gui-mode", &labels[0]);
            assert!(value.contains(&labels[0]));
            assert!(!value.contains("forms-gui-"));
        }
        assert_ne!(
            field_action_label(Language::Es, FieldAction::Keep),
            field_action_label(Language::En, FieldAction::Keep)
        );
    }

    #[test]
    fn keep_reset_and_explicit_no_limit_are_distinct_intentions() {
        assert_eq!(read_patch(FieldAction::Keep, None::<u64>), None);
        assert_eq!(
            read_patch(FieldAction::Inherit, None::<u64>),
            Some(Override::Inherit)
        );
        assert_eq!(
            read_patch(FieldAction::Set, None::<u64>),
            Some(Override::Set(None))
        );
        assert!(read_override(FieldAction::Keep, 1).is_err());
    }
    #[test]
    fn stream_field_does_not_accept_fractional_or_out_of_budget_values() {
        for bad in ["", "0", "65", "2.5", "+4"] {
            assert!(read_streams(bad).is_err());
        }
        assert_eq!(read_streams("64"), Ok(64));
    }
    #[test]
    fn restoring_a_staged_patch_keeps_keep_reset_and_explicit_no_cap_distinct() {
        assert_eq!(patch_action(&None::<Override<u16>>), FieldAction::Keep);
        assert_eq!(
            patch_action(&Some(Override::<u16>::Inherit)),
            FieldAction::Inherit
        );
        assert_eq!(patch_action(&Some(Override::Set(2u16))), FieldAction::Set);
        assert_eq!(
            patch_action(&Some(Override::Set(None::<u64>))),
            FieldAction::Set,
            "Set(None) must never become Keep or Inherit after refresh"
        );
    }
    #[test]
    fn refreshed_job_with_data_never_silently_drops_a_requested_directory_edit() {
        use liquid_protocol::queues::QueueDestination;
        assert!(
            job_directory_patch(FieldAction::Set, false, "original.bin", "C:/New.bin").is_err()
        );
        assert!(job_directory_patch(FieldAction::Inherit, false, "original.bin", "").is_err());
        assert_eq!(
            job_directory_patch(FieldAction::Keep, false, "original.bin", "C:/New.bin"),
            Ok(None)
        );
        assert_eq!(
            job_directory_patch(FieldAction::Inherit, true, "original.bin", ""),
            Ok(Some(QueueDestination::Inherited {
                name: "original.bin".into()
            }))
        );
    }
}
