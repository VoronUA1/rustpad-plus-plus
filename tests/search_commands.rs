use crate::{
    editor::search::Query,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::fs;

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[test]
fn extended_escapes_are_decoded_once() {
    let q = Query {
        find: r"\b01000001\o102\d067\x44\u03BB\uD83D\uDE80\0\t\r\n".into(),
        replace: r"\\n\q\xZZ\o99\uAB".into(),
        extended: true,
        ..Default::default()
    };
    assert_eq!(q.replaced("ABCDλ🚀\0\t\n").unwrap(), r"\n\q\xZZ\o99\uAB");
}

#[test]
fn replace_one_preserves_match_context() {
    let q = Query { find: "(a*)".into(), replace: "<$1>".into(), regex: true, ..Default::default() };
    let re = q.compile().unwrap();
    assert_eq!(q.replacement_at(&re, "aab", &(0..2)).unwrap().unwrap(), "<aa>");
    assert!(q.replacement_at(&re, "aab", &(0..1)).unwrap().is_none());
}

#[test]
fn file_filters_apply_exclusions_at_the_right_depth() {
    let dir = tempfile::tempdir().unwrap();
    for file in [
        "README",
        "root.txt",
        "tmp.obj",
        "tests/a.txt",
        "code/tests/b.TXT",
        "code/logs/output.txt",
        "log/file.txt",
        "bin64/debug.txt",
        "other.rs",
    ] {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "hit").unwrap();
    }
    let mut query = Query {
        find: "hit".into(),
        filter: r"!*.obj !\tests !\bin* !+\log*".into(),
        recursive: true,
        directory: dir.path().display().to_string(),
        ..Default::default()
    };
    let mut files: Vec<_> = query
        .files()
        .unwrap()
        .iter()
        .map(|h| h.path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(files, ["README", "b.TXT", "other.rs", "root.txt"]);
    query.filter = r"*.txt;*.rs !+\tests !+\bin* !+\log* !root.?xt".into();
    let hits = query.files().unwrap();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].path.ends_with("other.rs"));
}

#[gpui_kit::test]
fn volatile_search_is_literal_and_does_not_replace_history(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "A.b anB xa.By".into(), false, w, cx);
        pad.query.find = "a.*".into();
        pad.query.regex = true;
        pad.query.case = true;
        pad.query.word = true;
        pad.query.wrap = false;
        pad.highlight(0..3, cx);
        pad.dispatch("SEARCH_VOLATILE_FINDPREV", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 9..12);
        assert_eq!(pad.query.find, "a.*");
        assert!(pad.query.regex && pad.query.case && pad.query.word && !pad.query.wrap);
        pad.highlight(0..0, cx);
        pad.dispatch("SEARCH_VOLATILE_FINDNEXT", w, cx);
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.query.find, "a.*");
    });
}

#[gpui_kit::test]
fn find_selection_uses_current_word_and_respects_threshold(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "αβ αβ".into(), false, w, cx);
        pad.highlight(2..2, cx);
        pad.dispatch("SEARCH_SETANDFINDNEXT", w, cx);
        assert_eq!(pad.input().read(cx).selected_range(), 5..9);
        assert_eq!(pad.query.find, "αβ");
        pad.settings.values.insert("FILLFINDWHAT_THRESHOLD_EDIT".into(), "1".into());
        pad.query.find = "prior".into();
        pad.dispatch("SEARCH_SETANDFINDPREV", w, cx);
        assert_eq!(pad.query.find, "prior");
    });
}

#[gpui_kit::test]
fn styles_accumulate_and_are_separate_from_search_marks(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "One ONE lone two".into(), false, w, cx);
        pad.highlight(1..1, cx);
        pad.dispatch("SEARCH_MARKALLEXT1", w, cx);
        assert_eq!(pad.doc().marks[1].get_ranges(cx), [0..3, 4..7]);
        pad.highlight(14..14, cx);
        pad.dispatch("SEARCH_MARKONEEXT1", w, cx);
        assert_eq!(pad.doc().marks[1].get_ranges(cx), [0..3, 4..7, 13..16]);
        pad.mark(0, std::iter::once(8..12).collect(), cx);
        pad.dispatch("SEARCH_ALLSTYLESTOCLIP", w, cx);
        assert_eq!(pad.workspace.clipboard[0], "One\nONE\ntwo");
        pad.dispatch("SEARCH_CLEARALLMARKS", w, cx);
        assert!(pad.doc().marks[1].get_ranges(cx).is_empty());
        assert_eq!(pad.doc().marks[0].get_ranges(cx).first(), Some(&(8..12)));
        pad.settings.options.insert("CHECK_MARKALLCASESENSITIVE".into(), true);
        pad.highlight(0..3, cx);
        pad.dispatch("SEARCH_MARKALLEXT2", w, cx);
        assert_eq!(pad.doc().marks[2].get_ranges(cx).len(), 1);
    })
}

#[gpui_kit::test]
fn results_navigate_every_match_even_when_grouped(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "λ abc abc\nabc".into(), false, w, cx);
        pad.highlight(3..6, cx);
        pad.dispatch("SEARCH_FIND", w, cx);
        pad.answer("current", w, cx);
        assert_eq!(pad.workspace.history.entries[0].finder.rows.len(), 3);
        assert_eq!(pad.workspace.history.entries[0].finder.rows[1].hits, 0..2);
        assert_eq!(pad.workspace.history.entries[0].finder.rows[2].hits, 2..3);
        assert_eq!(pad.workspace.history.entries[0].results.len(), 3);
        assert!(pad.workspace.history.entries[0].hit.is_none());
    });
    cx.run_until_parked();
    for (key, expected) in [("f4", 3..6), ("f4", 7..10), ("shift-f4", 3..6), ("shift-f4", 11..14)] {
        cx.simulate_keystrokes(key);
        pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).selected_range(), expected));
    }
}

#[gpui_kit::test]
fn multiline_hits_keep_document_identity_and_utf8_ranges(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "π x\ny".into(), false, w, cx);
        pad.highlight(3..6, cx);
        pad.dispatch("SEARCH_FIND", w, cx);
        pad.answer("all", w, cx);
        assert_eq!(pad.workspace.history.entries[0].results.len(), 1);
        let id = pad.doc().id;
        pad.current().name = "renamed".into();
        pad.blank(w, cx);
        pad.dispatch("SEARCH_GOTONEXTFOUND", w, cx);
        assert_eq!(pad.doc().id, id);
        assert_eq!(pad.input().read(cx).selected_range(), 3..6);
    });
}

#[gpui_kit::test]
fn find_in_files_can_retry_and_open_matches(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("sample.txt");
    fs::write(&path, "π match").unwrap();
    let (pad, cx) = setup(cx);
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-f ctrl-shift-f");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "FINDINFILES");
        pad.fields[0].update(cx, |i, cx| i.set_value("match", w, cx));
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "FINDINFILES");
        assert_eq!(pad.message, "Choose a search directory.");
        pad.fields[2].update(cx, |i, cx| i.set_value(format!("\"{}\"", root.path().display()), w, cx));
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.workspace.history.entries[0].results.len(), 1);
    });
    cx.simulate_keystrokes("f4");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.doc().path, Some(path.canonicalize().unwrap()));
        assert_eq!(pad.input().read(cx).selected_range(), 3..8);
    });
}

#[gpui_kit::test]
fn folder_replace_has_safe_default_and_preserves_file_formats(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("first.txt");
    let second = root.path().join("second.txt");
    let mixed = root.path().join("mixed.txt");
    let binary = root.path().join("binary.txt");
    fs::write(&path, b"\xef\xbb\xbfold\r\nold").unwrap();
    let format = crate::editor::encoding::Format { encoding: "UTF_16LE".into(), eol: "\n" };
    fs::write(&second, format.encode("old\nβ").unwrap()).unwrap();
    fs::write(&mixed, "old\r\nold\n").unwrap();
    fs::write(&binary, b"old\0").unwrap();
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| pad.open_paths(vec![path.clone()], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx));
    cx.simulate_keystrokes("ctrl-shift-f");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "FINDINFILES");
        pad.fields[0].update(cx, |i, cx| i.set_value("old", w, cx));
        pad.fields[1].update(cx, |i, cx| i.set_value("new", w, cx));
        pad.answer("replace_files", w, cx);
        assert_eq!(pad.dialog, "confirm_folder");
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(fs::read(&path).unwrap(), b"\xef\xbb\xbfold\r\nold");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "FINDINFILES");
        pad.answer("replace_files", w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.message, "Replacements 3 · Files 2 · Skipped 2");
        assert!(!pad.doc().changed());
        assert_eq!(pad.input().read(cx).value().as_str(), "new\nnew");
        assert_eq!(pad.doc().input.read(cx).value().as_str(), "new\nnew");
    });
    assert_eq!(fs::read(&path).unwrap(), b"\xef\xbb\xbfnew\r\nnew");
    assert_eq!(fs::read(second).unwrap(), format.encode("new\nβ").unwrap());
    assert_eq!(fs::read(mixed).unwrap(), b"old\r\nold\n");
    assert_eq!(fs::read(binary).unwrap(), b"old\0");
}

#[gpui_kit::test]
fn file_search_uses_drafts_without_saving_them(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("draft.txt");
    fs::write(&path, "disk").unwrap();
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| pad.open_paths(vec![path.clone()], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "draft ".into(), false, w, cx);
        pad.dispatch("SEARCH_FINDINFILES", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("disk", w, cx));
        pad.answer("replace_files", w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.message.ends_with("Skipped 1"));
        pad.answer("files", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(path).unwrap(), "disk");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.history.entries[0].results[0].document, Some(pad.doc().id));
        assert_eq!(pad.workspace.history.entries[0].results[0].range, 6..10);
    });
}
