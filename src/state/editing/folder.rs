use super::*;
use crate::editor::search::{OpenFile, OpenFiles};

impl Pad {
    pub(super) fn open_search_files(&self, cx: &App) -> OpenFiles {
        let disk = self.settings.enabled("CHECK_FIF_IGNOREOPENEDFILES");
        self.docs
            .iter()
            .filter_map(|d| {
                Some((
                    d.path.clone()?,
                    OpenFile {
                        id: d.id,
                        value: if disk { d.saved.clone() } else { d.input.read(cx).value() },
                        modified: d.modified,
                        protected: !disk && d.changed() || d.locked() || d.saving || d.external.is_some(),
                    },
                ))
            })
            .collect()
    }

    pub(super) fn confirm_folder(&mut self, cx: &mut Context<Self>) {
        if self.workspace.launch.forbid_save {
            self.message = self.settings.tr("Read-only").into();
            return;
        }
        let q = &self.query;
        if self.projects.searching && !self.projects.search.contains(&true) {
            self.message = self.settings.tr("Select a project panel.").into();
            return;
        }
        if !self.projects.searching && q.directory.trim().is_empty() {
            self.message = self.settings.tr("Choose a search directory.").into();
            return;
        }
        self.search_generation += 1;
        self.dialog = "confirm_folder".into();
        let filter = if q.filter.trim().is_empty() { "*.*" } else { &q.filter };
        self.message = format!(
            "{}\n\n{}\n{}\n\n{}",
            self.settings.tr("Replace all occurrences in these files?"),
            if self.projects.searching {
                self.projects
                    .search
                    .iter()
                    .enumerate()
                    .filter(|(_, on)| **on)
                    .map(|(i, _)| self.settings.tr(&format!("Project Panel {}", i + 1)).to_owned())
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                q.directory.clone()
            },
            filter,
            if self.settings.enabled("CHECK_FIF_IGNOREOPENEDFILES") {
                self.settings.tr("Replace text on disk and keep open drafts unchanged.")
            } else {
                self.settings.tr("Files with unsaved changes will be skipped.")
            }
        );
        cx.notify();
    }

    pub fn return_to_folder(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.dialog = "FINDINFILES".into();
        self.message.clear();
        self.fields[0].update(cx, |field, cx| field.focus(w, cx));
        cx.notify();
    }

    pub fn replace_folder(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.launch.forbid_save {
            return self.return_to_folder(w, cx);
        }
        let query = self.query.clone();
        let projects = self.project_sources();
        let open = self.open_search_files(cx);
        let settings = self.settings.clone();
        self.folder_job = Default::default();
        let stop = self.folder_job.clone();
        self.waiting = true;
        self.message = self.settings.tr("Replacing...").into();
        cx.notify();
        self.work(
            w,
            cx,
            move || Ok((query.replace_files(&open, &settings, &stop, projects), open)),
            |pad, (result, open), w, cx| {
                pad.waiting = false;
                pad.return_to_folder(w, cx);
                let summary = match result {
                    Ok(summary) => summary,
                    Err(error) => return pad.feedback(error, cx),
                };
                for (id, text, time) in summary.updates {
                    if let Some(d) = pad.docs.iter_mut().find(|d| d.id == id)
                        && let Some(previous) = d.path.as_ref().and_then(|p| open.get(p))
                        && !d.saving
                        && !d.changed()
                        && d.modified == previous.modified
                        && d.input.read(cx).value() == previous.value
                    {
                        d.saved = text.into();
                        d.modified = Some(time);
                        for editor in d.editors() {
                            editor.update(cx, |i, cx| {
                                let pos = d.saved.floor_char_boundary(i.cursor());
                                i.set_value(d.saved.clone(), w, cx);
                                i.set_selected_range(pos..pos, cx)
                            });
                        }
                        pad.recovery.changed = true;
                    }
                }
                pad.message = pad
                    .settings
                    .tr("Replacements {count} · Files {files} · Skipped {skipped}")
                    .replace("{count}", &summary.count.to_string())
                    .replace("{files}", &summary.files.to_string())
                    .replace("{skipped}", &summary.skipped.to_string());
                if pad.folder_job.cancelled() {
                    pad.message = format!("{} · {}", pad.settings.tr("Cancelled"), pad.message);
                }
                pad.checkpoint(w, cx);
            },
        );
    }
}
