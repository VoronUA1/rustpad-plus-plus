use super::*;
use crate::foundation::{catalog, platform};
use anyhow::{Context as _, ensure};
use std::{fs, path::Path};

fn stamp(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|m| m.modified()).ok()
}

impl Pad {
    pub fn save(&mut self, mode: &str, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.doc().id;
        if self.workspace.launch.forbid_save {
            self.cancel(w, cx);
            return;
        }
        if self.doc().saving {
            return;
        }
        let old = self.doc().path.clone();
        let name = self.doc().name.clone();
        if mode == "FILE_RENAME" && old.is_none() {
            self.workspace.rename_tab = id;
            return self.prompt("rename_tab", &[&name], w, cx);
        }
        let text = self.input().read(cx).value();
        let format = self.doc().format.clone();
        let modified = self.doc().modified;
        let copy = mode == "FILE_SAVECOPYAS";
        let rename = mode == "FILE_RENAME";
        let ask = mode != "FILE_SAVE" || old.is_none();
        if self.doc().locked() && !ask {
            self.cancel(w, cx);
            self.alert("Read-only document", cx);
            return;
        }
        self.current().saving = true;
        let snapshot = self.input().read(cx).text().clone();
        let epoch = self.current().changes.begin_save(&snapshot);
        let paths = self.docs.iter().filter(|d| d.id != id).filter_map(|d| d.path.clone()).collect::<Vec<_>>();
        let options = self.settings.clone();
        let data = text.clone();
        let output = format.clone();
        let job = move || -> anyhow::Result<Option<(PathBuf, Option<SystemTime>)>> {
            let path = if ask {
                let mut dialog = rfd::FileDialog::new().set_file_name(name);
                if let Some(parent) = options.start_folder(old.as_deref()) {
                    dialog = dialog.set_directory(parent)
                }
                let Some(path) = dialog.save_file() else { return Ok(None) };
                path
            } else {
                old.clone().context("Missing file name")?
            };
            let path = path.canonicalize().unwrap_or(path);
            ensure!(!paths.contains(&path), "File is open in another tab");
            if !ask || old.as_ref().is_some_and(|p| p == &path || p.canonicalize().is_ok_and(|old| old == path)) {
                ensure!(stamp(&path) == modified, "File changed on disk. Reload or save as a different file.");
            }
            if rename {
                let source = old.context("Save the document before renaming it")?;
                ensure!(!path.exists(), "Destination already exists");
                ensure!(stamp(&source) == modified, "File changed on disk");
                fs::rename(source, &path)?;
            } else {
                let bytes = output.encode(&data)?;
                crate::foundation::session::backup_on_save(&path, &options)?;
                platform::write(&path, &bytes)?
            }
            let path = path.canonicalize().unwrap_or(path);
            let time = stamp(&path);
            Ok(Some((path, time)))
        };
        self.work(
            w,
            cx,
            move || Ok(job()),
            move |pad, result, w, cx| {
                let Some(idx) = pad.docs.iter().position(|d| d.id == id) else { return };
                pad.docs[idx].saving = false;
                pad.docs[idx].changes.finish_save();
                match result {
                    Ok(Some((path, time))) if !copy => {
                        let d = &mut pad.docs[idx];
                        if !rename && let Some(previous) = d.path.as_ref().filter(|p| *p != &path) {
                            pad.settings.remember_closed(previous.clone());
                        }
                        if !rename {
                            d.dirty = d.input.read(cx).value() != text;
                            d.changes.saved(epoch);
                            d.saved = text;
                            d.original = format;
                        }
                        d.modified = time;
                        d.external = None;
                        if d.path.as_ref() != Some(&path) {
                            if !rename {
                                d.file_readonly = false;
                            }
                            d.renamed = false;
                            d.name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            d.language = pad.settings.detect_language(&pad.workspace.languages, &path, pad.dark);
                            for editor in d.editors() {
                                editor.update(cx, |input, cx| {
                                    input.set_tab_size(pad.settings.tab_size(&d.language), cx);
                                    input.set_highlighter(catalog::syntax(&d.language), cx)
                                });
                            }
                            d.path = Some(path.clone());
                        }
                        pad.recovery.changed = true;
                        pad.opened_path(&path);
                        pad.checkpoint(w, cx);
                        if pad.closing.front() == Some(&id) {
                            pad.advance(false, w, cx)
                        } else if pad.save_queue.front() == Some(&id) {
                            pad.save_next(w, cx)
                        }
                    }
                    Err(e) => {
                        pad.cancel(w, cx);
                        pad.alert(format!("{e:#}"), cx)
                    }
                    Ok(None) => pad.cancel(w, cx),
                    _ => {}
                }
            },
        )
    }
    pub fn save_next(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.save_queue.pop_front();
        if let Some(idx) = self.save_queue.front().and_then(|id| self.docs.iter().position(|d| d.id == *id)) {
            self.select(idx, w, cx);
            self.save("FILE_SAVE", w, cx)
        } else {
            self.finish_save_all(w, cx);
            self.resume_windows(w, cx)
        }
    }

    pub fn watch(&self, w: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        w.spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
                if cx
                    .update(|w, cx| {
                        weak.update(cx, |pad, cx| {
                            pad.recovery.elapsed += 1;
                            if pad.recovery.elapsed >= pad.settings.backup_seconds {
                                pad.recovery.elapsed = 0;
                                pad.checkpoint(w, cx)
                            }
                            pad.check_disk(w, cx);
                            pad.check_folders(w, cx);
                        })
                    })
                    .ok()
                    .and_then(Result::ok)
                    .is_none()
                {
                    break;
                }
            }
        })
        .detach()
    }
}
