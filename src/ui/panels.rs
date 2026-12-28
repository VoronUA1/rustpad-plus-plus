use crate::{editor::tools, foundation::catalog, state::Pad};
use gpui_kit::*;

impl Pad {
    fn panel_header(&self, label: String, results: bool, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .bg(self.bg())
            .h(px(24.))
            .px(px(6.))
            .child(label)
            .child(
                div()
                    .id(if results { "hide-results" } else { "hide-panel" })
                    .px(px(6.))
                    .hover(|s| s.bg(rgb(0xeb7165)))
                    .child("×")
                    .on_click(cx.listener(move |pad, _, _, cx| {
                        if results {
                            pad.workspace.results_visible = false
                        } else {
                            pad.workspace.panel.clear()
                        }
                        cx.notify()
                    })),
            )
    }

    pub fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.workspace.panel.as_str();
        let label = catalog::command(panel).map_or(panel, |m| &m.label).to_owned();
        let hover = self.hover();
        let mut list = div().id("panel-list").overflow_y_scroll().flex_1().p(px(4.));
        let row = |i: usize| div().id(("row", i)).w_full().h(px(21.)).truncate().hover(move |s| s.bg(hover));
        match panel {
            "VIEW_FILEBROWSER" | "VIEW_PROJECT_PANEL_1" | "VIEW_PROJECT_PANEL_2" | "VIEW_PROJECT_PANEL_3" => {
                list =
                    list.child(
                        div().id("pick-root").hover(move |s| s.bg(hover)).child("＋  Add Folder...").on_click(
                            cx.listener(|pad, _, w, cx| pad.dispatch("FILE_OPENFOLDERASWORKSPACE", w, cx)),
                        ),
                    );
                for (i, (path, folder)) in self.workspace.entries.iter().enumerate() {
                    let label = if Some(path.as_path()) == self.workspace.folder.as_ref().and_then(|d| d.parent())
                    {
                        "..".into()
                    } else {
                        path.file_name().unwrap_or_default().to_string_lossy().into_owned()
                    };
                    let path = path.clone();
                    let folder = *folder;
                    list =
                        list.child(row(i).child(format!("{} {label}", if folder { "▸" } else { "   " })).on_click(
                            cx.listener(move |pad, _, w, cx| {
                                if folder {
                                    pad.folder(path.clone(), w, cx)
                                } else {
                                    pad.open_paths(vec![path.clone()], w, cx)
                                }
                            }),
                        ))
                }
            }
            "VIEW_FUNC_LIST" | "VIEW_DOC_MAP" => {
                let text = self.input().read(cx).value();
                let map = panel == "VIEW_DOC_MAP";
                let rows = if map {
                    text.lines().take(4000).enumerate().map(|(i, l)| (i, l.chars().take(110).collect())).collect()
                } else {
                    tools::functions(&text)
                };
                for (i, line) in rows {
                    list = list.child(
                        row(i)
                            .text_size(px(if map { 4. } else { 13. }))
                            .h(px(if map { 5. } else { 21. }))
                            .child(line)
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                pad.goto(i, cx);
                                pad.focus(w, cx)
                            })),
                    )
                }
            }
            "EDIT_CHAR_PANEL" | "EDIT_CLIPBOARDHISTORY_PANEL" => {
                let chars = panel == "EDIT_CHAR_PANEL";
                let values = if chars {
                    (32..256).filter_map(char::from_u32).map(|c| c.to_string()).collect()
                } else {
                    self.workspace.clipboard.clone()
                };
                for (i, value) in values.into_iter().enumerate() {
                    list = list.child(
                        row(i)
                            .child(if chars {
                                format!("{}     {:02X}     {value}", i + 32, i + 32)
                            } else {
                                value.clone()
                            })
                            .on_click(cx.listener(move |pad, _, w, cx| {
                                let range = pad.input().read(cx).selected_range();
                                pad.replace(range, value.clone(), false, w, cx);
                                pad.focus(w, cx)
                            })),
                    )
                }
            }
            _ => {
                for (i, d) in self.docs.iter().enumerate() {
                    list = list.child(
                        row(i)
                            .child(d.name.clone())
                            .on_click(cx.listener(move |pad, _, w, cx| pad.select(i, w, cx))),
                    )
                }
            }
        }
        div()
            .w(px(if panel == "VIEW_DOC_MAP" { 165. } else { 222. }))
            .h_full()
            .flex()
            .flex_col()
            .bg(self.paper())
            .child(self.panel_header(label, false, cx))
            .child(list)
    }

    pub fn results(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div()
            .id("results")
            .flex_1()
            .overflow_y_scroll()
            .bg(self.paper())
            .font_family(self.settings.font.clone());
        let hover = self.hover();
        for (i, hit) in self.workspace.results.iter().enumerate() {
            list = list.child(
                div()
                    .id(("result", i))
                    .truncate()
                    .hover(move |s| s.bg(hover))
                    .child(format!("  {}  ({})    {}", hit.path.display(), hit.row + 1, hit.preview))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.go_hit(i, w, cx))),
            )
        }
        div()
            .flex()
            .flex_col()
            .h(px(180.))
            .child(self.panel_header(format!("Search results ({} hits)", self.workspace.results.len()), true, cx))
            .child(list)
    }
}
