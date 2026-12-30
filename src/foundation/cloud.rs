use super::{Settings, platform};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const FILE: &str = "rustpad-settings.json";
const FIELDS: &[&str] = &[
    "theme",
    "font",
    "size",
    "wrap",
    "indent",
    "numbers",
    "toolbar",
    "status",
    "tabs",
    "hard_tabs",
    "shortcuts",
    "context",
    "preset",
    "override_font",
    "override_size",
    "theme_colors",
    "colors",
    "date_format",
];

fn portable(group: &str, key: &str) -> bool {
    match group {
        "options"
            if matches!(
                key,
                "CHECK_REMEMBERSESSION"
                    | "CHECK_KEEPABSENTFILESINSESSION"
                    | "CHECK_UPDATESILENTLY"
                    | "CHECK_UPDATEGOTOEOF"
                    | "BACKUPDIR_RESTORESESSION_CHECK"
            ) =>
        {
            false
        }
        "options" => {
            key.ends_with("_CHECK")
                || key.starts_with("CHECK_")
                || key.starts_with("RADIO_")
                || key.starts_with("LANG_")
                || key.starts_with("AUTOC_")
                || key == "regexBackward4PowerUser"
        }
        "values" => {
            matches!(
                key,
                "COMBO_LOCALIZATION"
                    | "URISCHEMES_EDIT"
                    | "WORDCHAR_CUSTOM_EDIT"
                    | "EDIT_OPENDELIMITER"
                    | "EDIT_CLOSEDELIMITER"
                    | "EDIT_TABCOMPACTLABELLEN"
                    | "FILLFINDWHAT_THRESHOLD_EDIT"
                    | "EDIT_CUSTOMIZELENGTHVAL"
            ) || key.ends_with("_SLIDER")
                || key.starts_with("indent.")
                || key.starts_with("lexer.")
                || key.starts_with("MACHEDPAIR")
        }
        _ => false,
    }
}

fn selected(data: &mut Map<String, Value>) {
    data.retain(|key, _| FIELDS.contains(&key.as_str()) || matches!(key.as_str(), "options" | "values"));
    for group in ["options", "values"] {
        if let Some(items) = data.get_mut(group).and_then(Value::as_object_mut) {
            items.retain(|key, _| portable(group, key));
        }
    }
}

fn encode(settings: &Settings) -> Result<Vec<u8>> {
    let mut data = serde_json::to_value(settings)?;
    selected(data.as_object_mut().context("Invalid settings")?);
    Ok(serde_json::to_vec_pretty(&data)?)
}

fn merge(settings: &mut Settings, bytes: &[u8]) -> Result<()> {
    let mut incoming: Map<String, Value> = serde_json::from_slice(bytes)?;
    selected(&mut incoming);
    let mut data = serde_json::to_value(&*settings)?;
    for group in ["options", "values"] {
        if let Some(items) = incoming.remove(group) {
            let target = data[group].as_object_mut().context("Invalid local settings")?;
            target.retain(|key, _| !portable(group, key));
            target.extend(items.as_object().context("Invalid shared settings")?.clone());
        }
    }
    data.as_object_mut().context("Invalid local settings")?.extend(incoming);
    let mut merged: Settings = serde_json::from_value(data)?;
    merged.normalize();
    *settings = merged;
    Ok(())
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().context("Missing settings directory")?)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path)?;
    Ok(())
}

impl Settings {
    pub fn cloud_path(&self) -> Option<&Path> {
        if !self.enabled("WITHCLOUD_RADIO") {
            return None;
        }
        Some(Path::new(self.values.get("CLOUDPATH_EDIT").map_or("", String::as_str)))
    }

    pub fn resource_dir(&self, local: &Path) -> PathBuf {
        self.cloud_path().unwrap_or(local).to_owned()
    }
}

#[derive(Default)]
pub struct Profile {
    source: Option<(PathBuf, Vec<u8>, Vec<u8>)>,
    pub isolated: bool,
}

impl Profile {
    pub fn load(settings: &mut Settings) -> Result<Self> {
        let Some(dir) = settings.cloud_path() else { return Ok(Self::default()) };
        ensure!(dir.is_absolute() && dir.is_dir(), "Shared settings folder is unavailable");
        let path = dir.join(FILE);
        ensure!(!path.is_symlink(), "Invalid shared settings file");
        let bytes = fs::read(&path).context("Cannot read shared settings")?;
        merge(settings, &bytes)?;
        Ok(Self { source: Some((path, bytes, encode(settings)?)), isolated: false })
    }

    pub fn save(&mut self, local: &Path, settings: &Settings) -> Result<()> {
        if self.isolated {
            return Ok(());
        }
        let Some(dir) = settings.cloud_path() else { return Ok(()) };
        ensure!(dir.is_absolute() && dir.is_dir(), "Choose an existing settings folder.");
        let path = dir.join(FILE);
        ensure!(!path.is_symlink(), "Invalid shared settings file");
        if let Some((source, original, previous)) = &mut self.source
            && source == &path
        {
            let data = encode(settings)?;
            if *previous != data {
                ensure!(
                    fs::read(&path)? == *original,
                    "Shared settings changed on disk. Reload before saving changes."
                );
                platform::write(&path, &data)?;
                previous.clone_from(&data);
                *original = data;
            }
            return Ok(());
        }
        if path.try_exists()? {
            let mut check = settings.clone();
            merge(&mut check, &fs::read(&path)?)?;
            return Ok(());
        }
        for name in ["userDefineLang.xml", "rustpad-languages.xml"] {
            let from = local.join(name);
            let to = dir.join(name);
            if from.is_file() && !to.try_exists()? {
                create(&to, &fs::read(from)?)?;
            }
        }
        let data = encode(settings)?;
        create(&path, &data)?;
        self.source = Some((path, data.clone(), data));
        Ok(())
    }
}
