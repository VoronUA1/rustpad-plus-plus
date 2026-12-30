use crate::{
    assets::{Assets, fluent},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{AssetSource, TestAppContext};
use std::io::Cursor;

fn pixels(settings: &Settings, dark: bool, id: &str, disabled: bool, size: f32) -> Vec<u8> {
    let (path, _) = fluent::path(settings, dark, id, disabled, size);
    let bytes = Assets.load(&path).unwrap().unwrap();
    let mut decoder = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let mut data = vec![0; decoder.output_buffer_size().unwrap()];
    let info = decoder.next_frame(&mut data).unwrap();
    assert_eq!(info.width, size as u32);
    assert_eq!(info.width, info.height);
    data
}

#[test]
fn all_fluent_icons_and_disabled_variants_decode_at_native_sizes() {
    for key in ["RADIO_SMALLICON", "RADIO_BIGICON2"] {
        let mut settings = Settings::default();
        settings.options.insert(key.into(), true);
        for dark in [false, true] {
            let mut disabled = 0;
            for id in catalog::TOOLBAR.lines().filter(|id| !id.is_empty()) {
                let (_, has_disabled) = fluent::path(&settings, dark, id, true, 24.);
                disabled += usize::from(has_disabled);
                for size in [16., 20., 24., 32., 40., 48., 64., 80., 96.] {
                    let image = pixels(&settings, dark, id, false, size);
                    assert!(image.as_chunks::<4>().0.iter().any(|p| p[3] != 0));
                    if has_disabled {
                        assert_ne!(pixels(&settings, dark, id, true, size), image);
                    }
                }
            }
            assert_eq!(disabled, 15);
        }
    }
}

#[test]
fn complete_and_partial_tints_keep_alpha_and_use_distinct_colors() {
    let mut settings = Settings::default();
    settings.options.insert("RADIO_SMALLICON".into(), true);
    let original = pixels(&settings, false, "FILE_NEW", false, 32.);
    settings.options.insert("RADIO_RED".into(), true);
    let partial = pixels(&settings, false, "FILE_NEW", false, 32.);
    settings.options.insert("RADIO_COMPLETE".into(), true);
    let full = pixels(&settings, false, "FILE_NEW", false, 32.);
    assert_ne!(original, partial);
    assert_ne!(full, partial);
    for (src, pixel) in original.as_chunks::<4>().0.iter().zip(full.as_chunks::<4>().0) {
        assert_eq!(pixel[3], src[3]);
        if pixel[3] > 0 {
            assert_eq!(&pixel[..3], [0xe8, 0x11, 0x23])
        }
    }
}

#[gpui_kit::test]
fn toolbar_color_controls_and_cancel(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(false, w, cx);
        pad.show_page(1, w, cx);
        assert!(pad.option_checked("RADIO_STANDARD"));
        assert!(!pad.option_active("RADIO_COMPLETE"));
        pad.toggle_option("RADIO_SMALLICON2", w, cx);
        assert!(pad.option_active("RADIO_COMPLETE"));
        pad.toggle_option("RADIO_COMPLETE", w, cx);
        assert!(!pad.option_checked("RADIO_PARTIAL"));
        pad.toggle_option("RADIO_CUSTOMCOLOR", w, cx);
        pad.pick_color("toolbar".into(), 0x123456, w, cx);
        let (path, _) = fluent::path(&pad.settings, true, "FILE_NEW", false, 24.);
        assert_eq!(path, "fluent/dark/filled/FILE_NEW/24/complete/123456.png");
        pad.answer("cancel", w, cx);
        assert!(pad.option_checked("RADIO_STANDARD"));
        assert!(!pad.settings.theme_colors.contains_key("toolbar"));
    });
}
