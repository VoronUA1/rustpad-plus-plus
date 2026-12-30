mod extended;
mod filters;
pub(crate) use filters::wildcard;
mod folder;
pub use folder::{OpenFile, OpenFiles};
mod pattern;
mod replacement;
pub use pattern::Pattern;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Default)]
pub struct Cancellation(Arc<AtomicBool>);

impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Query {
    pub find: String,
    pub replace: String,
    pub case: bool,
    pub word: bool,
    pub regex: bool,
    pub extended: bool,
    pub wrap: bool,
    pub backward: bool,
    pub in_selection: bool,
    pub scope: Range<usize>,
    pub recursive: bool,
    pub hidden: bool,
    pub bookmark: bool,
    pub purge: bool,
    pub dot_newline: bool,
    pub directory: String,
    pub filter: String,
}

impl Query {
    pub fn prefill(&mut self, text: &str) {
        self.find = text.to_owned();
        if text.contains(['\n', '\r', '\t']) {
            if !self.regex {
                if !self.extended {
                    self.replace = self.replace.replace('\\', r"\\");
                }
                self.extended = true;
                self.find = text.replace('\\', r"\\");
            }
            self.find = self.find.replace('\n', r"\n").replace('\r', r"\r").replace('\t', r"\t");
        }
    }
    fn expand(&self, value: &str) -> String {
        if self.extended { extended::decode(value) } else { value.into() }
    }
    fn candidates(&self, stop: &Cancellation) -> anyhow::Result<Vec<PathBuf>> {
        let filter = filters::Filters::new(&self.filter)?;
        let mut paths = vec![];
        let folder = self.directory.trim();
        let folder = folder.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(folder);
        anyhow::ensure!(!folder.is_empty(), "Choose a search directory.");
        let root = PathBuf::from(folder).canonicalize()?;
        anyhow::ensure!(root.is_dir(), "Choose a search directory.");
        let mut dirs = vec![(root, true)];
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 2;
        while let Some((dir, at_root)) = dirs.pop() {
            let entries = match std::fs::read_dir(dir) {
                Ok(entries) => entries,
                Err(error) if at_root => return Err(error.into()),
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                if stop.cancelled() {
                    return Ok(Vec::new());
                }
                let Ok(metadata) = entry.metadata() else { continue };
                let ty = metadata.file_type();
                #[cfg(windows)]
                let attributes = std::os::windows::fs::MetadataExt::file_attributes(&metadata);
                #[cfg(not(windows))]
                let attributes = 0u32;
                if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                    continue;
                }
                if ty.is_dir() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if self.recursive
                        && (self.hidden || !name.starts_with('.') && attributes & FILE_ATTRIBUTE_HIDDEN == 0)
                        && filter.accepts_folder(&name, at_root)
                    {
                        dirs.push((entry.path(), false));
                    }
                    continue;
                }
                if !ty.is_file()
                    || !filter.accepts_file(&entry.file_name().to_string_lossy())
                    || metadata.len() > 32 * 1024 * 1024
                {
                    continue;
                }
                paths.push(entry.path());
            }
        }
        paths.sort();
        Ok(paths)
    }
}

#[derive(Clone)]
pub struct Hit {
    pub path: Arc<Path>,
    pub document: Option<usize>,
    pub row: usize,
    pub preview: Arc<str>,
    pub preview_start: usize,
    pub range: Range<usize>,
}

impl Hit {
    pub fn locate(&self, text: &str) -> Option<Range<usize>> {
        let preview = self.preview.as_ref();
        if text.get(self.preview_start..).is_some_and(|s| s.starts_with(preview)) {
            return text.get(self.range.clone()).map(|_| self.range.clone());
        }
        if preview.is_empty() {
            return None;
        }
        let from = text.floor_char_boundary(self.preview_start.saturating_sub(64 * 1024).min(text.len()));
        let to = text.ceil_char_boundary((self.preview_start + 64 * 1024).min(text.len()));
        let mut candidates = text[from..to].match_indices(preview);
        let (offset, _) = candidates.next()?;
        if candidates.next().is_some() {
            return None;
        }
        let start = from + offset + self.range.start.checked_sub(self.preview_start)?;
        let range = start..start + self.range.len();
        text.get(range.clone()).map(|_| range)
    }
}

pub fn collect(
    text: &str,
    re: &Pattern,
    path: &Path,
    document: Option<usize>,
    scope: Range<usize>,
    hits: &mut Vec<Hit>,
) -> anyhow::Result<()> {
    let path: Arc<Path> = path.into();
    let mut row = 0;
    let mut line_start = 0;
    let mut line_end = text.find('\n').unwrap_or(text.len());
    let mut preview: Option<Arc<str>> = None;
    let mut preview_start = 0;
    re.visit(&text[scope.clone()], |found, _| {
        let start = scope.start + found.start;
        while start > line_end {
            row += 1;
            line_start = line_end + 1;
            line_end = text[line_start..].find('\n').map_or(text.len(), |i| line_start + i);
            preview = None;
        }
        if preview.as_ref().is_some_and(|s| start >= preview_start + s.len()) {
            preview = None;
        }
        let label = preview.get_or_insert_with(|| {
            preview_start = text.ceil_char_boundary(line_start.max(start.saturating_sub(72)));
            let end = text.floor_char_boundary(line_end.min(preview_start + 480));
            Arc::from(&text[preview_start..end])
        });
        hits.push(Hit {
            path: path.clone(),
            document,
            row,
            preview: label.clone(),
            preview_start,
            range: start..scope.start + found.end,
        });
        true
    })
}
