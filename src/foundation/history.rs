use super::{Settings, platform};
use std::path::{Path, PathBuf};

pub const COMMANDS: [(&str, &str); 3] = [
    ("FILE_RESTORELASTCLOSEDFILE", "Restore Recent Closed File"),
    ("OPEN_ALL_RECENT_FILE", "Open All Recent Files"),
    ("CLEAN_RECENT_FILE_LIST", "Empty Recent Files List"),
];

impl Settings {
    pub fn history_limit(&self) -> usize {
        self.number("EDIT_MAXNBFILEVAL", 10).min(30)
    }

    pub fn prepare_history(&mut self) {
        self.recent.truncate(self.history_limit());
        if !self.enabled("CHECK_DONTCHECKHISTORY") {
            self.recent.retain(|path| path.is_file());
        }
    }

    pub fn remove_recent(&mut self, path: &Path) {
        self.recent.retain(|p| {
            p != path && !(cfg!(windows) && platform::display(p).eq_ignore_ascii_case(&platform::display(path)))
        });
    }

    pub fn remember_closed(&mut self, path: PathBuf) {
        self.remove_recent(&path);
        self.recent.insert(0, path);
        self.recent.truncate(self.history_limit());
    }

    pub fn recent_label(&self, path: &Path) -> String {
        let filename = path.file_name().unwrap_or_default().to_string_lossy();
        if self.enabled("RADIO_ONLYFILENAME") {
            return filename.into_owned();
        }
        let full = platform::display(path);
        let size = full.chars().count();
        if !self.enabled("RADIO_CUSTOMIZELENTH") {
            if size < 260 {
                return full;
            }
            return format!(
                "{}...{}",
                full.chars().take(127).collect::<String>(),
                full.chars().skip(size - 130).collect::<String>()
            );
        }
        let limit = self.number("EDIT_CUSTOMIZELENGTHVAL", 80).clamp(1, 259);
        if size <= limit {
            return full;
        }
        let tail = filename.chars().count() + 4;
        if tail >= limit {
            let mut compact: String = filename.chars().take(limit.saturating_sub(3)).collect();
            compact.push_str(&".".repeat(limit.min(3)));
            return compact;
        }
        let head = full.chars().take(limit - tail).collect::<String>();
        format!("{head}...{}{filename}", std::path::MAIN_SEPARATOR)
    }
}
