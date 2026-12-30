mod actions;
mod bindings;
pub mod editor;
pub mod keys;
mod named;

use super::*;
use crate::foundation::catalog;
use bindings::{initial_keys, key_label};
use std::collections::{HashMap, HashSet};

pub const TABS: [&str; 5] = ["Main menu", "Macros", "Run commands", "Plugin commands", "Scintilla commands"];

#[derive(Default)]
pub struct Mapper {
    pub creating: bool,
    pub tab: usize,
    pub rows: Vec<Row>,
    pub visible: Vec<usize>,
    pub selected: usize,
    pub scroll: UniformListScrollHandle,
    pub edit: Option<Edit>,
    pub deleting: bool,
}

#[derive(Default)]
pub struct Edit {
    pub keys: Vec<String>,
    pub index: usize,
    pub key: String,
    pub modifiers: [bool; 3],
    pub dropdown: bool,
    pub option: usize,
    pub scroll: ScrollHandle,
}

impl Edit {
    pub fn set(&mut self, key: &str) {
        let mut tail = key;
        for (slot, label) in self.modifiers.iter_mut().zip(["ctrl+", "alt+", "shift+"]) {
            *slot = tail.to_ascii_lowercase().starts_with(label);
            if *slot {
                tail = &tail[label.len()..]
            }
        }
        self.key = tail.to_ascii_uppercase();
    }
    pub fn valid(&self) -> bool {
        let needs_modifier = matches!(self.key.as_str(), "SPACE" | "CAPSLOCK" | "BACKSPACE" | "ENTER")
            || self.key.len() == 1 && self.key.as_bytes()[0].is_ascii_alphanumeric();
        !needs_modifier || self.modifiers[0] || self.modifiers[1]
    }
    pub fn label(&self) -> String {
        if self.key.is_empty() {
            return String::new();
        }
        let [ctrl, alt, shift] = self.modifiers;
        format!(
            "{}{}{}{}",
            if ctrl { "Ctrl+" } else { "" },
            if alt { "Alt+" } else { "" },
            if shift { "Shift+" } else { "" },
            self.key
        )
    }
}
pub struct Row {
    pub tab: usize,
    pub id: String,
    pub name: String,
    pub category: String,
    pub keys: Vec<String>,
    pub conflict: bool,
}

impl Mapper {
    pub fn current(&self) -> Option<&Row> {
        if self.creating {
            return None;
        }
        self.visible.get(self.selected).map(|&i| &self.rows[i])
    }
    pub fn conflicts(&self, keys: &[String]) -> String {
        let current = self.current().map(|row| &row.id);
        let mut seen = HashSet::new();
        self.rows
            .iter()
            .filter(|r| seen.insert(&r.id))
            .filter(|r| {
                Some(&r.id) != current && r.keys.iter().any(|k| keys.iter().any(|s| s.eq_ignore_ascii_case(k)))
            })
            .map(|r| format!("{}    {}    {}", r.category, r.name, r.keys.join(", ")))
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn select(&mut self, index: usize) {
        self.selected = index.min(self.visible.len().saturating_sub(1));
        if !self.visible.is_empty() {
            self.scroll.scroll_to_item(self.selected, ScrollStrategy::Nearest)
        }
    }
}

impl Pad {
    pub fn open_mapper(&mut self, tab: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.mapper = Mapper { tab, ..Default::default() };
        self.prompt("keys", &[""], w, cx);
        self.mapper_rows(cx);
    }
    pub fn mapper_select(&mut self, id: &str) {
        let m = &mut self.workspace.mapper;
        if let Some(i) = m.visible.iter().position(|&i| m.rows[i].id == id) {
            m.select(i)
        }
    }
    fn mapper_rows(&mut self, cx: &mut Context<Self>) {
        let mut seen = HashSet::new();
        let mut rows = Vec::new();
        let mut counts = HashMap::new();
        let mut add = |tab: usize, id: &str, name: &str, category: &str, defaults: &[String]| {
            if id.is_empty() || !seen.insert((tab, id.to_owned())) {
                return;
            }
            let mut keys = initial_keys(id, defaults);
            if let Some(value) = self.settings.shortcuts.get(id) {
                keys = value.split('\t').filter(|s| !s.is_empty()).map(str::to_owned).collect();
            }
            for key in &keys {
                counts.entry(key.to_ascii_lowercase()).or_insert_with(HashSet::new).insert(id.to_owned());
            }
            rows.push(Row {
                tab,
                id: id.into(),
                name: name.into(),
                category: category.into(),
                keys,
                conflict: false,
            });
        };
        for group in catalog::menus() {
            for item in group.all() {
                add(0, &item.id, self.settings.tr(&item.label), self.settings.tr(&group.label), &item.keys);
            }
        }
        for (id, label) in crate::foundation::history::COMMANDS {
            add(0, id, self.settings.tr(label), self.settings.tr("File"), &[]);
        }
        for name in self.settings.macros.keys() {
            add(1, &format!("macro:{name}"), name, self.settings.tr(TABS[1]), &[])
        }
        for id in self.settings.values.keys() {
            if let Some(name) = id.strip_prefix("run:") {
                add(2, id, name, self.settings.tr(TABS[2]), &[])
            }
        }
        for name in self.settings.plugins.keys().filter(|_| !self.workspace.launch.no_plugins) {
            add(3, &format!("plugin:{name}"), name, name, &[])
        }
        for &(name, linked, _) in editor::COMMANDS {
            let id = if linked.is_empty() { name } else { linked };
            let menu = catalog::command(id).map_or(&[][..], |item| item.keys.as_slice());
            add(4, id, name, self.settings.tr(TABS[4]), menu);
        }
        for id in ["SWITCH_NEXT", "SWITCH_PREVIOUS"] {
            add(0, id, id, self.settings.tr("Window"), &[])
        }
        for r in &mut rows {
            r.conflict = r.keys.iter().any(|k| counts[&k.to_ascii_lowercase()].len() > 1);
        }
        self.workspace.mapper.rows = rows;
        self.mapper_filter(cx);
    }
    pub fn mapper_filter(&mut self, cx: &mut Context<Self>) {
        let query = self.field(0, cx).to_lowercase();
        let m = &mut self.workspace.mapper;
        m.visible = m
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.tab == m.tab)
            .filter(|(_, r)| {
                if query.is_empty() {
                    return true;
                }
                let haystack = format!("{} {} {} {}", r.name, r.keys.join(" "), r.category, r.id).to_lowercase();
                query.split_whitespace().all(|word| haystack.contains(word))
            })
            .map(|(i, _)| i)
            .collect();
        m.select(0);
        cx.notify();
    }
}
