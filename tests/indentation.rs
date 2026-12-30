use crate::{
    foundation::{Settings, appearance::FORMS, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn language_indent_overrides_inherit_cancel_and_survive_serialization(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    let page = FORMS.iter().position(|p| p.title == "Indentation").unwrap();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("SETTING_PREFERENCE", w, cx);
        pad.show_page(page, w, cx);
        let items = pad.choices("LIST_TABSETTNG", cx);
        let rust = items.iter().position(|s| s == "Rust").unwrap();
        pad.pick_choice("LIST_TABSETTNG", items[rust].clone(), rust, w, cx);
        assert!(pad.option_checked("CHECK_DEFAULTTABVALUE"));
        assert!(!pad.option_active("EDIT_TABSIZEVAL"));
        pad.toggle_option("CHECK_DEFAULTTABVALUE", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("3", w, cx));
        pad.toggle_option("RADIO_REPLACEBYSPACE", w, cx);
        pad.toggle_option("CHECK_BACKSPACEUNINDENT", w, cx);
        pad.pick_choice("LIST_TABSETTNG", items[0].clone(), 0, w, cx);
        assert_eq!(pad.control_value("EDIT_TABSIZEVAL"), "4");
        assert!(pad.option_checked("RADIO_USINGTAB"));
        pad.answer("ok", w, cx);
        let saved: Settings = serde_json::from_str(&serde_json::to_string(&pad.settings).unwrap()).unwrap();
        assert_eq!(saved.tab_size("RUST").tab_size, 3);
        assert!(!saved.tab_size("RUST").hard_tabs);
        assert!(!saved.tab_size("PYTHON").hard_tabs);
        assert!(!saved.tab_size("YAML").hard_tabs);
        assert!(saved.tab_size("C").hard_tabs);
        pad.dispatch("SETTING_PREFERENCE", w, cx);
        pad.show_page(page, w, cx);
        pad.pick_choice("LIST_TABSETTNG", items[rust].clone(), rust, w, cx);
        pad.toggle_option("CHECK_DEFAULTTABVALUE", w, cx);
        assert_eq!(pad.control_value("EDIT_TABSIZEVAL"), "4");
        pad.cancel(w, cx);
        pad.dispatch("LANG_RUST", w, cx);
        assert_eq!(pad.tab_width(), 3);
        pad.focus(w, cx);
    });
    cx.simulate_keystrokes("tab tab backspace");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "   ");
        pad.replace(0..3, "\t    λ".into(), false, w, cx);
        pad.highlight(1..1, cx);
        pad.editor_key("SCI_DELETEBACK", w, cx);
        assert_eq!(pad.input().read(cx).value().as_str(), "      λ");
        assert_eq!(pad.input().read(cx).cursor(), 6);
        pad.replace(0..8, "   ".into(), false, w, cx);
        pad.dispatch("LANG_C", w, cx);
    });
    cx.simulate_keystrokes("backspace");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "  "));
}

#[gpui_kit::test]
fn enter_respects_the_language_and_indent_mode(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    for (language, mode, head, tail, expected) in [
        ("C", "ADVANCED", "if (ready)", "", "\n\t"),
        ("C", "ADVANCED", "if (ready)\n\trun();", "", "\n"),
        ("RUST", "ADVANCED", "\tif ready {", "}", "\n\t\t\n\t}"),
        ("RUST", "BASIC", "\tif ready {", "}", "\n\t}"),
        ("RUST", "NONE", "\tif ready {", "}", "\n}"),
        ("PYTHON", "ADVANCED", "if ready: # details", "", "\n    "),
        ("PYTHON", "ADVANCED", "    # comment:", "", "\n    "),
        ("PYTHON", "ADVANCED", "print('value:')", "", "\n"),
        ("TEXT", "ADVANCED", "  example {", "", "\n  "),
    ] {
        pad.update_in(cx, |pad, w, cx| {
            pad.blank(w, cx);
            pad.dispatch(&format!("LANG_{language}"), w, cx);
            pad.toggle_option(&format!("RADIO_AUTOINDENT_{mode}"), w, cx);
            pad.focus(w, cx);
            pad.replace(0..0, format!("{head}{tail}"), false, w, cx);
            pad.highlight(head.len()..head.len(), cx);
        });
        cx.simulate_keystrokes("enter");
        pad.update_in(cx, |pad, _, cx| {
            assert_eq!(pad.input().read(cx).value().as_str(), format!("{head}{expected}"), "{language} {mode}");
        });
    }
}
