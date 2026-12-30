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

fn expression(find: &str, replace: &str) -> Query {
    Query { regex: true, case: true, find: find.into(), replace: replace.into(), ..Default::default() }
}

#[test]
fn lookarounds_backreferences_and_word_boundaries() {
    let q = expression(r"(?<=id: )(\w+)\h+\1(?=;)", "<$1>");
    assert_eq!(q.replaced("id: λ λ; id: no way;").unwrap(), "id: <λ>; id: no way;");
    assert_eq!(expression(r"\<cat\>", "dog").replaced("cat scatter cat").unwrap(), "dog scatter dog");
    assert_eq!(expression(r"(?s)a\Rb", "x").replaced("a\nb").unwrap(), "x");
}

#[test]
fn keep_out_preserves_prefix_for_single_and_global_replace() {
    let q = expression(r"name=\K(?<word>\w+)", r"\U$+{word}\E");
    let text = "name=αλ name=abc";
    let re = q.compile().unwrap();
    let range = q.next(text, 0..0, false).unwrap().unwrap();
    assert_eq!(&text[range.clone()], "αλ");
    assert_eq!(q.replacement_at(&re, text, &range).unwrap().unwrap(), "ΑΛ");
    assert_eq!(q.replaced(text).unwrap(), "name=ΑΛ name=ABC");
}

#[test]
fn replacement_handles_escapes_casing_and_conditionals() {
    let q = expression(r"(yes)|(no)", r"(?1\U\1\E:\u$2)\t$&\r\n");
    assert_eq!(q.replaced("yesno").unwrap(), "YES\tyes\nNo\tno\n");
    assert_eq!(expression("(abc)", r"$$\\\x21$1").replaced("abc").unwrap(), "$\\!abc");
}

#[test]
fn empty_matches_advance_over_full_unicode_characters() {
    let q = expression("(?=.)", "-");
    assert_eq!(q.replaced("λ🐈z").unwrap(), "-λ-🐈-z");
    assert_eq!(q.next("λ🐈z", 0..0, false).unwrap(), Some(2..2));
    assert_eq!(q.next("λ🐈z", 6..6, true).unwrap(), Some(2..2));
    assert!(expression(r"\C", "x").replaced("λ").is_err());
}

#[test]
fn file_search_uses_the_same_expression_rules() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("logic.txt");
    std::fs::write(&file, "ignore\nmatch id=42\nid=π").unwrap();
    let mut query = expression(r"(?<=id=)\d+", "$0");
    query.directory = dir.path().to_string_lossy().into_owned();
    query.filter = "*.txt".into();
    let hits = query.files().unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].row, 1);
    assert_eq!(hits[0].range, 16..18);
}

#[test]
fn selection_can_start_inside_an_earlier_match() {
    for regex in [true, false] {
        let q = Query { regex, ..expression("aa", "x") };
        let re = q.compile().unwrap();
        assert_eq!(q.next("aaa", 1..1, false).unwrap(), Some(1..3));
        assert_eq!(q.replacement_at(&re, "aaa", &(1..3)).unwrap().as_deref(), Some("x"));
        assert_eq!(q.replace_matches(&re, "aaa").unwrap(), (1, "xa".into()));
        assert_eq!(q.replace_matches(&re, "bbb").unwrap(), (0, String::new()));
    }
}

#[test]
fn expression_mode_ignores_stale_whole_word_option() {
    let q = Query { word: true, ..expression("cat", "hoot") };
    assert_eq!(q.replaced("scatter").unwrap(), "shootter");
    assert_eq!(Query { regex: false, ..q }.replaced("scatter").unwrap(), "scatter");
}

#[gpui_kit::test]
fn replace_shortcut_captures_and_undo(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("names.txt");
    let text = "name=αλ name=abc";
    fs::write(&path, text).unwrap();
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| pad.open_paths(vec![path.clone()], w, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-h");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "REPLACE");
        pad.query.regex = true;
        pad.fields[0].update(cx, |i, cx| i.set_value(r"name=\K(\w+)", w, cx));
        pad.fields[1].update(cx, |i, cx| i.set_value(r"\U$1\E", w, cx));
        pad.answer("replace_all", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "name=ΑΛ name=ABC");
    });
    cx.simulate_keystrokes("escape ctrl-z");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), text);
        assert!(!pad.doc().changed());
    });
    assert_eq!(fs::read_to_string(path).unwrap(), text);
}

#[gpui_kit::test]
fn previous_expression_requires_explicit_preference(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "a1 a2".into(), false, w, cx);
        pad.highlight(5..5, cx);
        pad.query = expression(r"a\d", "");
    });
    cx.simulate_keystrokes("shift-f3");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.dialog, "message");
        assert_eq!(pad.input().read(cx).selected_range(), 5..5);
        pad.settings.options.insert("regexBackward4PowerUser".into(), true);
    });
    cx.simulate_keystrokes("escape shift-f3");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).selected_range(), 3..5));
}
