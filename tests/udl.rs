use crate::foundation::udl::{Language, Library, export, indexed, parse};
use std::{fs, path::Path};

fn sample() -> Language {
    Language { name: "Logic & λ".into(), ext: "logic lg".into(), ..Language::default() }
}

#[test]
fn round_trip_language_and_comments() {
    let mut l = sample();
    l.global.insert("caseIgnored".into(), "yes".into());
    l.lists.insert("Comments".into(), "00# 00// 01 02((EOL)) 03<!-- 04-->".into());
    l.styles.entry("KEYWORDS1".into()).or_default().insert("fgColor".into(), "FF0011".into());
    let xml = export(std::slice::from_ref(&l));
    assert_eq!(parse(&xml).unwrap(), vec![l.clone()]);
    let comments = l.comments();
    assert_eq!(comments.comment_line, "#");
    assert_eq!(comments.comment_start, "<!--");
    assert_eq!(comments.comment_end, "-->");
    assert_eq!(indexed("00[ 00{ 01 02((EOL ])) 02}", 3)[2], ["((EOL ]))", "}"]);
    assert!(parse("<UserLang name='Empty'/>").is_err());
}

#[test]
fn load_languages_from_profile_and_prefer_matching_theme() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("userDefineLangs");
    fs::create_dir(&folder).unwrap();
    fs::write(dir.path().join("userDefineLang.xml"), export(&[sample()])).unwrap();
    let dark = Language { name: "Dark".into(), dark: true, ..sample() };
    fs::write(folder.join("dark.XML"), export(&[dark])).unwrap();
    fs::write(folder.join("invalid.xml"), "<bad>").unwrap();
    let library = Library::load(dir.path());
    assert_eq!(library.errors.len(), 1);
    assert_eq!(library.detect(Path::new("a.LG"), true), "UDL:Dark");
    assert_eq!(library.detect(Path::new("a.logic"), false), "UDL:Logic & λ");
    assert_eq!(library.get("UDL:Logic & λ"), Some(&sample()));
}

#[test]
fn syntax_handles_unicode_nested_styles_prefixes_continuation_and_folding() {
    use crate::editor::udl::highlight;
    let mut l = sample();
    l.global.insert("caseIgnored".into(), "yes".into());
    l.global.insert("forcePureLC".into(), "2".into());
    l.prefix.insert("Keywords1".into(), "yes".into());
    for (name, value) in [
        ("Comments", r"00# 01\ 02 03/* 04*/"),
        ("Keywords1", "λ"),
        ("Keywords2", "say"),
        ("Delimiters", r#"00" 01\ 02""#),
        ("Folders in code1, open", "{"),
        ("Folders in code1, close", "}"),
        ("Numbers, prefix2", "0x"),
        ("Numbers, extras2", "A B C D E F"),
    ] {
        l.lists.insert(name.into(), value.into());
    }
    l.styles.entry("DELIMITERS1".into()).or_default().insert("nesting".into(), "1024".into());
    let text = "{\nΛambda # say 0xCAFE\n  # say\\\nsay\n\"say λone \\\"\" /* say */\n}";
    let result = highlight(text, &l);
    let extract =
        |n| result.spans.iter().filter(|(_, i)| *i == n).map(|(r, _)| &text[r.clone()]).collect::<Vec<_>>();
    assert_eq!(extract(4), ["Λambda", "λone"]);
    assert_eq!(extract(5), ["say"]);
    assert_eq!(extract(3), ["0xCAFE"]);
    assert_eq!(extract(2), ["# say\\\nsay\n"]);
    assert_eq!(extract(1), ["/* say */"]);
    assert_eq!(result.folds.len(), 1);
    assert_eq!(result.folds[0].end_line, 6);
}

#[gpui_kit::test]
fn language_commands_refresh_and_clear_highlights(cx: &mut gpui_kit::TestAppContext) {
    use crate::{
        foundation::{Settings, catalog},
        state::Pad,
    };
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        let mut lang = sample();
        lang.lists.insert("Keywords1".into(), "hello".into());
        lang.styles.entry("KEYWORDS1".into()).or_default().insert("fgColor".into(), "CC0000".into());
        pad.workspace.languages.languages.push(lang);
        pad.dispatch("LANG_UDL:Logic & λ", w, cx);
        pad.replace(0..0, "hello λ".into(), false, w, cx);
        pad.replace(0..0, "λ ".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().decorations.syntax.get_ranges(cx), vec![3..8]);
        pad.dispatch("LANG_TEXT", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert!(pad.doc().decorations.syntax.get_ranges(cx).is_empty()));
}

#[test]
fn profile_overrides_preserve_source_and_detect_external_changes() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("userDefineLang.xml");
    let original = export(&[sample()]);
    fs::write(&source, &original).unwrap();
    let mut lib = Library::load(temp.path());
    lib.languages[0].ext = "abc".into();
    lib.save().unwrap().write().unwrap();
    let mut lib = Library::load(temp.path());
    assert_eq!(lib.languages[0].ext, "abc");
    lib.languages.remove(0);
    let saved = lib.save().unwrap().write().unwrap();
    lib.saved(saved);
    assert!(Library::load(temp.path()).get("UDL:Logic & λ").is_none());
    assert_eq!(fs::read_to_string(&source).unwrap(), original);
    let path = temp.path().join("rustpad-languages.xml");
    fs::write(&path, "external edit").unwrap();
    assert!(lib.save().unwrap().write().is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "external edit");
}

#[gpui_kit::test]
fn language_form_handles_tabs_style_cancel_save_and_reload(cx: &mut gpui_kit::TestAppContext) {
    use crate::{
        foundation::{Settings, catalog},
        state::Pad,
    };
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let temp = tempfile::tempdir().unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.workspace.languages = Library::load(temp.path());
        pad.dispatch("LANG_USER_DLG", w, cx);
        assert_eq!(pad.workspace.udl.inputs.len(), 9);
        pad.language_action("ADDNEW_BUTTON", w, cx);
        pad.fields[0].update(cx, |f, cx| f.set_value("Logic", w, cx));
    });
    cx.simulate_keystrokes("enter ctrl-tab");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.udl.tab, 1);
        assert_eq!(pad.selected_language().name, "Logic");
        pad.language_action("prefix:Keywords1", w, cx);
        pad.language_action("style:KEYWORDS1", w, cx);
        pad.language_action("fontStyle:1", w, cx);
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.selected_language().styles.is_empty());
        pad.language_action("style:KEYWORDS1", w, cx);
        pad.language_action("fontStyle:0", w, cx);
        pad.language_action("fgColor=FF0000", w, cx);
        pad.language_action("IDOK", w, cx);
        pad.language_action("tab:2", w, cx);
        let input = &pad.workspace.udl.inputs.iter().find(|(id, _)| *id == "Comments:0").unwrap().1;
        input.update(cx, |i, cx| i.focus(w, cx));
    });
    cx.simulate_keystrokes("x y");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.selected_language().comments().comment_line, "xy");
        pad.language_action("close", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(pad.dialog.is_empty(), "{}", pad.workspace.udl.error));
    let lib = Library::load(temp.path());
    let lang = lib.get("UDL:Logic").unwrap();
    assert_eq!(lang.prefix["Keywords1"], "yes");
    assert_eq!(lang.styles["KEYWORDS1"]["fontStyle"], "1");
    assert_eq!(lang.styles["KEYWORDS1"]["fgColor"], "FF0000");
    assert_eq!(lang.comments().comment_line, "xy");
}

#[test]
fn comment_and_code_folds_include_closing_lines_and_optional_blanks() {
    use crate::editor::udl::highlight;
    use gpui_kit::component::input::FoldRange;
    let mut l = sample();
    l.global.insert("allowFoldOfComments".into(), "yes".into());
    l.lists.insert("Comments".into(), "00# 01 02 03/* 04*/".into());
    l.lists.insert("Folders in code2, open".into(), "begin".into());
    l.lists.insert("Folders in code2, close".into(), "end".into());
    let text = " # a\n # b\n\nbegin\nend\n\n/*\n*/";
    assert_eq!(highlight(text, &l).folds, [FoldRange::new(0, 2), FoldRange::new(3, 5), FoldRange::new(6, 8)]);
    l.global.insert("foldCompact".into(), "yes".into());
    assert_eq!(highlight(text, &l).folds, [FoldRange::new(0, 3), FoldRange::new(3, 6), FoldRange::new(6, 8)]);
}

#[test]
fn bundled_markdown_chooses_light_and_dark_and_styles_real_text() {
    use crate::editor::udl::highlight;
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::load(dir.path());
    assert!(lib.errors.is_empty());
    let path = Path::new("readme.MD");
    for dark in [false, true] {
        let lang = lib.get(&lib.detect(path, dark)).unwrap();
        assert_eq!(lang.dark, dark);
        let text = "# Title\n**bold**\n<!-- hidden -->";
        let highlights = highlight(text, lang);
        for (token, index) in [("# Title\n", 2), ("**bold**", 19), ("<!-- hidden -->", 1)] {
            assert!(
                highlights.spans.iter().any(|(r, i)| *i == index && &text[r.clone()] == token),
                "{token}: {:?}",
                highlights.spans
            );
        }
    }
}
