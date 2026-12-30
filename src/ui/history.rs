use crate::{
    foundation::{catalog::Menu, history::COMMANDS},
    state::Pad,
};
impl Pad {
    pub(super) fn recent_menu(&self, items: &mut Vec<Menu>) {
        let s = &self.settings;
        let mut paths: Vec<_> = s
            .recent
            .iter()
            .take(s.history_limit())
            .enumerate()
            .map(|(i, path)| {
                let label = s.recent_label(path);
                let mut item = Menu::command(format!("{}: {label}", i + 1), format!("recent:{i}"));
                item.mnemonic = char::from_digit(((i + 1) % 10) as u32, 10);
                item
            })
            .collect();
        if paths.is_empty() {
            return;
        }
        paths.push(Menu::default());
        for (id, label) in COMMANDS {
            let mut item = Menu::command(s.tr(label), id);
            if id == "FILE_RESTORELASTCLOSEDFILE" {
                item.keys.push("Ctrl+Shift+T".into());
            }
            paths.push(item);
        }
        if s.enabled("CHECK_INSUBMENU") {
            paths = vec![Menu {
                label: s.tr("Recent Files").into(),
                mnemonic: Some('r'),
                items: paths,
                ..Default::default()
            }]
        }
        paths.push(Menu::default());
        let at = items.len().saturating_sub(1);
        items.splice(at..at, paths);
    }
    pub(super) fn language_menu(&self, items: &mut Vec<Menu>) {
        let mut list = vec![];
        for mut item in items.drain(..) {
            if self.settings.enabled(&item.id) {
                continue;
            }
            if !item.items.is_empty() && item.label.len() == 1 {
                item.items.retain(|m| !self.settings.enabled(&m.id));
                if item.items.is_empty() || !self.settings.enabled("CHECK_LANGMENUCOMPACT") {
                    list.extend(item.items);
                    continue;
                }
            }
            list.push(item)
        }
        list.extend(
            self.workspace
                .languages
                .languages
                .iter()
                .map(|lang| Menu::command(lang.name.clone(), format!("LANG_UDL:{}", lang.name))),
        );
        *items = list;
    }
}
