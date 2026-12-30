use super::*;

impl Pad {
    pub(super) fn navigate_tab(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !self.waiting && self.dialog.is_empty() && self.docs.len() > 1 {
            self.dispatch(if forward { "VIEW_TAB_NEXT" } else { "VIEW_TAB_PREV" }, w, cx)
        }
    }

    pub fn cycle_tabs(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.docs.len() < 2 && self.workspace.second.is_none() {
            return;
        }
        let enabled = self.settings.enabled("CHECK_ENABLEDOCSWITCHER");
        if self.workspace.switching.is_empty() {
            self.menu = Popup::default();
            self.remember_tab();
            let right = self.workspace.right_active;
            let mut ids = Vec::new();
            for side in [right, !right] {
                ids.extend(self.view_tabs(side).into_iter().map(|idx| self.docs[idx].row_key(side)));
            }
            if enabled && self.settings.enabled("CHECK_STYLEMRU") {
                let order: std::collections::HashMap<_, _> =
                    self.workspace.recent_tabs.iter().copied().enumerate().map(|(i, id)| (id, i)).collect();
                ids.sort_by_key(|id| order.get(id).copied().unwrap_or(usize::MAX));
            }
            self.workspace.switch_index =
                ids.iter().position(|&id| id == self.doc().row_key(right)).unwrap_or_default();
            self.workspace.switching = ids;
        }
        let len = self.workspace.switching.len();
        self.workspace.switch_index = (self.workspace.switch_index + if forward { 1 } else { len - 1 }) % len;
        if !enabled {
            return self.finish_switch(true, w, cx);
        }
        cx.notify()
    }

    pub fn finish_switch(&mut self, accept: bool, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.workspace.switching.get(self.workspace.switch_index).copied();
        self.workspace.switching.clear();
        self.workspace.wheel_switch = false;
        if accept
            && let Some(key) = id
            && let Some((idx, right)) = self.docs.iter().enumerate().find_map(|(i, d)| Some((i, d.row_side(key)?)))
        {
            self.select_view(idx, right, w, cx)
        }
        cx.notify()
    }

    pub(super) fn tab_switcher(&self, w: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ws = &self.workspace;
        let count = ((f32::from(w.viewport_size().height) - 40.) / 24.).clamp(1., 24.) as usize;
        let start = ws.switch_index.saturating_sub(count / 2).min(ws.switching.len().saturating_sub(count));
        let mut list = div()
            .bg(self.paper())
            .border_1()
            .border_color(self.edge())
            .shadow_lg()
            .p(px(3.))
            .min_w(px(180.))
            .max_w(relative(0.9));
        for (i, id) in ws.switching.iter().enumerate().skip(start).take(count) {
            let Some(doc) = self.docs.iter().find(|d| d.row_side(*id).is_some()) else { continue };
            let icon = self.tab_icon(doc);
            let hover = self.hover();
            list = list.child(
                div()
                    .id(("switch", i))
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .h(px(24.))
                    .px(px(5.))
                    .hover(move |s| s.bg(hover))
                    .when(doc.color != 0, |d| d.bg(self.tab_color(doc.color)))
                    .when(i == ws.switch_index, |d| d.bg(rgb(0x0078d7)).text_color(white()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, _, w, cx| {
                            cx.stop_propagation();
                            pad.workspace.switch_index = i;
                            pad.finish_switch(true, w, cx)
                        }),
                    )
                    .child(img(icon).size(px(16.)))
                    .child(div().truncate().child(doc.title())),
            );
        }
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|pad, _, w, cx| pad.finish_switch(false, w, cx)))
            .child(list)
    }
}
