use super::*;
use gpui_kit::component::tooltip::Tooltip;

#[derive(Clone)]
struct DragEntry {
    panel: usize,
    route: Vec<usize>,
    label: String,
    rows: std::sync::Weak<Vec<Vec<usize>>>,
}

impl Render for DragEntry {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().px(px(6.)).bg(rgb(0xcce8ff)).text_color(rgb(0x111111)).child(self.label.clone())
    }
}

impl Pad {
    fn project_row(&self, index: usize, row: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let tree = &self.projects.trees[index];
        let route = &tree.rows[row];
        let node = tree.root.get(route).unwrap_or(&tree.root);
        let active = route == &tree.selection;
        let label = if route.is_empty() {
            let name = tree
                .path
                .as_deref()
                .and_then(|path| path.file_name())
                .map_or_else(|| self.settings.tr("Workspace").to_owned(), |v| v.to_string_lossy().into_owned());
            format!("{}{name}", if tree.dirty { "*" } else { "" })
        } else {
            node.name.clone()
        };
        let title = if route.is_empty() { tree.path.as_deref() } else { node.file.as_deref() }
            .map(crate::foundation::platform::display);
        let symbol = if node.children.is_empty() {
            ""
        } else if node.expanded {
            "▾"
        } else {
            "▸"
        };
        let icon = if route.is_empty() {
            if tree.dirty { "work_space_dirty" } else { "work_space" }
        } else if route.len() == 1 {
            "root"
        } else if node.file.is_some() {
            if node.missing { "file_invalid" } else { "file" }
        } else if node.expanded {
            "folder_open"
        } else {
            "folder_close"
        };
        let theme = if self.dark { "dark" } else { "light" };
        let image = img(SharedString::from(format!("{theme}/project_{icon}.ico"))).size(px(16.));
        let hover = self.hover();
        let drag = DragEntry {
            panel: index,
            route: route.clone(),
            label: label.clone(),
            rows: std::sync::Arc::downgrade(&tree.rows),
        };
        let container = node.file.is_none() && !route.is_empty();
        div()
            .id(("project-row", row))
            .when_some(title, |d, title| d.tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx)))
            .when(route.len() > 1, |d| d.on_drag(drag, |entry, _, _, cx| cx.new(|_| entry.clone())))
            .when(container, |d| {
                d.drag_over::<DragEntry>(move |s, _, _, _| s.bg(hover))
                    .on_drop(cx.listener(move |pad, entry: &DragEntry, w, cx| {
                        cx.stop_propagation();
                        if pad.waiting || entry.panel != index || pad.project_index() != Some(index) {
                            return;
                        }
                        let tree = &mut pad.projects.trees[index];
                        if !entry.rows.ptr_eq(&std::sync::Arc::downgrade(&tree.rows)) {
                            return;
                        }
                        let dest = tree.rows[row].clone();
                        tree.transfer(&entry.route, &dest);
                        let selected = tree.row();
                        pad.project_select(selected, w, cx);
                    }))
                    .on_drop(cx.listener(move |pad, files: &ExternalPaths, w, cx| {
                        cx.stop_propagation();
                        if pad.waiting || pad.project_index() != Some(index) {
                            return;
                        }
                        pad.project_select(row, w, cx);
                        pad.add_project_files(index, Some(files.paths().to_vec()), false, w, cx);
                    }))
            })
            .h(px(22.))
            .w_full()
            .flex()
            .items_center()
            .pl(px(route.len() as f32 * 15.))
            .when(active, |d| d.bg(self.color(0xcce8ff, 0x264f78)))
            .when(!active, |d| d.hover(move |s| s.bg(hover)))
            .child(div().id(("project-expand", row)).w(px(16.)).text_center().child(symbol).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    pad.project_select(row, w, cx);
                    if e.click_count == 1 && !symbol.is_empty() {
                        pad.dispatch("PROJECT_ACTIVATE", w, cx);
                    }
                }),
            ))
            .child(div().w(px(22.)).child(image))
            .child(div().flex_1().truncate().child(label))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    pad.project_select(row, w, cx);
                    if e.click_count == 2 {
                        pad.dispatch("PROJECT_ACTIVATE", w, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    pad.project_select(row, w, cx);
                    pad.project_menu(false, e.position, w, cx);
                }),
            )
    }

    pub(super) fn project_panel(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let mut bar = div().flex().items_center().h(px(24.)).bg(self.bg());
        let hover = self.hover();
        for (label, workspace) in [("Workspace", true), ("Edit", false)] {
            bar = bar.child(
                div()
                    .id(label)
                    .px(px(7.))
                    .hover(move |s| s.bg(hover))
                    .child(self.settings.tr(label))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                            pad.project_menu(workspace, e.position, w, cx)
                        }),
                    ),
            );
        }
        let list = uniform_list(
            ("project-items", index),
            self.projects.trees[index].rows.len(),
            cx.processor(move |pad, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|row| pad.project_row(index, row, cx).into_any_element()).collect()
            }),
        )
        .track_scroll(&self.projects.scroll[index])
        .flex_1();
        div()
            .track_focus(&self.projects.focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .text_size(px(13.))
            .child(bar)
            .child(list)
    }
}
