use super::*;
use gpui_kit::component::input::Input;

fn area(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x * 1.8)).top(px(y * 1.9)).w(px(w * 1.8)).h(px(h * 1.9))
}
impl Pad {
    fn find_button(&self, id: &'static str, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.hover();
        let enabled = id != "prev" || !self.query.regex || self.regex_backward();
        div()
            .id(id)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .px(px(4.))
            .text_center()
            .border_1()
            .rounded(px(3.))
            .border_color(self.edge())
            .bg(self.paper())
            .line_height(px(15.))
            .child(self.settings.tr(label))
            .when(!enabled, |d| d.opacity(0.45))
            .when(enabled, |d| {
                d.hover(move |s| s.bg(hover).border_color(rgb(0x0078d7)))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.answer(id, w, cx)))
            })
    }
    pub(super) fn refine_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = &self.workspace.result_tabs;
        let q = &tabs.query;
        let mut sheet = div()
            .relative()
            .w(px(657.))
            .h(px(262.))
            .bg(self.bg())
            .child(area(6., 11., 75., 10.).text_right().child(self.settings.tr("Find what :")))
            .child(
                area(83., 9., 178., 14.).child(Input::new(&self.fields[0]).xsmall().rounded(px(2.)).size_full()),
            )
            .child(area(268., 9., 90., 14.).child(self.find_button("ok", "Find All", cx)))
            .child(area(268., 27., 90., 14.).child(self.find_button("cancel", "Close", cx)))
            .child(area(6., 70., 200., 48.).border_1().border_color(self.edge()))
            .child(area(11., 65., 48., 10.).bg(self.bg()).child(self.settings.tr("Search Mode")))
            .child(area(6., 121., 350., 14.).truncate().child(self.message.clone()));
        for (label, checked, x, y, radio) in [
            ("Search only in found lines", !tabs.entire_files, 12., 31., false),
            ("Match whole word only", q.word && !q.regex, 12., 43., false),
            ("Match case", q.case, 12., 55., false),
            ("Normal", !q.regex && !q.extended, 12., 82., true),
            ("Extended (\\n, \\r, \\t, \\0, \\x...)", q.extended, 12., 94., true),
            ("Regular expression", q.regex, 12., 106., true),
            (". matches newline", q.dot_newline, 97., 106., false),
        ] {
            sheet = sheet.child(
                area(
                    x,
                    y,
                    if x > 90. {
                        102.
                    } else if y == 106. {
                        84.
                    } else {
                        245.
                    },
                    10.,
                )
                .child(self.search_option(label, checked, radio, cx)),
            );
        }
        sheet
    }

    pub(super) fn find_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sheet = div().relative().w(px(740.)).h(px(374.)).bg(self.color(0xf9f9f9, 0x303030));
        let mut tabs = area(3., 1., 403., 15.).flex().items_end().border_b_1().border_color(self.edge());
        let projects = self.projects.searching;
        let current = if projects { "FINDINPROJECTS" } else { self.dialog.as_str() };
        for (id, label) in [
            ("FIND", "Find"),
            ("REPLACE", "Replace"),
            ("FINDINFILES", "Find in Files"),
            ("FINDINPROJECTS", "Find in Projects"),
            ("MARK", "Mark"),
        ] {
            if id == "FINDINPROJECTS" && !self.projects.available {
                continue;
            }
            tabs = tabs.child(
                div()
                    .id(id)
                    .px(px(14.))
                    .py(px(4.))
                    .border_1()
                    .border_color(self.edge())
                    .bg(if current == id { self.paper() } else { self.bg() })
                    .on_click(cx.listener(move |pad, _, w, cx| pad.answer(id, w, cx)))
                    .child(self.settings.tr(label)),
            )
        }
        sheet = sheet.child(tabs);
        let files = self.dialog == "FINDINFILES";
        let replace = self.dialog == "REPLACE";
        let mark = self.dialog == "MARK";
        let q = &self.query;
        for (i, label, y) in
            [(0, "Find what :", 20.), (1, "Replace with :", 38.), (3, "Filters :", 56.), (2, "Directory :", 74.)]
        {
            if projects && i == 2 {
                continue;
            }
            if i > 0 && !files && !(replace && i == 1) {
                continue;
            }
            sheet = sheet.child(area(4., y + 2., 63., 12.).text_right().child(self.settings.tr(label))).child(
                area(71., y, if i == 2 { 176. } else { 215. }, 14.)
                    .bg(self.paper())
                    .when(i == 0 && self.settings.enabled("CHECK_MONOSPACEDFONT_FINDDLG"), |d| {
                        d.font_family(if cfg!(windows) {
                            "Courier New"
                        } else if cfg!(target_os = "macos") {
                            "Menlo"
                        } else {
                            "DejaVu Sans Mono"
                        })
                    })
                    .child(Input::new(&self.fields[i]).xsmall().rounded(px(2.)).size_full()),
            )
        }
        if replace || files {
            sheet = sheet.child(area(269., 32., 17., 8.).child(self.find_button("swap", "⇅", cx)))
        }
        if files && !projects {
            sheet = sheet
                .child(area(250., 74., 16., 14.).child(self.find_button("directory", "…", cx)))
                .child(area(270., 74., 16., 14.).child(self.find_button("parent", "«", cx)))
        }
        let mut checks = vec![
            ("Match whole word only", q.word && !q.regex, 12., 90., false),
            ("Match case", q.case, 12., 102., false),
            ("Normal", !q.regex && !q.extended, 12., 143., true),
            ("Extended (\\n, \\r, \\t, \\0, \\x...)", q.extended, 12., 155., true),
            ("Regular expression", q.regex, 12., 167., true),
            (". matches newline", q.dot_newline, 97., 167., false),
        ];
        if projects {
            for (i, label) in ["Project Panel 1", "Project Panel 2", "Project Panel 3"].into_iter().enumerate() {
                checks.push((label, self.projects.search[i], 299., 83. + i as f32 * 13., false));
            }
        } else if files {
            checks.extend([
                ("In all sub-folders", q.recursive, 299., 87., false),
                ("In hidden folders", q.hidden, 299., 100., false),
            ])
        } else {
            checks.extend([
                ("Wrap around", q.wrap, 12., 114., false),
                ("Backward direction", q.backward, 12., 78., false),
                ("In selection", q.in_selection, 190., 58., false),
            ])
        }
        if mark {
            checks.extend([
                ("Bookmark line", q.bookmark, 12., 54., false),
                ("Purge for each search", q.purge, 12., 66., false),
            ])
        }
        sheet = sheet.child(area(6., 134., 200., 45.).border_1().border_color(self.edge())).child(
            area(11., 130., 48., 10.).bg(self.color(0xf9f9f9, 0x303030)).child(self.settings.tr("Search Mode")),
        );
        for (label, on, x, y, radio) in checks {
            sheet = sheet.child(
                area(x, y, if x > 90. { 98. } else { 144. }, 10.).child(self.search_option(label, on, radio, cx)),
            )
        }
        let actions: &[(&str, &str, f32, f32)] = match current {
            "MARK" => &[
                ("mark", "Mark All", 38., 14.),
                ("clear", "Clear all marks", 56., 14.),
                ("copy_marks", "Copy Marked Text", 74., 14.),
            ],
            "REPLACE" => &[
                ("replace", "Replace", 38., 14.),
                ("replace_all", "Replace All", 56., 14.),
                ("replace_open", "Replace All in All\nOpened Documents", 74., 22.),
            ],
            "FINDINPROJECTS" => {
                &[("files", "Find All", 20., 14.), ("replace_files", "Replace in Projects", 38., 14.)]
            }
            "FINDINFILES" => &[("files", "Find All", 20., 14.), ("replace_files", "Replace in Files", 38., 14.)],
            _ => &[
                ("count", "Count", 38., 14.),
                ("current", "Find All in Current\nDocument", 56., 21.),
                ("all", "Find All in All Opened\nDocuments", 81., 21.),
            ],
        };
        if !files {
            sheet = sheet.child(area(298., 20., 18., 14.).child(self.find_button("prev", "↑", cx))).child(
                area(319., 20., 70., 14.).child(self.find_button(
                    "next",
                    if q.backward { "Find Previous" } else { "Find Next" },
                    cx,
                )),
            )
        }
        for &(id, label, y, h) in actions {
            sheet = sheet.child(area(298., y, 91., h).child(self.find_button(id, label, cx)))
        }
        sheet = sheet
            .child(
                area(298., if files { 56. } else { 106. }, 91., 14.)
                    .child(self.find_button("cancel", "Close", cx)),
            )
            .child(
                area(5., 183., 401., 13.).text_color(self.color(0x00689e, 0x85c7f9)).child(self.message.clone()),
            );
        div().id("search-scroll").max_h(px(380.)).w_full().overflow_scroll().child(sheet)
    }
}
