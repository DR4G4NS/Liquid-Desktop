//! Render one bounded catalog page. The hot snapshot supplies fresh telemetry
//! but is never used as a substitute for the catalog or its selection.
use super::chrome::{columns, fit};
use super::*;

/// Follow the first page on return from the inspector (ADR 0058). An Add
/// receipt or a new membership revision may trigger a read, never a local row.
#[derive(Default)]
pub(super) struct Follow {
    pub(super) accepted: Option<Uuid>,
    attempted_membership: u64,
    last_read: Option<Instant>,
}

fn show_origin(area: Rect, compact: bool) -> bool {
    !compact && area.width >= 65 && area.height >= 6
}

/// A comfortable row groups each filename with its origin and puts live
/// metrics under the state and byte counts. Short or dense tables use one
/// line per job. Narrow terminals keep progress below the filename.
struct Columns {
    two_lines: bool,
    narrow: bool,
    name: u16,
    meter: u16,
    rate: bool,
    eta: bool,
    state: u16,
    bytes: u16,
}

impl Columns {
    fn for_area(area: Rect, compact: bool) -> Self {
        let narrow = area.width < 65;
        let two_lines = show_origin(area, compact) || narrow && !compact && area.height >= 2;
        let available = area.width.saturating_sub(3); // selection marker + first gap
        if narrow {
            let meter = if two_lines {
                0
            } else {
                available.saturating_sub(31).clamp(4, 10)
            };
            let remaining = available.saturating_sub(meter + u16::from(meter > 0));
            let name = remaining / 2;
            return Self {
                narrow,
                two_lines,
                name,
                meter: if two_lines { name } else { meter },
                rate: false,
                eta: false,
                state: remaining - name,
                bytes: remaining - name,
            };
        }
        let meter = match area.width {
            65..=71 if two_lines => 6,
            width if two_lines => (width / 7).min(24),
            65..=71 => 0,
            72..=79 => 6,
            80..=99 => 12,
            100..=115 => 13,
            _ => 16,
        };
        let rate = !two_lines && area.width >= 100;
        let eta = !two_lines && area.width >= 116;
        let state = if area.width >= 116 { 19 } else { 16 };
        let bytes = if area.width >= 80 { 24 } else { 22 };
        let fixed = state
            + bytes
            + 1
            + meter
            + u16::from(meter > 0)
            + 16 * u16::from(rate)
            + 16 * u16::from(eta);
        Self {
            narrow,
            two_lines,
            name: available.saturating_sub(fixed),
            meter,
            rate,
            eta,
            state,
            bytes,
        }
    }
    fn constraints(&self) -> Vec<Constraint> {
        if self.narrow {
            let mut widths = vec![
                Constraint::Length(self.name),
                Constraint::Length(self.state),
            ];
            if !self.two_lines {
                widths.push(Constraint::Length(self.meter));
            }
            return widths;
        }
        let mut widths = vec![Constraint::Min(16), Constraint::Length(self.state)];
        if self.meter > 0 {
            widths.push(Constraint::Length(self.meter));
        }
        widths.push(Constraint::Length(self.bytes));
        if self.rate {
            widths.push(Constraint::Length(15));
        }
        if self.eta {
            widths.push(Constraint::Length(15));
        }
        widths
    }
    fn labels(&self, app: &App) -> Vec<String> {
        let mut labels = vec![app.tr("downloads-tui-name")];
        if self.narrow && self.two_lines {
            labels.push(app.tr("downloads-tui-state-received"));
            return labels;
        }
        if self.narrow {
            labels.push(app.tr("downloads-tui-state"));
            labels.push("%".to_owned());
            return labels;
        }
        labels.push(app.tr("downloads-tui-state"));
        if self.meter > 0 {
            labels.push("%".to_owned());
        }
        labels.push(app.tr("downloads-tui-received-total"));
        if self.rate {
            labels.push(fit(
                &app.tr("downloads-gui-throughput-label"),
                15,
                app.ascii,
            ));
        }
        if self.eta {
            labels.push("ETA".into());
        }
        labels
    }
}

/// Distinguish similarly named transfers and keep the actual extension visible.
pub(super) fn fit_name(name: &str, width: usize, ascii: bool) -> String {
    if columns(name) <= width {
        return name.to_owned();
    }
    if let Some((stem, extension)) = name.rsplit_once('.') {
        let tail = columns(extension) + 1;
        if (2..=9).contains(&tail) && tail + 6 <= width {
            return format!("{}.{extension}", fit(stem, width - tail, ascii));
        }
    }
    fit(name, width, ascii)
}

/// Progress is received payload, including bytes that may not be durable.
/// A zero length or an unknown total has no meaningful percentage.
fn fraction(job: &Job, scale: u16) -> Option<u16> {
    let total = job.total.filter(|&n| n != 0 && n >= job.received)?;
    Some((u128::from(job.received) * u128::from(scale) / u128::from(total)) as u16)
}

impl App {
    pub(super) fn follow_catalog(&mut self, view: &ClientView, now: Instant) -> Option<Command> {
        if !self.history_visible()
            || !view.snapshot_current()
            || view.snapshot.catalog.recovering
            || view.completed_commands != self.issued_commands
            || self.catalog.pending()
            || self.catalog.error().is_some()
        {
            return None;
        }
        let page = self.catalog.page()?;
        if page.query.cursor.is_some() {
            return None;
        }
        let follow = &mut self.catalog_follow;
        if follow
            .accepted
            .is_some_and(|id| page.entries.iter().any(|entry| entry.job.id == id))
        {
            follow.accepted = None;
        }
        let membership = view.snapshot.catalog.epochs.membership;
        let changed =
            membership > page.revision.membership && membership > follow.attempted_membership;
        if !changed && follow.accepted.is_none()
            || follow
                .last_read
                .is_some_and(|last| now.duration_since(last) < Duration::from_secs(2))
        {
            return None;
        }
        let command = self.catalog.refresh(self.issued_commands)?;
        follow.last_read = Some(now);
        follow.attempted_membership = follow.attempted_membership.max(membership);
        follow.accepted = None;
        Some(command)
    }

    fn meter(&self, job: &Job, width: u16) -> Line<'static> {
        let Some(percent) = fraction(job, 100) else {
            return Line::styled(if self.ascii { "-" } else { "—" }, self.theme.muted);
        };
        let label = format!("{percent:>3}%");
        if width < 8 || self.screen_reader {
            return Line::styled(label, self.theme.state(&job.state));
        }
        let cells = width.saturating_sub(5).min(24);
        let filled = fraction(job, cells).unwrap_or_default();
        let (fill, track) = if self.ascii {
            ("#", "-")
        } else {
            ("━", "─")
        };
        Line::from(vec![
            Span::styled(fill.repeat(filled.into()), self.theme.progress(&job.state)),
            Span::styled(track.repeat((cells - filled).into()), self.theme.track()),
            Span::styled(format!(" {label}"), self.theme.state(&job.state)),
        ])
    }

    fn rate(&self, job: &Job) -> String {
        if matches!(job.state, JobState::Transferring | JobState::Pausing) {
            self.localized(&liquid_i18n::compact_rate(
                self.locale(),
                job.metrics.useful_bytes_per_second,
            ))
        } else {
            "-".into()
        }
    }

    fn eta(&self, job: &Job) -> String {
        if job.state == JobState::Transferring
            && let Some(seconds) = job.metrics.eta_seconds
        {
            let duration = liquid_i18n::duration(self.locale(), seconds);
            self.msg(
                "downloads-gui-eta",
                &[("duration", liquid_i18n::Arg::Message(&duration))],
            )
        } else {
            "-".into()
        }
    }

    fn catalog_row(&self, job: &Job, status: String, cols: &Columns) -> Row<'static> {
        let name = self.multi.marked_name(job.id, self.data(&job.name));
        let name = fit_name(&name, cols.name.into(), self.ascii);
        let status = Line::styled(
            fit(&status, cols.state.into(), self.ascii),
            self.theme.state(&job.state),
        );
        if cols.narrow && !cols.two_lines {
            // Percent is enough for a compact row. Unknown totals keep
            // received bytes when they fit, without inventing a percentage.
            let progress = if fraction(job, 100).is_none() {
                let mut bytes =
                    self.localized(&liquid_i18n::compact_bytes(self.locale(), job.received));
                if columns(&bytes) > usize::from(cols.meter) {
                    bytes.retain(|ch| !ch.is_whitespace());
                }
                if columns(&bytes) <= usize::from(cols.meter) {
                    Line::styled(bytes, self.theme.muted)
                } else {
                    self.meter(job, cols.meter)
                }
            } else {
                self.meter(job, cols.meter)
            };
            return Row::new(vec![
                Cell::from(name),
                Cell::from(status),
                Cell::from(progress),
            ]);
        }
        let budget = usize::from(cols.bytes);
        let mut amounts = self.byte_counts(job);
        if columns(&amounts) > budget {
            amounts.retain(|c| !c.is_whitespace());
        }
        if columns(&amounts) > budget {
            // Never print a clipped number. The compact heading already
            // describes received bytes, and Details retains both numbers.
            amounts = self.localized(&liquid_i18n::compact_bytes(self.locale(), job.received));
        }
        let counts = Line::styled(amounts, self.theme.muted);
        if cols.narrow {
            return Row::new(vec![
                Cell::from(ratatui::text::Text::from(vec![
                    Line::from(name),
                    self.meter(job, cols.meter),
                ])),
                Cell::from(ratatui::text::Text::from(vec![status, counts])),
            ])
            .height(2);
        }
        if cols.two_lines {
            let origin = self.data(liquid_protocol::browser_capture::source_label(&job.source));
            let pair = |first: Line<'static>, second: String| {
                Cell::from(ratatui::text::Text::from(vec![
                    first,
                    Line::styled(second, self.theme.muted),
                ]))
            };
            let mut rate = String::new();
            let mut eta = String::new();
            if matches!(job.state, JobState::Transferring | JobState::Pausing) {
                let value = self.rate(job);
                if columns(&value) <= usize::from(cols.state) {
                    rate = value;
                }
                if job.state == JobState::Transferring && job.metrics.eta_seconds.is_some() {
                    let value = format!("ETA {}", self.eta(job));
                    if columns(&value) <= budget {
                        eta = value;
                    }
                }
            }
            return Row::new(vec![
                pair(
                    Line::styled(name, self.theme.base.add_modifier(Modifier::BOLD)),
                    fit(&origin, cols.name.into(), self.ascii),
                ),
                pair(status, rate),
                Cell::from(self.meter(job, cols.meter)),
                pair(counts, eta),
            ])
            .height(2);
        }
        let mut cells = vec![Cell::from(name), Cell::from(status)];
        if cols.meter > 0 {
            cells.push(Cell::from(self.meter(job, cols.meter)));
        }
        cells.push(Cell::from(counts));
        if cols.rate {
            cells.push(Cell::from(self.rate(job)));
        }
        if cols.eta {
            let eta = self.eta(job);
            // Never display a truncated number as a valid estimate.
            cells.push(Cell::from(if columns(&eta) > 15 {
                "-".to_owned()
            } else {
                eta
            }));
        }
        Row::new(cells)
    }

    pub(super) fn draw_catalog_table(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        snapshot: &Snapshot,
        schedule_blocked: bool,
        status: PageStatus,
    ) {
        let page = self.catalog.page();
        if page.is_none_or(|page| page.entries.is_empty()) && status != PageStatus::Current {
            let (title, hint) = if status == PageStatus::Unavailable {
                (
                    "downloads-gui-unread-title",
                    "downloads-tui-f5-retries-no-resident-jobs-does-not",
                )
            } else {
                (
                    "downloads-tui-reading-the-daemon-catalog",
                    "downloads-gui-loading-help",
                )
            };
            self.catalog_empty(frame, area, self.tr(title), self.tr(hint), false);
            return;
        }
        let Some(page) = page else {
            return;
        };
        if page.entries.is_empty() {
            let query = self.catalog.query();
            if snapshot.catalog.total > 0
                || self.searching
                || !self.search.value.is_empty()
                || !query.search.is_empty()
                || query.queue_id.is_some()
                || !matches!(query.filter, liquid_protocol::catalog::JobFilter::All)
            {
                self.catalog_empty(
                    frame,
                    area,
                    self.tr("downloads-tui-no-rows-in-this-scope"),
                    self.tr("downloads-tui-review-search-state-queue-or-press-f5"),
                    false,
                );
            } else if snapshot.background.running().next().is_some() {
                let groups = snapshot
                    .background
                    .running()
                    .map(|(group, count)| {
                        self.localized(&liquid_i18n::running_tool_label(
                            self.locale(),
                            group,
                            count,
                        ))
                    })
                    .collect::<Vec<_>>()
                    .join("   ");
                let help = self.tr("activity-tools");
                self.catalog_empty(
                    frame,
                    area,
                    self.tr("activity-title"),
                    format!("{help}\n{groups}"),
                    false,
                );
            } else {
                self.catalog_empty(
                    frame,
                    area,
                    self.tr("downloads-tui-your-next-download-starts-here"),
                    if self.can_paste_download() {
                        self.tr("downloads-tui-press-a-to-enter-a-url-and")
                    } else {
                        String::new()
                    },
                    true,
                );
            }
            return;
        }
        let cols = Columns::for_area(area, snapshot.appearance.compact);
        let rows: Vec<Row<'static>> = page
            .entries
            .iter()
            .map(|entry| {
                let Some(job) = select_catalog_job(
                    self.pending_control.as_ref(),
                    &self.detail,
                    snapshot,
                    Some(page),
                    Some(entry.job.id),
                ) else {
                    return Row::new(vec![
                        Cell::from(
                            self.multi
                                .marked_name(entry.job.id, entry.job.id.to_string()),
                        ),
                        Cell::from(self.tr("downloads-tui-record-retired-f5-refreshes")),
                    ])
                    .height(if cols.two_lines { 2 } else { 1 })
                    .style(self.theme.muted);
                };
                let status = if job.state == JobState::Queued && schedule_blocked {
                    self.tr("downloads-tui-wait-review-schedule")
                } else if job.state == JobState::Queued && snapshot.profile_control.admission_paused
                {
                    self.tr("downloads-tui-wait-profile-pause")
                } else {
                    self.state_text(&job.state)
                };
                self.catalog_row(job, status, &cols)
            })
            .collect();
        let mut table = Table::new(rows, cols.constraints())
            .row_highlight_style(Style {
                fg: None,
                ..self.theme.selected
            })
            .highlight_symbol("> ")
            .column_spacing(1);
        let row_height = if cols.two_lines { 2 } else { 1 };
        if area.height > row_height {
            let header = Row::new(cols.labels(self))
                .style(
                    self.theme
                        .on_panel(self.theme.secondary())
                        .add_modifier(Modifier::BOLD),
                )
                .bottom_margin(u16::from(area.height >= 10 && !snapshot.appearance.compact));
            table = table.header(header);
        }
        frame.render_stateful_widget(table, area, &mut self.table);
    }

    fn catalog_empty(
        &self,
        frame: &mut Frame,
        area: Rect,
        title: String,
        text: String,
        show_add: bool,
    ) {
        let theme = self.theme;
        let mut content = Vec::new();
        if show_add && area.height >= 10 && !self.ascii && !self.screen_reader {
            content.push(Line::styled("↓", theme.accent));
            content.push(Line::default());
        }
        content.extend(
            multiselect::wrapped(&[title], area.width)
                .into_iter()
                .map(|line| line.style(theme.base.add_modifier(Modifier::BOLD))),
        );
        content.extend(
            multiselect::wrapped(
                &text.lines().map(String::from).collect::<Vec<_>>(),
                area.width,
            )
            .into_iter()
            .map(|line| line.style(theme.muted)),
        );
        if show_add && area.height as usize >= content.len() + 2 {
            content.push(Line::default());
            content.push(Line::from(Span::styled(
                format!("  a  {}  ", self.tr("downloads-tui-add-download")),
                theme.action(),
            )));
        }
        let top = area.height.saturating_sub(content.len() as u16) / 2;
        let body = Rect::new(area.x, area.y + top, area.width, area.height - top);
        frame.render_widget(Paragraph::new(content).centered(), body);
    }

    pub(super) fn draw_scope(
        &self,
        frame: &mut Frame,
        area: Rect,
        scope: String,
        controls: String,
        snapshot: &Snapshot,
        table: Rect,
    ) {
        let [row, keys] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        let mut spans = vec![Span::styled(self.clean(&scope), self.theme.muted)];
        let search = &self.catalog.query().search;
        if !search.is_empty() {
            let free = usize::from(row.width).saturating_sub(columns(&scope) + 4);
            if free >= 4 {
                spans.push(Span::styled(
                    format!("  / {}", fit(&self.data(search), free, self.ascii)),
                    self.theme.accent,
                ));
            }
        } else if row.width < 116
            && !show_origin(table, snapshot.appearance.compact)
            && let Some(job) = self.selected(snapshot)
            && job.state == JobState::Transferring
        {
            let mut metrics = format!("  {}", self.rate(job));
            if job.metrics.eta_seconds.is_some() {
                metrics.push_str(&format!("   ETA {}", self.eta(job)));
            }
            if columns(&scope) + columns(&metrics) <= usize::from(row.width) {
                spans.push(Span::styled(metrics, self.theme.accent));
            }
        }
        let controls_width = if keys.is_empty() {
            columns(&controls) + 3
        } else {
            0
        };
        let mut free = usize::from(row.width)
            .saturating_sub(spans.iter().map(Span::width).sum::<usize>() + controls_width);
        if self.history_visible()
            && !self.history.rows().is_empty()
            && !self.history_primary(snapshot)
            && free >= 6
        {
            spans.insert(0, Span::styled("HTTP  ", self.theme.accent));
            free -= 6;
        }
        if keys.is_empty() {
            spans.push(Span::raw(" ".repeat(free + 3)));
            spans.extend(self.theme.shortcuts(&controls).spans);
        }
        frame.render_widget(Line::from(spans), row);
        if !keys.is_empty() {
            self.theme.footer(frame, keys, &controls);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_names_keep_extensions_without_splitting_wide_or_combining_glyphs() {
        for (name, ascii) in [
            ("a\u{301}bcde界é-name-2026.zip", false),
            ("very-long-catalog-row.zip", true),
        ] {
            for width in 11..=19 {
                let result = fit_name(name, width, ascii);
                assert!(columns(&result) <= width, "{result}");
                assert!(result.ends_with(".zip"), "{result}");
                if ascii {
                    assert!(result.is_ascii());
                } else {
                    assert!(result.starts_with("a\u{301}"));
                }
            }
        }
    }

    #[test]
    fn percentages_floor_and_require_a_consistent_nonzero_total() {
        let mut job = super::super::tests::job("large.bin", JobState::Finalizing);
        job.total = Some(u64::MAX);
        job.received = u64::MAX - 1;
        assert_eq!(fraction(&job, 100), Some(99));
        job.received += 1;
        assert_eq!(fraction(&job, 100), Some(100));
        for total in [Some(0), Some(10), None] {
            job.total = total;
            assert_eq!(fraction(&job, 100), None);
        }
    }
}
