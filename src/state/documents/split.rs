use super::*;
impl Pad {
    pub fn clone_view(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.second = None;
        if self.workspace.mirror.take().is_some() {
            return;
        }
        let doc = self.doc();
        let id = doc.id;
        let s = &self.settings;
        let value = doc.input.read(cx).value();
        let mirror = cx.new(|cx| {
            EditorState::new(w, cx)
                .language(catalog::syntax(&doc.language))
                .auto_close(false)
                .scroll_beyond_last_line(s.enabled("CHECK_SCROLLBEYONDLASTLINE").then_some(20))
                .line_number(s.numbers)
                .folding(true)
                .indent_guides(s.indent)
                .soft_wrap(s.wrap)
                .show_whitespaces(self.workspace.symbols)
                .tab_size(TabSize { tab_size: s.tabs, hard_tabs: s.hard_tabs })
                .searchable(false)
                .default_value(value)
        });
        cx.subscribe_in(&mirror, w, move |pad, source, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::Change) {
                pad.mirror_change(id, source, w, cx)
            }
            if matches!(event, InputEvent::Focus)
                && let Some(idx) = pad.docs.iter().position(|d| d.id == id)
            {
                pad.active = idx;
                pad.remember_tab()
            }
            cx.notify()
        })
        .detach();
        cx.observe(&mirror, |pad, source, cx| {
            pad.sync_scroll(&source, cx);
            cx.notify()
        })
        .detach();
        self.workspace.mirror = Some((id, mirror));
    }

    pub fn mirror_change(
        &mut self,
        id: usize,
        source: &Entity<EditorState>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((doc, mirror)) = &self.workspace.mirror else { return };
        if *doc != id {
            return;
        }
        let Some(document) = self.docs.iter_mut().find(|d| d.id == id) else { return };
        let target = if source == mirror { &document.input } else { mirror };
        let value = source.read(cx).value();
        if value != target.read(cx).value() {
            self.recovery.changed = true;
            document.dirty = document.saved != value;
            target.update(cx, |input, cx| {
                let pos = input.cursor().min(value.len());
                let at = value.floor_char_boundary(pos);
                let offset = input.scroll_offset();
                input.set_value(value, w, cx);
                input.set_selected_range(at..at, cx);
                input.set_scroll_offset(offset, cx)
            })
        }
    }
    pub fn sync_scroll(&mut self, source: &Entity<EditorState>, cx: &mut Context<Self>) {
        let ws = &self.workspace;
        if !(ws.sync_h || ws.sync_v) {
            return;
        }
        let Some(other) = ws
            .mirror
            .as_ref()
            .map(|(_, e)| e.clone())
            .or_else(|| self.docs.iter().find(|d| Some(d.id) == ws.second).map(|d| d.input.clone()))
        else {
            return;
        };
        let first = self.input();
        if source != &first && source != &other {
            return;
        }
        let offset = source.read(cx).scroll_offset();
        if ws.last_scroll == offset {
            return;
        }
        let target = if source == &first { other } else { first };
        let mut point = target.read(cx).scroll_offset();
        if ws.sync_h {
            point.x = offset.x
        }
        if ws.sync_v {
            point.y = offset.y
        }
        self.workspace.last_scroll = offset;
        if point != target.read(cx).scroll_offset() {
            target.update(cx, |input, cx| input.set_scroll_offset(point, cx))
        }
    }
}
