use crate::{
    foundation::{Settings, appearance::FORMS, catalog, cloud::Profile, session::Store},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::{fs, path::Path};

fn linked(dir: &Path) -> Settings {
    let mut settings = Settings::default();
    settings.options.insert("WITHCLOUD_RADIO".into(), true);
    settings.values.insert("CLOUDPATH_EDIT".into(), dir.display().to_string());
    settings
}

#[test]
fn shared_preferences_exclude_private_data_and_reuse_custom_languages() {
    let local = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut settings = linked(dir.path());
    settings.choose_preset("VS2019-Dark");
    settings.session.push("PRIVATE".into());
    settings.recent.push("PRIVATE".into());
    settings.proxy = "PRIVATE".into();
    settings.macros.insert("PRIVATE".into(), vec![]);
    settings.values.insert("last_directory".into(), "PRIVATE".into());
    settings.values.insert("COMBO_LOCALIZATION".into(), "Türkçe".into());
    settings.shortcuts.insert("FILE_OPEN".into(), "alt-o".into());
    fs::write(local.path().join("rustpad-languages.xml"), "<RustpadPlus/>").unwrap();
    let store = Store::open(local.path()).unwrap().unwrap();
    store.save_settings(1, &settings).unwrap();
    let config = dir.path().join("rustpad-settings.json");
    let data = fs::read_to_string(&config).unwrap();
    assert!(!data.contains("PRIVATE"));
    assert!(!data.contains("CLOUDPATH_EDIT"));
    assert!(!dir.path().join("backup").exists());
    assert_eq!(fs::read_to_string(dir.path().join("rustpad-languages.xml")).unwrap(), "<RustpadPlus/>");
    let mut other = linked(dir.path());
    other.recent.push("local".into());
    Profile::load(&mut other).unwrap();
    assert_eq!(other.recent, [std::path::PathBuf::from("local")]);
    assert_eq!(other.preset, settings.preset);
    assert_eq!(other.shortcuts, settings.shortcuts);
    assert_eq!(other.values["COMBO_LOCALIZATION"], "Türkçe");
}

#[test]
fn shared_profile_preserves_external_changes_and_rejects_missing_folders() {
    let dir = tempfile::tempdir().unwrap();
    let local = tempfile::tempdir().unwrap();
    let file = dir.path().join("rustpad-settings.json");
    let mut settings = linked(dir.path());
    let incoming =
        r#"{"size":22,"proxy":"ignored","values":{"last_directory":"ignored","CLOUDPATH_EDIT":"ignored"}}"#;
    fs::write(&file, incoming).unwrap();
    let store = Store::open(local.path()).unwrap().unwrap();
    store.save_settings(1, &settings).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), incoming);
    store.bind_cloud(Profile::load(&mut settings).unwrap()).unwrap();
    assert_eq!(settings.size, 22);
    assert_eq!(settings.cloud_path(), Some(dir.path()));
    assert!(settings.proxy.is_empty());
    assert!(!settings.values.contains_key("last_directory"));
    settings.size = 16;
    store.save_settings(2, &settings).unwrap();
    settings.size = 17;
    store.save_settings(1, &settings).unwrap();
    assert_eq!(serde_json::from_slice::<Settings>(&fs::read(&file).unwrap()).unwrap().size, 16);
    fs::write(&file, "{}").unwrap();
    assert!(store.save_settings(3, &settings).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "{}");
    assert!(store.save_settings(4, &linked(&dir.path().join("missing"))).is_err());
    assert!(!store.save_on_exit(5, &settings).unwrap());
    let local_settings: Settings =
        serde_json::from_slice(&fs::read(local.path().join("preferences.json")).unwrap()).unwrap();
    assert_eq!(local_settings.size, 17);
    assert_eq!(fs::read_to_string(dir.path().join("rustpad-settings.json")).unwrap(), "{}");
    settings.options.remove("WITHCLOUD_RADIO");
    store.save_settings(6, &settings).unwrap();
}

#[gpui_kit::test]
fn cloud_selection_and_custom_schemes_cancel_or_persist_together(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let local = tempfile::tempdir().unwrap();
    let remote = tempfile::tempdir().unwrap();
    let page = FORMS.iter().position(|p| p.title == "Cloud & Link").unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    let store = Store::open(local.path()).unwrap();
    pad.update_in(cx, |pad, _, _| pad.recovery.store = store);
    for choice in ["cancel", "ok"] {
        pad.update_in(cx, |pad, w, cx| {
            pad.dispatch("SETTING_PREFERENCE", w, cx);
            pad.show_page(page, w, cx);
            assert!(pad.option_checked("NOCLOUD_RADIO"));
            assert!(!pad.option_active("CLOUDPATH_EDIT"));
            pad.toggle_option("WITHCLOUD_RADIO", w, cx);
            assert!(pad.option_active("CLOUDPATH_BROWSE_BUTTON"));
            pad.fields[0].update(cx, |i, cx| i.set_value(remote.path().display().to_string(), w, cx));
            pad.workspace.form.schemes.as_ref().unwrap().update(cx, |i, cx| {
                i.set_value("custom://", w, cx);
                i.focus(w, cx)
            });
        });
        cx.simulate_keystrokes("end enter o t h e r");
        pad.update_in(cx, |pad, w, cx| {
            assert_eq!(pad.workspace.form.page, page);
            assert_eq!(pad.dialog, "settings");
            pad.answer(choice, w, cx);
        });
        cx.run_until_parked();
        assert_eq!(remote.path().join("rustpad-settings.json").exists(), choice == "ok");
    }
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.control_value("URISCHEMES_EDIT"), "custom:// other"));
}

#[gpui_kit::test]
fn offline_cloud_preserves_the_local_draft_and_allows_cancelling_exit(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let local = tempfile::tempdir().unwrap();
    let mut settings = linked(&local.path().join("missing"));
    settings.updates = false;
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings, vec![], w, cx));
    let store = Store::open(local.path()).unwrap().unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.replace(0..0, "draft saved locally".into(), false, w, cx);
        pad.write_exit(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.dialog, "cloud_exit"));
    let session = store.read().unwrap().unwrap();
    assert_eq!(session.tabs[0].draft.as_deref(), Some("draft saved locally"));
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.dialog.is_empty() && !pad.waiting && !pad.exiting);
        assert_eq!(pad.input().read(cx).value().as_str(), "draft saved locally");
    });
}
