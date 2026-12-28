use crate::{
    editor::printing::{PrintJob, layout::Paper},
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

fn paper(selection: bool) -> Paper {
    Paper { width: 540., height: 720., selection }
}

#[test]
fn selection_keeps_original_line_numbers_and_utf8_boundaries() {
    let text = "first\n📝 item\nsecond\nlast";
    let range = text.find('📝').unwrap()..text.find("\nlast").unwrap();
    let job = PrintJob::new(&Settings::default(), "new 1", None, text, range);
    let selected = job.layout(paper(true)).unwrap();
    assert_eq!(selected.pages[0].lines, ["2  📝 item", "3  second"]);
    assert_eq!(job.layout(paper(false)).unwrap().pages[0].lines.len(), 4);
    assert!(!serde_json::to_string(&job).unwrap().contains("second"));
}

#[test]
fn page_variables_are_substituted_once_per_page() {
    let mut settings = Settings::default();
    settings.options.insert("CHECK_PRINTFORMFEED".into(), true);
    settings.values.insert("EDIT_HLEFT".into(), "$(FILE_NAME)".into());
    settings.values.insert("EDIT_HMIDDLE".into(), "$(UNKNOWN)".into());
    settings.values.insert("EDIT_FRIGHT".into(), "Page $(CURRENT_PRINTING_PAGE)".into());
    let job = PrintJob::new(&settings, "$(TIME).rs", None, "first\u{c}second", 0..0);
    let layout = job.layout(paper(false)).unwrap();
    assert_eq!(layout.pages.len(), 2);
    assert_eq!(layout.pages[0].header, ["$(TIME).rs", "$(UNKNOWN)", ""]);
    assert_eq!(layout.pages[1].footer[2], "Page 2");
    let plain = layout.plain_text();
    assert!(plain.contains("first") && plain.contains("\u{c}") && plain.contains("second"));
}

#[test]
fn narrow_pages_wrap_text_and_reject_invalid_margins() {
    let mut settings = Settings::default();
    settings.options.insert("CHECK_PRINTLINENUM".into(), false);
    settings.options.insert("RADIO_BW".into(), true);
    let text = "a\tb\n".repeat(9);
    let job = PrintJob::new(&settings, "new 1", None, &text, 0..0);
    assert_eq!((job.foreground, job.background), (0, 0xffffff));
    let layout = job.layout(Paper { width: 100., height: 53., selection: false }).unwrap();
    assert!(layout.pages.len() > 1);
    assert!(layout.pages.iter().all(|p| p.lines.len() <= layout.rows));
    assert!(!layout.plain_text().contains('\t'));
    assert!(job.layout(Paper { width: 0., height: 25., selection: false }).is_err());
    let long = "界".repeat(120);
    let wrapped = PrintJob::new(&settings, "new 1", None, &long, 0..0).layout(paper(false)).unwrap();
    assert_eq!(wrapped.pages[0].lines.concat(), long);
}

#[gpui_kit::test]
fn print_fields_support_focus_variable_insertion_and_cancel(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.open_form(false, w, cx);
        pad.show_page(14, w, cx);
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.fields[2].update(cx, |field, cx| {
            field.set_value("📝 placeholder", w, cx);
            field.set_selected_range(5..16, cx);
            field.focus(w, cx)
        });
    });
    cx.run_until_parked();
    pad.update_in(cx, |pad, w, cx| {
        pad.pick_choice("COMBO_VARLIST", "Page".into(), 3, w, cx);
        pad.add_print_variable(w, cx);
        assert_eq!(pad.workspace.form.print_part, Some(2));
        assert_eq!(pad.field(2, cx), "📝 $(CURRENT_PRINTING_PAGE)");
        pad.toggle_option("RADIO_BW", w, cx);
        assert!(pad.option_checked("RADIO_BW"));
        assert!(!pad.option_checked("RADIO_NOBG"));
        pad.toggle_option("CHECK_PRINTLINENUM", w, cx);
        pad.fields[6].update(cx, |field, cx| field.set_value("12", w, cx));
        pad.read_page(cx);
        assert_eq!(pad.settings.number("EDIT_ML", 0), 12);
        assert!(!pad.settings.enabled("CHECK_PRINTLINENUM"));
        pad.cancel(w, cx);
        assert!(pad.settings.enabled("CHECK_PRINTLINENUM"));
        assert_eq!(pad.settings.number("EDIT_ML", 0), 0);
        assert!(pad.option_checked("RADIO_NOBG"));
        assert!(pad.input().read(cx).value().is_empty());
    });
}

#[cfg(windows)]
#[test]
fn windows_print_renderer_draws_unicode_without_a_printer() {
    let mut settings = Settings::default();
    settings.options.insert("CHECK_PRINTFORMFEED".into(), true);
    settings.options.insert("CHECK_HBOLD".into(), true);
    settings.values.insert("EDIT_HLEFT".into(), "$(FILE_NAME)".into());
    settings.values.insert("EDIT_FMIDDLE".into(), "$(CURRENT_PRINTING_PAGE)".into());
    let job = PrintJob::new(&settings, "example.rs", None, "a\tb\nçığ 📝\u{c}last", 0..0);
    crate::state::printing::windows_print(&job, false, true).unwrap();
}
