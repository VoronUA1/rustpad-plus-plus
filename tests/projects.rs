use crate::{
    foundation::{
        Settings, catalog,
        projects::{Node, Tree},
    },
    state::{Pad, projects::PANELS},
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use std::fs;

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

#[test]
fn workspace_xml_preserves_relative_paths_unicode_and_external_edits() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("workspace.xml");
    let file = dir.path().join("src").join("a&b.rs");
    let mut tree = Tree::default();
    tree.add(vec![Node::folder("π & \"Rust\"".into())]);
    tree.add(vec![Node::folder("Sources".into())]);
    tree.add(vec![Node::file(file.clone())]);
    tree.save(path.clone()).unwrap();
    let xml = fs::read_to_string(&path).unwrap();
    assert!(xml.contains("π &amp; &quot;Rust&quot;"));
    assert!(!xml.contains(&dir.path().to_string_lossy().to_string()));
    let mut loaded = Tree::load(path.clone()).unwrap();
    assert_eq!(loaded.root.get(&[0, 0, 0]).unwrap().file.as_ref(), Some(&file));
    assert_eq!(loaded.rows.len(), 2);
    loaded.selection = vec![0];
    loaded.toggle();
    loaded.selection.push(0);
    loaded.toggle();
    assert_eq!(loaded.rows.len(), 4);
    assert!(!loaded.dirty);
    loaded.rename("Library".into());
    fs::write(&path, "external").unwrap();
    assert!(loaded.save(path.clone()).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "external");
    assert!(Tree::load(path).is_err());
}

#[test]
fn directory_import_keeps_hierarchy_and_skips_hidden_directories() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["src", ".hidden"] {
        let folder = dir.path().join(name);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("file.txt"), "content").unwrap();
    }
    fs::write(dir.path().join("readme"), "").unwrap();
    let entries = Tree::directory(dir.path(), 1).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "src");
    assert_eq!(entries[0].children[0].name, "file.txt");
    assert_eq!(entries[1].name, "readme");
}

#[gpui_kit::test]
fn independent_panels_move_rename_remove_and_cancel_exit(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    for (index, id) in PANELS.iter().enumerate() {
        pad.update_in(cx, |pad, w, cx| {
            pad.dispatch(id, w, cx);
            assert!(pad.projects.focus.is_focused(w));
            assert!(pad.workspace.browser.folders.roots.is_empty());
            pad.dispatch("PROJECT_ADD", w, cx);
            pad.fields[0].update(cx, |i, cx| i.set_value(format!("Project {index}"), w, cx));
            pad.answer("ok", w, cx);
        });
    }
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch(PANELS[0], w, cx);
        for (index, tree) in pad.projects.trees.iter().enumerate() {
            assert_eq!(tree.selected().name, format!("Project {index}"));
        }
        pad.dispatch("PROJECT_FOLDER", w, cx);
    });
    cx.simulate_keystrokes("a enter left");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.projects.trees[0].selection, [0]);
        pad.dispatch("PROJECT_FOLDER", w, cx);
    });
    cx.simulate_keystrokes("b enter ctrl-up f2 c enter");
    pad.update_in(cx, |pad, _, _| {
        let tree = &pad.projects.trees[0];
        assert_eq!(tree.selected().name, "c");
        assert_eq!(tree.selection, [0, 0]);
        assert_eq!(tree.root.get(&[0, 1]).unwrap().name, "a");
    });
    cx.simulate_keystrokes("delete left delete escape");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.projects.trees[0].root.children.len(), 1);
        pad.dispatch("FILE_EXIT", w, cx);
        assert_eq!(pad.dialog, "project_save");
        pad.answer("discard", w, cx);
        assert!(pad.message.contains("Project Panel 2"));
        pad.answer("cancel", w, cx);
        assert!(!pad.exiting);
        assert!(pad.projects.trees.iter().all(|tree| tree.dirty));
    });
}

#[gpui_kit::test]
fn save_copy_restore_and_reject_bad_reload(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("work.xml");
    let copy = dir.path().join("copy.xml");
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch(PANELS[1], w, cx);
        pad.projects.trees[1].add(vec![Node::folder("first".into())]);
        pad.save_project(1, Some(path.clone()), false, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(!pad.projects.trees[1].dirty);
        pad.projects.trees[1].rename("second".into());
        pad.save_project(1, Some(copy.clone()), true, w, cx);
    });
    cx.run_until_parked();
    assert_eq!(Tree::load(copy).unwrap().root.children[0].name, "second");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.projects.trees[1].dirty);
        assert_eq!(pad.projects.trees[1].path.as_ref(), Some(&path));
        pad.dispatch("PROJECT_RELOAD", w, cx);
        pad.answer("discard", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.projects.trees[1].root.children[0].name, "first");
        pad.remember_panel();
        pad.projects.trees[1] = Tree::default();
        pad.restore_panel(false, w, cx);
    });
    cx.run_until_parked();
    fs::write(&path, "<broken>").unwrap();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.projects.trees[1].root.children.len(), 1);
        pad.dispatch("PROJECT_RELOAD", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.dialog, "message");
        assert_eq!(pad.projects.trees[1].root.children[0].name, "first");
    });
}

#[gpui_kit::test]
fn project_search_filters_deduplicates_and_never_expands_scope(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("one.rs");
    let other = dir.path().join("two.txt");
    let outside = dir.path().join("other.rs");
    for path in [&file, &other, &outside] {
        fs::write(path, "cat").unwrap();
    }
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch(PANELS[0], w, cx);
        for tree in &mut pad.projects.trees[..2] {
            tree.add(vec![Node::folder("project".into())]);
            tree.add(vec![Node::file(file.clone()), Node::file(other.clone())]);
        }
        pad.dispatch("PROJECT_FIND", w, cx);
        assert_eq!(pad.projects.search, [true, false, false]);
        pad.projects.search = [true, true, false];
        for (index, value) in [(0, "cat"), (1, "catcat"), (3, "*.rs")] {
            pad.fields[index].update(cx, |i, cx| i.set_value(value, w, cx));
        }
        pad.answer("files", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.workspace.history.entries[0].results.len(), 1);
        pad.dispatch("PROJECT_FIND", w, cx);
        pad.projects.search = [true, true, false];
        pad.answer("replace_files", w, cx);
        assert_eq!(pad.dialog, "confirm_folder");
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    assert_eq!(fs::read_to_string(&file).unwrap(), "catcat");
    assert_eq!(fs::read_to_string(&other).unwrap(), "cat");
    assert_eq!(fs::read_to_string(&outside).unwrap(), "cat");
    pad.update_in(cx, |pad, w, cx| {
        pad.cancel(w, cx);
        pad.dispatch("PROJECT_REMOVE", w, cx);
        pad.answer("remove", w, cx);
        assert!(file.exists());
        pad.dispatch("SEARCH_FINDINFILES", w, cx);
        assert!(!pad.projects.searching);
    });
}

#[test]
fn drag_reparents_folders_without_cycles_or_losing_later_siblings() {
    let mut tree = Tree::default();
    tree.add(vec![Node::folder("Project".into())]);
    tree.add(vec![Node::folder("a".into()), Node::folder("b".into())]);
    tree.add(vec![Node::folder("c".into())]);
    tree.transfer(&[0, 0], &[0, 0, 0]);
    assert_eq!(tree.root.get(&[0, 0, 0]).unwrap().name, "c");
    tree.transfer(&[0, 0], &[0, 1]);
    assert_eq!(tree.selection, [0, 0, 0]);
    assert_eq!(tree.selected().name, "a");
    assert_eq!(tree.root.get(&[0, 0]).unwrap().name, "b");
    assert_eq!(tree.selected().children[0].name, "c");
}

#[gpui_kit::test]
fn custom_extensions_open_workspace_and_session_without_recursive_import(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("doc.txt");
    fs::write(&file, "document").unwrap();
    let session = dir.path().join("docs.RPS");
    let workspace = dir.path().join("project.rpw");
    fs::write(&session, crate::foundation::xml::session(&[file, session.clone(), workspace.clone()], 0)).unwrap();
    let mut tree = Tree::default();
    tree.add(vec![Node::folder("Sample".into())]);
    tree.save(workspace.clone()).unwrap();
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(false, w, cx);
        pad.show_page(23, w, cx);
        for (i, value) in [".rps", "RPW"].into_iter().enumerate() {
            pad.fields[i].update(cx, |field, cx| field.set_value(value, w, cx));
        }
        pad.read_page(cx);
        pad.dialog.clear();
        assert_eq!(pad.document_extension("EDIT_SESSIONFILEEXT"), Some("rps"));
        assert_eq!(pad.document_extension("EDIT_WORKSPACEFILEEXT"), Some("RPW"));
        pad.open_paths(vec![workspace.clone()], w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.project_index(), Some(0));
        assert_eq!(pad.projects.trees[0].root.children[0].name, "Sample");
        assert!(pad.doc().path.is_none());
        pad.open_paths(vec![session], w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.docs.len(), 1);
        assert_eq!(pad.input().read(cx).value().as_str(), "document");
        assert_eq!(pad.projects.trees[0].path.as_ref(), Some(&workspace));
    });
}

#[gpui_kit::test]
fn project_file_rename_updates_only_the_reference(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("original.txt");
    fs::write(&original, "preserved").unwrap();
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch(PANELS[0], w, cx);
        let tree = &mut pad.projects.trees[0];
        tree.add(vec![Node::folder("Project".into())]);
        tree.add(vec![Node::file(original.clone())]);
        pad.dispatch("PROJECT_RENAME", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value("absent.txt", w, cx));
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        let node = pad.projects.trees[0].selected();
        assert!(node.missing);
        assert_eq!(node.name, "absent.txt");
        pad.dispatch("PROJECT_PATH", w, cx);
        pad.fields[0].update(cx, |i, cx| i.set_value(original.to_string_lossy().into_owned(), w, cx));
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        let node = pad.projects.trees[0].selected();
        assert!(!node.missing);
        assert_eq!(node.name, "original.txt");
    });
    assert_eq!(fs::read_to_string(original).unwrap(), "preserved");
}
