use crate::{
    editor::links::{SCHEMES, ranges},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn urls<'a>(text: &'a str, custom: &str) -> Vec<&'a str> {
    ranges(text, custom).into_iter().map(|r| &text[r]).collect()
}

#[test]
fn schemes_and_boundaries() {
    let text = "Xhttps://example.org _http://test 2http://test (HTTP://example.org). git://test/x foo://a";
    assert_eq!(urls(text, SCHEMES), ["HTTP://example.org", "git://test/x"]);
    assert_eq!(urls(text, "foo://"), ["HTTP://example.org", "foo://a"]);
    assert!(urls("mailto: ftp://host:bad/test", SCHEMES).is_empty());
}

#[test]
fn query_values_fragments_and_balanced_brackets() {
    let text = r#"λ 'https://example.org/(a)' <http://test/?q="x y"&id=2#part?> [https://test/x]"#;
    assert_eq!(urls(text, ""), ["https://example.org/(a)", r#"http://test/?q="x y"&id=2#part"#, "https://test/x"]);
    assert_eq!(
        urls("mailto:a@example.org\u{200b} file://test%20x", ""),
        ["mailto:a@example.org", "file://test%20x"]
    );
}

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "λ git://test/x.".into(), false, w, cx);
        pad.toggle_option("CHECK_CLICKABLELINK_FULLBOXMODE", w, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn links_follow_both_views_and_can_be_disabled(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().decorations.links.get_ranges(cx).first(), Some(&(3..15)));
        assert_eq!(pad.doc().decorations.frames.get_ranges(cx).first(), Some(&(3..15)));
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().mirror.as_ref().unwrap().decorations.links.get_ranges(cx).first(), Some(&(3..15)));
        pad.toggle_option("CHECK_CLICKABLELINK_ENABLE", w, cx);
        assert!(!pad.option_active("URISCHEMES_EDIT"));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.doc().decorations.links.get_ranges(cx).is_empty());
        assert!(pad.doc().mirror.as_ref().unwrap().decorations.frames.get_ranges(cx).is_empty());
    });
}

#[gpui_kit::test]
fn custom_protocol_requires_confirmation_and_cancel_returns_to_editor(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        let bounds = pad.input().read(cx).range_to_bounds(&(3..15)).unwrap();
        assert!(pad.follow_link(false, bounds.center(), w, cx));
        assert_eq!(pad.dialog, "open_link");
        assert_eq!(pad.message, "git://test/x");
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.dialog.is_empty());
        assert!(pad.workspace.link_target.is_none());
    });
}
