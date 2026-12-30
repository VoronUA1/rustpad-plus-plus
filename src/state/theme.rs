use super::*;
impl Pad {
    pub(crate) fn caret_blink(&self) -> gpui_kit::component::input::CursorBlink {
        use gpui_kit::component::input::CursorBlink;
        let step = self.settings.number("CARETBLINKRATE_SLIDER", 12).clamp(1, 50);
        if step == 50 {
            CursorBlink::steady()
        } else {
            CursorBlink::blinking(std::time::Duration::from_millis(step as u64 * 50))
        }
    }

    pub fn theme(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.workspace.matching.reset(cx);
        self.dark = match self.settings.theme {
            Appearance::Dark => true,
            Appearance::Light => false,
            Appearance::System => matches!(w.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark),
        };
        Theme::change(if self.dark { ThemeMode::Dark } else { ThemeMode::Light }, Some(w), cx);
        let theme = Theme::global_mut(cx);
        let s = &self.settings;
        theme.cursor_blink = self.caret_blink();
        theme.mono_font_family = s.font_family().to_owned().into();
        theme.mono_font_size = px(f32::from(s.font_size()));
        let color = |key| s.color(key).map(|v| rgb(v).into());
        let style = &mut std::sync::Arc::make_mut(&mut theme.highlight_theme).style;
        style.editor_background = color("background");
        style.editor_foreground = color("foreground");
        style.editor_gutter_background = color("gutter");
        style.editor_line_number = color("numbers");
        style.editor_active_line_number = color("numbers");
        style.editor_invisible = color("invisible");
        style.editor_active_line =
            color(if s.enabled("RADIO_CLM_NONE") || s.enabled("RADIO_CLM_FRAME") { "background" } else { "line" });
        if let Some(c) = color("selection") {
            theme.colors.selection = c
        }
        if let Some(c) = color("caret") {
            theme.colors.caret = c
        }
        self.workspace.syntax.clear();
        cx.notify()
    }
    pub fn refresh_syntax(&mut self, cx: &mut Context<Self>) {
        if self.workspace.syntax == self.doc().language {
            return;
        }
        self.workspace.syntax = self.doc().language.clone();
        let lang = crate::foundation::catalog::language(&self.workspace.syntax).name.to_ascii_lowercase();
        let theme = Theme::global_mut(cx);
        let syntax = &mut std::sync::Arc::make_mut(&mut theme.highlight_theme).style.syntax;
        for (slot, key) in [
            (&mut syntax.keyword, "keyword"),
            (&mut syntax.comment, "comment"),
            (&mut syntax.comment_doc, "comment"),
            (&mut syntax.string, "string"),
            (&mut syntax.string_escape, "string"),
            (&mut syntax.number, "number"),
            (&mut syntax.function, "function"),
            (&mut syntax.operator, "operator"),
            (&mut syntax.type_, "type"),
            (&mut syntax.variable, "variable"),
            (&mut syntax.boolean, "keyword"),
            (&mut syntax.constant, "constant"),
            (&mut syntax.attribute, "attribute"),
            (&mut syntax.tag, "tag"),
            (&mut syntax.property, "attribute"),
            (&mut syntax.punctuation, "operator"),
            (&mut syntax.punctuation_bracket, "operator"),
            (&mut syntax.punctuation_delimiter, "operator"),
            (&mut syntax.preproc, "keyword"),
            (&mut syntax.constructor, "type"),
            (&mut syntax.enum_, "type"),
        ] {
            if let Some(slot) = slot
                && let Some(rgb_code) = self.settings.syntax_color(&lang, key)
            {
                slot.color = Some(rgb(rgb_code).into())
            }
        }
    }
}
