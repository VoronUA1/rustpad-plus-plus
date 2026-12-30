use super::*;

impl Pad {
    pub fn browser_menu(&mut self, global: bool, at: Point<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let browser = &self.workspace.browser;
        let mut items = vec![];
        let mut add = |label: &str, id: &str| items.push(Menu::command(self.settings.tr(label), id));
        if let Some(row) = browser.index().filter(|_| !global).map(|i| &browser.rows[i]) {
            if row.depth == 0 {
                add("Remove", "BROWSER_REMOVE");
                add("", "");
            }
            if !row.directory {
                add("Open", "BROWSER_OPEN");
            }
            add("Copy path", "BROWSER_PATH");
            if row.directory {
                add("Find in Files...", "BROWSER_FIND");
            } else {
                add("Copy file name", "BROWSER_NAME");
                add("Run by system", "BROWSER_SYSTEM");
            }
            add("", "");
            add("Explorer here", "BROWSER_EXPLORER");
            add("CMD here", "BROWSER_CMD");
            if cfg!(windows) {
                add("PowerShell here", "BROWSER_POWERSHELL");
            }
        } else {
            add("Add", "BROWSER_ADD");
            if !browser.folders.roots.is_empty() {
                add("Remove All", "BROWSER_CLEAR");
            }
        }
        self.projects.focus.focus(w, cx);
        self.menu = Popup::new(None, items, at.x.into(), at.y.into());
        cx.notify();
    }

    pub fn browser_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.workspace.panel != "VIEW_FILEBROWSER" {
            return false;
        }
        let browser = &self.workspace.browser;
        let i = browser.index().unwrap_or_default();
        let row = browser.rows.get(i);
        let last = browser.rows.len().saturating_sub(1);
        match k.key.as_str() {
            "escape" => self.focus(w, cx),
            "f10" if k.modifiers.shift => self.browser_menu(false, point(px(30.), px(120.)), w, cx),
            "delete" => self.dispatch("BROWSER_REMOVE", w, cx),
            "f5" => self.dispatch("BROWSER_REFRESH", w, cx),
            "enter" => self.dispatch("BROWSER_OPEN", w, cx),
            "left" if row.is_some_and(|r| r.open) => self.dispatch("BROWSER_OPEN", w, cx),
            "right" if row.is_some_and(|r| r.directory && !r.open) => self.dispatch("BROWSER_OPEN", w, cx),
            key => {
                let target = match key {
                    "up" => i.saturating_sub(1),
                    "down" => (i + 1).min(last),
                    "home" => 0,
                    "end" => last,
                    "left" => browser.rows[..i].iter().rposition(|r| r.depth < browser.rows[i].depth).unwrap_or(i),
                    "right" if browser.rows.get(i + 1).is_some_and(|r| r.depth > browser.rows[i].depth) => i + 1,
                    "right" => i,
                    _ => return false,
                };
                self.browser_select(target, w, cx);
            }
        }
        true
    }
}
