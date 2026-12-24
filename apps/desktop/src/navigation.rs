//! Visibility and return routes. Drafts and scroll handles stay in their owners.
use crate::locale::Language;

const BROWSER_FOCUS_SLOT: usize = 6 * 4;
const TOOLS_FOCUS_SLOT: usize = BROWSER_FOCUS_SLOT + 1;
pub const FOCUS_SLOTS: usize = TOOLS_FOCUS_SLOT + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusCandidate {
    Missing,
    Hidden,
    Visible,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusDecision {
    WaitForFrame,
    Restore,
    Fallback,
}
pub fn focus_decision(
    expected_slot: usize,
    current_slot: usize,
    route_visible: bool,
    candidate: FocusCandidate,
) -> FocusDecision {
    if expected_slot != current_slot || !route_visible {
        FocusDecision::WaitForFrame
    } else if candidate == FocusCandidate::Visible {
        FocusDecision::Restore
    } else {
        FocusDecision::Fallback
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Downloads,
    Links,
    Queues,
    Automations,
    Settings,
    Library,
}
impl Section {
    pub fn label(self, lang: Language) -> String {
        let locale = lang;
        let section = match self {
            Self::Downloads => liquid_i18n::SectionLabel::Downloads,
            Self::Links => liquid_i18n::SectionLabel::Links,
            Self::Queues => liquid_i18n::SectionLabel::Queues,
            Self::Automations => liquid_i18n::SectionLabel::Automations,
            Self::Settings => liquid_i18n::SectionLabel::Settings,
            Self::Library => liquid_i18n::SectionLabel::Library,
        };
        liquid_i18n::section(locale, section)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subview {
    Configuration,
    Resources,
    JobSettings,
    BrowserIntegration,
    ProfileTools,
}

#[derive(Default)]
pub struct Navigation {
    pub section: Section,
    subview: Option<Subview>,
    return_to: Section,
}
impl Navigation {
    pub fn showing(&self, view: Subview) -> bool {
        self.subview == Some(view)
    }
    pub fn home(&self) -> bool {
        self.subview.is_none()
    }
    pub fn focus_slot(&self) -> usize {
        let section = match self.section {
            Section::Downloads => 0,
            Section::Links => 1,
            Section::Queues => 2,
            Section::Settings => 3,
            Section::Library => 4,
            Section::Automations => 5,
        };
        let editor = match self.subview {
            None => 0,
            Some(Subview::Configuration) => 1,
            Some(Subview::Resources) => 2,
            Some(Subview::JobSettings) => 3,
            Some(Subview::BrowserIntegration) => return BROWSER_FOCUS_SLOT,
            Some(Subview::ProfileTools) => return TOOLS_FOCUS_SLOT,
        };
        section * 4 + editor
    }
    pub fn visit(&mut self, section: Section) {
        self.section = section;
        self.subview = None;
    }
    pub fn open(&mut self, view: Subview) {
        self.return_to = self.section;
        self.subview = Some(view);
    }
    pub fn back(&mut self) {
        self.section = self.return_to;
        self.subview = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fluent_section_labels_preserve_the_current_route_and_focus_scope() {
        let mut navigation = Navigation::default();
        for (section, es, en) in [
            (Section::Downloads, "Descargas", "Downloads"),
            (Section::Links, "Enlaces", "Links"),
            (Section::Queues, "Colas", "Queues"),
            (Section::Automations, "Automatizaciones", "Automations"),
            (Section::Settings, "Ajustes", "Settings"),
            (Section::Library, "Biblioteca", "Library"),
        ] {
            navigation.visit(section);
            let slot = navigation.focus_slot();
            assert_eq!(section.label(Language::Es), es);
            assert_eq!(section.label(Language::En), en);
            assert_eq!(navigation.section, section);
            assert_eq!(navigation.focus_slot(), slot);
            assert!(navigation.home());
        }
    }

    #[test]
    fn automations_appends_focus_memory_without_renumbering_existing_routes() {
        let mut navigation = Navigation::default();
        for (section, slot) in [
            (Section::Downloads, 0),
            (Section::Links, 4),
            (Section::Queues, 8),
            (Section::Settings, 12),
            (Section::Library, 16),
            (Section::Automations, 20),
        ] {
            navigation.visit(section);
            assert_eq!(navigation.focus_slot(), slot);
        }
        navigation.visit(Section::Settings);
        navigation.open(Subview::BrowserIntegration);
        assert_eq!(navigation.focus_slot(), 24);
        navigation.back();
        assert_eq!(navigation.focus_slot(), 12);
    }

    #[test]
    fn contextual_editors_return_to_their_nominal_section() {
        for origin in [
            Section::Downloads,
            Section::Links,
            Section::Queues,
            Section::Settings,
            Section::Library,
            Section::Automations,
        ] {
            for editor in [
                Subview::Configuration,
                Subview::Resources,
                Subview::JobSettings,
            ] {
                let mut navigation = Navigation::default();
                navigation.visit(origin);
                navigation.open(editor);
                assert_eq!(navigation.section, origin);
                assert!(navigation.showing(editor));
                navigation.back();
                assert_eq!(navigation.section, origin);
                assert!(navigation.home());
            }
        }
    }

    #[test]
    fn switching_sections_hides_the_editor_and_reopening_captures_the_new_origin() {
        let mut navigation = Navigation::default();
        navigation.open(Subview::Configuration);
        navigation.visit(Section::Queues);
        assert!(navigation.home());
        assert_eq!(navigation.section, Section::Queues);
        navigation.visit(Section::Settings);
        navigation.open(Subview::Configuration);
        navigation.back();
        assert_eq!(navigation.section, Section::Settings);
    }

    #[test]
    fn focus_slots_are_bounded_and_distinct_for_every_section_and_editor() {
        let mut seen = [false; FOCUS_SLOTS];
        let mut navigation = Navigation::default();
        for section in [
            Section::Downloads,
            Section::Links,
            Section::Queues,
            Section::Settings,
            Section::Library,
            Section::Automations,
        ] {
            navigation.visit(section);
            let slot = navigation.focus_slot();
            assert!(!seen[slot]);
            seen[slot] = true;
            for editor in [
                Subview::Configuration,
                Subview::Resources,
                Subview::JobSettings,
            ] {
                navigation.open(editor);
                let slot = navigation.focus_slot();
                assert!(!seen[slot]);
                seen[slot] = true;
            }
        }
        navigation.visit(Section::Settings);
        navigation.open(Subview::BrowserIntegration);
        let slot = navigation.focus_slot();
        assert!(!seen[slot]);
        seen[slot] = true;
        navigation.open(Subview::ProfileTools);
        assert!(!seen[navigation.focus_slot()]);
        seen[navigation.focus_slot()] = true;
        assert!(seen.into_iter().all(|slot| slot));
        navigation.visit(Section::Downloads);
        let downloads = navigation.focus_slot();
        navigation.visit(Section::Settings);
        navigation.open(Subview::Resources);
        navigation.back();
        navigation.visit(Section::Downloads);
        assert_eq!(navigation.focus_slot(), downloads);
    }
    #[test]
    fn focus_restoration_rejects_stale_routes_and_hidden_or_released_controls() {
        assert_eq!(
            focus_decision(0, 12, true, FocusCandidate::Visible),
            FocusDecision::WaitForFrame
        );
        assert_eq!(
            focus_decision(0, 0, false, FocusCandidate::Visible),
            FocusDecision::WaitForFrame
        );
        assert_eq!(
            focus_decision(0, 0, true, FocusCandidate::Hidden),
            FocusDecision::Fallback,
            "a live Add input must not regain focus while a narrow inspector hides it"
        );
        assert_eq!(
            focus_decision(0, 0, true, FocusCandidate::Missing),
            FocusDecision::Fallback,
            "recreated editor fields cannot retain an expired weak handle"
        );
        assert_eq!(
            focus_decision(0, 0, true, FocusCandidate::Visible),
            FocusDecision::Restore
        );
    }
}
