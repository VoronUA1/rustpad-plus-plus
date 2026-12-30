use super::*;
use crate::foundation::catalog::{self, Menu};

impl Pad {
    pub(super) fn tab_drop_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let items = [
            ("Move to Other View", "VIEW_GOTO_ANOTHER_VIEW"),
            ("Clone to Other View", "VIEW_CLONE_TO_ANOTHER_VIEW"),
        ]
        .map(|(title, id)| Menu::command(self.settings.tr(title), id));
        self.menu = Popup::new(None, items.into(), at.x.into(), at.y.into());
        cx.notify()
    }

    pub(super) fn tab_color(&self, index: usize) -> Hsla {
        let i = index.clamp(1, 5) - 1;
        let start = if self.dark { 43 } else { 38 };
        let palette = if self.dark {
            [0x504d30, 0x374f30, 0x304250, 0x503c30, 0x4c3050]
        } else {
            [0xf3eebc, 0xd4f3bc, 0xbcd1f3, 0xf3ccbc, 0xedbcf3]
        };
        rgb(self.settings.color(&format!("widget_{}_bgColor", start + i)).unwrap_or(palette[i])).into()
    }
    pub fn tab_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let command = |key: &str, label: &str| {
            let mut item = catalog::command(key).cloned().unwrap_or_else(|| Menu::command(label, key));
            if !label.is_empty() {
                item.label = label.into()
            }
            item.label = self.settings.tr(&item.label).into();
            item
        };
        let group = |title: &str, items: Vec<Menu>| Menu {
            label: self.settings.tr(title).into(),
            items,
            ..Default::default()
        };
        let items = vec![
            command("FILE_CLOSE", ""),
            group(
                "Close Multiple Tabs",
                vec![
                    command("FILE_CLOSEALL_BUT_CURRENT", "Close All BUT This"),
                    command("FILE_CLOSEALL_BUT_PINNED", "Close All BUT Pinned"),
                    command("FILE_CLOSEALL_TOLEFT", ""),
                    command("FILE_CLOSEALL_TORIGHT", ""),
                    command("FILE_CLOSEALL_UNCHANGED", ""),
                ],
            ),
            command(
                "PIN",
                if self.doc().pinned && self.settings.enabled("CHECK_ENABLETABPIN") {
                    "Unpin Tab"
                } else {
                    "Pin Tab"
                },
            ),
            command("FILE_SAVE", ""),
            command("FILE_SAVEAS", ""),
            group(
                "Open into",
                vec![
                    command("FILE_OPEN_FOLDER", "Open Containing Folder in Explorer"),
                    command("FILE_OPEN_CMD", "Open Containing Folder in cmd"),
                    command("FILE_OPEN_POWERSHELL", "Open Containing Folder in PowerShell"),
                    command("FILE_CONTAININGFOLDERASWORKSPACE", "Open Containing Folder as Workspace"),
                    Menu::default(),
                    command("FILE_OPEN_DEFAULT_VIEWER", ""),
                ],
            ),
            command("FILE_RENAME", "Rename"),
            command("FILE_DELETE", "Move to Recycle Bin"),
            command("FILE_RELOAD", "Reload"),
            command("FILE_PRINT", "Print"),
            Menu::default(),
            command("EDIT_TOGGLEREADONLY", "Read-Only in Rustpad++"),
            command(
                "EDIT_TOGGLESYSTEMREADONLY",
                if cfg!(windows) { "Read-Only Attribute in Windows" } else { "Read-only file attribute" },
            ),
            Menu::default(),
            group(
                "Copy to Clipboard",
                vec![
                    command("EDIT_FULLPATHTOCLIP", "Copy Full File Path"),
                    command("EDIT_FILENAMETOCLIP", "Copy Filename"),
                    command("EDIT_CURRENTDIRTOCLIP", "Copy Current Dir. Path"),
                ],
            ),
            group(
                "Move Document",
                vec![
                    command("VIEW_GOTO_START", ""),
                    command("VIEW_GOTO_END", ""),
                    Menu::default(),
                    command("VIEW_GOTO_ANOTHER_VIEW", ""),
                    command("VIEW_CLONE_TO_ANOTHER_VIEW", ""),
                    command("VIEW_GOTO_NEW_INSTANCE", ""),
                    command("VIEW_LOAD_IN_NEW_INSTANCE", ""),
                ],
            ),
            group(
                "Apply Color to Tab",
                ["1", "2", "3", "4", "5", "NONE"]
                    .iter()
                    .map(|n| command(&format!("VIEW_TAB_COLOUR_{n}"), ""))
                    .collect(),
            ),
        ];
        self.menu = Popup::new(None, items, at.x.into(), at.y.into());
        cx.notify();
    }
}
