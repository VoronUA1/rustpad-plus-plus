use crate::editor::search::wildcard;
use anyhow::{Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn expand(path: PathBuf, recursive: bool, out: &mut Vec<PathBuf>) -> Result<()> {
    let Some(pattern) = path.file_name().and_then(|s| s.to_str()).filter(|s| s.contains(['*', '?'])) else {
        out.push(path);
        return Ok(());
    };
    if path.exists() {
        out.push(path);
        return Ok(());
    }
    let root = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let matcher =
        regex::RegexBuilder::new(&wildcard(pattern)).case_insensitive(true).dot_matches_new_line(true).build()?;
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        let mut entries =
            fs::read_dir(&dir).with_context(|| dir.display().to_string())?.collect::<std::io::Result<Vec<_>>>()?;
        entries.sort_by_key(fs::DirEntry::file_name);
        let mut subdirs = vec![];
        for entry in entries {
            let kind = entry.file_type()?;
            if kind.is_file() && matcher.is_match(&entry.file_name().to_string_lossy()) {
                out.push(entry.path())
            } else if recursive && kind.is_dir() && !kind.is_symlink() {
                subdirs.push(entry.path())
            }
        }
        stack.extend(subdirs.into_iter().rev());
    }
    Ok(())
}
