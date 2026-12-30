use crate::{
    editor::playback::Playback,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext, component::input::Rope};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[test]
fn playback_stops_on_stationary_and_growing_lines() {
    let text = Rope::from("αβ\nxyz");
    let run = |steps: &[&str]| {
        Playback::new(&text, 0..0, false).run(&steps.iter().map(ToString::to_string).collect::<Vec<_>>(), None)
    };
    assert_eq!(run(&["insert:!"]).text.to_string(), "!αβ\nxyz");
    assert_eq!(run(&["insert:\n"]).text.to_string(), "\n\nαβ\nxyz");
    assert_eq!(run(&["key:right", "key:backspace", "key:down"]).text.to_string(), "β\nyz");
    assert_eq!(run(&["key:right", "key:down", "EDIT_DELETE"]).text.to_string(), "αβ\nxz");
}

#[gpui_kit::test]
fn saved_macro_to_end_undo_and_preserve_recording(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "one\né\n三".into(), false, w, cx);
        pad.highlight(0..0, cx);
        pad.recorded = vec!["insert:recording".into()];
        pad.settings
            .macros
            .insert("Prefix".into(), vec!["key:home".into(), "insert:> ".into(), "key:down".into()]);
        pad.dispatch("MACRO_RUNMULTIMACRODLG", w, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("down alt-e enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.dialog.is_empty());
        assert_eq!(pad.input().read(cx).value().as_str(), "> one\n> é\n> 三");
        assert_eq!(pad.recorded, ["insert:recording"]);
    });
    cx.simulate_keystrokes("ctrl-z");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "one\né\n三"));
}

#[gpui_kit::test]
fn repeat_count_cancel_and_stale_result(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.settings.macros.insert("Only".into(), vec!["insert:x".into()]);
        assert!(pad.enabled("MACRO_RUNMULTIMACRODLG", cx));
        pad.dispatch("MACRO_RUNMULTIMACRODLG", w, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("0 enter");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.dialog, "repeat"));
    cx.simulate_keystrokes("alt-u 3 enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "xxx");
        pad.dispatch("MACRO_RUNMULTIMACRODLG", w, cx);
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        pad.play_commands(vec!["insert:!".into()], Some(501), w, cx);
        pad.highlight(0..0, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "xxx"));
}
