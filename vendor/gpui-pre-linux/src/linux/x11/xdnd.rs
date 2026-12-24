//! One XDND conversion, initiated only by Drop. A fresh unmapped requestor
//! isolates late notifications/properties, even on repeated server timestamps.
//! https://wiki.freedesktop.org/www/Specifications/XDND/
use super::{X11Client, X11ClientState, XcbAtoms};
use crate::linux::drop_input::{DropInput, OfferType};
use calloop::RegistrationToken;
use gpui::{ExternalLinkDrop, ExternalPaths, FileDropEvent, point, px};
use std::{
    ffi::{CString, OsString},
    os::unix::ffi::OsStringExt,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use x11rb::{
    connection::Connection,
    protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask},
};

#[path = "xdnd_state.rs"]
mod machine;
use super::super::xdnd_trace::{Mark, mark};
use machine::{Gesture, WAIT};
#[path = "xdnd_reader.rs"]
mod reader;

#[derive(Default)]
pub(crate) struct Xdnd {
    gesture: Option<Gesture>,
    generation: u64,
    pending: Option<Arc<AtomicBool>>,
    reader: Option<reader::Pump>,
    timer: Option<RegistrationToken>,
}

fn choose(atoms: &XcbAtoms, offered: &[u32]) -> u32 {
    [
        atoms.TextUriList,
        atoms.TEXT_PLAIN_UTF8,
        atoms.UTF8_STRING,
        atoms.TEXT_PLAIN,
    ]
    .into_iter()
    .find(|mime| offered.contains(mime))
    .unwrap_or(0)
}

fn offered(state: &X11ClientState, source: u32, listed: bool, inline: &[u32]) -> u32 {
    if !listed {
        return choose(&state.atoms, inline);
    }
    let reply = state
        .xcb_connection
        .get_property(
            false,
            source,
            state.atoms.XdndTypeList,
            AtomEnum::ATOM,
            0,
            128,
        )
        .ok()
        .and_then(|c| c.reply().ok());
    let Some(reply) = reply else { return 0 };
    if reply.type_ != u32::from(AtomEnum::ATOM) || reply.format != 32 || reply.bytes_after != 0 {
        return 0;
    }
    reply
        .value32()
        .map(|list| choose(&state.atoms, &list.collect::<Vec<_>>()))
        .unwrap_or(0)
}

fn send(state: &X11ClientState, source: u32, ty: u32, fields: [u32; 5]) {
    let message = ClientMessageEvent::new(32, source, ty, fields);
    let _ = state
        .xcb_connection
        .send_event(false, source, EventMask::NO_EVENT, message);
    let _ = state.xcb_connection.flush();
}
fn finish(state: &X11ClientState, g: Gesture, consumed: bool) {
    if !(2..=5).contains(&g.version) {
        return;
    }
    let success = consumed && g.version == 5;
    send(
        state,
        g.source,
        state.atoms.XdndFinished,
        [
            g.target,
            u32::from(success),
            if success {
                state.atoms.XdndActionCopy
            } else {
                0
            },
            0,
            0,
        ],
    );
    mark(if success {
        Mark::FinishedCopy
    } else {
        Mark::FinishedNone
    });
}

fn release(state: &mut X11ClientState) -> Option<Gesture> {
    let gesture = state.xdnd_state.gesture.take()?;
    if let Some(token) = state.xdnd_state.timer.take() {
        state.loop_handle.remove(token);
    }
    if state.xdnd_state.pending.take().is_some()
        && let Some(reader) = &state.xdnd_state.reader
    {
        reader.replace(None);
    }
    Some(gesture)
}
pub(super) fn cancel(state: &mut X11ClientState) {
    let pending = state.xdnd_state.pending.is_some();
    if let Some(g) = release(state)
        && pending
    {
        finish(state, g, false);
    }
}
pub(super) fn cancel_target(state: &mut X11ClientState, id: u32) {
    if state.xdnd_state.gesture.is_some_and(|g| g.target == id) {
        mark(Mark::TargetCancelled);
        cancel(state);
    }
}

fn owns(state: &X11ClientState, source: u32) -> bool {
    state
        .xcb_connection
        .get_selection_owner(state.atoms.XdndSelection)
        .ok()
        .and_then(|c| c.reply().ok())
        .is_some_and(|r| r.owner == source && source != 0)
}
fn request(state: &mut X11ClientState, g: Gesture, time: u32) -> Option<()> {
    let deadline = Instant::now() + WAIT;
    if !g.can_request(time) {
        mark(Mark::DropIneligible);
        return None;
    }
    if state.xdnd_state.reader.is_none() {
        let this = state.this.clone();
        let foreground = state.common.borrow().foreground_executor.clone();
        state.xdnd_state.reader = Some(reader::Pump::new(
            &foreground,
            move |generation, result| {
                if let Some(client) = this.get_client() {
                    complete(&client, generation, result);
                }
            },
        )?);
    }
    let generation = state.xdnd_state.generation.checked_add(1)?;
    let ready = Arc::new(AtomicBool::new(false));
    let job = reader::Job {
        display: CString::new(
            state
                .graphical_environment
                .x11_display
                .as_deref()?
                .to_str()?,
        )
        .ok()?,
        gesture: g,
        selection: state.atoms.XdndSelection,
        property: state.atoms.XDND_DATA,
        kind: if g.mime == state.atoms.TextUriList {
            OfferType::UriList
        } else {
            OfferType::Text
        },
        time,
        generation,
        deadline,
        ready: ready.clone(),
    };
    state.xdnd_state.generation = generation;
    state.xdnd_state.pending = Some(ready.clone());
    let this = state.this.clone();
    state.xdnd_state.timer = Some(
        state
            .loop_handle
            .insert_source(
                calloop::timer::Timer::from_deadline(deadline),
                move |_, (), _| {
                    if let Some(client) = this.get_client() {
                        let mut s = client.0.borrow_mut();
                        if s.xdnd_state.generation == generation && s.xdnd_state.pending.is_some() {
                            s.xdnd_state.timer = None;
                            // Completed input keeps its original read time. A delayed UI
                            // does not turn a timely receipt into an expired selection.
                            if !ready.load(Ordering::Acquire) {
                                mark(Mark::TimerExpired);
                                cancel(&mut s);
                            }
                        }
                    }
                    calloop::timer::TimeoutAction::Drop
                },
            )
            .ok()?,
    );
    mark(Mark::RequestArmed);
    state
        .xdnd_state
        .reader
        .as_ref()?
        .replace(Some(job))
        .then_some(())
}

pub(super) fn message(client: &X11Client, event: &ClientMessageEvent) -> bool {
    let mut s = client.0.borrow_mut();
    let ty = event.type_;
    if ![
        s.atoms.XdndEnter,
        s.atoms.XdndLeave,
        s.atoms.XdndPosition,
        s.atoms.XdndDrop,
    ]
    .contains(&ty)
    {
        return false;
    }
    let [source, flags, arg2, time, action] = event.data.as_data32();
    if event.format != 32 || source == 0 || source == event.window {
        return true;
    }
    if ty == s.atoms.XdndEnter {
        cancel(&mut s);
        mark(Mark::Enter);
        let version = (flags >> 24) as u8;
        let mime = if (3..=5).contains(&version) {
            offered(&s, source, flags & 1 != 0, &[arg2, time, action])
        } else {
            0
        };
        s.xdnd_state.gesture = Some(Gesture::new(source, event.window, version, mime));
        return true;
    }
    let Some(g) = s
        .xdnd_state
        .gesture
        .filter(|g| g.matches(source, event.window))
    else {
        return true;
    };
    if ty == s.atoms.XdndLeave {
        mark(Mark::Leave);
        cancel(&mut s);
    } else if ty == s.atoms.XdndPosition && s.xdnd_state.pending.is_none() {
        let (x, y) = machine::root_position(arg2);
        let root = s.xcb_connection.setup().roots[s.x_root_index].root;
        let pos = s
            .xcb_connection
            .translate_coordinates(root, g.target, x, y)
            .ok()
            .and_then(|c| c.reply().ok())
            .filter(|r| r.same_screen)
            .map(|r| {
                (
                    f32::from(r.dst_x) / s.scale_factor,
                    f32::from(r.dst_y) / s.scale_factor,
                )
            });
        let copy = action == s.atoms.XdndActionCopy;
        let willing = s
            .xdnd_state
            .gesture
            .as_mut()
            .unwrap()
            .position(pos, time, copy);
        mark(if willing {
            Mark::PositionAccepted
        } else {
            Mark::PositionRejected
        });
        send(
            &s,
            source,
            s.atoms.XdndStatus,
            [
                g.target,
                2 | u32::from(willing),
                0,
                0,
                if willing { s.atoms.XdndActionCopy } else { 0 },
            ],
        );
    } else if ty == s.atoms.XdndDrop
        && s.xdnd_state.pending.is_none()
        && request(&mut s, g, arg2).is_none()
    {
        mark(Mark::RequestFailed);
        release(&mut s);
        finish(&s, g, false);
    }
    true
}

fn complete(client: &X11Client, generation: u64, parsed: Option<DropInput>) {
    // The reader is a separate X client. A round-trip on the UI connection
    // queues earlier X events there. Process earlier Enter/Leave/unmap before
    // committing, including when the same source starts a second gesture.
    let (conn, owner_at_barrier) = {
        let s = client.0.borrow();
        if s.xdnd_state.generation != generation || s.xdnd_state.pending.is_none() {
            mark(Mark::ReaderStale);
            return;
        }
        let Some(g) = s.xdnd_state.gesture else {
            return;
        };
        (s.xcb_connection.clone(), owns(&s, g.source))
    };
    let drained = client
        .process_x11_events_bounded(&conn, Some(64))
        .unwrap_or(false);
    if !drained {
        mark(Mark::UiDrainUnconfirmed);
    }
    let mut s = client.0.borrow_mut();
    if s.xdnd_state.generation != generation || s.xdnd_state.pending.is_none() {
        mark(Mark::ReaderStale);
        return;
    }
    let Some(g) = s.xdnd_state.gesture else {
        return;
    };
    let Some(parsed) = parsed.filter(|_| drained) else {
        cancel(&mut s);
        return;
    };
    if !owner_at_barrier || !owns(&s, g.source) {
        mark(Mark::OwnerUnavailableAtDelivery);
        cancel(&mut s);
        return;
    }
    release(&mut s);
    let window = s
        .windows
        .get(&g.target)
        .filter(|w| w.is_mapped)
        .map(|w| w.window.clone());
    drop(s);
    let ((x, y), _) = g
        .position
        .expect("only positioned gestures request a selection");
    let position = point(px(x), px(y));
    let valid = !matches!(&parsed, DropInput::Rejected { .. });
    mark(match &parsed {
        DropInput::Files(_) => Mark::ParsedFiles,
        DropInput::Links(_) => Mark::ParsedLinks,
        DropInput::Rejected { .. } => Mark::ParsedRejected,
    });
    let event = match parsed {
        DropInput::Files(files) => FileDropEvent::ExternalFiles {
            position,
            paths: ExternalPaths(
                files
                    .into_iter()
                    .map(|p| PathBuf::from(OsString::from_vec(p)))
                    .collect(),
            ),
        },
        DropInput::Links(rows) => FileDropEvent::ExternalLinks {
            position,
            payload: ExternalLinkDrop::Links(rows),
        },
        DropInput::Rejected { line } => FileDropEvent::ExternalLinks {
            position,
            payload: ExternalLinkDrop::Rejected { line },
        },
    };
    let consumed = if let Some(w) = window {
        w.deliver_drop(event)
    } else {
        mark(Mark::TargetNotMapped);
        false
    };
    finish(&client.0.borrow(), g, valid && consumed);
}
