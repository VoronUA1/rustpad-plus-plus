use super::*;
use crate::{
    editor::encoding,
    foundation::{catalog, platform},
};
use anyhow::{Context as _, ensure};
use std::{fs, path::Path};

type Loaded = (PathBuf, String, Format, Option<SystemTime>);

fn stamp(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|m| m.modified()).ok()
}
fn load(path: PathBuf) -> anyhow::Result<Loaded> {
    let path = path.canonicalize().with_context(|| path.display().to_string())?;
    let modified = stamp(&path);
    let (text, format) = encoding::decode(&fs::read(&path)?, None)?;
    Ok((path, text, format, modified))
}

impl Pad {
    pub fn recent(&mut self, path: PathBuf) {
        self.settings.recent.retain(|p| p != &path);
        self.settings.recent.insert(0, path);
        if let Some(parent) = self.settings.recent[0].parent() {
            self.settings.values.insert("last_directory".into(), platform::display(parent));
        }
        self.settings.recent.truncate(self.settings.number("EDIT_MAXNBFILEVAL", 10).min(30));
    }
    pub fn open_paths(&mut self, paths: Vec<PathBuf>, w: &mut Window, cx: &mut Context<Self>) {
        self.open_arguments(paths, Default::default(), w, cx)
    }
    pub fn open_arguments(
        &mut self,
        paths: Vec<PathBuf>,
        options: crate::app::arguments::OpenOptions,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let expand = self.settings.enabled("OPENSAVEDIR_CHECK_DROPFOLDEROPENFILES");
        self.work(
            w,
            cx,
            move || {
                let mut files = Vec::new();
                let mut dirs = Vec::new();
                for path in paths {
                    if expand && path.is_dir() {
                        for entry in fs::read_dir(path)? {
                            let entry = entry?;
                            if entry.file_type()?.is_file() {
                                files.push(load(entry.path()))
                            }
                        }
                    } else if path.is_dir() {
                        dirs.push(path)
                    } else {
                        files.push(load(path))
                    }
                }
                Ok((files, dirs))
            },
            move |pad, (files, dirs), w, cx| {
                for dir in dirs {
                    pad.folder(dir, w, cx)
                }
                let mut errors = vec![];
                for item in files {
                    match item {
                        Ok((path, text, format, modified)) => {
                            pad.recent(path.clone());
                            if let Some(i) = pad.docs.iter().position(|doc| doc.path.as_ref() == Some(&path)) {
                                pad.select(i, w, cx)
                            } else {
                                if pad.docs.len() == 1
                                    && pad.doc().id == 1
                                    && pad.doc().path.is_none()
                                    && !pad.doc().changed()
                                    && pad.doc().saved.is_empty()
                                    && !pad.doc().pinned
                                {
                                    pad.docs.clear();
                                    pad.untitled = 0;
                                }
                                pad.add(Some(path), text, format, modified, w, cx)
                            }
                            pad.current().readonly |= options.readonly;
                            if options.monitor && !pad.doc().changed() {
                                pad.current().monitoring = true
                            }
                            if let Some(language) = &options.language {
                                pad.language(language, cx)
                            }
                            if let Some(pos) = options.offset(&pad.input().read(cx).value()) {
                                pad.highlight(pos..pos, cx)
                            }
                        }
                        Err(e) => errors.push(format!("{e:#}")),
                    }
                }
                if let Some(active) = options.active
                    && let Some(index) = pad.docs.iter().position(|doc| doc.path.as_ref() == Some(&active))
                {
                    pad.select(index, w, cx);
                }
                if errors.is_empty()
                    && !pad.exiting
                    && !pad.waiting
                    && pad.settings.enabled("SESSIONININST_RADIO")
                    && let Some(file) = options.session.filter(|session| session.writable)
                {
                    pad.recovery.linked = Some(file);
                }
                if !errors.is_empty() {
                    pad.alert(errors.join("\n"), cx)
                }
            },
        )
    }
    pub fn save(&mut self, mode: &str, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.doc().id;
        if self.doc().saving {
            return;
        }
        let old = self.doc().path.clone();
        let name = self.doc().name.clone();
        let text = self.input().read(cx).value();
        let format = self.doc().format.clone();
        let modified = self.doc().modified;
        let copy = mode == "FILE_SAVECOPYAS";
        let rename = mode == "FILE_RENAME";
        let ask = mode != "FILE_SAVE" || old.is_none();
        if (self.doc().readonly || self.doc().monitoring) && !ask {
            self.cancel(w, cx);
            self.alert("Read-only document", cx);
            return;
        }
        self.current().saving = true;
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
                match result {
                    Ok(Some((path, time))) if !copy => {
                        let d = &mut pad.docs[idx];
                        if !rename {
                            d.dirty = d.input.read(cx).value() != text;
                            d.saved = text;
                            d.original = format;
                        }
                        d.modified = time;
                        if d.path.as_ref() != Some(&path) {
                            d.name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            d.language = catalog::detect(&path);
                            d.input
                                .update(cx, |input, cx| input.set_highlighter(catalog::syntax(&d.language), cx));
                            d.path = Some(path.clone());
                        }
                        pad.recovery.changed = true;
                        pad.recent(path);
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
        }
    }

    pub fn reload(&mut self, watch: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.doc().path.clone() else { return };
        let id = self.doc().id;
        let old = self.input().read(cx).value();
        let time = self.doc().modified;
        self.work(
            w,
            cx,
            move || {
                if watch && stamp(&path) == time {
                    return Ok(None);
                }
                load(path).map(Some)
            },
            move |pad, result, w, cx| {
                let Some((path, text, format, time)) = result else { return };
                if let Some(d) = pad.docs.iter_mut().find(|d| d.id == id && d.path.as_ref() == Some(&path))
                    && d.input.read(cx).value() == old
                    && !d.saving
                    && (!watch || d.monitoring && !d.changed())
                {
                    d.saved = text.into();
                    d.modified = time;
                    d.format = format.clone();
                    d.original = format;
                    d.dirty = false;
                    d.input.update(cx, |input, cx| {
                        input.set_value(d.saved.clone(), w, cx);
                        let pos = if watch { d.saved.len() } else { 0 };
                        input.set_selected_range(pos..pos, cx)
                    });
                }
            },
        )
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
                            if pad.doc().monitoring
                                && !pad.doc().changed()
                                && !pad.doc().saving
                                && pad.dialog.is_empty()
                            {
                                pad.reload(true, w, cx)
                            }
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
