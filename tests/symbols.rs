use crate::{
    editor::symbols::{CONTROL, INVISIBLE, Symbols},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[test]
fn nonprinting_and_control_representations_are_independent() {
    let mut s = Settings::default();
    assert_eq!((CONTROL.len(), INVISIBLE.len()), (64, 49));
    for &(ch, label) in CONTROL {
        assert_eq!(Symbols::from(&s).label(ch), Some((label.into(), false)));
    }
    assert_eq!(Symbols::from(&s).label('\u{a0}'), None);
    s.toggle_symbol("VIEW_NPC");
    for &(ch, label) in INVISIBLE {
        assert_eq!(Symbols::from(&s).label(ch), Some((label.into(), false)));
    }
    s.options.insert("RADIO_NPC_CODEPOINT".into(), true);
    s.options.insert("CHECK_NPC_COLOR".into(), true);
    let options = Symbols::from(&s);
    assert_eq!(options.label('\u{200b}'), Some(("U+200B".into(), true)));
    assert_eq!(options.label('\u{85}'), Some(("NEL".into(), false)));
    s.options.insert("CHECK_NPC_INCLUDECCUNIEOL".into(), true);
    assert_eq!(Symbols::from(&s).label('\u{2029}'), Some(("U+2029".into(), true)));
    for ch in ['λ', ' ', '\n', '\t', '\r', '🦀'] {
        assert!(Symbols::from(&s).label(ch).is_none());
    }
    assert!(s.blocks_control_input("\u{1}"));
    assert!(!s.blocks_control_input("a\n\t\r"));
    s.options.insert("CHECK_NPC_NOINPUTC0".into(), false);
    assert!(!s.blocks_control_input("\u{1}"));
}

#[gpui_kit::test]
fn view_flags_preserve_text_selection_and_wrap_marker(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "α\tβ\nx\u{a0}y\nz\u{1}".into(), false, w, cx);
        pad.highlight(0..2, cx);
        pad.dispatch("VIEW_EOL", w, cx);
        assert!(pad.checked("VIEW_EOL"));
        assert!(!pad.checked("VIEW_TAB_SPACE"));
        assert!(!pad.checked("VIEW_ALL_CHARACTERS"));
        pad.dispatch("VIEW_WRAP_SYMBOL", w, cx);
        pad.dispatch("VIEW_ALL_CHARACTERS", w, cx);
        assert!(pad.checked("VIEW_ALL_CHARACTERS"));
        assert!(pad.checked("VIEW_TAB_SPACE"));
        pad.dispatch("VIEW_NPC", w, cx);
        assert!(!pad.checked("VIEW_ALL_CHARACTERS"));
        assert!(pad.checked("VIEW_NPC_CCUNIEOL"));
        pad.dispatch("VIEW_NPC", w, cx);
        pad.dispatch("VIEW_ALL_CHARACTERS", w, cx);
        assert!(!pad.checked("VIEW_EOL"));
        assert!(!pad.checked("VIEW_NPC_CCUNIEOL"));
        assert!(pad.checked("VIEW_WRAP_SYMBOL"));
        assert_eq!(pad.input().read(cx).value().as_str(), "α\tβ\nx\u{a0}y\nz\u{1}");
        assert_eq!(pad.input().read(cx).selected_range(), 0..2);
        let restored: Settings = serde_json::from_slice(&serde_json::to_vec(&pad.settings).unwrap()).unwrap();
        assert!(restored.enabled("VIEW_WRAP_SYMBOL"));
        assert!(!restored.enabled("VIEW_NPC_CCUNIEOL"));
    });
}

#[gpui_kit::test]
fn symbol_style_buttons_select_the_matching_global_style(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    for (id, label) in [
        ("BUTTON_NPC_LAUNCHSTYLECONF", "Non-printing characters custom color"),
        ("BUTTON_LAUNCHSTYLECONF_CRLF", "EOL custom color"),
    ] {
        pad.update_in(cx, |pad, w, cx| {
            pad.open_symbol_style(id, w, cx);
            assert_eq!(pad.style_row().0, label);
            assert_eq!(pad.dialog, "style");
        });
        cx.run_until_parked();
        pad.update_in(cx, Pad::cancel);
    }
}

#[test]
fn long_lines_clip_to_the_viewport_at_utf8_boundaries() {
    use gpui_kit::{Bounds, component::input::Rope, point, px, size};
    let text = Rope::from("🦀".repeat(60000).as_str());
    let screen = Bounds::new(point(px(1000.), px(0.)), size(px(200.), px(80.)));
    let range = crate::ui::symbols::clip_line(&text, 0..text.len(), screen, px(16.), |i| {
        Some(point(px(i as f32), px(0.)))
    });
    assert!(range.contains(&1000) && range.contains(&1196));
    assert!(range.len() < 215);
    assert!(text.is_char_boundary(range.start) && text.is_char_boundary(range.end));
}
