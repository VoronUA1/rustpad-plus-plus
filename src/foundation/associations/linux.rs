use super::{
    Handlers,
    mimeapps::{entries, update},
};
use anyhow::{Context, Result, ensure};
use std::{fs, path::PathBuf, process::Command};

pub struct System;
const DESKTOP: &str = "rustpad-plus-plus.desktop";

fn config() -> Result<PathBuf> {
    let dirs = directories::BaseDirs::new().context("Missing user configuration directory")?;
    Ok(dirs.config_dir().join("mimeapps.list"))
}
fn contents() -> Result<String> {
    match fs::read_to_string(config()?) {
        Ok(value) => Ok(value),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e.into()),
    }
}

impl Handlers for System {
    fn identifier(&self) -> &'static str {
        DESKTOP
    }
    fn target(&self, ext: &str) -> Result<String> {
        let folder = tempfile::tempdir()?;
        let sample = folder.path().join(format!("file{ext}"));
        fs::write(&sample, b"\n")?;
        let output = Command::new("xdg-mime").args(["query", "filetype"]).arg(&sample).output()?;
        let mime = std::str::from_utf8(&output.stdout)?.trim();
        ensure!(
            output.status.success()
                && mime.contains('/')
                && !mime.contains(['\n', '\r', '='])
                && !matches!(mime, "application/octet-stream" | "application/x-zerosize" | "inode/x-empty"),
            "Unknown desktop file type"
        );
        ensure!(
            mime != "text/plain" || matches!(ext, ".txt" | ".log"),
            "No distinct file type for this extension"
        );
        Ok(mime.into())
    }

    fn current(&self, target: &str) -> Result<Option<String>> {
        let text = contents()?;
        Ok(entries(&text, target)
            .1
            .and_then(|i| text.lines().nth(i)?.split_once('=').map(|(_, value)| value.to_owned())))
    }

    fn set(&self, target: &str, handler: Option<&str>) -> Result<()> {
        let path = config()?;
        let before = contents()?;
        let after = update(&before, target, handler)?;
        fs::create_dir_all(path.parent().context("Missing configuration folder")?)?;
        ensure!(contents()? == before, "Default applications changed");
        crate::foundation::platform::write(&path, after.as_bytes())
    }
}
