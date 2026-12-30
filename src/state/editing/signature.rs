use super::complete::{dictionary, identifier};
use super::*;
use std::ops::Range;

pub struct Signature {
    editor: EntityId,
    cursor: usize,
    start: usize,
    name: String,
    pub tips: Vec<String>,
    pub index: usize,
    pub argument: usize,
}

struct Call<'a> {
    start: usize,
    name: &'a str,
    argument: usize,
}

fn active_call(head: &str) -> Option<Call<'_>> {
    let base = head.ceil_char_boundary(head.len().saturating_sub(8192));
    let mut stack = Vec::new();
    let mut quote = None;
    let mut escaped = false;
    let mut comment = false;
    for (i, c) in head[base..].char_indices() {
        if comment {
            comment = c != '\n';
        } else if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else {
            let at = i + base;
            match c {
                '"' | '\'' | '\u{60}' => quote = Some(c),
                '/' if head[at..].starts_with("//") => comment = true,
                '(' | '[' | '{' => {
                    let name = if c == '(' {
                        head[base..at].trim_end().rsplit(|v| !identifier(v)).next().unwrap_or_default()
                    } else {
                        ""
                    };
                    stack.push(Call { start: at, name, argument: 0 });
                }
                ')' | ']' | '}' => {
                    stack.pop();
                }
                ',' => {
                    if let Some(call) = stack.last_mut() {
                        call.argument += 1;
                    }
                }
                ';' => stack.clear(),
                _ => {}
            }
        }
    }
    stack.into_iter().rev().find(|call| !call.name.is_empty())
}

impl Signature {
    pub fn highlight(&self) -> Option<Range<usize>> {
        let tip = &self.tips[self.index];
        let mut start = tip.find('(')? + 1;
        let mut argument = 0;
        let mut depth = 0;
        let offset = start;
        for (i, c) in tip[offset..].char_indices().map(|(i, c)| (i + offset, c)) {
            match c {
                '(' => depth += 1,
                ')' if depth > 0 => depth -= 1,
                ',' | ')' if depth == 0 => {
                    let value = &tip[start..i];
                    if argument == self.argument || value.trim() == "..." {
                        let end = start + value.trim_end().len();
                        let begin = i - value.trim_start().len();
                        return (begin < end).then_some(begin..end);
                    }
                    start = i + 1;
                    argument += 1;
                }
                _ => {}
            }
        }
        None
    }
}

impl Pad {
    pub fn signature_visible(&self, w: &Window, cx: &App) -> bool {
        self.workspace.signature.as_ref().is_some_and(|sig| {
            let editor = self.input();
            let state = editor.read(cx);
            editor.entity_id() == sig.editor
                && state.cursor() == sig.cursor
                && state.selected_range().is_empty()
                && state.focus_handle(cx).is_focused(w)
                && self.menu.levels.is_empty()
                && self.dialog.is_empty()
        })
    }

    pub(super) fn signature(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let input = self.input();
        let editor = input.entity_id();
        let state = input.read(cx);
        let cursor = state.cursor();
        let text = state.value();
        let head = &text[..cursor];
        let auto = id == "AUTO";
        let previous = self.workspace.signature.take();
        let call = active_call(head).or_else(|| {
            if auto {
                return None;
            }
            let name = head.trim_end().rsplit(|v| !identifier(v)).next()?;
            (!name.is_empty()).then_some(Call { start: cursor, name, argument: 0 })
        });
        let Some(Call { start, name, argument }) = call else { return false };
        let mut sig = if let Some(sig) =
            previous.filter(|sig| sig.editor == editor && sig.start == start && sig.name == name)
        {
            sig
        } else {
            if auto && (!self.settings.enabled("FUNC_CHECK") || !head.ends_with(['(', ',', ')'])) {
                return false;
            }
            let mut tips =
                dictionary(&self.doc().language).and_then(|api| api.get(name)).cloned().unwrap_or_default();
            if !auto {
                let token = format!("{name}(");
                tips.extend(
                    tools::functions(&text).into_iter().map(|(_, line)| line).filter(|line| line.contains(&token)),
                );
            }
            if tips.is_empty() {
                return false;
            }
            Signature { editor, cursor, start, name: name.to_string(), tips, index: 0, argument }
        };
        let n = sig.tips.len();
        sig.index = match id {
            "FUNCCALLTIP_NEXT" => (sig.index + 1) % n,
            "FUNCCALLTIP_PREVIOUS" => (sig.index + n - 1) % n,
            _ => sig.index,
        };
        sig.argument = argument;
        sig.cursor = cursor;
        self.workspace.signature = Some(sig);
        self.workspace.completion = None;
        cx.notify();
        true
    }
}
