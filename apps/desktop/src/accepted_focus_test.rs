//! Paint the real route and drive GPUI's key dispatcher. The local Add receipt
//! exercises selection/focus only; the invalid profile cannot run a transfer.
use super::{
    AddOutcome, AddSubmission, Downloads, Language, PauseJob, ResumeJob, Section, bind_keys,
};
use gpui::{
    AnyWindowHandle, AppContext, Context, Entity, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px,
    size,
};
use liquid_protocol::{StartMode, Uuid, library::AddAcceptance};
use std::{cell::RefCell, rc::Rc};

type Keys = Rc<RefCell<Vec<char>>>;
type Surface = (TestAppContext, AnyWindowHandle, Entity<Downloads>, Keys);

struct KeyboardProbe {
    downloads: Entity<Downloads>,
    keys: Keys,
}

impl Render for KeyboardProbe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = self.keys.clone();
        let r = self.keys.clone();
        // Capture only the resolved worker actions, not the key events. Escape
        // still executes the real Downloads handler. No Pause/Resume is sent.
        div()
            .size_full()
            .capture_action(move |_: &PauseJob, _, cx| {
                p.borrow_mut().push('p');
                cx.stop_propagation();
            })
            .capture_action(move |_: &ResumeJob, _, cx| {
                r.borrow_mut().push('r');
                cx.stop_propagation();
            })
            .child(self.downloads.clone())
    }
}

fn paint(test: &mut TestAppContext, handle: AnyWindowHandle) {
    test.update_window(handle, |_, w, cx| {
        w.draw(cx).clear(cx);
        w.simulate_next_frame(cx);
    })
    .unwrap();
    test.run_until_parked();
}

fn surface(width: f32, height: f32) -> Surface {
    liquid_i18n::initialize().unwrap();
    let mut test = TestAppContext::single();
    let keys = Rc::new(RefCell::new(Vec::new()));
    let (handle, host) = test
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
                |w, cx| {
                    let downloads = cx.new(|cx| {
                        Downloads::new("invalid/accept-focus-test".into(), Language::En, w, cx)
                    });
                    cx.new(|_| KeyboardProbe {
                        downloads,
                        keys: keys.clone(),
                    })
                },
            )
        })
        .unwrap();
    let downloads = test.read(|cx| host.read(cx).downloads.clone());
    test.activate_accessibility(handle);
    paint(&mut test, handle);
    paint(&mut test, handle);
    test.simulate_keystrokes(handle, "ctrl-n");
    paint(&mut test, handle);
    test.read(|cx| assert!(downloads.read(cx).compact_form_open));
    (test, handle, downloads, keys)
}

fn accept(d: &mut Downloads, w: &mut Window, cx: &mut Context<Downloads>) -> Uuid {
    let mut draft = AddSubmission::for_draft(
        "http://127.0.0.1/fixture.bin".into(),
        "fixture.bin".into(),
        None,
        Default::default(),
        StartMode::Immediate,
        None,
    );
    draft.pending_after = Some(10);
    let key = draft.idempotency_key;
    let id = Uuid::new_v4();
    d.submission = Some(draft);
    let mut ack = AddOutcome {
        completed_command: 10,
        idempotency_key: key,
        result: Ok(AddAcceptance::Job(id)),
    };
    assert!(
        !d.observe_add(&ack, w, cx),
        "an older receipt cannot move focus"
    );
    ack.completed_command = 11;
    assert!(d.observe_add(&ack, w, cx));
    cx.notify();
    id
}

fn semantic_focus(test: &mut TestAppContext, handle: AnyWindowHandle, wanted: &str) {
    let tree = test
        .take_accessibility_update(handle)
        .expect("painted accessible tree");
    let mut focused = tree.nodes.iter().filter(|(id, _)| id == &tree.focus);
    let (_, node) = focused.next().expect("one focused node");
    assert_eq!(node.author_id(), Some(wanted));
    assert!(focused.next().is_none());
}

#[test]
fn accepted_focus_routes_real_keys_through_the_compact_inspector_and_back_to_list() {
    for from_root in [false, true] {
        let (mut test, handle, downloads, keys) = surface(800., 550.);
        test.update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                if from_root {
                    d.root_focus.focus(w, cx);
                } else {
                    d.destination.read(cx).focus_handle(cx).focus(w, cx);
                }
            })
        })
        .unwrap();
        paint(&mut test, handle);
        test.update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                accept(d, w, cx);
            })
        })
        .unwrap();
        paint(&mut test, handle);
        paint(&mut test, handle);
        semantic_focus(&mut test, handle, "download-inspector");
        test.update_window(handle, |_, w, cx| {
            assert!(downloads.read(cx).inspector_focus.is_focused(w))
        })
        .unwrap();
        test.simulate_keystrokes(handle, "p r escape");
        paint(&mut test, handle);
        paint(&mut test, handle);
        semantic_focus(&mut test, handle, "download-list");
        test.update_window(handle, |_, w, cx| {
            let d = downloads.read(cx);
            assert!(!d.show_inspector && d.list_focus.is_focused(w));
        })
        .unwrap();
        test.simulate_keystrokes(handle, "p r");
        assert_eq!(&*keys.borrow(), &['p', 'r', 'p', 'r']);
    }
}

#[test]
fn accepted_focus_respects_a_split_view_and_another_active_section() {
    for (width, height, elsewhere) in [(1180., 780., false), (800., 550., true)] {
        let (mut test, handle, downloads, _) = surface(width, height);
        test.update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                if elsewhere {
                    d.visit_section(Section::Links, w, cx);
                } else {
                    d.destination.read(cx).focus_handle(cx).focus(w, cx);
                }
            })
        })
        .unwrap();
        paint(&mut test, handle);
        paint(&mut test, handle);
        let before = test
            .update_window(handle, |_, w, cx| w.focused(cx).expect("active focus"))
            .unwrap();
        test.update_window(handle, |_, w, cx| {
            downloads.update(cx, |d, cx| {
                accept(d, w, cx);
                assert!(d.accepted_focus.is_none());
            })
        })
        .unwrap();
        paint(&mut test, handle);
        paint(&mut test, handle);
        test.update_window(handle, |_, w, cx| {
            if elsewhere {
                assert_eq!(w.focused(cx).as_ref(), Some(&before));
            } else {
                assert!(!downloads.read(cx).compact_form_open);
                assert!(downloads.read(cx).list_focus.is_focused(w));
            }
            assert!(!downloads.read(cx).inspector_focus.is_focused(w));
        })
        .unwrap();
    }
}

#[test]
fn accepted_inputs_are_cleared_without_erasing_an_edit_made_after_submission() {
    for (value, expected) in [
        ("http://127.0.0.1/fixture.bin", ""),
        ("http://127.0.0.1/second.bin", "http://127.0.0.1/second.bin"),
    ] {
        let (mut test, handle, downloads, _) = surface(1180., 780.);
        test.update_window(handle, |_, window, cx| {
            downloads.update(cx, |d, cx| {
                d.url
                    .update(cx, |input, cx| input.set_value(value, window, cx));
                d.destination
                    .update(cx, |input, cx| input.set_value("fixture.bin", window, cx));
                accept(d, window, cx);
                assert_eq!(d.url.read(cx).value().as_ref(), expected);
                assert_eq!(
                    d.destination.read(cx).value().is_empty(),
                    expected.is_empty()
                );
            });
        })
        .unwrap();
        paint(&mut test, handle);
    }
}
