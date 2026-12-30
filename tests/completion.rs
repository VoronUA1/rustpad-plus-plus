use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn keyboard_reaches_all_matches_and_escape_keeps_the_prefix(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.toggle_option("AUTOC_ENABLECHECK", w, cx);
        let mut words = (0..250).map(|n| format!("alpha{n:03}")).collect::<Vec<_>>().join(" ");
        words.push_str(" alpha");
        pad.replace(0..0, words, false, w, cx);
        pad.focus(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("EDIT_AUTOCOMPLETE_CURRENTFILE", w, cx);
        assert_eq!(pad.workspace.completion.as_ref().unwrap().words.len(), 250);
    });
    cx.simulate_keystrokes("end escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.workspace.completion.is_none());
        assert!(pad.input().read(cx).value().ends_with(" alpha"));
        pad.dispatch("EDIT_AUTOCOMPLETE_CURRENTFILE", w, cx);
    });
    cx.simulate_keystrokes("end tab");
    pad.update_in(cx, |pad, _, cx| assert!(pad.input().read(cx).value().ends_with(" alpha249")));
}

#[gpui_kit::test]
fn brief_mode_limits_function_list_to_matching_names(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("LANG_PYTHON", w, cx);
        pad.toggle_option("AUTOC_FUNCRADIO", w, cx);
        pad.focus(w, cx);
        pad.replace(0..0, "pr".into(), false, w, cx);
        pad.autocomplete(w, cx);
        let list = pad.workspace.completion.as_ref().unwrap();
        assert!(list.words.len() > 100);
        assert!(list.words[list.selected].starts_with("pr"));
        pad.toggle_option("AUTOC_BRIEF_CHECK", w, cx);
        pad.autocomplete(w, cx);
        let list = pad.workspace.completion.as_ref().unwrap();
        assert!(list.words.iter().all(|s| s.starts_with("pr")));
    });
}

#[gpui_kit::test]
fn signatures_track_arguments_without_interrupting_typing(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("LANG_C", w, cx);
        pad.focus(w, cx);
        pad.replace(0..0, "printf(".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.signature_visible(w, cx));
        let sig = pad.workspace.signature.as_ref().unwrap();
        assert_eq!(&sig.tips[0][sig.highlight().unwrap()], "const char *format");
        pad.replace(7..7, "\"λ, %d\", nested(1, 2),".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert!(pad.signature_visible(w, cx));
        let sig = pad.workspace.signature.as_ref().unwrap();
        assert_eq!(sig.argument, 2);
        assert_eq!(&sig.tips[0][sig.highlight().unwrap()], "...");
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.workspace.signature.is_none());
        pad.toggle_option("FUNC_CHECK", w, cx);
        assert!(!pad.option_checked("FUNC_CHECK"));
        pad.blank(w, cx);
        pad.dispatch("LANG_AU3", w, cx);
        pad.focus(w, cx);
        pad.replace(0..0, "ObjEvent(".into(), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.signature.is_none()));
    cx.simulate_keystrokes("ctrl-shift-space alt-down");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.workspace.signature.as_ref().unwrap().index, 1));
    cx.simulate_keystrokes("alt-up");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.workspace.signature.as_ref().unwrap().index, 0));
}

#[gpui_kit::test]
fn cancelled_large_document_completion_never_edits_the_next_tab(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.toggle_option("AUTOC_ENABLECHECK", w, cx);
        pad.focus(w, cx);
        pad.replace(0..0, format!("{}uniqueName uni", "abc\n".repeat(17000)), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("EDIT_AUTOCOMPLETE_CURRENTFILE", w, cx);
        assert!(pad.workspace.pending_completion.is_some());
        pad.blank(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.workspace.completion.is_none());
        assert!(pad.input().read(cx).value().is_empty());
    });
}
