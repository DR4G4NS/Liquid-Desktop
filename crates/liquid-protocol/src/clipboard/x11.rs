//! XFixes notifies on a new CLIPBOARD owner. Each conversion has a fresh
//! requestor so a slow former owner cannot supply the next selection.
use super::{MAX_LINK_BYTES, State, WatchStatus};
use std::error::Error;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use x11rb::{
    COPY_DEPTH_FROM_PARENT, NONE,
    connection::Connection,
    protocol::{
        Event,
        xfixes::{ConnectionExt as _, SelectionEventMask},
        xproto::{Atom, ConnectionExt as _, CreateWindowAux, Window, WindowClass},
    },
    rust_connection::RustConnection,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(super) fn local_session() -> bool {
    // XWayland exposes DISPLAY even when the compositor owns the clipboard.
    // SSH forwarding belongs to the remote user's session.
    let display = std::env::var("DISPLAY").unwrap_or_default();
    (display.starts_with(':') || display.starts_with("unix:"))
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
        && std::env::var_os("XDG_SESSION_TYPE").is_none_or(|v| v == "x11")
}

fn window(connection: &RustConnection, root: Window) -> Result<Window> {
    let window = connection.generate_id()?;
    connection
        .create_window(
            COPY_DEPTH_FROM_PARENT,
            window,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            0,
            &CreateWindowAux::new(),
        )?
        .check()?;
    Ok(window)
}

struct Request {
    window: Window,
    time: u32,
    deadline: Instant,
}

fn discard(connection: &RustConnection, request: &mut Option<Request>) -> Result<()> {
    if let Some(old) = request.take() {
        connection.destroy_window(old.window)?;
        connection.flush()?;
    }
    Ok(())
}

pub(super) fn watch(shared: &Arc<Mutex<State>>) -> Result<()> {
    let (connection, screen) = x11rb::connect(None)?;
    let root = connection.setup().roots[screen].root;
    connection.xfixes_query_version(1, 0)?.reply()?;
    let atom = |s: &[u8]| -> Result<Atom> { Ok(connection.intern_atom(false, s)?.reply()?.atom) };
    let clipboard = atom(b"CLIPBOARD")?;
    let utf8 = atom(b"UTF8_STRING")?;
    let property = atom(b"LIQUID_CLIPBOARD_LINK")?;
    let listener = window(&connection, root)?;
    connection
        .xfixes_select_selection_input(
            listener,
            clipboard,
            SelectionEventMask::SET_SELECTION_OWNER
                | SelectionEventMask::SELECTION_WINDOW_DESTROY
                | SelectionEventMask::SELECTION_CLIENT_CLOSE,
        )?
        .check()?;
    {
        let mut state = shared.lock().unwrap_or_else(|err| err.into_inner());
        if state.phase != WatchStatus::Starting {
            return Ok(());
        }
        state.phase = WatchStatus::Watching;
    }
    let mut request: Option<Request> = None;
    loop {
        let now = Instant::now();
        {
            let mut state = shared.lock().unwrap_or_else(|err| err.into_inner());
            if state.phase != WatchStatus::Watching {
                break;
            }
            state.expire(now);
        }
        if request.as_ref().is_some_and(|r| r.deadline <= now) {
            discard(&connection, &mut request)?;
        }
        match connection.poll_for_event()? {
            Some(Event::XfixesSelectionNotify(event))
                if event.window == listener && event.selection == clipboard =>
            {
                discard(&connection, &mut request)?;
                if event.owner != NONE {
                    let window = window(&connection, root)?;
                    request = Some(Request {
                        window,
                        time: event.selection_timestamp,
                        deadline: now + Duration::from_secs(1),
                    });
                    connection.convert_selection(
                        window,
                        clipboard,
                        utf8,
                        property,
                        event.selection_timestamp,
                    )?;
                    connection.flush()?;
                }
            }
            Some(Event::SelectionNotify(event))
                if request.as_ref().is_some_and(|r| {
                    event.requestor == r.window
                        && event.time == r.time
                        && event.target == utf8
                        && event.selection == clipboard
                }) =>
            {
                if event.property == property {
                    // Asking for UTF8_STRING and at most 8 KiB also declines
                    // incremental offers, binary targets and oversized text.
                    let value = connection
                        .get_property(
                            false,
                            event.requestor,
                            property,
                            utf8,
                            0,
                            (MAX_LINK_BYTES / 4) as u32,
                        )?
                        .reply()?;
                    if value.type_ == utf8 && value.format == 8 && value.bytes_after == 0 {
                        shared
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .offer(&value.value, now);
                    }
                }
                discard(&connection, &mut request)?;
            }
            Some(_) => (),
            None => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    Ok(())
}
