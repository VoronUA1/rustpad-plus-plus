use super::*;

impl Pad {
    pub fn open_run(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let r = &mut self.workspace.run;
        r.request += 1;
        r.list = List::Closed;
        r.pending = false;
        let value = r.last.clone();
        self.prompt("run", &[&value], w, cx)
    }
    fn run_field(&mut self, value: String, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.run.list = List::Closed;
        self.message.clear();
        self.fields[0].update(cx, |input, cx| {
            let end = value.len();
            input.set_value(value, w, cx);
            input.set_selected_range(end..end, cx);
            input.focus(w, cx)
        });
        cx.notify();
    }
    pub fn run_choose(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let r = &self.workspace.run;
        let value = match r.list {
            List::History => r.history.get(index).cloned(),
            List::Variables => {
                run::VARIABLES.get(index).map(|(name, _)| format!("{}$({name})", self.field(0, cx)))
            }
            List::Closed => None,
        };
        if let Some(value) = value {
            self.run_field(value, w, cx)
        }
    }
    pub fn run_action(&mut self, action: &str, w: &mut Window, cx: &mut Context<Self>) {
        let value = self.field(0, cx);
        let r = &mut self.workspace.run;
        if r.pending && action != "cancel" {
            return;
        }
        match action {
            "history" | "variables" => {
                let list = if action == "variables" { List::Variables } else { List::History };
                r.list = if r.list == list || list == List::History && r.history.is_empty() {
                    List::Closed
                } else {
                    list
                };
                r.selected = if list == List::History {
                    r.history.iter().position(|s| s == &value).unwrap_or(0)
                } else {
                    0
                };
                r.scroll.scroll_to_item(r.selected, ScrollStrategy::Nearest);
            }
            "browse" => {
                r.list = List::Closed;
                r.request += 1;
                let request = r.request;
                let doc = self.doc().id;
                let executable = self.settings.tr("Executable File").to_owned();
                let all = self.settings.tr("All Files").to_owned();
                self.work(
                    w,
                    cx,
                    move || {
                        let mut dialog = rfd::FileDialog::new();
                        if cfg!(windows) {
                            dialog = dialog.add_filter(executable, &["exe", "com", "cmd", "bat"])
                        }
                        Ok(dialog.add_filter(all, &["*"]).pick_file())
                    },
                    move |pad, path, w, cx| {
                        if pad.dialog == "run"
                            && pad.workspace.run.request == request
                            && pad.doc().id == doc
                            && pad.field(0, cx) == value
                        {
                            if let Some(path) = path {
                                let path = run::quote(&path);
                                pad.workspace.run.remember(path.clone());
                                pad.run_field(path, w, cx);
                            } else {
                                pad.fields[0].update(cx, |input, cx| input.focus(w, cx));
                            }
                        }
                    },
                );
            }
            "save" => {
                if value.trim().is_empty() {
                    self.message = self.settings.tr("Enter a program to run").to_owned()
                } else {
                    r.last.clone_from(&value);
                    self.create_binding(2, w, cx)
                }
            }
            "cancel" => self.cancel(w, cx),
            "ok" => self.run_command(value, w, cx),
            _ => {}
        }
        cx.notify();
    }
    pub fn run_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let key = k.key.as_str();
        let r = &mut self.workspace.run;
        if r.pending && key != "escape" {
            return true;
        }
        if k.modifiers.alt {
            let action = match key {
                "+" | "=" => "variables",
                "down" => "history",
                "s" => "save",
                "r" => "ok",
                "p" => {
                    self.fields[0].update(cx, |i, cx| {
                        i.focus(w, cx);
                        i.select_all(w, cx)
                    });
                    return true;
                }
                _ => return false,
            };
            self.run_action(action, w, cx);
            return true;
        }
        match key {
            "f4" => self.run_action("history", w, cx),
            "escape" if r.list != List::Closed => r.list = List::Closed,
            "escape" => self.cancel(w, cx),
            "enter" if r.list != List::Closed => {
                let i = r.selected;
                self.run_choose(i, w, cx)
            }
            "enter" => self.run_action("ok", w, cx),
            "up" | "down" => {
                if r.list == List::Closed {
                    if r.history.is_empty() {
                        return true;
                    }
                    self.run_action("history", w, cx);
                } else {
                    let n = if r.list == List::Variables { run::VARIABLES.len() } else { r.history.len() };
                    r.selected = if key == "up" {
                        r.selected.saturating_sub(1)
                    } else {
                        (r.selected + 1).min(n.saturating_sub(1))
                    };
                    r.scroll.scroll_to_item(r.selected, ScrollStrategy::Nearest);
                }
            }
            _ => {
                r.list = List::Closed;
                cx.notify();
                return false;
            }
        }
        cx.notify();
        true
    }
}
