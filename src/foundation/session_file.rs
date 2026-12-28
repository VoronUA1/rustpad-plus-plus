use super::{platform, xml};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct SessionFile {
    pub path: PathBuf,
    pub paths: Vec<PathBuf>,
    pub active: Option<PathBuf>,
    original: String,
    json: bool,
    pub writable: bool,
}

impl SessionFile {
    pub fn load(path: &Path) -> Result<Self> {
        let path = path.canonicalize()?;
        let base = path.parent().context("Session directory is missing")?;
        let original = fs::read_to_string(&path)?;
        let source = original.trim_start_matches('\u{feff}').trim_start();
        let json = source.starts_with('[');
        let names = xml::paths(source, Path::new(""))?;
        let active = if json {
            None
        } else {
            let doc = roxmltree::Document::parse(source)?;
            let session = doc.descendants().find(|n| n.has_tag_name("Session")).context("Missing session")?;
            let view = if session.attribute("activeView") == Some("1") { "subView" } else { "mainView" };
            session
                .children()
                .find(|node| node.has_tag_name(view))
                .and_then(|node| {
                    let index = node.attribute("activeIndex").and_then(|n| n.parse().ok()).unwrap_or(0);
                    node.children().filter(|n| n.has_tag_name("File")).nth(index)?.attribute("filename")
                })
                .map(|name| base.join(name))
        };
        let paths: Vec<_> = names
            .iter()
            .map(|name| {
                let p = base.join(name);
                p.canonicalize().unwrap_or(p)
            })
            .collect();
        let active = active.map(|p| p.canonicalize().unwrap_or(p));
        let index = paths.iter().position(|p| Some(p) == active.as_ref()).unwrap_or_default();
        let writable = (json || source.replace("\r\n", "\n") == xml::session(&names, index))
            && paths.iter().all(|p| p.is_file())
            && !paths.contains(&path);
        Ok(Self { path, paths, active, original, json, writable })
    }

    pub fn update(&self, paths: &[PathBuf], active: usize) -> Result<()> {
        if !self.writable || self.paths == paths && (self.json || self.active.as_ref() == paths.get(active)) {
            return Ok(());
        }
        ensure!(
            fs::read_to_string(&self.path)? == self.original,
            "Session changed on disk. Use Save Session to keep a separate copy."
        );
        ensure!(
            !paths.contains(&self.path),
            "The session file is open as a document. Use Save Session to choose another file."
        );
        let data =
            if self.json { serde_json::to_vec_pretty(paths)? } else { xml::session(paths, active).into_bytes() };
        platform::write(&self.path, &data)
    }
}
