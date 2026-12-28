use super::*;
use crate::foundation::{catalog, platform, xml};
use anyhow::{Context as _, ensure};
use std::fs;

impl Pad {
    pub fn update_config(&self) -> UpdateConfig {
        UpdateConfig { proxy: self.settings.proxy.clone(), ..Default::default() }
    }
    pub fn save_proxy(&mut self, value: &str, cx: &mut Context<Self>) {
        if !value.is_empty()
            && !url::Url::parse(value).is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.host().is_some()
            })
        {
            self.alert("Enter an HTTP proxy URL without credentials.", cx);
            return;
        }
        self.settings.proxy = value.into()
    }
    pub fn import_theme(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.work(
            w,
            cx,
            || {
                let Some(path) = rfd::FileDialog::new().add_filter("Style theme", &["xml"]).pick_file() else {
                    return Ok(None);
                };
                Ok(Some(xml::theme(&fs::read_to_string(path)?)?))
            },
            |pad, colors, w, cx| {
                if let Some(colors) = colors {
                    pad.settings.preset = "Imported".into();
                    pad.settings.colors = colors;
                    pad.theme(w, cx)
                }
            },
        )
    }

    pub fn validate_shortcuts(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.work(
            w,
            cx,
            || {
                let path = platform::config().join("shortcuts.xml");
                let Some(path) = path
                    .is_file()
                    .then_some(path)
                    .or_else(|| rfd::FileDialog::new().add_filter("Shortcuts", &["xml"]).pick_file())
                else {
                    return Ok(None);
                };
                Ok(Some(xml::shortcuts(&fs::read_to_string(path)?)?))
            },
            |pad, count, _, cx| {
                if let Some(count) = count {
                    pad.alert(format!("Validated {count} shortcuts."), cx)
                }
            },
        )
    }

    pub fn edit_context(&self, w: &mut Window, cx: &mut Context<Self>) {
        let current = self.settings.context.clone();
        self.work(
            w,
            cx,
            move || {
                let dir = platform::config();
                fs::create_dir_all(&dir)?;
                let file = dir.join("contextMenu.json");
                if !file.exists() {
                    platform::write(&file, &serde_json::to_vec_pretty(&current)?)?
                }
                Ok(vec![file])
            },
            Self::open_paths,
        )
    }

    pub fn import_commands(&self, w: &mut Window, cx: &mut Context<Self>) {
        self.work(
            w,
            cx,
            || {
                let Some(path) = rfd::FileDialog::new().add_filter("Rustpad++ commands", &["json"]).pick_file()
                else {
                    return Ok(None);
                };
                let data = fs::read(path)?;
                let commands: std::collections::BTreeMap<String, Vec<String>> = serde_json::from_slice(&data)?;
                ensure!(!commands.is_empty(), "No commands found");
                for (name, steps) in &commands {
                    ensure!(!name.trim().is_empty() && !steps.is_empty(), "Missing command name or steps");
                    for step in steps {
                        if step.starts_with("insert:") {
                            continue;
                        }
                        ensure!(step.starts_with("EDIT_"), "Only editor commands can be imported");
                        catalog::command(step).context("Unknown command")?;
                    }
                }
                Ok(Some(commands))
            },
            |pad, commands, _, _| {
                if let Some(commands) = commands {
                    pad.settings.plugins.extend(commands)
                }
            },
        )
    }
}
use crate::updates::UpdateConfig;
