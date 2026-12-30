use crate::{
    foundation::{Settings, catalog, lexer, udl::Library},
    state::Pad,
};
use gpui_kit::TestAppContext;
use std::path::Path;

#[test]
fn external_javascript_and_user_extensions_follow_language_priority() {
    catalog::init().unwrap();
    let library = Library::default();
    let mut settings = Settings::default();
    for ext in ["js", "JSX", "mjs", "vue"] {
        assert_eq!(catalog::detect(Path::new(&format!("code.{ext}"))), "JS");
    }
    assert_eq!(catalog::syntax("JS"), "javascript");
    let key = settings.lexer_key("rust", "extensions");
    settings.values.insert(key, "*.script .js".into());
    for ext in ["script", "SCRIPT", "js"] {
        assert_eq!(settings.detect_language(&library, Path::new(&format!("code.{ext}")), false), "RUST");
    }
    settings.choose_preset("VS2019-Dark");
    assert_eq!(settings.detect_language(&library, Path::new("code.js"), false), "JS");
    for (name, id) in &crate::foundation::appearance::PRESETS.get("Default (stylers.xml)").unwrap().labels {
        assert!(lexer::get(id).is_some_and(|l| !l.rows.is_empty()), "{name} {id}");
    }
}

#[gpui_kit::test]
fn language_styles_switch_fields_cancel_and_apply_custom_keywords(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    for save in [false, true] {
        pad.update_in(cx, |pad, w, cx| {
            pad.dispatch("LANGSTYLE_CONFIG_DLG", w, cx);
            pad.pick_choice("LANGUAGES_COMBO", "Rust".into(), 0, w, cx);
            assert_eq!(pad.control_value("DEF_EXT_EDIT"), "rs");
            assert!(pad.field(0, cx).is_empty());
            pad.fields[0].update(cx, |i, cx| i.focus(w, cx));
        });
        cx.simulate_keystrokes("r s x");
        pad.update_in(cx, |pad, w, cx| {
            assert!(pad.style_changed(cx));
            let rows = pad.style_rows();
            let index = rows.iter().position(|r| r.0 == "KEYWORDS 1").unwrap();
            pad.pick_choice("STYLES_LIST", rows[index].0.clone(), index, w, cx);
            assert_eq!(pad.field(0, cx), "rsx");
            assert!(pad.control_value("DEF_KEYWORDS_EDIT").split_whitespace().any(|v| v == "fn"));
            assert!(pad.option_checked("BOLD_CHECK"));
            pad.toggle_option("ITALIC_CHECK", w, cx);
            pad.workspace.form.keywords.as_ref().unwrap().update(cx, |i, cx| i.focus(w, cx));
        });
        cx.simulate_keystrokes("h e l l o enter w o r l d");
        pad.update_in(cx, |pad, w, cx| {
            assert_eq!(pad.dialog, "style");
            pad.pick_choice("LANGUAGES_COMBO", "Python".into(), 0, w, cx);
            assert!(pad.field(0, cx).is_empty());
            pad.pick_choice("LANGUAGES_COMBO", "Rust".into(), 0, w, cx);
            pad.pick_choice("STYLES_LIST", "KEYWORDS 1".into(), 7, w, cx);
            assert_eq!(pad.control_value("USER_KEYWORDS_EDIT"), "hello world");
            assert!(pad.option_checked("ITALIC_CHECK"));
            pad.answer(if save { "ok" } else { "cancel" }, w, cx);
            assert_eq!(pad.settings.lexer_value("rust", "extensions"), if save { "rsx" } else { "" });
        });
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("example.rsx");
    std::fs::write(&path, "hello \"hello\" world // hello\n/* world */ longerhello").unwrap();
    pad.update_in(cx, |pad, w, cx| pad.open_paths(vec![path], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().language, "RUST");
        assert_eq!(pad.doc().decorations.syntax.get_ranges(cx), vec![0..5, 14..19]);
        pad.dispatch("LANG_TEXT", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert!(pad.doc().decorations.syntax.get_ranges(cx).is_empty()));
}
