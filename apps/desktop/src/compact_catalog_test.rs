use super::super::{Downloads, Language, bind_keys};
use super::{JobState, acknowledge_page, download_page, paused_job};
use gpui::{
    AnyWindowHandle, AppContext, Focusable, KeyDownEvent, KeyUpEvent, Keystroke, PlatformInput,
    TestAppContext, WindowBounds, WindowOptions, accesskit::Role, px, size,
};

fn paint(test: &mut TestAppContext, window: AnyWindowHandle) {
    test.update_window(window, |_, w, cx| {
        w.draw(cx).clear(cx);
        w.simulate_next_frame(cx);
    })
    .unwrap();
    test.run_until_parked();
}

fn activate_previous_button(test: &mut TestAppContext, handle: AnyWindowHandle, label: &str) {
    test.simulate_keystrokes(handle, "shift-tab");
    paint(test, handle);
    let tree = test
        .take_accessibility_update(handle)
        .expect("button focus painted");
    let focused = tree
        .nodes
        .iter()
        .find(|(id, _)| *id == tree.focus)
        .map(|(_, node)| node);
    assert!(
        focused.is_some_and(|n| n.role() == Role::Button && n.label() == Some(label)),
        "expected focused button {label}; actual {:?}",
        focused.map(|n| (n.role(), n.label()))
    );
    // simulate_keystrokes sends only KeyDown. Kit activates a focused Button
    // on release, so exercise the actual press and release dispatch.
    let key = Keystroke::parse("enter").unwrap();
    test.update_window(handle, |_, w, cx| {
        w.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: key.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: key }), cx);
    })
    .unwrap();
    paint(test, handle);
}

#[test]
fn saved_collection_file_shows_name_and_localized_state_in_both_clients() {
    use liquid_protocol::{Reply, providers::ProviderReply};
    let mut job = paused_job();
    job.state = JobState::Held;
    let direct = Reply::Job(job.clone());
    let provider = Reply::Provider(ProviderReply::Job { job: Box::new(job.clone()) });
    for lang in Language::ALL {
        let expected = format!("{} · {}", liquid_i18n::display_value(&job.name), liquid_i18n::job_state(lang, &job.state));
        for reply in [&direct, &provider] {
            let lines = liquid_i18n::tool_reply_lines(reply, lang).unwrap();
            assert_eq!(lines.as_slice(), std::slice::from_ref(&expected));
            assert!(!lines[0].contains(&job.id.to_string()));
        }
    }
}

#[test]
fn collapsed_catalog_paints_a_whole_row_and_keyboard_restores_the_draft() {
    liquid_i18n::initialize().unwrap();
    let mut test = TestAppContext::single();
    let (handle, downloads) = test
        .update(|cx| {
            gpui_kit::init(cx);
            crate::theme::install(cx);
            bind_keys(cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::centered(size(px(800.), px(550.)), cx)),
                    ..Default::default()
                },
                cx,
                |w, cx| {
                    cx.new(|cx| Downloads::new("invalid/layout-test".into(), Language::En, w, cx))
                },
            )
        })
        .unwrap();
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.read(|cx| assert!(!downloads.read(cx).compact_form_open));
    test.simulate_keystrokes(handle, "ctrl-n");
    paint(&mut test, handle);
    test.read(|cx| assert!(downloads.read(cx).compact_form_open));
    // No daemon or Add. Supply a one-row response through the same matching
    // catalog request used by the client; the keyboard and viewport are real.
    let id = test
        .update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                let mut job = paused_job();
                job.state = JobState::Completed;
                let id = job.id;
                d.catalog = Default::default();
                let read = d.catalog.initial_request(0).unwrap();
                d.view.connected = true;
                d.view.error = None;
                d.view.snapshot_error = None;
                acknowledge_page(
                    &mut d.catalog,
                    &mut d.view,
                    &read,
                    1,
                    download_page(vec![job]),
                );
                assert_eq!(d.catalog.page().unwrap().total, 1);
                d.url
                    .update(cx, |field, cx| field.set_value("keep draft", w, cx));
                d.url.read(cx).focus_handle(cx).focus(w, cx);
                cx.notify();
                id
            })
        })
        .unwrap();
    paint(&mut test, handle);
    // The new list control precedes URL in tab order. The reverse path from
    // the focused list reaches the collapsed form's sole "New download" button.
    activate_previous_button(&mut test, handle, "Show downloads");
    test.update_window(handle, |_, w, cx| {
        let d = downloads.read(cx);
        let layout = d.scroll.0.borrow().last_item_size;
        eprintln!(
            "collapsed={} list_focused={} catalog={:?} viewport={layout:?}",
            !d.compact_form_open,
            d.list_focus.is_focused(w),
            d.catalog.page().map(|p| p.entries.len())
        );
        assert!(!d.compact_form_open && d.list_focus.is_focused(w));
    })
    .unwrap();
    let tree = test
        .take_accessibility_update(handle)
        .expect("painted compact catalog");
    let row = tree
        .nodes
        .iter()
        .find(|(_, node)| {
            node.role() == Role::ListBoxOption
                && node.label().is_some_and(|label| {
                    label.contains("fixture.bin") && label.contains("Completed")
                })
        })
        .and_then(|(_, node)| node.bounds())
        .expect("completed row paints");
    test.update_window(handle, |_, w, cx| {
        let d = downloads.read(cx);
        assert!(!d.compact_form_open && d.list_focus.is_focused(w));
        let layout = d
            .scroll
            .0
            .borrow()
            .last_item_size
            .expect("laid out virtual list");
        let scale = f64::from(w.scale_factor());
        eprintln!(
            "row={row:?} virtual viewport={:?} scale={scale}",
            layout.item
        );
        assert!(
            layout.item.height >= px(76.),
            "virtual viewport must fit a whole row"
        );
        assert!(
            (row.height() / scale - 76.).abs() <= 1.0,
            "full row: {row:?}"
        );
    })
    .unwrap();
    // Changing the preference preserves the current virtual page and focus.
    test.update_window(handle, |_, _, cx| {
        downloads.update(cx, |d, cx| {
            d.view.snapshot.appearance.compact = true;
            cx.notify();
        });
    })
    .unwrap();
    paint(&mut test, handle);
    let tree = test
        .take_accessibility_update(handle)
        .expect("compact preference painted");
    let row = tree
        .nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::ListBoxOption
                && n.label()
                    .is_some_and(|text| text.contains("fixture.bin") && text.contains("Completed"))
        })
        .and_then(|(_, n)| n.bounds())
        .expect("same accessible row");
    test.update_window(handle, |_, w, cx| {
        assert!(downloads.read(cx).list_focus.is_focused(w));
        assert!(
            (row.height() / f64::from(w.scale_factor()) - 56.).abs() <= 1.,
            "{row:?}"
        );
    })
    .unwrap();
    test.simulate_keystrokes(handle, "down");
    test.update_window(handle, |_, _, cx| {
        assert_eq!(downloads.read(cx).selected, Some(id))
    })
    .unwrap();
    activate_previous_button(&mut test, handle, "New download");
    let assert_draft = |test: &mut TestAppContext| {
        test.update_window(handle, |_, w, cx| {
            let d = downloads.read(cx);
            assert!(d.compact_form_open && d.url.read(cx).focus_handle(cx).is_focused(w));
            assert_eq!(d.url.read(cx).value().as_ref(), "keep draft");
        })
        .unwrap();
    };
    assert_draft(&mut test);
    // Shortcut from the catalog is an independent path to the very same draft.
    activate_previous_button(&mut test, handle, "Show downloads");
    test.simulate_keystrokes(handle, "ctrl-n");
    paint(&mut test, handle);
    assert_draft(&mut test);
}

#[test]
fn paused_ack_keeps_full_virtual_row_and_actions_visible_at_800_by_550() {
    use super::super::{ControlKind, display_locale, dtext};
    use super::{
        Command, ControlObservation, ControlOutcome, ControlPhase, PendingControl, Reply,
        control_status_message,
    };
    use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, point};

    liquid_i18n::initialize().unwrap();
    for lang in [Language::En, Language::Es] {
        let mut test = TestAppContext::single();
        let (window, downloads) = test
            .update(|cx| {
                gpui_kit::init(cx);
                crate::theme::install(cx);
                bind_keys(cx);
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::centered(size(px(800.), px(550.)), cx)),
                        ..Default::default()
                    },
                    cx,
                    |w, cx| cx.new(|cx| Downloads::new("invalid/layout-test".into(), lang, w, cx)),
                )
            })
            .unwrap();
        test.activate_accessibility(window);
        paint(&mut test, window);
        paint(&mut test, window);
        let receipt = test
            .update_window(window, |_, w, cx| {
                downloads.update(cx, |d, cx| {
                    let mut job = paused_job();
                    job.durable_bytes = job.received;
                    assert!(job.received > 0 && Some(job.received) < job.total);
                    let command = Command::Pause {
                        id: job.id,
                        expected_revision: Some(job.revision - 2),
                    };
                    let mut pending = PendingControl::new(&command, 0).unwrap();
                    let mut pausing = job.clone();
                    pausing.state = JobState::Pausing;
                    pausing.revision -= 1;
                    let ack =
                        ControlOutcome::from_reply(&command, 1, Ok(Reply::Job(pausing))).unwrap();
                    d.view.connected = true;
                    d.view.error = None;
                    d.view.snapshot_error = None;
                    d.view.last_control = Some(ack.clone());
                    d.record_detail.select_id(job.id);
                    assert!(pending.reconcile(&d.view));
                    assert!(d.record_detail.observe_control(&pending));
                    d.view.last_control_observation = Some(ControlObservation::from_reply(
                        &ack,
                        Ok(Reply::Job(job.clone())),
                        false,
                    ));
                    assert!(pending.reconcile(&d.view));
                    assert!(d.record_detail.observe_control(&pending));
                    assert_eq!(pending.phase(), ControlPhase::Settled);
                    let receipt = control_status_message(&pending, lang);
                    d.control_notice = Some(pending);
                    d.selected = Some(job.id);
                    d.catalog = Default::default();
                    let read = d.catalog.initial_request(0).unwrap();
                    acknowledge_page(
                        &mut d.catalog,
                        &mut d.view,
                        &read,
                        2,
                        download_page(vec![job]),
                    );
                    d.compact_form_open = false;
                    d.show_inspector = false;
                    d.list_focus.focus(w, cx);
                    assert!(d.controls_ready());
                    cx.notify();
                    receipt
                })
            })
            .unwrap();
        paint(&mut test, window);
        let tree = test
            .take_accessibility_update(window)
            .expect("paused catalog painted");
        let node = |role: Role, label: &str| {
            tree.nodes
                .iter()
                .find(|(_, n)| n.role() == role && n.label() == Some(label))
                .unwrap_or_else(|| panic!("missing {role:?}: {label}"))
        };
        node(Role::Status, &receipt);
        let list = node(Role::ListBox, &dtext(lang, "downloads-gui-your-downloads"))
            .1
            .bounds()
            .unwrap();
        let state = liquid_i18n::job_state(display_locale(lang), &JobState::Paused);
        let (id, row) = tree
            .nodes
            .iter()
            .find(|(_, n)| {
                n.role() == Role::ListBoxOption
                    && n.label()
                        .is_some_and(|s| s.contains("fixture.bin") && s.contains(&state))
            })
            .expect("selected paused row must paint after control ACK");
        assert_eq!(*id, tree.focus, "list focus must identify the selected row");
        let row = row.bounds().unwrap();
        let labels = [
            liquid_i18n::control_kind(display_locale(lang), ControlKind::Resume),
            dtext(lang, "downloads-gui-restart"),
            dtext(lang, "downloads-gui-change-link"),
            dtext(lang, "downloads-gui-options"),
            dtext(lang, "downloads-gui-cancel-download"),
        ];
        for label in labels {
            let button = &node(Role::Button, &label).1;
            let bounds = button.bounds().unwrap();
            assert!(
                !button.is_disabled()
                    && bounds.height() > 0.
                    && bounds.x0 >= list.x0
                    && bounds.x1 <= list.x1
                    && bounds.y0 >= list.y0
                    && bounds.y1 <= row.y0,
                "{label}: action={bounds:?} list={list:?} row={row:?}"
            );
        }
        test.update_window(window, |_, w, cx| {
            let d = downloads.read(cx);
            assert!(d.list_focus.is_focused(w));
            let viewport = d
                .scroll
                .0
                .borrow()
                .last_item_size
                .expect("measured virtual viewport")
                .item;
            let scale = f64::from(w.scale_factor());
            eprintln!("paused: list={list:?} virtual={viewport:?} row={row:?} scale={scale}");
            assert!(viewport.height >= px(76.), "virtual viewport: {viewport:?}");
            assert!(
                (row.height() / scale - 76.).abs() <= 1. && row.y0 >= list.y0 && row.y1 <= list.y1,
                "row {row:?}, list {list:?}"
            );
            // A layout rectangle alone could extend below a clipping ancestor.
            // Hit the bottom of the real row, clear of its mark button.
            let position = point(
                px(((row.x0 + row.x1) / (2. * scale)) as f32),
                px((row.y1 / scale - 2.) as f32),
            );
            w.simulate_mouse_move(position, cx);
            w.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position,
                    button: MouseButton::Left,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            w.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position,
                    button: MouseButton::Left,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
            assert!(
                downloads.read(cx).show_inspector,
                "bottom of paused row should open inspector"
            );
        })
        .unwrap();
    }
}

#[test]
fn native_destination_picker_preserves_the_requested_action_and_drops_stale_results() {
    use super::super::StartMode;
    liquid_i18n::initialize().unwrap();
    let mut test = TestAppContext::single();
    let (handle, downloads) = test
        .update(|cx| {
            gpui_kit::init(cx);
            crate::theme::install(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |w, cx| {
                cx.new(|cx| Downloads::new("invalid/picker-test".into(), Language::Es, w, cx))
            })
        })
        .unwrap();
    let path = std::env::temp_dir().join("fixture.txt");
    let link = "https://www.mediafire.com/file/abc123/fixture.txt/file";
    // No network or file write. Only the draft that would be sent to the
    // daemon is observed. Exercise the real GPUI new-path response handler.
    for (mode, cancel, edit) in [
        (None, false, false),
        (Some(StartMode::Immediate), true, false),
        (Some(StartMode::Immediate), false, true),
        (Some(StartMode::Held), false, false),
        (Some(StartMode::Immediate), false, false),
    ] {
        test.update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                d.view.connected = true;
                d.submission = None;
                d.compact_form_open = true;
                d.url.update(cx, |field, cx| field.set_value(link, w, cx));
                d.destination
                    .update(cx, |field, cx| field.set_value("", w, cx));
                if let Some(mode) = mode {
                    d.add_with_mode(mode, w, cx);
                } else {
                    d.choose_destination(None, w, cx);
                }
                if edit {
                    d.url.update(cx, |field, cx| {
                        field.set_value("https://example.test/edited", w, cx)
                    });
                }
            });
        })
        .unwrap();
        assert!(test.did_prompt_for_new_path());
        test.simulate_new_path_selection(|_| (!cancel).then(|| path.clone()));
        test.run_until_parked();
        test.read(|cx| {
            let d = downloads.read(cx);
            assert!(!d.picking_destination);
            assert_eq!(d.destination.read(cx).value().is_empty(), edit || cancel);
            if let Some(mode) = mode.filter(|_| !cancel && !edit) {
                let draft = d.submission.as_ref().unwrap();
                assert_eq!(draft.url, link);
                assert_eq!(draft.start_mode, mode);
                assert_eq!(draft.destination, path);
            } else {
                assert!(d.submission.is_none());
            }
        });
    }
}

#[test]
fn welcome_offers_paste_and_optional_browser_setup_in_all_languages() {
    use super::super::{Group, Subview};
    use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, point};
    let mut test = TestAppContext::single();
    let (handle, downloads) = test
        .update(|cx| {
            gpui_kit::init(cx);
            crate::theme::install(cx);
            bind_keys(cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::centered(size(px(800.), px(550.)), cx)),
                    ..Default::default()
                },
                cx,
                |w, cx| {
                    cx.new(|cx| Downloads::new("invalid/layout-test".into(), Language::En, w, cx))
                },
            )
        })
        .unwrap();
    test.activate_accessibility(handle);
    // The isolated empty catalog represents a freshly connected profile.
    test.update_window(handle, |_, _, cx| {
        downloads.update(cx, |d, cx| {
            d.catalog = Default::default();
            let read = d.catalog.initial_request(0).unwrap();
            d.view.connected = true;
            d.view.error = None;
            d.view.snapshot_error = None;
            acknowledge_page(&mut d.catalog, &mut d.view, &read, 1, download_page(vec![]));
            cx.notify();
        });
    })
    .unwrap();
    for (width, height) in [(560., 480.), (800., 550.), (1180., 780.)] {
        test.simulate_window_resize(handle, size(px(width), px(height)));
        for lang in Language::ALL {
            let scale = test
                .update_window(handle, |_, w, cx| {
                    downloads.update(cx, |d, cx| d.set_language(lang, w, cx));
                    f64::from(w.scale_factor())
                })
                .unwrap();
            paint(&mut test, handle);
            let tree = test.take_accessibility_update(handle).unwrap();
            let entry = tree.nodes.iter()
                .find(|(_, node)| node.role() == Role::UrlInput && node.label() == Some("URL"))
                .and_then(|(_, node)| node.bounds()).expect("quick link field");
            assert!(entry.width() >= 100. * scale, "{width} {lang:?} {entry:?}");
            for key in ["downloads-gui-paste", "browser-settings-title", "links-gui-prepare-a-batch"] {
                let label = liquid_i18n::text(lang, key);
                let rect = tree
                    .nodes
                    .iter()
                    .find(|(_, node)| node.role() == Role::Button && node.label() == Some(&label))
                    .and_then(|(_, node)| node.bounds())
                    .unwrap_or_else(|| panic!("{lang:?}: missing {key}"));
                assert!(
                    rect.x0 >= 0.
                        && rect.y0 >= 0.
                        && rect.x1 <= f64::from(width) * scale
                        && rect.y1 <= f64::from(height) * scale,
                    "{width} {lang:?} {key} {rect:?}"
                );
            }
        }
    }

    // An enter from the landing field must open review, even if an earlier
    // destination is present. Never let that same key submit the draft.
    test.update_window(handle, |_, w, cx| {
        downloads.update(cx, |d, cx| {
            d.url.update(cx, |field, cx| {
                field.set_value("https://github.com/example/test/blob/main/book.pdf", w, cx);
                field.focus(w, cx);
            });
            d.destination.update(cx, |field, cx| field.set_value("book.pdf", w, cx));
            cx.notify();
        });
    }).unwrap();
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "enter");
    paint(&mut test, handle);
    test.update_window(handle, |_, w, cx| {
        let d = downloads.read(cx);
        assert!(d.compact_form_open && d.url.read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(d.destination.read(cx).value().as_ref(), "book.pdf");
        assert!(d.submission.is_none() && !d.picking_destination);
    }).unwrap();
    test.simulate_keystrokes(handle, "escape");
    paint(&mut test, handle);

    // The same empty HTTP catalog now has a live file transfer and seed.
    // Their actions must replace the onboarding buttons, even on a small window.
    test.simulate_window_resize(handle, size(px(560.), px(480.)));
    let scale = test
        .update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                d.set_language(Language::Es, w, cx);
                d.view.snapshot.background.files = 2;
                d.view.snapshot.background.torrents = 1;
                cx.notify();
            });
            f64::from(w.scale_factor())
        })
        .unwrap();
    paint(&mut test, handle);
    let tree = test.take_accessibility_update(handle).unwrap();
    let mut target = None;
    for (group, count) in [(Group::Files, 2), (Group::Torrents, 1)] {
        let label = liquid_i18n::running_tool_label(Language::Es, group, count);
        let rect = tree
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.label() == Some(&label))
            .and_then(|(_, n)| n.bounds())
            .unwrap_or_else(|| panic!("missing {label}"));
        assert!(
            rect.x0 >= 0. && rect.y0 >= 0. && rect.x1 <= 560. * scale && rect.y1 <= 480. * scale,
            "{label}: {rect:?}"
        );
        if group == Group::Files {
            target = Some(point(
                px(((rect.x0 + rect.x1) / (2. * scale)) as f32),
                px(((rect.y0 + rect.y1) / (2. * scale)) as f32),
            ));
        }
    }
    let position = target.unwrap();
    test.update_window(handle, |_, w, cx| {
        w.simulate_mouse_move(position, cx);
        w.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
        let state = downloads.read(cx);
        assert!(state.navigation.showing(Subview::ProfileTools));
    })
    .unwrap();
}
