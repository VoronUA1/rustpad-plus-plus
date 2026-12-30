use super::*;
use crate::foundation::{catalog, platform};
use std::process::Command;

impl Pad {
    pub fn dispatch(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        self.menu = Popup::default();
        self.workspace.pending_completion = None;
        self.workspace.completion = None;
        if !id.starts_with("EDIT_FUNCCALLTIP") {
            self.workspace.signature = None;
        }
        if self.waiting || self.forbidden(id) {
            return;
        }
        self.recovery.changed = true;
        if self.recording && id.starts_with("EDIT_") {
            self.recorded.push(id.to_owned())
        }
        cx.notify();
        if let Some(action) = id.strip_prefix("udl:")
            && (self.dialog == "language" || self.workspace.udl.docked)
        {
            return self.language_action(action, w, cx);
        }
        if let Some(index) = id.strip_prefix("tab:").and_then(|n| n.parse().ok()) {
            return self.select(index, w, cx);
        }
        if let Some(index) = id.strip_prefix("recent:").and_then(|n| n.parse::<usize>().ok()) {
            if index < self.settings.recent.len() {
                let path = self.settings.recent.remove(index);
                self.open_paths(vec![path], w, cx)
            }
            return;
        }
        if self.dialog == "keys"
            && let Some(action) = id.strip_prefix("mapper:")
        {
            return self.mapper_action(action, w, cx);
        }
        if id.starts_with("run:") {
            if let Some(value) = self.settings.values.get(id) {
                self.run_command(value.clone(), w, cx)
            }
            return;
        }
        if let Some(name) = id.strip_prefix("plugin:") {
            if let Some(items) = self.settings.plugins.get(name) {
                let old = std::mem::replace(&mut self.recorded, items.clone());
                self.play(1, w, cx);
                self.recorded = old;
            }
            return;
        }
        if let Some(name) = id.strip_prefix("macro:") {
            if let Some(items) = self.settings.macros.get(name) {
                self.play_commands(items.clone(), Some(1), w, cx)
            }
            return;
        }
        match id {
            _ if id.starts_with("SCI_") => self.editor_key(id, w, cx),
            "SEARCH_FINDINCREMENT" => self.incremental_action("INC_SHOW", w, cx),
            "FILE_NEW" => self.blank(w, cx),
            "FILE_OPEN" => {
                let start = self.settings.start_folder(self.doc().path.as_deref());
                self.work(
                    w,
                    cx,
                    move || {
                        let mut picker = rfd::FileDialog::new();
                        if let Some(dir) = start {
                            picker = picker.set_directory(dir)
                        }
                        Ok(picker.pick_files())
                    },
                    |pad, paths, w, cx| {
                        if let Some(paths) = paths {
                            pad.open_paths(paths, w, cx)
                        }
                    },
                )
            }
            "FILE_OPENFOLDERASWORKSPACE" => self.work(
                w,
                cx,
                || Ok(rfd::FileDialog::new().pick_folder()),
                |pad, path, w, cx| {
                    if let Some(path) = path {
                        pad.folder(path, w, cx)
                    }
                },
            ),
            "FILE_CONTAININGFOLDERASWORKSPACE" => {
                if let Some(dir) = self.doc().path.as_ref().and_then(|p| p.parent()) {
                    self.folder(dir.to_owned(), w, cx)
                }
            }
            "FILE_SAVE" | "FILE_SAVEAS" | "FILE_SAVECOPYAS" | "FILE_RENAME" => self.save(id, w, cx),
            "FILE_SAVEALL" => self.save_all(w, cx),
            "FILE_RELOAD" if !self.doc().changed() => self.reload(w, cx),
            "FILE_RELOAD" | "FILE_DELETE" if self.doc().path.is_some() => self.dialog = id.into(),
            "FILE_DELETE" => {}
            "FILE_RESTORELASTCLOSEDFILE" => {
                if !self.settings.recent.is_empty() {
                    let path = self.settings.recent.remove(0);
                    self.open_paths(vec![path], w, cx);
                }
            }
            "CLEAN_RECENT_FILE_LIST" => self.settings.recent.clear(),
            "OPEN_ALL_RECENT_FILE" => {
                let paths = self.settings.recent.drain(..).rev().collect();
                self.open_paths(paths, w, cx);
            }
            "FILE_EXIT" if self.dialog == "language" || self.workspace.udl.docked && self.dialog.is_empty() => {
                self.close_language(true, w, cx)
            }
            "FILE_EXIT" => {
                if self.dialog.is_empty() {
                    self.close(id, w, cx)
                } else {
                    self.cancel(w, cx)
                }
            }
            _ if id.starts_with("FILE_CLOSE") => self.close(id, w, cx),
            "FILE_SAVESESSION" | "FILE_LOADSESSION" => self.session(id, w, cx),
            "FILE_PRINT" | "FILE_PRINTNOW" => self.print_document(id == "FILE_PRINTNOW", w, cx),
            "FILE_OPEN_FOLDER"
            | "FILE_OPEN_DEFAULT_VIEWER"
            | "FILE_OPEN_CMD"
            | "FILE_OPEN_POWERSHELL"
            | "VIEW_GOTO_NEW_INSTANCE"
            | "VIEW_LOAD_IN_NEW_INSTANCE" => self.external(id, w, cx),
            "SPLIT_LEFT" | "SPLIT_RIGHT" => self.rotate_split(id == "SPLIT_RIGHT", cx),
            "PIN" => self.pin_tab(self.active, w, cx),
            "FOCUS_ON_FOUND_RESULTS" => self.toggle_result_focus(w, cx),
            _ if id.starts_with("DOCLIST_") => self.list_command(id, w, cx),
            _ if id.starts_with("OUTLINE_") => self.outline_command(id, w, cx),
            _ if id.starts_with("BROWSER_") => self.browser_command(id, w, cx),
            _ if id.starts_with("PROJECT_") => self.project_command(id, w, cx),
            _ if id.starts_with("FINDER_") => self.finder_command(id, w, cx),
            "EDIT_CLIPBOARDHISTORY_PANEL"
            | "EDIT_CHAR_PANEL"
            | "VIEW_DOC_MAP"
            | "VIEW_FUNC_LIST"
            | "VIEW_DOCLIST"
            | "VIEW_FILEBROWSER"
            | "VIEW_PROJECT_PANEL_1"
            | "VIEW_PROJECT_PANEL_2"
            | "VIEW_PROJECT_PANEL_3" => self.panel(id, w, cx),
            "WINDOW_WINDOWS" => self.open_windows(w, cx),
            "WINDOW_COPY_NAME" | "WINDOW_COPY_PATH" => self.windows_action(id, w, cx),
            _ if id.starts_with("EDIT_") => self.edit(&id[5..], w, cx),
            _ if id.starts_with("SEARCH_") => self.search(&id[7..], w, cx),
            _ if id.starts_with("VIEW_IN_") => self.external(id, w, cx),
            _ if id.starts_with("VIEW_") || id.starts_with("WINDOW_SORT_") => self.view(id, w, cx),
            _ if id.starts_with("FORMAT_") => self.format(&id[7..], w, cx),
            "LANG_UDLCOLLECTION_PROJECT_SITE" => {
                cx.open_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/master/docs/languages.md"))
            }
            "LANG_OPENUDLDIR" | "SETTING_OPENPLUGINSDIR" => {
                let dir =
                    platform::config().join(if id.starts_with("LANG") { "userDefineLangs" } else { "plugins" });
                self.work(
                    w,
                    cx,
                    move || {
                        std::fs::create_dir_all(&dir)?;
                        Ok(dir)
                    },
                    |_, dir, _, cx| cx.open_with_system(&dir),
                )
            }
            "LANG_USER_DLG" => self.open_language(w, cx),
            _ if id.starts_with("LANG_") => self.language(&id[5..], cx),
            "SETTING_PREFERENCE" => self.open_form(false, w, cx),
            "LANGSTYLE_CONFIG_DLG" => self.open_form(true, w, cx),
            "SETTING_SHORTCUT_MAPPER_MACRO" => self.open_mapper(1, w, cx),
            "SETTING_SHORTCUT_MAPPER_RUN" => self.open_mapper(2, w, cx),
            "SETTING_SHORTCUT_MAPPER" => self.open_mapper(0, w, cx),
            "SETTING_IMPORTPLUGIN" => self.import_commands(w, cx),
            "SETTING_EDITCONTEXTMENU" => self.edit_context(w, cx),
            "SETTING_IMPORTSTYLETHEMES" => self.import_theme(w, cx),
            "CONFUPDATERPROXY" => self.prompt("proxy", &[&self.settings.proxy.clone()], w, cx),
            "EXECUTE_VALIDATE_SHORTCUTSXML" => self.validate_shortcuts(w, cx),
            "UPDATE_RUSTPAD" => self.updates(true, w, cx),
            "PROJECTPAGE" | "HOMESWEETHOME" => cx.open_url(env!("CARGO_PKG_REPOSITORY")),
            "ONLINEDOCUMENT" => cx.open_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/master/docs/manual.md")),
            "FORUM" => cx.open_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues")),
            "ABOUT" => {
                self.alert(format!("Rustpad++ v{}\nCross-platform text editor", env!("CARGO_PKG_VERSION")), cx)
            }
            "DEBUGINFO" => self.alert(
                format!(
                    "Rustpad++ {}\n{} / {}\n{}",
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                    platform::config().display()
                ),
                cx,
            ),
            "CMDLINEARGUMENTS" => self.alert(crate::app::arguments::HELP, cx),
            "EXECUTE" => self.open_run(w, cx),
            _ if id.starts_with("MACRO_") => self.macro_action(id, w, cx),
            _ if id.starts_with("TOOL_") => self.hash(id, w, cx),
            _ => self.unsupported(id, cx),
        }
    }
    pub fn unsupported(&mut self, id: &str, cx: &mut Context<Self>) {
        let label = catalog::command(id).map_or(id, |m| &m.label);
        self.alert(format!("{label} is not available in this build."), cx)
    }
    pub fn launch(&self, mut command: Command, w: &mut Window, cx: &mut Context<Self>) {
        self.work(
            w,
            cx,
            move || {
                let mut process = command.spawn()?;
                std::thread::spawn(move || process.wait());
                Ok(())
            },
            |_, (), _, _| {},
        )
    }
}
