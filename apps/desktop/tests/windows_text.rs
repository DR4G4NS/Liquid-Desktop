//! Use the native Windows DirectWrite implementation on an OLE-enabled thread.
//! The headless TestPlatform intentionally supplies a synthetic text system.
#![cfg(target_os = "windows")]

use gpui_kit::{
    Font, FontRun, LineLayout, TextRun, TextSystem, WindowTextSystem, platform, point, px,
};
use std::sync::Arc;

#[test]
fn directwrite_preserves_logical_indices_and_paints_arabic_in_visual_order() {
    let host = platform::current_platform(false);
    let system = host.text_system();
    let font = Font {
        family: "Segoe UI".into(),
        ..Font::default()
    };
    let font_id = system.font_id(&font).expect("Windows UI typeface");
    let layout = |text: &str| {
        let line = system.layout_line(
            text,
            px(17.),
            &[FontRun {
                font_id,
                len: text.len(),
            }],
        );
        assert_eq!(line.len, text.len());
        assert!(line.width > px(0.) && line.width.as_f32().is_finite());
        assert!(
            line.runs
                .iter()
                .flat_map(|r| &r.glyphs)
                .all(|g| text.is_char_boundary(g.index) && g.position.x.as_f32().is_finite())
        );
        line
    };
    let visual = |line: &LineLayout| {
        let mut glyphs: Vec<_> = line.runs.iter().flat_map(|r| &r.glyphs).collect();
        glyphs.sort_by_key(|g| g.position.x);
        glyphs.into_iter().map(|g| g.index).collect::<Vec<_>>()
    };
    let latin = layout("file");
    assert!(visual(&latin).is_sorted());
    let pure = layout("كتب");
    assert_eq!(visual(&pure), [4, 2, 0]);
    for sample in ["س", "كتب", "مرحبا"] {
        let line = layout(sample);
        assert!((line.x_for_index(0) - line.width).abs() < px(0.01));
        assert!(line.x_for_index(sample.len()).abs() < px(0.01));
        for index in sample.char_indices().map(|(i, _)| i).chain([sample.len()]) {
            assert_eq!(line.closest_index_for_x(line.x_for_index(index)), index);
        }
        assert_eq!(line.closest_index_for_x(px(-1.)), sample.len());
        assert_eq!(line.closest_index_for_x(line.width + px(1.)), 0);
    }
    let (first, rest) = pure.split_at(2);
    assert_eq!(visual(&first), [0]);
    assert_eq!(visual(&rest), [2, 0]);
    assert!((first.width + rest.width - pure.width).abs() < px(0.01));
    assert!((first.x_for_index(0) - first.width).abs() < px(0.01));
    assert!(rest.x_for_index(4).abs() < px(0.01));
    let mixed = layout("x كتب 42.zip");
    let positions = visual(&mixed);
    let at = |index| positions.iter().position(|n| *n == index).unwrap();
    assert!(
        at(0) < at(6) && at(6) < at(4) && at(4) < at(2),
        "{positions:?}"
    );
    assert!(at(9) < at(10) && at(10) < at(12), "{positions:?}");
    let arabic_digits = visual(&layout("ملف 42"));
    assert_eq!(arabic_digits, [7, 8, 6, 4, 2, 0]);
    let astral = "文😀 ملف 12";
    let indices = visual(&layout(astral));
    for (index, _) in astral.char_indices().filter(|(_, ch)| ch.is_ascii_digit()) {
        assert!(indices.contains(&index), "{indices:?}");
    }
    assert!(latin.bidi_clusters.is_none());
    let selected = mixed.bidi_selection(0..4).unwrap();
    assert_eq!(
        selected.len(),
        2,
        "disjoint selection around the RTL boundary"
    );
    let selected = pure.bidi_selection(0..pure.len).unwrap();
    assert_eq!(selected.len(), 1);
    assert!((selected[0].end - selected[0].start - pure.width).abs() < px(0.01));
    let single = layout("مُلف");
    for c in single.bidi_clusters.as_deref().unwrap() {
        let center = (c.leading + c.trailing) / 2.;
        if (c.leading - c.trailing).abs() > px(0.01) {
            assert_eq!(single.index_for_x(center), Some(c.start));
        }
    }
    let window = WindowTextSystem::new(Arc::new(TextSystem::new(system)));
    let phrase = "ملف جديد في مجلد خاص";
    let style = [TextRun {
        len: phrase.len(),
        font,
        ..Default::default()
    }];
    let shape = |clamp| {
        window
            .shape_text(phrase.into(), px(17.), &style, Some(px(55.)), clamp)
            .unwrap()
            .remove(0)
    };
    let wrapped = shape(None);
    let height = px(22.);
    assert!(wrapped.wrap_boundaries().len() >= 2);
    assert_eq!(wrapped.position_for_index(0, height).unwrap().y, px(0.));
    assert!(wrapped.position_for_index(0, height).unwrap().x <= px(55.01));
    let last = wrapped.position_for_index(phrase.len(), height).unwrap();
    assert_eq!(last.y, height * wrapped.wrap_boundaries().len());
    assert!(last.x.abs() < px(0.01));
    let mut prior_y = px(0.);
    for (i, _) in phrase.char_indices() {
        let pos = wrapped.position_for_index(i, height).unwrap();
        assert!(
            pos.y >= prior_y && pos.x >= px(-0.01) && pos.x <= px(55.01),
            "{i}: {pos:?}"
        );
        let probe = point(pos.x - px(0.01), pos.y + px(1.));
        assert_eq!(
            wrapped.closest_index_for_position(probe, height),
            Ok(i),
            "{i}: {pos:?}"
        );
        prior_y = pos.y;
    }
    assert!(shape(Some(1)).wrap_boundaries().is_empty());
    assert_eq!(shape(Some(2)).wrap_boundaries().len(), 1);
}
