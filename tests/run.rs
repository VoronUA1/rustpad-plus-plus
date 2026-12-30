use crate::{
    editor::run::{self, arguments},
    foundation::{Settings, catalog},
    state::{Pad, run::List},
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::path::Path;

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[test]
fn quoted_arguments_expand_once_without_reinterpreting_selected_text() {
    let command = r#""tools folder\viewer.exe" "" "--text=$(CURRENT_WORD)" "$(UNKNOWN)" \\server\share"#;
    let selected = r#"a "quoted" $(FILE_NAME) & value"#;
    let args = arguments(command, |name| match name {
        "CURRENT_WORD" => Some(selected.into()),
        "FILE_NAME" => Some("unexpected".into()),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        args,
        [r"tools folder\viewer.exe", "", &format!("--text={selected}"), "$(UNKNOWN)", r"\\server\share"]
    );
    assert!(arguments("\"unterminated", |_| None).is_err());
    assert!(arguments("   ", |_| None).is_err());
    assert_eq!(run::quote(Path::new("two words")), "\"two words\"");
}

#[gpui_kit::test]
fn run_variables_use_current_document_selection_word_and_tab_stops(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.settings.tabs = 4;
        pad.current().path = Some(Path::new("samples").join("iki dosya.tar.gz"));
        pad.replace(0..0, "abc\n\tışık δ\nend".into(), false, w, cx);
        pad.highlight(7..7, cx);
        for (key, expected) in [
            ("FILE_NAME", "iki dosya.tar.gz"),
            ("CURRENT_DIRECTORY", "samples"),
            ("NAME_PART", "iki dosya.tar"),
            ("EXT_PART", ".gz"),
            ("CURRENT_LINE", "1"),
            ("CURRENT_COLUMN", "5"),
            ("CURRENT_WORD", "ışık"),
            ("CURRENT_LINESTR", "\tışık δ"),
        ] {
            assert_eq!(pad.run_variable(key, cx).as_deref(), Some(expected), "{key}")
        }
        pad.highlight(0..7, cx);
        assert_eq!(pad.run_variable("CURRENT_WORD", cx).unwrap(), "abc\n\tı");
        for (name, _) in run::VARIABLES {
            assert!(pad.run_variable(name, cx).is_some(), "{name}")
        }
    });
}

#[gpui_kit::test]
fn history_and_variables_accept_keyboard_selection_without_launch(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, _, _| {
        for value in ["zulu", "alfa", "zulu"] {
            pad.workspace.run.remember(value.into())
        }
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("f5 f4 up enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "run");
        assert_eq!(pad.field(0, cx), "alfa");
        pad.run_action("variables", w, cx);
    });
    cx.simulate_keystrokes("down down enter");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.field(0, cx), "alfa$(FILE_NAME)");
        assert_eq!(pad.workspace.run.history, ["alfa", "zulu"]);
    });
    cx.simulate_keystrokes("f4 escape");
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.run.list == List::Closed && pad.dialog == "run"));
    cx.simulate_keystrokes("alt-s escape");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.dialog, "run");
        assert_eq!(pad.field(0, cx), "alfa$(FILE_NAME)");
    });
    cx.simulate_keystrokes("escape k");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "k"));
}

#[gpui_kit::test]
fn failure_can_be_corrected_and_late_result_does_not_close_reopened_dialog(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        let missing = "rustpad-missing-test-executable-7b2f";
        pad.workspace.run.remember(missing.into());
        pad.dispatch("EXECUTE", w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "run");
        assert!(!pad.message.is_empty());
        assert!(pad.workspace.run.history.is_empty());
        pad.answer("ok", w, cx);
        pad.answer("cancel", w, cx);
        pad.open_run(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "run");
        assert!(pad.message.is_empty() && !pad.workspace.run.pending);
    });
}

#[gpui_kit::test]
fn successful_launch_keeps_template_in_history_and_resolves_saved_shortcuts(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    let command = "https://example.invalid/$(FILE_NAME)";
    pad.update_in(cx, |pad, w, cx| {
        pad.current().path = Some("sample.txt".into());
        pad.prompt("run", &[command], w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.invalid/sample.txt"));
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.run.history, [command]);
        assert!(pad.dialog.is_empty());
        pad.settings.values.insert("run:Go".into(), command.into());
        pad.settings.shortcuts.insert("run:Go".into(), "Ctrl+Alt+K".into());
        pad.current().path = Some("second.txt".into());
    });
    cx.simulate_keystrokes("ctrl-alt-k");
    cx.run_until_parked();
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.invalid/second.txt"));
}
