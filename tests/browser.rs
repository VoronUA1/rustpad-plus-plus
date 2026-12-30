use crate::{
    foundation::{Settings, catalog, platform},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::{fs, path::PathBuf};

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[gpui_kit::test]
fn folders_keep_independent_roots_and_restore_expanded_paths(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    let temp = tempfile::tempdir().unwrap();
    let a = temp.path().join("a");
    let b = temp.path().join("b");
    let nested = a.join("src");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&b).unwrap();
    fs::write(nested.join("file.rs"), "draft").unwrap();
    fs::write(a.join("abc.txt"), "text").unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.folder(a.clone(), w, cx);
        pad.folder(b.clone(), w, cx);
        pad.folder(nested.clone(), w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let browser = &pad.workspace.browser;
        assert_eq!(browser.folders.roots, [a.clone(), b.clone()]);
        assert_eq!(browser.rows.len(), 5);
        assert_eq!(browser.index(), Some(1));
        assert_eq!(browser.rows[2].path, nested.join("file.rs"));
        pad.remember_panel();
        pad.workspace.browser = Default::default();
        pad.restore_panel(false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.browser.rows.len(), 5);
        pad.browser_select(0, w, cx);
    });
    cx.simulate_keystrokes("right delete");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.workspace.browser.folders.roots.len(), 2));
    cx.simulate_keystrokes("home delete");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.browser.folders.roots, [b]);
        pad.dispatch("BROWSER_CLEAR", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.browser.rows.is_empty()));
    assert_eq!(fs::read_to_string(nested.join("file.rs")).unwrap(), "draft");
}

#[gpui_kit::test]
fn browser_locates_a_document_and_searches_its_parent(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    let temp = tempfile::tempdir().unwrap();
    let root = PathBuf::from(platform::display(&temp.path().canonicalize().unwrap()));
    let dir = root.join("src");
    let file = dir.join("hello.txt");
    fs::create_dir(&dir).unwrap();
    fs::write(&file, "hello").unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.folder(root, w, cx);
        pad.open_paths(vec![file.clone()], w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| pad.dispatch("BROWSER_FOLD", w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.browser.rows.len(), 1);
        pad.dispatch("BROWSER_LOCATE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.browser.selected.as_ref(), Some(&file));
        pad.browser_select(2, w, cx);
    });
    cx.simulate_keystrokes("left");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.browser.selected.as_ref(), Some(&dir));
        pad.dispatch("BROWSER_FIND", w, cx);
        assert_eq!(pad.dialog, "FINDINFILES");
        assert_eq!(pad.field(2, cx), platform::display(&dir));
        pad.cancel(w, cx);
    });
}

#[gpui_kit::test]
fn browser_rejects_overlapping_parent_and_detects_removed_root(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("empty");
    fs::create_dir(&folder).unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.folder(folder.clone(), w, cx);
        pad.folder(temp.path().into(), w, cx);
    });
    cx.run_until_parked();
    fs::remove_dir(&folder).unwrap();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.browser.folders.roots, [folder]);
        assert!(!pad.workspace.browser.rows[0].missing);
        pad.check_folders(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.browser.rows[0].missing));
}

#[gpui_kit::test]
fn closing_the_panel_cancels_pending_expansion(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir_all(temp.path().join("src").join("tests")).unwrap();
    pad.update_in(cx, |pad, w, cx| pad.folder(temp.path().into(), w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("BROWSER_UNFOLD", w, cx);
        pad.dispatch("VIEW_FILEBROWSER", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.workspace.panel.is_empty());
        assert_eq!(pad.workspace.browser.rows.len(), 2);
        pad.dispatch("VIEW_FILEBROWSER", w, cx);
        pad.dispatch("BROWSER_UNFOLD", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.workspace.browser.rows.len(), 3));
}
