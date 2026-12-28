use crate::{
    app::arguments::Arguments,
    foundation::{Settings, appearance::PRESETS, catalog, locale::NAMES},
    state::Pad,
};
use gpui_kit::{Modifiers, PinchEvent, ScrollDelta, ScrollEvent, TestAppContext, point, px};

#[test]
fn dev_launcher_and_literal_paths() {
    let parsed = Arguments::parse(["dev".into(), "-ro".into(), "example.rs".into()]).unwrap();
    assert!(parsed.docs.readonly);
    assert_eq!(parsed.paths, vec![std::path::PathBuf::from("example.rs")]);
    let literal = Arguments::parse(["--".into(), "dev".into()]).unwrap();
    assert_eq!(literal.paths, vec![std::path::PathBuf::from("dev")]);
}

#[test]
fn embedded_theme_index() {
    for name in PRESETS.keys() {
        let theme = PRESETS.get(name).unwrap();
        assert!(theme.colors.contains_key("foreground"));
        assert!(theme.colors.contains_key("background"));
    }
}

#[gpui_kit::test]
fn locale_selection_and_theme_order(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.choices("SWITCH2THEME_COMBO", cx)[..2], ["Default (stylers.xml)", "VS2019-Dark"]);
        assert_eq!(pad.choices("COMBO_LOCALIZATION", cx), NAMES);
        pad.open_form(false, w, cx);
        for (i, (language, file)) in
            NAMES.iter().zip(["File", "Datei", "Archivo", "Fichier", "ファイル", "Dosya", "文件"]).enumerate()
        {
            pad.pick_choice("COMBO_LOCALIZATION", (*language).into(), i, w, cx);
            assert_eq!(pad.settings.tr("File"), file);
            assert_eq!(pad.settings.tr("Rustpad++"), "Rustpad++");
            let saved = serde_json::to_string(&pad.settings).unwrap();
            let loaded: Settings = serde_json::from_str(&saved).unwrap();
            assert_eq!(loaded.tr("File"), file);
        }
        pad.cancel(w, cx);
        assert_eq!(pad.settings.tr("File"), "File");
    })
}

#[gpui_kit::test]
fn trackpad_pinch_and_precise_scroll(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    cx.run_until_parked();
    let position = point(px(250.), px(180.));
    for delta in [0.02, 0.02, 0.03] {
        cx.simulate_event(PinchEvent { position, delta, ..Default::default() });
    }
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 1));
    cx.simulate_event(PinchEvent { position, delta: -0.07, ..Default::default() });
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 0));
    for _ in 0..5 {
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(8.))),
            modifiers: Modifiers { control: true, ..Default::default() },
            ..Default::default()
        });
    }
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 1));
}
