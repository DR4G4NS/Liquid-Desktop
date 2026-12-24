//! Shared active-job admission for native HTTP and media, including resized limits.
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

#[derive(Clone)]
pub(super) struct JobAdmission(watch::Sender<State>);
#[derive(Clone, Copy)]
struct State {
    limit: usize,
    active: usize,
    exclusive: bool,
    waiting_exclusive: usize,
}
pub(crate) struct JobPermit(JobAdmission, bool);
struct ExclusiveWaiter(JobAdmission);
impl Drop for ExclusiveWaiter {
    fn drop(&mut self) {
        self.0.0.send_modify(|s| s.waiting_exclusive -= 1);
    }
}

impl JobAdmission {
    pub(super) fn new(limit: usize) -> Self {
        Self(
            watch::channel(State {
                limit,
                active: 0,
                exclusive: false,
                waiting_exclusive: 0,
            })
            .0,
        )
    }
    pub(super) fn resize(&self, limit: usize) {
        self.0.send_if_modified(|state| {
            let changed = state.limit != limit;
            state.limit = limit;
            changed
        });
    }
    pub(super) async fn acquire(&self, cancel: &CancellationToken) -> Option<JobPermit> {
        self.acquire_mode(cancel, false).await
    }
    pub(super) async fn acquire_mode(
        &self,
        cancel: &CancellationToken,
        exclusive: bool,
    ) -> Option<JobPermit> {
        let _waiting = exclusive.then(|| {
            self.0.send_modify(|s| s.waiting_exclusive += 1);
            ExclusiveWaiter(self.clone())
        });
        let mut changes = self.0.subscribe();
        loop {
            if cancel.is_cancelled() {
                return None;
            }
            if self.0.send_if_modified(|state| {
                if state.active >= state.limit
                    || state.exclusive
                    || (exclusive && state.active > 0)
                    || (!exclusive && state.waiting_exclusive > 0)
                {
                    return false;
                }
                state.active += 1;
                state.exclusive = exclusive;
                true
            }) {
                return Some(JobPermit(self.clone(), exclusive));
            }
            tokio::select! {
                _ = cancel.cancelled() => return None,
                changed = changes.changed() => { changed.ok()?; }
            }
        }
    }
}
impl Drop for JobPermit {
    fn drop(&mut self) {
        self.0.0.send_modify(|s| {
            s.active -= 1;
            if self.1 {
                s.exclusive = false;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::FutureExt;
    #[tokio::test]
    async fn shrinking_preserves_owners_and_cancelled_waiters_take_no_slots() {
        let gate = JobAdmission::new(2);
        let token = CancellationToken::new();
        let a = gate.acquire(&token).await.unwrap();
        let b = gate.acquire(&token).await.unwrap();
        gate.resize(1);
        drop(a);
        assert!(gate.acquire(&token).now_or_never().is_none());
        let stop = CancellationToken::new();
        stop.cancel();
        assert!(gate.acquire(&stop).await.is_none());
        drop(b);
        assert!(gate.acquire(&token).now_or_never().unwrap().is_some());
    }
}

#[cfg(test)]
mod exclusive_tests {
    use super::*;
    use futures_util::FutureExt;
    #[tokio::test]
    async fn capped_external_job_drains_normal_owners_and_reserves_the_next_turn() {
        let gate = JobAdmission::new(3);
        let cancel = CancellationToken::new();
        let existing = gate.acquire(&cancel).await.unwrap();
        let acquire = gate.acquire_mode(&cancel, true);
        tokio::pin!(acquire);
        assert!(acquire.as_mut().now_or_never().is_none());
        assert!(gate.acquire(&cancel).now_or_never().is_none());
        drop(existing);
        let exclusive = acquire.await.unwrap();
        assert!(gate.acquire(&cancel).now_or_never().is_none());
        drop(exclusive);
        assert!(gate.acquire(&cancel).now_or_never().unwrap().is_some());
    }
}
