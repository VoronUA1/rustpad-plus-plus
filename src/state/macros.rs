use super::*;
use crate::editor::playback::{Playback, Progress};

#[derive(Default)]
pub struct Repeat {
    pub selected: Option<String>,
    pub eof: bool,
    pub dropdown: bool,
    pub count: usize,
    pub request: u64,
}

impl Pad {
    pub fn record_key(&mut self, k: &Keystroke) {
        let key = k.key.as_str();
        if !k.modifiers.shift && matches!(key, "up" | "down" | "left" | "right" | "home" | "end" | "backspace") {
            self.recorded.push(format!("key:{key}"));
            return;
        }
        if let Some(c) = match key {
            "enter" => Some("\n"),
            "tab" => Some("\t"),
            "space" => Some(" "),
            _ => k.key_char.as_deref(),
        } {
            self.recorded.push(format!("insert:{c}"))
        }
    }
    pub fn macro_action(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.recording && id != "MACRO_STOPRECORDINGMACRO" {
            return;
        }
        match id {
            "MACRO_STARTRECORDINGMACRO" => {
                self.recorded.clear();
                self.recording = true
            }
            "MACRO_STOPRECORDINGMACRO" => self.recording = false,
            "MACRO_PLAYBACKRECORDEDMACRO" => self.play(1, w, cx),
            "MACRO_RUNMULTIMACRODLG" => {
                let repeat = &mut self.workspace.repeat;
                repeat.dropdown = false;
                if repeat.selected.as_ref().is_some_and(|name| !self.settings.macros.contains_key(name)) {
                    repeat.selected = None
                }
                if self.recorded.is_empty() && repeat.selected.is_none() {
                    repeat.selected = self.settings.macros.keys().next().cloned()
                }
                let count = repeat.count.max(1).to_string();
                self.prompt("repeat", &[&count], w, cx)
            }
            "MACRO_SAVECURRENTMACRO" if !self.recorded.is_empty() => self.create_binding(1, w, cx),
            _ => {}
        }
    }
    pub fn macro_choices(&self) -> Vec<Option<String>> {
        let current = (!self.recorded.is_empty()).then_some(None);
        current.into_iter().chain(self.settings.macros.keys().cloned().map(Some)).collect()
    }
    pub fn repeat_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let choices = self.macro_choices();
        let r = &mut self.workspace.repeat;
        match k.key.as_str() {
            "escape" | "enter" if r.dropdown => r.dropdown = false,
            "down" if k.modifiers.alt => r.dropdown = !r.dropdown,
            "up" | "down" if !choices.is_empty() => {
                let index = choices.iter().position(|name| *name == r.selected).unwrap_or(0);
                let next =
                    if k.key == "up" { index.saturating_sub(1) } else { (index + 1).min(choices.len() - 1) };
                r.selected.clone_from(&choices[next])
            }
            "u" | "e" if k.modifiers.alt => {
                r.eof = k.key == "e";
                self.fields[0].update(cx, |i, cx| {
                    i.focus(w, cx);
                    i.select_all(w, cx)
                });
            }
            "r" if k.modifiers.alt => self.repeat_macro(w, cx),
            _ => return false,
        }
        cx.notify();
        true
    }
    pub fn repeat_macro(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let count = self.field(0, cx).trim().parse::<usize>().ok().filter(|&n| (1..=10000).contains(&n));
        let r = &mut self.workspace.repeat;
        if !r.eof && count.is_none() {
            self.message = "1 – 10000".into();
            cx.notify();
            return;
        }
        if let Some(n) = count {
            r.count = n
        }
        let times = if r.eof { None } else { count };
        let commands = match &r.selected {
            None => self.recorded.clone(),
            Some(name) => self.settings.macros.get(name).cloned().unwrap_or_default(),
        };
        self.dialog.clear();
        self.focus(w, cx);
        self.play_commands(commands, times, w, cx);
        cx.notify();
    }
    pub fn play(&mut self, times: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.play_commands(self.recorded.clone(), Some(times), w, cx)
    }
    pub fn play_commands(
        &mut self,
        commands: Vec<String>,
        times: Option<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if commands.is_empty() || self.recording || self.doc().locked() {
            return;
        }
        self.workspace.repeat.request += 1;
        let request = self.workspace.repeat.request;
        let id = self.doc().row_key(self.workspace.right_active);
        let input = self.input();
        let state = input.read(cx);
        if Playback::supports(&commands) {
            let text = state.text().clone();
            let selection = state.selected_range();
            let playback = Playback::new(&text, selection.clone(), self.workspace.overtype);
            let finish = move |pad: &mut Self, result: Playback, w: &mut Window, cx: &mut Context<Self>| {
                if pad.doc().row_key(pad.workspace.right_active) != id
                    || pad.workspace.repeat.request != request
                    || pad.doc().locked()
                {
                    return;
                }
                let input = pad.input();
                let state = input.read(cx);
                if *state.text() != text || state.selected_range() != selection {
                    return;
                }
                if let Some((range, value)) = result.change(&text) {
                    pad.replace(range, value, false, w, cx)
                }
                pad.highlight(result.selection, cx);
                cx.notify();
            };
            if times.unwrap_or(usize::MAX).saturating_mul(commands.len()) > 500 {
                self.work(w, cx, move || Ok(playback.run(&commands, times)), finish)
            } else {
                finish(self, playback.run(&commands, times), w, cx)
            }
            return;
        }
        let mut progress = Progress::new(state.text(), state.cursor());
        for _ in 0..times.unwrap_or(usize::MAX) {
            for cmd in &commands {
                if cmd.starts_with("EDIT_") {
                    self.dispatch(cmd, w, cx)
                } else {
                    let state = input.read(cx);
                    let before = state.text().clone();
                    let result = Playback::new(&before, state.selected_range(), self.workspace.overtype)
                        .run(std::slice::from_ref(cmd), Some(1));
                    if let Some((range, value)) = result.change(&before) {
                        self.replace(range, value, false, w, cx)
                    }
                    self.highlight(result.selection, cx);
                }
                if self.waiting || !self.dialog.is_empty() || self.doc().row_key(self.workspace.right_active) != id
                {
                    return;
                }
            }
            let state = input.read(cx);
            if times.is_none() && !progress.advance(state.text(), state.cursor()) {
                break;
            }
        }
    }
}
