use super::*;
use crate::foundation::{platform, xml};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{fmt::Write, fs};

fn imported_path(base: &Path, name: &str) -> Result<PathBuf> {
    let name = if cfg!(windows) { name.to_owned() } else { name.replace('\\', "/") };
    let path = Path::new(&name);
    ensure!(path.file_name().is_some(), "Invalid project file path");
    let mut result = if path.is_absolute() { PathBuf::new() } else { base.to_owned() };
    for part in path.components() {
        if part == std::path::Component::ParentDir {
            result.pop();
        } else {
            result.push(part);
        }
    }
    Ok(result)
}

fn children(parent: roxmltree::Node<'_, '_>, base: &Path, depth: usize) -> Result<Vec<Node>> {
    ensure!(depth <= 128, "Workspace is too deeply nested");
    let mut entries = vec![];
    for item in parent.children().filter(roxmltree::Node::is_element) {
        let name = item.attribute("name").context("Missing project entry name")?;
        ensure!(!name.trim().is_empty(), "Empty project entry name");
        entries.push(match (depth, item.tag_name().name()) {
            (0, "Project") | (1.., "Folder") => {
                Node { name: name.into(), children: children(item, base, depth + 1)?, ..Default::default() }
            }
            (1.., "File") => Node::checked_file(imported_path(base, name)?),
            _ => anyhow::bail!("Invalid workspace entry"),
        });
    }
    Ok(entries)
}

fn write_nodes(out: &mut String, nodes: &[Node], base: &Path, depth: usize) -> Result<()> {
    let indent = "    ".repeat(depth);
    for node in nodes {
        if let Some(path) = &node.file {
            let relative = path.strip_prefix(base).unwrap_or(path);
            let text = relative.to_str().context("Invalid file name")?;
            writeln!(out, "{indent}<File name=\"{}\" />", xml::escaped(text))?;
        } else {
            let tag = if depth == 1 { "Project" } else { "Folder" };
            writeln!(out, "{indent}<{tag} name=\"{}\">", xml::escaped(&node.name))?;
            write_nodes(out, &node.children, base, depth + 1)?;
            writeln!(out, "{indent}</{tag}>")?;
        }
    }
    Ok(())
}

fn hidden(entry: &fs::DirEntry) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if entry.metadata().is_ok_and(|m| m.file_attributes() & 2 != 0) {
            return true;
        }
    }
    entry.file_name().to_string_lossy().starts_with('.')
}

impl Tree {
    pub fn load(path: PathBuf) -> Result<Self> {
        let data = fs::read(&path)?;
        let doc = roxmltree::Document::parse(std::str::from_utf8(&data)?.trim_start_matches('\u{feff}'))?;
        let root = doc.root_element();
        let tag = root.tag_name().name();
        ensure!(tag.ends_with("Plus") && tag.chars().all(|ch| ch.is_ascii_alphabetic()), "Invalid workspace");
        let nodes = children(root, path.parent().context("Missing workspace directory")?, 0)?;
        let mut tree = Self {
            path: Some(path),
            tag: tag.into(),
            original: Some(Sha256::digest(&data).into()),
            root: Arc::new(Node { children: nodes, expanded: true, ..Default::default() }),
            ..Default::default()
        };
        tree.refresh();
        Ok(tree)
    }

    pub fn save(mut self, path: PathBuf) -> Result<Self> {
        let base = path.parent().context("Missing workspace directory")?;
        let tag = &self.tag;
        let mut data = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{tag}>\n");
        write_nodes(&mut data, &self.root.children, base, 1)?;
        writeln!(data, "</{tag}>")?;
        roxmltree::Document::parse(&data)?;
        if self.path.as_ref() == Some(&path) {
            let current: [u8; 32] = Sha256::digest(fs::read(&path)?).into();
            ensure!(
                self.original == Some(current),
                "The workspace changed on disk. Use Save As to keep both versions."
            );
        }
        platform::write(&path, data.as_bytes())?;
        self.original = Some(Sha256::digest(data.as_bytes()).into());
        self.path = Some(path);
        self.dirty = false;
        Ok(self)
    }

    pub fn directory(path: &Path, depth: usize) -> Result<Vec<Node>> {
        ensure!(depth < 128, "Directory is too deeply nested");
        let mut nodes = vec![];
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() && !hidden(&entry) {
                let children = Self::directory(&entry.path(), depth + 1)?;
                nodes.push(Node {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    children,
                    ..Default::default()
                });
            } else if kind.is_file() {
                nodes.push(Node::file(entry.path()));
            }
        }
        nodes.sort_by(|a, b| a.file.is_some().cmp(&b.file.is_some()).then(a.name.cmp(&b.name)));
        Ok(nodes)
    }
}
