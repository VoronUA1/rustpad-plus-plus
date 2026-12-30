use crate::state::Pad;
use gpui_kit::{component::input::Input, prelude::FluentBuilder, *};

type Button = (&'static str, &'static str);

const SAVE_CHOICES: [Button; 3] = [("yes", "Yes"), ("always", "Always yes"), ("cancel", "No")];

impl Pad {
    pub(super) fn modal_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        match self.dialog.as_str() {
            "cloud_exit" => {
                match k.key.as_str() {
                    "y" => self.answer("yes", w, cx),
                    "n" | "escape" | "enter" => self.cancel(w, cx),
                    _ => (),
                }
                true
            }
            "save_all" => {
                match k.key.as_str() {
                    "tab" | "left" | "right" | "up" | "down" => {
                        let backwards =
                            matches!(k.key.as_str(), "left" | "up") || k.key == "tab" && k.modifiers.shift;
                        self.workspace.save_choice =
                            (self.workspace.save_choice + if backwards { 2 } else { 1 }) % SAVE_CHOICES.len();
                        cx.notify();
                    }
                    "enter" | "space" => self.answer(SAVE_CHOICES[self.workspace.save_choice].0, w, cx),
                    "y" => self.answer("yes", w, cx),
                    "a" => self.answer("always", w, cx),
                    "n" | "escape" => self.answer("cancel", w, cx),
                    _ => (),
                }
                true
            }
            "language" => self.language_key(k, w, cx),
            "run" => self.run_key(k, w, cx),
            "keys" => self.mapper_key(k, w, cx),
            "repeat" => self.repeat_key(k, w, cx),
            "windows" => {
                self.windows_key(k, w, cx);
                true
            }
            "range" => self.range_key(k, w, cx),
            "column" => self.column_key(k, w, cx),
            _ => false,
        }
    }

    pub(super) fn button(&self, (id, label): Button, cx: &mut Context<Self>) -> impl IntoElement {
        let hover = self.hover();
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .h(px(26.))
            .min_w(px(77.))
            .px(px(9.))
            .rounded(px(2.))
            .bg(self.bg())
            .border_1()
            .border_color(self.color(0xababab, 0x606060))
            .when(self.dialog == "save_all" && SAVE_CHOICES[self.workspace.save_choice].0 == id, |d| {
                d.border_2().border_color(rgb(0x0078d7))
            })
            .hover(move |s| s.bg(hover).border_color(rgb(0x0078d7)))
            .child(self.settings.tr(label))
            .on_click(cx.listener(move |pad, _, w, cx| pad.answer(id, w, cx)))
    }

    fn field_row(&self, label: &'static str, i: usize) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(9.))
            .w_full()
            .child(div().w(px(123.)).text_right().child(self.settings.tr(label)))
            .child(div().flex_1().bg(self.paper()).child(Input::new(&self.fields[i]).h(px(26.)).rounded(px(1.))))
    }

    pub fn dialog_view(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = self.dialog.as_str();
        let search = matches!(dialog, "FIND" | "REPLACE" | "FINDINFILES" | "MARK");
        let (title, fields): (&str, &[&str]) = match dialog {
            "rename_tab" => ("Rename Current Tab", &["New name"]),
            "project_add" => ("Add New Project", &["Project Name"]),
            "project_folder" => ("Add Folder", &["Folder Name"]),
            "project_path" => ("Modify File Path", &["File path"]),
            "project_rename" => ("Rename", &["Name :"]),
            "project_save" | "project_remove" => ("Workspace", &[]),
            "summary" => ("Summary", &[]),
            "goto" => ("Go To...", &[]),
            "proxy" => ("Set Updater Proxy", &["Proxy URL :"]),
            "engine" => ("Search Engine", &["Search URL :"]),
            "range" => ("Find characters in range...", &[]),
            "column" => ("Column / Multi-Selection Editor", &[]),
            "repeat" => ("Run a Macro Multiple Times", &[]),

            "run" => ("Run...", &[]),
            "open_link" => ("Open", &[]),
            "confirm_folder" => ("Replace in Files", &[]),
            "external" => ("Reload", &[]),
            "missing" => ("Keep file", &[]),
            "close" | "save_all" => ("Save", &[]),
            "update" => ("Update Rustpad++", &[]),
            "REPLACE" => ("Replace", &[]),
            "MARK" => ("Mark", &[]),
            "FINDINFILES" if self.projects.searching => ("Find in Projects", &[]),
            "FINDINFILES" => ("Find in Files", &[]),
            "refine" => ("Find in search results", &[]),
            _ if search => ("Find", &[]),
            _ if dialog.starts_with("TOOL_") => ("Generate digest", &["Text :"]),
            _ => ("Rustpad++", &[]),
        };
        let mut body = div().flex().flex_col().p(px(14.)).gap(px(9.));
        if dialog == "run" {
            body = self.run_view(cx)
        } else if dialog == "repeat" {
            body = self.repeat_view(cx)
        } else if dialog == "column" {
            body = self.column_view(cx)
        } else if dialog == "range" {
            body = self.range_view(cx)
        } else if dialog == "goto" {
            body = self.jump_view(cx)
        } else if dialog == "refine" {
            body = div().text_size(px(12.5)).child(self.refine_view(cx))
        } else if search {
            body = div().text_size(px(12.5)).child(self.find_view(cx))
        } else {
            let text = match dialog {
                "close" => self.settings.tr("Save file \"{}\"?").replace("{}", &self.doc().name),
                "FILE_RELOAD" => "Reload from disk and discard unsaved changes?".to_string(),
                "FILE_DELETE" => format!("Move {} to the recycle bin and discard changes?", self.doc().name),
                _ => self.message.clone(),
            };
            if !text.is_empty() {
                body = body.child(div().id("dialog-content").max_h(px(250.)).overflow_y_scroll().child(text))
            }
            for (i, &label) in fields.iter().enumerate() {
                body = body.child(self.field_row(label, i))
            }
            let mut actions = div().flex().justify_end().gap(px(6.)).mt(px(6.));
            if dialog == "save_all" {
                actions = actions.justify_center();
            }
            let buttons: &[Button] = match dialog {
                "save_all" => &SAVE_CHOICES,
                "cloud_exit" => &[("yes", "Yes"), ("cancel", "No")],
                "project_remove" => &[("remove", "Yes"), ("cancel", "No")],
                "close" | "project_save" => &[("save", "Yes"), ("discard", "No"), ("cancel", "Cancel")],
                "missing" | "external" => &[("yes", "Yes"), ("no", "No")],
                "confirm_folder" if self.waiting => &[("cancel", "Cancel")],
                "message" | "summary" => &[("ok", "OK")],
                "update" => &[("ok", "Update"), ("cancel", "Cancel")],
                _ => &[("ok", "OK"), ("cancel", "Cancel")],
            };
            for &button in buttons {
                actions = actions.child(self.button(button, cx))
            }
            body = body.child(actions)
        }
        div().absolute().inset_0().occlude().flex().items_center().justify_center().child(
            div()
                .w(px(if search {
                    742.
                } else if dialog == "refine" {
                    660.
                } else if dialog == "run" {
                    704.
                } else if dialog == "repeat" {
                    345.
                } else if dialog == "goto" {
                    464.
                } else if dialog == "range" {
                    492.
                } else if dialog == "column" {
                    418.
                } else {
                    506.
                }))
                .max_w_full()
                .rounded(px(7.))
                .overflow_hidden()
                .shadow_xl()
                .border_1()
                .border_color(self.edge())
                .bg(self.bg())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .bg(self.paper())
                        .h(px(30.))
                        .pl(px(9.))
                        .child(self.settings.tr(title).to_owned())
                        .child(
                            div()
                                .id("dismiss")
                                .px(px(12.))
                                .text_size(px(16.))
                                .hover(|s| s.bg(rgb(0xe81123)).text_color(white()))
                                .child("×")
                                .on_click(cx.listener(|pad, _, w, cx| pad.cancel(w, cx))),
                        ),
                )
                .child(body),
        )
    }
}
