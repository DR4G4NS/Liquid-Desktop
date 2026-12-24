//! Searchable routing to the same sections and typed forms as the visible
//! controls. Confirming a match never fills or confirms a destructive form.
use super::*;
use gpui_kit::component::command::{Command as Palette, CommandGroup, CommandItem, CommandState};
use liquid_i18n::tool_label;
use liquid_protocol::tool_forms::Tool;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Target {
    Add,
    Section(Section),
    Limits,
    Browser,
    Details(Uuid),
    Tool(Tool),
}

struct Entry {
    target: Target,
    label: String,
    glyph: Glyph,
    keywords: Vec<String>,
}

impl Entry {
    fn new(target: Target, label: String, glyph: Glyph) -> Self {
        Self {
            target,
            label,
            glyph,
            keywords: Vec::new(),
        }
    }

    fn render(&self) -> CommandItem {
        CommandItem::new()
            .label(self.label.clone())
            .icon(self.glyph)
            .keywords(self.keywords.clone())
    }
}

struct Choices(Vec<(String, Vec<Entry>)>);

impl Choices {
    fn new(lang: Language, selected: Option<Uuid>, tools: bool) -> Self {
        let mut common = vec![Entry::new(
            Target::Add,
            ftext(lang, "forms-gui-new-download"),
            Glyph::Plus,
        )];
        if let Some(id) = selected {
            common.push(Entry::new(
                Target::Details(id),
                dtext(lang, "downloads-gui-overview"),
                Glyph::File,
            ));
        }
        common.extend(chrome::SECTIONS.into_iter().map(|(section, _, glyph)| {
            Entry::new(Target::Section(section), section.label(lang), glyph)
        }));
        common.extend([
            Entry::new(
                Target::Limits,
                dtext(lang, "downloads-gui-resources"),
                Glyph::Gauge,
            ),
            Entry::new(
                Target::Browser,
                ftext(lang, "browser-settings-title"),
                Glyph::Globe,
            ),
        ]);
        let mut groups = vec![(ftext(lang, "forms-gui-actions"), common)];
        if tools {
            groups.extend(Group::ALL.into_iter().map(|group| {
                let title = tool_label(lang, group.label_key()).to_owned();
                let entries = Tool::all(group)
                    .iter()
                    .map(|&tool| Entry {
                        target: Target::Tool(tool),
                        label: tool_label(lang, tool.label_key()).to_owned(),
                        glyph: profile_tools::group_icon(group),
                        keywords: vec![
                            title.clone(),
                            group.id().into(),
                            tool.id().into(),
                            tool_label(Language::En, tool.label_key()).into(),
                        ],
                    })
                    .collect();
                (title, entries)
            }));
        }
        Self(groups)
    }

    fn target(&self, section: usize, row: usize) -> Option<Target> {
        self.0.get(section)?.1.get(row).map(|entry| entry.target)
    }
}

impl Downloads {
    pub(super) fn open_palette(&self, window: &mut Window, cx: &mut Context<Self>) {
        if window.has_active_dialog(cx)
            || self.confirm_cancel
            || self.confirm_retry.is_some()
            || self.selection.reviewing()
            || self.source_change.is_some()
        {
            return;
        }
        let lang = self.lang;
        let selected = self.selected_job().map(|job| job.id);
        let choices = std::rc::Rc::new(Choices::new(lang, selected, self.can_pick_tool()));
        let view = cx.weak_entity();
        let state = cx.new(|cx| CommandState::new(window, cx));
        let initial_focus = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if initial_focus.replace(false) {
                state.update(cx, |state, cx| state.focus(window, cx));
            }
            let mut palette = Palette::new(&state)
                .bordered(false)
                .placeholder(ftext(lang, "forms-gui-search-action"))
                .max_h((window.viewport_size().height - px(174.)).clamp(px(128.), px(410.)))
                .empty(move |_, _, _| {
                    div()
                        .p_5()
                        .text_color(color(MUTED))
                        .child(ftext(lang, "forms-gui-no-action"))
                });
            for (heading, entries) in &choices.0 {
                palette = palette.group(
                    CommandGroup::new()
                        .label(heading.clone())
                        .items(entries.iter().map(Entry::render)),
                );
            }
            let view = view.clone();
            let choices = choices.clone();
            let width = (window.viewport_size().width - px(40.)).min(px(610.));
            dialog
                .w(width)
                .close_button(false)
                .margin_top(px(36.))
                .child(palette.on_confirm(move |path, window, cx| {
                    let Some(target) = choices.target(path.section, path.row) else {
                        return;
                    };
                    window.close_dialog(cx);
                    let _ = view.update(cx, |this, cx| this.run_palette_target(target, window, cx));
                }))
        });
    }

    fn run_palette_target(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        match target {
            Target::Add => self.open_add(false, window, cx),
            Target::Section(section) => self.visit_section(section, window, cx),
            Target::Limits => self.open_limits(window, cx),
            Target::Browser => self.open_browser_settings(window, cx),
            Target::Details(id) => {
                if self.selected == Some(id) && self.catalog_job(Some(id)).is_some() {
                    self.visit_section(Section::Downloads, window, cx);
                    self.select(id, true, cx);
                }
            }
            Target::Tool(tool) => {
                if !self.can_pick_tool() {
                    return;
                }
                let artifact = (self.navigation.section == Section::Library)
                    .then(|| self.library.read(cx).selected())
                    .flatten();
                let values = tool.library_values(artifact);
                self.open_subview(Subview::ProfileTools, window, cx);
                self.select_tool(tool, values, window, cx);
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Choices, Group, Language, Target, Tool};

    #[test]
    fn palette_coordinates_cover_every_localized_form_and_preserve_open_editors() {
        liquid_i18n::initialize().unwrap();
        for lang in Language::ALL {
            let list = Choices::new(lang, None, true);
            assert_eq!(list.target(0, 0), Some(Target::Add));
            for (section, group) in Group::ALL.into_iter().enumerate() {
                for (row, &tool) in Tool::all(group).iter().enumerate() {
                    assert_eq!(list.target(section + 1, row), Some(Target::Tool(tool)));
                    assert!(!list.0[section + 1].1[row].label.trim().is_empty());
                }
            }
            assert_eq!(list.target(usize::MAX, 0), None);
            assert_eq!(Choices::new(lang, None, false).target(1, 0), None);
        }
    }
}
