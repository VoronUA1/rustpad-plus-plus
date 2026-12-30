use super::*;
use gpui_kit::component::input::{RopeExt, TextDecoration};
use std::ops::Range;

#[derive(PartialEq)]
struct Request {
    selection: Range<usize>,
    views: Vec<(EntityId, Range<usize>)>,
    case: bool,
    word: bool,
    extra: String,
    color: u32,
    revision: u64,
}

#[derive(Default)]
pub(super) struct Smart {
    last: Option<Request>,
    decorations: Vec<TextDecorationCollection>,
    generation: u64,
    pub revision: u64,
}

impl Smart {
    fn reset(&mut self, request: Option<Request>, cx: &mut App) {
        self.last = request;
        self.generation += 1;
        for marks in self.decorations.drain(..) {
            marks.clear(cx);
        }
    }
}

type View = (Entity<EditorState>, TextDecorationCollection);

pub(super) fn visible(input: &EditorState) -> Range<usize> {
    let text = input.text();
    let rows = input.visible_row_range().unwrap_or(0..80);
    let start = text.line_start_offset(rows.start);
    let end = text.line_start_offset(rows.end.saturating_add(rows.len().max(1)));
    start..end
}

fn matches(text: &str, re: &regex::Regex, word: bool, extra: &str) -> Vec<Range<usize>> {
    let part = |ch: char| ch.is_alphanumeric() || ch == '_' || extra.contains(ch);
    re.find_iter(text)
        .filter(|m| {
            !word
                || (!text[..m.start()].chars().next_back().is_some_and(part)
                    && !text[m.end()..].chars().next().is_some_and(part))
        })
        .map(|m| m.range())
        .collect()
}

impl Pad {
    fn smart_views(&self) -> Vec<View> {
        let right = self.workspace.right_active;
        [right, !right]
            .into_iter()
            .take(if self.settings.enabled("CHECK_SMARTHILITEANOTHERRVIEW") { 2 } else { 1 })
            .filter_map(|side| {
                let doc = self.visible_doc(side)?;
                if side != doc.right {
                    return doc.mirror.as_ref().map(|m| (m.input.clone(), m.smart.clone()));
                }
                Some((doc.input.clone(), doc.smart.clone()))
            })
            .collect()
    }

    fn smart_request(&self, views: &[View], cx: &App) -> Option<Request> {
        let s = &self.settings;
        let editor = views[0].0.read(cx);
        let selection = editor.selected_range();
        if selection.is_empty()
            || !s.enabled("CHECK_ENABLSMARTHILITE")
            || s.large(editor.text().len()) && !s.enabled("CHECK_PERFORMANCE_ALLOWSMARTHILITE")
        {
            return None;
        }
        let (word, case) = if s.enabled("CHECK_SMARTHILITEUSEFINDSETTINGS") {
            (self.query.word, self.query.case)
        } else {
            (s.enabled("CHECK_SMARTHILITEWHOLEWORDONLY"), s.enabled("CHECK_SMARTHILITECASESENSITIVE"))
        };
        let extra = s
            .values
            .get("WORDCHAR_CUSTOM_EDIT")
            .filter(|_| s.enabled("RADIO_WORDCHAR_CUSTOM"))
            .cloned()
            .unwrap_or_default();
        let views = views.iter().map(|(editor, _)| (editor.entity_id(), visible(editor.read(cx)))).collect();
        Some(Request {
            selection,
            views,
            case,
            word,
            extra,
            color: s.color("highlight").unwrap_or(0x00ff00),
            revision: self.smart.revision,
        })
    }

    pub(super) fn update_smart(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.docs.is_empty() {
            return;
        }
        let views = self.smart_views();
        let request = self.smart_request(&views, cx);
        if self.smart.last == request {
            return;
        }
        self.smart.reset(request, cx);
        let Some(request) = &self.smart.last else { return };
        let generation = self.smart.generation;
        let selected = views[0].0.read(cx).text().clone();
        let range = request.selection.clone();
        let word = request.word;
        let case = request.case;
        let extra = request.extra.clone();
        let color = request.color;
        let mut snapshots = Vec::new();
        for ((editor, marks), (_, region)) in views.into_iter().zip(&request.views) {
            let input = editor.read(cx);
            if self.settings.large(input.text().len())
                && !self.settings.enabled("CHECK_PERFORMANCE_ALLOWSMARTHILITE")
            {
                continue;
            }
            snapshots.push((input.text().clone(), region.clone()));
            self.smart.decorations.push(marks);
        }
        self.work(
            w,
            cx,
            move || {
                let selection = selected.slice(range.clone());
                if selection.chars().any(|ch| matches!(ch, '\r' | '\n')) {
                    return Ok(Vec::new());
                }
                let value = selection.to_string();
                let part = |ch: char| ch.is_alphanumeric() || ch == '_' || extra.contains(ch);
                if word
                    && (!value.chars().all(part)
                        || selected.chars_at(range.start).reversed().next().is_some_and(part)
                        || selected.char_at(range.end).is_some_and(part))
                {
                    return Ok(Vec::new());
                }
                let Ok(re) = regex::RegexBuilder::new(&regex::escape(&value)).case_insensitive(!case).build()
                else {
                    return Ok(Vec::new());
                };
                Ok(snapshots
                    .into_iter()
                    .map(|(text, region)| {
                        let start = region.start;
                        let value = text.slice(region).to_string();
                        matches(&value, &re, word, &extra)
                            .into_iter()
                            .map(|r| start + r.start..start + r.end)
                            .collect::<Vec<_>>()
                    })
                    .collect())
            },
            move |pad, ranges, _, cx| {
                if pad.smart.generation != generation
                    || pad.smart_request(&pad.smart_views(), cx) != pad.smart.last
                {
                    return;
                }
                let style = HighlightStyle {
                    background_color: Some(rgb(color).into()),
                    color: Some(
                        rgb(if (color >> 16) * 299 + ((color >> 8) & 255) * 587 + (color & 255) * 114 >= 128000 {
                            0x111111
                        } else {
                            0xffffff
                        })
                        .into(),
                    ),
                    ..Default::default()
                };
                for (marks, found) in pad.smart.decorations.iter().zip(ranges) {
                    marks.set(found.into_iter().map(|r| TextDecoration::new(r, style)).collect(), cx);
                }
            },
        );
    }
}
