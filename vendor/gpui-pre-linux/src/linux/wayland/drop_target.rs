//! Incoming DND only. No selection/clipboard reads. The compositor owns the
//! action negotiation; advertising COPY during hover does not finish a drop.
use super::*;
#[path = "drop_lifetime.rs"]
mod lifetime;
use crate::linux::drop_input::{DropInput, OfferType, parse};
use std::{
    ffi::OsString,
    os::{fd::AsFd, unix::ffi::OsStringExt},
};

fn mime(offered: impl Fn(&str) -> bool) -> Option<(&'static str, OfferType)> {
    if offered(FILE_LIST_MIME_TYPE) {
        return Some((FILE_LIST_MIME_TYPE, OfferType::UriList));
    }
    TEXT_MIME_TYPES
        .into_iter()
        .find(|name| offered(name))
        .map(|name| (name, OfferType::Text))
}
fn paths(items: Vec<Vec<u8>>) -> gpui::ExternalPaths {
    gpui::ExternalPaths(
        items
            .into_iter()
            .map(|bytes| PathBuf::from(OsString::from_vec(bytes)))
            .collect(),
    )
}
struct Incoming {
    object: WlDataOffer,
    window: WaylandWindowStatePtr,
    surface: ObjectId,
    position: Point<Pixels>,
    mime: &'static str,
    kind: OfferType,
    preview: Option<gpui::ExternalPaths>,
    copy: bool,
}
impl Drop for Incoming {
    fn drop(&mut self) {
        self.object.destroy();
    }
}

#[derive(Default)]
pub(super) struct DragState {
    life: lifetime::Lifetime,
    active: Option<Incoming>,
    pump: Option<drop_transfer::Pump>,
}
impl DragState {
    fn cancel(&mut self) -> Option<WaylandWindowStatePtr> {
        self.life.replace();
        if let Some(pump) = &self.pump {
            pump.replace(None);
        }
        let old = self.active.take()?;
        old.preview.as_ref().map(|_| old.window.clone())
    }
    pub(super) fn close_window(&mut self, id: &ObjectId) {
        if self
            .active
            .as_ref()
            .is_some_and(|offer| &offer.surface == id)
        {
            self.cancel();
        }
    }
    pub(super) fn set_action(&mut self, id: &ObjectId, copy: bool) {
        if let Some(active) = self
            .active
            .as_mut()
            .filter(|x| &x.object.id() == id && !self.life.reading())
        {
            active.copy = copy;
        }
    }
    pub(super) fn cancel_internal(&mut self) -> Option<WaylandWindowStatePtr> {
        if self
            .active
            .as_ref()
            .is_some_and(|offer| offer.preview.is_some())
        {
            self.cancel()
        } else {
            None
        }
    }
}
fn has_live_target(state: &WaylandClientState, generation: u64) -> bool {
    state.drag.life.current(generation)
        && state.drag.active.as_ref().is_some_and(|offer| {
            state
                .windows
                .get(&offer.surface)
                .is_some_and(|w| w.ptr_eq(&offer.window))
        })
}
fn exited(window: Option<WaylandWindowStatePtr>) {
    if let Some(window) = window {
        window.handle_input(PlatformInput::FileDrop(FileDropEvent::Exited));
    }
}

pub(super) fn event(
    this: &WaylandClientStatePtr,
    mut state: RefMut<'_, WaylandClientState>,
    event: wl_data_device::Event,
) {
    match event {
        wl_data_device::Event::Enter {
            serial,
            surface,
            x,
            y,
            id,
        } => {
            let old = state.drag.cancel();
            let generation = state.drag.life.generation;
            state.serial_tracker.update(SerialKind::DataDevice, serial);
            let position = Point::new(x.into(), y.into());
            let session = id.and_then(|object| {
                // The bounded pending-offer table may already have retired an
                // unclassified object from an out-of-order compositor. Never
                // send requests (even destroy) to a proxy already retired.
                if !object.is_alive() {
                    return None;
                }
                let advertised = state
                    .data_offers
                    .iter()
                    .position(|x| x.inner.id() == object.id())
                    .map(|i| state.data_offers.remove(i));
                let choice = advertised
                    .as_ref()
                    .and_then(|offer| mime(|name| offer.has_mime_type(name)));
                let Some(((name, kind), window)) =
                    choice.zip(state.windows.get(&surface.id()).cloned())
                else {
                    object.accept(serial, None);
                    object.destroy();
                    return None;
                };
                let advertised = advertised?;
                // Only GPUI's locally active drag on this seat can restore an
                // internal preview. Its actual URI transfer must also match at Drop.
                let preview = state
                    .external_drag
                    .as_ref()
                    .filter(|own| {
                        kind == OfferType::UriList && advertised.has_mime_type(&own.marker)
                    })
                    .and_then(|own| match parse(kind, &own.bytes) {
                        DropInput::Files(list) => Some(paths(list)),
                        _ => None,
                    });
                object.accept(serial, Some(name.to_owned()));
                object.set_actions(DndAction::Copy, DndAction::Copy);
                Some(Incoming {
                    object,
                    window,
                    surface: surface.id(),
                    position,
                    mime: name,
                    kind,
                    preview,
                    copy: advertised.copy_action,
                })
            });
            let preview = session
                .as_ref()
                .and_then(|s| s.preview.clone().map(|paths| (s.window.clone(), paths)));
            state.drag.active = session;
            drop(state);
            exited(old);
            if let Some((window, paths)) = preview
                && this
                    .0
                    .upgrade()
                    .is_some_and(|client| has_live_target(&client.borrow(), generation))
            {
                window.handle_input(PlatformInput::FileDrop(FileDropEvent::Entered {
                    position,
                    paths,
                }));
            }
        }
        wl_data_device::Event::Motion { x, y, .. } => {
            if state.drag.life.reading() {
                return;
            }
            let Some(s) = state.drag.active.as_mut() else {
                return;
            };
            let position = Point::new(x.into(), y.into());
            s.position = position;
            let preview = s.preview.as_ref().map(|_| s.window.clone());
            drop(state);
            if let Some(w) = preview {
                w.handle_input(PlatformInput::FileDrop(FileDropEvent::Pending { position }));
            }
        }
        wl_data_device::Event::Leave => {
            // Compositors can send Leave after Drop. At that point the pointer
            // is gone, but the accepted transfer still owns its FD until EOF.
            if state.drag.life.reading() {
                return;
            }
            let old = state.drag.cancel();
            drop(state);
            exited(old);
        }
        wl_data_device::Event::Drop => {
            let generation = state.drag.life.generation;
            if state.drag.active.is_none() || !state.drag.life.begin_drop() {
                return;
            }
            let s = state.drag.active.as_ref().unwrap();
            if !s.copy {
                let old = state.drag.cancel();
                drop(state);
                exited(old);
                return;
            }
            let deadline = Instant::now() + PIPE_READ_TIMEOUT;
            let fd = drop_transfer::new_pipe().ok().and_then(|(read, write)| {
                s.object.receive(s.mime.to_owned(), write.as_fd());
                // calloop normally flushes before sleeping. Let the source see
                // receive now, before an expensive draw in this same dispatch.
                // Do not roundtrip or wait for capacity: the normal event
                // source retries WouldBlock, under the same original deadline.
                let backend = s.object.backend().upgrade()?;
                match backend.flush() {
                    Ok(()) => Some(read),
                    Err(wayland_client::backend::WaylandError::Io(e))
                        if e.kind() == std::io::ErrorKind::WouldBlock =>
                    {
                        Some(read)
                    }
                    Err(_) => None,
                }
            });
            let (foreground, background) = {
                let common = state.common.borrow();
                (
                    common.foreground_executor.clone(),
                    common.background_executor.clone(),
                )
            };
            let this = this.clone();
            let pump = state.drag.pump.get_or_insert_with(|| {
                drop_transfer::Pump::new(&background, &foreground, move |generation, result| {
                    complete(&this, generation, result)
                })
            });
            pump.replace(Some(drop_transfer::Job {
                generation,
                fd,
                deadline,
            }));
        }
        _ => {}
    }
}
fn route(
    preview: Option<&gpui::ExternalPaths>,
    position: Point<Pixels>,
    input: Result<DropInput, ()>,
) -> (FileDropEvent, bool, bool) {
    let Ok(input) = input else {
        return if preview.is_some() {
            (FileDropEvent::Exited, false, true)
        } else {
            (
                FileDropEvent::ExternalLinks {
                    position,
                    payload: gpui::ExternalLinkDrop::ReadFailed,
                },
                false,
                false,
            )
        };
    };
    match (preview, input) {
        (Some(expected), DropInput::Files(files)) => {
            if *expected == paths(files) {
                (FileDropEvent::Submit { position }, true, true)
            } else {
                (FileDropEvent::Exited, false, true)
            }
        }
        (Some(_), _) => (FileDropEvent::Exited, false, true),
        (None, DropInput::Files(files)) => (
            FileDropEvent::ExternalFiles {
                position,
                paths: paths(files),
            },
            true,
            false,
        ),
        (None, DropInput::Links(links)) => (
            FileDropEvent::ExternalLinks {
                position,
                payload: gpui::ExternalLinkDrop::Links(links),
            },
            true,
            false,
        ),
        (None, DropInput::Rejected { line }) => (
            FileDropEvent::ExternalLinks {
                position,
                payload: gpui::ExternalLinkDrop::Rejected { line },
            },
            false,
            false,
        ),
    }
}
fn complete(this: &WaylandClientStatePtr, generation: u64, result: drop_transfer::ReadResult) {
    let Some(client) = this.0.upgrade() else {
        return;
    };
    let state = client.borrow();
    if !has_live_target(&state, generation) {
        return;
    }
    let s = state.drag.active.as_ref().unwrap();
    if !state.drag.life.reading() || !s.copy {
        return;
    }
    let position = s.position;
    let window = s.window.clone();
    let input = result.map(|bytes| parse(s.kind, &bytes));
    let (event, valid, internal) = route(s.preview.as_ref(), position, input);
    drop(state);
    let receipt = window.dispatch_input(PlatformInput::FileDrop(event));
    let mut state = client.borrow_mut();
    // Dispatch can synchronously destroy/replace the window or start another gesture.
    if !has_live_target(&state, generation) {
        return;
    }
    let s = state.drag.active.take().unwrap();
    // Internal file drags keep upstream's Enter/Pending/Submit contract; only
    // external targets return the explicit incorporation receipt.
    let accepted = if internal {
        // The ordinary on_drop listener calls stop_propagation on a match.
        valid && receipt.is_some_and(|r| !r.propagate)
    } else {
        lifetime::acknowledge(valid, receipt.map(|r| (r.propagate, r.default_prevented)))
    };
    if accepted {
        s.object.finish();
    }
    // Drop destroys the offer, without finish on rejection or absence of a target.
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn priority_is_fixed_before_reading_and_never_uses_html() {
        assert_eq!(
            mime(|m| ["text/plain", "text/uri-list"].contains(&m)),
            Some((FILE_LIST_MIME_TYPE, OfferType::UriList))
        );
        assert_eq!(mime(|m| m == "text/html"), None);
        assert_eq!(
            mime(|m| m == "text/plain"),
            Some(("text/plain", OfferType::Text))
        );
    }
    #[test]
    fn external_uri_paths_do_not_submit_or_displace_the_internal_drag() {
        let p = Point::default();
        let list = vec![b"/fixture".to_vec()];
        assert!(matches!(
            route(None, p, Ok(DropInput::Files(list.clone()))),
            (FileDropEvent::ExternalFiles { .. }, true, false)
        ));
        assert!(matches!(
            route(None, p, Ok(DropInput::Rejected { line: Some(2) })),
            (
                FileDropEvent::ExternalLinks {
                    payload: gpui::ExternalLinkDrop::Rejected { line: Some(2) },
                    ..
                },
                false,
                false
            )
        ));
        let preview = paths(list.clone());
        assert!(matches!(
            route(None, p, Err(())),
            (
                FileDropEvent::ExternalLinks {
                    payload: gpui::ExternalLinkDrop::ReadFailed,
                    ..
                },
                false,
                false
            )
        ));
        assert!(matches!(
            route(Some(&preview), p, Err(())),
            (FileDropEvent::Exited, false, true)
        ));
        assert!(matches!(
            route(Some(&preview), p, Ok(DropInput::Files(list))),
            (FileDropEvent::Submit { .. }, true, true)
        ));
        assert!(matches!(
            route(
                Some(&preview),
                p,
                Ok(DropInput::Files(vec![b"/other".to_vec()]))
            ),
            (FileDropEvent::Exited, false, true)
        ));
        assert!(matches!(
            route(
                Some(&preview),
                p,
                Ok(DropInput::Links(vec!["https://example.invalid/".into()]))
            ),
            (FileDropEvent::Exited, false, true)
        ));
    }
}
