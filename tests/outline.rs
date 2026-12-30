use crate::{
    editor::{outline, search::Cancellation},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Focusable, TestAppContext};

#[test]
fn function_list_expressions_compile() {
    assert_eq!(outline::validate().unwrap(), 47);
}

#[test]
fn names_follow_language_and_skip_comments() {
    for (language, text, names) in [
        (
            "RUST",
            "/*\nfn skip() {}\n*/\npub(crate) async fn read() {}\nunsafe extern \"C\" fn write() {}",
            vec!["read", "write"],
        ),
        ("GO", "func (s *State) Open() {}\nfunc Close() {}", vec!["Open", "Close"]),
        ("JAVASCRIPT", "export function start() {}\nconst end = async () => {}", vec!["start", "end"]),
        ("PYTHON", "class Container:\n    def run(self): pass\nasync def work(): pass", vec!["Container", "work"]),
        ("CPP", "class Sample {\n void task() {}\n};\nvoid quit() {}", vec!["Sample", "quit"]),
    ] {
        let rows = outline::parse(text, language, &Cancellation::default());
        assert_eq!(rows.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), names, "{language}");
        if matches!(language, "PYTHON" | "CPP") {
            assert_eq!(rows[0].children.len(), 1);
        }
        for row in rows {
            assert_eq!(text[row.range], row.name);
        }
    }
}

#[gpui_kit::test]
fn function_list_restores_sort_filter_and_keyboard_focus(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("LANG_RUST", w, cx);
        pad.replace(0..0, "fn zebra() {}\nfn apple() {}\n".into(), false, w, cx);
        pad.dispatch("VIEW_FUNC_LIST", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.outline.rows[1].name, "zebra");
        pad.dispatch("OUTLINE_SORT", w, cx);
        assert_eq!(pad.outline.rows[1].name, "apple");
    });
    cx.simulate_keystrokes("tab z e");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.outline.field.read(cx).value().as_str(), "ze");
        assert_eq!(pad.outline.rows.len(), 2);
        pad.blank(w, cx);
        pad.replace(0..0, "fn other() {}".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.outline.sorted());
        assert!(pad.outline.field.read(cx).value().is_empty());
        assert_eq!(pad.outline.rows[1].name, "other");
        pad.select(0, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.outline.sorted());
        assert_eq!(pad.outline.rows.len(), 2);
        assert_eq!(pad.outline.rows[1].name, "zebra");
        pad.outline.tree.focus(w, cx);
    });
    cx.simulate_keystrokes("home down enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).selected_value().as_str(), "zebra");
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
        pad.outline.tree.focus(w, cx);
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.outline.rows.len(), 3));
}

#[gpui_kit::test]
fn pending_outline_cannot_jump_after_edit(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "fn lengthy_name() {}".into(), false, w, cx);
        pad.dispatch("VIEW_FUNC_LIST", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.outline.select(1);
        pad.replace(0.."fn lengthy_name() {}".len(), "x".into(), false, w, cx);
        pad.dispatch("OUTLINE_RELOAD", w, cx);
        pad.dispatch("OUTLINE_OPEN", w, cx);
        assert!(pad.input().read(cx).selected_range().is_empty());
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.outline.rows.len(), 1));
}

#[test]
fn profile_parser_uses_named_udl_and_rejects_parent_paths() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path();
    let map = folder.join("overrideMap.xml");
    let xml = r#"<associationMap><association id="nested.xml" userDefinedLangName="Nested"/></associationMap>"#;
    std::fs::write(&map, xml).unwrap();
    std::fs::write(
        folder.join("nested.xml"),
        r#"<functionList><parser><function mainExpr="\((?>[^()]|(?R))*\)"/></parser></functionList>"#,
    )
    .unwrap();
    let parse =
        || outline::parse_in(Some(folder), "one (α (β)) and (γ) here", "UDL:Nested", &Cancellation::default());
    let list = parse().unwrap();
    assert_eq!(list.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["(α (β))", "(γ)"]);
    std::fs::write(map, xml.replace("nested.xml", "../nested.xml")).unwrap();
    assert!(parse().is_err());
}

#[test]
fn python_signatures_and_section_names_match_the_document() {
    let text = "class Shape:\n    def area(self, x: float) -> float:\n        return x * x\n\ndef size(x):\n    return x\n";
    let list = outline::parse(text, "PYTHON", &Cancellation::default());
    assert_eq!(list[0].name, "Shape");
    assert_eq!(list[0].children[0].name, "area(self, x: float) -> float");
    assert_eq!(list[1].name, "size(x)");
    let ini = outline::parse("[First]\nkey=value\n[Second]\nkey=value\n", "INI", &Cancellation::default());
    assert_eq!(ini.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["First", "Second"]);
}
