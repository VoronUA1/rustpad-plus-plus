use super::*;

fn panel_option(id: &str) -> Option<&'static str> {
    Some(match id {
        "EDIT_CLIPBOARDHISTORY_PANEL" => "CHECK_CLIPBOARDHISTORY",
        "VIEW_DOCLIST" | "WINDOW_WINDOWS" => "CHECK_DOCLIST",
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
        values.remove("last_panel");
        values.remove("panel_folder");
        let id = &self.workspace.panel;
        if panel_option(id).is_some() {
            values.insert("last_panel".into(), id.clone());
            if let Some(path) = &self.workspace.folder
                && (id == "VIEW_FILEBROWSER" || id.starts_with("VIEW_PROJECT_"))
            {
                values.insert("panel_folder".into(), crate::foundation::platform::display(path));
            }
        }
    }

    pub fn restore_panel(&mut self, isolated: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.settings.values.get("last_panel") else { return };
        let Some(option) = panel_option(id) else { return };
        if isolated && !self.settings.enabled(option) {
            return;
        }
        self.workspace.panel = id.clone();
        if (id == "VIEW_FILEBROWSER" || id.starts_with("VIEW_PROJECT_"))
            && let Some(path) = self.settings.values.get("panel_folder").filter(|path| !path.is_empty())
        {
            self.folder(path.into(), w, cx)
        }
    }
}
