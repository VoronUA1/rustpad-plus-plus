use crate::{
    foundation::{catalog::Menu, platform},
    state::Pad,
};
impl Pad {
    pub(super) fn recent_menu(&self, items: &mut Vec<Menu>) {
        let s = &self.settings;
        let mut paths: Vec<_> = s
            .recent
            .iter()
            .take(s.number("EDIT_MAXNBFILEVAL", 10).min(30))
            .enumerate()
            .map(|(i, path)| {
                let mut label = platform::display(path);
                if s.enabled("RADIO_ONLYFILENAME") {
                    label = path.file_name().unwrap_or_default().to_string_lossy().into_owned()
                } else if s.enabled("RADIO_CUSTOMIZELENTH") {
                    let limit = s.number("EDIT_CUSTOMIZELENGTHVAL", 80).clamp(1, 259);
                    if label.chars().count() > limit {
                        label =
                            format!("…{}", label.chars().skip(label.chars().count() - limit).collect::<String>())
                    }
                }
                Menu::command(format!("{}  {label}", i + 1), format!("recent:{i}"))
            })
            .collect();
        if paths.is_empty() {
            return;
        }
        if s.enabled("CHECK_INSUBMENU") {
            paths = vec![Menu { label: "Recent Files".into(), items: paths, ..Default::default() }]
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
        *items = list;
    }
}
