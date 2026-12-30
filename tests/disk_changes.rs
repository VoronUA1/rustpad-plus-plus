use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::{
    fs,
    path::Path,
    time::{Duration, SystemTime},
};

fn setup<'a>(cx: &'a mut TestAppContext, path: &Path) -> (Entity<Pad>, &'a mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    fs::write(path, "original").unwrap();
    let settings = Settings { updates: false, ..Default::default() };
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings, vec![path.to_owned()], w, cx));
    cx.run_until_parked();
    (pad, cx)
}

fn rewrite(path: &Path, text: &str, seconds: u64) {
    fs::write(path, text).unwrap();
    fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + seconds))
        .unwrap();
}

fn check(pad: &Entity<Pad>, cx: &mut VisualTestContext) {
    pad.update_in(cx, Pad::check_disk);
    cx.run_until_parked();
}

#[gpui_kit::test]
fn decline_preserves_draft_and_later_revision_prompts_again(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("one.txt");
    let (pad, cx) = setup(cx, &file);
    rewrite(&file, "external", 0);
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "external");
        assert!(!pad.message.contains("discard"));
        pad.answer("no", w, cx);
        assert!(pad.doc().changed());
        assert_eq!(pad.snapshot(cx).tabs[0].draft.as_deref(), Some("original"));
    });
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        pad.dispatch("FILE_SAVE", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&file).unwrap(), "external");
    cx.simulate_keystrokes("escape");
    rewrite(&file, "π", 10);
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "external");
        assert!(pad.message.contains("discard"));
        pad.answer("yes", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "π");
        assert!(!pad.doc().changed());
    });
}

#[gpui_kit::test]
fn silent_mode_only_reloads_clean_documents(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("one.txt");
    let (pad, cx) = setup(cx, &file);
    pad.update_in(cx, |pad, _, _| {
        pad.settings.options.insert("CHECK_UPDATESILENTLY".into(), true);
        pad.settings.options.insert("CHECK_UPDATEGOTOEOF".into(), true);
    });
    rewrite(&file, "new\r\nπ", 0);
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.input().read(cx).value().as_str(), "new\nπ");
        assert_eq!(pad.input().read(cx).selected_range(), 6..6);
        pad.replace(0..3, "local".into(), false, w, cx);
    });
    cx.run_until_parked();
    rewrite(&file, "second", 10);
    check(&pad, cx);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.dialog, "external"));
    cx.simulate_keystrokes("escape");
    check(&pad, cx);
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.input().read(cx).value().as_str(), "local\nπ");
    });
}

#[gpui_kit::test]
fn deletion_detection_and_recreation(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("one.txt");
    let (pad, cx) = setup(cx, &file);
    pad.update_in(cx, Pad::blank);
    fs::remove_file(&file).unwrap();
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        pad.pick_choice("COMBO_FILEUPDATECHOICE", "Enable for all opened files".into(), 1, w, cx);
        pad.dispatch("SEARCH_FIND", w, cx);
    });
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "FIND");
        pad.cancel(w, cx);
    });
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "missing");
        pad.answer("yes", w, cx);
        assert_eq!(pad.doc().name, "one.txt");
        assert!(pad.doc().changed());
        pad.dispatch("FILE_SAVE", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(file).unwrap(), "original");
    check(&pad, cx);
    pad.update_in(cx, |pad, _, _| assert!(!pad.doc().changed()));
}

#[gpui_kit::test]
fn disabled_detection_and_declining_a_deleted_clean_file(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("one.txt");
    let (pad, cx) = setup(cx, &file);
    pad.update_in(cx, |pad, w, cx| pad.pick_choice("COMBO_FILEUPDATECHOICE", "Disable".into(), 2, w, cx));
    fs::remove_file(file).unwrap();
    check(&pad, cx);
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.dialog.is_empty());
        assert!(!pad.option_active("CHECK_UPDATESILENTLY"));
        pad.settings.values.remove("COMBO_FILEUPDATECHOICE");
    });
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "missing");
        pad.answer("no", w, cx);
        assert!(pad.dialog.is_empty());
        assert!(pad.doc().path.is_none());
    });
}

#[gpui_kit::test]
fn changing_disk_permissions_preserves_the_editor_lock_and_draft(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("permissions.txt");
    let (pad, cx) = setup(cx, &file);
    let original = fs::metadata(&file).unwrap().permissions();
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..8, "draft".into(), false, w, cx);
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
        pad.dispatch("EDIT_TOGGLESYSTEMREADONLY", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.checked("EDIT_TOGGLEREADONLY"));
        assert!(pad.checked("EDIT_TOGGLESYSTEMREADONLY"));
        pad.dispatch("EDIT_CLEARREADONLYFORALLDOCS", w, cx);
        assert!(!pad.checked("EDIT_TOGGLEREADONLY"));
        assert!(pad.doc().locked());
        assert!(pad.tab_icon(pad.doc()).contains("readonly_sys"));
        assert!(!pad.enabled("FILE_SAVE", cx));
        pad.replace(0..5, "bad".into(), false, w, cx);
        assert_eq!(pad.input().read(cx).value(), "draft");
        let tab = pad.snapshot(cx).tabs.remove(0);
        assert!(!tab.readonly);
        assert!(tab.recover().unwrap().unwrap().file_readonly);
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
    });
    fs::set_permissions(&file, original).unwrap();
    check(&pad, cx);
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert!(!pad.checked("EDIT_TOGGLESYSTEMREADONLY"));
        assert!(pad.doc().locked());
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
        assert!(!pad.doc().locked());
        assert!(pad.enabled("FILE_SAVE", cx));
        assert_eq!(pad.input().read(cx).value(), "draft");
    });
    assert_eq!(fs::read_to_string(file).unwrap(), "original");
}
