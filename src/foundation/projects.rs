mod storage;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Default)]
pub struct Node {
    pub name: String,
    pub file: Option<PathBuf>,
    pub children: Vec<Node>,
    pub expanded: bool,
    pub missing: bool,
}

impl Node {
    pub fn folder(name: String) -> Self {
        Self { name, expanded: true, ..Default::default() }
    }

    pub fn file(path: PathBuf) -> Self {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        Self { name, file: Some(path), ..Default::default() }
    }

    pub fn checked_file(path: PathBuf) -> Self {
        let missing = !path.to_string_lossy().starts_with(r"\\") && !path.is_file();
        Self { missing, ..Self::file(path) }
    }

    pub fn get(&self, route: &[usize]) -> Option<&Self> {
        route.iter().try_fold(self, |node, &index| node.children.get(index))
    }

    fn get_mut(&mut self, route: &[usize]) -> Option<&mut Self> {
        route.iter().try_fold(self, |node, &index| node.children.get_mut(index))
    }

    pub fn files(&self, paths: &mut Vec<PathBuf>) {
        if let Some(file) = &self.file {
            paths.push(file.clone());
        }
        for child in &self.children {
            child.files(paths);
        }
    }

    fn height(&self) -> usize {
        1 + self.children.iter().map(Self::height).max().unwrap_or(0)
    }

    fn rows(&self, route: &mut Vec<usize>, rows: &mut Vec<Vec<usize>>) {
        rows.push(route.clone());
        if self.expanded {
            for (index, child) in self.children.iter().enumerate() {
                route.push(index);
                child.rows(route, rows);
                route.pop();
            }
        }
    }
}

#[derive(Clone)]
pub struct Tree {
    pub root: Arc<Node>,
    pub selection: Vec<usize>,
    pub rows: Arc<Vec<Vec<usize>>>,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    original: Option<[u8; 32]>,
    tag: String,
}

impl Default for Tree {
    fn default() -> Self {
        Self {
            root: Arc::new(Node::folder(String::new())),
            selection: vec![],
            rows: Arc::new(vec![vec![]]),
            path: None,
            dirty: false,
            original: None,
            tag: "RustpadPlus".into(),
        }
    }
}

impl Tree {
    fn refresh(&mut self) {
        let mut rows = Vec::new();
        self.root.rows(&mut Vec::new(), &mut rows);
        self.rows = Arc::new(rows);
    }

    fn changed(&mut self) {
        self.dirty = true;
        self.refresh();
    }

    pub fn selected(&self) -> &Node {
        self.root.get(&self.selection).unwrap_or(&self.root)
    }

    pub fn row(&self) -> usize {
        self.rows.binary_search(&self.selection).unwrap_or_default()
    }

    pub fn toggle(&mut self) {
        if self.selected().children.is_empty() {
            return;
        }
        if let Some(node) = Arc::make_mut(&mut self.root).get_mut(&self.selection) {
            node.expanded = !node.expanded;
            self.refresh();
        }
    }

    pub fn add(&mut self, mut nodes: Vec<Node>) {
        if nodes.is_empty() || self.selected().file.is_some() || self.selection.len() >= 128 {
            return;
        }
        if let Some(node) = Arc::make_mut(&mut self.root).get_mut(&self.selection) {
            node.expanded = true;
            self.selection.push(node.children.len());
            node.children.append(&mut nodes);
            self.changed();
        }
    }

    pub fn rename(&mut self, name: String) {
        if self.selection.is_empty() || name.trim().is_empty() || self.selected().name == name {
            return;
        }
        if let Some(node) = Arc::make_mut(&mut self.root).get_mut(&self.selection)
            && node.file.is_none()
        {
            node.name = name;
            self.dirty = true;
        }
    }

    pub fn relink(&mut self, entry: Node) {
        if self.selected().file.is_none() || entry.file.is_none() {
            return;
        }
        if let Some(node) = Arc::make_mut(&mut self.root).get_mut(&self.selection) {
            *node = entry;
            self.dirty = true;
        }
    }

    pub fn move_by(&mut self, delta: isize) {
        let Some((&index, parent)) = self.selection.split_last() else {
            return;
        };
        let Some(next) = index.checked_add_signed(delta) else {
            return;
        };
        if let Some(node) = Arc::make_mut(&mut self.root).get_mut(parent)
            && index < node.children.len()
            && next < node.children.len()
        {
            node.children.swap(index, next);
            self.selection.pop();
            self.selection.push(next);
            self.changed();
        }
    }

    pub fn remove(&mut self) {
        let Some(index) = self.selection.pop() else {
            return;
        };
        if let Some(node) = Arc::make_mut(&mut self.root).get_mut(&self.selection)
            && index < node.children.len()
        {
            node.children.remove(index);
            if !node.children.is_empty() {
                self.selection.push(index.min(node.children.len() - 1));
            }
            self.changed();
        }
    }

    pub fn transfer(&mut self, source: &[usize], target: &[usize]) {
        if source.len() < 2
            || target.is_empty()
            || target.starts_with(source)
            || self.root.get(source).is_none_or(|node| target.len() + node.height() > 128)
            || self.root.get(target).is_none_or(|node| node.file.is_some())
        {
            return;
        }
        let Some((&index, parent)) = source.split_last() else {
            return;
        };
        if target == parent {
            return;
        }
        let mut dest = target.to_vec();
        if dest.starts_with(parent)
            && let Some(slot) = dest.get_mut(parent.len())
            && *slot > index
        {
            *slot -= 1;
        }
        let root = Arc::make_mut(&mut self.root);
        let Some(from) = root.get_mut(parent) else {
            return;
        };
        let child = from.children.remove(index);
        let Some(to) = root.get_mut(&dest) else {
            return;
        };
        to.expanded = true;
        dest.push(to.children.len());
        to.children.push(child);
        self.selection = dest;
        self.changed();
    }

    pub fn file_path(&self, name: &str) -> Option<PathBuf> {
        let path = Path::new(name);
        path.file_name()?;
        if path.is_absolute() {
            return Some(path.to_owned());
        }
        Some(self.path.as_ref()?.parent()?.join(path))
    }
}
