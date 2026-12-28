mod bindings;
mod chrome;
mod dialogs;
mod find;
mod history;
mod menu;
mod panels;
mod preferences;
mod shortcuts;
mod switcher;
mod tabs;
mod wheel;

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

    fn editor(
        &self,
        doc: &Document,
        input: &Entity<gpui_kit::component::input::EditorState>,
        right: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let commands = self.settings.context.clone();
        let locale = self.settings.locale();
        let size = (i32::from(self.settings.font_size()) + self.zoom(right)).clamp(6, 96) as f32;
        let gutter = GutterStyle::default()
            .with_gap(px(9.))
            .with_line_number_color(
                self.settings.colors.get("numbers").map_or(self.color(0x808080, 0x999999), |n| rgb(*n).into()),
            )
            .with_active_line_number_color(self.settings.color("numbers").map_or(self.ink(), |n| rgb(n).into()));
        div()
            .relative()
            .flex_1()
            .h_full()
            .min_w_0()
            .overflow_hidden()
            .child(self.wheel_layer(Some(input.clone()), right, cx))
            .when(!self.settings.enabled("CHECK_NOEDGE"), |d| {
                d.border(px(self.settings.number("BORDERWIDTH_SLIDER", 2).min(30) as f32 * 0.5))
            })
            .pl(px(self.settings.number("PADDINGLEFT_SLIDER", 0).min(30) as f32))
            .pr(px(self.settings.number("PADDINGRIGHT_SLIDER", 0).min(30) as f32))
            .border_color(self.edge())
            .bg(self.settings.color("background").map_or(self.paper(), |n| rgb(n).into()))
            .child(
                Editor::new(input)
                    .context_menu(move |mut menu, _, _| {
                        for command in &commands {
                            if command.is_empty() {
                                menu = menu.separator()
                            } else if let Some(item) = crate::foundation::catalog::command(command) {
                                menu = menu.menu(
                                    locale.translate(&item.label).to_owned(),
                                    Box::new(EditorCommand(command.clone())),
                                )
                            }
                        }
                        menu
                    })
                    .xsmall()
                    .appearance(false)
                    .bordered(false)
                    .gutter_style(gutter)
                    .readonly(doc.readonly || doc.monitoring || self.waiting)
                    .font_family(self.settings.font_family().to_owned())
                    .text_color(self.settings.color("foreground").map_or(self.ink(), |n| rgb(n).into()))
                    .when(self.settings.enabled("BOLD_CHECK"), |d| d.font_weight(FontWeight::BOLD))
                    .when(self.settings.enabled("ITALIC_CHECK"), Styled::italic)
                    .when(self.settings.enabled("UNDERLINE_CHECK"), Styled::underline)
                    .text_size(px(size))
                    .line_height(px((size * 1.15).round()))
                    .p_0()
                    .size_full()
                    .h(relative(1.)),
            )
    }
}

impl Render for Pad {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_syntax(cx);
        let title = format!(
            "{}{} - Rustpad++",
            if self.doc().changed() { "*" } else { "" },
            if self.settings.enabled("CHECK_SHORTTITLE") { self.doc().name.clone() } else { self.doc().title() }
        );
        if title != self.title {
            w.set_window_title(&title);
            self.title = title
        }
        let full = self.workspace.compact || self.workspace.distraction;
        let split = self.docs.iter().find(|d| Some(d.id) == self.workspace.second);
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
        if !full {
            if !self.settings.enabled("CHECK_HIDEMENUBAR") || self.menu.root.is_some() {
                root = root.child(self.menu_bar(cx));
            }
            if self.settings.toolbar {
                root = root.child(self.toolbar(cx))
            }
            if !self.workspace.hide_tabs && !self.settings.enabled("CHECK_TAB_HIDE") {
                root = root.child(self.tabs(cx))
            }
        }
        let mut work = div().flex().flex_1().min_h_0().w_full().bg(self.bg());
        if !full && !self.workspace.panel.is_empty() {
            work = work.child(self.sidebar(cx))
        }
        if self.workspace.distraction {
            work = work.px(w.viewport_size().width
                * (self.settings.number("DISTRACTIONFREE_SLIDER", 4).min(16) as f32 * 0.025))
        }
        if let Some(second) = split
            && self.workspace.right_active
        {
            work = work.child(self.editor(second, &second.input, !self.workspace.right_active, cx))
        }
        work = work.child(self.editor(
            self.doc(),
            &self.doc().input,
            split.is_some() && self.workspace.right_active,
            cx,
        ));
        if let Some(second) = split
            && !self.workspace.right_active
        {
            work = work.child(self.editor(second, &second.input, !self.workspace.right_active, cx))
        }
        if let Some((id, mirror)) = &self.workspace.mirror
            && let Some(source) = self.docs.iter().find(|d| d.id == *id)
        {
            work = work.child(self.editor(source, mirror, true, cx))
        }
        root = root.child(work);
        if self.workspace.results_visible {
            root = root.child(self.results(cx))
        }
        if self.settings.status && !full {
            root = root.child(self.status(cx))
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
        } else if modal {
            root = root.child(self.dialog_view(cx))
        } else if !self.workspace.switching.is_empty() {
            root = root.child(self.tab_switcher(w, cx))
        }
        root
    }
}
