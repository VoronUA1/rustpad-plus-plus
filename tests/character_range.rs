use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, Focusable, TestAppContext, VisualTestContext};

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "xş\n🙂a".into(), false, w, cx);
        pad.dispatch("FORMAT_TODOS", w, cx);
        pad.highlight(0..0, cx);
        pad.dispatch("SEARCH_FINDCHARINRANGE", w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn direction_wrap_and_unicode_selections(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    for (keys, expected, caret) in [
        ("enter", 1..3, 3),
        ("enter", 4..8, 8),
        ("enter", 4..8, 8),
        ("alt-p enter", 1..3, 3),
        ("alt-u enter", 1..3, 1),
        ("enter", 4..8, 4),
        ("alt-a enter", 3..4, 3),
        ("enter", 0..1, 0),
        ("enter", 8..9, 8),
    ] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(pad.dialog, "range");
            assert_eq!(pad.input().read(cx).selected_range(), expected, "{keys}");
            assert_eq!(pad.input().read(cx).cursor(), caret);
        });
    }
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(pad.input().read(cx).value().as_str(), "xş\n🙂a");
    });
}

#[gpui_kit::test]
fn custom_byte_bounds_and_invalid_input(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    for (keys, expected, error) in [
        ("alt-r 2 5 6 tab 2 5 5 enter", 0..0, true),
        ("9 0 tab 1 3 enter", 0..0, true),
        ("1 3 tab shift-tab enter", 3..4, false),
        ("alt-r 1 5 9 tab 1 5 9 enter", 4..8, false),
        ("enter", 4..8, true),
    ] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(!pad.message.is_empty(), error, "{keys}");
            assert_eq!(pad.input().read(cx).selected_range(), expected, "{keys}");
        });
    }
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("SEARCH_FINDCHARINRANGE", w, cx);
        assert_eq!(pad.character_range.fields[0].read(cx).value().as_str(), "159");
    });
}

#[gpui_kit::test]
fn closing_and_reopening_cancels_background_selection(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.answer("ok", w, cx);
        pad.cancel(w, cx);
        pad.dispatch("SEARCH_FINDCHARINRANGE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).selected_range(), 0..0));
}
