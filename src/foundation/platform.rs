use anyhow::Context;
use directories::ProjectDirs;
use std::{
    io::Write,
    path::{Path, PathBuf},
};

fn dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("dev", "bariskisir", "rustpad-plus-plus")
}
static PROFILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
pub fn configure(path: PathBuf) -> anyhow::Result<()> {
    std::fs::create_dir_all(&path)?;
    PROFILE.set(path).map_err(|_| anyhow::anyhow!("Settings directory already configured"))
}

pub fn config() -> PathBuf {
    if let Some(path) = PROFILE.get() {
        return path.clone();
    }
    if let Some(path) = std::env::var_os("RUSTPAD_CONFIG_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(path);
    }
    dirs().map(|d| d.config_dir().to_owned()).unwrap_or_else(|| std::env::temp_dir().join("rustpad-plus-plus"))
}
pub fn cache_dir() -> PathBuf {
    dirs().map(|d| d.cache_dir().to_owned()).unwrap_or_else(config)
}
pub fn write(path: &Path, data: &[u8]) -> anyhow::Result<()> {
    let target = if path.is_symlink() { path.canonicalize()? } else { path.to_owned() };
    let dir = target.parent().context("File has no parent directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    if let Ok(metadata) = target.metadata() {
        anyhow::ensure!(!metadata.permissions().readonly(), "Read-only file");
        temp.as_file().set_permissions(metadata.permissions())?;
    }
    temp.write_all(data)?;
    temp.as_file().sync_all()?;
    temp.persist(&target).with_context(|| format!("Cannot save {}", path.display()))?;
    Ok(())
}
pub fn display(path: &Path) -> String {
    let value = path.to_string_lossy();
    if cfg!(windows)
        && let Some(path) = value.strip_prefix(r"\\?\")
    {
        if let Some(network) = path.strip_prefix(r"UNC\") {
            return format!(r"\\{network}");
        }
        return path.into();
    }
    value.into_owned()
}
