use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::fs;

#[test]
fn recent_files_check_is_optional_and_limit_can_disable_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("λ.txt");
    let missing = dir.path().join("missing");
    fs::write(&path, "a").unwrap();
    let mut settings = Settings::default();
    settings.remember_closed(path.clone());
    settings.remember_closed(missing);
    settings.prepare_history();
    assert_eq!(settings.recent.len(), 2);
    settings.options.insert("CHECK_DONTCHECKHISTORY".into(), false);
    settings.prepare_history();
    assert_eq!(settings.recent.as_slice(), std::slice::from_ref(&path));
    settings.options.insert("RADIO_CUSTOMIZELENTH".into(), true);
    settings.values.insert("EDIT_CUSTOMIZELENGTHVAL".into(), "16".into());
    assert!(settings.recent_label(&path).ends_with("λ.txt"));
    assert!(settings.recent_label(&path).chars().count() <= 16);
    settings.values.insert("EDIT_MAXNBFILEVAL".into(), "0".into());
    settings.remember_closed(path);
    assert!(settings.recent.is_empty());
}

#[gpui_kit::test]
fn recent_menu_tracks_final_close_reopen_and_clear(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let files = ["first.txt", "second.txt"].map(|name| {
        let p = dir.path().join(name);
        fs::write(&p, name).unwrap();
        p.canonicalize().unwrap()
    });
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, ..Default::default() }, files.to_vec(), w, cx)
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.docs.len(), 2);
        assert!(pad.settings.recent.is_empty());
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.dispatch("FILE_CLOSE", w, cx);
        assert!(pad.settings.recent.is_empty());
        pad.dispatch("FILE_CLOSE", w, cx);
        assert_eq!(pad.settings.recent, [files[1].clone()]);
    });
    cx.simulate_keystrokes("ctrl-shift-t");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().name, "second.txt");
        assert!(pad.settings.recent.is_empty());
        pad.dispatch("FILE_CLOSEALL", w, cx);
        assert_eq!(pad.settings.recent, [files[1].clone(), files[0].clone()]);
        pad.toggle_option("CHECK_INSUBMENU", w, cx);
        pad.open_menu(0, cx);
        let list = &pad.menu.levels[0].0.iter().find(|m| m.label == "Recent Files").unwrap().items;
        assert_eq!(list[0].id, "recent:0");
        assert_eq!(list[3].id, "FILE_RESTORELASTCLOSEDFILE");
        assert_eq!(list[4].id, "OPEN_ALL_RECENT_FILE");
        assert_eq!(list[5].id, "CLEAN_RECENT_FILE_LIST");
        pad.dispatch("OPEN_ALL_RECENT_FILE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.settings.recent.is_empty());
        assert_eq!(pad.docs.len(), 2);
        assert_eq!(pad.doc().name, "second.txt");
        pad.dispatch("FILE_CLOSE", w, cx);
        pad.dispatch("CLEAN_RECENT_FILE_LIST", w, cx);
        assert!(pad.settings.recent.is_empty());
        assert!(files.iter().all(|p| p.is_file()));
    });
}
