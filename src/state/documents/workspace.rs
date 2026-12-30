use super::*;
use crate::foundation::platform;
use std::{fs, process::Command};

impl Pad {
    pub fn panel(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(id, dock::MAP | dock::FUNCTIONS) {
            return self.dock_panel(id, w, cx);
        }
        self.workspace.browser.stop();
        if self.workspace.panel == id {
            self.workspace.panel.clear();
            self.focus(w, cx);
            return;
        }
        self.workspace.panel = id.into();
        if self.project_index().is_some() {
            self.projects.available = true;
            self.projects.focus.focus(w, cx);
        }
        if id == "VIEW_DOCLIST" {
            self.projects.focus.focus(w, cx);
        }
        if id == "VIEW_FILEBROWSER" {
            self.projects.focus.focus(w, cx);
            self.read_folders(false, w, cx);
        }
    }

    pub fn document_extension(&self, id: &str) -> Option<&str> {
        self.settings
            .values
            .get(id)
            .map(|s| s.trim().trim_start_matches('.'))
            .filter(|s| !s.is_empty() && s.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-')))
    }

    pub(super) fn dispatch_file_types(
        &mut self,
        paths: Vec<PathBuf>,
        from_session: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<PathBuf> {
        let mut documents = vec![];
        let mut workspace = None;
        for path in paths {
            let matches = |key| {
                path.extension()
                    .and_then(|e| e.to_str())
                    .zip(self.document_extension(key))
                    .is_some_and(|(ext, defined)| ext.eq_ignore_ascii_case(defined))
            };
            if matches("EDIT_SESSIONFILEEXT") {
                if !from_session {
                    self.load_session_path(Some(path), w, cx);
                }
            } else if matches("EDIT_WORKSPACEFILEEXT") {
                if !from_session {
                    workspace = Some(path);
                }
            } else {
                documents.push(path);
            }
        }
        if let Some(path) = workspace {
            self.open_workspace_file(path, w, cx);
        }
        documents
    }

    pub fn session(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if id == "FILE_SAVESESSION" {
            let name = format!("session.{}", self.document_extension("EDIT_SESSIONFILEEXT").unwrap_or("xml"));
            let paths: Vec<_> = self.docs.iter().filter_map(|d| d.path.clone()).collect();
            let layout = self.session_layout(cx);
            self.work(
                w,
                cx,
                move || {
                    if let Some(path) = rfd::FileDialog::new().set_file_name(name).save_file() {
                        if path.extension().is_some_and(|ext| ext == "json") {
                            platform::write(&path, &serde_json::to_vec_pretty(&paths)?)?
                        } else {
                            platform::write(&path, layout.xml().as_bytes())?
                        }
                    }
                    Ok(())
                },
                |_, (), _, _| {},
            )
        } else {
            self.load_session_path(None, w, cx);
        }
    }

    fn load_session_path(&mut self, path: Option<PathBuf>, w: &mut Window, cx: &mut Context<Self>) {
        self.work(
            w,
            cx,
            move || {
                let Some(path) = path.or_else(|| rfd::FileDialog::new().pick_file()) else { return Ok(None) };
                crate::foundation::session_file::SessionFile::load(&path).map(Some)
            },
            |pad, file, w, cx| {
                let Some(file) = file else { return };
                let empty = pad.docs.len() == 1 && pad.doc().path.is_none() && !pad.doc().changed();
                if !empty
                    && (pad.settings.enabled("SESSIONININST_RADIO") || pad.settings.enabled("MULTIINST_RADIO"))
                {
                    match std::env::current_exe() {
                        Ok(exe) => {
                            let mut cmd = Command::new(exe);
                            cmd.args(["-multiInst", "-nosession", "-openSession"]).arg(&file.path);
                            pad.launch(cmd, w, cx);
                        }
                        Err(error) => pad.alert(error, cx),
                    }
                    return;
                }
                let paths = file.paths.clone();
                let options = crate::app::arguments::OpenOptions {
                    active: file.active.clone(),
                    session: Some(file),
                    ..Default::default()
                };
                pad.open_arguments(paths, options, w, cx)
            },
        )
    }

    pub fn system_readonly(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        self.work(
            w,
            cx,
            move || {
                let mut permissions = path.metadata()?.permissions();
                let readonly = !permissions.readonly();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    permissions.set_mode(if readonly {
                        permissions.mode() & !0o222
                    } else {
                        permissions.mode() | 0o200
                    });
                }
                #[cfg(not(unix))]
                permissions.set_readonly(readonly);
                fs::set_permissions(&path, permissions)?;
                Ok((path, readonly))
            },
            |pad, (path, readonly), _, _| {
                if let Some(doc) = pad.docs.iter_mut().find(|d| d.path.as_ref() == Some(&path)) {
                    doc.file_readonly = readonly
                }
            },
        )
    }

    pub fn terminal(&self, dir: &std::path::Path, cmd: bool, w: &mut Window, cx: &mut Context<Self>) {
        let program = if cfg!(windows) {
            if cmd { "cmd.exe" } else { "powershell.exe" }
        } else if cfg!(target_os = "macos") {
            "open"
        } else {
            "x-terminal-emulator"
        };
        let mut terminal = Command::new(program);
        if cfg!(target_os = "macos") {
            terminal.args(["-a", "Terminal"]).arg(dir);
        }
        terminal.current_dir(dir);
        self.launch(terminal, w, cx)
    }
    pub fn external(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.doc().path.clone() else {
            self.alert("Save the document first.", cx);
            return;
        };
        let Some(dir) = path.parent() else { return };
        let mut cmd = match id {
            "FILE_OPEN_FOLDER" => return cx.open_with_system(dir),
            "FILE_OPEN_DEFAULT_VIEWER" => return cx.open_with_system(&path),
            "FILE_OPEN_CMD" | "FILE_OPEN_POWERSHELL" => return self.terminal(dir, id == "FILE_OPEN_CMD", w, cx),
            "VIEW_GOTO_NEW_INSTANCE" | "VIEW_LOAD_IN_NEW_INSTANCE" => {
                let Ok(exe) = std::env::current_exe() else { return };
                let mut cmd = Command::new(exe);
                cmd.arg("-multiInst");
                cmd
            }
            "VIEW_IN_IE" => Command::new("iexplore"),
            "VIEW_IN_CHROME" => Command::new(if cfg!(windows) { "chrome" } else { "google-chrome" }),
            "VIEW_IN_EDGE" => Command::new("msedge"),
            _ => Command::new("firefox"),
        };
        cmd.arg(path);
        self.launch(cmd, w, cx)
    }
}
