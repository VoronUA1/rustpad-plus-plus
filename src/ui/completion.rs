use super::*;

impl Pad {
    pub(super) fn completion_popup(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        if self.signature_visible(w, cx) {
            return self.signature_popup(w, cx);
        }
        let Some(list) = self.workspace.completion.as_ref() else { return div() };
        let Some((caret, line)) = self.input().read(cx).cursor_layout() else { return div() };
        let screen = w.viewport_size();
        let height = px(22. * list.words.len().min(8) as f32 + 4.).min(screen.height);
        let width = px(290.).min(screen.width);
        let x = caret.origin.x.min(screen.width - width).max(px(0.));
        let y = if caret.origin.y + line + height <= screen.height {
            caret.origin.y + line
        } else {
            (caret.origin.y - height).max(px(0.))
        };
        let rows = uniform_list(
            "completion-list",
            list.words.len(),
            cx.processor(|pad, rows: std::ops::Range<usize>, _, cx| {
                rows.map(|index| pad.completion_row(index, cx)).collect()
            }),
        )
        .track_scroll(&list.scroll)
        .size_full();
        div()
            .absolute()
            .occlude()
            .left(x)
            .top(y)
            .w(width)
            .h(height)
            .p(px(1.))
            .border_1()
            .border_color(self.edge())
            .shadow_md()
            .bg(self.paper())
            .child(rows)
    }

    fn signature_popup(&self, w: &Window, cx: &mut Context<Self>) -> Div {
        let Some(sig) = &self.workspace.signature else { return div() };
        let Some((caret, line)) = self.input().read(cx).cursor_layout() else { return div() };
        let style = HighlightStyle {
            color: Some(self.color(0x003aba, 0x8bcfff)),
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        };
        let value = &sig.tips[sig.index];
        let label = StyledText::new(value.clone()).with_highlights(sig.highlight().map(|r| (r, style)));
        let screen = w.viewport_size();
        let n = sig.tips.len();
        let width =
            px((value.chars().count() as f32 * 8.5 + if n > 1 { 115. } else { 16. }).min(760.)).min(screen.width);
        let x = caret.origin.x.min(screen.width - width).max(px(0.));
        let y = if caret.origin.y + line + px(48.) <= screen.height {
            caret.origin.y + line
        } else {
            (caret.origin.y - px(48.)).max(px(0.))
        };
        let button = |glyph: &'static str, cmd: &'static str| {
            div().id(cmd).cursor_pointer().px(px(3.)).child(glyph).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, _, w, cx| {
                    w.prevent_default();
                    cx.stop_propagation();
                    pad.dispatch(cmd, w, cx);
                }),
            )
        };
        div()
            .absolute()
            .occlude()
            .left(x)
            .top(y)
            .max_w(width)
            .p(px(4.))
            .border_1()
            .border_color(self.edge())
            .bg(self.color(0xffffe1, 0x343434))
            .text_color(self.ink())
            .flex()
            .items_center()
            .when(n > 1, |d| {
                d.child(button("▲", "EDIT_FUNCCALLTIP_PREVIOUS"))
                    .child(format!("{}/{}", sig.index + 1, n))
                    .child(button("▼", "EDIT_FUNCCALLTIP_NEXT"))
            })
            .child(div().min_w_0().child(label))
    }

    fn completion_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(list) = self.workspace.completion.as_ref() else { return div().into_any_element() };
        let Some(word) = list.words.get(index) else { return div().into_any_element() };
        let hover = self.hover();
        div()
            .id(("completion", index))
            .w_full()
            .h(px(22.))
            .px(px(5.))
            .flex()
            .items_center()
            .when(index == list.selected, |d| d.bg(rgb(0x0078d7)).text_color(white()))
            .when(index != list.selected, |d| d.hover(move |s| s.bg(hover)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    w.prevent_default();
                    if e.click_count >= 2 {
                        pad.accept_completion(index, w, cx);
                    } else if let Some(list) = &mut pad.workspace.completion {
                        list.selected = index;
                        cx.notify();
                    }
                }),
            )
            .child(div().truncate().child(word.clone()))
            .into_any_element()
    }
}
