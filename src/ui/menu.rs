use crate::{
    foundation::catalog::{self, Menu},
    state::{Pad, Popup},
};
use gpui_kit::{prelude::FluentBuilder, *};

fn width(label: &str) -> f32 {
    label.chars().map(|c| if c as u32 >= 0x3000 { 1.85 } else { 1. }).sum::<f32>() * 7.75 + 15.
}
fn item_width(items: &[Menu]) -> f32 {
    items
        .iter()
        .map(|m| width(&m.label) + if m.keys.is_empty() { 49. } else { 148. })
        .fold(176., f32::max)
        .min(510.)
}
fn x_at(idx: usize, s: &crate::foundation::Settings) -> f32 {
    catalog::menus().iter().take(idx).map(|m| width(s.tr(&m.label))).sum()
}

fn localize(items: &mut [Menu], s: &crate::foundation::Settings) {
    for item in items {
        item.label = s.tr(&item.label).to_owned();
        localize(&mut item.items, s);
    }
}

impl Pad {
    pub fn caption(&self, m: &Menu) -> String {
        let key = self.shortcut(m);
        let text = self.settings.tr(&m.label);
        if key.is_empty() { text.into() } else { format!("{text} ({key})") }
    }
    fn items(&self, root: usize) -> Vec<Menu> {
        let menu = &catalog::menus()[root];
        let mut items = menu.items.clone();
        localize(&mut items, &self.settings);
        match menu.label.as_str() {
            "File" if !self.settings.recent.is_empty() => self.recent_menu(&mut items),
            "Language" => self.language_menu(&mut items),
            "Window" => {
                items.retain(|m| m.id != "WINDOW_MRU_FIRST");
                items.extend(
                    self.docs
                        .iter()
                        .enumerate()
                        .map(|(i, d)| Menu::command(format!("{}  {}", i + 1, d.name), format!("tab:{i}"))),
                )
            }
            "Plugins" => {
                let mut commands: Vec<_> =
                    self.settings.plugins.keys().map(|k| Menu::command(k, format!("plugin:{k}"))).collect();
                if !commands.is_empty() {
                    commands.push(Menu::default());
                    commands.append(&mut items);
                    items = commands
                }
            }
            "Macro" => items.extend(self.settings.macros.keys().map(|k| Menu::command(k, format!("macro:{k}")))),
            _ => {}
        }
        items
    }
    pub fn open_menu(&mut self, idx: usize, cx: &mut Context<Self>) {
        self.menu = Popup {
            root: Some(idx),
            levels: vec![(self.items(idx), x_at(idx, &self.settings), 23.)],
            selected: vec![],
        };
        cx.notify()
    }

    pub fn tab_menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let mut items = vec![];
        for key in [
            "FILE_CLOSE",
            "FILE_CLOSEALL_BUT_CURRENT",
            "FILE_CLOSEALL_TOLEFT",
            "FILE_CLOSEALL_TORIGHT",
            "",
            "FILE_SAVE",
            "FILE_SAVEAS",
            "FILE_RELOAD",
            "FILE_RENAME",
            "",
            "EDIT_FULLPATHTOCLIP",
            "FILE_OPEN_FOLDER",
            "EDIT_TOGGLEREADONLY",
            "VIEW_GOTO_ANOTHER_VIEW",
            "VIEW_CLONE_TO_ANOTHER_VIEW",
        ] {
            items.push(if key.is_empty() {
                Menu::default()
            } else {
                catalog::command(key).cloned().unwrap_or_default()
            })
        }
        items.push(Menu::command("Pin Tab", "PIN"));
        localize(&mut items, &self.settings);
        self.menu = Popup { root: None, levels: vec![(items, at.x.into(), at.y.into())], selected: vec![] };
        cx.notify()
    }

    pub fn menu_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.hover();
        let mut row = div()
            .id("menu-bar")
            .flex()
            .items_center()
            .w_full()
            .flex_shrink_0()
            .h(px(23.))
            .overflow_x_scroll()
            .bg(self.color(0xffffff, 0x262626));
        for (i, m) in catalog::menus().iter().enumerate() {
            row = row.child(
                div()
                    .id(("menu", i))
                    .flex()
                    .items_center()
                    .justify_center()
                    .h_full()
                    .flex_shrink_0()
                    .w(px(width(self.settings.tr(&m.label))))
                    .hover(move |s| s.bg(hover))
                    .when(self.menu.root == Some(i), |d| d.bg(hover))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, _, _, cx| {
                            if pad.menu.root == Some(i) {
                                pad.menu = Popup::default();
                                cx.notify()
                            } else {
                                pad.open_menu(i, cx)
                            }
                        }),
                    )
                    .on_hover(cx.listener(move |pad, over: &bool, _, cx| {
                        if *over && pad.menu.root.is_some() && pad.menu.root != Some(i) {
                            pad.open_menu(i, cx)
                        }
                    }))
                    .child(self.settings.tr(&m.label).to_owned()),
            )
        }
        row = row.child(div().flex_1());
        if self.settings.enabled("CHECK_HIDERIGHTSHORTCUTSOFMENUBAR") {
            return row;
        }
        for (label, id) in [("＋", "FILE_NEW"), ("▼", "WINDOW_WINDOWS"), ("✕", "FILE_CLOSE")] {
            row = row.child(
                div()
                    .id(label)
                    .w(px(30.))
                    .text_center()
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |pad, _, w, cx| pad.dispatch(id, w, cx)))
                    .child(label),
            )
        }
        row
    }

    pub fn choose(&mut self, depth: usize, idx: usize, w: &Window, cx: &mut Context<Self>) {
        let Some((items, x, y)) = self.menu.levels.get(depth) else { return };
        let Some(m) = items.get(idx) else { return };
        let mut x = *x + item_width(items) - 3.;
        let y = *y + items.iter().take(idx).map(|m| if m.label.is_empty() { 7. } else { 22. }).sum::<f32>();
        let children = m.items.clone();
        if x + item_width(&children) > f32::from(w.viewport_size().width) {
            x = self.menu.levels[depth].1 - item_width(&children)
        }
        self.menu.selected.truncate(depth);
        self.menu.selected.push(idx);
        self.menu.levels.truncate(depth + 1);
        if !children.is_empty() {
            self.menu.levels.push((children, x, y))
        }
        cx.notify()
    }

    pub fn dropdown(
        &self,
        depth: usize,
        items: &[Menu],
        x: f32,
        y: f32,
        w: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hover = self.hover();
        let screen = w.viewport_size();
        let width = item_width(items).min(screen.width.into());
        let height = items.iter().map(|m| if m.label.is_empty() { 7. } else { 22. }).sum::<f32>() + 6.;
        let top = y.min(f32::from(screen.height) - height).max(if self.menu.root.is_some() { 23. } else { 0. });
        let left = x.min(f32::from(screen.width) - width).max(0.);
        let mut menu = div()
            .id(("popup", depth))
            .absolute()
            .occlude()
            .top(px(top))
            .left(px(left))
            .w(px(width))
            .max_h(screen.height - px(top))
            .overflow_y_scroll()
            .p(px(2.))
            .shadow_lg()
            .border_1()
            .border_color(self.edge())
            .bg(self.bg());
        for (i, item) in items.iter().enumerate() {
            if item.label.is_empty() {
                menu = menu.child(
                    div()
                        .h(px(7.))
                        .flex()
                        .items_center()
                        .pl(px(27.))
                        .child(div().w_full().h(px(1.)).bg(self.edge())),
                );
                continue;
            }
            let cmd = item.id.clone();
            let enabled = self.enabled(&cmd, cx);
            let checked = !cmd.is_empty() && self.checked(&cmd);
            let key = self.shortcut(item).to_owned();
            let mut icon = div()
                .w(px(25.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .mr(px(6.))
                .border_r_1()
                .border_color(self.edge());
            if checked {
                icon = icon.child("✓")
            } else if !cmd.is_empty() && catalog::TOOLBAR.lines().any(|s| s == cmd) {
                icon = icon.child(self.icon(&cmd))
            }
            let mut line = div()
                .id(("entry", depth * 1000 + i))
                .flex()
                .items_center()
                .w_full()
                .h(px(22.))
                .pr(px(9.))
                .when(!enabled, |d| d.opacity(0.45))
                .when(self.menu.selected.get(depth) == Some(&i), |d| d.bg(hover))
                .on_hover(cx.listener(move |pad, over: &bool, w, cx| {
                    if *over && pad.menu.selected.get(depth) != Some(&i) {
                        pad.choose(depth, i, w, cx)
                    }
                }))
                .child(icon)
                .child(div().flex_1().truncate().child(item.label.clone()))
                .child(if item.items.is_empty() { key } else { "▶".into() });
            if enabled {
                line = line.on_click(cx.listener(move |pad, _, w, cx| {
                    if cmd.is_empty() { pad.choose(depth, i, w, cx) } else { pad.dispatch(&cmd, w, cx) }
                }))
            }
            menu = menu.child(line);
        }
        menu
    }
}
