//! Coalesce worker completions and keep passive telemetry on its own cadence.
use async_channel::{Receiver, Sender};
use futures_util::future::{Either, select};
use liquid_protocol::client::ClientWorker;
use std::future::Future;
use std::pin::pin;

fn notify_command(sender: &Sender<()>) {
    // A full channel already covers all results visible in the worker's snapshot.
    let _ = sender.try_send(());
}

pub(super) fn spawn_worker(profile: String, sender: &Sender<()>) -> ClientWorker {
    let sender = sender.clone();
    ClientWorker::spawn_with_command_notice(profile, move || notify_command(&sender))
}

pub(super) async fn wait_for_refresh(
    timer: impl Future<Output = ()>,
    receiver: &Receiver<()>,
) -> bool {
    match select(pin!(receiver.recv()), pin!(timer)).await {
        Either::Left((notice, _)) => notice.is_ok(),
        Either::Right(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::{notify_command, wait_for_refresh};
    use futures_util::FutureExt;
    use std::future::{pending, ready};

    #[test]
    fn one_command_notice_wakes_the_view_before_its_timer_and_coalesces_pending_work() {
        let (sender, receiver) = async_channel::bounded(1);
        for _ in 0..32 {
            notify_command(&sender);
        }
        assert_eq!(
            wait_for_refresh(pending(), &receiver).now_or_never(),
            Some(true)
        );
        assert!(
            wait_for_refresh(pending(), &receiver)
                .now_or_never()
                .is_none()
        );
        assert_eq!(
            wait_for_refresh(ready(()), &receiver).now_or_never(),
            Some(true)
        );
        drop(sender);
        assert_eq!(
            wait_for_refresh(pending(), &receiver).now_or_never(),
            Some(false)
        );
    }
}
