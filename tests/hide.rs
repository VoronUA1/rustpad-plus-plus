use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{TestAppContext, component::input::FoldRange};

#[gpui_kit::test]
fn hide_lines_preserves_edges_and_merges_adjacent_blocks(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        let text = "a\nb\nc\nd\ne\nf\ng";
        pad.replace(0..0, text.into(), false, w, cx);
        for offset in [0, 12] {
            pad.highlight(offset..offset, cx);
            pad.dispatch("VIEW_HIDELINES", w, cx);
            assert!(pad.input().read(cx).display_map().folded_ranges().is_empty());
        }
        for offset in [2, 6, 4] {
            pad.highlight(offset..offset, cx);
            pad.dispatch("VIEW_HIDELINES", w, cx);
        }
        let editor = pad.input();
        let map = editor.read(cx).display_map();
        assert_eq!(map.folded_ranges(), &[FoldRange::new(0, 4)]);
        assert!(!map.is_buffer_line_hidden(0));
        assert!(map.is_buffer_line_hidden(1));
        assert!(map.is_buffer_line_hidden(3));
        assert!(!map.is_buffer_line_hidden(4));
        pad.dispatch("VIEW_UNFOLDALL", w, cx);
        assert!(editor.read(cx).display_map().is_buffer_line_hidden(1));
        editor.update(cx, |i, cx| i.set_folded(0, false, cx));
        assert!(editor.read(cx).display_map().folded_ranges().is_empty());
        pad.highlight(0..text.len(), cx);
        pad.dispatch("VIEW_HIDELINES", w, cx);
        assert_eq!(editor.read(cx).display_map().folded_ranges(), &[FoldRange::new(0, 6)]);
        assert_eq!(editor.read(cx).value(), text);
        editor.update(cx, |i, cx| i.set_folded(0, false, cx));
        pad.highlight(4..4, cx);
    });
    cx.simulate_keystrokes("alt-h");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).display_map().folded_ranges(), &[FoldRange::new(1, 3)]);
    });
}

#[gpui_kit::test]
fn folding_uses_parent_and_preserves_other_levels(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "a\n  b\n    c\n  d\ne".into(), false, w, cx);
        pad.highlight(10..10, cx);
        let editor = pad.input();
        pad.dispatch("VIEW_FOLD_CURRENT", w, cx);
        assert!(editor.read(cx).display_map().is_folded_at(1));
        assert!(pad.option_active("CHECK_FOLDINGTOGGLE"));
        pad.toggle_option("CHECK_FOLDINGTOGGLE", w, cx);
        pad.dispatch("VIEW_FOLD_CURRENT", w, cx);
        assert!(!editor.read(cx).display_map().is_folded_at(1));
        pad.dispatch("VIEW_UNFOLD_CURRENT", w, cx);
        assert!(editor.read(cx).display_map().is_folded_at(1));
        pad.dispatch("VIEW_FOLD_1", w, cx);
        assert_eq!(editor.read(cx).display_map().folded_ranges().len(), 2);
        pad.dispatch("VIEW_UNFOLD_1", w, cx);
        assert_eq!(editor.read(cx).display_map().folded_ranges(), &[FoldRange::new(1, 3)]);
    });
}
