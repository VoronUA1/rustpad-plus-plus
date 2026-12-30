use super::*;
use crate::foundation::{catalog, platform};
use std::{collections::HashSet, path::Path};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Column {
    #[default]
    Name,
    Path,
    Language,
    Size,
    Modified,
    Extension,
}

impl Column {
    pub const WINDOWS: [Self; 5] = [Self::Name, Self::Path, Self::Language, Self::Size, Self::Modified];

    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Path => "Path",
            Self::Language => "Type",
            Self::Size => "Size",
            Self::Modified => "Modified time",
            Self::Extension => "Ext.",
        }
    }

    pub fn value(self, doc: &Document, cx: &App) -> String {
        match self {
            Self::Name => doc.name.clone(),
            Self::Path => doc
                .path
                .as_deref()
                .and_then(Path::parent)
                .filter(|p| !p.as_os_str().is_empty())
                .map(|path| {
                    let mut path = platform::display(path);
                    if !path.ends_with(['/', '\\']) {
                        path.push(std::path::MAIN_SEPARATOR);
                    }
                    path
                })
                .unwrap_or_default(),
            Self::Language => doc
                .language
                .strip_prefix("UDL:")
                .map_or_else(|| catalog::language(&doc.language).name.clone(), str::to_owned),
            Self::Size => doc.input.read(cx).text().len().to_string(),
            Self::Modified => doc
                .modified
                .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_default(),
            Self::Extension => {
                Path::new(&doc.name).extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default()
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Sort {
    pub column: Column,
    pub reverse: bool,
}

impl Sort {
    pub fn from_command(command: &str) -> Option<Self> {
        let (key, direction) = command.strip_prefix("WINDOW_SORT_")?.split_once('_')?;
        let column = match key {
            "FN" => Column::Name,
            "FP" => Column::Path,
            "FT" => Column::Language,
            "FS" => Column::Size,
            "FD" => Column::Modified,
            _ => return None,
        };
        Some(Self { column, reverse: direction == "DSC" })
    }

    pub fn order(self, documents: &[Document], cx: &App) -> Vec<usize> {
        let mut docs = documents.iter().collect::<Vec<_>>();
        docs.sort_by_cached_key(|doc| {
            let mut name = String::new();
            let mut size = 0;
            let mut modified = None;
            match self.column {
                Column::Size => size = doc.input.read(cx).text().len(),
                Column::Modified => modified = doc.modified,
                Column::Path => (),
                key => name = key.value(doc, cx).to_lowercase(),
            }
            (name, size, modified, doc.title().to_lowercase())
        });
        if self.reverse {
            docs.reverse();
        }
        docs.into_iter().map(|d| d.id).collect()
    }
}

#[derive(Default)]
pub struct Table {
    pub order: Vec<usize>,
    pub selected: HashSet<usize>,
    pub cursor: usize,
    pub anchor: usize,
    pub sort: Option<Sort>,
    pub scroll: UniformListScrollHandle,
}

impl Table {
    pub fn refresh(&mut self, docs: &[Document], tabs: Vec<usize>, cx: &App) {
        self.order = tabs.into_iter().map(|i| docs[i].id).collect();
        if let Some(sort) = self.sort {
            let visible: HashSet<_> = self.order.iter().copied().collect();
            self.order = sort.order(docs, cx).into_iter().filter(|id| visible.contains(id)).collect();
        }
        self.selected.retain(|id| self.order.contains(id));
        if !self.order.contains(&self.cursor) {
            self.cursor = self.order.first().copied().unwrap_or_default();
        }
    }

    pub fn selection(&self) -> Vec<usize> {
        self.order.iter().copied().filter(|id| self.selected.contains(id)).collect()
    }

    pub fn reset(&mut self, id: usize) {
        self.selected = HashSet::from([id]);
        self.cursor = id;
        self.anchor = id;
        self.reveal();
    }

    pub fn reveal(&self) {
        if let Some(index) = self.position(self.cursor) {
            self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        }
    }

    pub fn position(&self, id: usize) -> Option<usize> {
        self.order.iter().position(|&item| item == id)
    }

    pub fn choose(&mut self, id: usize, ctrl: bool, shift: bool) {
        if !self.order.contains(&id) {
            return;
        }
        self.cursor = id;
        if shift && let (Some(start), Some(end)) = (self.position(self.anchor), self.position(id)) {
            if !ctrl {
                self.selected.clear();
            }
            self.selected.extend(&self.order[start.min(end)..=start.max(end)]);
        } else if ctrl {
            self.anchor = id;
            if !self.selected.insert(id) {
                self.selected.remove(&id);
            }
        } else {
            self.reset(id);
        }
        self.reveal();
    }

    pub fn move_to(&mut self, key: &str, shift: bool) -> bool {
        let at = self.position(self.cursor).unwrap_or_default();
        let last = self.order.len().saturating_sub(1);
        let row = match key {
            "up" => at.saturating_sub(1),
            "down" => (at + 1).min(last),
            "pageup" => at.saturating_sub(12),
            "pagedown" => (at + 12).min(last),
            "home" => 0,
            "end" => last,
            _ => return false,
        };
        if let Some(&id) = self.order.get(row) {
            self.choose(id, false, shift);
        }
        true
    }

    pub fn toggle_sort(&mut self, column: Column, allow_clear: bool) {
        self.sort = match self.sort {
            Some(s) if s.column == column && s.reverse && allow_clear => None,
            Some(s) if s.column == column => Some(Sort { column, reverse: !s.reverse }),
            _ => Some(Sort { column, reverse: false }),
        };
    }

    pub fn header(&self, column: Column, label: &str) -> String {
        let mark = match self.sort {
            Some(s) if s.column == column => {
                if s.reverse {
                    "▼"
                } else {
                    "▲"
                }
            }
            _ => "⇵",
        };
        format!("{mark} {label}")
    }
}

impl Pad {
    pub fn sort_documents(&mut self, sort: Sort, active: usize, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(i) = self.docs.iter().position(|d| d.id == active) {
            let right = if self.docs[i].in_view(self.workspace.right_active) {
                self.workspace.right_active
            } else {
                !self.workspace.right_active
            };
            self.activate_view(i, right);
        }
        let order = sort.order(&self.docs, cx);
        let positions: std::collections::HashMap<_, _> =
            order.into_iter().enumerate().map(|(index, id)| (id, index)).collect();
        if self.workspace.right_active {
            let pinned: std::collections::HashSet<_> =
                self.docs.iter().filter(|d| d.pinned).map(|d| d.id).collect();
            self.workspace.right_tabs.sort_by_key(|id| (!pinned.contains(id), positions[id]));
        } else {
            self.docs.sort_by_key(|d| (!d.pinned, positions[&d.id]));
        }
        self.active = self.docs.iter().position(|doc| doc.id == active).unwrap_or_default();
        self.reveal_tab();
        self.remember_tab();
        self.recovery.changed = true;
        self.focus(w, cx);
    }
}
