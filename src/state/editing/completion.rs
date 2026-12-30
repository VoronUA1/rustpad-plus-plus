use super::*;
use std::collections::BTreeSet;

pub struct Completion {
    editor: EntityId,
    start: usize,
    prefix: String,
    base: String,
    pub words: Vec<String>,
    pub selected: usize,
    pub scroll: UniformListScrollHandle,
}

impl Completion {
    fn reveal(&self) {
        self.scroll.scroll_to_item(self.selected, ScrollStrategy::Nearest);
    }

    fn matches(&self, editor: &Entity<EditorState>, cx: &App) -> bool {
        if self.editor != editor.entity_id() {
            return false;
        }
        let state = editor.read(cx);
        let end = self.start + self.prefix.len();
        state.cursor() == end
            && state.selected_range().is_empty()
            && state.value().get(self.start..end) == Some(&self.prefix)
    }

    fn update(&mut self, prefix: &str) -> bool {
        let index = self.words.partition_point(|word| word.as_str() < prefix);
        if !self.words.get(index).is_some_and(|word| word.starts_with(prefix)) {
            return false;
        }
        self.prefix = prefix.to_owned();
        self.selected = index;
        self.reveal();
        true
    }
}

impl Pad {
    pub(super) fn reuse_completions(&mut self, prefix: &str, cx: &mut Context<Self>) -> bool {
        let editor = self.input();
        let Some(list) = self.workspace.completion.as_mut() else { return false };
        if list.editor == editor.entity_id()
            && list.start + prefix.len() == editor.read(cx).cursor()
            && !self.settings.enabled("AUTOC_BRIEF_CHECK")
            && prefix.starts_with(&list.base)
            && list.update(prefix)
        {
            cx.notify();
            return true;
        }
        self.workspace.completion = None;
        false
    }

    pub(super) fn suggest(
        &mut self,
        words: BTreeSet<String>,
        prefix: &str,
        auto: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = self.input();
        self.workspace.completion = None;
        let state = input.read(cx);
        if words.is_empty() || !state.selected_range().is_empty() || state.cursor() < prefix.len() {
            return;
        }
        let mut list = Completion {
            editor: input.entity_id(),
            start: state.cursor() - prefix.len(),
            prefix: prefix.to_owned(),
            base: prefix.to_owned(),
            words: words.into_iter().collect(),
            selected: 0,
            scroll: UniformListScrollHandle::default(),
        };
        if !list.update(prefix) {
            return;
        }
        let one = list.words.len() == 1;
        self.workspace.completion = Some(list);
        w.on_next_frame(|w, _| w.refresh());
        if !auto && one {
            self.accept_completion(0, w, cx);
        }
        cx.notify();
    }

    pub fn accept_completion(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(list) = self.workspace.completion.take() else { return };
        if !list.matches(&self.input(), cx) || self.doc().locked() {
            return;
        }
        let Some(word) = list.words.get(index) else { return };
        let end = list.start + list.prefix.len();
        if let Some(tail) = word.strip_prefix(&list.prefix) {
            if !tail.is_empty() {
                self.replace(end..end, tail.to_owned(), false, w, cx);
            }
        } else {
            self.replace(list.start..end, word.clone(), false, w, cx);
        }
        self.focus(w, cx);
    }

    pub fn completion_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if k.key == "escape" && self.workspace.signature.take().is_some() {
            cx.notify();
            return true;
        }
        if k.key == "escape" && self.workspace.pending_completion.take().is_some() {
            return true;
        }
        let input = self.input();
        let Some(list) = self.workspace.completion.as_mut() else { return false };
        let key = k.key.as_str();
        if !input.read(cx).focus_handle(cx).is_focused(w)
            || !list.matches(&input, cx)
            || k.modifiers.control
            || k.modifiers.platform
            || k.modifiers.alt
        {
            self.workspace.completion = None;
            cx.notify();
            return false;
        }
        let selected = list.selected;
        let last = list.words.len() - 1;
        match key {
            "down" => list.selected = (selected + 1) % (last + 1),
            "up" => list.selected = if selected == 0 { last } else { selected - 1 },
            "pageup" => list.selected = selected.saturating_sub(8),
            "pagedown" => list.selected = (selected + 8).min(last),
            "home" => list.selected = 0,
            "end" => list.selected = last,
            "tab" if self.settings.enabled("AUTOC_USETAB") => self.accept_completion(selected, w, cx),
            "enter" if self.settings.enabled("AUTOC_USEENTER") => self.accept_completion(selected, w, cx),
            "escape" => self.workspace.completion = None,
            _ if key == "backspace"
                || k.key_char.as_deref().is_some_and(|s| s.chars().all(|c| c == '_' || c.is_alphanumeric())) =>
            {
                return false;
            }
            _ => {
                self.workspace.completion = None;
                cx.notify();
                return false;
            }
        }
        if let Some(list) = &self.workspace.completion {
            list.reveal();
        }
        cx.notify();
        true
    }

    pub fn completion_visible(&self, w: &Window, cx: &App) -> bool {
        self.dialog.is_empty()
            && self.menu.levels.is_empty()
            && self.workspace.completion.as_ref().is_some_and(|list| {
                let input = self.input();
                input.read(cx).focus_handle(cx).is_focused(w) && list.matches(&input, cx)
            })
    }
}
