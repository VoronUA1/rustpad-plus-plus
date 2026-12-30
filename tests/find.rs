use crate::{
    editor::search::Query,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::fs;

#[test]
fn folder_scope_and_regular_expression_flags() {
    let dir = tempfile::tempdir().unwrap();
    for folder in ["", ".hidden", "nested"] {
        fs::create_dir_all(dir.path().join(folder)).unwrap();
        fs::write(dir.path().join(folder).join("read.txt"), "match").unwrap();
        fs::write(dir.path().join(folder).join("skip.rs"), "match").unwrap()
    }
    let mut query = Query {
        find: "match".into(),
        directory: dir.path().display().to_string(),
        filter: "*.txt".into(),
        ..Default::default()
    };
    assert_eq!(query.files().unwrap().len(), 1);
    query.recursive = true;
    assert_eq!(query.files().unwrap().len(), 2);
    query.hidden = true;
    assert_eq!(query.files().unwrap().len(), 3);
    query.regex = true;
    query.find = "a.b".into();
    assert!(!query.compile().unwrap().is_match("a\nb"));
    query.dot_newline = true;
    assert!(query.compile().unwrap().is_match("a\nb"));
}

#[gpui_kit::test]
fn replace_with_selection_and_multiple_documents(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "aa aa aa".into(), false, w, cx);
        pad.highlight(3..5, cx);
        pad.dispatch("SEARCH_REPLACE", w, cx);
        pad.query.in_selection = true;
        pad.fields[1].update(cx, |i, cx| i.set_value("ββ", w, cx));
        pad.answer("replace_all", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "aa ββ aa");
        assert_eq!(pad.query.scope, 3..7);
        pad.cancel(w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "aa".into(), true, w, cx);
        pad.current().readonly = true;
        pad.blank(w, cx);
        pad.replace(0..0, "aa".into(), true, w, cx);
        pad.dispatch("SEARCH_REPLACE", w, cx);
        pad.fields[1].update(cx, |i, cx| i.set_value("new", w, cx));
        pad.answer("replace_open", w, cx);
        assert_eq!(pad.active, 2);
        assert_eq!(pad.docs[0].input.read(cx).value().as_str(), "new ββ new");
        assert_eq!(pad.docs[1].input.read(cx).value().as_str(), "aa");
        assert_eq!(pad.docs[2].input.read(cx).value().as_str(), "new");
        pad.answer("MARK", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("new", w, cx));
        pad.query.bookmark = true;
        pad.answer("mark", w, cx);
        assert_eq!(pad.doc().bookmarks.get_ranges(cx).len(), 1);
        assert_eq!(pad.doc().marks[0].get_ranges(cx).len(), 1);
        pad.answer("clear", w, cx);
        assert!(pad.doc().marks[0].get_ranges(cx).is_empty())
    })
}

#[gpui_kit::test]
fn keyboard_folder_order_and_cancellation(cx: &mut TestAppContext) {
    use gpui_kit::Focusable;
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("sample.txt"), "match").unwrap();
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-shift-f");
    for (key, field) in [("tab", 1), ("tab", 3), ("tab", 2), ("tab", 0), ("shift-tab", 2)] {
        cx.simulate_keystrokes(key);
        pad.update_in(cx, |pad, w, cx| assert!(pad.fields[field].read(cx).focus_handle(cx).is_focused(w)));
    }
    pad.update_in(cx, |pad, w, cx| {
        pad.fields[0].update(cx, |i, cx| i.set_value("match", w, cx));
        pad.fields[2].update(cx, |i, cx| i.set_value(root.path().display().to_string(), w, cx));
        pad.answer("files", w, cx);
        let request = pad.folder_job.clone();
        pad.cancel(w, cx);
        assert!(request.cancelled());
        pad.dispatch("SEARCH_FIND", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "FIND");
        assert!(!pad.workspace.results_visible);
    });
}

#[gpui_kit::test]
fn cancelled_folder_replacement_leaves_files_untouched(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("sample.txt");
    fs::write(&path, "match").unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("SEARCH_FINDINFILES", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("match", w, cx));
        pad.fields[2].update(cx, |i, cx| i.set_value(root.path().display().to_string(), w, cx));
        pad.answer("replace_files", w, cx);
        pad.answer("ok", w, cx);
        pad.answer("cancel", w, cx);
        assert!(pad.folder_job.cancelled());
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(path).unwrap(), "match");
    pad.update_in(cx, |pad, _, _| {
        assert!(!pad.waiting);
        assert_eq!(pad.dialog, "FINDINFILES");
        assert!(pad.message.starts_with("Cancelled"));
    });
}

#[gpui_kit::test]
fn result_groups_expand_for_navigation_and_retain_search_counts(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "λ λ".into(), false, w, cx);
        pad.blank(w, cx);
        pad.blank(w, cx);
        pad.replace(0..0, "λ".into(), true, w, cx);
        pad.settings.options.insert("CHECK_FINDDLG_ALWAYS_VISIBLE".into(), true);
        pad.dispatch("SEARCH_FIND", w, cx);
        pad.answer("all", w, cx);
        assert_eq!(pad.dialog, "FIND");
        pad.cancel(w, cx);
        let ws = &mut pad.workspace.history.entries[0];
        assert_eq!(ws.finder.query, "λ");
        assert_eq!(ws.finder.file_count(), 2);
        assert_eq!(ws.finder.searched, 3);
        assert_eq!(ws.finder.rows.len(), 4);
        assert_eq!(ws.finder.rows[0].hits, 0..2);
        ws.finder.toggle(Some(0), &ws.results);
        assert_eq!(ws.finder.rows.len(), 3);
        ws.finder.toggle(None, &ws.results);
        assert!(ws.finder.rows.is_empty());
        pad.go_hit(1, w, cx);
        assert_eq!(pad.workspace.history.entries[0].finder.rows.len(), 4);
        assert_eq!(pad.active, 0);
        assert_eq!(pad.input().read(cx).selected_range(), 3..5);
    });
    cx.run_until_parked();
}

#[test]
fn long_unicode_result_previews_include_the_match() {
    let text = format!("λ {} λ", "界".repeat(600));
    let mut hits = Vec::new();
    let re = Query { find: "λ".into(), ..Default::default() }.compile().unwrap();
    crate::editor::search::collect(&text, &re, std::path::Path::new("sample"), None, 0..text.len(), &mut hits)
        .unwrap();
    assert_eq!(hits.len(), 2);
    for hit in &hits {
        assert_eq!(&hit.preview[hit.range.start - hit.preview_start..hit.range.end - hit.preview_start], "λ");
    }
    let mut finder = crate::state::finder::Finder::new(&hits, "λ".into(), 1, true);
    assert_eq!(finder.reveal(1, &hits), 2);
}

#[gpui_kit::test]
fn on_disk_search_and_replace_preserve_open_drafts(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("saved.txt");
    fs::write(&path, "id=42\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000))
        .unwrap();
    let (pad, cx) = cx.add_window_view(|w, cx| {
        Pad::new(Settings { updates: false, ..Default::default() }, vec![path.clone()], w, cx)
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "δ draft ".into(), false, w, cx);
        pad.toggle_option("CHECK_FIF_IGNOREOPENEDFILES", w, cx);
        pad.dispatch("SEARCH_FINDINFILES", w, cx);
        pad.query.regex = true;
        pad.fields[0].update(cx, |i, cx| i.set_value(r"(?<=id=)(\d+)", w, cx));
        pad.answer("files", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let hit = &pad.workspace.history.entries[0].results[0];
        assert_eq!(hit.document, None);
        assert_eq!(hit.range, 3..5);
        pad.go_hit(0, w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 12..14);
        pad.dispatch("SEARCH_FINDINFILES", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value(r"(?<=id=)(\d+)", w, cx));
        pad.fields[1].update(cx, |i, cx| i.set_value("[$1]", w, cx));
        pad.answer("replace_files", w, cx);
        assert!(pad.message.contains("open drafts"));
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&path).unwrap(), "id=[42]\n");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "δ draft id=42\n");
        pad.cancel(w, cx);
        pad.check_disk(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "external");
        pad.answer("no", w, cx);
        assert!(pad.doc().changed());
        assert_eq!(pad.input().read(cx).value().as_str(), "δ draft id=42\n");
    });
}
