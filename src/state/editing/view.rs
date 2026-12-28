use super::*;
use crate::{
    editor::{encoding, lines},
    foundation::catalog,
};
use gpui_kit::component::input::{FoldRange, TabSize};

impl Pad {
    pub fn language(&mut self, id: &str, cx: &mut Context<Self>) {
        self.current().language = id.into();
        self.input().update(cx, |i, cx| i.set_highlighter(catalog::syntax(id), cx))
    }

    pub fn format(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.doc().readonly {
            return;
        }
        match id {
            "TODOS" => self.current().format.eol = "\r\n",
            "TOUNIX" => self.current().format.eol = "\n",
            "TOMAC" => self.current().format.eol = "\r",
            _ if id.starts_with("CONV2_") => self.current().format.encoding = id[6..].into(),
            _ => {
                let text = self.input().read(cx).value();
                match self.doc().format.encode(&text).and_then(|data| encoding::decode(&data, Some(id))) {
                    Ok((next, format)) => {
                        if next != text.as_str() {
                            self.replace(0..text.len(), next, false, w, cx)
                        }
                        self.current().format = format
                    }
                    Err(e) => self.alert(e, cx),
                }
            }
        }
    }
    pub fn apply_editor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let s = &self.settings;
        for editor in self.docs.iter().map(|d| &d.input).chain(self.workspace.mirror.iter().map(|(_, e)| e)) {
            editor.update(cx, |input, cx| {
                let large = s.large(input.text().len());
                input.set_smart_indent(
                    !s.enabled("RADIO_AUTOINDENT_NONE") && !s.enabled("RADIO_AUTOINDENT_BASIC"),
                    w,
                    cx,
                );
                input.set_folding(!large && !s.enabled("RADIO_FOLDMARGENONE"), w, cx);
                input.set_soft_wrap(
                    s.wrap && !(large && s.enabled("CHECK_PERFORMANCE_DEACTIVATEWORDWRAP")),
                    w,
                    cx,
                );
                input.set_indent_guides(s.indent, w, cx);
                input.set_line_number(s.numbers, w, cx);
                input.set_scroll_beyond_last_line(s.enabled("CHECK_SCROLLBEYONDLASTLINE").then_some(20), w, cx);
                input.set_tab_size(TabSize { tab_size: s.tabs, hard_tabs: s.hard_tabs }, cx)
            })
        }
    }

    pub fn view(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let len = self.docs.len();
        let next = (self.active + 1) % len;
        let prev = (self.active + len - 1) % len;
        let active = self.doc().id;
        match id {
            "VIEW_ZOOMIN" | "VIEW_ZOOMOUT" | "VIEW_ZOOMRESTORE" | "VIEW_ZOOM_SYNC" => {
                let right = self.workspace.second.is_some() && self.workspace.right_active
                    || self
                        .workspace
                        .mirror
                        .as_ref()
                        .is_some_and(|(_, input)| input.read(cx).focus_handle(cx).is_focused(w));
                self.change_zoom(id, right, cx);
            }
            "VIEW_FULLSCREENTOGGLE" => w.toggle_fullscreen(),
            "VIEW_POSTIT" => self.workspace.compact = !self.workspace.compact,
            "VIEW_DISTRACTIONFREE" => self.workspace.distraction = !self.workspace.distraction,
            "VIEW_TAB_START" => self.select(0, w, cx),
            "VIEW_TAB_END" => self.select(len - 1, w, cx),
            "VIEW_TAB_NEXT" => self.select(next, w, cx),
            "VIEW_TAB_PREV" => self.select(prev, w, cx),
            "VIEW_TAB_MOVEFORWARD" | "VIEW_TAB_MOVEBACKWARD" => {
                let target = if id.ends_with("BACKWARD") { prev } else { next };
                self.docs.swap(self.active, target);
                self.active = target;
                self.workspace.tab_scroll.scroll_to_item(target);
            }
            _ if let Some(direction) = id.strip_prefix("VIEW_RECT_") => self.column_select(direction, cx),
            "VIEW_SCROLL_UP" | "VIEW_SCROLL_DOWN" => self.scroll_line(id.ends_with("DOWN"), cx),
            _ if id.starts_with("VIEW_PARAGRAPH_") => {
                self.paragraph(id.ends_with("DOWN"), id.contains("SELECT"), cx)
            }
            "VIEW_GOTO_START" => self.highlight(0..0, cx),
            "VIEW_GOTO_END" => {
                let end = self.input().read(cx).text().len();
                self.highlight(end..end, cx)
            }
            "VIEW_MONITORING" => self.current().monitoring = !self.doc().monitoring,
            "VIEW_SYNSCROLLV" => self.workspace.sync_v = !self.workspace.sync_v,
            "VIEW_SYNSCROLLH" => self.workspace.sync_h = !self.workspace.sync_h,
            "VIEW_CLONE_TO_ANOTHER_VIEW" => self.clone_view(w, cx),
            "VIEW_GOTO_ANOTHER_VIEW" => {
                self.workspace.mirror = None;
                if self.workspace.second.take().is_none() {
                    if len == 1 {
                        self.blank(w, cx);
                        self.workspace.second = Some(active);
                        self.workspace.right_active = false
                    } else {
                        self.workspace.second = Some(self.docs[prev].id);
                        self.workspace.right_active = true
                    }
                }
            }
            "VIEW_SWITCHTO_OTHER_VIEW" => {
                if let Some((_, mirror)) = &self.workspace.mirror {
                    if mirror.read(cx).focus_handle(cx).is_focused(w) {
                        self.focus(w, cx)
                    } else {
                        mirror.update(cx, |input, cx| input.focus(w, cx))
                    }
                    return;
                }
                if let Some(i) = self.docs.iter().position(|d| Some(d.id) == self.workspace.second) {
                    self.select(i, w, cx)
                }
            }
            "VIEW_WRAP" => {
                self.settings.wrap = !self.settings.wrap;
                self.apply_editor(w, cx)
            }
            "VIEW_INDENT_GUIDE" => {
                self.settings.indent = !self.settings.indent;
                self.apply_editor(w, cx)
            }
            "VIEW_ALL_CHARACTERS"
            | "VIEW_TAB_SPACE"
            | "VIEW_EOL"
            | "VIEW_NPC"
            | "VIEW_NPC_CCUNIEOL"
            | "VIEW_WRAP_SYMBOL" => {
                self.workspace.symbols = !self.workspace.symbols;
                for doc in &self.docs {
                    doc.input.update(cx, |i, cx| i.set_show_whitespaces(self.workspace.symbols, w, cx))
                }
            }
            "VIEW_SUMMARY" => {
                let text = self.input().read(cx).value();
                self.alert(
                    format!(
                        "{}\n\nCharacters: {}\nWords: {}\nLines: {}\nBytes: {}",
                        self.doc().title(),
                        text.chars().count(),
                        text.split_whitespace().count(),
                        text.split('\n').count(),
                        self.doc().format.encode(&text).map_or(text.len(), |v| v.len())
                    ),
                    cx,
                )
            }
            _ if id.starts_with("VIEW_TAB_COLOUR_") => self.current().color = id[16..].parse().unwrap_or_default(),
            _ if let Some(idx) = id.strip_prefix("VIEW_TAB").and_then(|s| s.parse::<usize>().ok()) => {
                self.select(idx.saturating_sub(1), w, cx)
            }
            _ if id.contains("FOLD") || id == "VIEW_HIDELINES" => self.fold(id, cx),
            _ if id.starts_with("WINDOW_SORT_") => {
                self.docs.sort_by(|a, b| {
                    let cmp = match &id[12..14] {
                        "FP" => a.path.cmp(&b.path),
                        "FT" => a
                            .path
                            .as_ref()
                            .and_then(|p| p.extension())
                            .cmp(&b.path.as_ref().and_then(|p| p.extension())),
                        "FS" => a.input.read(cx).text().len().cmp(&b.input.read(cx).text().len()),
                        "FD" => a.modified.cmp(&b.modified),
                        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    };
                    if id.ends_with("DSC") { cmp.reverse() } else { cmp }
                });
                self.active = self.docs.iter().position(|d| d.id == active).unwrap_or_default();
            }
            _ => self.unsupported(id, cx),
        }
    }

    fn fold(&self, id: &str, cx: &mut Context<Self>) {
        self.input().update(cx, |i, cx| {
            let text = i.value();
            let mut ranges = lines::folds(&text);
            let sel = i.selected_range();
            let row = lines::number(&text, sel.start);
            if id == "VIEW_HIDELINES" {
                ranges.push(FoldRange::new(row, lines::number(&text, sel.end) + 1))
            }
            ranges.sort_by_key(|r| r.start_line);
            i.apply_highlighter_fold_candidates(ranges, cx);
            let level = id.rsplit('_').next().and_then(|s| s.parse::<usize>().ok());
            match id {
                "VIEW_FOLDALL" => i.fold_all(cx),
                "VIEW_UNFOLDALL" => i.unfold_all(cx),
                _ if let Some(level) = level => {
                    if id.starts_with("VIEW_UNFOLD") {
                        let mut ancestors = vec![];
                        let candidates = i.fold_candidates().to_vec();
                        for range in candidates {
                            ancestors.retain(|&end| end >= range.end_line);
                            if ancestors.len() + 1 == level {
                                i.set_folded(range.start_line, false, cx);
                            }
                            ancestors.push(range.end_line);
                        }
                    } else {
                        i.fold_at_level(level, cx)
                    }
                }
                _ => {
                    i.set_folded(row, id != "VIEW_UNFOLD_CURRENT", cx);
                }
            }
        })
    }
}
