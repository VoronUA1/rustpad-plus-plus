use super::*;
fn limits(id: &str) -> (usize, usize, usize) {
    match id {
        "CARETBLINKRATE_SLIDER" => (1, 50, 12),
        "CARETLINEFRAME_WIDTH_SLIDER" => (1, 6, 1),
        "AUTOC_CHAR_SLIDER" => (1, 9, 1),
        "SC_PERCENTAGE_SLIDER" => (25, 100, 78),
        "PADDINGLEFT_SLIDER" | "PADDINGRIGHT_SLIDER" => (0, 30, 0),
        "DISTRACTIONFREE_SLIDER" => (0, 16, 4),
        "BORDERWIDTH_SLIDER" => (0, 30, 2),
        _ => (0, 0, 0),
    }
}
impl Pad {
    pub(crate) fn set_slider(&mut self, id: &str, index: usize, cx: &mut Context<Self>) {
        let (min, max, _) = limits(id);
        let index = index.clamp(min, max);
        if self.slider_value(id) == index {
            return;
        }
        self.settings.values.insert(id.into(), index.to_string());
        if id == "CARETBLINKRATE_SLIDER" {
            gpui_kit::component::Theme::global_mut(cx).cursor_blink = self.caret_blink();
        }
        cx.notify()
    }

    pub(super) fn slider_value(&self, id: &str) -> usize {
        let (min, max, default) = limits(id);
        self.settings.number(id, default).clamp(min, max)
    }
    pub(super) fn slider(&self, id: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let (min, max, _) = limits(id);
        let count = max.abs_diff(min) + 1;
        let mut track = div()
            .id(id)
            .size_full()
            .flex()
            .items_center()
            .relative()
            .child(div().absolute().top(relative(0.4)).w_full().h(px(4.)).bg(self.edge()));
        for index in min..=max {
            let current = self.slider_value(id) == index;
            let active = max > min
                && (id != "CARETLINEFRAME_WIDTH_SLIDER" || self.settings.enabled("RADIO_CLM_FRAME"))
                && (id != "AUTOC_CHAR_SLIDER" || self.settings.enabled("AUTOC_ENABLECHECK"))
                && (id != "SC_PERCENTAGE_SLIDER" || self.settings.enabled("SC_TRANSPARENT_CHECK"));
            track = track.child(
                div()
                    .id((id, index))
                    .h_full()
                    .w(relative(1. / count as f32))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(current, |d| {
                        d.child(div().w(px(8.)).h(px(16.)).flex_shrink_0().bg(if active {
                            rgb(0x0078d7).into()
                        } else {
                            self.edge()
                        }))
                    })
                    .when(active, |d| {
                        d.on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |pad, _, _, cx| pad.set_slider(id, index, cx)),
                        )
                        .on_mouse_move(cx.listener(
                            move |pad, event: &MouseMoveEvent, _, cx| {
                                if event.pressed_button == Some(MouseButton::Left) {
                                    pad.set_slider(id, index, cx)
                                }
                            },
                        ))
                    }),
            )
        }
        track
    }
    pub(super) fn tone_picker(&self, id: &'static str, cx: &mut Context<Self>) -> impl IntoElement {
        let enabled = if id == "toolbar" {
            self.settings.fluent() && self.settings.enabled("RADIO_CUSTOMCOLOR")
        } else {
            self.dark && self.settings.enabled("RADIO_DARKMODE_CUSTOMIZED")
        };
        let color = self
            .settings
            .theme_colors
            .get(id)
            .map_or(if id == "toolbar" { rgb(0x0078d4).into() } else { self.bg() }, |&v| rgb(v).into());
        div().id(id).size_full().border_1().border_color(self.color(0x828282, 0x999999)).bg(color).when(
            enabled,
            |d| {
                d.on_click(cx.listener(move |pad, _, _, cx| {
                    pad.workspace.form.dropdown = id.into();
                    cx.notify()
                }))
            },
        )
    }
}
