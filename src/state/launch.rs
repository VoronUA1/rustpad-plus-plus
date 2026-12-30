use super::*;
use crate::app::arguments::Launch;

impl Pad {
    pub fn apply_launch(&mut self, launch: Launch) {
        if launch.readonly() {
            for doc in &mut self.docs {
                doc.readonly = true
            }
        }
        self.workspace.launch = launch;
    }

    pub fn window_title(&self) -> String {
        let doc = self.doc();
        let mut title = format!(
            "{}{} - Rustpad++",
            if doc.changed() { "*" } else { "" },
            if self.settings.enabled("CHECK_SHORTTITLE") { doc.name.clone() } else { doc.title() }
        );
        if !self.workspace.launch.title.is_empty() {
            title.push_str(" - ");
            title.push_str(&self.workspace.launch.title);
        }
        title
    }

    pub fn forbidden(&self, id: &str) -> bool {
        self.workspace.launch.forbid_save
            && matches!(
                id,
                "FILE_SAVE"
                    | "FILE_SAVEALL"
                    | "FILE_SAVEAS"
                    | "FILE_SAVECOPYAS"
                    | "FILE_RENAME"
                    | "EDIT_TOGGLEREADONLY"
                    | "EDIT_CLEARREADONLYFORALLDOCS"
            )
            || self.workspace.launch.no_plugins && (id.starts_with("plugin:") || id == "SETTING_IMPORTPLUGIN")
    }
}
