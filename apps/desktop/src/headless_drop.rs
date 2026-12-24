//! Dispatches completed native offers through the painted Liquid window.
//! GPUI's test platform does not create an OS window or simulate a native drag.
#[path = "headless_drop/ime.rs"]
mod ime;

use super::{Downloads, Section, bind_keys};
use crate::{
    links::{self, LinksEvent},
    locale::Language,
};
use gpui::{
    AnyWindowHandle, AppContext, ExternalLinkDrop, FileDropEvent, Focusable, PlatformInput,
    TestAppContext, WeakFocusHandle, WindowBounds, WindowOptions, point, px, size,
};
use std::{
    cell::Cell,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

fn qa_profile() -> (String, bool) {
    let Some(profile) = std::env::var_os("LIQUID_DROP_QA_PROFILE") else {
        // Real ClientWorker, but Client::new rejects this name before startup or IPC.
        let profile = "invalid/drop-test";
        assert!(liquid_protocol::transport::profile_dir(profile).is_err());
        return (profile.into(), false);
    };
    let profile = profile.into_string().expect("ASCII isolated QA profile");
    assert!(profile.starts_with("drop-qa-"));
    let base = PathBuf::from(std::env::var_os("LIQUID_DATA_DIR").expect("isolated QA data root"));
    assert!(base.is_absolute());
    let directory = liquid_protocol::transport::profile_dir(&profile).expect("valid QA profile");
    assert_eq!(directory, base.join("profiles").join(&profile));
    assert!(
        directory.join("state.sqlite").is_file(),
        "prestart the QA daemon"
    );
    (profile, true)
}

fn qa_origin() -> String {
    let Ok(origin) = std::env::var("LIQUID_DROP_QA_ORIGIN") else {
        return "https://fixture.invalid".into();
    };
    let port = origin
        .strip_prefix("http://127.0.0.1:")
        .expect("loopback fixture origin");
    assert!(port.parse::<u16>().is_ok_and(|port| port != 0));
    origin
}

fn paint(test: &mut TestAppContext, handle: AnyWindowHandle) {
    test.update_window(handle, |_, window, cx| {
        window.draw(cx).clear(cx);
        // TestPlatform has no native frame loop. Let route focus restoration
        // inspect the just-painted dispatch tree, as it would on the next frame.
        window.simulate_next_frame(cx);
    })
    .unwrap();
    test.run_until_parked();
}

fn drop_at_root(
    test: &mut TestAppContext,
    handle: AnyWindowHandle,
    payload: ExternalLinkDrop,
) -> (bool, bool) {
    test.update_window(handle, |_, window, cx| {
        let event = FileDropEvent::ExternalLinks {
            position: point(px(12.), px(12.)),
            payload,
        };
        let ack = window.dispatch_event(PlatformInput::FileDrop(event), cx);
        (ack.propagate, ack.default_prevented)
    })
    .unwrap()
}

fn test_window(
    profile: String,
    width: f32,
    height: f32,
) -> (TestAppContext, AnyWindowHandle, gpui::Entity<Downloads>) {
    liquid_i18n::initialize().unwrap();
    let test = TestAppContext::single();
    let (handle, downloads) = test
        .update(|cx| {
            gpui_kit::init(cx);
            crate::theme::install(cx);
            bind_keys(cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::centered(size(px(width), px(height)), cx)),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Downloads::new(profile, Language::En, window, cx)),
            )
        })
        .unwrap();
    (test, handle, downloads)
}

fn compact_test_form() -> (TestAppContext, AnyWindowHandle, gpui::Entity<Downloads>) {
    let (mut test, handle, downloads) = test_window("invalid/drop-test".into(), 800., 550.);
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "ctrl-n");
    paint(&mut test, handle);
    test.read(|cx| assert!(downloads.read(cx).compact_form_open));
    (test, handle, downloads)
}

#[test]
fn keyboard_can_copy_capture_before_and_after_a_drop_on_the_open_links_route() {
    let (mut test, handle, downloads) = compact_test_form();
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "ctrl-shift-n");
    paint(&mut test, handle);
    // Register the input handler against the focus reached on the previous frame.
    paint(&mut test, handle);
    let assert_copy = |test: &mut TestAppContext, expected: &str| {
        test.update_window(handle, |_, window, cx| {
            let root = downloads.read(cx);
            assert_eq!(root.navigation.section, Section::Links);
            let capture = root.links.read(cx).capture_field();
            assert!(capture.read(cx).focus_handle(cx).is_focused(window));
            assert_eq!(capture.read(cx).value().as_ref(), expected);
        })
        .unwrap();
        let copy_keys = if cfg!(target_os = "macos") {
            "end cmd-a cmd-c"
        } else {
            "end ctrl-a ctrl-c"
        };
        test.simulate_keystrokes(handle, copy_keys);
        assert_eq!(
            test.read(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
                .as_deref(),
            Some(expected)
        );
        test.simulate_keystrokes(handle, "end");
    };
    let seed = "wlfixture123";
    test.simulate_keystrokes(handle, "w l f i x t u r e 1 2 3");
    assert_copy(&mut test, seed);
    let link = "http://127.0.0.1/a%2fb?q=2&q=1#keep";
    assert_eq!(
        drop_at_root(
            &mut test,
            handle,
            ExternalLinkDrop::Links(vec![link.into(), link.into()])
        ),
        (false, true)
    );
    paint(&mut test, handle);
    assert_copy(&mut test, &format!("{seed}\n{link}\n{link}"));
}

fn click_center(bounds: gpui::accesskit::Rect, window: &mut gpui::Window, cx: &mut gpui::App) {
    use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent};
    let scale = window.scale_factor() as f64;
    let position = point(
        px(((bounds.x0 + bounds.x1) / (2.0 * scale)) as f32),
        px(((bounds.y0 + bounds.y1) / (2.0 * scale)) as f32),
    );
    window.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }),
        cx,
    );
    window.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
        }),
        cx,
    );
}

fn click_button(test: &mut TestAppContext, handle: AnyWindowHandle, label: &str) {
    use gpui::accesskit::Role;
    paint(test, handle);
    let tree = test
        .take_accessibility_update(handle)
        .expect("painted controls");
    let bounds = tree
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Button && node.label() == Some(label))
        .and_then(|(_, node)| node.bounds())
        .unwrap_or_else(|| panic!("missing button {label}"));
    test.update_window(handle, |_, window, cx| click_center(bounds, window, cx))
        .unwrap();
    paint(test, handle);
}

#[test]
fn torrent_review_preserves_original_indices_and_focus_without_a_second_start() {
    use liquid_protocol::{
        Reply, Uuid,
        tool_forms::{Group, Tool},
        torrents::{Metadata, TorrentFile, TorrentJob, TorrentReply, TorrentState, TorrentSummary},
    };
    let (mut test, handle, downloads) = test_window("invalid/drop-test".into(), 1180., 780.);
    test.activate_accessibility(handle);
    let lang = Language::En;
    let id = Uuid::new_v4();
    let response = Reply::Torrent(TorrentReply::Job(Box::new(TorrentJob {
        summary: TorrentSummary {
            id,
            name: None,
            state: TorrentState::Ready,
            available: false,
            received: 0,
            wanted: 0,
        },
        metadata: Some(Metadata {
            snapshot: "a".repeat(64),
            v1: None,
            v2: Some("b".repeat(64)),
            private: true,
            trackers: 1,
            files: vec![
                TorrentFile {
                    index: 0,
                    path: "group/skip.bin".into(),
                    bytes: 4,
                },
                TorrentFile {
                    index: 3,
                    path: "group/keep.bin".into(),
                    bytes: 8,
                },
            ],
        }),
        selection: None,
        status: Default::default(),
        error: None,
    })));
    test.update_window(handle, |_, window, cx| {
        downloads.update(cx, |d, cx| {
            d.open_subview(super::Subview::ProfileTools, window, cx);
            d.tools.fixture_torrent(response, lang);
            cx.notify();
        })
    })
    .unwrap();
    paint(&mut test, handle);
    let start = Tool::all(Group::Torrents)
        .iter()
        .find(|t| t.id() == "start")
        .unwrap();
    let tree = test.take_accessibility_update(handle).unwrap();
    assert!(
        !tree
            .nodes
            .iter()
            .any(|(_, n)| n.label() == Some(liquid_i18n::tool_label(lang, start.label_key())))
    );
    assert!(!tree.nodes.iter().any(|(_, n)| {
        n.label()
            .is_some_and(|label| label.contains(&id.to_string()))
    }));
    let all = liquid_i18n::tool_label(lang, "tools-torrents-select-all");
    for label in [all, "0 · group/skip.bin · 4 B"] {
        paint(&mut test, handle);
        let tree = test.take_accessibility_update(handle).unwrap();
        let bounds = tree
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .and_then(|(_, n)| n.bounds())
            .expect("painted choice");
        test.update_window(handle, |_, window, cx| click_center(bounds, window, cx))
            .unwrap();
    }
    click_button(
        &mut test,
        handle,
        liquid_i18n::tool_label(lang, "tools-review-torrent-files"),
    );
    paint(&mut test, handle);
    let draft = test.take_accessibility_update(handle).unwrap();
    assert!(
        draft
            .nodes
            .iter()
            .any(|(id, n)| *id == draft.focus && n.author_id() == Some("output"))
    );
    assert!(
        draft
            .nodes
            .iter()
            .any(|(_, n)| n.author_id() == Some("files") && n.value() == Some("3"))
    );
    assert!(
        !draft
            .nodes
            .iter()
            .any(|(_, n)| matches!(n.author_id(), Some("peers" | "snapshot" | "id")))
    );
}

#[test]
fn compact_protocol_forms_keep_the_action_and_error_visible_in_every_locale() {
    use gpui::accesskit::Role;
    use liquid_protocol::tool_forms::{Group, Tool};
    let (mut test, handle, downloads) = test_window("invalid/drop-test".into(), 560., 480.);
    test.activate_accessibility(handle);
    let scale = test
        .update_window(handle, |_, window, _| f64::from(window.scale_factor()))
        .unwrap();
    for lang in Language::ALL {
        for group in [Group::Files, Group::Torrents, Group::Media] {
            let tool = Tool::all(group)
                .iter()
                .copied()
                .find(|t| t.id() == "start")
                .unwrap();
            test.update_window(handle, |_, window, cx| {
                downloads.update(cx, |d, cx| {
                    d.set_language(lang, window, cx);
                    d.open_subview(super::Subview::ProfileTools, window, cx);
                    d.select_tool(tool, tool.values(&[]), window, cx);
                });
            })
            .unwrap();
            paint(&mut test, handle);
            let tree = test
                .take_accessibility_update(handle)
                .expect("protocol form");
            let label = super::ftext(lang, "forms-gui-tools-review");
            let action = tree
                .nodes
                .iter()
                .find(|(_, n)| n.role() == Role::Button && n.label() == Some(&label))
                .and_then(|(_, n)| n.bounds())
                .unwrap_or_else(|| panic!("{lang:?} {group:?}: missing {label}"));
            assert!(
                action.x0 >= 0.
                    && action.x1 <= 560. * scale
                    && action.y0 > 0.
                    && action.y1 <= 480. * scale,
                "{lang:?} {group:?} clipped action {action:?}"
            );
            click_button(&mut test, handle, &label);
            paint(&mut test, handle);
            let response = test.take_accessibility_update(handle).unwrap();
            let problem = tool
                .checked_command(&tool.values(&[]))
                .expect_err("empty start needs input");
            let message = liquid_i18n::tool_form_error(lang, tool, problem);
            assert!(
                response.nodes.iter().any(|(_, n)| {
                    n.role() == Role::Status
                        && n.label() == Some(&message)
                        && n.bounds()
                            .is_some_and(|b| b.y0 >= 0. && b.y1 <= 480. * scale)
                }),
                "validation must be in view for {lang:?} {group:?}"
            );
            test.read(|cx| assert!(downloads.read(cx).submission.is_none()));
        }
    }
}

#[test]
#[ignore = "requires an isolated running daemon and configured native protocol helper"]
fn native_protocol_capabilities_reach_the_painted_window() {
    use gpui::accesskit::Role;
    use liquid_i18n::tool_label;
    use liquid_protocol::tool_forms::{Group, Tool};
    let (profile, live) = qa_profile();
    assert!(
        live,
        "set LIQUID_DROP_QA_PROFILE to a disposable drop-qa- profile"
    );
    let group = match std::env::var("LIQUID_PROTOCOL_QA").as_deref() {
        Ok("files") => Group::Files,
        Ok("torrents") => Group::Torrents,
        _ => panic!("set LIQUID_PROTOCOL_QA to files or torrents"),
    };
    let (mut test, handle, downloads) = test_window(profile, 1180., 780.);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !test.read(|cx| downloads.read(cx).worker.view().connected) {
        assert!(Instant::now() < deadline, "daemon not connected");
        std::thread::sleep(Duration::from_millis(20));
    }
    test.activate_accessibility(handle);
    let scale = test
        .update_window(handle, |_, window, _| f64::from(window.scale_factor()))
        .unwrap();
    let tool = Tool::all(group)
        .iter()
        .copied()
        .find(|t| t.id() == "capabilities")
        .unwrap();
    click_button(
        &mut test,
        handle,
        tool_label(Language::En, group.label_key()),
    );
    click_button(
        &mut test,
        handle,
        tool_label(Language::En, tool.label_key()),
    );
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        test.update_window(handle, |_, window, cx| {
            downloads.update(cx, |d, cx| d.refresh(window, cx));
        })
        .unwrap();
        paint(&mut test, handle);
        let tree = test.take_accessibility_update(handle).unwrap();
        let has = |needle: &str| {
            tree.nodes.iter().any(|(_, n)| {
                n.role() == Role::Status
                    && n.label().is_some_and(|t| t.contains(needle))
                    && n.bounds()
                        .is_some_and(|b| b.y0 >= 0. && b.y1 <= 780. * scale)
            })
        };
        let complete = if group == Group::Files {
            has("curl ")
                && has("ftp")
                && has("ftps")
                && has("sftp")
                && has("Safe publication available")
        } else {
            has("libtorrent") && has("SHA-256 ")
        };
        if complete {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "missing native capability response for {group:?}"
        );
        std::thread::sleep(Duration::from_millis(30));
    }
    test.read(|cx| {
        let d = downloads.read(cx);
        assert!(d.navigation.showing(super::Subview::ProfileTools));
        assert!(d.submission.is_none());
    });
}

/// Read-only. Use a disposable profile with HTTP, a verified FTP download
/// and a completed torrent. The query must match only the torrent's name.
#[test]
#[ignore = "requires an isolated running daemon with mixed protocol history"]
fn mixed_history_search_and_back_preserve_the_http_catalog() {
    use gpui::accesskit::Role;
    let (profile, live) = qa_profile();
    assert!(live);
    let query = std::env::var("LIQUID_TORRENT_QUERY").expect("unique torrent name");
    assert!(!query.is_empty());
    let (mut test, handle, downloads) = test_window(profile, 1180., 780.);
    test.activate_accessibility(handle);
    let wait_for = |test: &mut TestAppContext, role: Role, text: &str| {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            test.update_window(handle, |_, window, cx| {
                downloads.update(cx, |d, cx| d.refresh(window, cx));
            })
            .unwrap();
            paint(test, handle);
            let tree = test.take_accessibility_update(handle).unwrap();
            if let Some(label) = tree
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == role)
                .filter_map(|(_, n)| n.label())
                .find(|s| {
                    s.contains(text) && (text.starts_with("View all") || !s.starts_with("View all"))
                })
            {
                return label.to_string();
            }
            assert!(
                Instant::now() < deadline,
                "missing {role:?} containing {text}"
            );
            std::thread::sleep(Duration::from_millis(25));
        }
    };
    let list = wait_for(&mut test, Role::Button, "View all · FTP / SFTP");
    let focus_list = |test: &mut TestAppContext| {
        test.update_window(handle, |_, window, cx| {
            downloads.read(cx).list_focus.clone().focus(window, cx);
        })
        .unwrap();
        paint(test, handle);
    };
    focus_list(&mut test);
    test.simulate_keystrokes(handle, "down");
    let initial = test.read(|cx| {
        downloads
            .read(cx)
            .selected_job()
            .expect("selected HTTP job")
            .id
    });
    click_button(&mut test, handle, &list);
    let file = wait_for(&mut test, Role::Button, " · FTP · ");
    click_button(&mut test, handle, &file);
    wait_for(
        &mut test,
        Role::Status,
        "SHA-256 verified against reference",
    );
    test.simulate_keystrokes(handle, "escape");
    wait_for(&mut test, Role::Button, &file);
    test.simulate_keystrokes(handle, "escape");
    wait_for(&mut test, Role::Button, &list);
    let search_for_torrent = |test: &mut TestAppContext| {
        test.simulate_keystrokes(handle, "ctrl-f");
        paint(test, handle);
        test.update_window(handle, |_, window, cx| {
            let search = downloads.read(cx).catalog_search.clone();
            assert!(search.read(cx).focus_handle(cx).is_focused(window));
            search.update(cx, |input, cx| input.set_value(query.clone(), window, cx));
        })
        .unwrap();
        test.simulate_keystrokes(handle, "enter");
        wait_for(test, Role::Button, " · BitTorrent · ")
    };
    let torrent = search_for_torrent(&mut test);
    focus_list(&mut test);
    test.simulate_keystrokes(handle, "enter");
    test.read(|cx| {
        let d = downloads.read(cx);
        assert_eq!(d.selected, Some(initial));
        assert!(d.selected_job().is_none() && !d.show_inspector);
    });
    click_button(&mut test, handle, &torrent);
    wait_for(&mut test, Role::Status, "Selected files");
    test.simulate_keystrokes(handle, "escape");
    wait_for(&mut test, Role::Button, &torrent);
    test.read(|cx| {
        let d = downloads.read(cx);
        assert_eq!(d.history.rows().len(), 1);
        assert_eq!(d.catalog.query().search, query);
        assert!(d.catalog.page().unwrap().entries.is_empty());
    });
    click_button(&mut test, handle, "Clear filters");
    wait_for(&mut test, Role::Button, &list);
    test.read(|cx| {
        let d = downloads.read(cx);
        assert!(d.navigation.home() && d.catalog.query().search.is_empty());
        assert!(!d.catalog.page().unwrap().entries.is_empty());
        assert_eq!(d.selected_job().unwrap().id, initial);
    });

    // The small X resets an applied search without another Enter. It must
    // not take focus from the editor, change selection, or start the HTTP job.
    search_for_torrent(&mut test);
    let clear = super::fformat(
        Language::En,
        "forms-gui-clear-field",
        &[(
            "field",
            super::Arg::Text(&super::dtext(Language::En, "downloads-gui-search")),
        )],
    );
    click_button(&mut test, handle, &clear);
    wait_for(&mut test, Role::Button, &list);
    test.update_window(handle, |_, window, cx| {
        let d = downloads.read(cx);
        let field = d.catalog_search.read(cx);
        assert!(field.value().is_empty() && field.focus_handle(cx).is_focused(window));
        assert!(d.catalog.query().search.is_empty() && !d.catalog.pending());
        let job = d.selected_job().unwrap();
        assert_eq!(job.id, initial);
        assert_eq!(job.state, super::JobState::Held);
    })
    .unwrap();
}

#[test]
fn media_picker_edits_only_its_current_draft_and_cancels_without_submitting() {
    use gpui::accesskit::Role;
    use liquid_i18n::tool_label;
    use liquid_protocol::tool_forms::{Group, Tool};
    let (mut test, handle, downloads) = compact_test_form();
    test.activate_accessibility(handle);
    test.simulate_keystrokes(handle, "escape");
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        downloads.update(cx, |d, cx| d.visit_section(Section::Library, window, cx));
    })
    .unwrap();
    click_button(
        &mut test,
        handle,
        tool_label(Language::En, Group::Media.label_key()),
    );
    click_button(
        &mut test,
        handle,
        tool_label(Language::En, Tool::Start.label_key()),
    );
    let field = Tool::Start
        .fields()
        .iter()
        .find(|f| f.id == "output")
        .unwrap();
    let label = tool_label(Language::En, field.label_key());
    let browse = format!(
        "{} · {label}",
        super::ftext(Language::En, "forms-gui-browse")
    );
    let path = std::env::temp_dir().join("Viaje – 映画 ٢.mp4");
    for choice in [Some(path.clone()), None] {
        click_button(&mut test, handle, &browse);
        assert!(test.did_prompt_for_new_path());
        test.simulate_new_path_selection(|_| choice);
        paint(&mut test, handle);
        paint(&mut test, handle);
        assert!(!test.did_prompt_for_new_path());
        let tree = test
            .take_accessibility_update(handle)
            .expect("updated form");
        let output = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::TextInput && node.label() == Some(label))
            .expect("output editor");
        assert_eq!(output.1.value(), path.to_str());
        test.read(|cx| {
            let d = downloads.read(cx);
            assert!(d.navigation.showing(super::Subview::ProfileTools));
            assert!(d.submission.is_none());
        });
    }
}

#[test]
fn clicking_each_add_editor_reports_its_own_accessible_focus() {
    use gpui::accesskit::Role;
    let (mut test, handle, downloads) = compact_test_form();
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    let mut tree = test
        .take_accessibility_update(handle)
        .expect("painted Add form");
    let destination = super::ftext(Language::En, "forms-gui-full-destination-file-path");
    // Opening the editor focuses URL: click away first so every step changes focus.
    for (role, label) in [
        (Role::TextInput, destination.as_str()),
        (Role::UrlInput, "URL"),
        (Role::TextInput, destination.as_str()),
    ] {
        let (id, node) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == role && node.label() == Some(label))
            .expect("visible field");
        let id = *id;
        let bounds = node.bounds().expect("real input bounds");
        test.update_window(handle, |_, window, cx| {
            click_center(bounds, window, cx);
            let form = downloads.read(cx);
            assert_eq!(
                form.url.read(cx).focus_handle(cx).is_focused(window),
                role == Role::UrlInput,
                "real URL keyboard focus"
            );
            assert_eq!(
                form.destination
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window),
                role == Role::TextInput,
                "real destination keyboard focus"
            );
        })
        .unwrap();
        paint(&mut test, handle);
        tree = test
            .take_accessibility_update(handle)
            .expect("focus update");
        assert_eq!(
            tree.focus, id,
            "accessibility focus must follow keyboard focus to {label}"
        );
    }
}

// The pinned Linux AT-SPI adapter exposes Text on an input only if its
// accessibility tree contains a TextRun. Inspect the exact tree GPUI sends
// after rendering the real Add form; do not use the editor's model as oracle.
#[cfg(target_os = "linux")]
#[test]
fn add_inputs_publish_current_plain_text_runs_to_the_accessibility_client() {
    use gpui::accesskit::{Role, TreeUpdate};

    fn check(tree: &TreeUpdate, role: Role, label: &str, value: &str) {
        let mut matches = tree
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == role && n.label() == Some(label));
        let (_, field) = matches.next().expect("missing editable field");
        assert!(matches.next().is_none(), "duplicated accessible field");
        assert_eq!(field.value(), Some(value));
        assert_eq!(field.children().len(), 1, "expected one semantic text run");
        let (_, run) = tree
            .nodes
            .iter()
            .find(|(id, _)| *id == field.children()[0])
            .unwrap();
        assert_eq!(run.role(), Role::TextRun);
        assert_eq!(run.value(), Some(value));
        assert_eq!(
            run.character_lengths(),
            value
                .chars()
                .map(|c| c.len_utf8() as u8)
                .collect::<Vec<_>>()
        );
        assert!(run.bounds().is_none() && run.text_selection().is_none());
    }

    let (mut test, handle, downloads) = compact_test_form();
    test.activate_accessibility(handle);
    let destination_label = super::ftext(Language::En, "forms-gui-full-destination-file-path");
    for (url, destination) in [
        ("", ""),
        (
            "https://fixture.invalid/e\u{301}/🦀%2F?q=1#part",
            "/tmp/e\u{301}-🦀.bin",
        ),
        ("https://fixture.invalid/second", "/tmp/second.bin"),
    ] {
        test.update_window(handle, |_, window, cx| {
            let (url_field, path_field) = {
                let form = downloads.read(cx);
                (form.url.clone(), form.destination.clone())
            };
            url_field.update(cx, |input, cx| input.set_value(url, window, cx));
            path_field.update(cx, |input, cx| input.set_value(destination, window, cx));
        })
        .unwrap();
        paint(&mut test, handle);
        let tree = test
            .take_accessibility_update(handle)
            .expect("adapter received a painted frame");
        check(&tree, Role::UrlInput, "URL", url);
        check(&tree, Role::TextInput, &destination_label, destination);
    }
}

#[test]
fn rendered_tree_appends_once_and_rejects_without_changing_focus() {
    let (profile, require_connection) = qa_profile();
    let origin = qa_origin();
    let one = format!("{origin}/one%2F.bin?probe=synthetic%2F#part");
    let two = format!("{origin}/two?variant=2#preview");
    let seed = "already editing this line";
    let expected = format!("{seed}\n{one}\n{two}\n{one}");
    let (mut test, handle, downloads) = test_window(profile, 1180., 780.);
    if require_connection {
        // The daemon/SDK use wall time, independently of GPUI's virtual timer.
        let deadline = Instant::now() + Duration::from_secs(10);
        while !test.read(|cx| downloads.read(cx).worker.view().connected) {
            assert!(
                Instant::now() < deadline,
                "isolated client never connected to its daemon"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    let sends = Rc::new(Cell::new(0));
    let observed = sends.clone();
    let (capture, watch, before) = test
        .update_window(handle, |_, window, cx| {
            let root = downloads.read(cx);
            assert_eq!(root.navigation.section, Section::Downloads);
            let before = root.issued_commands;
            let links = root.links.clone();
            let capture = links.read(cx).capture_field();
            capture.update(cx, |input, cx| input.set_value(seed, window, cx));
            let watch = cx.subscribe(&links, move |_, event: &LinksEvent, _| {
                if matches!(event, LinksEvent::Send(_)) {
                    observed.set(observed.get() + 1);
                }
            });
            (capture, watch, before)
        })
        .unwrap();
    paint(&mut test, handle);
    assert_eq!(
        drop_at_root(
            &mut test,
            handle,
            ExternalLinkDrop::Links(vec![one.clone(), two, one])
        ),
        (false, true)
    );
    paint(&mut test, handle);
    let capture_focus = test
        .update_window(handle, |_, window, cx| {
            let root = downloads.read(cx);
            assert_eq!(root.navigation.section, Section::Links);
            assert_eq!(capture.read(cx).value().as_ref(), expected.as_str());
            assert!(root.drop_issue.is_none());
            let focus = capture.read(cx).focus_handle(cx);
            assert_eq!(
                root.saved_focus[root.navigation.focus_slot()]
                    .as_ref()
                    .and_then(WeakFocusHandle::upgrade),
                Some(focus.clone())
            );
            // The real route change focused the textarea on the next frame.
            assert!(focus.is_focused(window));
            focus
        })
        .unwrap();
    for (payload, issue) in [
        (
            ExternalLinkDrop::Rejected { line: Some(2) },
            links::DropIssue::Invalid(Some(2)),
        ),
        (ExternalLinkDrop::ReadFailed, links::DropIssue::ReadFailed),
    ] {
        assert_eq!(drop_at_root(&mut test, handle, payload), (false, false));
        paint(&mut test, handle);
        test.update_window(handle, |_, window, cx| {
            let root = downloads.read(cx);
            assert_eq!(root.navigation.section, Section::Links);
            assert_eq!(root.drop_issue, Some(issue));
            assert_eq!(capture.read(cx).value().as_ref(), expected.as_str());
            assert!(capture_focus.is_focused(window));
            assert_eq!(root.issued_commands, before);
            assert_eq!(sends.get(), 0);
        })
        .unwrap();
    }
    test.update_window(handle, |_, window, cx| {
        downloads.update(cx, |view, cx| {
            view.visit_section(Section::Downloads, window, cx);
            // Same open filter/editor state used by the catalog toolbar.
            view.catalog_filter_open = true;
            cx.notify();
        });
    })
    .unwrap();
    paint(&mut test, handle);
    let downloads_focus = test
        .update_window(handle, |_, window, cx| {
            let search = downloads.read(cx).catalog_search.read(cx).focus_handle(cx);
            search.focus(window, cx);
            assert!(search.is_focused(window));
            search
        })
        .unwrap();
    assert_eq!(
        drop_at_root(
            &mut test,
            handle,
            ExternalLinkDrop::Links(vec![format!("{origin}/busy")])
        ),
        (false, false)
    );
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        let root = downloads.read(cx);
        assert_eq!(root.navigation.section, Section::Downloads);
        assert!(root.catalog_filter_open);
        assert_eq!(root.drop_issue, Some(links::DropIssue::Occupied));
        assert_eq!(capture.read(cx).value().as_ref(), expected.as_str());
        assert!(downloads_focus.is_focused(window));
        assert_eq!(root.issued_commands, before);
        assert_eq!(sends.get(), 0);
    })
    .unwrap();
    // Use a real file and the normal import worker. Its receipt is for
    // handoff; the capture changes asynchronously only after a successful read.
    let path = std::env::temp_dir().join(format!(
        "liquid-drop-{}.txt",
        liquid_protocol::Uuid::new_v4()
    ));
    let file_line = format!("{origin}/from-file%2F#literal");
    {
        use std::io::Write;
        let mut file = std::fs::File::create_new(&path).unwrap();
        writeln!(file, "{file_line}").unwrap();
    }
    let drop_file = |test: &mut TestAppContext| {
        test.update_window(handle, |_, window, cx| {
            let ack = window.dispatch_event(
                PlatformInput::FileDrop(FileDropEvent::ExternalFiles {
                    position: point(px(12.), px(12.)),
                    paths: gpui::ExternalPaths([path.clone()].into_iter().collect()),
                }),
                cx,
            );
            (ack.propagate, ack.default_prevented)
        })
        .unwrap()
    };
    assert_eq!(drop_file(&mut test), (false, false));
    test.update_window(handle, |_, window, cx| {
        let root = downloads.read(cx);
        assert_eq!(root.navigation.section, Section::Downloads);
        assert!(root.catalog_filter_open && downloads_focus.is_focused(window));
        assert_eq!(capture.read(cx).value().as_ref(), expected.as_str());
        downloads.update(cx, |root, cx| {
            root.catalog_filter_open = false;
            cx.notify();
        });
    })
    .unwrap();
    paint(&mut test, handle);
    assert_eq!(drop_file(&mut test), (false, true));
    let imported = format!("{expected}\n{file_line}\n");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let done = test
            .update_window(handle, |_, window, cx| {
                let root = downloads.read(cx);
                let client_view = root.worker.view();
                let links = root.links.clone();
                links.update(cx, |links, cx| links.sync(&client_view, window, cx));
                let value = capture.read(cx).value();
                if value.as_ref() == expected.as_str() {
                    false
                } else {
                    assert_eq!(value.as_ref(), imported.as_str());
                    true
                }
            })
            .unwrap();
        if done {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "file worker never updated the capture"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    std::fs::remove_file(&path).unwrap();
    test.read(|cx| {
        assert_eq!(downloads.read(cx).navigation.section, Section::Links);
        assert_eq!(downloads.read(cx).issued_commands, before);
        assert_eq!(sends.get(), 0);
    });
    drop(watch);
    test.quit();
}

#[test]
fn catalog_paste_restores_focus_and_never_submits_or_overwrites_an_existing_draft() {
    let (mut test, handle, downloads) = compact_test_form();
    test.simulate_keystrokes(handle, "escape");
    paint(&mut test, handle);
    let url = "https://example.invalid/documento.pdf?test=1";
    test.update(|cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(url.into())));
    test.simulate_keystrokes(handle, "ctrl-v");
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        let d = downloads.read(cx);
        assert!(d.compact_form_open);
        assert_eq!(d.url.read(cx).value().as_ref(), url);
        assert!(d.url.read(cx).focus_handle(cx).is_focused(window));
        assert!(d.submission.is_none());
    })
    .unwrap();
    test.simulate_keystrokes(handle, "escape");
    paint(&mut test, handle);
    test.update(|cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
            "https://example.invalid/other".into(),
        ))
    });
    test.simulate_keystrokes(handle, "ctrl-v");
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.read(|cx| assert_eq!(downloads.read(cx).url.read(cx).value().as_ref(), url));
}

#[test]
fn collection_rows_pair_renewal_and_keep_the_next_files_own_target() {
    use gpui::accesskit::Role;
    use liquid_protocol::{
        Reply,
        providers::{ProviderBackend, ProviderReply, ResolvedItem},
        tool_forms::Tool,
    };
    let (mut test, handle, downloads) = test_window("invalid/drop-test".into(), 800., 550.);
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    let items = ["first.zip", "second.txt"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| ResolvedItem {
            name: name.to_owned(),
            url: format!("https://example.invalid/{name}"),
            id: format!("private-resource-{i}"),
            sha256: (i == 0).then(|| "a".repeat(64)),
            bytes: Some(4096),
            expires_unix: None,
            backend: ProviderBackend::NativeHttp,
        })
        .collect();
    let reply = Reply::Provider(ProviderReply::Resolution { items });
    let context = Tool::Resolve.values(&[
        ("family", "collection"),
        ("url", "https://example.invalid/items"),
    ]);
    let labels = liquid_i18n::tool_reply_actions(&reply, Tool::Resolve, &context, Language::En);
    assert_eq!(labels.len(), 3);
    test.update_window(handle, |_, window, cx| {
        downloads.update(cx, |d, cx| {
            d.open_subview(super::Subview::ProfileTools, window, cx);
            d.tools.fixture_collection(reply, context, Language::En);
            cx.notify();
        });
    })
    .unwrap();
    paint(&mut test, handle);
    let tree = test.take_accessibility_update(handle).unwrap();
    let button = |i: usize| {
        tree.nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.label() == Some(labels[i].label.as_str()))
            .and_then(|(_, n)| n.bounds())
            .unwrap()
    };
    let (first, renew, second) = (button(0), button(1), button(2));
    assert!(renew.x0 >= first.x1 && renew.y0 >= first.y0 && renew.y1 <= first.y1);
    assert!(second.y0 >= first.y1 && second.width() > 160.);
    assert!(
        !tree
            .nodes
            .iter()
            .any(|(_, n)| n.label().is_some_and(|l| l.contains("private-resource")))
    );
    click_button(&mut test, handle, &labels[2].label);
    let tree = test.take_accessibility_update(handle).unwrap();
    assert!(
        tree.nodes
            .iter()
            .any(|(_, n)| n.value() == Some("https://example.invalid/second.txt"))
    );
    test.read(|cx| assert!(downloads.read(cx).submission.is_none()));
}

#[test]
fn collection_page_enters_review_without_submitting_or_replacing_the_draft() {
    use gpui::accesskit::Role;
    let (mut test, handle, downloads) = compact_test_form();
    test.activate_accessibility(handle);
    let page = "https://github.com/octocat/demo/releases/tag/v1";
    test.update_window(handle, |_, w, cx| {
        downloads.update(cx, |d, cx| {
            d.view.connected = true;
            d.url.update(cx, |field, cx| {
                field.set_value(page, w, cx);
                field.focus(w, cx);
            });
            d.destination
                .update(cx, |field, cx| field.set_value("untouched.zip", w, cx));
            cx.notify();
        });
    })
    .unwrap();
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "enter");
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.read(|cx| {
        let d = downloads.read(cx);
        assert!(d.navigation.showing(super::Subview::ProfileTools));
        assert!(d.submission.is_none() && !d.picking_destination);
        assert_eq!(d.url.read(cx).value().as_ref(), page);
        assert_eq!(d.destination.read(cx).value().as_ref(), "untouched.zip");
    });
    let tree = test.take_accessibility_update(handle).unwrap();
    assert!(tree.nodes.iter().any(|(_, n)| n.role() == Role::TextInput
        && n.value() == Some("https://api.github.com/repos/octocat/demo/releases/tags/v1")));
    assert!(!test.did_prompt_for_new_path());
}

#[test]
fn command_filter_routes_the_matched_index_and_preserves_the_draft() {
    use gpui_kit::component::WindowExt as _;
    let (mut test, handle, downloads) = compact_test_form();
    test.simulate_keystrokes(handle, "e d i t");
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "ctrl-k");
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        assert!(window.has_active_dialog(cx))
    })
    .unwrap();
    test.simulate_keystrokes(handle, "l i b r a r y");
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "enter");
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        assert!(!window.has_active_dialog(cx));
        let d = downloads.read(cx);
        assert_eq!(d.navigation.section, Section::Library);
        assert_eq!(d.url.read(cx).value().as_ref(), "edit");
        assert!(d.submission.is_none());
    })
    .unwrap();
}

#[test]
fn resizing_and_changing_scale_keeps_the_url_editable_and_the_catalog_reachable() {
    let (mut test, handle, downloads) = compact_test_form();
    test.simulate_keystrokes(handle, "w i d e");
    for (width, height, scale) in [
        (560., 480., 1.),
        (800., 550., 1.25),
        (1180., 780., 1.5),
        (1366., 768., 2.),
        (800., 550., 1.),
    ] {
        test.simulate_window_resize(handle, size(px(width), px(height)));
        test.simulate_window_scale_factor_change(handle, scale);
        paint(&mut test, handle);
        test.update_window(handle, |_, window, cx| {
            let d = downloads.read(cx);
            assert!(d.url.read(cx).focus_handle(cx).is_focused(window));
            assert_eq!(d.url.read(cx).value().as_ref(), "wide");
        })
        .unwrap();
    }
    test.simulate_keystrokes(handle, "escape");
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        assert!(downloads.read(cx).list_focus.is_focused(window))
    })
    .unwrap();
}

#[test]
fn close_prompt_explains_active_downloads_and_accepts_escape_before_exiting() {
    use gpui::VisualTestContext;
    let (mut test, handle, downloads) = test_window("invalid/drop-test".into(), 560., 480.);
    test.activate_accessibility(handle);
    let mut window = VisualTestContext::from_window(handle, &test);
    paint(&mut test, handle);
    assert!(window.simulate_close(), "idle clients close directly");
    for lang in Language::ALL {
        test.update_window(handle, |_, window, cx| {
            downloads.update(cx, |d, cx| {
                d.set_language(lang, window, cx);
                d.view.snapshot.catalog.active = 1;
            })
        })
        .unwrap();
        assert!(!window.simulate_close());
        assert!(!window.simulate_close(), "do not stack prompts");
        paint(&mut test, handle);
        let nodes = test.take_accessibility_update(handle).unwrap().nodes;
        let scale = test
            .update_window(handle, |_, w, _| f64::from(w.scale_factor()))
            .unwrap();
        for key in [
            "appearance-close-info",
            "appearance-stay",
            "appearance-close-remember",
            "appearance-close-now",
        ] {
            let label = super::ftext(lang, key);
            let rect = nodes
                .iter()
                .find_map(|(_, n)| (n.label() == Some(&label)).then(|| n.bounds()).flatten())
                .unwrap_or_else(|| panic!("{lang:?}: missing {key}"));
            assert!(
                rect.x0 >= 0.
                    && rect.y0 >= 0.
                    && rect.x1 <= 560. * scale
                    && rect.y1 <= 480. * scale,
                "{lang:?} {key} {rect:?}"
            );
        }
        test.simulate_keystrokes(handle, "escape");
        paint(&mut test, handle);
        test.read(|cx| assert!(!downloads.read(cx).appearance.prompt));
    }
    test.update_window(handle, |_, _, cx| {
        downloads.update(cx, |d, _| {
            d.view.snapshot.catalog.active = 2;
            d.view.snapshot.appearance.confirm_exit = false;
        });
    })
    .unwrap();
    assert!(
        window.simulate_close(),
        "the user has opted out of confirmation"
    );
}

#[test]
#[ignore = "requires scripts/drop-live-smoke.mjs and one active disposable transfer"]
fn native_appearance_changes_share_the_profile_and_close_only_the_client() {
    let (profile, live) = qa_profile();
    assert!(live && std::env::var("LIQUID_APPEARANCE_QA").as_deref() == Ok("1"));
    let (mut test, handle, downloads) = test_window(profile, 1180., 1050.);
    let mut window = gpui::VisualTestContext::from_window(handle, &test);
    let refresh = |test: &mut TestAppContext| {
        test.update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| d.refresh(w, cx));
        })
        .unwrap();
    };
    let deadline = Instant::now() + Duration::from_secs(14);
    test.activate_accessibility(handle);
    loop {
        refresh(&mut test);
        if test.read(|cx| {
            let d = downloads.read(cx);
            d.view.snapshot_current() && d.view.snapshot.has_running_jobs()
        }) {
            break;
        }
        assert!(Instant::now() < deadline, "waiting for an active download");
        std::thread::sleep(Duration::from_millis(20));
    }
    test.read(|cx| {
        assert_eq!(
            downloads.read(cx).view.snapshot.appearance,
            Default::default()
        )
    });
    click_button(
        &mut test,
        handle,
        &super::dtext(Language::En, "downloads-gui-settings-shortcut"),
    );
    click_button(&mut test, handle, "Compact list · Off");
    loop {
        refresh(&mut test);
        if test.read(|cx| downloads.read(cx).view.snapshot.appearance.compact) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "waiting for compact list confirmation"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!window.simulate_close());
    click_button(
        &mut test,
        handle,
        &super::ftext(Language::En, "appearance-close-remember"),
    );
    while test.windows().contains(&handle) {
        assert!(Instant::now() < deadline, "waiting for close confirmation");
        refresh(&mut test);
        test.run_until_parked();
        std::thread::sleep(Duration::from_millis(20));
    }
    test.read(|cx| {
        let d = downloads.read(cx);
        assert_eq!(
            d.view.snapshot.appearance,
            liquid_protocol::Appearance {
                revision: 2,
                compact: true,
                confirm_exit: false,
            }
        );
    });
}
