use crate::{
    foundation::{Settings, catalog},
    state::{
        Pad,
        dock::{FUNCTIONS, MAP},
    },
};
use gpui_kit::{
    Entity, Focusable, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point,
    px,
};

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, wrap: false, ..Default::default() }, vec![], w, cx)
    });
    let text = (0..5100).map(|i| format!("row {i} 日本語\n")).collect::<String>();
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, text, false, w, cx);
        pad.highlight(0..3, cx);
        pad.dispatch(MAP, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |_, _, cx| cx.notify());
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn map_scrolls_the_editor_past_four_thousand_without_moving_selection(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, _, cx| {
        let map = &pad.workspace.dock.map;
        assert!(map.bounds.get().size.height > px(100.));
        let value = map.field.as_ref().unwrap().read(cx).value();
        assert!(value.starts_with("row 0 日本語"));
        assert!(value.lines().count() < 500);
        assert!(map.maximum > 4500. * map.line);
        pad.map_scroll(4700. * map.line, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let map = &pad.workspace.dock.map;
        let text = map.field.as_ref().unwrap().read(cx).value();
        assert!(map.first > 4000, "{}", map.first);
        assert!(text.contains("row 4700 日本語"));
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
        pad.map_scroll(f64::MAX, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let field = pad.workspace.dock.map.field.as_ref().unwrap();
        assert!(field.read(cx).value().contains("row 5099 日本語"));
    });
}

#[gpui_kit::test]
fn map_click_drag_wheel_and_page_keys_preserve_caret(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    let bounds = pad.update_in(cx, |pad, _, _| pad.workspace.dock.map.bounds.get());
    let center = bounds.center();
    let bottom = point(center.x, bounds.bottom() - px(12.));
    let offset = |cx: &mut VisualTestContext| pad.update_in(cx, |pad, _, cx| pad.input().read(cx).scroll_y_f64());
    let mods = Modifiers::default();
    cx.simulate_mouse_down(center, MouseButton::Left, mods);
    cx.run_until_parked();
    let clicked = offset(cx);
    assert!(clicked < 0.);
    cx.simulate_mouse_move(bottom, MouseButton::Left, mods);
    cx.simulate_mouse_up(bottom, MouseButton::Left, mods);
    cx.run_until_parked();
    let dragged = offset(cx);
    assert!(dragged < clicked);
    cx.simulate_event(ScrollEvent {
        position: center,
        delta: ScrollDelta::Lines(point(0., -3.)),
        ..Default::default()
    });
    cx.run_until_parked();
    let wheel = offset(cx);
    assert!(wheel < dragged);
    cx.simulate_keystrokes("pagedown");
    cx.run_until_parked();
    assert!(offset(cx) < wheel);
    cx.simulate_keystrokes("pageup");
    cx.run_until_parked();
    assert!((offset(cx) - wheel).abs() < 1.);
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
    });
}

#[gpui_kit::test]
fn dock_restores_tab_order_and_obeys_isolated_window_flags(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_DOCLIST", w, cx);
        pad.dispatch(FUNCTIONS, w, cx);
        assert_eq!(pad.workspace.panel, "VIEW_DOCLIST");
        assert!(pad.workspace.dock.map.field.is_none());
        assert_eq!(pad.workspace.dock.tabs, [MAP, FUNCTIONS]);
        pad.dispatch(MAP, w, cx);
        pad.remember_panel();
        pad.workspace.dock = Default::default();
        pad.workspace.panel.clear();
        pad.restore_panel(false, w, cx);
        assert_eq!(pad.workspace.dock.active, MAP);
        assert_eq!(pad.workspace.dock.tabs, [MAP, FUNCTIONS]);
        pad.dispatch(MAP, w, cx);
        assert_eq!(pad.workspace.dock.active, FUNCTIONS);
        pad.dispatch(FUNCTIONS, w, cx);
        assert_eq!(pad.workspace.panel, "VIEW_DOCLIST");
        pad.settings.options.insert("CHECK_FUNCLIST".into(), true);
        pad.settings.options.insert("CHECK_DOCMAP".into(), false);
        pad.restore_panel(true, w, cx);
        assert_eq!(pad.workspace.dock.tabs, [FUNCTIONS]);
    });
}

#[gpui_kit::test]
fn tab_preview_does_not_switch_document(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.blank(w, cx);
        pad.replace(0..0, "other content".into(), false, w, cx);
        pad.select(0, w, cx);
        pad.settings.options.insert("CHECK_ENABLEDOCPEEKONMAP".into(), true);
        pad.map_peek(pad.docs[1].id, true, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.active, 0);
        let field = pad.workspace.dock.map.field.as_ref().unwrap();
        let editor = pad.docs[1].input.read(cx);
        assert_eq!(editor.value().as_str(), "other content");
        assert_eq!(pad.workspace.dock.map.peek, Some(pad.docs[1].id));
        assert_eq!(
            field.read(cx).value().as_str(),
            "other content",
            "rows {}, len {}, first {}",
            editor.display_map().display_row_count(),
            editor.display_map().text().len(),
            pad.workspace.dock.map.first
        );
        pad.map_peek(pad.docs[1].id, false, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let field = pad.workspace.dock.map.field.as_ref().unwrap();
        assert!(field.read(cx).value().starts_with("row 0"));
    });
}

#[gpui_kit::test]
fn tab_snapshot_hover_tracks_the_saved_view_and_releases_on_leave(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, _, cx| {
        pad.settings.options.insert("CHECK_ENABLEDOCPEEKER".into(), true);
        pad.settings.options.insert("CHECK_ENABLEDOCPEEKONMAP".into(), true);
        pad.map_scroll(100. * pad.workspace.dock.map.line, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, Pad::blank);
    cx.run_until_parked();
    cx.simulate_mouse_move(point(px(40.), px(65.)), None, Modifiers::default());
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let dock = &pad.workspace.dock;
        let view = dock.snapshot.as_ref().unwrap();
        assert_eq!(view.id, pad.docs[0].id);
        assert_eq!(dock.map.peek, Some(view.id));
        assert!(view.area.top() > px(65.));
        assert!(view.field.read(cx).value().contains("row 100"));
        assert_eq!(pad.active, 1);
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
    });
    cx.simulate_mouse_move(point(px(350.), px(250.)), None, Modifiers::default());
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.workspace.dock.snapshot.is_none());
        assert!(pad.workspace.dock.map.peek.is_none());
        assert_eq!(pad.active, 1);
    });
}

#[gpui_kit::test]
fn folds_and_live_edits_are_projected_into_the_map(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("LANG_RUST", w, cx);
        pad.replace(0..0, "fn test() {\n    let value = 7;\n}\nfn last() {}".into(), false, w, cx);
        pad.dispatch(MAP, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| pad.dispatch("VIEW_FOLDALL", w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let text = pad.workspace.dock.map.field.as_ref().unwrap().read(cx).value();
        assert!(text.contains("fn last()"));
        assert!(!text.contains("let value"));
        pad.dispatch("VIEW_UNFOLDALL", w, cx);
        pad.replace(3..7, "updated".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        let text = pad.workspace.dock.map.field.as_ref().unwrap().read(cx).value();
        assert!(text.contains("fn updated()"));
        assert!(text.contains("let value"));
    });
}
