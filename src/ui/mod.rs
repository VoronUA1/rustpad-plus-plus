mod bindings;
mod browser;
mod changes;
mod character_range;
mod chrome;
mod column;
mod completion;
mod dialogs;
mod dock;
mod document_list;
mod edges;
mod editor;
mod find;
mod find_options;
mod gutter;
mod history;
mod incremental;
mod jump;
mod language;
mod macros;
mod mapper;
mod menu;
mod outline;
mod panels;
mod preferences;
mod projects;
mod results;
mod run;
mod shortcuts;
mod splitter;
mod switcher;
pub(crate) mod symbols;
mod tab_menu;
mod tabs;
mod wheel;
mod windows;

use crate::state::{Document, Pad, Popup};
use gpui_kit::{
    component::{
        Sizable,
        input::{Editor, GutterStyle},
    },
    prelude::FluentBuilder,
    *,
};

#[derive(Clone, PartialEq, Action)]
#[action(namespace=rustpad,no_json)]
struct EditorCommand(String);

impl Pad {
    fn color(&self, light: u32, dark: u32) -> Hsla {
        rgb(if self.dark { dark } else { light }).into()
    }
    fn surface(&self, id: &str, light: u32, dark: u32) -> Hsla {
        if !self.dark {
            return rgb(light).into();
        }
        let s = &self.settings;
        if s.enabled("RADIO_DARKMODE_CUSTOMIZED")
            && let Some(&v) = s.theme_colors.get(id)
        {
            return rgb(v).into();
        }
        let tint = [
            ("RED", 0x190000),
            ("GREEN", 0x001600),
            ("BLUE", 0x00001d),
            ("CYAN", 0x001619),
            ("OLIVE", 0x161500),
            ("PURPLE", 0x150018),
        ]
        .into_iter()
        .find_map(|(tone, t)| s.enabled(&format!("RADIO_DARKMODE_{tone}")).then_some(t))
        .unwrap_or(0);
        rgb(if dark < 0x909090 { dark + tint } else { dark }).into()
    }
    fn bg(&self) -> Hsla {
        self.surface("CUSTOMIZED_COLOR3_STATIC", 0xf0f0f0, 0x303030)
    }
    fn paper(&self) -> Hsla {
        self.surface("CUSTOMIZED_COLOR1_STATIC", 0xffffff, 0x202020)
    }
    fn ink(&self) -> Hsla {
        self.surface("CUSTOMIZED_COLOR6_STATIC", 0x101010, 0xeeeeee)
    }
    fn edge(&self) -> Hsla {
        self.surface("CUSTOMIZED_COLOR9_STATIC", 0xc6c6c6, 0x525252)
    }
    fn hover(&self) -> Hsla {
        self.surface("CUSTOMIZED_COLOR2_STATIC", 0xd6eafa, 0x414f61)
    }
}

impl Render for Pad {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_syntax(cx);
        self.update_document_list(cx);
        self.update_outline(w, cx);
        self.clear_stale_previews();
        self.update_map(w, cx);
        let title = self.window_title();
        if title != self.title {
            w.set_window_title(&title);
            self.title = title
        }
        let full = self.workspace.compact || self.workspace.distraction;
        let split = self.workspace.second.is_some();
        let modal = !self.dialog.is_empty();
        let mut root = div()
            .id("pad")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .font_family(".SystemUIFont")
            .text_size(px(14.))
            .text_color(self.ink())
            .bg(self.bg())
            .on_modifiers_changed(cx.listener(|pad, e: &ModifiersChangedEvent, w, cx| {
                if !e.modifiers.control
                    && !e.modifiers.platform
                    && !pad.workspace.wheel_switch
                    && !pad.workspace.switching.is_empty()
                {
                    pad.finish_switch(!pad.waiting && pad.dialog.is_empty(), w, cx)
                }
            }))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|pad, _, w, cx| pad.navigate_tab(false, w, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|pad, _, w, cx| pad.navigate_tab(true, w, cx)),
            )
            .on_action(cx.listener(|pad, command: &EditorCommand, w, cx| pad.dispatch(&command.0, w, cx)))
            .on_drop(
                cx.listener(|pad, paths: &ExternalPaths, w, cx| pad.open_paths(paths.paths().to_vec(), w, cx)),
            );
        let tabs = self.visible_tabs(full);
        if !full {
            if !self.settings.enabled("CHECK_HIDEMENUBAR") || self.menu.root.is_some() {
                root = root.child(self.menu_bar(cx));
            }
            if self.settings.toolbar {
                root = root.child(self.toolbar(w, cx))
            }
            if !split && tabs == Some(false) {
                root = root.child(self.tabs(false, false, cx))
            }
        }
        if self.incremental.visible && self.settings.enabled("INC_TOP") {
            root = root.child(self.incremental_bar(cx));
        }
        let mut work = div().flex().flex_1().min_h_0().w_full().bg(self.bg());
        if !full && !self.workspace.panel.is_empty() {
            work = work.child(self.sidebar(cx))
        }
        if self.workspace.distraction {
            work = work.px(w.viewport_size().width
                * (self.settings.number("DISTRACTIONFREE_SLIDER", 4).min(16) as f32 * 0.025))
        }
        if split {
            work = work.child(self.split_area(tabs, cx));
        } else {
            if tabs == Some(true) {
                work = work.child(self.tabs(true, false, cx))
            }
            work = work.child(self.editor(self.doc(), &self.doc().input, false, cx));
        }
        if !full && !self.workspace.dock.active.is_empty() {
            work = work.child(self.right_dock(cx));
        }
        if self.workspace.udl.docked {
            work = work.child(self.language_view(cx))
        }
        root = root.child(work);
        if self.incremental.visible && !self.settings.enabled("INC_TOP") {
            root = root.child(self.incremental_bar(cx));
        }
        if self.workspace.results_visible {
            root = root.child(self.results(cx))
        }
        if self.settings.status && !full {
            root = root.child(self.status(cx))
        }
        if self.dialog == "keys" {
            if self.workspace.mapper.creating {
                root = root.child(self.mapper_edit(cx));
            } else {
                root = root.child(self.mapper_view(cx));
            }
        }
        if self.dialog == "language" {
            root = root.child(self.language_view(cx))
        }
        if self.dialog == "windows" {
            root = root.child(self.windows_view(cx));
        }
        if self.completion_visible(w, cx) || self.signature_visible(w, cx) {
            root = root.child(self.completion_popup(w, cx));
        }
        if let Some(snapshot) = self.tab_snapshot() {
            root = root.child(snapshot);
        }
        if !self.menu.levels.is_empty() {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .top(px(if self.menu.root.is_some() { 23. } else { 0. }))
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|pad, _, _, cx| {
                            pad.menu = Popup::default();
                            cx.notify()
                        }),
                    ),
            );
            for (depth, (items, x, y)) in self.menu.levels.iter().enumerate() {
                root = root.child(self.dropdown(depth, items, *x, *y, w, cx));
            }
        }
        if matches!(self.dialog.as_str(), "settings" | "style") {
            root = root.child(self.preferences_view(w, cx))
        } else if modal && !matches!(self.dialog.as_str(), "windows" | "keys" | "language") {
            root = root.child(self.dialog_view(cx))
        } else if !self.workspace.switching.is_empty() {
            root = root.child(self.tab_switcher(w, cx))
        }
        root
    }
}
