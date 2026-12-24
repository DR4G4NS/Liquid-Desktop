//! One cancellable portal watcher per desktop process.
use ashpd::desktop::settings::{ReducedMotion, Settings};
use futures_util::{
    FutureExt, Stream, StreamExt,
    future::{Either, select},
};
use gpui_kit::{App, Task};
use std::{
    cell::{Cell, RefCell},
    future::{Future, poll_fn, ready},
    pin::pin,
    task::Poll,
};

pub(crate) fn install(cx: &mut App) {
    let task = cx.spawn(async move |cx| {
        let Ok(portal) = Settings::new().await else {
            return;
        };
        // Subscribe before the read. A missing signal match needn't prevent a
        // one-time read; conversely a missing initial key doesn't disable updates.
        let changes = portal.receive_reduced_motion_changed().await.ok();
        let (missing, fallback) = async_channel::bounded(1);
        let standard_read = portal.reduced_motion().map(move |result| {
            if result.is_err() {
                let _ = missing.try_send(());
            }
            result
        });
        let standard_known = Cell::new(false);
        let publish = RefCell::new(|reduced| cx.update(|app| app.set_reduce_motion(reduced)));
        let standard = follow(standard_read, changes, |reduced| {
            standard_known.set(true);
            publish.borrow_mut()(reduced);
        });

        // A GTK portal that predates the standard key publishes the equivalent
        // GNOME setting. A delayed startup read must never delay standard signals.
        let gtk = async {
            if fallback.recv().await.is_err() {
                return;
            }
            const INTERFACE: &str = "org.gnome.desktop.interface";
            const ENABLED: &str = "enable-animations";
            let updates = portal
                .receive_setting_changed_with_args::<bool>(INTERFACE, ENABLED)
                .await
                .ok()
                .map(|updates| updates.filter_map(|v| ready(v.ok().map(gtk_motion))));
            let read = portal
                .read::<bool>(INTERFACE, ENABLED)
                .map(|v| v.map(gtk_motion));
            follow(read, updates, |reduced| {
                if !standard_known.get() {
                    publish.borrow_mut()(reduced);
                }
            })
            .await;
        };
        futures_util::future::join(standard, gtk).await;
    });
    stop_on_quit(cx, task);
}

fn gtk_motion(animations_enabled: bool) -> ReducedMotion {
    if animations_enabled {
        ReducedMotion::NoPreference
    } else {
        ReducedMotion::ReducedMotion
    }
}

fn stop_on_quit(cx: &App, task: Task<()>) {
    // The quit observer owns the live task. Dropping the handle cancels its
    // pending D-Bus call/stream; there is no detached watcher or polling timer.
    let mut task = Some(task);
    cx.on_app_quit(move |_| {
        drop(task.take());
        ready(())
    })
    .detach();
}

async fn follow<S, E>(
    read: impl Future<Output = Result<ReducedMotion, E>>,
    changes: Option<S>,
    mut apply: impl FnMut(bool),
) where
    S: Stream<Item = ReducedMotion>,
{
    let mut latest = None;
    let mut publish = |value| {
        let reduced = matches!(value, ReducedMotion::ReducedMotion);
        if latest.replace(reduced) != Some(reduced) {
            apply(reduced);
        }
    };
    let Some(changes) = changes else {
        if let Ok(initial) = read.await {
            publish(initial);
        }
        return;
    };
    let mut changes = pin!(changes);
    // A queued change wins over a delayed startup reply. If the stream ends
    // without an observation, the outstanding read can still supply a value.
    match select(changes.next(), pin!(read)).await {
        Either::Left((Some(value), _)) => publish(value),
        Either::Left((None, read)) => {
            if let Ok(value) = read.await {
                publish(value);
            }
            return;
        }
        Either::Right((Ok(value), _)) => publish(value),
        Either::Right((Err(_), _)) => {}
    }
    let mut burst = 0;
    while let Some(value) = changes.next().await {
        publish(value);
        burst += 1;
        if burst == 16 {
            // Even a noisy provider must yield to input and shutdown. Keep no
            // additional queue, timer or per-notification task.
            burst = 0;
            let mut yielded = false;
            poll_fn(|cx| {
                if std::mem::replace(&mut yielded, true) {
                    Poll::Ready(())
                } else {
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
            })
            .await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ReducedMotion::{NoPreference as Off, ReducedMotion as On};
    use futures_util::{FutureExt, stream};

    #[test]
    fn initial_read_and_unavailable_subscription_are_independent() {
        let mut published = Vec::new();
        for (read, with_empty_stream) in [
            (Err(()), true),
            (Ok(On), false),
            (Err(()), false),
            (Ok(Off), true),
        ] {
            follow(
                ready(read),
                with_empty_stream.then(stream::empty),
                |value| published.push(value),
            )
            .now_or_never()
            .unwrap();
        }
        assert_eq!(published, [true, false]);
    }

    #[test]
    fn buffered_change_wins_over_old_reply_and_repeated_values_are_silent() {
        let mut published = Vec::new();
        follow(
            ready(Ok::<_, ()>(On)),
            Some(stream::iter([Off, Off, On, On])),
            |value| published.push(value),
        )
        .now_or_never()
        .unwrap();
        assert_eq!(published, [false, true]);
    }

    #[test]
    fn missing_initial_key_keeps_listening_and_stream_end_does_not_reset() {
        let mut polls = 0;
        let changes = stream::poll_fn(|_cx| {
            polls += 1;
            match polls {
                1 => Poll::Pending,
                2 => Poll::Ready(Some(On)),
                _ => Poll::Ready(None),
            }
        });
        let mut published = Vec::new();
        follow(ready(Err(())), Some(changes), |value| published.push(value))
            .now_or_never()
            .unwrap();
        assert_eq!(published, [true]);
    }

    #[test]
    fn continuously_ready_portal_yields_with_a_fixed_work_budget() {
        let mut published = 0;
        let poll = follow(
            ready(Err(())),
            Some(stream::iter([On, Off].into_iter().cycle())),
            |_| published += 1,
        )
        .now_or_never();
        assert!(poll.is_none());
        assert_eq!(
            published, 17,
            "first observation + at most 16 subsequent events per poll"
        );
    }

    #[cfg(feature = "headless-drop-tests")]
    #[test]
    fn quit_drops_an_active_subscription_and_leaves_no_detached_task() {
        use std::{cell::Cell, rc::Rc};
        struct Subscription(Rc<Cell<bool>>);
        impl Drop for Subscription {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }
        let app = gpui::TestAppContext::single();
        let stopped = Rc::new(Cell::new(false));
        let subscription = Subscription(stopped.clone());
        app.update(|cx| {
            let task = cx.spawn(async move |cx| {
                let steps = stream::iter([On]).chain(stream::pending());
                follow(ready(Err(())), Some(steps), |value| {
                    cx.update(|cx| cx.set_reduce_motion(value))
                })
                .await;
                drop(subscription);
            });
            stop_on_quit(cx, task);
        });
        app.run_until_parked();
        assert!(app.read(|cx| cx.reduce_motion()));
        assert!(!stopped.get());
        app.quit();
        app.run_until_parked();
        assert!(stopped.get());
    }

    #[cfg(feature = "headless-drop-tests")]
    #[test]
    #[ignore = "requires the private synthetic Settings portal in spikes/linux-motion-portal"]
    fn private_portal_applies_initial_and_live_preferences() {
        use std::{
            fs::OpenOptions,
            path::PathBuf,
            time::{Duration, Instant},
        };
        let directory =
            PathBuf::from(std::env::var_os("LIQUID_MOTION_FIXTURE").expect("private fixture"))
                .canonicalize()
                .unwrap();
        assert_eq!(
            std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap(),
            format!("unix:path={}", directory.join("bus").display()),
            "must not use the desktop session bus",
        );
        let app = gpui::TestAppContext::single();
        assert!(!app.read(|cx| cx.reduce_motion()));
        app.update(install);
        for (step, expected) in [true, false, true].into_iter().enumerate() {
            let deadline = Instant::now() + Duration::from_secs(12);
            while !app.read(|cx| cx.reduce_motion() == expected) {
                assert!(
                    Instant::now() < deadline,
                    "private portal did not apply step {step}"
                );
                app.run_until_parked();
                std::thread::sleep(Duration::from_millis(5));
            }
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(directory.join(format!("observed-{step}")))
                .unwrap();
        }
        app.quit();
        app.run_until_parked();
    }
}
