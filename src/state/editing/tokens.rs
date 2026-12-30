use super::*;

impl Pad {
    pub(in crate::state) fn token(&self, text: &str, sel: Range<usize>) -> Range<usize> {
        if !sel.is_empty() {
            return sel;
        }
        let extra = self
            .settings
            .values
            .get("WORDCHAR_CUSTOM_EDIT")
            .filter(|_| self.settings.enabled("RADIO_WORDCHAR_CUSTOM"));
        let word = |c: char| c.is_alphanumeric() || c == '_' || extra.is_some_and(|s| s.contains(c));
        let start = text[..sel.start]
            .char_indices()
            .rev()
            .take_while(|(_, c)| word(*c))
            .last()
            .map_or(sel.start, |(index, _)| index);
        let end = text[sel.end..]
            .char_indices()
            .take_while(|(_, c)| word(*c))
            .last()
            .map_or(sel.end, |(i, c)| sel.end + i + c.len_utf8());
        start..end
    }

    pub(super) fn find_shortcut(
        &mut self,
        id: &str,
        text: &str,
        mut sel: Range<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut query = self.query.clone();
        if id.starts_with("VOLATILE") {
            if sel.is_empty() {
                return;
            }
            query = Query { find: text[sel.clone()].into(), wrap: true, ..Default::default() };
        } else if id.starts_with("SETAND") {
            sel = self.token(text, sel);
            let token = &text[sel.clone()];
            if token.is_empty()
                || token.chars().count() > self.settings.number("FILLFINDWHAT_THRESHOLD_EDIT", 1024)
            {
                return;
            }
            self.highlight(sel.clone(), cx);
            self.query.find = token.into();
            query.find = token.into();
            query.regex = false;
            query.extended = false;
        }
        if query.find.is_empty() {
            self.search("FIND", w, cx);
            return;
        }
        if query.regex && id.ends_with("PREV") && !self.regex_backward() {
            self.feedback(self.backward_warning(), cx);
            return;
        }
        match query.next(text, sel, id.ends_with("PREV")) {
            Ok(Some(range)) => {
                self.highlight(range, cx);
                self.message.clear()
            }
            Ok(None) => self.feedback("No matches found", cx),
            Err(err) => self.feedback(err, cx),
        }
    }

    pub(super) fn copy_styles(&mut self, text: &str, styles: Range<usize>, cx: &mut Context<Self>) {
        let mut all: Vec<_> = self.doc().marks[styles]
            .iter()
            .flat_map(|m| m.get_ranges(cx))
            .filter_map(|r| Some((r.start, text.get(r)?)))
            .collect();
        if all.is_empty() {
            return;
        }
        all.sort_unstable();
        let separator = if all.len() > 1 && all.iter().any(|(_, s)| s.contains('\n')) { "\n----\n" } else { "\n" };
        self.copy(all.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(separator), cx)
    }

    pub(super) fn style_token(&self, id: &str, text: &str, sel: Range<usize>, idx: usize, cx: &mut Context<Self>) {
        let token = self.token(text, sel);
        if token.is_empty() {
            return;
        }
        let mut ranges = self.doc().marks[idx].get_ranges(cx);
        if id.starts_with("MARKONE") {
            ranges.push(token);
        } else {
            self.highlight(token.clone(), cx);
            let query = Query {
                find: text[token].into(),
                case: self.settings.enabled("CHECK_MARKALLCASESENSITIVE"),
                word: self.settings.enabled("CHECK_MARKALLWHOLEWORDONLY"),
                ..Default::default()
            };
            if let Ok(re) = query.literal() {
                ranges.extend(re.find_iter(text).map(|m| m.range()));
            }
        }
        self.mark(idx, ranges, cx)
    }
}
