use super::{platform, session_layout::Layout, xml};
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
    pub layout: Option<Layout>,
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
        let mut layout = if json { None } else { Some(Layout::parse(source)?) };
        let canonical = layout.as_ref().is_some_and(|l| l.xml() == source.replace("\r\n", "\n"));
        let resolve = |name: &Path| {
            let path = base.join(name);
            path.canonicalize().unwrap_or(path)
        };
        if let Some(layout) = &mut layout {
            for entry in layout.views.iter_mut().flatten() {
                entry.path = resolve(&entry.path);
            }
        }
        let active = layout.as_ref().and_then(Layout::active).cloned();
        let mut seen = std::collections::HashSet::new();
        let paths: Vec<_> = names.iter().map(|name| resolve(name)).filter(|p| seen.insert(p.clone())).collect();
        let index = paths.iter().position(|p| Some(p) == active.as_ref()).unwrap_or_default();
        let writable = (json || canonical || source.replace("\r\n", "\n") == xml::session(&names, index))
            && paths.iter().all(|p| p.is_file())
            && !paths.contains(&path);
        Ok(Self { path, paths, active, original, json, writable, layout })
    }

    pub fn update(&self, paths: &[PathBuf], layout: &Layout) -> Result<()> {
        if !self.writable {
            return Ok(());
        }
        let data = if self.json { serde_json::to_vec_pretty(paths)? } else { layout.xml().into_bytes() };
        if self.json && self.paths == paths || data == self.original.as_bytes() {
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
        platform::write(&self.path, &data)
    }
}
