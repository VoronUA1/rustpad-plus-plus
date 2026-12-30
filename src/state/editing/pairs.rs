use super::*;
use crate::editor::pairs;

struct Inserted {
    editor: EntityId,
    start: usize,
    tail: usize,
    open: char,
    close: char,
}

#[derive(Default)]
pub struct Pairs(Vec<Inserted>);

impl Pairs {
    fn prune(&mut self, editor: EntityId, text: &str, at: usize) {
        self.0.retain(|p| {
            p.editor == editor
                && p.start < at
                && p.tail <= text.len() - at
                && text.get(p.start..).is_some_and(|s| s.starts_with(p.open))
                && text.get(text.len() - p.tail..).is_some_and(|s| s.starts_with(p.close))
        });
    }
}

impl Pad {
    pub fn insert_pair(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.doc().locked() || key.is_empty() {
            return false;
        }
        let s = &self.settings;
        let custom = pairs::custom(s, key);
        let normal = pairs::standard(s, key);
        let tag = key == ">" && s.enabled("AUTOCTAG_CHECK");
        let closing = matches!(key, ")" | "]" | "}" | "'" | "\"") && !self.workspace.pairs.0.is_empty();
        if !tag && !closing && normal.is_none() && custom.is_none() {
            return false;
        }
        let input = self.input();
        let editor = input.entity_id();
        let range = input.read(cx).selected_range();
        let text = input.read(cx).value();
        let at = range.start;
        let pairs = &mut self.workspace.pairs;
        pairs.prune(editor, &text, at);
        if range.is_empty()
            && closing
            && text[at..].starts_with(key)
            && let Some(i) = pairs.0.iter().rposition(|p| p.tail == text.len() - at && key.starts_with(p.close))
        {
            pairs.0.remove(i);
            let next = at + key.len();
            self.highlight(next..next, cx);
            return true;
        }
        let custom =
            custom.filter(|_| !range.is_empty() || text[at..].chars().next().is_none_or(char::is_whitespace));
        let generated = if tag && range.is_empty() { pairs::tag(&text[..at], &self.doc().language) } else { None };
        let Some(close) = custom.or(generated.as_deref()).or(normal) else { return false };
        if custom.is_none()
            && generated.is_none()
            && range.is_empty()
            && !pairs::allowed(&text, at, matches!(key, "'" | "\""))
        {
            return false;
        }
        let start = at + key.len();
        let end = start + range.len();
        let insertion = format!("{key}{}{close}", &text[range.clone()]);
        if custom.is_none()
            && generated.is_none()
            && let Some(open) = key.chars().next()
            && let Some(close) = close.chars().next()
        {
            self.workspace.pairs.0.push(Inserted {
                editor,
                start: at,
                tail: text.len() - range.end + close.len_utf8(),
                open,
                close,
            });
        }
        self.replace(range, insertion, false, w, cx);
        self.highlight(start..end, cx);
        true
    }
}
