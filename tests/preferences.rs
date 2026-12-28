use crate::{
    foundation::{
        Settings,
        appearance::{FORMS, PRESETS},
        catalog,
        session::Store,
    },
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::fs;

fn init(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init)
}

#[test]
fn presets_and_defaults() {
    let s: Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(FORMS.len(), 25);
    assert_eq!(FORMS[16].title, "Backup");
    assert_eq!(FORMS[24].title, "Style Configurator");
    assert_eq!(PRESETS.keys().count(), 24);
    assert!(s.restore && s.snapshot);
    assert_eq!(s.backup_seconds, 7);
    assert_eq!(s.preset, "Default (stylers.xml)");
    assert_eq!(s.color("background"), Some(0xffffff));
    assert_eq!(s.color("foreground"), Some(0));
    let mut s = s;
    s.choose_preset("VS2019-Dark");
    assert_eq!(s.color("background"), Some(0x1e1e1e));
    assert_eq!(s.color("foreground"), Some(0xf0f0f0));
    assert_eq!(s.color("numbers"), Some(0x2b91af));
    assert_eq!(s.syntax_color("rust", "keyword"), Some(0xe67ddc));
    let s: Settings = serde_json::from_str(r#"{"snapshot":false,"backup_seconds":20}"#).unwrap();
    assert!(!s.snapshot);
    assert_eq!(s.backup_seconds, 20);
}

#[gpui_kit::test]
fn style_preview_and_backup_options(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.dispatch("LANGSTYLE_CONFIG_DLG", w, cx);
        assert_eq!(pad.dialog, "style");
        pad.pick_choice("SWITCH2THEME_COMBO", "Bespin".into(), 0, w, cx);
        assert_ne!(pad.settings.color("background"), Some(0x1e1e1e));
        assert!(!pad.dark);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.answer("cancel", w, cx);
        assert_eq!(pad.settings.preset, "Default (stylers.xml)");
        pad.dispatch("LANGSTYLE_CONFIG_DLG", w, cx);
        pad.pick_choice("SWITCH2THEME_COMBO", "Bespin".into(), 0, w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    let read =
        || serde_json::from_slice::<Settings>(&fs::read(dir.path().join("preferences.json")).unwrap()).unwrap();
    assert_eq!(read().preset, "Bespin");
    pad.update_in(cx, |pad, w, cx| pad.dispatch("SETTING_PREFERENCE", w, cx));
    for i in 0..24 {
        pad.update_in(cx, |pad, w, cx| pad.show_page(i, w, cx));
        cx.run_until_parked()
    }
    pad.update_in(cx, |pad, w, cx| {
        pad.show_page(16, w, cx);
        pad.toggle_option("RADIO_BKSIMPLE", w, cx);
        pad.fields[0].update(cx, |field, cx| field.set_value("11", w, cx));
        pad.answer("ok", w, cx)
    });
    cx.run_until_parked();
    assert_eq!(read().backup_seconds, 11);
    assert_eq!(read().backup_mode, 1)
}

#[gpui_kit::test]
fn application_exit_writes_latest_draft(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.replace(0..0, "partial".into(), false, w, cx);
        pad.checkpoint(w, cx);
        pad.replace(0..7, "complete".into(), false, w, cx);
        pad.dispatch("FILE_EXIT", w, cx);
        assert!(pad.waiting);
        assert!(pad.dialog.is_empty());
    });
    cx.run_until_parked();
    assert_eq!(store.read().unwrap().unwrap().tabs[0].draft.as_deref(), Some("complete"))
}

#[gpui_kit::test]
fn exit_failure_and_disabled_backups_preserve_edits(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    fs::create_dir(dir.path().join("backup/session.json")).unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.replace(0..0, "keep".into(), false, w, cx);
        pad.dispatch("FILE_EXIT", w, cx)
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.waiting);
        assert_eq!(pad.dialog, "message");
        pad.cancel(w, cx);
        pad.settings.snapshot = false;
        pad.dispatch("FILE_EXIT", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.cancel(w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "keep")
    })
}

#[gpui_kit::test]
fn keyboard_selects_a_language_and_cancels_the_dropdown(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(true, w, cx);
        pad.open_combo("LANGUAGES_COMBO", cx);
        let items = pad.choices("LANGUAGES_COMBO", cx);
        assert_eq!(items[..5], ["Global Styles", "ADA", "ASN.1", "ASP", "ActionScript"]);
        pad.pick_choice("SWITCH2THEME_COMBO", "VS2019-Dark".into(), 1, w, cx);
        pad.open_combo("LANGUAGES_COMBO", cx);
        let items = pad.choices("LANGUAGES_COMBO", cx);
        assert_eq!(items[..4], ["Global Styles", "ADA", "ASN.1", "ActionScript"]);
    });
    cx.simulate_keystrokes("down down enter");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.dialog, "style");
        assert_eq!(pad.workspace.form.language, "ASN.1");
        pad.open_combo("LANGUAGES_COMBO", cx);
    });
    cx.simulate_keystrokes("home escape");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "style");
        assert_eq!(pad.workspace.form.language, "ASN.1");
        assert!(pad.workspace.form.dropdown.is_empty());
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, _| assert!(pad.dialog.is_empty()));
}

#[gpui_kit::test]
fn page_keys_preview_and_cancel_without_editing_document(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| pad.open_form(false, w, cx));
    cx.simulate_keystrokes("end up");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.form.page, 22);
        pad.show_page(18, w, cx);
        pad.toggle_option("DATETIMEFORMAT_REVERSEORDER_CHECK", w, cx);
    });
    cx.simulate_keystrokes("home down");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.form.page, 1);
        assert!(pad.settings.enabled("DATETIMEFORMAT_REVERSEORDER_CHECK"));
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.dialog.is_empty());
        assert!(!pad.settings.enabled("DATETIMEFORMAT_REVERSEORDER_CHECK"));
        assert!(pad.input().read(cx).value().is_empty());
    });
}
