use crate::foundation::xml;
use std::path::{Path, PathBuf};

#[test]
fn session_xml_escapes_special_characters() {
    let files = vec![PathBuf::from("café & rust.rs"), PathBuf::from("other.txt")];
    let text = xml::session(&files, 1);
    assert!(text.contains("café &amp; rust.rs"));
    assert_eq!(xml::paths(&text, Path::new("")).unwrap(), files);
    assert!(xml::paths("<unexpected/>", Path::new("")).is_err());
}

#[test]
fn shortcut_validation() {
    let entries = r#"<RustpadPlus><UserDefinedCommands><Command Ctrl="yes" Alt="no" Shift="no" Key="68"/></UserDefinedCommands></RustpadPlus>"#;
    assert_eq!(xml::shortcuts(entries).unwrap(), 1);
    assert!(xml::shortcuts(&entries.replace("68", "X")).is_err());
}

#[test]
fn imported_style_colors() {
    let text =
        r#"<GlobalStyles><WidgetStyle name="Default Style" fgColor="ABCDEF" bgColor="FFFFFF"/></GlobalStyles>"#;
    let style = xml::theme(text).unwrap();
    assert_eq!(style["background"], 0xffffff);
    assert_eq!(style["foreground"], 0xabcdef);
    assert!(xml::theme("<invalid/>").is_err());
}
