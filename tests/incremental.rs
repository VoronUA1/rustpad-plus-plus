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
        pad.query.find = "regular".into();
        pad.query.regex = true;
        pad.replace(0..0, "π foo fOo foo".into(), false, w, cx);
        pad.highlight(3..6, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-alt-i");
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn incremental_shortcuts_move_wrap_and_return_focus(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert!(pad.incremental.visible);
        assert!(pad.incremental.field.read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(pad.incremental.field.read(cx).value().as_str(), "foo");
        assert_eq!(pad.incremental.status, "1/3");
    });
    for (key, expected, status) in [
        ("enter", 7..10, "2/3"),
        ("f3", 11..14, "3/3"),
        ("ctrl-alt-i", 3..6, "1/3 - Reached end of page, continued from top"),
        ("shift-enter", 11..14, "3/3 - Reached top of page, continued from bottom"),
        ("shift-f3", 7..10, "2/3"),
    ] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(pad.input().read(cx).selected_range(), expected);
            assert_eq!(pad.incremental.status, status);
        });
    }
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.incremental.visible);
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
        assert_eq!(pad.query.find, "regular");
        assert!(pad.query.regex);
    });
}

#[gpui_kit::test]
fn typing_replaces_selected_query_without_editing_document(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    cx.simulate_keystrokes("f o");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.incremental.field.read(cx).value().as_str(), "fo");
        assert_eq!(pad.incremental.status, "1/3");
        assert_eq!(pad.input().read(cx).selected_range(), 3..5);
        assert_eq!(pad.input().read(cx).value().as_str(), "π foo fOo foo");
    });
}

#[gpui_kit::test]
fn incremental_live_options_and_empty_input(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.incremental_action("INC_MATCH_CASE", w, cx);
        pad.incremental_action("INC_HIGHLIGHT", w, cx);
        pad.incremental_action("INC_TOP", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.settings.enabled("INC_TOP"));
        assert_eq!(pad.doc().incremental.get_ranges(cx), [3..6, 11..14]);
        assert_eq!(pad.incremental.status, "1/2");
        pad.incremental_action("INC_COUNT", w, cx);
        assert!(pad.incremental.status.is_empty());
        pad.incremental.field.update(cx, |i, cx| i.set_value("missing", w, cx));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.incremental.missing);
        assert_eq!(pad.incremental.status, "Phrase not found");
        assert!(pad.doc().incremental.get_ranges(cx).is_empty());
        pad.incremental.field.update(cx, |i, cx| i.set_value("", w, cx));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.incremental.status.is_empty());
        assert!(!pad.incremental.missing);
        assert_eq!(pad.input().read(cx).value().as_str(), "π foo fOo foo");
    });
}

#[gpui_kit::test]
fn changing_tabs_and_cancelling_drops_stale_incremental_requests(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.incremental_action("INC_HIGHLIGHT", w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "foo".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.docs[0].incremental.get_ranges(cx).is_empty());
        assert_eq!(pad.incremental.status, "1/1 - Reached end of page, continued from top");
        assert_eq!(pad.input().read(cx).selected_range(), 3..3);
        pad.incremental.field.update(cx, |i, cx| i.set_value("f", w, cx));
        pad.incremental_action("INC_NEXT", w, cx);
        pad.incremental_action("INC_CLOSE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(!pad.incremental.visible);
        assert!(pad.doc().incremental.get_ranges(cx).is_empty());
        assert_eq!(pad.input().read(cx).selected_range(), 3..3);
    });
}
