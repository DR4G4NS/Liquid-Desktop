//! A private X connection receives only this requestor's events, independently
//! of GPUI's render loop. Closing it destroys the requestor on every path.
use super::{
    Mark,
    machine::{Gesture, Request},
    mark,
};
use crate::linux::drop_input::{self, DropInput, MAX_BYTES, OfferType};
use smol::{Async, Timer, channel, future};
use std::{
    ffi::CString,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use x11rb::{
    connection::Connection,
    protocol::{
        Event,
        xproto::{self, AtomEnum, ConnectionExt as _},
    },
    xcb_ffi::XCBConnection,
};

pub(super) struct Job {
    pub display: CString,
    pub gesture: Gesture,
    pub selection: u32,
    pub property: u32,
    pub kind: OfferType,
    pub time: u32,
    pub deadline: Instant,
    pub generation: u64,
    pub ready: Arc<AtomicBool>,
}

fn owns(conn: &XCBConnection, selection: u32, source: u32) -> bool {
    conn.get_selection_owner(selection)
        .ok()
        .and_then(|c| c.reply().ok())
        .is_some_and(|r| r.owner == source && source != 0)
}

fn property(conn: &XCBConnection, job: &Job, request: Request, atom: u32) -> DropInput {
    let reject = |reason| {
        mark(reason);
        DropInput::Rejected { line: None }
    };
    if atom == 0 {
        return reject(Mark::PropertyAbsent);
    }
    let Some(reply) = conn
        .get_property(
            false,
            request.window,
            job.property,
            AtomEnum::ANY,
            0,
            MAX_BYTES.div_ceil(4) as u32,
        )
        .ok()
        .and_then(|c| c.reply().ok())
    else {
        return reject(Mark::PropertyReadFailed);
    };
    if !super::machine::property_complete(
        reply.format,
        reply.type_,
        job.gesture.mime,
        reply.bytes_after,
        reply.value.len(),
        MAX_BYTES,
    ) {
        return reject(if reply.format != 8 {
            Mark::PropertyFormatMismatch
        } else if reply.type_ != job.gesture.mime {
            Mark::PropertyTypeMismatch
        } else if reply.bytes_after != 0 {
            Mark::PropertyTruncated
        } else {
            Mark::PropertyOverBudget
        });
    }
    mark(Mark::PropertyComplete);
    drop_input::parse(job.kind, &reply.value)
}

async fn collect(job: &Job) -> Option<DropInput> {
    if Instant::now() >= job.deadline {
        mark(Mark::DeadlineBeforeRead);
        return None;
    }
    let (conn, screen) = XCBConnection::connect(Some(&job.display)).ok()?;
    let root = conn.setup().roots.get(screen)?.root;
    let window = conn.generate_id().ok()?;
    conn.create_window(
        0,
        window,
        root,
        0,
        0,
        1,
        1,
        0,
        xproto::WindowClass::INPUT_ONLY,
        0,
        &Default::default(),
    )
    .ok()?
    .check()
    .ok()?;
    if !owns(&conn, job.selection, job.gesture.source) {
        mark(Mark::DropOwnerUnavailable);
        return None;
    }
    if Instant::now() >= job.deadline {
        mark(Mark::DeadlineBeforeRead);
        return None;
    }
    let request = Request {
        window,
        time: job.time,
        deadline: job.deadline,
    };
    let mut gesture = job.gesture;
    gesture.request = Some(request);
    conn.convert_selection(window, job.selection, gesture.mime, job.property, job.time)
        .ok()?
        .check()
        .ok()?;
    conn.flush().ok()?;
    mark(Mark::ConversionSent);
    // libxcb owns its fd flags. Register readiness without changing them.
    let socket = Async::new_nonblocking(conn).ok()?;
    let conn = socket.get_ref();
    let mut unrelated = 0;
    let mut spurious = false;
    loop {
        if Instant::now() >= request.deadline {
            mark(Mark::DeadlineBeforeRead);
            return None;
        }
        let Some(event) = conn.poll_for_event().ok()? else {
            // Readiness can persist with partial data. Never busy-poll a
            // readable descriptor that libxcb cannot turn into an event.
            if spurious {
                Timer::after(Duration::from_millis(8)).await;
            }
            socket.readable().await.ok()?;
            spurious = true;
            continue;
        };
        spurious = false;
        if let Event::SelectionNotify(e) = event {
            if gesture.notified(
                job.selection,
                job.property,
                [e.requestor, e.time, e.target, e.selection, e.property],
            ) {
                mark(Mark::NotifyMatched);
                if !owns(conn, job.selection, gesture.source) {
                    mark(Mark::OwnerUnavailableBeforeRead);
                    return None;
                }
                let parsed = property(conn, job, request, e.property);
                if !owns(conn, job.selection, gesture.source) {
                    mark(Mark::OwnerUnavailableAfterRead);
                    return None;
                }
                if Instant::now() >= request.deadline {
                    mark(Mark::DeadlineAfterRead);
                    return None;
                }
                return Some(parsed);
            }
            mark(if e.requestor != window {
                Mark::NotifyWrongRequestor
            } else if e.time != job.time {
                Mark::NotifyWrongTime
            } else if e.target != gesture.mime {
                Mark::NotifyWrongMime
            } else if e.selection != job.selection {
                Mark::NotifyWrongSelection
            } else {
                Mark::NotifyWrongProperty
            });
        }
        unrelated += 1;
        if unrelated >= 64 {
            mark(Mark::ReaderEventLimit);
            return None;
        }
    }
}

type ResultRow = (u64, Option<DropInput>);
enum Step {
    Change(Result<Option<Job>, channel::RecvError>),
    Done(Option<DropInput>),
}
async fn read_loop(inbox: channel::Receiver<Option<Job>>, out: channel::Sender<ResultRow>) {
    let mut command = inbox.recv().await;
    while let Ok(job) = command {
        if inbox.is_closed() {
            return;
        }
        let Some(job) = job else {
            command = inbox.recv().await;
            continue;
        };
        command = match future::or(async { Step::Change(inbox.recv().await) }, async {
            Step::Done(
                future::or(
                    async {
                        Timer::at(job.deadline).await;
                        mark(Mark::TimerExpired);
                        None
                    },
                    collect(&job),
                )
                .await,
            )
        })
        .await
        {
            Step::Change(next) => next,
            Step::Done(result) => {
                job.ready.store(true, Ordering::Release);
                mark(Mark::ReaderComplete);
                if out.force_send((job.generation, result)).is_err() {
                    return;
                }
                inbox.recv().await
            }
        }
    }
}

/// X connect/check/reply are synchronous libxcb calls and never run on the UI
/// or on a shared executor. Even an unresponsive display occupies at most
/// this one reader and one queued replacement for the entire client.
pub(super) struct Pump {
    tx: channel::Sender<Option<Job>>,
    _delivery: gpui::Task<()>,
}
// A stalled X server may block inside xcb_connect or a checked round-trip.
// Never start another thread for repeated drops or reconnects in that case.
static READER_RUNNING: AtomicBool = AtomicBool::new(false);
struct ReaderSlot;
impl Drop for ReaderSlot {
    fn drop(&mut self) {
        READER_RUNNING.store(false, Ordering::Release);
    }
}
impl Pump {
    pub fn new(
        foreground: &gpui::ForegroundExecutor,
        mut done: impl FnMut(u64, Option<DropInput>) + 'static,
    ) -> Option<Self> {
        READER_RUNNING
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()?;
        let slot = ReaderSlot;
        let (tx, inbox) = channel::bounded(1);
        let (out, results) = channel::bounded(1);
        std::thread::Builder::new()
            .name("x11-drop-reader".into())
            .spawn(move || {
                let _slot = slot;
                smol::block_on(read_loop(inbox, out));
            })
            .ok()?;
        let delivery = foreground.spawn(async move {
            while let Ok((generation, result)) = results.recv().await {
                done(generation, result);
            }
        });
        Some(Self {
            tx,
            _delivery: delivery,
        })
    }
    pub fn replace(&self, command: Option<Job>) -> bool {
        self.tx.force_send(command).is_ok()
    }
}
impl Drop for Pump {
    fn drop(&mut self) {
        // Wake a waiting reader immediately. The connection/requestor and any
        // pending payload are dropped on the reader; never join on the UI.
        self.tx.close();
    }
}
