use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, Focusable, TestAppContext, VisualTestContext};

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "old old\nnew\nold".into(), false, w, cx);
        for term in ["old", "new"] {
            pad.dispatch("SEARCH_FIND", w, cx);
            pad.fields[0].update(cx, |i, cx| i.set_value(term, w, cx));
            pad.answer("all", w, cx);
        }
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn f7_switches_focus_and_f4_stays_in_the_chosen_search(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    cx.simulate_keystrokes("f7");
    pad.update_in(cx, |pad, w, _| {
        assert!(pad.result_focus.is_focused(w));
        let log = &pad.workspace.history;
        assert_eq!(log.entries.len(), 2);
        assert_eq!(log.entries[0].finder.query, "new");
        assert!(log.entries[1].finder.collapsed);
        assert_eq!(log.len, 4);
    });
    cx.simulate_keystrokes("f7");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.workspace.results_visible);
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
    });
    cx.simulate_keystrokes("f7 end enter down down enter");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.workspace.history.active().unwrap().finder.query, "old");
        assert_eq!(pad.input().read(cx).selected_range(), 0..3);
    });
    for (key, expected) in [("f4", 4..7), ("f4", 12..15), ("f4", 0..3), ("shift-f4", 12..15)] {
        cx.simulate_keystrokes(key);
        pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).selected_range(), expected));
    }
}

#[gpui_kit::test]
fn deleting_results_never_edits_the_document(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    cx.simulate_keystrokes("f7 down down delete");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "old old\nnew\nold");
        assert!(pad.workspace.history.entries[0].results.is_empty());
    });
    cx.simulate_keystrokes("home delete escape");
    pad.update_in(cx, |pad, _, cx| {
        assert!(!pad.workspace.results_visible);
        assert_eq!(pad.workspace.history.entries.len(), 1);
        assert_eq!(pad.workspace.history.entries[0].finder.query, "old");
        assert_eq!(pad.input().read(cx).value().as_str(), "old old\nnew\nold");
    });
}

#[gpui_kit::test]
fn finder_copy_fold_and_purge_actions(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("FINDER_FOLD", w, cx);
        assert_eq!(pad.workspace.history.len, 2);
        pad.select_result(1, false, w, cx);
        pad.dispatch("FINDER_LINES", w, cx);
        assert_eq!(pad.workspace.clipboard[0].replace("\r\n", "\n"), "old old\nold");
        pad.dispatch("FINDER_UNFOLD", w, cx);
        assert_eq!(pad.workspace.history.len, 7);
        pad.dispatch("FINDER_PURGE", w, cx);
        assert!(pad.checked("FINDER_PURGE"));
        pad.dispatch("SEARCH_FIND", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("absent", w, cx));
        pad.answer("all", w, cx);
        assert_eq!(pad.workspace.history.entries.len(), 1);
        assert_eq!(pad.workspace.history.len, 1);
        pad.dispatch("FINDER_CLEAR", w, cx);
        assert!(pad.workspace.history.entries.is_empty());
    });
}

#[gpui_kit::test]
fn refine_uses_found_lines_or_whole_files_in_separate_tabs(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("FINDER_CLEAR", w, cx);
        pad.replace(0..15, "abc key\nabc\nkey abc".into(), false, w, cx);
        pad.dispatch("SEARCH_FIND", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("key", w, cx));
        pad.answer("all", w, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("f7 ctrl-f");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "refine");
        pad.fields[0].update(cx, |i, cx| i.set_value("abc", w, cx));
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.result_tabs.current, 1);
        let results = &pad.workspace.history.entries[0].results;
        assert_eq!(results.len(), 2);
        assert_eq!(results[1].row, 2);
        assert_eq!(pad.query.find, "key");
        pad.dispatch("FINDER_REFINE", w, cx);
        pad.workspace.result_tabs.entire_files = true;
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.result_tabs.current, 2);
        assert_eq!(pad.workspace.history.entries[0].results.len(), 3);
        pad.switch_results(1, cx);
        assert_eq!(pad.workspace.history.entries[0].results.len(), 2);
        pad.dispatch("FINDER_CLOSE", w, cx);
        assert_eq!(pad.workspace.result_tabs.current, 0);
        assert_eq!(pad.workspace.history.entries[0].finder.query, "key");
        pad.switch_results(1, cx);
        assert_eq!(pad.workspace.history.entries[0].results.len(), 3);
    });
}

#[gpui_kit::test]
fn cancel_refine_prevents_stale_tabs_and_restores_focus(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("FINDER_REFINE", w, cx);
        pad.workspace.result_tabs.query.regex = true;
        pad.fields[0].update(cx, |i, cx| i.set_value("[", w, cx));
        pad.answer("ok", w, cx);
        assert!(!pad.message.is_empty());
        assert_eq!(pad.dialog, "refine");
        pad.fields[0].update(cx, |i, cx| i.set_value("old", w, cx));
        pad.answer("ok", w, cx);
        pad.cancel(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, _| {
        assert!(pad.result_focus.is_focused(w));
        assert!(pad.workspace.result_tabs.others.is_empty());
        assert_eq!(pad.workspace.history.entries.len(), 2);
    });
}

#[gpui_kit::test]
fn select_all_copies_folded_matches_and_wrap_preserves_navigation(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    cx.simulate_keystrokes("f7 ctrl-a ctrl-c");
    pad.update_in(cx, |pad, w, cx| {
        let copied = &pad.workspace.clipboard[0];
        assert!(copied.contains("Line 1: old old"));
        assert!(copied.contains("Line 2: new"));
        assert!(copied.contains("Line 3: old"));
        pad.dispatch("FINDER_WRAP", w, cx);
        assert!(pad.checked("FINDER_WRAP"));
        assert!(pad.workspace.wrapped_results.is_some());
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("home down down enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 8..11);
        pad.dispatch("FINDER_WRAP", w, cx);
        assert!(pad.workspace.wrapped_results.is_none());
    });
}
