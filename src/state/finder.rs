mod history;
use crate::editor::search::Hit;
pub use history::{Batch, History};
use std::ops::Range;

pub struct Row {
    pub hits: Range<usize>,
    pub header: bool,
}

struct FileGroup {
    hits: Range<usize>,
    collapsed: bool,
}

#[derive(Default)]
pub struct Finder {
    pub rows: Vec<Row>,
    pub query: String,
    pub searched: usize,
    groups: Vec<FileGroup>,
    grouped: bool,
    pub collapsed: bool,
}

impl Finder {
    pub fn new(results: &[Hit], query: String, searched: usize, grouped: bool) -> Self {
        let mut finder = Self { query, searched, grouped, ..Default::default() };
        let mut start = 0;
        for group in results.chunk_by(|a, b| a.document == b.document && a.path == b.path) {
            let end = start + group.len();
            finder.groups.push(FileGroup { hits: start..end, collapsed: false });
            start = end;
        }
        finder.rebuild(results);
        finder
    }

    pub fn file_count(&self) -> usize {
        self.groups.len()
    }

    fn rebuild(&mut self, results: &[Hit]) {
        self.rows.clear();
        if self.collapsed {
            self.rows.shrink_to_fit();
            return;
        }
        for group in &self.groups {
            self.rows.push(Row { hits: group.hits.clone(), header: true });
            if group.collapsed {
                continue;
            }
            let mut start = group.hits.start;
            for line in results[group.hits.clone()]
                .chunk_by(|a, b| self.grouped && a.row == b.row && a.preview_start == b.preview_start)
            {
                let end = start + line.len();
                self.rows.push(Row { hits: start..end, header: false });
                start = end;
            }
        }
    }

    fn file(&self, index: usize) -> usize {
        self.groups.partition_point(|file| file.hits.end <= index)
    }

    pub fn folded(&self, index: usize) -> bool {
        self.groups[self.file(index)].collapsed
    }

    pub fn toggle(&mut self, index: Option<usize>, results: &[Hit]) {
        if let Some(index) = index {
            let file = self.file(index);
            let Some(group) = self.groups.get_mut(file) else { return };
            group.collapsed = !group.collapsed;
        } else {
            self.collapsed = !self.collapsed;
        }
        self.rebuild(results);
    }

    pub fn reveal(&mut self, index: usize, results: &[Hit]) -> usize {
        let file = self.file(index);
        if self.collapsed || self.groups[file].collapsed {
            self.collapsed = false;
            self.groups[file].collapsed = false;
            self.rebuild(results);
        }
        let row = self.rows.partition_point(|r| r.hits.start <= index);
        row.saturating_sub(1)
    }
}
