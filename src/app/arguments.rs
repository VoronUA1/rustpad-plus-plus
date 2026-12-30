use crate::{editor::lines, foundation::session_file::SessionFile};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Arguments {
    pub launch: Launch,
    pub settings_dir: Option<PathBuf>,
    pub help: bool,
    pub export: bool,
    pub print: bool,
    pub paths: Vec<PathBuf>,
    pub isolated: bool,
    pub hide_tabs: bool,
    pub docs: OpenOptions,
}

#[derive(Default, PartialEq, Eq)]
pub struct Launch {
    pub title: String,
    pub no_plugins: bool,
    pub full_readonly: bool,
    pub forbid_save: bool,
}

impl Launch {
    pub fn readonly(&self) -> bool {
        self.full_readonly || self.forbid_save
    }
}

fn unquote(value: &str) -> &str {
    value.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(value)
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OpenOptions {
    pub readonly: bool,
    pub monitor: bool,
    pub workspace: bool,
    pub language: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub position: Option<usize>,
    pub active: Option<PathBuf>,
    #[serde(skip)]
    pub session: Option<SessionFile>,
}

pub const HELP: &str = "rustpad-plus-plus [options] [file or directory] …\n-ro  -fullReadOnly  -fullReadOnlySavingForbidden\n-monitor  -monitoringMode  -nosession  -multiInst  -notabbar\n-n<line>  -c<column>  -p<position>  -l<language>  -udl=<name>\n-openSession <path>  -r  -openFoldersAsWorkspace\n-noPlugin  -settingsDir=<path>  -titleAdd=<text>\n-export=functionList  -quickPrint\n--write-config-schema <path>  --help";

impl Arguments {
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> anyhow::Result<Self> {
        let mut flags = Self::default();
        let mut documents = false;
        let mut session = false;
        let mut recursive = false;
        let mut custom = None;
        let mut patterns = Vec::new();
        let mut literal = Vec::<PathBuf>::new();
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
                literal.push(arg.into());
                continue;
            }
            let Some(value) = arg.to_str() else {
                patterns.push(arg.into());
                continue;
            };
            match value {
                "--" => documents = true,
                "-multiInst" | "-nosession" => flags.isolated = true,
                "-notabbar" => flags.hide_tabs = true,
                "-ro" => flags.docs.readonly = true,
                "-monitor" | "-monitoringMode" => flags.docs.monitor = true,
                "-openSession" => session = true,
                "-r" => recursive = true,
                "--help" => flags.help = true,
                "-export=functionList" => flags.export = true,
                "-quickPrint" => flags.print = true,
                "/p" | "/P" if index == 0 && cfg!(windows) => flags.print = true,
                "-noPlugin" => flags.launch.no_plugins = true,
                "-fullReadOnly" => flags.launch.full_readonly = true,
                "-fullReadOnlySavingForbidden" => flags.launch.forbid_save = true,
                "-openFoldersAsWorkspace" => flags.docs.workspace = true,
                _ if let Some(name) = value.strip_prefix("-udl=") => {
                    let name = unquote(name);
                    if !name.is_empty() {
                        custom = Some(format!("UDL:{name}"))
                    }
                }
                _ if let Some(title) = value.strip_prefix("-titleAdd=") => {
                    flags.launch.title = unquote(title).into()
                }
                _ if let Some(path) = value.strip_prefix("-settingsDir=") => {
                    let path = unquote(path);
                    anyhow::ensure!(!path.is_empty(), "Missing settings directory");
                    flags.settings_dir = Some(std::path::absolute(path)?);
                }
                _ if let Some(line) = number(value, "-n") => flags.docs.line = Some(line),
                _ if let Some(col) = number(value, "-c") => flags.docs.column = Some(col),
                _ if let Some(pos) = number(value, "-p") => flags.docs.position = Some(pos),
                _ if let Some(lang) = value.strip_prefix("-l")
                    && !lang.is_empty()
                    && !lang.contains(['/', '\\']) =>
                {
                    flags.docs.language = Some(lang.to_ascii_uppercase())
                }
                _ => patterns.push(arg.into()),
            }
        }
        anyhow::ensure!(!session, "Missing session file after -openSession");
        if custom.is_some() {
            flags.docs.language = custom
        }
        for path in patterns {
            super::paths::expand(path, recursive, &mut flags.paths)?
        }
        flags.paths.extend(literal);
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
