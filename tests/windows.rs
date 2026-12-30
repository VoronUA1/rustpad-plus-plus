use crate::{
    foundation::{Settings, catalog},
    state::{Pad, table::Column},
};
use gpui_kit::{Entity, Focusable, Modifiers, TestAppContext, VisualTestContext};
use std::{fs, path::PathBuf};

fn setup(cx: &mut TestAppContext, paths: Vec<PathBuf>) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, paths, w, cx));
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn windows_sorts_list_before_tabs_and_activates_selection(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, vec![]);
    pad.update_in(cx, |pad, w, cx| {
        pad.current().name = "zeta".into();
        pad.blank(w, cx);
        pad.current().name = "alpha".into();
        pad.blank(w, cx);
        pad.current().name = "beta".into();
        pad.dispatch("WINDOW_WINDOWS", w, cx);
        assert_eq!(pad.dialog, "windows");
        assert!(pad.workspace.windows.focus.as_ref().unwrap().is_focused(w));
        pad.windows_column(Column::Name, cx);
        assert_eq!(pad.docs[0].name, "zeta");
        assert_eq!(pad.workspace.windows.list.order[0], pad.docs[1].id);
    });
    cx.simulate_keystrokes("alt-t");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.docs[0].name, "alpha");
        assert_eq!(pad.doc().name, "beta");
        assert_eq!(pad.dialog, "windows");
    });
    cx.simulate_keystrokes("home shift-down enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "windows");
        assert_eq!(pad.workspace.windows.list.selection().len(), 2);
        pad.dispatch("WINDOW_COPY_NAME", w, cx);
        assert_eq!(pad.workspace.clipboard[0].lines().collect::<Vec<_>>(), ["alpha", "beta"]);
    });
    cx.simulate_keystrokes("z enter");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().name, "zeta");
        assert!(pad.dialog.is_empty());
        assert!(pad.input().read(cx).focus_handle(cx).is_focused(w));
    });
}

#[gpui_kit::test]
fn selected_close_cancellation_preserves_every_tab_and_returns_to_windows(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, vec![]);
    pad.update_in(cx, |pad, w, cx| {
        for text in ["first", "second"] {
            pad.blank(w, cx);
            pad.replace(0..0, text.into(), false, w, cx);
        }
        pad.dispatch("WINDOW_WINDOWS", w, cx);
    });
    cx.simulate_keystrokes("ctrl-a alt-c");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.dialog, "close");
        pad.answer("discard", w, cx);
        assert_eq!(pad.dialog, "close");
        pad.cancel(w, cx);
        assert_eq!(pad.dialog, "windows");
        assert_eq!(pad.docs.len(), 3);
        assert_eq!(pad.docs[1].input.read(cx).value().as_str(), "first");
        assert!(pad.pending_close.is_empty());
        assert!(pad.closing.is_empty());
        pad.workspace.windows.list.reset(pad.docs[0].id);
        pad.windows_action("close", w, cx);
        assert_eq!(pad.docs.len(), 2);
        assert!(pad.docs.iter().all(crate::state::Document::changed));
        assert_eq!(pad.workspace.windows.list.order.len(), 2);
    });
}

#[gpui_kit::test]
fn batch_save_only_changes_selected_documents(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let paths: Vec<_> = ["alpha.rs", "beta.txt", "gamma.rs"].map(|name| temp.path().join(name)).into();
    for path in &paths {
        fs::write(path, "old").unwrap();
    }
    let (pad, cx) = setup(cx, paths.clone());
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.docs.len(), 3);
        for index in 0..3 {
            pad.select(index, w, cx);
            pad.replace(0..3, "new".into(), false, w, cx);
        }
        pad.dispatch("WINDOW_WINDOWS", w, cx);
        pad.workspace.windows.list.choose(pad.docs[0].id, true, false);
        pad.windows_action("save", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "windows");
        assert_eq!(pad.active, 2);
        assert!(!pad.waiting);
        assert!(pad.save_queue.is_empty());
        assert!(pad.docs[1].changed());
        assert!(!pad.docs[0].changed());
        assert!(!pad.docs[2].changed());
    });
    assert_eq!(paths.iter().map(|p| fs::read_to_string(p).unwrap()).collect::<Vec<_>>(), ["new", "old", "new"]);
}

#[gpui_kit::test]
fn document_list_has_three_sort_states_and_independent_selection(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, vec![]);
    pad.update_in(cx, |pad, w, cx| {
        pad.current().name = "zeta.rs".into();
        pad.blank(w, cx);
        pad.current().name = "alpha.py".into();
        pad.dispatch("VIEW_DOCLIST", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let first = pad.docs[0].id;
        let second = pad.docs[1].id;
        assert!(pad.checked("DOCLIST_EXTENSION"));
        assert!(!pad.checked("DOCLIST_PATH"));
        assert_eq!(Column::Extension.value(&pad.docs[0], cx), ".rs");
        pad.dispatch("DOCLIST_PATH", w, cx);
        assert!(pad.checked("DOCLIST_PATH"));
        pad.list_sort(Column::Name, cx);
        assert_eq!(pad.workspace.document_list.table.order, [second, first]);
        pad.list_sort(Column::Name, cx);
        assert_eq!(pad.workspace.document_list.table.order, [first, second]);
        pad.list_sort(Column::Name, cx);
        assert!(pad.workspace.document_list.table.sort.is_none());
        pad.choose_document(first, Modifiers { control: true, ..Default::default() }, w, cx);
        assert_eq!(pad.workspace.document_list.table.selection().len(), 2);
        assert_eq!(pad.doc().id, second);
        pad.dispatch("DOCLIST_NAMES", w, cx);
        assert_eq!(pad.workspace.clipboard[0].lines().collect::<Vec<_>>(), ["zeta.rs", "alpha.py"]);
    });
    cx.simulate_keystrokes("home enter");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.active, 0));
}

#[gpui_kit::test]
fn type_and_size_sort_use_language_and_utf8_length(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, vec![]);
    pad.update_in(cx, |pad, w, cx| {
        pad.current().name = "first.a".into();
        pad.dispatch("LANG_RUST", w, cx);
        pad.replace(0..0, "ππ".into(), false, w, cx);
        pad.blank(w, cx);
        pad.current().name = "second.z".into();
        pad.dispatch("LANG_PYTHON", w, cx);
        pad.replace(0..0, "abc".into(), false, w, cx);
        let current = pad.doc().id;
        pad.dispatch("WINDOW_SORT_FT_ASC", w, cx);
        assert_eq!(pad.docs[0].language, "PYTHON");
        pad.dispatch("WINDOW_SORT_FS_DSC", w, cx);
        assert_eq!(pad.docs[0].language, "RUST");
        assert_eq!(pad.doc().id, current);
        assert_eq!(Column::Size.value(&pad.docs[0], cx), "4");
    });
}

#[gpui_kit::test]
fn document_list_sorts_and_closes_clones_by_view(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, vec![]);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "draft".into(), false, w, cx);
        let base = pad.doc().id;
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        let first = pad.doc().mirror.as_ref().unwrap().id;
        pad.blank(w, cx);
        let second = pad.doc().id;
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        let other = pad.doc().mirror.as_ref().unwrap().id;
        pad.dispatch("VIEW_DOCLIST", w, cx);
        pad.update_document_list(cx);
        assert_eq!(pad.workspace.document_list.table.order, [base, other, first, second]);
        pad.list_sort(Column::Name, cx);
        pad.list_sort(Column::Name, cx);
        assert_eq!(pad.workspace.document_list.table.order, [other, base, second, first]);
        pad.choose_document(first, Modifiers::default(), w, cx);
        assert!(pad.workspace.right_active);
        assert_eq!(pad.doc().id, base);
        pad.choose_document(second, Modifiers { control: true, ..Default::default() }, w, cx);
        pad.dispatch("DOCLIST_CLOSE", w, cx);
        assert!(pad.dialog.is_empty());
        assert!(pad.workspace.second.is_none());
        assert_eq!(pad.docs.len(), 2);
        assert_eq!(pad.docs[0].input.read(cx).value(), "draft");
        assert!(pad.docs.iter().all(|doc| doc.mirror.is_none()));
    });
}

#[gpui_kit::test]
fn window_menu_dialog_and_dropdown_follow_the_active_group(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx, vec![]);
    pad.update_in(cx, |pad, w, cx| {
        pad.current().name = "left".into();
        pad.blank(w, cx);
        pad.current().name = "shared".into();
        pad.replace(0..0, "keep draft".into(), false, w, cx);
        let shared = pad.doc().id;
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        assert!(pad.workspace.right_active);
        pad.blank(w, cx);
        pad.current().name = "right".into();
        let right = pad.doc().id;
        let menu = catalog::menus().iter().position(|m| m.label == "Window").unwrap();
        pad.open_menu(menu, cx);
        let entries: Vec<_> = pad.menu.levels[0].0.iter().filter(|m| m.id.starts_with("tab:")).collect();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].label, "1: shared*");
        assert_eq!(entries[1].label, "2: right");
        assert!(pad.checked(&entries[1].id));
        pad.tab_dropdown(w, cx);
        assert_eq!(pad.menu.levels[0].0[0].label, "shared*");
        pad.dispatch("WINDOW_WINDOWS", w, cx);
        assert_eq!(pad.workspace.windows.list.order, [shared, right]);
        pad.windows_column(Column::Name, cx);
        assert_eq!(pad.workspace.windows.list.order, [right, shared]);
        pad.workspace.windows.list.reset(shared);
        pad.windows_action("close", w, cx);
        assert_eq!(pad.dialog, "windows");
        assert_eq!(pad.workspace.windows.list.order, [right]);
        pad.cancel(w, cx);
        pad.switch_view(false, w, cx);
        assert_eq!(pad.doc().id, shared);
        assert_eq!(pad.input().read(cx).value().as_str(), "keep draft");
        assert!(pad.doc().mirror.is_none());
        pad.dispatch("WINDOW_WINDOWS", w, cx);
        assert_eq!(pad.workspace.windows.list.order, [pad.docs[0].id, shared]);
    });
}
