use super::*;
use crate::editor::search::Cancellation;
use gpui_kit::component::input::TextDecoration;
use std::ops::Range;

#[derive(PartialEq)]
struct Request {
    doc: usize,
    revision: u64,
    case: bool,
    term: SharedString,
}

pub struct Incremental {
    pub field: Entity<InputState>,
    pub visible: bool,
    pub status: String,
    pub missing: bool,
    request: Option<Request>,
    stop: Cancellation,
    matches: Vec<Range<usize>>,
    pending: bool,
    advance: i8,
}

impl Incremental {
    pub fn new(w: &mut Window, cx: &mut Context<Pad>) -> Self {
        let field = cx.new(|cx| InputState::new(w, cx));
        cx.observe(&field, |pad, _, cx| {
            if pad.incremental.visible {
                cx.notify()
            }
        })
        .detach();
        Self {
            field,
            visible: false,
            status: String::new(),
            missing: false,
            request: None,
            stop: Cancellation::default(),
            matches: vec![],
            pending: false,
            advance: 0,
        }
    }
}

impl Pad {
    fn incremental_request(&self, cx: &App) -> Request {
        Request {
            doc: self.doc().row_key(self.workspace.right_active),
            revision: self.smart.revision,
            case: self.settings.enabled("INC_MATCH_CASE"),
            term: self.incremental.field.read(cx).value(),
        }
    }

    fn clear_incremental(&mut self, cx: &mut Context<Self>) {
        let bar = &mut self.incremental;
        if let Some(previous) = bar.request.take()
            && let Some(doc) = self.docs.iter().find(|d| d.row_side(previous.doc).is_some())
        {
            doc.incremental.clear(cx);
            if let Some(mirror) = &doc.mirror {
                mirror.incremental.clear(cx);
            }
        }
        bar.stop.cancel();
        bar.stop = Cancellation::default();
        bar.status.clear();
        bar.matches = Vec::new();
        bar.missing = false;
        bar.advance = 0;
        bar.pending = false;
    }

    pub(super) fn update_incremental(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.incremental.visible || self.docs.is_empty() {
            return;
        }
        let request = self.incremental_request(cx);
        if self.incremental.request.as_ref() == Some(&request) {
            return;
        }
        self.clear_incremental(cx);
        let query = Query { find: request.term.to_string(), case: request.case, ..Default::default() };
        self.incremental.request = Some(request);
        if query.find.is_empty() {
            return;
        }
        let stop = self.incremental.stop.clone();
        let worker = stop.clone();
        let text = self.input().read(cx).text().clone();
        self.incremental.pending = true;
        self.work(
            w,
            cx,
            move || {
                if worker.cancelled() {
                    return Ok(Ok(vec![]));
                }
                let ranges = query.literal().map(|re| {
                    re.find_iter(&text.to_string())
                        .take_while(|_| !worker.cancelled())
                        .map(|m| m.range())
                        .collect::<Vec<_>>()
                });
                Ok(ranges)
            },
            move |pad, result, w, cx| {
                if stop.cancelled() || pad.incremental.request.as_ref() != Some(&pad.incremental_request(cx)) {
                    return;
                }
                pad.incremental.pending = false;
                match result {
                    Ok(found) => {
                        pad.incremental.matches = found;
                        pad.paint_incremental(cx);
                        let focused = pad.incremental.field.read(cx).focus_handle(cx).is_focused(w);
                        pad.step_incremental(pad.incremental.advance, focused, cx);
                    }
                    Err(error) => pad.incremental.status = error.to_string(),
                }
            },
        )
    }

    fn paint_incremental(&self, cx: &mut Context<Self>) {
        let marks = &self.doc().incremental;
        if !self.settings.enabled("INC_HIGHLIGHT") {
            marks.clear(cx);
            if let Some(mirror) = &self.doc().mirror {
                mirror.incremental.clear(cx);
            }
            return;
        }
        let style = HighlightStyle {
            background_color: Some(rgb(self.settings.color("incremental").unwrap_or(0xff8000)).into()),
            color: Some(rgb(0x111111).into()),
            ..Default::default()
        };
        let decorations: Vec<_> =
            self.incremental.matches.iter().map(|r| TextDecoration::new(r.clone(), style)).collect();
        if let Some(mirror) = &self.doc().mirror {
            mirror.incremental.set(decorations.clone(), cx)
        }
        marks.set(decorations, cx);
    }

    fn step_incremental(&mut self, direction: i8, navigate: bool, cx: &mut Context<Self>) {
        let selection = self.input().read(cx).selected_range();
        let bar = &mut self.incremental;
        bar.advance = direction;
        if bar.pending || bar.request.as_ref().is_none_or(|r| r.term.is_empty()) {
            return;
        }
        let matches = &bar.matches;
        bar.missing = matches.is_empty();
        if bar.missing {
            bar.status = self.settings.tr("Phrase not found").into();
            return;
        }
        let mut status = Vec::new();
        let index = if direction < 0 {
            let end = matches.partition_point(|r| r.end <= selection.start);
            if end == 0 {
                status.push(self.settings.tr("Reached top of page, continued from bottom").to_owned());
                matches.len() - 1
            } else {
                end - 1
            }
        } else {
            let pos = if direction == 0 { selection.start } else { selection.end };
            let index = matches.partition_point(|r| r.start < pos);
            if index == matches.len() {
                status.push(self.settings.tr("Reached end of page, continued from top").to_owned());
                0
            } else {
                index
            }
        };
        if self.settings.enabled("INC_COUNT") {
            status.insert(0, format!("{}/{}", index + 1, matches.len()));
        }
        bar.status = status.join(" - ");
        let range = matches[index].clone();
        if navigate {
            self.highlight(range, cx);
        }
    }

    pub fn incremental_action(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let field = self.incremental.field.clone();
        match id {
            "INC_CLOSE" => {
                self.incremental.visible = false;
                self.clear_incremental(cx);
                self.focus(w, cx);
            }
            "INC_SHOW" => {
                let selected = self.input().read(cx).selected_value();
                self.incremental.visible = true;
                field.update(cx, |input, cx| {
                    if !selected.is_empty() && !selected.contains(['\r', '\n']) {
                        input.set_value(selected, w, cx);
                    }
                    input.focus(w, cx);
                    input.select_all(w, cx)
                });
                self.update_incremental(w, cx);
            }
            "INC_NEXT" | "INC_PREV" => {
                self.update_incremental(w, cx);
                self.step_incremental(if id == "INC_NEXT" { 1 } else { -1 }, true, cx);
            }
            "INC_MATCH_CASE" | "INC_HIGHLIGHT" | "INC_COUNT" | "INC_TOP" => {
                let on = !self.settings.enabled(id);
                self.settings.options.insert(id.into(), on);
                self.recovery.changed = true;
                if id == "INC_HIGHLIGHT" {
                    self.paint_incremental(cx);
                }
                if id == "INC_COUNT" {
                    self.step_incremental(0, false, cx);
                }
                field.update(cx, |i, cx| i.focus(w, cx));
            }
            _ => {}
        }
        cx.notify();
    }

    pub fn incremental_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.incremental.visible || !self.incremental.field.read(cx).focus_handle(cx).is_focused(w) {
            return false;
        }
        let id = match k.key.as_str() {
            "escape" => "INC_CLOSE",
            "enter" if k.modifiers.shift => "INC_PREV",
            "enter" => "INC_NEXT",
            "c" if k.modifiers.alt => "INC_MATCH_CASE",
            "h" if k.modifiers.alt => "INC_HIGHLIGHT",
            _ => match self.key_command(k) {
                Some("SEARCH_FINDINCREMENT" | "SEARCH_FINDNEXT") => "INC_NEXT",
                Some("SEARCH_FINDPREV") => "INC_PREV",
                Some("SEARCH_FIND" | "SEARCH_REPLACE" | "SEARCH_FINDINFILES") => return false,
                _ => return true,
            },
        };
        self.incremental_action(id, w, cx);
        cx.stop_propagation();
        w.prevent_default();
        true
    }
}
