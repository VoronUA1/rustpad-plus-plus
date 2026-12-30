use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn summary_counts_word_boundaries_selection_bytes_and_crlf(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "λ🙂\nx_y,one-two!\n".into(), false, w, cx);
        pad.current().format.encoding = "UTF_8".into();
        pad.highlight(0..8, cx);
        pad.dispatch("VIEW_SUMMARY", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad,w,cx| {
        assert_eq!(pad.dialog, "summary");
        assert_eq!(pad.message,"Characters (without line endings): 14\nWords: 4\nLines: 3\nDocument length: 22\n3 selected characters (9 bytes) in 1 ranges");
        pad.answer("ok",w,cx);
        assert!(pad.dialog.is_empty());
        pad.select_ranges(vec![0..2,7..10],cx);
        pad.dispatch("VIEW_SUMMARY",w,cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.message.ends_with("4 selected characters (5 bytes) in 2 ranges"), "{}", pad.message)
    });
}

#[gpui_kit::test]
fn summary_loads_saved_metadata_and_ignores_dismissed_requests(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.txt");
    std::fs::write(&path, "").unwrap();
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_SUMMARY", w, cx);
        pad.cancel(w, cx);
        pad.current().path = Some(path.clone());
        pad.settings.values.insert("COMBO_LOCALIZATION".into(), "tr".into());
        pad.dispatch("VIEW_SUMMARY", w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.message.starts_with(&format!("Tam dosya yolu: {}\nOluşturulma:", path.display())));
        assert!(pad.message.contains("\nDeğiştirilme: "));
        assert!(pad.message.ends_with("Satırlar: 1\nBelge uzunluğu: 0\n0 aralıkta 0 karakter (0 bayt) seçili"));
        pad.cancel(w, cx);
        pad.dispatch("VIEW_SUMMARY", w, cx);
        pad.cancel(w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, _, _| assert!(pad.dialog.is_empty() && pad.message.is_empty()));
}
