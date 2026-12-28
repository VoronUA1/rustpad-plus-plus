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
