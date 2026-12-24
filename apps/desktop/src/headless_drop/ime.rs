//! Exercise the painted GPUI editor, its clear action and the Windows message
//! adapter. No operating-system IME or candidate UI runs.
use super::super::{Arg, Language, fformat};
use super::{click_button, compact_test_form, paint, test_window};
use gpui::{AppContext as _, Focusable as _, accesskit::Role};

#[path = "../../../../vendor/gpui-pre-windows/src/events/ime.rs"]
mod composition;

#[test]
fn clear_action_stays_beside_the_editor_and_out_of_the_tab_sequence() {
    let (mut test, handle, downloads) = compact_test_form();
    test.activate_accessibility(handle);
    for lang in [Language::En, Language::Ar] {
        test.update_window(handle, |_, window, cx| {
            downloads.update(cx, |form, cx| {
                form.set_language(lang, window, cx);
                form.url.update(cx, |input, cx| {
                    input.set_value("https://fixture.invalid/資料", window, cx);
                    input.focus(window, cx);
                });
                cx.notify();
            });
        })
        .unwrap();
        paint(&mut test, handle);
        let label = fformat(
            lang,
            "forms-gui-clear-field",
            &[("field", Arg::Text("URL"))],
        );
        let tree = test.take_accessibility_update(handle).unwrap();
        let node = |role, label: &str| {
            tree.nodes
                .iter()
                .find(|(_, node)| node.role() == role && node.label() == Some(label))
                .unwrap_or_else(|| panic!("missing {role:?} {label}"))
        };
        let (field_id, field) = node(Role::UrlInput, "URL");
        let (clear_id, clear) = node(Role::Button, &label);
        assert!(tree.nodes.iter().any(|(_, group)| {
            group.role() == Role::Group
                && group.children().contains(field_id)
                && group.children().contains(clear_id)
        }));
        let (field, clear) = (field.bounds().unwrap(), clear.bounds().unwrap());
        if lang.is_rtl() {
            assert!(clear.x1 <= field.x0);
        } else {
            assert!(field.x1 <= clear.x0);
        }
        test.simulate_keystrokes(handle, "tab");
        test.update_window(handle, |_, window, cx| {
            let form = downloads.read(cx);
            assert!(
                form.destination
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            );
        })
        .unwrap();
        click_button(&mut test, handle, &label);
        test.update_window(handle, |_, window, cx| {
            let form = downloads.read(cx);
            assert!(form.url.read(cx).value().is_empty());
            assert!(form.url.read(cx).focus_handle(cx).is_focused(window));
            assert!(form.submission.is_none());
        })
        .unwrap();
        let tree = test.take_accessibility_update(handle).unwrap();
        assert!(!tree.nodes.iter().any(|(_, node)| {
            node.role() == Role::Button && node.label() == Some(label.as_str())
        }));
    }
}

#[test]
fn clearing_the_reference_keeps_the_url_and_refocuses_the_hash_field() {
    let (mut test, handle, downloads) = test_window("invalid/drop-test".into(), 1180., 980.);
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "ctrl-n");
    let url = "https://fixture.invalid/resource";
    test.update_window(handle, |_, window, cx| {
        downloads.update(cx, |form, cx| {
            form.show_reference = true;
            form.url
                .update(cx, |field, cx| field.set_value(url, window, cx));
            form.expected_sha256
                .update(cx, |field, cx| field.focus(window, cx));
            cx.notify();
        });
    })
    .unwrap();
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "a b c d");
    let label = fformat(
        Language::En,
        "forms-gui-clear-field",
        &[("field", Arg::Text("SHA-256"))],
    );
    click_button(&mut test, handle, &label);
    test.update_window(handle, |_, window, cx| {
        let form = downloads.read(cx);
        let hash = form.expected_sha256.read(cx);
        assert!(hash.value().is_empty() && hash.focus_handle(cx).is_focused(window));
        assert_eq!(form.url.read(cx).value().as_ref(), url);
        assert!(form.submission.is_none());
    })
    .unwrap();
}

#[test]
fn both_search_fields_keep_their_frame_focus_and_value_when_the_clear_action_changes() {
    use super::super::dtext;
    use gpui::accesskit::{Rect, TreeUpdate};

    fn frame(tree: &TreeUpdate, label: &str, value: &str) -> Rect {
        let (id, field) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::TextInput && node.label() == Some(label))
            .expect("search field");
        assert_eq!(tree.focus, *id, "{label}");
        assert_eq!(field.value(), Some(value));
        #[cfg(target_os = "linux")]
        {
            assert_eq!(field.children().len(), 1);
            let (_, run) = tree
                .nodes
                .iter()
                .find(|(id, _)| *id == field.children()[0])
                .unwrap();
            assert_eq!(run.role(), Role::TextRun);
            assert_eq!(run.value(), Some(value));
        }
        let (_, group) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::Group && node.children().contains(id))
            .expect("search group");
        // Downloads includes the submit button in the search frame.
        // Library has a separate refresh action outside it.
        let has_submit = label == dtext(Language::En, "downloads-gui-search-accessible");
        let search = dtext(Language::En, "downloads-gui-search");
        let submit_count = tree
            .nodes
            .iter()
            .filter(|(id, node)| {
                group.children().contains(id)
                    && node.role() == Role::Button
                    && node.label() == Some(search.as_str())
            })
            .count();
        assert_eq!(submit_count, usize::from(has_submit));
        assert_eq!(
            group.children().len(),
            1 + submit_count + usize::from(!value.is_empty())
        );
        group.bounds().expect("search frame")
    }

    let (mut test, handle, _downloads) = test_window("invalid/drop-test".into(), 1180., 780.);
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    let search = dtext(Language::En, "downloads-gui-search");
    let clear = fformat(
        Language::En,
        "forms-gui-clear-field",
        &[("field", Arg::Text(&search))],
    );
    for key in [
        "downloads-gui-search-accessible",
        "library-gui-search-label",
    ] {
        if key == "library-gui-search-label" {
            test.simulate_keystrokes(handle, "ctrl-shift-l");
            paint(&mut test, handle);
        }
        let label = dtext(Language::En, key);
        test.simulate_keystrokes(handle, "ctrl-f");
        paint(&mut test, handle);
        paint(&mut test, handle);
        let empty = frame(&test.take_accessibility_update(handle).unwrap(), &label, "");
        test.simulate_keystrokes(handle, "q x");
        paint(&mut test, handle);
        let filled = frame(
            &test.take_accessibility_update(handle).unwrap(),
            &label,
            "qx",
        );
        assert_eq!(
            filled, empty,
            "clear action must fit inside the original frame"
        );
        click_button(&mut test, handle, &clear);
        let cleared = frame(&test.take_accessibility_update(handle).unwrap(), &label, "");
        assert_eq!(cleared, empty);
    }
}

#[test]
fn imm_accepts_only_complete_bounded_utf16_copies() {
    use composition::read_text;

    for n in [i32::MIN, -2, -1, 1, 3, 131_074, i32::MAX] {
        assert_eq!(read_text(n, |_| panic!("invalid size {n}")), None);
    }
    assert_eq!(read_text(0, |_| unreachable!()).as_deref(), Some(""));
    for copied in [-2, -1, 0, 1, 2, 3, 6] {
        assert_eq!(read_text(4, |_| copied), None);
    }
    for invalid in [0xd800, 0xdc00] {
        assert_eq!(
            read_text(2, |buf| {
                buf[0] = invalid;
                2
            }),
            None
        );
    }
    let word = "𠮷野家😀";
    let utf16: Vec<_> = word.encode_utf16().collect();
    let bytes = (utf16.len() * 2) as i32;
    assert_eq!(
        read_text(bytes, |buf| {
            buf.copy_from_slice(&utf16);
            bytes
        })
        .as_deref(),
        Some(word)
    );
    assert_eq!(read_text(131_072, |_| 131_072).unwrap().len(), 65_536);
}

#[test]
fn imm_cursor_stays_on_a_utf16_boundary_beside_unconverted_input() {
    use composition::read_cursor;

    let word = "日😀한";
    for (cursor, attrs) in [
        (-2, 4),
        (-1, 4),
        (0, -2),
        (0, -1),
        (0, 0),
        (0, 1),
        (0, 5),
        (0, i32::MAX),
        (2, 4),
        (5, 4),
        (i32::MAX, 4),
    ] {
        assert_eq!(
            read_cursor(word, cursor, attrs, 0, |_| panic!(
                "invalid count or position"
            )),
            None
        );
    }
    for copied in [-2, -1, 0, 3, 5] {
        assert_eq!(read_cursor(word, 1, 4, 0, |_| copied), None);
    }
    for (cursor, expected) in [(0, None), (1, Some(1)), (3, Some(3)), (4, None)] {
        assert_eq!(
            read_cursor(word, cursor, 4, 0, |attrs| {
                attrs.copy_from_slice(&[2, 0, 0, 2]);
                4
            }),
            expected
        );
    }
}

#[test]
fn commit_next_preedit_and_late_cancel_follow_the_painted_field() {
    use composition::{apply, cancel};

    let (mut test, handle, downloads) = compact_test_form();
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    let prefix = "https://fixture.invalid/😀/";
    let start = prefix.encode_utf16().count();
    test.with_input_handler(handle, |input| {
        input.replace_text_in_range(None, prefix);
        apply(input, None, Some("にほん"), Some(1));
        assert_eq!(input.marked_text_range(), Some(start..start + 3));
        assert_eq!(
            input.selected_text_range(false).unwrap().range,
            start + 1..start + 1
        );
        apply(input, Some("日本"), Some("𠮷野"), Some(2));
        assert_eq!(input.marked_text_range(), Some(start + 2..start + 5));
        assert_eq!(
            input.selected_text_range(false).unwrap().range,
            start + 4..start + 4
        );
        apply(input, Some("語"), Some(""), None);
        assert!(input.marked_text_range().is_none());
    })
    .expect("focused URL handler");
    let url = format!("{prefix}日本語");
    paint(&mut test, handle);
    let tree = test.take_accessibility_update(handle).unwrap();
    let (_, field) = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
    assert_eq!(field.role(), Role::UrlInput);
    assert_eq!(field.value(), Some(url.as_str()));

    test.simulate_keystrokes(handle, "tab");
    paint(&mut test, handle);
    let path = r"C:\資料\ملف ٢😀.zip";
    test.with_input_handler(handle, |input| {
        input.replace_text_in_range(None, path);
    })
    .expect("Tab reaches destination");
    test.simulate_keystrokes(handle, "ctrl-a");
    paint(&mut test, handle);
    test.with_input_handler(handle, |input| {
        let selection = 0..path.encode_utf16().count();
        cancel(input);
        apply(input, None, Some(""), None);
        apply(input, Some(""), None, None);
        let selected = input.selected_text_range(false).unwrap();
        assert_eq!(selected.range, selection);
        let active = if selected.reversed {
            selection.start
        } else {
            selection.end
        };
        let caret = input
            .bounds_for_range(active..active)
            .expect("caret bounds");
        assert_eq!(input.ime_candidate_bounds(), Some(caret));
        assert_eq!(
            input.text_for_range(selection, &mut None).as_deref(),
            Some(path)
        );
        apply(input, None, Some("ㅎ"), None);
        apply(input, None, Some("한"), None);
        apply(input, Some("한국어"), None, None);
        assert!(input.marked_text_range().is_none());
        assert_eq!(
            input.text_for_range(0..3, &mut None).as_deref(),
            Some("한국어")
        );
    })
    .unwrap();
    test.simulate_keystrokes(handle, "ctrl-z");
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        let form = downloads.read(cx);
        assert!(
            form.destination
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
        assert_eq!(form.url.read(cx).value().as_ref(), url);
        assert_eq!(form.destination.read(cx).value().as_ref(), path);
        assert!(form.submission.is_none());
    })
    .unwrap();
    test.with_input_handler(handle, |input| {
        assert_eq!(
            input.selected_text_range(false).unwrap().range,
            0..path.encode_utf16().count()
        );
    })
    .unwrap();
}

#[test]
fn cancel_removes_only_the_mark_and_preserves_bidi_graphemes() {
    use composition::{apply, cancel};

    let (mut test, handle, downloads) = compact_test_form();
    paint(&mut test, handle);
    let prefix = "https://fixture.invalid/文/مُ";
    test.with_input_handler(handle, |input| {
        input.replace_text_in_range(None, prefix);
        apply(input, None, Some("zhong"), None);
        apply(input, None, Some("中文"), None);
    })
    .unwrap();
    paint(&mut test, handle);
    test.with_input_handler(handle, |input| {
        let mark = input.marked_text_range().expect("paint preserves preedit");
        assert_eq!(
            input.text_for_range(mark, &mut None).as_deref(),
            Some("中文")
        );
        let bounds = input.ime_candidate_bounds().expect("IME anchor");
        assert!(bounds.origin.x.as_f32().is_finite() && bounds.origin.y.as_f32().is_finite());
        cancel(input);
        cancel(input);
        assert!(input.marked_text_range().is_none());
    })
    .unwrap();
    test.read(|cx| assert_eq!(downloads.read(cx).url.read(cx).value().as_ref(), prefix));
    test.simulate_keystrokes(handle, "backspace");
    test.read(|cx| {
        let form = downloads.read(cx);
        assert_eq!(
            form.url.read(cx).value().as_ref(),
            "https://fixture.invalid/文/"
        );
        assert!(form.submission.is_none());
    });
}

#[test]
fn enter_and_escape_edit_the_preedit_before_the_form() {
    use gpui_kit::component::input::InputEvent;
    use std::{cell::Cell, rc::Rc};

    let (mut test, handle, downloads) = compact_test_form();
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "tab");
    paint(&mut test, handle);
    let enters = Rc::new(Cell::new(0));
    let _subscription = test.update(|cx| {
        let field = downloads.read(cx).destination.clone();
        let enters = enters.clone();
        cx.subscribe(&field, move |_, event: &InputEvent, _| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                enters.set(enters.get() + 1);
            }
        })
    });
    test.with_input_handler(handle, |input| {
        input.replace_text_in_range(None, "save-");
        composition::apply(input, None, Some("かな"), None);
    })
    .unwrap();
    test.simulate_keystrokes(handle, "enter");
    assert_eq!(enters.get(), 0, "candidate confirmation leaked into Add");
    test.with_input_handler(handle, |input| {
        assert!(input.marked_text_range().is_some());
        composition::apply(input, Some("仮名"), None, None);
        composition::apply(input, None, Some("あ"), None);
    })
    .unwrap();
    test.simulate_keystrokes(handle, "escape");
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        let form = downloads.read(cx);
        assert!(form.compact_form_open && form.submission.is_none());
        assert!(
            form.destination
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
        assert_eq!(form.destination.read(cx).value().as_ref(), "save-仮名");
    })
    .unwrap();
    test.simulate_keystrokes(handle, "enter");
    assert_eq!(enters.get(), 1, "normal Enter must still reach Add");
}

#[cfg(target_os = "windows")]
#[test]
fn changing_editor_closes_the_previous_mark_before_the_next_keystroke() {
    let (mut test, handle, downloads) = compact_test_form();
    // The test platform starts inactive. GPUI delivers blur notifications
    // only for windows it considers active, even when an editor has focus.
    test.update_window(handle, |_, window, _| window.activate_window())
        .unwrap();
    test.run_until_parked();
    paint(&mut test, handle);
    test.update_window(handle, |_, window, cx| {
        assert!(window.is_window_active());
        assert!(
            downloads
                .read(cx)
                .url
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        );
    })
    .unwrap();
    test.with_input_handler(handle, |input| {
        composition::apply(input, None, Some("資料"), None);
    })
    .unwrap();
    test.simulate_keystrokes(handle, "tab");
    paint(&mut test, handle);
    test.read(|cx| assert!(downloads.read(cx).add_draft_edited));
    test.simulate_keystrokes(handle, "x shift-tab");
    paint(&mut test, handle);
    test.with_input_handler(handle, |input| {
        assert!(input.marked_text_range().is_none());
        composition::cancel(input);
    })
    .unwrap();
    test.simulate_keystrokes(handle, "end y");
    test.read(|cx| {
        let form = downloads.read(cx);
        assert_eq!(form.url.read(cx).value().as_ref(), "資料y");
        assert_eq!(form.destination.read(cx).value().as_ref(), "x");
    });
    test.simulate_keystrokes(handle, "ctrl-z");
    test.read(|cx| assert_eq!(downloads.read(cx).url.read(cx).value().as_ref(), "資料"));
}

#[test]
fn painted_caret_tracks_the_interior_utf16_position_of_an_ime_mark() {
    let (mut test, handle, downloads) = compact_test_form();
    paint(&mut test, handle);
    let prefix = "A😀";
    let word = "日😀本";
    test.with_input_handler(handle, |input| input.replace_text_in_range(None, prefix))
        .unwrap();
    for (pos, before) in [(1, "日"), (3, "日😀"), (0, ""), (4, word)] {
        test.with_input_handler(handle, |input| {
            composition::apply(input, None, Some(word), Some(pos));
        })
        .unwrap();
        paint(&mut test, handle);
        let caret = test
            .with_input_handler(handle, |input| {
                let offset = prefix.encode_utf16().count() + pos;
                assert_eq!(
                    input.selected_text_range(false).unwrap().range,
                    offset..offset
                );
                input
                    .bounds_for_range(offset..offset)
                    .expect("caret")
                    .origin
                    .x
            })
            .unwrap();
        test.read(|cx| {
            let field = downloads.read(cx).url.read(cx);
            let painted = field.cursor_layout().expect("painted cursor").0.origin.x;
            assert_eq!(painted, caret, "preedit offset {pos}");
            assert_eq!(field.cursor(), prefix.len() + before.len());
        });
    }
}
