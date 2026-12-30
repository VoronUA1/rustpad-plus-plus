use super::*;
impl Pad {
    pub(super) fn search_option(
        &self,
        label: &'static str,
        checked: bool,
        radio: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let query = if self.dialog == "refine" { &self.workspace.result_tabs.query } else { &self.query };
        let enabled = match label {
            "In selection" => !query.scope.is_empty(),
            "Match whole word only" => !query.regex,
            "Backward direction" => !query.regex || self.regex_backward(),
            ". matches newline" => query.regex,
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
                    if let Some(index) = ["Project Panel 1", "Project Panel 2", "Project Panel 3"]
                        .iter()
                        .position(|name| *name == label)
                    {
                        pad.projects.search[index] = !pad.projects.search[index];
                        pad.folder_job.cancel();
                        pad.search_generation += 1;
                        pad.message.clear();
                        cx.notify();
                        return;
                    }
                    let allow_backward = pad.regex_backward();
                    let q =
                        if pad.dialog == "refine" { &mut pad.workspace.result_tabs.query } else { &mut pad.query };
                    match label {
                        "Search only in found lines" => {
                            pad.workspace.result_tabs.entire_files = !pad.workspace.result_tabs.entire_files
                        }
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
                            if q.regex {
                                q.word = false;
                                q.backward &= allow_backward;
                            }
                            q.extended = label.starts_with("Extended")
                        }
                    }
                    cx.notify()
                }))
            })
    }
}
