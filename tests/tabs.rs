use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        for _ in 1..4 {
            pad.blank(w, cx)
        }
    });
    cx.run_until_parked();
    (pad, cx)
}

fn order(pad: &Pad) -> Vec<&str> {
    pad.docs.iter().map(|d| d.name.as_str()).collect()
}

#[gpui_kit::test]
fn pinned_tabs_keep_selection_and_never_cross_group_edges(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("PIN", w, cx);
        assert_eq!(order(pad), ["new 4", "new 1", "new 2", "new 3"]);
        pad.select(2, w, cx);
        pad.replace(0..0, "draft".into(), false, w, cx);
        pad.highlight(1..3, cx);
        pad.dispatch("PIN", w, cx);
        assert_eq!(order(pad), ["new 4", "new 2", "new 1", "new 3"]);
        assert_eq!(pad.active, 1);
        assert!(!pad.enabled("VIEW_TAB_MOVEFORWARD", cx));
    });
    cx.simulate_keystrokes("ctrl-shift-pagedown");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.active, 1);
        pad.dispatch("VIEW_GOTO_START", w, cx);
        assert_eq!(pad.active, 0);
        assert_eq!(pad.input().read(cx).selected_range(), 1..3);
        pad.dispatch("VIEW_TAB_MOVEBACKWARD", w, cx);
        assert_eq!(pad.active, 0);
        pad.dispatch("PIN", w, cx);
        assert_eq!(order(pad), ["new 4", "new 2", "new 1", "new 3"]);
        pad.dispatch("VIEW_GOTO_END", w, cx);
        assert_eq!(pad.active, 3);
        assert_eq!(pad.snapshot(cx).tabs[3].draft.as_deref(), Some("draft"));
        assert_eq!(pad.input().read(cx).selected_range(), 1..3);
        pad.dispatch("WINDOW_SORT_FN_ASC", w, cx);
        assert_eq!(order(pad), ["new 4", "new 1", "new 2", "new 3"]);
        assert_eq!(pad.active, 2);
        assert!(pad.docs[0].pinned);
    });
}

#[gpui_kit::test]
fn drag_reorders_the_whole_interval_and_lock_blocks_drag_only(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    let mods = Modifiers::default();
    let start = point(px(43.), px(63.));
    let target = point(px(272.), px(63.));
    cx.simulate_mouse_down(start, MouseButton::Left, mods);
    cx.simulate_mouse_move(point(px(120.), px(63.)), MouseButton::Left, mods);
    cx.simulate_mouse_move(target, MouseButton::Left, mods);
    cx.simulate_mouse_up(target, MouseButton::Left, mods);
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(order(pad), ["new 2", "new 3", "new 1", "new 4"]);
        assert_eq!(pad.doc().name, "new 1");
        pad.settings.options.insert("CHECK_LOCK".into(), true);
        pad.drop_tab(pad.doc().id, pad.docs[0].id, w, cx);
        assert_eq!(pad.active, 2);
        pad.dispatch("VIEW_TAB_MOVEFORWARD", w, cx);
        assert_eq!(pad.active, 3);
        pad.settings.options.insert("CHECK_LOCK".into(), false);
        pad.dispatch("PIN", w, cx);
        pad.drop_tab(pad.doc().id, pad.docs[2].id, w, cx);
        assert_eq!(pad.active, 0);
        assert!(pad.doc().pinned);
    });
}

#[gpui_kit::test]
fn tab_context_groups_keep_command_ids_and_follow_pin_and_readonly_state(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("PIN", w, cx);
        pad.tab_menu(point(px(22.), px(90.)), cx);
        let items = &pad.menu.levels[0].0;
        assert_eq!(items[2].label, "Unpin Tab");
        assert_eq!(items[1].items.len(), 5);
        assert_eq!(items[5].items[3].id, "FILE_CONTAININGFOLDERASWORKSPACE");
        assert_eq!(items[14].items[1].id, "EDIT_FILENAMETOCLIP");
        assert_eq!(items[15].items[1].id, "VIEW_GOTO_END");
        assert_eq!(items[16].items[5].id, "VIEW_TAB_COLOUR_NONE");
        assert!(!pad.enabled("VIEW_GOTO_NEW_INSTANCE", cx));
        pad.dispatch("VIEW_TAB_COLOUR_4", w, cx);
        assert_eq!(pad.doc().color, 4);
        pad.dispatch("VIEW_TAB_COLOUR_NONE", w, cx);
        assert_eq!(pad.doc().color, 0);
        pad.settings.options.insert("CHECK_ENABLETABPIN".into(), false);
        assert!(!pad.enabled("PIN", cx));
        pad.dispatch("PIN", w, cx);
        assert!(pad.doc().pinned);
    });
}

#[gpui_kit::test]
fn rename_draft_overrides_first_line_and_survives_restore_without_writing_a_file(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.settings.options.insert("CHECK_USECONTENTASTABNAME".into(), true);
        pad.replace(0..0, "  öne:/?  \nnext".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().name, "öne");
        pad.dispatch("FILE_RENAME", w, cx);
        assert_eq!(pad.dialog, "rename_tab");
    });
    cx.simulate_keystrokes("n e w space 1 enter");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "rename_tab");
        assert!(!pad.message.is_empty());
    });
    cx.simulate_keystrokes("d r a f t enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().name, "draft");
        assert!(pad.doc().path.is_none() && pad.doc().renamed);
        pad.dispatch("PIN", w, cx);
        let snapshot = pad.snapshot(cx);
        let tabs = snapshot.tabs.into_iter().map(|tab| tab.recover().unwrap().unwrap()).collect();
        pad.restore_tabs(tabs, snapshot.active, w, cx);
        pad.replace(0..0, "changed".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().name, "draft");
        assert!(pad.doc().pinned && pad.doc().changed());
        pad.dispatch("FILE_RENAME", w, cx);
    });
    cx.simulate_keystrokes("x escape");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.doc().name, "draft"));
}

#[gpui_kit::test]
fn vertical_tabs_select_by_height_and_follow_icon_preferences(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        for option in ["CHECK_TAB_VERTICAL", "CHECK_TAB_ALTICONS"] {
            assert!(pad.option_active(option));
            pad.toggle_option(option, w, cx);
        }
        assert_eq!(pad.tab_icon(pad.doc()), "tabs/saved_alt.ico");
        pad.replace(0..0, "draft".into(), false, w, cx);
        assert_eq!(pad.tab_icon(pad.doc()), "tabs/unsaved_alt.ico");
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
        assert_eq!(pad.tab_icon(pad.doc()), "tabs/readonly_alt.ico");
        pad.current().monitoring = true;
        assert_eq!(pad.tab_icon(pad.doc()), "monitoring.png");
        cx.notify();
    });
    cx.run_until_parked();
    let pos = point(px(15.), px(225.));
    cx.simulate_mouse_down(pos, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(pos, MouseButton::Left, Modifiers::default());
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.active, 1);
        pad.toggle_option("CHECK_TAB_ALTICONS", w, cx);
        pad.dark = true;
        assert_eq!(pad.tab_icon(pad.doc()), "tabs/empty.ico");
    });
}
