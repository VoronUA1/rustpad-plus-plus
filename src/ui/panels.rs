use crate::{foundation::catalog, state::Pad};
use gpui_kit::*;

impl Pad {
    pub(super) fn panel_header(&self, label: String, results: bool, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .on_click(cx.listener(move |pad, _, w, cx| {
                        if results {
                            pad.hide_results(w, cx)
                        } else {
                            pad.workspace.browser.stop();
                            pad.workspace.panel.clear();
                            pad.focus(w, cx)
                        }
                        cx.notify()
                    })),
            )
    }

    pub fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.workspace.panel.as_str();
        let label = catalog::command(panel).map_or(panel, |m| &m.label).to_owned();
        let label = self.settings.tr(&label).to_owned();
        let hover = self.hover();
        let mut list = div().id("panel-list").overflow_y_scroll().flex_1().p(px(4.));
        let row = |i: usize| div().id(("row", i)).w_full().h(px(21.)).truncate().hover(move |s| s.bg(hover));
        match panel {
            _ if self.project_index().is_some() => {}
            "VIEW_FILEBROWSER" => {}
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
            _ => {}
        }
        div()
            .w(px(222.))
            .h_full()
            .flex()
            .flex_col()
            .bg(self.paper())
            .child(self.panel_header(label, false, cx))
            .child(if let Some(i) = self.project_index() {
                self.project_panel(i, cx).into_any_element()
            } else if panel == "VIEW_DOCLIST" {
                self.document_list(cx).into_any_element()
            } else if panel == "VIEW_FILEBROWSER" {
                self.folder_panel(cx).into_any_element()
            } else {
                list.into_any_element()
            })
    }
}
