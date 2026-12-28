use super::*;
use crate::foundation::platform;
use std::{fs, process::Command};

impl Pad {
    pub fn panel(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.panel == id {
            self.workspace.panel.clear();
            return;
        }
        self.workspace.panel = id.into();
        if (id == "VIEW_FILEBROWSER" || id.starts_with("VIEW_PROJECT")) && self.workspace.folder.is_none() {
            if let Some(dir) = self.doc().path.as_ref().and_then(|p| p.parent()) {
                self.folder(dir.to_owned(), w, cx)
            } else {
                self.dispatch("FILE_OPENFOLDERASWORKSPACE", w, cx)
            }
        }
    }

    pub fn folder(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.folder = Some(path.clone());
        if !self.workspace.panel.starts_with("VIEW_PROJECT") {
            self.workspace.panel = "VIEW_FILEBROWSER".into()
        }
        self.work(
            w,
            cx,
            move || {
                let mut files = fs::read_dir(&path)?
                    .flatten()
                    .map(|e| (e.path(), e.file_type().is_ok_and(|t| t.is_dir())))
                    .collect::<Vec<_>>();
                files.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                if let Some(parent) = path.parent() {
                    files.insert(0, (parent.to_owned(), true))
                }
                Ok((path, files))
            },
            |pad, (path, files), _, _| {
                if pad.workspace.folder.as_ref() == Some(&path) {
                    pad.workspace.entries = files
                }
            },
        )
    }

    pub fn session(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if id == "FILE_SAVESESSION" {
            let paths: Vec<_> = self.docs.iter().filter_map(|d| d.path.clone()).collect();
            let active = paths.iter().position(|p| Some(p) == self.doc().path.as_ref()).unwrap_or_default();
            self.work(
                w,
                cx,
                move || {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("session.xml").save_file() {
                        if path.extension().is_some_and(|ext| ext == "json") {
                            platform::write(&path, &serde_json::to_vec_pretty(&paths)?)?
                        } else {
                            platform::write(&path, crate::foundation::xml::session(&paths, active).as_bytes())?
                        }
                    }
                    Ok(())
                },
                |_, (), _, _| {},
            )
        } else {
            self.work(
                w,
                cx,
                || {
                    let Some(path) = rfd::FileDialog::new().pick_file() else { return Ok(None) };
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
                    doc.readonly = readonly
                }
            },
        )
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
            "FILE_OPEN_CMD" | "FILE_OPEN_POWERSHELL" => {
                let program = if cfg!(windows) {
                    if id.ends_with("CMD") { "cmd.exe" } else { "powershell.exe" }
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
                return self.launch(terminal, w, cx);
            }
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
    pub fn go_hit(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(hit) = self.workspace.results.get(index) else { return };
        let path = hit.path.clone();
        let row = hit.row;
        self.workspace.hit = index;
        if let Some(idx) = self.docs.iter().position(|d| d.path.as_ref() == Some(&path) || d.title() == path) {
            self.select(idx, w, cx);
            self.goto(row, cx)
        } else {
            self.work(
                w,
                cx,
                move || {
                    let modified = path.metadata()?.modified().ok();
                    let (text, format) = crate::editor::encoding::decode(&fs::read(&path)?, None)?;
                    Ok((path, text, format, modified))
                },
                move |pad, (path, text, format, time), w, cx| {
                    pad.add(Some(path), text, format, time, w, cx);
                    pad.goto(row, cx)
                },
            )
        }
    }
}
