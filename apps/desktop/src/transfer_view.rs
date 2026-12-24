//! Rendering of a catalog row is independent of transfer ownership. All actions
//! are fenced by the UUID and revision the user actually saw.
use super::*;
use gpui_kit::component::Icon;
use liquid_protocol::browser_capture::source_label;
use liquid_protocol::library::{FileAction, FileActionMode};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum InspectorTab {
    #[default]
    Overview,
    Files,
    Sources,
    Activity,
    Options,
}

impl InspectorTab {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Overview => "downloads-gui-overview",
            Self::Files => "downloads-gui-files",
            Self::Sources => "downloads-gui-origins",
            Self::Activity => "downloads-gui-activity",
            Self::Options => "downloads-gui-job-options",
        }
    }
}

fn file_glyph(name: &str) -> (Glyph, u32) {
    let ext = name
        .rsplit_once('.')
        .map(|(_, extension)| extension)
        .unwrap_or("");
    match ext.to_ascii_lowercase().as_str() {
        "zip" | "xz" | "rar" | "gz" | "tar" | "7z" | "bz2" => (Glyph::FileArchive, WARNING_TEXT),
        "iso" | "dmg" | "deb" | "msi" | "exe" | "pkg" | "apk" => (Glyph::FileBox, PRIMARY),
        "mp4" | "mkv" | "mov" | "webm" | "avi" | "ts" => (Glyph::FileVideoCamera, 0xd9c7ff),
        "mp3" | "aac" | "flac" | "wav" | "m4a" | "ogg" => (Glyph::Music, 0xd9c7ff),
        "webp" | "png" | "jpg" | "jpeg" | "gif" | "svg" | "avif" | "tif" | "tiff" => {
            (Glyph::Image, SUCCESS_TEXT)
        }
        "csv" | "xlsx" | "xls" | "ods" => (Glyph::FileText, SUCCESS_TEXT),
        "pdf" => (Glyph::FileText, ERROR_TEXT),
        "txt" | "doc" | "docx" | "md" => (Glyph::FileText, PRIMARY),
        _ => (Glyph::File, TEXT_SECONDARY),
    }
}

pub(crate) fn file_tile(name: &str) -> impl IntoElement + use<> {
    let (glyph, tint) = file_glyph(name);
    div()
        .size(px(42.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .border_1()
        .border_color(color(tint).opacity(0.16))
        .bg(if tint == 0xd9c7ff {
            color(SECONDARY).opacity(0.16)
        } else {
            color(tint).opacity(0.11)
        })
        .child(Icon::new(glyph).size_5().text_color(color(tint)))
}

pub(crate) fn state_badge(state: &JobState, status: String) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .gap_1()
        .rounded(px(7.))
        .px_2()
        .py(px(2.))
        .bg(state_color(state).opacity(0.08))
        .text_color(state_color(state))
        .child(
            Icon::new(match state {
                JobState::Completed => Glyph::CircleCheck,
                JobState::Failed | JobState::Interrupted => Glyph::CircleAlert,
                JobState::Paused | JobState::Pausing => Glyph::Pause,
                JobState::Cancelled | JobState::Cancelling => Glyph::Ban,
                JobState::Transferring => Glyph::ArrowDown,
                _ => Glyph::CircleDashed,
            })
            .size(px(14.)),
        )
        .child(div().text_size(px(13.)).child(status))
}

pub(super) fn same_publication(job: Option<&Job>, id: Uuid, revision: u64) -> bool {
    job.is_some_and(|job| {
        job.state == JobState::Completed && job.id == id && job.revision == revision
    })
}

fn coverage(received: u64, total: Option<u64>) -> Option<f32> {
    total
        .filter(|&size| size != 0)
        .map(|size| (received.min(size) as f64 / size as f64) as f32)
}

pub(super) fn progress_track(job: &Job) -> AnyElement {
    let bar = match job.state {
        JobState::Completed => SUCCESS,
        JobState::Transferring | JobState::Finalizing => PRIMARY,
        JobState::Failed => ERROR_TEXT,
        JobState::Paused | JobState::Interrupted | JobState::Pausing => WARNING_TEXT,
        _ => MUTED,
    };
    byte_track(job.received, job.total, bar)
}

pub(super) fn byte_track(received: u64, total: Option<u64>, bar: u32) -> AnyElement {
    let fraction = coverage(received, total);
    div()
        .h(px(4.))
        .rounded_full()
        .w_full()
        .bg(color(BORDER))
        .when_some(fraction, |track, ratio| {
            track.child(
                div()
                    .rounded_full()
                    .h_full()
                    .w(relative(ratio))
                    .bg(color(bar)),
            )
        })
        .into_any_element()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QuickAction {
    Start,
    Pause,
    Resume,
    Retry,
    Reveal,
    Inspect,
}

impl QuickAction {
    fn from_job(job: &Job) -> Self {
        if can_start(job) {
            Self::Start
        } else if can_pause(job) {
            Self::Pause
        } else if can_resume(job) {
            Self::Resume
        } else if can_retry(job) {
            Self::Retry
        } else if job.state == JobState::Completed {
            Self::Reveal
        } else {
            Self::Inspect
        }
    }

    fn appearance(self, lang: Language) -> (Glyph, String) {
        match self {
            Self::Start => (
                Glyph::Play,
                liquid_i18n::control_kind(lang, ControlKind::Start),
            ),
            Self::Pause => (
                Glyph::Pause,
                liquid_i18n::control_kind(lang, ControlKind::Pause),
            ),
            Self::Resume => (
                Glyph::Play,
                liquid_i18n::control_kind(lang, ControlKind::Resume),
            ),
            Self::Retry => (Glyph::RotateCw, dtext(lang, "downloads-gui-restart")),
            Self::Reveal => (
                Glyph::FolderOpen,
                liquid_i18n::text(display_locale(lang), "library-gui-reveal-file"),
            ),
            Self::Inspect => (Glyph::ChevronRight, dtext(lang, "downloads-gui-overview")),
        }
    }

    fn command(self, id: Uuid, revision: u64) -> Option<Command> {
        let expected_revision = Some(revision);
        match self {
            Self::Start => Some(Command::Start {
                id,
                expected_revision,
            }),
            Self::Pause => Some(Command::Pause {
                id,
                expected_revision,
            }),
            Self::Resume => Some(Command::Resume {
                id,
                expected_revision,
            }),
            Self::Retry | Self::Inspect | Self::Reveal => None,
        }
    }

    fn applicable(self, observation: Option<&Job>, id: Uuid, revision: u64) -> bool {
        observation.is_some_and(|current| {
            current.id == id && current.revision == revision && Self::from_job(current) == self
        })
    }
}

impl Downloads {
    pub(super) fn catalog_row_height(&self) -> Pixels {
        px(if self.view.snapshot.appearance.compact {
            56.
        } else {
            76.
        })
    }

    pub(super) fn row_contents(
        &self,
        job: &Job,
        mark: Button,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lang = self.lang;
        let dense = self.view.snapshot.appearance.compact;
        let (id, revision) = (job.id, job.revision);
        let mut status = liquid_i18n::job_state(lang, &job.state);
        if job.state == JobState::Transferring
            && let Some(total) = job.total.filter(|n| *n > 0)
        {
            let percent = u128::from(job.received.min(total)) * 100 / u128::from(total);
            status = format!("{status}  {percent}%");
        }
        let quick = QuickAction::from_job(job);
        let (glyph, label) = quick.appearance(lang);
        let active = job.state == JobState::Transferring;
        let bytes = progress_text(job, lang);
        let source = source_label(&job.source);
        let subtitle = if job.state == JobState::Completed {
            format!("{source}   ·   {bytes}")
        } else {
            source.to_owned()
        };
        let feedback = self
            .library
            .read(cx)
            .artifact_feedback(id, revision)
            .filter(|(failed, _)| *failed);
        let action = Button::new(SharedString::from(format!("quick-{id}")))
            .ghost()
            .icon(glyph)
            .rounded(px(10.))
            .w(px(36.))
            .h(px(36.))
            .text_color(color(if active { PRIMARY } else { TEXT_SECONDARY }))
            .tab_stop(false)
            .cursor_pointer()
            .accessibility_label(format!("{label} · {}", job.name))
            .tooltip(label)
            .disabled(
                (quick != QuickAction::Inspect && !self.controls_ready())
                    || (quick == QuickAction::Reveal && !self.library.read(cx).can_show_receipt())
                    || self.selection.reviewing()
                    || self.confirm_cancel
                    || self.confirm_retry.is_some()
                    || self.source_change.is_some(),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                if this.source_change.is_some()
                    || !quick.applicable(this.catalog_job(Some(id)), id, revision)
                {
                    return;
                }
                this.list_focus.focus(window, cx);
                // A one-click control must not also open a different inspector
                // or move the row under the pointer by changing selection.
                match quick {
                    QuickAction::Start | QuickAction::Pause | QuickAction::Resume => {
                        if this.controls_ready()
                            && !this.selection.reviewing()
                            && !this.confirm_cancel
                            && this.confirm_retry.is_none()
                            && let Some(command) = quick.command(id, revision)
                        {
                            this.send_simple_control(command, cx);
                        }
                    }
                    QuickAction::Retry => {
                        this.select(id, true, cx);
                        this.request_retry(window, cx);
                    }
                    QuickAction::Reveal => {
                        if this.controls_ready()
                            && !this.selection.reviewing()
                            && !this.confirm_cancel
                            && this.confirm_retry.is_none()
                        {
                            this.library.update(cx, |library, cx| {
                                library.request_artifact(
                                    id,
                                    revision,
                                    FileAction::RevealFile,
                                    FileActionMode::Dispatch,
                                    cx,
                                )
                            });
                        }
                    }
                    QuickAction::Inspect => this.select(id, true, cx),
                }
            }));
        div()
            .flex()
            .items_center()
            .h_full()
            .w_full()
            .when(!dense, |r| r.gap_3())
            .when(dense, |r| r.gap_2().text_size(px(14.)))
            .when(lang.is_rtl(), |row| row.flex_row_reverse())
            .child(mark)
            .when(!narrow, |row| row.child(file_tile(&job.name)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .when(!dense, |r| r.gap_1())
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .items_center()
                            .when(lang.is_rtl(), |row| row.flex_row_reverse())
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .when(!dense, |d| d.text_size(px(15.)))
                                    .when(lang.is_rtl(), |d| d.text_right())
                                    .child(job.name.clone()),
                            )
                            .when(job.state != JobState::Completed || narrow, |r| {
                                r.child(state_badge(&job.state, status.clone()))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .text_size(px(if dense { 12. } else { 13. }))
                            .text_color(color(TEXT_SECONDARY))
                            .when(lang.is_rtl(), |row| row.flex_row_reverse())
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(color(if feedback.is_some() {
                                        ERROR_TEXT
                                    } else {
                                        MUTED
                                    }))
                                    .when(lang.is_rtl(), |d| d.text_right())
                                    .child(feedback.map_or(subtitle, |(_, message)| message)),
                            )
                            .when(active && job.metrics.useful_bytes_per_second > 0, |d| {
                                d.child(div().text_color(color(PRIMARY)).child(
                                    liquid_i18n::compact_rate(
                                        lang,
                                        job.metrics.useful_bytes_per_second,
                                    ),
                                ))
                            })
                            .when_some(
                                job.metrics.eta_seconds.filter(|_| active && !narrow),
                                |d, eta| {
                                    d.child(dfmt(
                                        lang,
                                        "downloads-gui-eta",
                                        &[(
                                            "duration",
                                            Arg::Message(&liquid_i18n::duration(lang, eta)),
                                        )],
                                    ))
                                },
                            )
                            .when(
                                job.state != JobState::Completed
                                    && (job.received > 0 || job.total.is_some()),
                                |d| {
                                    d.child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .font_family(cx.theme().mono_font_family.clone())
                                            .child(bytes),
                                    )
                                },
                            ),
                    )
                    .when(
                        job.total.is_some_and(|n| n > 0) && job.state != JobState::Completed,
                        |lines| lines.child(progress_track(job)),
                    ),
            )
            .when(!narrow && job.state == JobState::Completed, |r| {
                r.child(state_badge(&job.state, status))
            })
            .child(action)
            .into_any_element()
    }

    /// Only a user click may open a file. Resolve through the daemon and the
    /// library worker, which rechecks the published identity and byte length.
    pub(super) fn completed_actions(&self, job: &Job, cx: &mut Context<Self>) -> AnyElement {
        let (id, revision) = (job.id, job.revision);
        let library = self.library.read(cx);
        let feedback = library.artifact_feedback(id, revision);
        let disabled = !self.controls_ready() || !library.can_show_receipt();
        let mut actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .when(self.lang.is_rtl(), |row| row.flex_row_reverse());
        for (key, label, glyph, action, mode) in [
            (
                "download-open",
                "library-gui-open-file",
                Glyph::File,
                FileAction::OpenFile,
                FileActionMode::Dispatch,
            ),
            (
                "download-locate",
                "library-gui-reveal-file",
                Glyph::FolderOpen,
                FileAction::RevealFile,
                FileActionMode::Dispatch,
            ),
            (
                "download-check",
                "library-gui-probe-file",
                Glyph::ShieldCheck,
                FileAction::OpenFile,
                FileActionMode::Probe,
            ),
        ] {
            let title = liquid_i18n::text(display_locale(self.lang), label);
            actions = actions.child(
                Button::new(key)
                    .cursor_pointer()
                    .h(px(34.))
                    .icon(glyph)
                    .accessibility_label(title.clone())
                    .tooltip(title.clone())
                    .when(mode == FileActionMode::Probe, |b| b.ghost())
                    .when(mode != FileActionMode::Probe, |b| b.label(title))
                    .when(
                        action == FileAction::OpenFile && mode == FileActionMode::Dispatch,
                        |b| b.primary(),
                    )
                    .disabled(disabled)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.controls_ready()
                            || !same_publication(this.selected_job(), id, revision)
                        {
                            return;
                        }
                        this.library.update(cx, |library, cx| {
                            library.request_artifact(id, revision, action, mode, cx)
                        });
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(actions)
            .when_some(feedback, |panel, (error, message)| {
                panel.child(
                    div()
                        .id("download-file-feedback")
                        .role(if error { Role::Alert } else { Role::Status })
                        .aria_label(message.clone())
                        .text_size(px(13.))
                        .whitespace_normal()
                        .text_color(color(if error { ERROR_TEXT } else { TEXT_SECONDARY }))
                        .child(message),
                )
            })
            .into_any_element()
    }

    pub(super) fn inspector_tabs(&self, expanded: bool, cx: &mut Context<Self>) -> AnyElement {
        use InspectorTab::*;
        let mut row = div()
            .flex()
            .items_center()
            .justify_between()
            .pb_2()
            .border_b_1()
            .border_color(color(BORDER))
            .when(self.lang.is_rtl(), |r| r.flex_row_reverse());
        for (tab, id, glyph) in [
            (Overview, "summary-tab", Glyph::LayoutDashboard),
            (Files, "files-tab", Glyph::Files),
            (Sources, "sources-tab", Glyph::Network),
            (Activity, "activity-tab", Glyph::Activity),
            (Options, "options-tab", Glyph::SlidersHorizontal),
        ] {
            let active = self.inspector_tab == tab;
            let label = dtext(self.lang, tab.key());
            row = row.child(
                Button::new(id)
                    .ghost()
                    .icon(glyph)
                    .when(expanded, |b| b.label(label.clone()).max_w(px(136.)))
                    .when(!expanded, |b| b.w(px(42.)))
                    .h(px(32.))
                    .accessibility_label(label.clone())
                    .tooltip(label)
                    .toggled(active)
                    .when(active, |b| {
                        b.text_color(color(PRIMARY)).bg(color(SELECTION))
                    })
                    .disabled(
                        self.source_change.is_some()
                            || self.confirm_cancel
                            || self.confirm_retry.is_some(),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.inspector_tab = tab;
                        cx.notify();
                    })),
            );
        }
        row.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, Glyph, QuickAction, Uuid, coverage, file_glyph};

    #[test]
    fn source_labels_do_not_confuse_similar_hosts_or_expose_link_keys() {
        assert_eq!(
            super::source_label("https://www.mediafire.com"),
            "MediaFire"
        );
        assert_eq!(super::source_label("https://mega.nz/file/item#key"), "MEGA");
        assert_eq!(
            super::source_label("https://mega.nz.example.org/?token=test"),
            "mega.nz.example.org"
        );
        assert_eq!(
            super::source_label("https://localhost:4432"),
            "localhost:4432"
        );
    }

    #[test]
    fn one_click_controls_bind_the_row_and_do_not_bypass_retry_review() {
        let displayed = Uuid::new_v4();
        let Some(Command::Pause {
            id,
            expected_revision,
        }) = QuickAction::Pause.command(displayed, 11)
        else {
            panic!("expected pause")
        };
        assert_eq!((id, expected_revision), (displayed, Some(11)));
        assert!(QuickAction::Retry.command(displayed, 11).is_none());
        assert!(QuickAction::Inspect.command(displayed, 11).is_none());
        assert!(!QuickAction::Start.applicable(None, displayed, 11));
    }

    #[test]
    fn transfer_bar_never_invents_a_total_or_wraps_64_bit_offsets() {
        assert_eq!(coverage(12, None), None);
        assert_eq!(coverage(0, Some(0)), None);
        assert_eq!(coverage(1 << 37, Some(1 << 38)), Some(0.5));
        assert_eq!(coverage(u64::MAX, Some(31)), Some(1.0));
        assert_eq!(coverage(0, Some(5)), Some(0.0));
    }

    #[test]
    fn extensions_are_only_used_for_the_glyph() {
        assert_eq!(file_glyph("INFORME.ZIP").0, Glyph::FileArchive);
        assert_eq!(file_glyph("music.mp3.exe").0, Glyph::FileBox);
        assert_eq!(file_glyph("表計算").0, Glyph::File);
    }
}
