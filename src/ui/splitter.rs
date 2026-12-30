use super::*;
use crate::foundation::catalog::Menu;

#[derive(Clone)]
struct Divider;

impl Render for Divider {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl Pad {
    pub fn split_menu(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let items = [("Rotate to left", "SPLIT_LEFT"), ("Rotate to right", "SPLIT_RIGHT")]
            .map(|(label, id)| Menu::command(self.settings.tr(label), id));
        self.menu = Popup::new(None, items.into(), position.x.into(), position.y.into());
        cx.notify();
    }

    fn split_edge(&self, end: bool, stacked: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let arrow = match (stacked, end) {
            (true, true) => "▼",
            (true, false) => "▲",
            (false, true) => "▶",
            (false, false) => "◀",
        };
        div()
            .id(("split-edge", usize::from(end)))
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .when(stacked, |d| d.w(px(24.)).h_full())
            .when(!stacked, |d| d.h(px(24.)).w_full())
            .text_size(px(7.))
            .text_color(self.ink())
            .child(arrow)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |pad, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    pad.resize_split(
                        if e.click_count == 2 {
                            50
                        } else if end {
                            99
                        } else {
                            1
                        },
                        cx,
                    )
                }),
            )
    }
    fn divider(&self, stacked: bool, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("split-divider")
            .bg(self.bg())
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .when(stacked, |d| d.w_full().h(px(7.)).border_y_1().cursor(CursorStyle::ResizeUpDown))
            .when(!stacked, |d| d.flex_col().h_full().w(px(7.)).border_x_1().cursor(CursorStyle::ResizeLeftRight))
            .border_color(self.edge())
            .child(self.split_edge(false, stacked, cx))
            .child(
                div()
                    .when(stacked, |d| d.w(px(30.)).h(px(1.)))
                    .when(!stacked, |d| d.h(px(30.)).w(px(1.)))
                    .bg(self.edge()),
            )
            .child(self.split_edge(true, stacked, cx))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|pad, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    pad.split_menu(e.position, cx)
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|pad, e: &MouseDownEvent, _, cx| {
                    if e.click_count == 2 {
                        pad.resize_split(50, cx)
                    }
                }),
            )
            .on_drag(Divider, |_, _, _, cx| cx.new(|_| Divider))
    }

    pub(super) fn split_area(&self, tabs: Option<bool>, cx: &mut Context<Self>) -> impl IntoElement {
        let rotation = self.settings.number("split_rotation", 0) % 4;
        let stacked = rotation % 2 == 1;
        let reverse = rotation >= 2;
        let percent = self.settings.number("split_percent", 50).clamp(1, 99) as f32;
        div()
            .id("split-area")
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .when(stacked, Styled::flex_col)
            .child(self.pane(reverse, tabs, percent, cx))
            .child(self.divider(stacked, cx))
            .child(self.pane(!reverse, tabs, 100. - percent, cx))
            .when(self.workspace.sync_h || self.workspace.sync_v, |area| {
                let pad = cx.weak_entity();
                area.relative().child(
                    canvas(
                        |_, _, _| (),
                        move |_, (), _, cx| {
                            cx.defer(move |cx| {
                                let _ = pad.update(cx, Pad::sync_visible_scroll);
                            });
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .on_drag_move(cx.listener(move |pad, e: &DragMoveEvent<Divider>, _, cx| {
                let offset = e.event.position - e.bounds.origin;
                let (at, length) =
                    if stacked { (offset.y, e.bounds.size.height) } else { (offset.x, e.bounds.size.width) };
                if length > px(7.) {
                    let percent = (f32::from(at) - 3.5) * 100. / (f32::from(length) - 7.);
                    pad.resize_split(percent.round() as usize, cx);
                }
            }))
    }
}
