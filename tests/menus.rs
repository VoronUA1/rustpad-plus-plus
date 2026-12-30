use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[gpui_kit::test]
fn menu_access_keys_dispatch_commands_and_preserve_editor_text(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    cx.simulate_keystrokes("alt-f n");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.docs.len(), 2);
        assert_eq!(pad.active, 1);
        assert!(pad.menu.levels.is_empty());
        assert!(pad.input().read(cx).value().is_empty());
    });
    cx.simulate_keystrokes("alt-w 1");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.active, 0);
        assert!(pad.menu.levels.is_empty());
        assert!(pad.input().read(cx).value().is_empty());
    });
}

#[gpui_kit::test]
fn escape_returns_to_parent_and_home_end_skip_separators(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    cx.simulate_keystrokes("alt-f m");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.menu.levels.len(), 2));
    cx.simulate_keystrokes("escape end");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.menu.levels.len(), 1);
        let index = pad.menu.selected[0];
        assert_eq!(pad.menu.levels[0].0[index].id, "FILE_EXIT");
    });
    cx.simulate_keystrokes("home");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.menu.selected, [0]));
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.menu.levels.is_empty());
        assert!(pad.input().read(cx).value().is_empty());
    });
}

#[gpui_kit::test]
fn long_file_menu_scrolls_to_keyboard_selection(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, _, cx| {
        pad.settings.values.insert("EDIT_MAXNBFILEVAL".into(), "30".into());
        pad.settings.recent = (0..30).map(|n| format!("sample{n}.txt").into()).collect();
        pad.open_menu(0, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.menu.levels[0].0[pad.menu.selected[0]].id, "FILE_EXIT");
        assert!(pad.menu.scroll[0].offset().y < gpui_kit::px(0.));
    });
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.menu.selected, [0]);
        assert_eq!(pad.menu.scroll[0].offset().y, gpui_kit::px(0.));
    });
}
