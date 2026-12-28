use super::{Settings, platform};
use crate::editor::encoding::{self, Format};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

#[derive(Default, Serialize, Deserialize)]
pub struct Session {
    pub active: usize,
    pub tabs: Vec<Tab>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Tab {
    pub name: String,
    pub path: Option<PathBuf>,
    pub draft: Option<String>,
    pub language: String,
    pub modified: Option<SystemTime>,
    pub encoding: String,
    pub ending: String,
    pub selection: std::ops::Range<usize>,
    pub scroll: f64,
    pub bookmarked: Vec<usize>,
    pub pinned: bool,
    pub readonly: bool,
    pub color: usize,
}

pub struct Recovered {
    pub tab: Tab,
    pub content: String,
    pub saved: String,
    pub format: Format,
    pub original: Format,
    pub changed: bool,
}

impl Tab {
    pub fn recover(mut self) -> Result<Option<Recovered>> {
        let disk = if let Some(path) = &self.path {
            match fs::read(path) {
                Ok(bytes) if self.draft.is_some() => encoding::decode(&bytes, None).ok(),
                Ok(bytes) => {
                    let stamp = path.metadata().and_then(|m| m.modified()).ok();
                    let encoding = (stamp == self.modified).then_some(self.encoding.as_str());
                    Some(encoding::decode(&bytes, encoding).or_else(|_| encoding::decode(&bytes, None))?)
                }
                Err(e) if self.draft.is_some() || e.kind() == ErrorKind::NotFound => None,
                Err(e) => return Err(e).with_context(|| platform::display(path)),
            }
        } else {
            None
        };
        let format = Format {
            encoding: self.encoding.clone(),
            eol: match self.ending.as_str() {
                "\r" => "\r",
                "\n" => "\n",
                _ => "\r\n",
            },
        };
        if disk.is_none() && self.path.is_some() && self.draft.is_none() {
            return Ok(None);
        }
        let (saved, original) = disk.unwrap_or_else(|| (String::new(), format.clone()));
        let changed = self.draft.is_some();
        let content = self.draft.take().unwrap_or_else(|| saved.clone());
        let format = if changed {
            format
        } else {
            self.modified = self.path.as_ref().and_then(|p| p.metadata().ok()?.modified().ok());
            original.clone()
        };
        Ok(Some(Recovered { tab: self, content, saved, original, format, changed }))
    }
}

pub struct Store {
    directory: PathBuf,
    _lock: File,
    written: Mutex<u64>,
    configured: Mutex<u64>,
}
impl Store {
    pub fn open(dir: &Path) -> Result<Option<Arc<Self>>> {
        let directory = dir.join("backup");
        fs::create_dir_all(&directory)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join("session.lock"))?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(Arc::new(Self {
                directory,
                _lock: lock,
                written: Mutex::new(0),
                configured: Mutex::new(0),
            }))),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    pub fn save_settings(&self, serial: u64, settings: &Settings) -> Result<()> {
        let mut configured = self.configured.lock().map_err(|_| anyhow::anyhow!("Profile writer unavailable"))?;
        if serial <= *configured {
            return Ok(());
        }
        *configured = serial;

        platform::write(
            &self.directory.parent().context("Missing profile directory")?.join("preferences.json"),
            &serde_json::to_vec_pretty(settings)?,
        )
    }
    pub fn read(&self) -> Result<Option<Session>> {
        let path = self.directory.join("session.json");
        match fs::read(&path) {
            Ok(data) => Ok(Some(
                serde_json::from_slice(&data)
                    .with_context(|| format!("Unable to read {}", platform::display(&path)))?,
            )),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    pub fn write(&self, serial: u64, session: Option<Session>) -> Result<()> {
        let mut written = self.written.lock().map_err(|_| anyhow::anyhow!("Session writer unavailable"))?;
        if serial <= *written {
            return Ok(());
        }
        let path = self.directory.join("session.json");
        if let Some(s) = session {
            platform::write(&path, &serde_json::to_vec(&s)?)?
        } else if path.try_exists()? {
            fs::remove_file(path)?
        }
        *written = serial;
        Ok(())
    }
}

pub fn backup_on_save(path: &Path, settings: &Settings) -> Result<()> {
    if settings.backup_mode == 0 || !path.try_exists()? {
        return Ok(());
    }
    let mut name = path.file_name().context("File name required")?.to_owned();
    let folder = if settings.enabled("BACKUPDIR_CHECK") && !settings.backup_directory.is_empty() {
        PathBuf::from(&settings.backup_directory)
    } else {
        path.parent().context("Missing file directory")?.to_owned()
    };
    if settings.backup_mode == 2 {
        name.push(chrono::Local::now().format(".%Y-%m-%d_%H%M%S_%f").to_string())
    }
    name.push(".bak");
    fs::create_dir_all(&folder)?;
    platform::write(&folder.join(name), &fs::read(path)?)
}
