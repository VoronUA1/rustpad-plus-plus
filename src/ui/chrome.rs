use crate::{foundation::catalog, state::Pad};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{prelude::FluentBuilder, *};

impl Pad {
    pub fn checked(&self, id: &str) -> bool {
        match id {
            "" => false,
            "VIEW_WRAP" => self.settings.wrap,
            "VIEW_INDENT_GUIDE" => self.settings.indent,
            "VIEW_MONITORING" => self.doc().monitoring,
            "VIEW_ALL_CHARACTERS" => self.workspace.symbols,
            "VIEW_ZOOM_SYNC" => self.settings.enabled(id),
            "VIEW_SYNSCROLLV" => self.workspace.sync_v,
            "VIEW_SYNSCROLLH" => self.workspace.sync_h,
            "EDIT_TOGGLEREADONLY" => self.doc().readonly,
            "MACRO_STARTRECORDINGMACRO" => self.recording,
            "PIN" => self.doc().pinned,
            "FORMAT_TODOS" => self.doc().format.eol == "\r\n",
            "FORMAT_TOUNIX" => self.doc().format.eol == "\n",
            "FORMAT_TOMAC" => self.doc().format.eol == "\r",
            _ => {
                id == self.workspace.panel
                    || id.strip_prefix("LANG_") == Some(&self.doc().language)
                    || id.strip_prefix("FORMAT_") == Some(&self.doc().format.encoding)
            }
        }
    }
    pub fn enabled(&self, id: &str, cx: &App) -> bool {
        let doc = self.doc();
        match id {
            "FILE_SAVE" => !doc.saving && !doc.readonly && doc.changed(),
            "FILE_SAVEALL" => self.docs.iter().any(super::super::state::Document::changed),
            "FILE_RELOAD"
            | "FILE_RENAME"
            | "FILE_DELETE"
            | "FILE_OPEN_DEFAULT_VIEWER"
            | "VIEW_MONITORING"
            | "FILE_OPEN_FOLDER"
            | "FILE_OPEN_CMD"
            | "FILE_OPEN_POWERSHELL"
            | "FILE_CONTAININGFOLDERASWORKSPACE"
            | "EDIT_TOGGLESYSTEMREADONLY" => doc.path.is_some(),
            "EDIT_CUT" | "EDIT_COPY" => !doc.input.read(cx).selected_range().is_empty(),
            "EDIT_PASTE" => !doc.readonly,
            "VIEW_SYNSCROLLV" | "VIEW_SYNSCROLLH" | "VIEW_SWITCHTO_OTHER_VIEW" => {
                self.workspace.second.is_some() || self.workspace.mirror.is_some()
            }
            "MACRO_STARTRECORDINGMACRO" => !self.recording,
            "MACRO_STOPRECORDINGMACRO" => self.recording,
            _ if id.starts_with("MACRO_") => !self.recording && !self.recorded.is_empty(),
            _ => true,
        }
    }

    pub fn icon(&self, id: &str) -> impl IntoElement {
        let theme = if self.dark { "dark" } else { "light" };
        img(SharedString::from(format!("{theme}/{id}.png")))
            .size(px(if self.settings.enabled("RADIO_BIGICON") || self.settings.enabled("RADIO_BIGICON2") {
                24.
            } else {
                19.
            }))
            .flex_shrink_0()
    }

    pub fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let large = self.settings.enabled("RADIO_BIGICON") || self.settings.enabled("RADIO_BIGICON2");
        let mut row = div()
            .id("toolbar")
            .flex()
            .items_center()
            .w_full()
            .flex_shrink_0()
            .h(px(if large { 36. } else { 27. }))
            .px(px(3.))
            .overflow_x_scroll()
            .border_b_1()
            .border_color(self.edge());
        let hover = self.hover();
        for id in catalog::TOOLBAR.lines() {
            if id.is_empty() {
                row = row.child(div().flex_shrink_0().h(px(18.)).w(px(1.)).mx(px(3.5)).bg(self.edge()));
                continue;
            }
            let enabled = self.enabled(id, cx);
            let label = catalog::command(id).map(|m| self.caption(m)).unwrap_or_default();
            row = row.child(
                div()
                    .id(id)
                    .size(px(if large { 31. } else { 24. }))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .when(self.checked(id), |d| d.bg(hover).border_1().border_color(rgb(0x64a4d9)))
                    .when(enabled, |d| {
                        d.hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |pad, _, w, cx| pad.dispatch(id, w, cx)))
                    })
                    .when(!enabled, |d| d.opacity(0.34))
                    .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                    .child(self.icon(id)),
            )
        }
        row
    }

    pub fn status(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let doc = self.doc();
        let state = doc.input.read(cx);
        let pos = state.cursor_position();
        let text = state.text();
        let count = gpui_kit::component::input::RopeExt::lines_len(text).saturating_sub(1);
        let len = text.len() + count * (doc.format.eol.len() - 1);
        let selection = state.selected_text().to_string();
        let lang = if doc.language == "TEXT" {
            "Normal text file".into()
        } else {
            format!(
                "{} file",
                catalog::command(&format!("LANG_{}", doc.language)).map_or(&doc.language, |m| &m.label)
            )
        };
        let position = if selection.is_empty() {
            format!("Ln : {}    Col : {}    Pos : {}", pos.line + 1, pos.character + 1, state.cursor() + 1)
        } else {
            format!(
                "Ln : {}    Col : {}    Sel : {} | {}",
                pos.line + 1,
                pos.character + 1,
                selection.chars().count(),
                selection.split('\n').count()
            )
        };
        let mut row = div()
            .flex()
            .w_full()
            .h(px(23.))
            .flex_shrink_0()
            .items_center()
            .text_size(px(13.5))
            .border_t_1()
            .border_color(self.edge());
        for (i, (label, width, cmd)) in [
            (lang, 0., "LANGSTYLE_CONFIG_DLG"),
            (format!("length : {len}    lines : {}", count + 1), 262., "VIEW_SUMMARY"),
            (position, 305., "SEARCH_GOTOLINE"),
            (doc.format.ending().into(), 132., ""),
            (doc.format.label(), 142., ""),
            (if self.workspace.overtype { "OVR" } else { "INS" }.into(), 65., "EDIT_OVERTYPE"),
        ]
        .into_iter()
        .enumerate()
        {
            row = row.child(
                div()
                    .id(("status", i))
                    .truncate()
                    .px(px(6.))
                    .border_r_1()
                    .border_color(self.edge())
                    .when(width == 0., gpui::Styled::flex_1)
                    .when(width != 0., |d| d.w(px(width)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |pad, e: &MouseDownEvent, w, cx| {
                            if !cmd.is_empty() && e.click_count == if cmd == "EDIT_OVERTYPE" { 1 } else { 2 } {
                                pad.dispatch(cmd, w, cx)
                            }
                        }),
                    )
                    .child(label),
            )
        }
        row
    }
}
