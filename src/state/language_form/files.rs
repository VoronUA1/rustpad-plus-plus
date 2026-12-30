use super::*;
use crate::foundation::{
    platform,
    udl::{export, parse},
};
use anyhow::ensure;

impl Pad {
    fn finish_language(&mut self, exit: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.udl.docked = false;
        self.workspace.udl.dirty = false;
        self.workspace.udl.inputs.clear();
        self.workspace.udl.style.clear();
        self.workspace.udl.prompt.clear();
        self.dialog.clear();
        self.focus(w, cx);
        if exit {
            self.dispatch("FILE_EXIT", w, cx)
        }
    }

    pub fn close_language(&mut self, exit: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.udl.busy {
            return;
        }
        if !self.workspace.udl.dirty {
            return self.finish_language(exit, w, cx);
        }
        let save = match self.workspace.languages.save() {
            Ok(save) => save,
            Err(error) => {
                self.workspace.udl.error = error.to_string();
                cx.notify();
                return;
            }
        };
        self.workspace.udl.busy = true;
        self.work(
            w,
            cx,
            move || Ok(save.write()),
            move |pad, result, w, cx| {
                pad.workspace.udl.busy = false;
                match result {
                    Ok(text) => {
                        pad.workspace.languages.saved(text);
                        pad.finish_language(exit, w, cx)
                    }
                    Err(error) => pad.workspace.udl.error = error.to_string(),
                }
            },
        )
    }

    pub(super) fn transfer_language(&mut self, import: bool, w: &mut Window, cx: &mut Context<Self>) {
        let lang = self.selected_language().clone();
        self.workspace.udl.busy = true;
        let job = move || -> anyhow::Result<Vec<Language>> {
            let picker = rfd::FileDialog::new().add_filter("XML", &["xml"]);
            if import {
                if let Some(path) = picker.pick_file() {
                    return parse(&std::fs::read_to_string(path)?);
                }
            } else {
                ensure!(!lang.name.is_empty(), "Save the language before exporting");
                if let Some(path) = picker.set_file_name("language.xml").save_file() {
                    platform::write(&path, export(&[lang]).as_bytes())?
                }
            }
            Ok(vec![])
        };
        self.work(
            w,
            cx,
            move || Ok(job()),
            |pad, result, w, cx| {
                pad.workspace.udl.busy = false;
                match result {
                    Err(error) => pad.workspace.udl.error = error.to_string(),
                    Ok(languages) if !languages.is_empty() => {
                        let list = &mut pad.workspace.languages.languages;
                        let mut names =
                            list.iter().map(|l| l.name.to_lowercase()).collect::<std::collections::BTreeSet<_>>();
                        if languages.iter().any(|l| !names.insert(l.name.to_lowercase())) {
                            pad.workspace.udl.error = pad.settings.tr("Choose a unique language name.").into();
                            return;
                        }
                        pad.workspace.udl.selected = list.len() + 1;
                        pad.workspace.udl.dirty = true;
                        list.extend(languages);
                        pad.language_fields(w, cx);
                    }
                    _ => {}
                }
            },
        )
    }
}
