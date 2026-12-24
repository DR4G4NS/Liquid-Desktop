//! One cancellable reader per seat/client. The producer keeps only the latest
//! command, so arbitrarily many Enter/Leave/Drop events cannot spawn tasks.
pub(super) use super::drop_io::ReadResult;
use super::drop_io::{read, write};
use crate::linux::drop_input::MAX_BYTES;
use gpui::{BackgroundExecutor, ForegroundExecutor, Task};
use smol::{channel, future};
use std::{io::PipeReader, os::fd::OwnedFd, time::Instant};

pub(super) struct Job {
    pub generation: u64,
    pub deadline: Instant,
    /// None records a failed pipe setup and takes the usual rejection path.
    pub fd: Option<PipeReader>,
}
enum Step {
    Change(Result<Option<Job>, channel::RecvError>),
    Done(ReadResult),
}

type Completion = (u64, ReadResult);

/// Pipe I/O and its absolute deadline run even while the compositor thread
/// is busy. No Wayland object, window or UI callback crosses this boundary.
async fn read_loop(rx: channel::Receiver<Option<Job>>, outgoing: channel::Sender<Completion>) {
    let mut command = rx.recv().await;
    while let Ok(job) = command {
        let Some(job) = job else {
            command = rx.recv().await;
            continue;
        };
        let generation = job.generation;
        command = match future::or(async { Step::Change(rx.recv().await) }, async {
            Step::Done(read(job.fd, job.deadline).await)
        })
        .await
        {
            Step::Change(next) => next,
            Step::Done(result) => {
                // A stalled UI cannot queue an unbounded number of results or
                // stop the reader from processing a replacement/cancellation.
                // An earlier result belongs to a superseded generation.
                if outgoing.force_send((generation, result)).is_err() {
                    return;
                }
                rx.recv().await
            }
        };
    }
}

pub(super) struct Pump {
    tx: channel::Sender<Option<Job>>,
    _reader: Task<()>,
    _delivery: Task<()>,
}
impl Pump {
    pub fn new(
        background: &BackgroundExecutor,
        foreground: &ForegroundExecutor,
        mut complete: impl FnMut(u64, ReadResult) + 'static,
    ) -> Self {
        let (tx, inbox) = channel::bounded::<Option<Job>>(1);
        let (outgoing, results) = channel::bounded(1);
        let reader = background.spawn(read_loop(inbox, outgoing));
        let delivery = foreground.spawn(async move {
            while let Ok((generation, result)) = results.recv().await {
                // The window, active offer, generation and receipt are checked
                // by complete() here, not by the background reader.
                complete(generation, result);
            }
        });
        Self {
            tx,
            _reader: reader,
            _delivery: delivery,
        }
    }
    pub fn replace(&self, job: Option<Job>) {
        // Drop the superseded queued FD, atomically with its replacement.
        let _ = self.tx.force_send(job);
    }
}
pub(super) use std::io::pipe as new_pipe;

/// A GPUI-originated drag can loop back to the same event loop. A blocking
/// write here can deadlock the receiver even after a writable notification.
#[derive(Default)]
pub(super) struct Writer {
    task: Option<gpui::Task<()>>,
    busy: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Writer {
    pub fn send(
        &mut self,
        executor: &ForegroundExecutor,
        fd: OwnedFd,
        bytes: &[u8],
        deadline: Instant,
    ) {
        if bytes.len() > MAX_BYTES || self.busy.replace(true) {
            return;
        }
        let busy = self.busy.clone();
        let bytes = bytes.to_owned();
        self.task = Some(executor.spawn(async move {
            let _ = write(fd, &bytes, deadline).await;
            busy.set(false);
        }));
    }
}

#[cfg(test)]
mod pump_tests {
    use super::*;
    use crate::linux::{LinuxDispatcher, PriorityQueueCalloopReceiver};
    use std::{cell::RefCell, io::Write, rc::Rc, sync::Arc, thread, time::Duration};

    #[test]
    fn foreground_can_stay_parked_past_deadline_without_losing_completed_eof() {
        let (sender, main_queue) = PriorityQueueCalloopReceiver::new();
        let dispatcher = Arc::new(LinuxDispatcher::new(sender));
        let background = BackgroundExecutor::new(dispatcher.clone());
        let foreground = ForegroundExecutor::new(dispatcher);
        let mut event_loop = calloop::EventLoop::<()>::try_new().unwrap();
        event_loop
            .handle()
            .insert_source(main_queue, |event, _, _| {
                if let calloop::channel::Event::Msg(runnable) = event {
                    runnable.run();
                }
            })
            .unwrap();
        let delivered = Rc::new(RefCell::new(Vec::new()));
        let sink = delivered.clone();
        let main_thread = thread::current().id();
        let pump = Pump::new(&background, &foreground, move |generation, result| {
            assert_eq!(thread::current().id(), main_thread);
            sink.borrow_mut().push((generation, result));
        });
        let (fd, mut writer) = new_pipe().unwrap();
        writer.write_all(b"ready before the UI ticks").unwrap();
        drop(writer);
        let deadline = Instant::now() + Duration::from_secs(2);
        pump.replace(Some(Job {
            generation: 17,
            deadline,
            fd: Some(fd),
        }));
        // Intentionally do not dispatch any foreground runnable until after
        // the *original* I/O deadline. The old foreground reader would fail.
        thread::sleep(
            deadline.saturating_duration_since(Instant::now()) + Duration::from_millis(10),
        );
        assert!(delivered.borrow().is_empty());
        let end = Instant::now() + Duration::from_secs(3);
        while delivered.borrow().is_empty() && Instant::now() < end {
            event_loop
                .dispatch(Duration::from_millis(50), &mut ())
                .unwrap();
        }
        assert_eq!(
            *delivered.borrow(),
            [(17, Ok(b"ready before the UI ticks".to_vec()))]
        );
    }

    #[test]
    fn replacing_an_active_pipe_does_not_wait_for_old_eof_or_a_ui_consumer() {
        let (tx, inbox) = channel::bounded(1);
        let (outgoing, results) = channel::bounded(1);
        let latest = inbox.clone();
        let (old, mut stalled_writer) = new_pipe().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        tx.force_send(Some(Job {
            generation: 1,
            deadline,
            fd: Some(old),
        }))
        .unwrap();
        let worker = thread::spawn(move || smol::block_on(read_loop(inbox, outgoing)));
        while !latest.is_empty() && Instant::now() < deadline {
            thread::yield_now();
        }
        assert!(latest.is_empty());
        for generation in [2, 3] {
            let (fd, mut writer) = new_pipe().unwrap();
            writer.write_all(&[generation as u8]).unwrap();
            drop(writer);
            tx.force_send(Some(Job {
                generation,
                deadline,
                fd: Some(fd),
            }))
            .unwrap();
            while (results.is_empty() || !latest.is_empty()) && Instant::now() < deadline {
                thread::yield_now();
            }
            assert!(!results.is_empty());
        }
        // Generation 3 was taken, but it may still be reading. Closing tx
        // here would correctly cancel it. Instead observe until its receipt.
        let mut received = None;
        while Instant::now() < deadline {
            if let Ok(item) = results.try_recv() {
                assert!(item.0 > 1);
                if item.0 == 3 {
                    received = Some(item);
                    break;
                }
            }
            thread::yield_now();
        }
        assert_eq!(received, Some((3, Ok(vec![3]))));
        assert_eq!(
            stalled_writer.write(b"old").unwrap_err().kind(),
            std::io::ErrorKind::BrokenPipe
        );
        drop(tx);
        worker.join().unwrap();
        assert!(results.try_recv().is_err());
    }
}
