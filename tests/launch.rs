use crate::{
    app::arguments::Arguments,
    foundation::{Settings, catalog, udl::Library},
    state::{Pad, table::Column},
};
use gpui_kit::TestAppContext;
use std::{fs, path::PathBuf};

#[test]
fn quoted_arguments_and_literal_paths_are_separate() {
    let args = Arguments::parse(
        [
            r#"-titleAdd="Release notes""#,
            r#"-settingsDir="custom profile""#,
            r#"-udl="My UDL""#,
            "-lrust",
            "-noPlugin",
            "-openFoldersAsWorkspace",
            "--",
            "-fullReadOnly",
            "*.txt",
        ]
        .map(Into::into),
    )
    .unwrap();
    assert_eq!(args.launch.title, "Release notes");
    assert!(args.launch.no_plugins);
    assert!(args.docs.workspace);
    assert!(!args.launch.readonly());
    assert_eq!(args.settings_dir.unwrap(), std::path::absolute("custom profile").unwrap());
    assert_eq!(args.docs.language.as_deref(), Some("UDL:My UDL"));
    assert_eq!(args.paths, [PathBuf::from("-fullReadOnly"), PathBuf::from("*.txt")]);
}

#[test]
fn file_patterns_recurse_only_when_requested() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir(root.join("sub")).unwrap();
    for name in ["one.txt", "two.TXT", "no.txt", "sub/abc.txt", "sub/abc.md"] {
        fs::write(root.join(name), "").unwrap();
    }
    let pattern = root.join("???.txt").into_os_string();
    let args = Arguments::parse([pattern.clone()]).unwrap();
    assert_eq!(args.paths, [root.join("one.txt"), root.join("two.TXT")]);
    let args = Arguments::parse([pattern, "-r".into()]).unwrap();
    assert_eq!(args.paths, [root.join("one.txt"), root.join("two.TXT"), root.join("sub/abc.txt")]);
    let args = Arguments::parse(["-r".into(), root.as_os_str().into()]).unwrap();
    assert_eq!(args.paths, [root]);
}

#[gpui_kit::test]
fn full_read_only_modes_apply_to_opened_files_and_future_tabs(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("sample.txt");
    fs::write(&file, "# Hello").unwrap();
    let args = Arguments::parse([
        "-fullReadOnlySavingForbidden".into(),
        "-udl=Markdown (preinstalled)".into(),
        "-titleAdd=Review".into(),
        file.into_os_string(),
    ])
    .unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.workspace.languages = Library::load(temp.path());
        pad.apply_launch(args.launch);
        assert!(pad.doc().readonly);
        pad.open_arguments(args.paths, args.docs, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.window_title().ends_with("Rustpad++ - Review"));
        assert_eq!(Column::Language.value(pad.doc(), cx), "Markdown (preinstalled)");
        assert!(!pad.doc().decorations.syntax.get_ranges(cx).is_empty());
        for id in ["EDIT_TOGGLEREADONLY", "EDIT_CLEARREADONLYFORALLDOCS", "FILE_SAVEAS", "FILE_SAVECOPYAS"] {
            assert!(!pad.enabled(id, cx));
            pad.dispatch(id, w, cx);
            assert!(pad.doc().readonly);
            assert!(!pad.doc().saving);
        }
        pad.blank(w, cx);
        assert!(pad.doc().readonly);
        pad.apply_launch(Arguments::parse(["-fullReadOnly".into()]).unwrap().launch);
        pad.dispatch("EDIT_TOGGLEREADONLY", w, cx);
        assert!(!pad.doc().readonly);
        pad.blank(w, cx);
        assert!(pad.doc().readonly);
    });
}

#[test]
fn function_export_writes_the_active_file_and_preserves_input() {
    catalog::init().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("δοκιμή.py");
    let text = "class Example:\n    def first(self): pass\n    def second(self): pass\n\ndef outside(): pass\n";
    fs::write(&path, text).unwrap();
    let args =
        Arguments::parse(["-export=functionList".into(), "-lpython".into(), path.as_os_str().into()]).unwrap();
    assert!(args.batch(&Settings::default()).unwrap());
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.path().join("δοκιμή.py.result.json")).unwrap()).unwrap();
    assert_eq!(
        data,
        serde_json::json!({"root":"δοκιμή.py","nodes":[{"name":"Example","leaves":["first","second"]}],"leaves":["outside"]})
    );
    assert_eq!(fs::read_to_string(path).unwrap(), text);
    let print = Arguments::parse(["-quickPrint".into()]).unwrap();
    assert!(print.print && print.paths.is_empty());
    assert!(print.batch(&Settings::default()).is_err());
}
