use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

fn names(pad: &Pad, right: bool) -> Vec<&str> {
    pad.view_tabs(right).into_iter().map(|idx| pad.docs[idx].name.as_str()).collect()
}

#[gpui_kit::test]
fn moving_tabs_keeps_separate_groups_and_activates_the_destination(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
        assert_eq!(pad.docs.len(), 1);
        assert!(pad.workspace.second.is_none());
        pad.blank(w, cx);
        pad.blank(w, cx);
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
        assert_eq!(names(pad, false), ["new 1", "new 2"]);
        assert_eq!(names(pad, true), ["new 3"]);
        assert!(pad.workspace.right_active);
        pad.blank(w, cx);
        pad.dispatch("VIEW_TAB_PREV", w, cx);
        assert_eq!(pad.doc().name, "new 3");
        pad.dispatch("VIEW_TAB_MOVEFORWARD", w, cx);
        assert_eq!(names(pad, true), ["new 4", "new 3"]);
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(pad.doc().name, "new 2");
        pad.dispatch("VIEW_TAB_NEXT", w, cx);
        assert_eq!(pad.doc().name, "new 1");
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
        assert_eq!(names(pad, true), ["new 4", "new 3", "new 1"]);
        assert_eq!(names(pad, false), ["new 2"]);
        pad.dispatch("PIN", w, cx);
        assert_eq!(names(pad, true), ["new 1", "new 4", "new 3"]);
        pad.dispatch("VIEW_TAB_END", w, cx);
        assert_eq!(pad.doc().name, "new 3");
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
        assert_eq!(names(pad, false), ["new 2", "new 3"]);
        assert_eq!(names(pad, true), ["new 1", "new 4"]);
    });
    cx.run_until_parked();
    let pos = point(px(38.), px(62.));
    cx.simulate_mouse_down(pos, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(pos, MouseButton::Left, Modifiers::default());
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.doc().name, "new 2");
        assert_eq!(pad.visible_doc(true).unwrap().name, "new 4");
    });
}

#[gpui_kit::test]
fn multiple_clones_share_changes_but_keep_their_own_selection_and_close_individually(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "one".into(), true, w, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
        pad.highlight(1..2, cx);
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
        pad.blank(w, cx);
        pad.replace(0..0, "two".into(), false, w, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        assert_eq!(names(pad, true), ["new 1", "new 2"]);
        assert_eq!(names(pad, false), ["new 1", "new 2"]);
        pad.dispatch("VIEW_TAB_START", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 1..2);
        pad.replace(0..3, "first".into(), false, w, cx);
        assert_eq!(pad.doc().input.read(cx).value(), "first");
        pad.dispatch("FILE_CLOSE", w, cx);
        assert!(pad.dialog.is_empty());
        assert_eq!(names(pad, true), ["new 2"]);
        pad.dispatch("FILE_CLOSE", w, cx);
        assert!(pad.workspace.second.is_none());
        assert_eq!(names(pad, false), ["new 1", "new 2"]);
        let session = pad.snapshot(cx);
        assert_eq!(session.tabs[0].draft.as_deref(), Some("first"));
        assert_eq!(session.tabs[1].draft.as_deref(), Some("two"));
        pad.dispatch("FILE_CLOSE", w, cx);
        assert_eq!(pad.dialog, "close");
    });
}

#[gpui_kit::test]
fn session_restores_both_tab_orders_selections_and_one_copy_of_each_draft(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "shared".into(), true, w, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.highlight(2..4, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "right".into(), false, w, cx);
        pad.dispatch("VIEW_TAB_MOVEBACKWARD", w, cx);
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "left".into(), false, w, cx);
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        pad.dispatch("VIEW_TAB_END", w, cx);
        let snapshot = pad.snapshot(cx);
        assert_eq!(snapshot.tabs.len(), 3);
        let json = serde_json::to_string(&snapshot).unwrap();
        assert_eq!(json.matches("shared").count(), 1);
        let snapshot: crate::foundation::session::Session = serde_json::from_str(&json).unwrap();
        let tabs = snapshot.tabs.into_iter().map(|t| t.recover().unwrap().unwrap()).collect();
        pad.restore_tabs(tabs, snapshot.active, w, cx);
        assert_eq!(names(pad, false), ["new 1", "new 3"]);
        assert_eq!(names(pad, true), ["new 2", "new 1"]);
        assert!(pad.workspace.right_active);
        assert_eq!(pad.input().read(cx).selected_range(), 2..4);
        assert_eq!(pad.visible_doc(false).unwrap().name, "new 3");
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        pad.dispatch("VIEW_TAB_START", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 0..6);
    });
}

#[gpui_kit::test]
fn divider_drag_and_rotation_keep_the_focused_document(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.blank(w, cx);
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
    });
    cx.run_until_parked();
    let size = pad.update_in(cx, |_, w, _| w.viewport_size());
    let mods = Modifiers::default();
    let center = point(size.width * 0.5, px(110.));
    let target = point(size.width * 0.32, px(110.));
    cx.simulate_mouse_down(center, MouseButton::Left, mods);
    cx.simulate_mouse_move(point(size.width * 0.46, px(110.)), MouseButton::Left, mods);
    cx.simulate_mouse_move(target, MouseButton::Left, mods);
    cx.simulate_mouse_up(target, MouseButton::Left, mods);
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!((30..=34).contains(&pad.settings.number("split_percent", 50)));
        pad.split_menu(target, cx);
        assert_eq!(pad.menu.levels[0].0[0].id, "SPLIT_LEFT");
        pad.dispatch("SPLIT_LEFT", w, cx);
        assert_eq!(pad.settings.number("split_rotation", 0), 3);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let bounds = |side| pad.visible_doc(side).unwrap().editor_in(side).read(cx).input_bounds();
        assert!(bounds(true).bottom() < bounds(false).top());
        assert!(bounds(true).size.height < bounds(false).size.height);
        assert_eq!(pad.doc().name, "new 2");
        pad.dispatch("SPLIT_RIGHT", w, cx);
        assert_eq!(pad.settings.number("split_rotation", 1), 0);
    });
}

#[gpui_kit::test]
fn batch_close_only_removes_the_requested_views_after_confirmation(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "draft".into(), false, w, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "second".into(), false, w, cx);
        pad.blank(w, cx);
        pad.dispatch("FILE_CLOSEALL_TOLEFT", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.cancel(w, cx);
        assert_eq!(names(pad, true), ["new 1", "new 2", "new 3"]);
        assert_eq!(names(pad, false), ["new 1"]);
        pad.dispatch("VIEW_TAB_END", w, cx);
        pad.dispatch("FILE_CLOSEALL_TOLEFT", w, cx);
        pad.answer("no", w, cx);
        assert_eq!(names(pad, true), ["new 3"]);
        assert_eq!(names(pad, false), ["new 1"]);
        pad.dispatch("FILE_CLOSEALL_UNCHANGED", w, cx);
        assert_eq!(pad.docs.len(), 1);
        assert_eq!(pad.input().read(cx).value(), "draft");
        assert!(pad.workspace.second.is_none());
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.dispatch("FILE_CLOSEALL_BUT_CURRENT", w, cx);
        assert!(pad.workspace.second.is_none());
        assert_eq!(pad.input().read(cx).value(), "draft");
    });
}

#[gpui_kit::test]
fn dragging_into_editor_offers_move_or_clone_and_dropping_across_panes_transfers(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    let width = pad.update_in(cx, |pad, w, cx| {
        pad.blank(w, cx);
        pad.blank(w, cx);
        w.viewport_size().width
    });
    cx.run_until_parked();
    let drag = |cx: &mut VisualTestContext, x| {
        let mods = Modifiers::default();
        let end = point(x, px(210.));
        cx.simulate_mouse_down(point(px(39.), px(63.)), MouseButton::Left, mods);
        cx.simulate_mouse_move(point(px(47.), px(95.)), MouseButton::Left, mods);
        cx.simulate_mouse_move(end, MouseButton::Left, mods);
        cx.simulate_mouse_up(end, MouseButton::Left, mods);
        cx.run_until_parked();
    };
    drag(cx, px(188.));
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.menu.levels[0].0.len(), 2);
        assert_eq!(pad.menu.levels[0].0[1].id, "VIEW_CLONE_TO_ANOTHER_VIEW");
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
    });
    cx.run_until_parked();
    drag(cx, width * 0.8);
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(names(pad, true), ["new 1", "new 2"]);
        assert_eq!(names(pad, false), ["new 3"]);
    });
}

#[gpui_kit::test]
fn synchronized_scroll_keeps_the_initial_line_difference_in_both_directions(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "line\n".repeat(600), false, w, cx);
        pad.highlight(0..0, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.dispatch("VIEW_ZOOMIN", w, cx);
    });
    cx.run_until_parked();
    let scroll = |pad: &Pad, side: bool, lines: f64, cx: &mut gpui_kit::Context<Pad>| {
        pad.doc().editor_in(side).update(cx, |i, cx| {
            let height = f64::from(f32::from(i.line_height().unwrap()));
            i.set_scroll_y_f64(-height * lines, cx)
        })
    };
    pad.update_in(cx, |pad, _, cx| {
        scroll(pad, false, 10., cx);
        scroll(pad, true, 25., cx)
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_SYNSCROLLV", w, cx);
        scroll(pad, true, 45., cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let left = pad.doc().editor_in(false).read(cx);
        assert!((left.scroll_y_f64() / f64::from(f32::from(left.line_height().unwrap())) + 30.).abs() < 0.1);
        scroll(pad, false, 9., cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let right = pad.doc().editor_in(true).read(cx);
        assert!((right.scroll_y_f64() / f64::from(f32::from(right.line_height().unwrap())) + 24.).abs() < 0.1);
        pad.dispatch("FILE_CLOSE", w, cx);
        assert!(!pad.checked("VIEW_SYNSCROLLV"));
    });
}

#[gpui_kit::test]
fn clone_copies_marks_and_preserves_selection_through_unicode_edits(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "a🌍\nhello".into(), false, w, cx);
        pad.mark(1, std::iter::once(6..11).collect(), cx);
        pad.set_bookmarks([1].into(), "a🌍\nhello", cx);
        pad.highlight(6..11, cx);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        let mirror = pad.doc().mirror.as_ref().unwrap();
        assert_eq!(mirror.marks[1].get_ranges(cx), pad.doc().marks[1].get_ranges(cx));
        assert_eq!(mirror.bookmarks.get_ranges(cx), pad.doc().bookmarks.get_ranges(cx));
        pad.replace(1..5, "ü".into(), false, w, cx);
        pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW", w, cx);
        assert_eq!(pad.input().read(cx).value(), "aü\nhello");
        assert_eq!(pad.input().read(cx).selected_range(), 4..9);
        pad.mark(1, vec![], cx);
        assert!(pad.doc().mirror.as_ref().unwrap().marks[1].get_ranges(cx).is_empty());
    });
}
