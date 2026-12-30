use super::platform;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

#[cfg(any(target_os = "linux", test))]
pub mod mimeapps;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as native;
#[cfg(any(target_os = "linux", test))]
pub mod linux;
#[cfg(target_os = "linux")]
use linux as native;
#[cfg(any(target_os = "macos", test))]
pub mod macos;
#[cfg(target_os = "macos")]
use macos as native;

pub const GROUPS: &[(&str, &str)] = &[
    ("Rustpad++", ".txt .log"),
    ("ms ini/inf", ".ini .inf"),
    ("c, c++, objc", ".h .hh .hpp .hxx .c .cpp .cxx .cc .m .mm .vcxproj .vcproj .props .vsprops .manifest"),
    ("java, c#, pascal", ".java .cs .pas .pp .inc"),
    (
        "web script",
        ".html .htm .shtml .shtm .hta .asp .aspx .css .js .json .mjs .jsm .jsp .php .php3 .php4 .php5 .phps .phpt .phtml .xml .xhtml .xht .xul .kml .xaml .xsml",
    ),
    ("public script", ".sh .bsh .bash .bat .cmd .nsi .nsh .lua .pl .pm .py"),
    ("property script", ".rc .as .mx .vb .vbs"),
    ("fortran, TeX, SQL", ".f .for .f90 .f95 .f2k .tex .sql"),
    ("misc", ".nfo .mak"),
    ("customize", ""),
];

pub fn extension(value: &str) -> Option<String> {
    let value = value.trim();
    let name = value.strip_prefix('.').unwrap_or(value);
    if name.is_empty()
        || name.encode_utf16().count() > 16
        || !name.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '+' | '-'))
    {
        return None;
    }
    Some(format!(".{}", name.to_ascii_lowercase()))
}

pub trait Handlers {
    fn target(&self, ext: &str) -> Result<String>;
    fn current(&self, target: &str) -> Result<Option<String>>;
    fn set(&self, target: &str, handler: Option<&str>) -> Result<()>;
    fn identifier(&self) -> &'static str;
}

#[derive(Serialize, Deserialize, Clone)]
struct Previous {
    target: String,
    handler: Option<String>,
}
type Records = BTreeMap<String, Previous>;

fn records(path: &Path) -> Result<Records> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Records::new()),
        Err(e) => Err(e.into()),
    }
}

fn save(path: &Path, entries: &Records) -> Result<()> {
    platform::write(path, &serde_json::to_vec(entries)?)
}

pub fn change(path: &Path, system: &impl Handlers, ext: &str, add: bool) -> Result<()> {
    let ext = extension(ext).context("Invalid file extension")?;
    let target = system.target(&ext)?;
    let mut entries = records(path)?;
    let current = system.current(&target)?;
    let owned = current.as_deref() == Some(system.identifier());
    if add {
        if owned && entries.contains_key(&ext) {
            return Ok(());
        }
        let previous = if owned {
            entries.values().find(|e| e.target == target).context("This file type already uses Rustpad++")?.clone()
        } else {
            Previous { target: target.clone(), handler: current }
        };
        let before = entries.clone();
        for item in entries.values_mut().filter(|item| item.target == target) {
            item.handler.clone_from(&previous.handler);
        }
        entries.insert(ext, previous);
        save(path, &entries)?;
        if !owned && let Err(error) = system.set(&target, Some(system.identifier())) {
            save(path, &before)?;
            return Err(error);
        }
    } else if let Some(previous) = entries.remove(&ext) {
        ensure!(previous.target == target, "The system file type changed");
        if owned && !entries.values().any(|entry| entry.target == target) {
            system.set(&target, previous.handler.as_deref())?;
        }
        save(path, &entries)?;
    }
    Ok(())
}

pub type Provider = fn(Option<(String, bool)>) -> Result<Vec<String>>;

pub fn refresh(action: Option<(String, bool)>) -> Result<Vec<String>> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().map_err(|_| anyhow::anyhow!("File associations are unavailable"))?;
    let dir = directories::ProjectDirs::from("dev", "bariskisir", "rustpad-plus-plus")
        .context("Missing application directory")?;
    let path = dir.data_local_dir().join("associations.json");
    if let Some((ext, add)) = action {
        fs::create_dir_all(dir.data_local_dir())?;
        let lock =
            fs::OpenOptions::new().create(true).truncate(false).write(true).open(path.with_extension("lock"))?;
        lock.try_lock().context("Another window is changing file associations")?;
        change(&path, &native::System, &ext, add)?;
    }
    Ok(records(&path)?.into_keys().collect())
}
