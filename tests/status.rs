use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Focusable, TestAppContext, point, px};

#[gpui_kit::test]
fn status_tracks_display_columns_physical_offsets_and_selection(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { tabs: 4, updates: false, ..Default::default() }, vec![], w, cx)
    });
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "a\n\tπ🙂".into(), false, w, cx);
        pad.dispatch("FORMAT_TODOS", w, cx);
        pad.highlight(9..9, cx);
        assert_eq!(pad.status_metrics(cx), ("length: 10    lines: 2".into(), "Ln: 2    Col: 7    Pos: 11".into()));
        pad.highlight(0..2, cx);
        assert!(pad.status_metrics(cx).1.ends_with("Sel: 3 | 1"));
        pad.dispatch("FORMAT_TOUNIX", w, cx);
        pad.highlight(0..9, cx);
        assert!(pad.status_metrics(cx).1.ends_with("Sel: 5 | 2"));
        pad.replace(0..9, "z".repeat(1200), false, w, cx);
        assert_eq!(pad.status_metrics(cx).0, "length: 1,200    lines: 1");
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.highlight(2..5, cx);
        assert!(pad.status_metrics(cx).1.ends_with("Sel: 3 | 1"));
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert!(pad.status_metrics(cx).1.ends_with("Pos: 1,201"));
    });
}

#[gpui_kit::test]
fn status_menus_share_commands_and_escape_closes_them(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    for (name, command) in
        [("Language", "LANG_TEXT"), ("Encoding", "FORMAT_UTF_8"), ("EOL Conversion", "FORMAT_TOUNIX")]
    {
        pad.update_in(cx, |pad, _, cx| {
            pad.status_menu(name, point(px(10.), px(320.)), cx);
            let items = &pad.menu.levels[0].0;
            assert!(items.iter().any(|item| item.id == command), "{name}");
        });
        cx.simulate_keystrokes("escape");
        pad.update_in(cx, |pad, _, _| assert!(pad.menu.levels.is_empty()));
    }
}

#[gpui_kit::test]
fn jump_shortcuts_respect_character_and_crlf_boundaries(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "a\nπ🙂".into(), false, w, cx);
        pad.dispatch("FORMAT_TODOS", w, cx);
        pad.highlight(0..0, cx);
    });
    cx.simulate_keystrokes("ctrl-g enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "goto");
        assert_eq!(pad.jump_limits(cx), (1, 2));
        assert!(pad.fields[0].read(cx).focus_handle(cx).is_focused(w));
    });
    cx.simulate_keystrokes("alt-o");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.jump_limits(cx), (0, 8)));
    for (key, expected) in [("2", 2), ("3", 2), ("4", 4), ("5", 4), ("6", 8), ("9", 8), ("0", 0)] {
        cx.simulate_keystrokes(&format!("{key} enter"));
        pad.update_in(cx, |pad, w, cx| {
            assert!(pad.dialog.is_empty());
            assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
            assert_eq!(pad.input().read(cx).cursor(), expected, "{key}");
        });
        cx.simulate_keystrokes("ctrl-g");
    }
    cx.simulate_keystrokes("alt-l 2 enter ctrl-g 1 escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(pad.input().read(cx).cursor(), 2);
    });
}
