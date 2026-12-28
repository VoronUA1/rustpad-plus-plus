use crate::{editor::lines, foundation::session_file::SessionFile};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Arguments {
    pub paths: Vec<PathBuf>,
    pub isolated: bool,
    pub hide_tabs: bool,
    pub docs: OpenOptions,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct OpenOptions {
    pub readonly: bool,
    pub monitor: bool,
    pub language: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub position: Option<usize>,
    pub active: Option<PathBuf>,
    #[serde(skip)]
    pub session: Option<SessionFile>,
}

impl Arguments {
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> anyhow::Result<Self> {
        let mut flags = Self::default();
        let mut documents = false;
        let mut session = false;
        for (index, arg) in args.into_iter().enumerate() {
            if index == 0 && arg == "dev" && !Path::new(&arg).exists() {
                continue;
            }
            if session {
                let file = SessionFile::load(Path::new(&arg))?;
                flags.paths.extend(file.paths.iter().cloned());
                flags.docs.active = file.active.clone();
                flags.docs.session = Some(file);
                session = false;
                continue;
            }
            if documents {
                flags.paths.push(arg.into());
                continue;
            }
            let Some(value) = arg.to_str() else {
                flags.paths.push(arg.into());
                continue;
            };
            match value {
                "--" => documents = true,
                "-multiInst" | "-nosession" => flags.isolated = true,
                "-notabbar" => flags.hide_tabs = true,
                "-ro" => flags.docs.readonly = true,
                "-monitor" | "-monitoringMode" => flags.docs.monitor = true,
                "-openSession" => session = true,
                _ if let Some(line) = number(value, "-n") => flags.docs.line = Some(line),
                _ if let Some(col) = number(value, "-c") => flags.docs.column = Some(col),
                _ if let Some(pos) = number(value, "-p") => flags.docs.position = Some(pos),
                _ if let Some(lang) = value.strip_prefix("-l")
                    && !lang.is_empty()
                    && !lang.contains(['/', '\\']) =>
                {
                    flags.docs.language = Some(lang.to_ascii_uppercase())
                }
                _ => flags.paths.push(arg.into()),
            }
        }
        anyhow::ensure!(!session, "Missing session file after -openSession");
        Ok(flags)
    }
}

fn number(value: &str, flag: &str) -> Option<usize> {
    value.strip_prefix(flag)?.parse().ok()
}

impl OpenOptions {
    pub fn offset(&self, text: &str) -> Option<usize> {
        if let Some(pos) = self.position {
            return Some(text.floor_char_boundary(pos.min(text.len())));
        }
        if self.column.is_none() && self.line.is_none() && !self.monitor {
            return None;
        }
        if self.line.is_none() && self.column.is_none() {
            return Some(text.len());
        }
        let start = lines::offset(text, self.line.unwrap_or(1).saturating_sub(1));
        let row = text[start..].split('\n').next().unwrap_or_default();
        let col = self.column.unwrap_or(1).saturating_sub(1);
        Some(start + row.char_indices().nth(col).map_or(row.len(), |(i, _)| i))
    }
}
