use super::*;

pub struct Snapshot {
    pub id: usize,
    pub area: Bounds<Pixels>,
    pub field: Entity<EditorState>,
}

pub(super) fn miniature(
    text: String,
    language: String,
    tabs: usize,
    w: &mut Window,
    cx: &mut Context<Pad>,
) -> Entity<EditorState> {
    cx.new(|cx| {
        EditorState::new(w, cx)
            .language(language)
            .line_number(false)
            .active_line_only_when_focused(true)
            .indent_guides(false)
            .folding(false)
            .soft_wrap(false)
            .searchable(false)
            .tab_size(TabSize { tab_size: tabs, hard_tabs: false })
            .default_value(text)
    })
}

impl Pad {
    pub fn tab_hover(
        &mut self,
        id: usize,
        entered: bool,
        anchor: Bounds<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.map_peek(id, entered, cx);
        let other = entered && self.doc().id != id && self.workspace.second != Some(id);
        if !other || !self.settings.enabled("CHECK_ENABLEDOCPEEKER") {
            if entered || self.workspace.dock.snapshot.as_ref().is_some_and(|s| s.id == id) {
                self.workspace.dock.snapshot = None;
                cx.notify();
            }
            return;
        }
        let Some(doc) = self.docs.iter().find(|d| d.id == id) else { return };
        let editor = doc.input.read(cx);
        let language = catalog::syntax(&doc.language);
        let source = if editor.input_bounds().size.height > px(0.) { editor } else { self.doc().input.read(cx) };
        let line = f32::from(source.line_height().unwrap_or(px(18.))).max(1.);
        let scale = STEP / line;
        let viewport = w.viewport_size();
        let size = size(
            (source.input_bounds().size.width * scale).max(px(120.)).min(viewport.width),
            (source.input_bounds().size.height * scale).max(px(70.)).min(viewport.height),
        );
        let origin = point(
            anchor.left().clamp(px(0.), viewport.width - size.width),
            (anchor.bottom() + px(10.)).clamp(px(0.), viewport.height - size.height),
        );
        let first = (-editor.scroll_y_f64() / f64::from(line)).floor() as usize;
        let rows = (f32::from(size.height) / STEP).ceil() as usize;
        let columns = (f32::from(size.width) / 1.5).ceil() as usize;
        let text = preview(editor, first, rows, columns);
        let field = miniature(text, language, self.settings.tab_size(&doc.language).tab_size, w, cx);
        self.workspace.dock.snapshot = Some(Snapshot { id, area: Bounds::new(origin, size), field });
        cx.notify();
    }

    pub fn clear_stale_previews(&mut self) {
        let hidden = self.workspace.compact
            || self.workspace.distraction
            || self.workspace.hide_tabs
            || self.settings.enabled("CHECK_TAB_HIDE")
            || !self.dialog.is_empty()
            || !self.menu.levels.is_empty();
        let active = self.doc().id;
        let stale = |id| {
            hidden || id == active || self.workspace.second == Some(id) || !self.docs.iter().any(|d| d.id == id)
        };
        let dock = &mut self.workspace.dock;
        if dock.map.peek.is_some_and(stale) || !self.settings.enabled("CHECK_ENABLEDOCPEEKONMAP") {
            dock.map.peek = None;
        }
        if dock.snapshot.as_ref().is_some_and(|s| stale(s.id)) || !self.settings.enabled("CHECK_ENABLEDOCPEEKER") {
            dock.snapshot = None;
        }
    }
}
