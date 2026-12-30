use crate::foundation::{
    Settings,
    associations::{Handlers, change, extension, mimeapps},
    catalog,
};
use crate::state::Pad;
use anyhow::Result;
use gpui_kit::TestAppContext;
use std::cell::{Cell, RefCell};

#[derive(Default)]
struct Desktop {
    current: RefCell<Option<String>>,
    fail: Cell<bool>,
}

impl Handlers for Desktop {
    fn target(&self, _: &str) -> Result<String> {
        Ok("text/plain".into())
    }
    fn current(&self, _: &str) -> Result<Option<String>> {
        Ok(self.current.borrow().clone())
    }
    fn identifier(&self) -> &'static str {
        "editor"
    }
    fn set(&self, _: &str, handler: Option<&str>) -> Result<()> {
        anyhow::ensure!(!self.fail.get(), "Read-only desktop");
        self.current.replace(handler.map(String::from));
        Ok(())
    }
}

#[test]
fn file_associations_restore_defaults_without_overriding_subsequent_changes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("associations.json");
    let desktop = Desktop::default();
    desktop.current.replace(Some("previous".into()));
    change(&path, &desktop, "TXT", true).unwrap();
    change(&path, &desktop, ".txt", true).unwrap();
    change(&path, &desktop, ".log", true).unwrap();
    assert_eq!(desktop.current.borrow().as_deref(), Some("editor"));
    change(&path, &desktop, "txt", false).unwrap();
    assert_eq!(desktop.current.borrow().as_deref(), Some("editor"));
    change(&path, &desktop, "log", false).unwrap();
    assert_eq!(desktop.current.borrow().as_deref(), Some("previous"));
    change(&path, &desktop, ".txt", true).unwrap();
    desktop.current.replace(Some("new selection".into()));
    change(&path, &desktop, ".txt", false).unwrap();
    assert_eq!(desktop.current.borrow().as_deref(), Some("new selection"));
    desktop.fail.set(true);
    assert!(change(&path, &desktop, ".txt", true).is_err());
    assert_eq!(std::fs::read_to_string(path).unwrap(), "{}");
}

#[test]
fn extensions_and_desktop_configuration_are_restricted_to_one_entry() {
    for input in ["", ".", "..", "file.rs", "txt/other", "a\\b", "a b", ".x\nfoo", "12345678901234567"] {
        assert!(extension(input).is_none());
    }
    assert_eq!(extension(" .C++ ").as_deref(), Some(".c++"));
    let original = "[Default Applications]\ntext/plain=previous.desktop;fallback.desktop;\ntext/html=browser.desktop;\n[Added Associations]\ntext/plain=other.desktop;\n";
    let after = mimeapps::update(original, "text/plain", Some("rustpad-plus-plus.desktop")).unwrap();
    assert!(after.contains("text/plain=rustpad-plus-plus.desktop\n"));
    assert!(after.contains("text/html=browser.desktop;"));
    assert!(after.contains("[Added Associations]\ntext/plain=other.desktop;"));
    assert_eq!(
        mimeapps::update(&after, "text/plain", Some("previous.desktop;fallback.desktop;")).unwrap(),
        original
    );
    assert!(mimeapps::update(original, "text/plain", Some("file\ntext/html=value")).is_err());
}

#[test]
fn desktop_file_urls_keep_unicode_and_skip_other_schemes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("λ notes #1.txt");
    let url = url::Url::from_file_path(&path).unwrap();
    assert_eq!(crate::app::open_files::paths(vec![url.into(), "https://example.com".into()]), [path]);
}

#[gpui_kit::test]
fn association_lists_and_custom_input_do_not_change_the_desktop(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(false, w, cx);
        pad.workspace.form.associations.provider = Some(|action| match action {
            Some((ext, true)) => Ok(vec![ext]),
            _ => Ok(vec![]),
        });
        pad.show_page(10, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.choices("REGEXT_LANG_LIST", cx).len(), 10);
        pad.pick_choice("REGEXT_LANG_LIST", "web script".into(), 4, w, cx);
        assert!(pad.choices("REGEXT_LANGEXT_LIST", cx).contains(&".xml".into()));
        pad.pick_choice("REGEXT_LANGEXT_LIST", ".html".into(), 0, w, cx);
        assert_eq!(pad.control_value("REGEXT_LANGEXT_LIST"), ".html");
        assert!(pad.association_active("ADDFROMLANGEXT_BUTTON", cx));
        pad.pick_choice("REGEXT_LANG_LIST", "customize".into(), 9, w, cx);
        assert!(!pad.association_active("ADDFROMLANGEXT_BUTTON", cx));
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("r s");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.field(0, cx), "rs");
        assert!(pad.association_active("ADDFROMLANGEXT_BUTTON", cx));
        pad.change_association("ADDFROMLANGEXT_BUTTON", w, cx);
        assert!(!pad.association_active("ADDFROMLANGEXT_BUTTON", cx));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.field(0, cx), "");
        assert_eq!(pad.choices("REGEXT_REGISTEREDEXTS_LIST", cx), [".rs"]);
        pad.pick_choice("REGEXT_REGISTEREDEXTS_LIST", ".rs".into(), 0, w, cx);
        assert!(pad.association_active("REMOVEEXT_BUTTON", cx));
        pad.change_association("REMOVEEXT_BUTTON", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.choices("REGEXT_REGISTEREDEXTS_LIST", cx).is_empty());
        pad.read_page(cx);
        assert!(!pad.settings.values.contains_key("CUSTOMEXT_EDIT"));
        pad.cancel(w, cx);
    });
}

#[test]
fn handler_names_match_desktop_packages() {
    use crate::foundation::associations::{linux, macos};
    let plist = include_str!("../packaging/macos/Info.plist");
    assert!(plist.contains(macos::System.identifier()));
    let desktop = include_str!("../packaging/linux/build-deb.sh");
    assert!(desktop.contains(linux::System.identifier()));
}
