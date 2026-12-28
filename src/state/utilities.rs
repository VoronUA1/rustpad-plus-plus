use super::*;
use crate::{
    editor::tools,
    updates::{self, UpdateCheckResult},
};
use std::fs;

impl Pad {
    pub fn macro_action(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        match id {
            "MACRO_STARTRECORDINGMACRO" => {
                self.recorded.clear();
                self.recording = true
            }
            "MACRO_STOPRECORDINGMACRO" => self.recording = false,
            "MACRO_PLAYBACKRECORDEDMACRO" => self.play(1, w, cx),
            "MACRO_RUNMULTIMACRODLG" => self.prompt("repeat", &["2"], w, cx),
            _ => self.prompt("macro", &[""], w, cx),
        }
    }

    pub fn play(&mut self, times: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.recording || self.doc().readonly {
            return;
        }
        let commands = self.recorded.clone();
        for _ in 0..times.min(10000) {
            for cmd in &commands {
                if let Some(text) = cmd.strip_prefix("insert:") {
                    if !self.overtype(text, w, cx) {
                        let sel = self.input().read(cx).selected_range();
                        self.replace(sel, text.into(), false, w, cx)
                    }
                } else if cmd.starts_with("EDIT_") {
                    self.dispatch(cmd, w, cx)
                }
            }
        }
    }

    pub fn hash(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let value = self.input().read(cx).selected_text().to_string();
        if id.ends_with("INTOCLIPBOARD") {
            self.copy(tools::digest(id, value.as_bytes()), cx)
        } else if id.ends_with("FROMFILE") {
            let id = id.to_owned();
            self.work(
                w,
                cx,
                move || {
                    let mut lines = vec![];
                    for path in rfd::FileDialog::new().pick_files().unwrap_or_default() {
                        let hash = tools::digest(&id, &fs::read(&path)?);
                        lines.push(format!("{hash}  {}", path.display()));
                    }
                    Ok(lines.join("\n"))
                },
                |pad, output, _, cx| {
                    if !output.is_empty() {
                        pad.copy(output.clone(), cx);
                        pad.alert(output, cx)
                    }
                },
            )
        } else {
            self.prompt(id, &[&value], w, cx)
        }
    }

    pub fn updates(&mut self, manual: bool, w: &mut Window, cx: &mut Context<Self>) {
        if manual {
            self.alert("Checking for updates…", cx)
        }
        self.work(
            w,
            cx,
            {
                let config = self.update_config();
                move || Ok(updates::check_for_updates(&config))
            },
            move |pad, result, _, cx| {
                if !pad.dialog.is_empty() && pad.message != "Checking for updates…" {
                    return;
                }
                match result {
                    Ok(UpdateCheckResult::UpdateAvailable(info)) => {
                        pad.message = format!("Rustpad++ {} is available.", info.version);
                        pad.release = Some(info);
                        pad.dialog = "update".into()
                    }
                    Ok(_) if manual => pad.alert("Rustpad++ is up to date.", cx),
                    Err(e) if manual => pad.alert(e, cx),
                    _ => {}
                }
            },
        )
    }
    pub fn install(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(release) = self.release.take() else { return };
        let config = self.update_config();
        if !config.target_platform.supports_auto_update() {
            cx.open_url(&release.releases_page_url(&config.repo_owner, &config.repo_name));
            return;
        }
        if self.docs.iter().any(|d| d.changed() || d.saving) {
            self.alert("Save your documents before updating.", cx);
            return;
        }
        self.alert("Downloading and verifying the update…", cx);
        self.waiting = true;
        self.work(
            w,
            cx,
            move || Ok(updates::install_update(&release, &config)),
            |pad, result, w, cx| {
                pad.waiting = false;
                if let Err(e) = result {
                    pad.alert(e, cx);
                    return;
                }
                pad.dialog.clear();
                pad.close("FILE_EXIT", w, cx)
            },
        )
    }

    pub fn prompt(&mut self, id: &str, values: &[&str], w: &mut Window, cx: &mut Context<Self>) {
        self.dialog = id.into();
        self.message.clear();
        for (field, &value) in self.fields.iter().zip(values) {
            field.update(cx, |i, cx| {
                i.set_value(value.to_owned(), w, cx);
                i.select_all(w, cx)
            })
        }
        self.fields[0].update(cx, |i, cx| i.focus(w, cx));
        cx.notify()
    }
    pub fn field(&self, n: usize, cx: &App) -> String {
        self.fields[n].read(cx).value().to_string()
    }

    pub fn answer(&mut self, choice: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting {
            return;
        }
        let dialog = self.dialog.clone();
        if choice == "cancel" {
            self.cancel(w, cx);
            return;
        }
        if matches!(dialog.as_str(), "FIND" | "FINDINFILES" | "REPLACE" | "MARK" | "FINDINCREMENT") {
            if let Err(error) = self.find_action(choice, w, cx) {
                self.feedback(error, cx)
            }
            return;
        }
        let value = self.field(0, cx);
        self.dialog.clear();
        self.message.clear();
        self.focus(w, cx);
        match dialog.as_str() {
            "close" if choice == "save" => self.save("FILE_SAVE", w, cx),
            "close" => self.advance(true, w, cx),
            "FILE_RELOAD" => self.reload(false, w, cx),
            "FILE_DELETE" => {
                if let Some(path) = self.doc().path.clone() {
                    let id = self.doc().id;
                    self.work(
                        w,
                        cx,
                        move || {
                            trash::delete(path)?;
                            Ok(())
                        },
                        move |pad, (), w, cx| {
                            pad.pending_close.clear();
                            pad.closing = VecDeque::from([id]);
                            pad.advance(true, w, cx)
                        },
                    )
                }
            }
            "goto" => {
                if let Ok(n) = value.trim().parse::<usize>() {
                    self.goto(n.saturating_sub(1), cx)
                }
            }
            "range" => {
                let min = value.parse::<u32>().unwrap_or(128);
                let max = self.field(1, cx).parse::<u32>().unwrap_or(255);
                let input = self.input();
                let pos = input.read(cx).selected_range().end;
                let text = input.read(cx).value();
                let test = |c: &char| (min..=max).contains(&(*c as u32));
                if let Some((i, c)) = text
                    .char_indices()
                    .find(|(i, c)| *i >= pos && test(c))
                    .or_else(|| text.char_indices().find(|(_, c)| test(c)))
                {
                    self.highlight(i..i + c.len_utf8(), cx)
                } else {
                    self.alert("No matches found", cx)
                }
            }
            "column" => {
                let text = self.input().read(cx).value();
                let sel = self.input().read(cx).selected_range();
                let range = crate::editor::lines::block(&text, sel.clone());
                let col = text[range.start..sel.start].chars().count();
                let result = text[range.clone()]
                    .split('\n')
                    .map(|line| {
                        let pos = line.char_indices().nth(col).map_or(line.len(), |(i, _)| i);
                        format!(
                            "{}{}{}{}",
                            &line[..pos],
                            " ".repeat(col.saturating_sub(line.chars().count())),
                            value,
                            &line[pos..]
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                self.replace(range, result, true, w, cx)
            }
            "proxy" => self.save_proxy(&value, cx),
            "engine" => {
                if value.starts_with("https://") {
                    self.settings.search_url = value
                }
            }
            "language" => self.input().update(cx, |input, cx| input.set_highlighter(value, cx)),
            "macro" if !value.is_empty() => {
                self.settings.macros.insert(value, self.recorded.clone());
            }
            "repeat" => self.play(value.parse().unwrap_or(1), w, cx),
            "keys" => {
                if crate::foundation::catalog::command(&value).is_some() {
                    self.settings.shortcuts.insert(value, self.field(1, cx));
                } else {
                    self.alert("Unknown command ID", cx)
                }
            }
            "settings" | "style" => self.accept_form(w, cx),
            "update" => self.install(w, cx),
            "run" => {
                let mut cmd = std::process::Command::new(if cfg!(windows) { "cmd" } else { "sh" });
                cmd.arg(if cfg!(windows) { "/C" } else { "-c" }).arg(value);
                if let Some(dir) = self.doc().path.as_ref().and_then(|p| p.parent()) {
                    cmd.current_dir(dir);
                }
                self.launch(cmd, w, cx)
            }
            _ if dialog.starts_with("TOOL_") => {
                let hash = tools::digest(&dialog, value.as_bytes());
                self.copy(hash.clone(), cx);
                self.alert(hash, cx)
            }
            _ => {}
        }
    }
}
