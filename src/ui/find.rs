use super::*;
use gpui_kit::component::input::Input;

fn area(x: f32, y: f32, w: f32, h: f32) -> Div {
    div().absolute().left(px(x * 1.8)).top(px(y * 1.9)).w(px(w * 1.8)).h(px(h * 1.9))
}
impl Pad {
    fn search_option(
        &self,
        label: &'static str,
        checked: bool,
        radio: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let enabled = match label {
            "In selection" => !self.query.scope.is_empty(),
            ". matches newline" => self.query.regex,
            _ => true,
        };
        div()
            .id(label)
            .size_full()
            .flex()
            .gap(px(4.))
            .items_center()
            .when(!enabled, |d| d.opacity(0.45))
            .child(
                div()
                    .size(px(15.))
                    .rounded(px(if radio { 8. } else { 3. }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .border_color(self.edge())
                    .bg(self.paper())
                    .when(checked, |d| {
                        d.bg(rgb(0x0067c0))
                            .text_color(white())
                            .when(radio, |d| d.child(div().size(px(7.)).rounded_full().bg(white())))
                            .when(!radio, |d| d.child("✓"))
                    }),
            )
            .child(self.settings.tr(label))
            .when(enabled, |d| {
                d.on_click(cx.listener(move |pad, _, _, cx| {
                    let q = &mut pad.query;
                    match label {
                        "Match case" => q.case = !q.case,
                        "Match whole word only" => q.word = !q.word,
                        "Wrap around" => q.wrap = !q.wrap,
                        "Backward direction" => q.backward = !q.backward,
                        "In selection" => q.in_selection = !q.in_selection,
                        "Bookmark line" => q.bookmark = !q.bookmark,
                        "Purge for each search" => q.purge = !q.purge,
                        "In all sub-folders" => q.recursive = !q.recursive,
                        "In hidden folders" => q.hidden = !q.hidden,
                        ". matches newline" => q.dot_newline = !q.dot_newline,
                        _ => {
                            q.regex = label == "Regular expression";
                            q.extended = label.starts_with("Extended")
                        }
                    }
                    cx.notify()
                }))
            })
    }

    fn find_button(&self, id: &'static str, label: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.hover();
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
            .hover(move |s| s.bg(hover).border_color(rgb(0x0078d7)))
            .child(self.settings.tr(label))
            .on_click(cx.listener(move |pad, _, w, cx| pad.answer(id, w, cx)))
    }
    pub(super) fn find_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sheet = div().relative().w(px(740.)).h(px(374.)).bg(self.color(0xf9f9f9, 0x303030));
        let mut tabs = area(3., 1., 403., 15.).flex().items_end().border_b_1().border_color(self.edge());
        for (id, label) in
            [("FIND", "Find"), ("REPLACE", "Replace"), ("FINDINFILES", "Find in Files"), ("MARK", "Mark")]
        {
            tabs = tabs.child(
                div()
                    .id(id)
                    .px(px(14.))
                    .py(px(4.))
                    .border_1()
                    .border_color(self.edge())
                    .bg(if self.dialog == id { self.paper() } else { self.bg() })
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
            if i > 0 && !files && !(replace && i == 1) {
                continue;
            }
            sheet = sheet.child(area(4., y + 2., 63., 12.).text_right().child(self.settings.tr(label))).child(
                area(71., y, if i == 2 { 176. } else { 215. }, 14.)
                    .bg(self.paper())
                    .child(Input::new(&self.fields[i]).xsmall().rounded(px(2.)).size_full()),
            )
        }
        if replace || files {
            sheet = sheet.child(area(269., 32., 17., 8.).child(self.find_button("swap", "⇅", cx)))
        }
        if files {
            sheet = sheet
                .child(area(250., 74., 16., 14.).child(self.find_button("directory", "…", cx)))
                .child(area(270., 74., 16., 14.).child(self.find_button("parent", "«", cx)))
        }
        let mut checks = vec![
            ("Match whole word only", q.word, 12., 90., false),
            ("Match case", q.case, 12., 102., false),
            ("Normal", !q.regex && !q.extended, 12., 143., true),
            ("Extended (\\n, \\r, \\t, \\0, \\x...)", q.extended, 12., 155., true),
            ("Regular expression", q.regex, 12., 167., true),
            (". matches newline", q.dot_newline, 97., 167., false),
        ];
        if files {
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
        let actions: &[(&str, &str, f32, f32)] = match self.dialog.as_str() {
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
            "FINDINFILES" => &[("files", "Find All", 20., 14.)],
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
