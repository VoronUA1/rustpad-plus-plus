use crate::{
    editor::edges,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[test]
fn split_preserves_spaces_tabs_unicode_and_blank_lines() {
    assert_eq!(edges::split("λ🙂αβ\n\n\txyz\n", 2, 4), "λ🙂\nαβ\n\n\t\nxy\nz\n");
    assert_eq!(edges::split("abc def  ghi", 5, 4), "abc \ndef  \nghi");
    let mut s = Settings::default();
    s.set_edge_columns("  18 2 8192 8193 10000");
    assert_eq!(s.edge_columns().collect::<Vec<_>>(), [18, 2, 8192]);
    s.set_edge_columns("5,8");
    assert_eq!(s.edge_columns().next(), Some(18));
}

#[gpui_kit::test]
fn edge_preferences_preview_cancel_and_split_the_current_line(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(false, w, cx);
        pad.show_page(6, w, cx);
        pad.fields[0].update(cx, |field, cx| field.focus(w, cx));
    });
    cx.simulate_keystrokes("4");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.option_active("CHECK_EDGEBGMODE"));
        pad.toggle_option("CHECK_EDGEBGMODE", w, cx);
        pad.fields[0].update(cx, |field, cx| field.focus(w, cx));
    });
    cx.simulate_keystrokes("ctrl-a 1 2 space 3");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.option_active("CHECK_EDGEBGMODE"));
        assert!(!pad.option_checked("CHECK_EDGEBGMODE"));
        pad.cancel(w, cx);
        assert_eq!(pad.settings.edge_columns().next(), None);
        pad.settings.set_edge_columns("12 3");
        pad.replace(0..0, "123456\nabcdef\nxyzxyz".into(), false, w, cx);
        pad.highlight(8..8, cx);
    });
    cx.simulate_keystrokes("ctrl-i");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value(), "123456\nabcd\nef\nxyzxyz"));
}
