use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn setup(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "α αβ Α α".into(), false, w, cx);
        pad.highlight(0..2, cx);
    });
    cx.run_until_parked();
    (pad, cx)
}

#[gpui_kit::test]
fn smart_highlighting_tracks_selection_and_never_clears_explicit_marks(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.doc().smart.get_ranges(cx), [0..2, 8..10, 11..13]);
        pad.mark(0, std::iter::once(3..7).collect(), cx);
        pad.highlight(3..5, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.doc().smart.get_ranges(cx).is_empty());
        assert_eq!(pad.doc().marks[0].get_ranges(cx).first(), Some(&(3..7)));
    });
}

#[gpui_kit::test]
fn smart_highlighting_follows_find_options_and_clears_on_disable(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.query.case = true;
        pad.query.word = false;
        pad.toggle_option("CHECK_SMARTHILITEUSEFINDSETTINGS", w, cx);
        assert!(!pad.option_active("CHECK_SMARTHILITECASESENSITIVE"));
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.doc().smart.get_ranges(cx), [0..2, 3..5, 11..13]);
        pad.toggle_option("CHECK_ENABLSMARTHILITE", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.doc().smart.get_ranges(cx).is_empty());
        assert!(!pad.option_active("CHECK_SMARTHILITEANOTHERRVIEW"));
    });
}

#[gpui_kit::test]
fn smart_highlighting_tracks_split_and_cloned_editors(cx: &mut TestAppContext) {
    let (pad, cx) = setup(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.blank(w, cx);
        pad.replace(0..0, "Α".into(), true, w, cx);
        pad.dispatch("VIEW_GOTO_ANOTHER_VIEW", w, cx);
        pad.toggle_option("CHECK_SMARTHILITEANOTHERRVIEW", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.docs[0].smart.get_ranges(cx), [0..2, 8..10, 11..13]);
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.docs[0].smart.get_ranges(cx).is_empty());
        assert_eq!(pad.doc().smart.get_ranges(cx).first(), Some(&(0..2)));
        pad.highlight(0..0, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, cx| assert!(pad.doc().smart.get_ranges(cx).is_empty()));
}
