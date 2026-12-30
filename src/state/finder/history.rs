use super::*;
use std::ops::RangeInclusive;

pub struct Batch {
    pub finder: Finder,
    pub results: Vec<Hit>,
    pub hit: Option<usize>,
    pub start: usize,
}

impl Batch {
    pub fn row(&self, position: usize) -> Option<&Row> {
        self.finder.rows.get(position.checked_sub(self.start + 1)?)
    }

    pub fn all_rows(&self) -> Vec<Row> {
        Finder::new(&self.results, String::new(), self.finder.searched, self.finder.grouped).rows
    }

    pub fn scope(&self, position: usize) -> Range<usize> {
        self.row(position).map_or(0..self.results.len(), |r| r.hits.clone())
    }
}

#[derive(Default)]
pub struct History {
    pub entries: Vec<Batch>,
    pub cursor: usize,
    pub len: usize,
    anchor: Option<usize>,
}

impl History {
    pub fn push(&mut self, finder: Finder, results: Vec<Hit>, purge: bool) {
        if purge {
            self.entries.clear();
        } else {
            for batch in &mut self.entries {
                if !batch.finder.collapsed {
                    batch.finder.toggle(None, &batch.results);
                }
            }
        }
        self.entries.insert(0, Batch { finder, results, hit: None, start: 0 });
        self.cursor = 0;
        self.reindex();
    }

    fn reindex(&mut self) {
        self.len = 0;
        for entry in &mut self.entries {
            entry.start = self.len;
            self.len += entry.finder.rows.len() + 1;
        }
        self.anchor = None;
        self.cursor = self.cursor.min(self.len.saturating_sub(1));
    }

    pub fn index(&self, row: usize) -> usize {
        self.entries.partition_point(|e| e.start <= row).saturating_sub(1)
    }

    pub fn active(&self) -> Option<&Batch> {
        self.entries.get(self.index(self.cursor))
    }

    pub fn selection(&self) -> RangeInclusive<usize> {
        let anchor = self.anchor.unwrap_or(self.cursor);
        anchor.min(self.cursor)..=anchor.max(self.cursor)
    }

    pub fn select(&mut self, row: usize, extend: bool) {
        self.anchor = extend.then_some(self.anchor.unwrap_or(self.cursor));
        self.cursor = row.min(self.len.saturating_sub(1));
        let index = self.index(self.cursor);
        if let Some(batch) = self.entries.get_mut(index) {
            batch.hit = batch.row(self.cursor).and_then(|r| (!r.header).then_some(r.hits.start));
        }
    }

    pub fn all_selected(&self) -> bool {
        self.anchor.is_some() && self.selection() == (0..=self.len.saturating_sub(1))
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.len.saturating_sub(1);
    }

    pub fn toggle(&mut self) {
        let index = self.index(self.cursor);
        let Some(entry) = self.entries.get_mut(index) else { return };
        let row = entry.row(self.cursor);
        if row.is_some_and(|r| !r.header) {
            return;
        }
        entry.finder.toggle(row.map(|r| r.hits.start), &entry.results);
        self.reindex();
    }

    pub fn fold(&mut self, collapsed: bool) {
        let index = self.index(self.cursor);
        for entry in &mut self.entries {
            entry.finder.collapsed = collapsed;
            for group in &mut entry.finder.groups {
                group.collapsed = collapsed;
            }
            entry.finder.rebuild(&entry.results);
        }
        self.reindex();
        self.cursor = self.entries.get(index).map_or(0, |e| e.start);
    }

    pub fn reveal(&mut self, hit: usize) -> usize {
        let index = self.index(self.cursor);
        let entry = &mut self.entries[index];
        entry.hit = Some(hit);
        self.cursor = entry.start + 1 + entry.finder.reveal(hit, &entry.results);
        self.reindex();
        self.cursor
    }

    pub fn remove(&mut self) {
        let index = self.index(self.cursor);
        let Some(entry) = self.entries.get_mut(index) else { return };
        if let Some(row) = entry.row(self.cursor) {
            entry.results.drain(row.hits.clone());
            entry.hit = None;
            let finder = &mut entry.finder;
            *finder =
                Finder::new(&entry.results, std::mem::take(&mut finder.query), finder.searched, finder.grouped);
        } else {
            self.entries.remove(index);
        }
        self.reindex();
    }

    pub fn selected_hits(&self) -> impl Iterator<Item = &Hit> {
        let selected = self.selection();
        self.entries
            .iter()
            .filter_map(move |entry| {
                let last = entry.start + entry.finder.rows.len();
                if last < *selected.start() || entry.start > *selected.end() {
                    return None;
                }
                let start = entry.scope(entry.start.max(*selected.start())).start;
                let end = entry.scope(last.min(*selected.end())).end;
                Some(&entry.results[start..end])
            })
            .flatten()
    }
}
