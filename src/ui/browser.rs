use crate::{foundation::platform, state::Pad};
use gpui_kit::{component::tooltip::Tooltip, prelude::FluentBuilder, *};

impl Pad {
    fn folder_row(&self, i: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let browser = &self.workspace.browser;
        let row = &browser.rows[i];
        let title = platform::display(&row.path);
        let name = row.path.file_name().map_or_else(|| title.clone(), |n| n.to_string_lossy().into_owned());
        let icon = match (row.directory, row.depth, row.open) {
            _ if row.missing => "project_file_invalid",
            (false, _, _) => "project_file",
            (_, 0, true) => "fb_root_open",
            (_, 0, false) => "fb_root_close",
            (_, _, true) => "project_folder_open",
            _ => "project_folder_close",
        };
        let theme = if self.dark { "dark" } else { "light" };
        let hover = self.hover();
        let active = browser.selected.as_ref() == Some(&row.path);
        let arrow = if !row.directory {
            ""
        } else if row.open {
            "▾"
        } else {
            "▸"
        };
        div()
            .id(("folder-item", i))
            .h(px(22.))
            .w_full()
            .flex()
            .items_center()
            .pl(px(row.depth as f32 * 15.))
            .when(active, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .when(!active, |d| d.hover(move |s| s.bg(hover)))
            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
            .child(div().id(("folder-arrow", i)).w(px(16.)).text_center().child(arrow).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    pad.browser_select(i, w, cx);
                    if !arrow.is_empty() && e.click_count == 1 {
                        pad.dispatch("BROWSER_OPEN", w, cx);
                    }
                }),
            ))
            .child(div().w(px(22.)).child(img(SharedString::from(format!("{theme}/{icon}.ico"))).size(px(16.))))
            .child(div().flex_1().truncate().child(name))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    pad.browser_select(i, w, cx);
                    if e.click_count == 2 {
                        pad.dispatch("BROWSER_OPEN", w, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    pad.browser_select(i, w, cx);
                    pad.browser_menu(false, e.position, w, cx);
                }),
            )
    }

    pub(super) fn folder_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut bar = div().flex().items_center().bg(self.bg()).h(px(26.)).px(px(3.));
        for (id, label, symbol) in [
            ("BROWSER_ADD", "Add", "＋"),
            ("BROWSER_UNFOLD", "Unfold all", "⊞"),
            ("BROWSER_FOLD", "Fold all", "⊟"),
            ("BROWSER_LOCATE", "Locate current file", "◎"),
        ] {
            let hover = self.hover();
            let text = self.settings.tr(label).to_owned();
            bar = bar.child(
                div()
                    .id(id)
                    .w(px(26.))
                    .text_center()
                    .hover(move |s| s.bg(hover))
                    .child(symbol)
                    .tooltip(move |w, cx| Tooltip::new(text.clone()).build(w, cx))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.dispatch(id, w, cx))),
            );
        }
        let list = uniform_list(
            "folder-items",
            self.workspace.browser.rows.len(),
            cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|i| pad.folder_row(i, cx).into_any_element()).collect()
            }),
        )
        .track_scroll(&self.workspace.browser.scroll)
        .flex_1();
        div()
            .id("folders")
            .flex()
            .flex_col()
            .flex_1()
            .track_focus(&self.projects.focus)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|pad, e: &MouseDownEvent, w, cx| pad.browser_menu(true, e.position, w, cx)),
            )
            .on_drop(cx.listener(|pad, paths: &ExternalPaths, w, cx| {
                cx.stop_propagation();
                let paths = paths.paths().to_vec();
                pad.work(
                    w,
                    cx,
                    move || Ok(paths.into_iter().filter(|p| p.is_dir()).collect::<Vec<_>>()),
                    |pad, folders, w, cx| {
                        if pad.workspace.panel == "VIEW_FILEBROWSER" {
                            for path in folders {
                                pad.folder(path, w, cx);
                            }
                        }
                    },
                )
            }))
            .child(bar)
            .child(list)
    }
}
