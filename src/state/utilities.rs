use super::*;
use crate::{
    editor::tools,
    updates::{self, UpdateCheckResult},
};
use std::fs;

impl Pad {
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
            if self.dialog == "confirm_folder" && choice == "cancel" {
                self.folder_job.cancel();
            }
            return;
        }
        if self.dialog == "run" {
            return self.run_action(choice, w, cx);
        }
        if self.dialog == "keys" {
            return self.mapper_action(choice, w, cx);
        }
        let dialog = self.dialog.clone();
        if dialog == "confirm_folder" && choice == "ok" {
            self.replace_folder(w, cx);
            return;
        }
        if choice == "cancel" {
            self.cancel(w, cx);
            return;
        }
        if dialog == "cloud_exit" && choice == "yes" {
            cx.quit();
            return;
        }
        if dialog == "save_all" {
            return self.confirm_save_all(choice, w, cx);
        }
        if dialog == "open_link" {
            if choice == "ok"
                && let Some(url) = self.workspace.link_target.take()
            {
                cx.open_url(&url);
            }
            return self.cancel(w, cx);
        }
        if dialog == "rename_tab" {
            return self.rename_draft(w, cx);
        }
        if dialog.starts_with("project_") {
            return self.project_answer(choice, w, cx);
        }
        if dialog == "range" {
            self.find_character(w, cx);
            return;
        }
        if dialog == "column" {
            self.apply_column(w, cx);
            return;
        }
        if dialog == "repeat" {
            return self.repeat_macro(w, cx);
        }
        if dialog == "goto" {
            self.jump(w, cx);
            return;
        }
        if dialog == "refine" {
            self.refine_results(w, cx);
            return;
        }
        if matches!(dialog.as_str(), "FIND" | "FINDINFILES" | "REPLACE" | "MARK") {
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
            "external" if choice == "yes" => self.reload(w, cx),
            "missing" if choice == "no" => {
                self.current().external = None;
                self.close("FILE_CLOSE", w, cx)
            }
            "FILE_RELOAD" => self.reload(w, cx),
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
            "proxy" => self.save_proxy(&value, cx),
            "engine" => {
                if value.starts_with("https://") {
                    self.settings.search_url = value
                }
            }
            "settings" | "style" => self.accept_form(w, cx),
            "update" => self.install(w, cx),
            _ if dialog.starts_with("TOOL_") => {
                let hash = tools::digest(&dialog, value.as_bytes());
                self.copy(hash.clone(), cx);
                self.alert(hash, cx)
            }
            _ => {}
        }
    }
}
