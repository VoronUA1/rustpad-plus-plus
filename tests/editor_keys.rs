use crate::{
    editor::word,
    foundation::{Settings, catalog},
    state::{Pad, mapper::editor::COMMANDS},
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, component::input::Rope};

fn start<'a>(cx: &'a mut TestAppContext, text: &str) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, text.into(), false, w, cx);
        pad.highlight(0..0, cx)
    });
    cx.run_until_parked();
    (pad, cx)
}

#[test]
fn word_part_navigation_separates_acronyms_numbers_and_identifiers() {
    let text = Rope::from("HTTPServer42_abc+ışık");
    let mut index = 0;
    for expected in [4, 10, 12, 16, 17, 23, text.len()] {
        index = word::navigate(&text, index, "WORDPARTRIGHT", "");
        assert_eq!(index, expected);
    }
    for expected in [23, 17, 16, 13, 10, 4, 0] {
        index = word::navigate(&text, index, "WORDPARTLEFT", "");
        assert_eq!(index, expected);
    }
    assert_eq!(word::navigate(&text, 0, "WORDRIGHT", "+"), text.len());
}

#[gpui_kit::test]
fn mapper_exposes_editor_definitions_and_rebinds_native_arrows(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "aβc");
    pad.update_in(cx, |pad, w, cx| {
        pad.open_mapper(4, w, cx);
        let m = &pad.workspace.mapper;
        assert_eq!(m.visible.len(), 96);
        for (&index, &(name, _, _)) in m.visible.iter().zip(COMMANDS) {
            assert_eq!(m.rows[index].name, name)
        }
        pad.mapper_select("SCI_CHARRIGHT");
        pad.mapper_action("modify", w, cx);
    });
    cx.simulate_keystrokes("ctrl-alt-k enter escape right");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).cursor(), 0));
    cx.simulate_keystrokes("ctrl-alt-k ctrl-alt-k");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).cursor(), 3);
        pad.open_mapper(4, w, cx);
        pad.mapper_select("EDIT_UNDO");
        let m = &pad.workspace.mapper;
        let row = m.current().unwrap();
        assert_eq!(row.name, "SCI_UNDO");
        assert!(row.keys.iter().any(|s| s == "Alt+Backspace"));
        assert!(m.conflicts(&row.keys).is_empty());
    });
}

#[gpui_kit::test]
fn home_end_word_and_direction_follow_the_active_caret(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "  foo bar\n  βeta");
    for (key, expected) in [
        ("home", 2),
        ("home", 0),
        ("end", 9),
        ("ctrl-left", 6),
        ("ctrl-left", 2),
        ("ctrl-right", 6),
        ("ctrl-end", 17),
        ("home", 12),
    ] {
        cx.simulate_keystrokes(key);
        pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).cursor(), expected, "{key}"));
    }
    cx.simulate_keystrokes("ctrl-shift-right");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 12..17);
        pad.dispatch("SCI_SWAPMAINANCHORCARET", w, cx);
        assert_eq!(pad.input().read(cx).cursor(), 12);
    });
    cx.simulate_keystrokes("shift-home");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).selected_range(), 10..17));
}

#[gpui_kit::test]
fn unbound_editor_actions_operate_on_the_target_line_and_respect_read_only(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "first\nabc");
    pad.update_in(cx, |pad, w, cx| {
        pad.highlight(6..6, cx);
        pad.dispatch("SCI_DELETEBACKNOTLINE", w, cx);
        pad.dispatch("SCI_LINEDUPLICATE", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "first\nabc\nabc");
        assert_eq!(pad.input().read(cx).cursor(), 10);
        pad.select_ranges(vec![0..5, 6..9, 10..13], cx);
        pad.dispatch("SCI_ROTATESELECTION", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 6..9);
        pad.current().readonly = true;
        pad.dispatch("SCI_CLEARALL", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "first\nabc\nabc");
    });
}

#[gpui_kit::test]
fn key_picker_cancel_and_accept_do_not_dispatch_a_command(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx, "");
    pad.update_in(cx, |pad, w, cx| {
        pad.open_mapper(0, w, cx);
        pad.mapper_select("FILE_NEW");
        pad.answer("modify", w, cx);
    });
    cx.simulate_keystrokes("f4 down escape");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.workspace.mapper.edit.as_ref().unwrap().label(), "Ctrl+N"));
    cx.simulate_keystrokes("f4 k enter");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.mapper.edit.as_ref().unwrap().label(), "Ctrl+K");
        assert!(pad.settings.shortcuts.is_empty());
        assert_eq!(pad.docs.len(), 1);
    });
    cx.simulate_keystrokes("enter escape ctrl-k");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.docs.len(), 2));
}
