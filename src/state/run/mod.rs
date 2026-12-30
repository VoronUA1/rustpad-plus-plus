mod dialog;

use super::*;
use crate::{editor::run, foundation::platform};
use gpui_kit::component::input::RopeExt;
use std::{path::Path, process::Command};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum List {
    #[default]
    Closed,
    History,
    Variables,
}

#[derive(Default)]
pub struct Run {
    pub list: List,
    pub selected: usize,
    pub history: Vec<String>,
    pub last: String,
    pub request: u64,
    pub pending: bool,
    pub scroll: UniformListScrollHandle,
}

impl Run {
    pub fn remember(&mut self, value: String) {
        self.history.retain(|entry| !entry.eq_ignore_ascii_case(&value));
        self.history.push(value.clone());
        self.history.sort_by_cached_key(|v| v.to_lowercase());
        self.last = value;
    }
}

impl Pad {
    pub fn caret_coordinates(&self, cx: &App) -> (usize, usize) {
        let input = self.input();
        let state = input.read(cx);
        let text = state.text();
        let cursor = state.cursor();
        let row = text.offset_to_point(cursor).row;
        let tabs = self.tab_width().max(1);
        let column = text
            .slice(text.line_start_offset(row)..cursor)
            .chars()
            .fold(0, |col, ch| col + if ch == '\t' { tabs - col % tabs } else { 1 });
        (row, column)
    }
    pub fn run_variable(&self, name: &str, cx: &App) -> Option<String> {
        let doc = self.doc();
        let path = doc.path.as_deref().unwrap_or_else(|| Path::new(&doc.name));
        let input = self.input();
        let state = input.read(cx);
        let text = state.text();
        Some(match name {
            "FULL_CURRENT_PATH" => doc.title(),
            "CURRENT_DIRECTORY" => path.parent().map(platform::display).unwrap_or_default(),
            "FILE_NAME" => path.file_name()?.to_string_lossy().into_owned(),
            "NAME_PART" => path.file_stem()?.to_string_lossy().into_owned(),
            "EXT_PART" => path.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default(),
            "CURRENT_WORD" => {
                let range = state.selected_range();
                if range.is_empty() {
                    let row = text.offset_to_point(state.cursor()).row;
                    let line = text.slice_line(row).to_string();
                    let cursor = state.cursor() - text.line_start_offset(row);
                    line[self.token(&line, cursor..cursor)].to_owned()
                } else {
                    text.slice(range).to_string()
                }
            }
            "RUSTPAD_DIRECTORY" | "NPP_DIRECTORY" => platform::display(std::env::current_exe().ok()?.parent()?),
            "RUSTPAD_FULL_FILE_PATH" | "NPP_FULL_FILE_PATH" => platform::display(&std::env::current_exe().ok()?),
            "CURRENT_LINE" => text.offset_to_point(state.cursor()).row.to_string(),
            "CURRENT_COLUMN" => self.caret_coordinates(cx).1.to_string(),
            "CURRENT_LINESTR" => text.slice_line(text.offset_to_point(state.cursor()).row).to_string(),
            _ => return None,
        })
    }

    pub fn run_command(&mut self, value: String, w: &mut Window, cx: &mut Context<Self>) {
        let interactive = self.dialog == "run";
        if interactive && self.workspace.run.pending {
            return;
        }
        let args = match run::arguments(&value, |name| self.run_variable(name, cx)) {
            Ok(args) => args,
            Err(e) => {
                let message = self.settings.tr(&e.to_string()).to_owned();
                if interactive {
                    self.message = message;
                    cx.notify()
                } else {
                    self.alert(message, cx)
                }
                return;
            }
        };
        let doc = self.doc().id;
        let dir = self
            .doc()
            .path
            .as_deref()
            .and_then(Path::parent)
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf);
        let request = self.workspace.run.request;
        if interactive {
            self.workspace.run.pending = true;
            self.workspace.run.list = List::Closed;
            self.message.clear();
            cx.notify();
        }
        self.work(
            w,
            cx,
            move || Ok(launch(args, dir)),
            move |pad, result, w, cx| {
                let current = interactive
                    && pad.workspace.run.request == request
                    && pad.dialog == "run"
                    && pad.doc().id == doc;
                if current {
                    pad.workspace.run.pending = false;
                }
                match result {
                    Ok(_) if interactive && !current => (),
                    Ok(target) => {
                        match target {
                            Target::Url(url) => cx.open_url(&url),
                            Target::File(path) => cx.open_with_system(&path),
                            Target::Program => {}
                        }
                        if current {
                            pad.workspace.run.remember(value.clone());
                            if pad.field(0, cx) == value {
                                pad.dialog.clear();
                                pad.focus(w, cx)
                            }
                        }
                    }
                    Err(error) if current => {
                        pad.workspace.run.history.retain(|entry| entry != &value);
                        if pad.workspace.run.last == value {
                            pad.workspace.run.last.clear()
                        }
                        pad.message = error.to_string();
                        pad.fields[0].update(cx, |i, cx| i.focus(w, cx));
                    }
                    Err(error) if !interactive && pad.doc().id == doc && pad.dialog.is_empty() => {
                        pad.alert(error.to_string(), cx)
                    }
                    Err(_) => {}
                }
            },
        );
    }
}

enum Target {
    Program,
    Url(String),
    File(PathBuf),
}

fn launch(args: Vec<String>, dir: Option<PathBuf>) -> std::io::Result<Target> {
    let program = &args[0];
    if args.len() == 1 {
        if url::Url::parse(program).is_ok_and(|url| matches!(url.scheme(), "https" | "http" | "mailto")) {
            return Ok(Target::Url(program.clone()));
        }
        let path = dir.as_deref().unwrap_or(Path::new("")).join(program);
        if path.is_dir() || path.is_file() && !executable(&path) {
            return Ok(Target::File(path));
        }
    }
    let mut command = Command::new(program);
    command.args(&args[1..]);
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    let mut child = command.spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(Target::Program)
}

#[cfg(windows)]
fn executable(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ["exe", "com", "cmd", "bat"].iter().any(|s| ext.eq_ignore_ascii_case(s)))
}
#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata().is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}
