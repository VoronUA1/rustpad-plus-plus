use super::*;

impl Pad {
    pub(super) fn line_action(
        &mut self,
        id: &str,
        text: &str,
        cursor: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if id != "LINE_COPY" && (self.doc().readonly || self.doc().monitoring) {
            return;
        }
        let line = lines::block(text, cursor..cursor);
        let range = match id {
            "LINE_TRANSPOSE" => {
                if let Some((range, replacement, _)) = lines::move_block(text, line, false) {
                    let at = range.start + replacement.find('\n').unwrap_or_default() + 1;
                    self.replace(range, replacement, false, w, cx);
                    self.highlight(at..at, cx)
                }
                return;
            }
            "DELETE_LEFT" => line.start..cursor,
            "DELETE_RIGHT" => cursor..line.end,
            _ => {
                let range = line.start..(line.end + 1).min(text.len());
                if matches!(id, "LINE_COPY" | "LINE_CUT") {
                    self.copy(text[range.clone()].to_owned(), cx);
                    if id == "LINE_COPY" {
                        return;
                    }
                }
                range
            }
        };
        if !range.is_empty() {
            self.replace(range, String::new(), false, w, cx)
        }
    }
}
