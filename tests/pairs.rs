use crate::{
    editor::pairs::tag,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[test]
fn html_void_elements_comments_and_quoted_attributes() {
    assert_eq!(tag("<Section class=\"a > b\"", "HTML").as_deref(), Some("</Section>"));
    assert_eq!(tag("<x:节点 id='x'", "XML").as_deref(), Some("</x:节点>"));
    assert_eq!(tag("<img", "XML").as_deref(), Some("</img>"));
    for head in [
        "<br",
        "<IMG src='x'",
        "<a/",
        "</a",
        "<!-- <em",
        "<!doctype html",
        "<a x='",
        "<?xml",
        "<script>if(a<b",
        "<a>body",
    ] {
        assert_eq!(tag(head, "HTML"), None, "{head}");
    }
    assert!(tag("<example", "TEXT").is_none());
}

#[gpui_kit::test]
fn paired_input_respects_context_and_skips_automatic_closers(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        for id in ["AUTOCTAG_CHECK", "AUTOCPARENTHESES_CHECK", "AUTOCBRACKET_CHECK", "AUTOC_QUOTESCHECK"] {
            pad.toggle_option(id, w, cx);
        }
        pad.dispatch("LANG_HTML", w, cx);
        pad.replace(0..0, "<div".into(), false, w, cx);
        assert!(pad.insert_pair(">", w, cx));
        assert_eq!(pad.input().read(cx).value().as_str(), "<div></div>");
        assert_eq!(pad.input().read(cx).cursor(), 5);
        pad.blank(w, cx);
        assert!(pad.insert_pair("(", w, cx));
        assert!(pad.insert_pair("[", w, cx));
        pad.replace(2..2, "λ".into(), false, w, cx);
        assert!(pad.insert_pair("]", w, cx));
        assert!(pad.insert_pair(")", w, cx));
        assert_eq!(pad.input().read(cx).value().as_str(), "([λ])");
        assert_eq!(pad.input().read(cx).cursor(), 6);
        pad.highlight(2..2, cx);
        assert!(!pad.insert_pair("(", w, cx));
        assert!(!pad.insert_pair("'", w, cx));
        pad.blank(w, cx);
        pad.replace(0..0, "()".into(), false, w, cx);
        pad.highlight(1..1, cx);
        assert!(!pad.insert_pair(")", w, cx));
    });
}
