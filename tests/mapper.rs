use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| pad.dispatch("SETTING_SHORTCUT_MAPPER", w, cx));
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn filter_capture_and_clear_menu_binding(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("n e w space c t r l");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        let m = &pad.workspace.mapper;
        assert_eq!(m.current().unwrap().id, "FILE_NEW");
        assert!(!m.conflicts(&["Ctrl+S".into()]).is_empty());
    });
    cx.simulate_keystrokes("enter shift-a enter");
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.mapper.edit.is_some()));
    cx.simulate_keystrokes("ctrl-s escape");
    pad.update_in(cx, |pad, _, _| assert!(pad.settings.shortcuts.is_empty()));
    cx.simulate_keystrokes("enter ctrl-alt-k enter escape ctrl-n");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.docs.len(), 1);
        assert_eq!(pad.shortcut(catalog::command("FILE_NEW").unwrap()), "Ctrl+Alt+K");
    });
    cx.simulate_keystrokes("ctrl-alt-k");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.docs.len(), 2);
        pad.open_mapper(0, w, cx);
        pad.mapper_select("FILE_NEW");
        pad.answer("clear", w, cx);
        assert_eq!(pad.shortcut(catalog::command("FILE_NEW").unwrap()), "");
    });
    cx.simulate_keystrokes("escape ctrl-n ctrl-alt-k");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.docs.len(), 2));
}

#[gpui_kit::test]
fn save_run_command_without_launch_and_confirm_delete(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.mapper_action("cancel", w, cx);
        pad.prompt("run", &["example-command"], w, cx);
        pad.answer("save", w, cx);
        assert!(pad.workspace.mapper.creating);
    });
    cx.simulate_keystrokes("d e m o ctrl-alt-k");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(!pad.settings.values.contains_key("run:demo")));
    cx.simulate_keystrokes("enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "run");
        assert_eq!(pad.settings.values["run:demo"], "example-command");
        assert_eq!(pad.settings.shortcuts["run:demo"], "Ctrl+Alt+K");
        pad.cancel(w, cx);
        pad.dispatch("SETTING_SHORTCUT_MAPPER_RUN", w, cx);
        pad.answer("delete", w, cx);
        pad.answer("cancel", w, cx);
        assert!(pad.settings.values.contains_key("run:demo"));
        pad.answer("delete", w, cx);
        pad.answer("confirm", w, cx);
        assert!(!pad.settings.values.contains_key("run:demo"));
        assert!(!pad.settings.shortcuts.contains_key("run:demo"));
    });
}

#[gpui_kit::test]
fn second_editor_binding_and_macro_playback(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("shift-tab");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.mapper.tab, 4);
        pad.mapper_select("EDIT_OVERTYPE");
        assert_eq!(pad.workspace.mapper.current().unwrap().id, "EDIT_OVERTYPE");
        pad.answer("modify", w, cx);
    });
    cx.simulate_keystrokes("ctrl-alt-k");
    pad.update_in(cx, |pad, w, cx| pad.answer("add", w, cx));
    cx.simulate_keystrokes("enter escape ctrl-alt-k");
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.overtype));
    cx.simulate_keystrokes("insert");
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.workspace.overtype);
        pad.settings.macros.insert("Test".into(), vec!["insert:done".into()]);
        pad.open_mapper(1, w, cx);
    });
    cx.simulate_keystrokes("enter ctrl-alt-j enter escape ctrl-alt-j");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().to_string(), "done"));
}

#[gpui_kit::test]
fn named_macro_cancel_duplicate_and_rename_keep_commands_and_binding(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.answer("cancel", w, cx);
        pad.recorded = vec!["insert:new".into()];
        pad.settings.macros.insert("a".into(), vec!["insert:old".into()]);
        pad.dispatch("MACRO_SAVECURRENTMACRO", w, cx);
    });
    cx.simulate_keystrokes("b ctrl-alt-k escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.settings.macros.contains_key("b"));
        pad.dispatch("MACRO_SAVECURRENTMACRO", w, cx);
    });
    cx.simulate_keystrokes("a enter");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.settings.macros["a"], ["insert:old"]);
        assert!(!pad.message.is_empty());
    });
    cx.simulate_keystrokes("b ctrl-alt-k enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.settings.macros["b"], ["insert:new"]);
        pad.dispatch("SETTING_SHORTCUT_MAPPER_MACRO", w, cx);
        pad.mapper_select("macro:b");
        pad.answer("modify", w, cx);
    });
    cx.simulate_keystrokes("c enter escape ctrl-alt-k");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.settings.shortcuts["macro:c"], "Ctrl+Alt+K");
        assert!(!pad.settings.shortcuts.contains_key("macro:b"));
        assert!(!pad.settings.macros.contains_key("b"));
        assert_eq!(pad.input().read(cx).value().as_str(), "new");
    });
}
