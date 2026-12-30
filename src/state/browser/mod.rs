mod input;
mod tree;

use super::*;
use crate::foundation::platform;
use std::{path::Path, sync::Arc};
use tree::{Folders, Row, Stamps};

#[derive(Default)]
pub struct Browser {
    pub folders: Folders,
    pub rows: Vec<Row>,
    pub selected: Option<PathBuf>,
    pub scroll: UniformListScrollHandle,
    stamps: Arc<Stamps>,
    request: Arc<()>,
    loading: bool,
    links: bool,
}

impl Browser {
    pub fn stop(&mut self) {
        self.request = Arc::default();
        self.loading = false;
    }

    pub fn index(&self) -> Option<usize> {
        let selected = self.selected.as_ref()?;
        self.rows.iter().position(|r| r.path == *selected)
    }

    pub fn save(&self) -> String {
        serde_json::to_string(&self.folders).unwrap_or_default()
    }

    pub fn restore(&mut self, saved: Option<&String>, legacy: Option<&String>) {
        self.folders = saved.and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
        if self.folders.roots.is_empty()
            && let Some(path) = legacy.filter(|s| !s.is_empty())
        {
            self.folders.add(path.into());
        }
        self.selected = self.folders.roots.first().cloned();
    }

    fn scroll_to_selection(&mut self) {
        if let Some(i) = self.index() {
            self.scroll.scroll_to_item(i, ScrollStrategy::Nearest);
        }
    }
}

fn normalized(path: &Path) -> PathBuf {
    if cfg!(windows) { PathBuf::from(platform::display(path)) } else { path.to_owned() }
}

impl Pad {
    pub fn folder(&mut self, path: PathBuf, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.panel = "VIEW_FILEBROWSER".into();
        let browser = &mut self.workspace.browser;
        let path = normalized(&path);
        if !browser.folders.add(path.clone()) {
            self.alert(self.settings.tr("Remove the existing subfolder first.").to_owned(), cx);
            return;
        }
        browser.selected = Some(path);
        self.read_folders(false, w, cx);
    }

    pub fn read_folders(&mut self, unfold: bool, w: &mut Window, cx: &mut Context<Self>) {
        let browser = &mut self.workspace.browser;
        browser.stop();
        let request = Arc::downgrade(&browser.request);
        let active = request.clone();
        browser.loading = true;
        let links = self.settings.enabled("CHECK_ALOOWSIMLINKFAW");
        browser.links = links;
        let folders = browser.folders.clone();
        self.work(
            w,
            cx,
            move || Ok(folders.read(unfold, links, &request)),
            move |pad, result, _, _| {
                let Some((folders, rows, stamps)) = result else { return };
                let browser = &mut pad.workspace.browser;
                if active.strong_count() == 0 {
                    return;
                }
                browser.loading = false;
                browser.folders = folders;
                browser.rows = rows;
                browser.stamps = Arc::new(stamps);
                while browser.index().is_none() {
                    let Some(old) = browser.selected.take() else { break };
                    browser.selected = old.parent().map(Path::to_owned);
                }
                if browser.selected.is_none() {
                    browser.selected = browser.folders.roots.first().cloned();
                }
                browser.scroll_to_selection();
            },
        );
    }

    pub fn check_folders(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let browser = &mut self.workspace.browser;
        if self.workspace.panel != "VIEW_FILEBROWSER" || browser.loading || browser.stamps.is_empty() {
            return;
        }
        if browser.links != self.settings.enabled("CHECK_ALOOWSIMLINKFAW") {
            self.read_folders(false, w, cx);
            return;
        }
        let stamps = browser.stamps.clone();
        browser.loading = true;
        let request = Arc::downgrade(&browser.request);
        let active = request.clone();
        self.work(
            w,
            cx,
            move || Ok(tree::changed(&stamps, &request)),
            move |pad, changed, w, cx| {
                if active.strong_count() > 0 {
                    pad.workspace.browser.loading = false;
                    if changed {
                        pad.read_folders(false, w, cx);
                    }
                }
            },
        )
    }

    pub fn browser_select(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let browser = &mut self.workspace.browser;
        browser.selected = browser.rows.get(i).map(|r| r.path.clone());
        browser.scroll_to_selection();
        self.projects.focus.focus(w, cx);
        cx.notify();
    }

    pub fn browser_command(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let browser = &mut self.workspace.browser;
        match id {
            "BROWSER_ADD" => return self.dispatch("FILE_OPENFOLDERASWORKSPACE", w, cx),
            "BROWSER_CLEAR" => browser.folders = Folders::default(),
            "BROWSER_FOLD" => browser.folders.expanded.clear(),
            "BROWSER_UNFOLD" | "BROWSER_REFRESH" => (),
            "BROWSER_LOCATE" => {
                let Some(path) = self.docs[self.active].path.as_deref() else { return };
                let path = normalized(path);
                if !browser.folders.reveal(&path) {
                    return;
                }
                browser.selected = Some(path);
            }
            _ => {
                let Some(i) = browser.index() else { return };
                let row = &browser.rows[i];
                let path = row.path.clone();
                let dir = if row.directory { path.as_path() } else { path.parent().unwrap_or(&path) };
                match id {
                    "BROWSER_REMOVE" if row.depth == 0 => browser.folders.remove(&path),
                    "BROWSER_OPEN" if row.directory => {
                        if row.open {
                            browser.folders.expanded.remove(&path);
                        } else {
                            browser.folders.expanded.insert(path);
                        }
                    }
                    "BROWSER_OPEN" => return self.open_paths(vec![path], w, cx),
                    "BROWSER_PATH" => return self.copy(platform::display(&path), cx),
                    "BROWSER_NAME" => {
                        return self.copy(path.file_name().unwrap_or_default().to_string_lossy().into_owned(), cx);
                    }
                    "BROWSER_SYSTEM" => return cx.open_with_system(&path),
                    "BROWSER_EXPLORER" => return cx.open_with_system(dir),
                    "BROWSER_CMD" | "BROWSER_POWERSHELL" => return self.terminal(dir, id == "BROWSER_CMD", w, cx),
                    "BROWSER_FIND" => {
                        let value = platform::display(dir);
                        self.search("FINDINFILES", w, cx);
                        self.query.directory = value.clone();
                        self.fields[2].update(cx, |f, cx| f.set_value(value, w, cx));
                        return;
                    }
                    _ => return,
                }
            }
        }
        self.read_folders(id == "BROWSER_UNFOLD", w, cx);
    }
}
