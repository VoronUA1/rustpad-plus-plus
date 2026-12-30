mod peek;
use super::*;
use crate::foundation::catalog;
use gpui_kit::component::input::{DisplayPoint, RopeExt, TabSize};
use std::{cell::Cell, rc::Rc};

pub const MAP: &str = "VIEW_DOC_MAP";
pub const FUNCTIONS: &str = "VIEW_FUNC_LIST";
pub const STEP: f32 = 5.;

#[derive(Default)]
pub struct Dock {
    pub tabs: Vec<&'static str>,
    pub active: &'static str,
    pub map: Map,
    pub snapshot: Option<peek::Snapshot>,
}

impl Dock {
    pub fn open(&mut self, id: &str) {
        let id = match id {
            MAP => MAP,
            FUNCTIONS => FUNCTIONS,
            _ => return,
        };
        if !self.tabs.contains(&id) {
            self.tabs.push(id);
        }
        self.active = id;
        if id != MAP {
            self.map = Map::default();
        }
    }

    pub fn close(&mut self) {
        self.tabs.retain(|id| *id != self.active);
        self.active = self.tabs.last().copied().unwrap_or_default();
        self.map = Map::default();
    }
}

#[derive(Default)]
pub struct Map {
    pub bounds: Rc<Cell<Bounds<Pixels>>>,
    pub field: Option<Entity<EditorState>>,
    pub focus: Option<FocusHandle>,
    pub peek: Option<usize>,
    pub source: Option<Entity<EditorState>>,
    pub first: usize,
    pub top: f32,
    pub height: f32,
    pub line: f64,
    pub page: f64,
    pub maximum: f64,
    language: String,
    tabs: usize,
}

fn preview(editor: &EditorState, first: usize, count: usize, columns: usize) -> String {
    let map = editor.display_map();
    let text = editor.text();
    let mapped = map.text().len() == text.len() && map.display_row_count() > 0;
    let end = if mapped { map.display_row_count() } else { text.lines_len() };
    let mut result = String::new();
    for row in first..end.min(first + count) {
        if row != first {
            result.push('\n');
        }
        let point = if mapped {
            map.display_pos_to_buffer_pos(DisplayPoint::new(row, 0))
        } else {
            gpui_kit::component::input::BufferPoint::new(row, 0)
        };
        let line = text.slice_line(point.line);
        let mut last = line.len();
        if mapped && row + 1 < end {
            let next = map.display_pos_to_buffer_pos(DisplayPoint::new(row + 1, 0));
            if next.line == point.line {
                last = next.col.min(last);
            }
        }
        if point.col <= last && line.is_char_boundary(point.col) && line.is_char_boundary(last) {
            result.extend(line.slice(point.col..last).chars().take(columns));
        }
    }
    result
}

impl Pad {
    pub fn dock_panel(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let dock = &mut self.workspace.dock;
        if id == dock.active {
            dock.close();
            self.focus(w, cx);
        } else {
            dock.open(id);
            if id == FUNCTIONS { self.outline.tree.focus(w, cx) } else { self.focus(w, cx) }
        }
        cx.notify();
    }

    pub fn map_peek(&mut self, id: usize, hover: bool, cx: &mut Context<Self>) {
        let active = self.doc().id;
        let dock = &mut self.workspace.dock;
        if dock.active != MAP {
            return;
        }
        if hover && self.settings.enabled("CHECK_ENABLEDOCPEEKONMAP") {
            dock.map.peek = (id != active && Some(id) != self.workspace.second).then_some(id);
        } else if dock.map.peek == Some(id) {
            dock.map.peek = None;
        }
        cx.notify();
    }

    pub fn update_map(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.dock.active != MAP {
            return;
        }
        let peek = self.workspace.dock.map.peek;
        let doc = self.docs.iter().find(|d| Some(d.id) == peek).unwrap_or_else(|| self.doc());
        let tabs = self.settings.tab_size(&doc.language).tab_size;
        let language = catalog::syntax(&doc.language);
        let input = doc.editor_in(self.workspace.right_active).clone();
        let map = &mut self.workspace.dock.map;
        let editor = input.read(cx);
        let bounds = map.bounds.get();
        let height = f32::from(bounds.size.height).max(1.);
        let width = f32::from(bounds.size.width).max(1.);
        let count = (height / STEP).ceil() as usize;
        let columns = (width / 1.5).ceil() as usize;
        map.line = f64::from(f32::from(editor.line_height().unwrap_or(px(18.))).max(1.));
        let viewport = f64::from(f32::from(editor.input_bounds().size.height).max(height));
        map.page = (viewport / map.line).floor().max(1.);
        map.maximum = (editor.content_height_f64() - viewport).max(0.);
        let scroll = (-editor.scroll_y_f64()).clamp(0., map.maximum);
        let start = scroll / map.line;
        let visible = viewport / map.line;
        let rows = editor.display_map().display_row_count();
        if map.source.as_ref() != Some(&input) {
            map.first = 0;
        }
        let last = (start + visible).ceil() as usize;
        map.first = map.first.max(last.saturating_sub(count)).min(start as usize).min(rows.saturating_sub(count));
        map.top = ((start - map.first as f64) as f32 * STEP).max(0.);
        map.height = (visible as f32 * STEP).min(height);
        let text = preview(editor, map.first, count, columns);
        map.source = Some(input);
        map.focus.get_or_insert_with(|| cx.focus_handle());
        if map.field.is_none() || map.language != language || map.tabs != tabs {
            map.language = language.clone();
            map.tabs = tabs;
            map.field = Some(peek::miniature(text, language, tabs, w, cx));
        } else if let Some(field) = &map.field
            && field.read(cx).value().as_str() != text
        {
            field.update(cx, |state, cx| state.set_value(text, w, cx));
        }
    }

    pub fn map_scroll(&mut self, delta: f64, cx: &mut Context<Self>) {
        let map = &self.workspace.dock.map;
        if self.workspace.dock.active != MAP || map.peek.is_some() {
            return;
        }
        if let Some(source) = &map.source {
            source.update(cx, |input, cx| input.scroll_by_y_f64(-delta.clamp(-map.maximum, map.maximum), cx));
            cx.notify();
        }
    }

    pub fn map_point(&mut self, y: Pixels, w: &mut Window, cx: &mut Context<Self>) {
        let map = &self.workspace.dock.map;
        if let Some(focus) = &map.focus {
            focus.focus(w, cx);
        }
        let distance = f32::from(y - map.bounds.get().origin.y) - map.top - map.height / 2.;
        self.map_scroll(f64::from((distance / STEP).trunc()) * map.line, cx);
    }

    pub fn map_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let map = &self.workspace.dock.map;
        if !map.focus.as_ref().is_some_and(|focus| focus.is_focused(w)) {
            return false;
        }
        let rows = match key {
            "escape" => {
                self.focus(w, cx);
                return true;
            }
            "up" => -1.,
            "down" => 1.,
            "pageup" => -map.page,
            "pagedown" => map.page,
            _ => return false,
        };
        self.map_scroll(rows * map.line, cx);
        true
    }
}
