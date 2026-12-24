//! F3 fills in a local name or explicitly asks the daemon for a shared
//! file's name. Neither action submits the download.
use super::{
    AddForm, App, Event, Frame, KeyCode, KeyEventKind, Line, MAX_INPUT_BYTES, Mode, Rect, Span,
    catalog, chrome,
};
use liquid_protocol::{
    Command, Reply, Uuid,
    browser_capture::{mega_link, remote_filename_hint, suggested_filename, valid_filename},
    providers::{ProviderFamily, ProviderReply, ProviderRequest, ProviderSource},
};

pub(super) enum Suggestion {
    Local(String),
    Remote,
}

impl AddForm {
    pub(super) fn filename_suggestion(&self) -> Option<Suggestion> {
        let destination = &self.destination;
        if self.focus != 1
            || self.reference_open
            || self.sources_open
            || destination.cursor != destination.value.len()
            || !destination.value.is_empty()
                && !destination.value.ends_with(std::path::is_separator)
                && !self.has_placeholder()
        {
            return None;
        }
        let url = self.url.value.trim();
        if remote_filename_hint(url) {
            return Some(Suggestion::Remote);
        }
        let name = suggested_filename(url)?;
        (destination.value.len().saturating_add(name.len()) <= MAX_INPUT_BYTES)
            .then_some(Suggestion::Local(name))
    }
}

// Only one worker may be in flight. Cancelling drops the copy of the private
// link immediately, but keeps the slot occupied until the worker finishes.
pub(super) enum Lookup {
    Pending {
        draft: Uuid,
        url: String,
        destination: String,
    },
    Cancelled,
}

impl Lookup {
    pub(super) fn new(form: &AddForm) -> (Self, Command) {
        let url = form.url.value.trim().to_owned();
        let lookup = Self::Pending {
            draft: form.idempotency_key,
            url: url.clone(),
            destination: form.destination.value.clone(),
        };
        let command = Command::Provider(ProviderRequest::Resolve {
            source: ProviderSource {
                family: ProviderFamily::Direct,
                url,
                account: None,
            },
        });
        (lookup, command)
    }

    pub(super) fn observe(&mut self, event: &Event) {
        // Even if the user undoes an edit or reopens the same draft, a reply
        // to an earlier F3 should never replace the current destination.
        if matches!(event, Event::Paste(_))
            || matches!(event, Event::Key(key)
                if key.kind != KeyEventKind::Release && key.code != KeyCode::F(3))
        {
            *self = Self::Cancelled;
        }
    }
}

impl App {
    pub(super) fn draw_filename_hint(&self, frame: &mut Frame, area: Rect, filename: &Suggestion) {
        let hint = match filename {
            Suggestion::Remote if self.filename_lookup.is_some() => {
                Line::styled(self.tr("forms-gui-checking"), self.theme.muted)
            }
            Suggestion::Remote => self
                .theme
                .shortcuts(&format!("F3 {}", self.tr("downloads-tui-name"))),
            Suggestion::Local(name) => {
                let key = format!("F3  {}  ", self.tr("downloads-tui-name"));
                let room = usize::from(area.width).saturating_sub(chrome::columns(&key));
                Line::from(vec![
                    Span::styled(key, self.theme.accent),
                    Span::styled(
                        catalog::fit_name(&self.data(name), room, self.ascii),
                        self.theme.secondary(),
                    ),
                ])
            }
        };
        frame.render_widget(hint, area);
    }

    pub(super) fn finish_filename_lookup(&mut self, reply: Result<Reply, String>) {
        let Some(Lookup::Pending {
            draft,
            url,
            destination,
        }) = self.filename_lookup.take()
        else {
            return;
        };
        let Mode::Add(form) = &mut self.mode else {
            return;
        };
        if self.pending_add.is_some()
            || self.retired_add.is_some()
            || form.idempotency_key != draft
            || form.url.value.trim() != url
            || form.destination.value != destination
            || !matches!(form.filename_suggestion(), Some(Suggestion::Remote))
        {
            return;
        }
        // Treat the result strictly as a name. Keep the user's original link
        // and require a separate, explicit Add even after a successful lookup.
        self.error = match reply {
            Ok(Reply::Provider(ProviderReply::Resolution { items })) => match items.as_slice() {
                [item] if valid_filename(&item.name) => {
                    if form.insert_destination(&item.name) {
                        return;
                    }
                    Some(self.tr("forms-gui-the-url-or-path-exceeds-the-allowed-length"))
                }
                [_] => Some(self.name_unavailable()),
                _ => Some(self.tr("downloads-link-single")),
            },
            Ok(Reply::Error(problem)) => {
                Some(self.localized(&liquid_i18n::problem(self.locale(), &problem)))
            }
            _ if mega_link(&url) => Some(self.tr("downloads-link-temporary")),
            _ => Some(self.name_unavailable()),
        };
    }

    fn name_unavailable(&self) -> String {
        format!(
            "{} · {}",
            self.tr("downloads-tui-name"),
            self.tr("downloads-tui-unavailable"),
        )
    }
}
