use std::default::Default;

use x11rb::protocol::{Event, xproto};
use xim::{AHashMap, AttributeName, Client, ClientError, ClientHandler, InputStyle};

pub enum XimCallbackEvent {
    XimXEvent(x11rb::protocol::Event),
    XimPreeditEvent(xproto::Window, String, usize),
    XimCancelEvent(xproto::Window),
    XimCommitEvent(xproto::Window, String),
}

pub struct XimHandler {
    pub im_id: u16,
    pub ic_id: u16,
    pub connected: bool,
    pub forwarded_since_reset: bool,
    pub replacing: bool,
    pub queued_keys: std::collections::VecDeque<xproto::KeyPressEvent>,
    preedit: String,
    suppressed: bool,
    pub window: xproto::Window,
    pub last_callback_event: Option<XimCallbackEvent>,
}

pub(super) const MAX_PENDING_KEYS: usize = 256;

pub(super) fn raw_key(event: xproto::KeyPressEvent) -> Option<Event> {
    match event.response_type {
        xproto::KEY_PRESS_EVENT => Some(Event::KeyPress(event)),
        xproto::KEY_RELEASE_EVENT => Some(Event::KeyRelease(event)),
        _ => None,
    }
}

impl XimHandler {
    pub fn begin_reset(&mut self) {
        // An idle focus reset must not suppress a direct commit (no PreeditStart).
        self.suppressed |= !self.preedit.is_empty();
        self.forwarded_since_reset = false;
    }

    fn accepts(&self, context: u16) -> bool {
        !self.replacing && context == self.ic_id
    }

    pub fn new() -> Self {
        Self {
            im_id: Default::default(),
            ic_id: Default::default(),
            connected: false,
            forwarded_since_reset: false,
            replacing: false,
            queued_keys: Default::default(),
            preedit: String::new(),
            suppressed: false,
            window: Default::default(),
            last_callback_event: None,
        }
    }
}

impl<C: xim::ClientCore<XEvent = xproto::KeyPressEvent>> ClientHandler<C> for XimHandler {
    fn handle_connect(&mut self, client: &mut C) -> Result<(), ClientError> {
        client.open("C")
    }

    fn handle_open(&mut self, client: &mut C, input_method_id: u16) -> Result<(), ClientError> {
        self.im_id = input_method_id;

        client.get_im_values(input_method_id, &[AttributeName::QueryInputStyle])
    }

    fn handle_get_im_values(
        &mut self,
        client: &mut C,
        input_method_id: u16,
        attributes: AHashMap<AttributeName, Vec<u8>>,
    ) -> Result<(), ClientError> {
        let style = InputStyle::PREEDIT_CALLBACKS | InputStyle::STATUS_NOTHING;
        let bytes = attributes
            .get(&AttributeName::QueryInputStyle)
            .ok_or(ClientError::InvalidReply)?;
        if !xim::read::<xim::InputStyleList>(bytes)?
            .styles
            .contains(&style)
        {
            return Err(ClientError::InvalidReply);
        }
        let ic_attributes = client
            .build_ic_attributes()
            .push(AttributeName::InputStyle, style)
            .push(AttributeName::ClientWindow, self.window)
            .push(AttributeName::FocusWindow, self.window)
            .build();
        client.create_ic(input_method_id, ic_attributes)
    }

    fn handle_create_ic(
        &mut self,
        client: &mut C,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        if self.window != 0 {
            client.set_focus(input_method_id, input_context_id)?;
        }
        if self.replacing {
            client.destroy_ic(input_method_id, self.ic_id)?;
            self.preedit.clear();
            self.suppressed = false;
            self.replacing = false;
            while let Some(event) = self.queued_keys.front() {
                client.forward_event(
                    input_method_id,
                    input_context_id,
                    xim::ForwardEventFlag::empty(),
                    event,
                )?;
                self.queued_keys.pop_front();
                self.forwarded_since_reset = true;
            }
        }
        self.connected = true;
        self.ic_id = input_context_id;
        Ok(())
    }

    fn handle_commit(
        &mut self,
        _client: &mut C,
        _input_method_id: u16,
        input_context_id: u16,
        text: &str,
    ) -> Result<(), ClientError> {
        if self.suppressed || !self.accepts(input_context_id) {
            return Ok(());
        }
        // Keep the protocol buffer for Draw(delete) that can follow Commit.
        self.last_callback_event = Some(XimCallbackEvent::XimCommitEvent(
            self.window,
            String::from(text),
        ));
        Ok(())
    }

    fn handle_forward_event(
        &mut self,
        _client: &mut C,
        _input_method_id: u16,
        input_context_id: u16,
        _flag: xim::ForwardEventFlag,
        xev: C::XEvent,
    ) -> Result<(), ClientError> {
        if !self.accepts(input_context_id) {
            return Ok(());
        }
        self.last_callback_event = raw_key(xev).map(XimCallbackEvent::XimXEvent);
        Ok(())
    }

    fn handle_close(&mut self, client: &mut C, _input_method_id: u16) -> Result<(), ClientError> {
        client.disconnect()
    }

    fn handle_preedit_start(
        &mut self,
        client: &mut C,
        input_method_id: u16,
        input_context_id: u16,
    ) -> Result<(), ClientError> {
        if self.accepts(input_context_id) {
            self.preedit.clear();
            self.suppressed = false;
        }
        client.send_req(xim::Request::PreeditStartReply {
            input_method_id,
            input_context_id,
            return_value: LIMIT as i32,
        })
    }

    fn handle_preedit_done(&mut self, _: &mut C, _: u16, ic: u16) -> Result<(), ClientError> {
        if !self.accepts(ic) {
            return Ok(());
        }
        if !self.suppressed {
            self.last_callback_event = Some(XimCallbackEvent::XimCancelEvent(self.window));
        }
        self.preedit.clear();
        self.suppressed = false;
        Ok(())
    }

    fn handle_preedit_draw(
        &mut self,
        _: &mut C,
        _: u16,
        ic: u16,
        caret: i32,
        first: i32,
        length: i32,
        status: xim::PreeditDrawStatus,
        text: &str,
        _: Vec<xim::Feedback>,
    ) -> Result<(), ClientError> {
        if !self.accepts(ic) {
            return Ok(());
        }
        let caret = apply_draw(&mut self.preedit, caret, first, length, status, text)?;
        if !self.suppressed {
            self.last_callback_event = Some(if self.preedit.is_empty() {
                XimCallbackEvent::XimCancelEvent(self.window)
            } else {
                XimCallbackEvent::XimPreeditEvent(self.window, self.preedit.clone(), caret)
            });
        }
        Ok(())
    }
}

const LIMIT: usize = 64 * 1024;

fn scalar_offset(text: &str, index: usize) -> Result<usize, ClientError> {
    text.char_indices()
        .map(|(offset, _)| offset)
        .chain(std::iter::once(text.len()))
        .nth(index)
        .ok_or(ClientError::InvalidReply)
}

fn apply_draw(
    buffer: &mut String,
    caret: i32,
    first: i32,
    length: i32,
    status: xim::PreeditDrawStatus,
    text: &str,
) -> Result<usize, ClientError> {
    let first = usize::try_from(first).map_err(|_| ClientError::InvalidReply)?;
    let length = usize::try_from(length).map_err(|_| ClientError::InvalidReply)?;
    let start = scalar_offset(buffer, first)?;
    let end = scalar_offset(
        buffer,
        first.checked_add(length).ok_or(ClientError::InvalidReply)?,
    )?;
    if status.contains(xim::PreeditDrawStatus::NO_STRING) {
        if !text.is_empty() {
            return Err(ClientError::InvalidReply);
        }
    } else {
        let retained = buffer.len() - (end - start);
        if text.len() > LIMIT - retained {
            return Err(ClientError::InvalidReply);
        }
        buffer.replace_range(start..end, text);
    }
    let offset = scalar_offset(
        buffer,
        usize::try_from(caret).map_err(|_| ClientError::InvalidReply)?,
    )?;
    Ok(buffer[..offset].encode_utf16().count())
}

#[cfg(test)]
mod delta_tests {
    use super::*;
    use xim::PreeditDrawStatus as Status;

    #[test]
    fn active_preedit_uses_scalar_deltas_and_utf16_caret() {
        let mut text = String::new();
        let draw = Status::empty();
        assert_eq!(apply_draw(&mut text, 2, 0, 0, draw, "に🚀").unwrap(), 3);
        assert_eq!(apply_draw(&mut text, 2, 0, 1, draw, "🦊").unwrap(), 4);
        assert_eq!(
            apply_draw(&mut text, 1, 0, 2, Status::NO_STRING, "").unwrap(),
            2
        );
        assert_eq!(text, "🦊🚀");
        assert_eq!(apply_draw(&mut text, 0, 0, 2, draw, "").unwrap(), 0);
        assert!(text.is_empty());
    }

    #[test]
    fn rejects_invalid_lengths_and_bounds_cumulative_text() {
        let mut text = "a".repeat(LIMIT);
        let draw = Status::empty();
        assert!(apply_draw(&mut text, 1, 1, 0, draw, "b").is_err());
        assert_eq!(text.len(), LIMIT);
        assert!(apply_draw(&mut text, 0, -1, 0, draw, "").is_err());
        assert!(apply_draw(&mut text, 0, i32::MAX, 2, draw, "").is_err());
        assert!(apply_draw(&mut text, 0, 0, 0, Status::NO_STRING, "x").is_err());
    }
}
