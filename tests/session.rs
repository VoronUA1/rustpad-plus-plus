use crate::{
    app::startup::Startup,
    foundation::{Settings, catalog, session::Store},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::{fs, time::Duration};

fn init(cx: &mut TestAppContext) -> Settings {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    Settings { updates: false, ..Default::default() }
}

#[gpui_kit::test]
fn periodic_snapshots_and_relaunch(cx: &mut TestAppContext) {
    let settings = init(cx);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("untouched.txt");
    fs::write(&path, "on disk").unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings.clone(), vec![path.clone()], w, cx));
    cx.run_until_parked();
    let store = Store::open(dir.path()).unwrap().unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        pad.blank(w, cx);
        pad.replace(0..0, "first\nikinci".into(), false, w, cx);
        pad.highlight(6..12, cx);
        pad.dispatch("SEARCH_TOGGLE_BOOKMARK", w, cx);
    });
    cx.run_until_parked();
    for _ in 0..6 {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    assert!(store.read().unwrap().is_none());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    let saved = store.read().unwrap().unwrap();
    assert_eq!(saved.tabs.len(), 2);
    assert_eq!(saved.tabs[0].draft, None);
    assert_eq!(saved.tabs[1].draft.as_deref(), Some("first\nikinci"));
    assert_eq!(saved.active, 1);
    pad.update_in(cx, |pad, _, _| pad.recovery.store = None);
    drop(store);
    fs::write(&path, "changed outside").unwrap();
    let startup = Startup::from_directory(dir.path(), vec![], &settings).unwrap();
    assert!(startup.paths.is_empty());
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = startup.store;
        pad.restore_tabs(startup.tabs, startup.active, w, cx);
        assert_eq!(pad.active, 1);
        assert_eq!(pad.doc().bookmarks.get_ranges(cx).len(), 1);
        assert_eq!(pad.input().read(cx).selected_range(), 6..12);
        assert_eq!(pad.docs[0].input.read(cx).value().as_str(), "changed outside");
        assert!(!pad.docs[0].changed());
        pad.dispatch("FILE_CLOSE", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.answer("discard", w, cx)
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        let next = pad.recovery.store.as_ref().unwrap().read().unwrap().unwrap();
        assert_eq!(next.tabs.len(), 1);
        assert!(next.tabs[0].draft.is_none())
    })
}

#[gpui_kit::test]
fn input_and_preference_changes(cx: &mut TestAppContext) {
    let settings = init(cx);
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings, vec![], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("SETTING_PREFERENCE", w, cx);
        pad.show_page(7, w, cx);
        pad.toggle_option("RADIO_F_UNIX", w, cx);
        pad.toggle_option("RADIO_UTF16SMALL", w, cx);
        pad.answer("ok", w, cx);
        pad.dispatch("FILE_NEW", w, cx);
        assert_eq!(pad.doc().format.eol, "\n");
        assert_eq!(pad.doc().format.encoding, "UTF_16LE");
        assert!(!pad.doc().changed());
        assert_eq!(pad.docs[0].format.eol, "\r\n");
        pad.toggle_option("AUTOCPARENTHESES_CHECK", w, cx);
        pad.replace(0..0, "şğ".into(), true, w, cx);
        assert!(pad.insert_pair("(", w, cx));
        assert_eq!(pad.input().read(cx).value().as_str(), "(şğ)");
        assert_eq!(pad.input().read(cx).selected_range(), 1..5);
        pad.dispatch("SEARCH_FIND", w, cx);
        assert_eq!(pad.query.find, "şğ");
        pad.cancel(w, cx)
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("f10");
    cx.run_until_parked();
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.menu.root, Some(0));
        assert_eq!(pad.menu.selected, vec![0])
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, _| assert!(pad.menu.levels.is_empty()))
}

#[test]
fn broken_profile_does_not_clear_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("backup");
    fs::create_dir(&folder).unwrap();
    let path = folder.join("session.json");
    fs::write(&path, b"interrupted").unwrap();
    assert!(Startup::from_directory(dir.path(), vec![], &Settings::default()).is_err());
    assert_eq!(fs::read(path).unwrap(), b"interrupted")
}

#[test]
fn command_line_positions_and_literal_names() {
    use crate::app::arguments::Arguments;
    let args =
        Arguments::parse(["-nosession", "-ro", "-n2", "-c3", "-lrust", "--", "-notes"].map(Into::into)).unwrap();
    assert!(args.isolated && args.docs.readonly);
    assert_eq!(args.paths[0], std::path::Path::new("-notes"));
    assert_eq!(args.docs.language.as_deref(), Some("RUST"));
    assert_eq!(args.docs.offset("line\nαβγ"), Some(9));
    let args = Arguments::parse(["-p3"].map(Into::into)).unwrap();
    assert_eq!(args.docs.offset("📝"), Some(0))
}

#[gpui_kit::test]
fn unavailable_files_do_not_block_recovery(cx: &mut TestAppContext) {
    let mut settings = init(cx);
    settings.options.insert("CHECK_KEEPABSENTFILESINSESSION".into(), true);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unavailable.txt");
    fs::write(&path, "original").unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings.clone(), vec![path.clone()], w, cx));
    cx.run_until_parked();
    let store = Store::open(dir.path()).unwrap().unwrap();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.docs.len(), 1);
        pad.blank(w, cx);
        pad.replace(0..0, "unsaved 📝".into(), false, w, cx);
        store.write(1, Some(pad.snapshot(cx))).unwrap();
    });
    drop(store);
    fs::remove_file(&path).unwrap();
    for unavailable in [false, true] {
        if unavailable {
            fs::create_dir(&path).unwrap();
        }
        let startup = Startup::from_directory(dir.path(), vec![], &settings).unwrap();
        assert_eq!(startup.active, 0);
        assert_eq!(startup.tabs.len(), 1);
        assert_eq!(startup.tabs[0].content, "unsaved 📝");
        assert!(startup.tabs[0].changed);
        assert_eq!(startup.missing.len(), 1);
        assert!(startup.missing[0].path.as_ref().unwrap().ends_with("unavailable.txt"));
    }
    fs::remove_dir(&path).unwrap();
    fs::write(&path, "available again").unwrap();
    let startup = Startup::from_directory(dir.path(), vec![], &settings).unwrap();
    assert_eq!(startup.active, 1);
    assert!(startup.missing.is_empty());
    assert_eq!(startup.tabs[0].content, "available again");
    assert_eq!(startup.tabs[1].content, "unsaved 📝");
}

#[gpui_kit::test]
fn second_window_cannot_replace_primary_drafts(cx: &mut TestAppContext) {
    let settings = init(cx);
    let dir = tempfile::tempdir().unwrap();
    let primary = Store::open(dir.path()).unwrap().unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| Pad::new(settings.clone(), vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "original".into(), false, w, cx);
        primary.write(1, Some(pad.snapshot(cx))).unwrap();
        let other = Startup::from_directory(dir.path(), vec![], &settings).unwrap();
        assert!(other.store.is_none() && other.tabs.is_empty());
        pad.recovery.store = other.store;
        pad.replace(0..8, "secondary".into(), false, w, cx);
        pad.checkpoint(w, cx);
        pad.dispatch("FILE_EXIT", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.cancel(w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "secondary");
    });
    cx.run_until_parked();
    drop(primary);
    let restored = Startup::from_directory(dir.path(), vec![], &settings).unwrap();
    assert_eq!(restored.tabs[0].content, "original");
}
