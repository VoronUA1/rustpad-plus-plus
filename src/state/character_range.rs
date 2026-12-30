use super::*;
use crate::editor::search::Cancellation;
use gpui_kit::component::input::Rope;
use std::ops::{Range, RangeInclusive};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    NonAscii,
    Ascii,
    Custom,
}

pub struct CharacterRange {
    pub fields: [Entity<InputState>; 2],
    pub focus: FocusHandle,
    pub mode: Mode,
    pub up: bool,
    pub wrap: bool,
    stop: Cancellation,
}

impl CharacterRange {
    pub fn new(w: &mut Window, cx: &mut Context<Pad>) -> Self {
        let fields = ["0", "255"].map(|value| {
            let field = cx.new(|cx| {
                InputState::new(w, cx)
                    .validate(|text, _| text.len() <= 3 && text.bytes().all(|b| b.is_ascii_digit()))
            });
            field.update(cx, |i, cx| i.set_value(value, w, cx));
            field
        });
        Self {
            fields,
            focus: cx.focus_handle(),
            mode: Mode::NonAscii,
            up: false,
            wrap: false,
            stop: Cancellation::default(),
        }
    }

    fn bounds(&self, cx: &App) -> Option<RangeInclusive<u8>> {
        match self.mode {
            Mode::NonAscii => Some(128..=255),
            Mode::Ascii => Some(0..=127),
            Mode::Custom => {
                let read = |i: usize| self.fields[i].read(cx).value().parse::<u8>().ok();
                let first = read(0)?;
                let last = read(1)?;
                (first <= last).then_some(first..=last)
            }
        }
    }

    fn focus_field(&self, index: usize, w: &mut Window, cx: &mut Context<Pad>) {
        self.fields[index].update(cx, |i, cx| {
            i.focus(w, cx);
            i.select_all(w, cx)
        })
    }

    pub fn cancel(&self) {
        self.stop.cancel();
    }
}

struct Scan {
    bounds: RangeInclusive<u8>,
    up: bool,
    wrap: bool,
    eol: &'static str,
    stop: Cancellation,
}

impl Scan {
    fn find(&self, text: &Rope, cursor: usize) -> Option<Range<usize>> {
        let scan = |part: Range<usize>| {
            let start = part.start;
            let slice = text.slice(part);
            let chars = if self.up { slice.char_indices_at(slice.len()).reversed() } else { slice.char_indices() };
            for (index, ch) in chars {
                if self.stop.cancelled() {
                    return None;
                }
                let mut buffer = [0; 4];
                let value = if ch == '\n' { self.eol } else { ch.encode_utf8(&mut buffer) };
                if value.bytes().any(|byte| self.bounds.contains(&byte)) {
                    return Some(start + index..start + index + ch.len_utf8());
                }
            }
            None
        };
        let (before, after) = (0..cursor, cursor..text.len());
        let (first, second) = if self.up { (before, after) } else { (after, before) };
        scan(first).or_else(|| if self.wrap { scan(second) } else { None })
    }
}

impl Pad {
    pub fn open_range(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.dialog = "range".into();
        self.message.clear();
        self.character_range.focus.focus(w, cx);
        cx.notify();
    }

    pub fn range_option(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let state = &mut self.character_range;
        state.cancel();
        match key {
            "n" => state.mode = Mode::NonAscii,
            "a" => state.mode = Mode::Ascii,
            "r" => state.mode = Mode::Custom,
            "u" | "d" => state.up = key == "u",
            "p" => state.wrap = !state.wrap,
            _ => return,
        }
        self.message.clear();
        if key == "r" {
            state.focus_field(0, w, cx);
        } else {
            state.focus.focus(w, cx);
        }
        cx.notify();
    }

    pub fn range_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let state = &self.character_range;
        match k.key.as_str() {
            "escape" => self.cancel(w, cx),
            "enter" => self.find_character(w, cx),
            "tab" if state.mode == Mode::Custom => {
                let index = state.fields.iter().position(|f| f.read(cx).focus_handle(cx).is_focused(w));
                let next = index.map_or(usize::from(k.modifiers.shift), |i| 1 - i);
                state.focus_field(next, w, cx)
            }
            key @ ("n" | "a" | "r" | "u" | "d" | "p") if k.modifiers.alt => self.range_option(key, w, cx),
            _ => return state.focus.is_focused(w),
        }
        true
    }

    pub fn find_character(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let state = &mut self.character_range;
        state.cancel();
        let Some(bounds) = state.bounds(cx) else {
            self.message = self.settings.tr("Enter a valid range from 0 to 255.").into();
            state.focus_field(0, w, cx);
            cx.notify();
            return;
        };
        state.stop = Cancellation::default();
        let stop = state.stop.clone();
        let up = state.up;
        let wrap = state.wrap;
        let doc = self.doc();
        let id = doc.row_key(self.workspace.right_active);
        let input = doc.editor_in(self.workspace.right_active).read(cx);
        let cursor = input.cursor();
        let text = input.text().clone();
        let revision = self.smart.revision;
        let scan = Scan { bounds: bounds.clone(), up, wrap, eol: doc.format.eol, stop: stop.clone() };
        self.message.clear();
        self.work(
            w,
            cx,
            move || Ok(scan.find(&text, cursor)),
            move |pad, found, _, cx| {
                if stop.cancelled()
                    || pad.dialog != "range"
                    || pad.docs.is_empty()
                    || pad.doc().row_key(pad.workspace.right_active) != id
                    || revision != pad.smart.revision
                    || pad.input().read(cx).cursor() != cursor
                    || pad.character_range.bounds(cx) != Some(bounds)
                {
                    return;
                }
                if let Some(range) = found {
                    pad.input().update(cx, |i, cx| i.set_selected_range_with_direction(range, up, cx))
                } else {
                    pad.message = pad.settings.tr("Phrase not found").into();
                }
            },
        )
    }
}
