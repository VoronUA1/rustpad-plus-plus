use crate::{
    editor::encoding::Format,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::fs;

fn init(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init)
}

fn settings() -> Settings {
    Settings { updates: false, ..Default::default() }
}

#[gpui_kit::test]
fn cancel_close_all_keeps_unmodified_tabs(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.blank(w, cx);
        pad.replace(0..0, "abc".into(), false, w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "xyz".into(), false, w, cx);
        pad.dispatch("FILE_CLOSEALL", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.answer("discard", w, cx);
        assert_eq!(pad.doc().name, "new 3");
        pad.answer("cancel", w, cx);
        assert_eq!(pad.docs.len(), 3);
        assert_eq!(pad.docs[1].input.read(cx).value().as_str(), "abc");
        pad.dispatch("FILE_CLOSEALL_UNCHANGED", w, cx);
        assert_eq!(pad.docs.len(), 2);
        pad.dispatch("PIN", w, cx);
        pad.dispatch("FILE_CLOSEALL_BUT_PINNED", w, cx);
        pad.answer("discard", w, cx);
        assert_eq!(pad.docs.len(), 1);
        assert!(pad.doc().pinned);
    })
}

#[gpui_kit::test]
fn cloned_editor_tracks_edits(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.replace(0..0, "one".into(), false, w, cx);
        let mirror = pad.doc().mirror.as_ref().unwrap().input.clone();
        assert_eq!(mirror.read(cx).value().as_str(), "one");
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let mirror = pad.doc().mirror.as_ref().unwrap().input.clone();
        mirror.update(cx, |i, cx| {
            i.set_selected_range(0..3, cx);
            i.replace("two", w, cx);
            cx.emit(gpui_kit::component::input::InputEvent::Change)
        });
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "two");
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        assert!(pad.doc().mirror.is_some());
        assert!(!pad.workspace.right_active);
        assert_eq!(pad.input().read(cx).value().as_str(), "two");
        pad.dispatch("FILE_CLOSE", w, cx);
        assert!(pad.doc().mirror.is_none());
        assert_eq!(pad.input().read(cx).value().as_str(), "two");
    })
}

#[gpui_kit::test]
fn save_preserves_unicode_and_refuses_disk_conflicts(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.rs");
    fs::write(&path, "alpha\r\nbeta").unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![path.clone()], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().language, "RUST");
        pad.replace(0..5, "γ".into(), false, w, cx);
        pad.dispatch("FILE_SAVE", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&path).unwrap(), "γ\r\nbeta");
    fs::write(&path, "external").unwrap();
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.doc().changed());
        pad.current().modified = None;
        pad.replace(0..0, "local".into(), false, w, cx);
        pad.dispatch("FILE_SAVE", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&path).unwrap(), "external");
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.doc().changed());
        assert_eq!(pad.dialog, "message");
    });
}

#[gpui_kit::test]
fn dialog_replacements_and_read_only(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.add(None, "two trees\ntwo rocks".into(), Format::default(), None, w, cx);
        pad.query.find = "two".into();
        pad.query.replace = "three".into();
        pad.dispatch("SEARCH_REPLACE", w, cx);
        pad.answer("replace_all", w, cx);
        pad.cancel(w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "three trees\nthree rocks");
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
        pad.highlight(0..5, cx);
        pad.dispatch("EDIT_UPPERCASE", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "three trees\nthree rocks");
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
        pad.dispatch("FORMAT_TOUNIX", w, cx);
        assert_eq!(pad.doc().format.eol, "\n");
        pad.dispatch("FORMAT_CONV2_UTF_16LE", w, cx);
        assert_eq!(pad.doc().format.encoding, "UTF_16LE");
    })
}

#[gpui_kit::test]
fn completions_and_macro_insertions(cx: &mut TestAppContext) {
    init(cx);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("LANG_RUST", w, cx);
        pad.replace(0..0, "matchin".into(), false, w, cx);
        pad.replace(0..7, "conti".into(), false, w, cx);
        pad.dispatch("EDIT_AUTOCOMPLETE", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "continue");
        pad.recorded = vec!["insert:!".into()];
        pad.play(3, w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "continue!!!");
    })
}

#[gpui_kit::test]
fn draft_session_restores_without_overwriting_disk(cx: &mut TestAppContext) {
    use crate::foundation::session::Store;
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    assert!(Store::open(dir.path()).unwrap().is_none());
    let path = dir.path().join("draft.rs");
    fs::write(&path, "original").unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.add(Some(path.clone()), "original".into(), Format::default(), None, w, cx);
        pad.replace(0..8, "değişiklik".into(), true, w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "başlık\n📝".into(), false, w, cx);
        pad.dispatch("PIN", w, cx);
        pad.dispatch("FILE_CLOSE", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.answer("cancel", w, cx);
        pad.checkpoint(w, cx)
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&path).unwrap(), "original");
    fs::write(&path, "external").unwrap();
    store.write(0, None).unwrap();
    let snapshot = store.read().unwrap().unwrap();
    let tabs = snapshot.tabs.into_iter().map(|t| t.recover().unwrap().unwrap()).collect();
    pad.update_in(cx, |pad, w, cx| {
        pad.restore_tabs(tabs, snapshot.active, w, cx);
        assert_eq!(pad.docs.len(), 3);
        assert_eq!(pad.active, 0);
        assert_eq!(pad.input().read(cx).value().as_str(), "başlık\n📝");
        assert!(pad.doc().pinned && pad.doc().changed());
        assert_eq!(pad.docs[2].path.as_deref(), Some(path.as_path()));
        pad.select(2, w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "değişiklik");
        assert_eq!(pad.doc().saved.as_str(), "external");
        assert!(pad.doc().changed());
        pad.dispatch("FILE_SAVE", w, cx)
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(path).unwrap(), "external");
}

#[test]
fn backup_modes_preserve_previous_contents() {
    use crate::foundation::session::backup_on_save;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.txt");
    let mut s = settings();
    fs::write(&path, "old").unwrap();
    backup_on_save(&path, &s).unwrap();
    assert!(!dir.path().join("sample.txt.bak").exists());
    s.backup_mode = 1;
    backup_on_save(&path, &s).unwrap();
    assert_eq!(fs::read_to_string(dir.path().join("sample.txt.bak")).unwrap(), "old");
    s.backup_mode = 2;
    s.options.insert("BACKUPDIR_CHECK".into(), true);
    s.backup_directory = dir.path().join("archive").display().to_string();
    backup_on_save(&path, &s).unwrap();
    backup_on_save(&path, &s).unwrap();
    assert_eq!(fs::read_dir(s.backup_directory).unwrap().count(), 2);
}

#[gpui_kit::test]
fn save_all_confirms_across_views_and_remembers_always_yes(cx: &mut TestAppContext) {
    init(cx);
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.txt");
    let second = dir.path().join("second.txt");
    fs::write(&first, "first").unwrap();
    fs::write(&second, "second").unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings(), vec![first.clone(), second.clone()], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.select(1, w, cx);
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
        pad.replace(0..0, "B".into(), false, w, cx);
        pad.switch_view(false, w, cx);
        pad.replace(0..0, "A".into(), false, w, cx);
    });
    cx.simulate_keystrokes("ctrl-shift-s");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.dialog, "save_all"));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&first).unwrap(), "first");
    assert_eq!(fs::read_to_string(&second).unwrap(), "second");
    cx.simulate_keystrokes("ctrl-shift-s shift-tab enter");
    pad.update_in(cx, |pad, _, _| assert!(pad.dialog.is_empty() && pad.option_checked("CHECK_SAVEALLCONFIRM")));
    cx.simulate_keystrokes("ctrl-shift-s tab enter");
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&first).unwrap(), "Afirst");
    assert_eq!(fs::read_to_string(&second).unwrap(), "Bsecond");
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.waiting && !pad.workspace.right_active);
        assert!(!pad.option_checked("CHECK_SAVEALLCONFIRM"));
        assert_eq!(pad.doc().name, "first.txt");
        pad.toggle_option("CHECK_SAVEALLCONFIRM", w, cx);
        pad.replace(0..0, "C".into(), false, w, cx);
        pad.dispatch("FILE_SAVEALL", w, cx);
        assert!(pad.dialog.is_empty());
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(first).unwrap(), "CAfirst");
}
