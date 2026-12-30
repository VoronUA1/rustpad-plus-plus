use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::Weak,
    time::SystemTime,
};

#[derive(Clone)]
pub struct Row {
    pub path: PathBuf,
    pub depth: usize,
    pub directory: bool,
    pub open: bool,
    pub missing: bool,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Folders {
    pub roots: Vec<PathBuf>,
    pub expanded: BTreeSet<PathBuf>,
}

pub type Stamps = BTreeMap<PathBuf, Option<SystemTime>>;

pub fn changed(stamps: &Stamps, request: &Weak<()>) -> bool {
    stamps.iter().take_while(|_| request.strong_count() > 0).any(|(path, old)| modified(path) != *old)
}

fn modified(path: &Path) -> Option<SystemTime> {
    path.metadata().and_then(|m| m.modified()).ok()
}

impl Folders {
    pub fn reveal(&mut self, path: &Path) -> bool {
        let Some(root) = self.roots.iter().find(|root| path.starts_with(root)) else { return false };
        self.expanded.extend(path.ancestors().skip(1).take_while(|p| p.starts_with(root)).map(Path::to_owned));
        true
    }

    pub fn add(&mut self, path: PathBuf) -> bool {
        if !self.reveal(&path) {
            if self.roots.iter().any(|root| root.starts_with(&path)) {
                return false;
            }
            self.roots.push(path.clone());
        }
        self.expanded.insert(path);
        true
    }

    pub fn remove(&mut self, path: &Path) {
        if self.roots.iter().any(|p| p == path) {
            self.roots.retain(|p| p != path);
            self.expanded.retain(|p| !p.starts_with(path));
        }
    }

    pub fn read(mut self, unfold: bool, links: bool, request: &Weak<()>) -> Option<(Self, Vec<Row>, Stamps)> {
        let mut rows = vec![];
        let mut stamps = Stamps::new();
        let mut stack: Vec<_> = self.roots.iter().rev().map(|p| (p.clone(), 0, true)).collect();
        let mut ancestors = Vec::new();
        while let Some((path, depth, directory)) = stack.pop() {
            if request.strong_count() == 0 {
                return None;
            }
            let mut open = directory && (unfold || self.expanded.contains(&path));
            if open && links {
                ancestors.truncate(depth);
                if let Ok(target) = path.canonicalize() {
                    open = !ancestors.contains(&target);
                    ancestors.push(target);
                } else {
                    open = false;
                }
            }
            let missing = depth == 0 && !path.is_dir();
            if open || depth == 0 {
                stamps.insert(path.clone(), modified(&path));
            }
            if open {
                if unfold {
                    self.expanded.insert(path.clone());
                }
                let mut entries = Vec::new();
                for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
                    if request.strong_count() == 0 {
                        return None;
                    }
                    #[cfg(windows)]
                    if !links {
                        use std::os::windows::fs::MetadataExt;
                        const REPARSE_POINT: u32 = 0x400;
                        if entry.metadata().is_ok_and(|m| m.file_attributes() & REPARSE_POINT != 0) {
                            continue;
                        }
                    }
                    let Ok(kind) = entry.file_type() else { continue };
                    if kind.is_symlink() && !links {
                        continue;
                    }
                    let child = entry.path();
                    let folder = kind.is_dir() || (kind.is_symlink() && child.is_dir());
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    entries.push((folder, name, child));
                }
                entries.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
                stack.extend(entries.into_iter().rev().map(|(folder, _, child)| (child, depth + 1, folder)));
            }
            rows.push(Row { path, depth, directory, open, missing });
        }
        Some((self, rows, stamps))
    }
}
