use super::*;

fn panel_option(id: &str) -> Option<&'static str> {
    Some(match id {
        "EDIT_CLIPBOARDHISTORY_PANEL" => "CHECK_CLIPBOARDHISTORY",
        "VIEW_DOCLIST" => "CHECK_DOCLIST",
        "EDIT_CHAR_PANEL" => "CHECK_CHARPANEL",
        "VIEW_FILEBROWSER" => "CHECK_FILEBROWSER",
        "VIEW_PROJECT_PANEL_1" | "VIEW_PROJECT_PANEL_2" | "VIEW_PROJECT_PANEL_3" => "CHECK_PROJECTPANEL",
        "VIEW_DOC_MAP" => "CHECK_DOCMAP",
        "VIEW_FUNC_LIST" => "CHECK_FUNCLIST",
        _ => return None,
    })
}

impl Pad {
    pub fn remember_panel(&mut self) {
        let values = &mut self.settings.values;
        let dock = &self.workspace.dock;
        values.insert("right_tabs".into(), dock.tabs.join(","));
        values.insert("right_active".into(), dock.active.into());
        values.remove("last_panel");
        values.remove("panel_folder");
        let id = &self.workspace.panel;
        if panel_option(id).is_some() {
            values.insert("last_panel".into(), id.clone());
        }
        values.insert("panel_folders".into(), self.workspace.browser.save());
    }

    pub fn restore_panel(&mut self, isolated: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !isolated || self.settings.enabled("CHECK_PROJECTPANEL") {
            self.restore_projects(w, cx);
        }
        if !isolated || self.settings.enabled("CHECK_FILEBROWSER") {
            let values = &self.settings.values;
            self.workspace.browser.restore(values.get("panel_folders"), values.get("panel_folder"));
        }
        let values = &self.settings.values;
        let allowed = |id: &str| panel_option(id).is_some_and(|option| !isolated || self.settings.enabled(option));
        for id in values
            .get("right_tabs")
            .into_iter()
            .flat_map(|s| s.split(','))
            .chain(values.get("right_active").map(String::as_str))
        {
            if allowed(id) {
                self.workspace.dock.open(id);
            }
        }
        let Some(id) = self.settings.values.get("last_panel") else { return };
        let id = if id == "WINDOW_WINDOWS" { "VIEW_DOCLIST" } else { id.as_str() };
        let Some(option) = panel_option(id) else { return };
        if isolated && !self.settings.enabled(option) {
            return;
        }
        if matches!(id, dock::MAP | dock::FUNCTIONS) {
            self.workspace.dock.open(id);
            return;
        }
        self.workspace.panel = id.to_owned();
        self.projects.available = self.project_index().is_some();
        if id == "VIEW_FILEBROWSER" {
            self.read_folders(false, w, cx);
        }
    }
}
