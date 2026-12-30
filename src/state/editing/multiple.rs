use super::*;
use crate::editor::lines::grouped;
use gpui_kit::component::input::{Rope, RopeExt};

#[derive(Default)]
pub struct MatchOptions {
    pub case: bool,
    pub word: bool,
}

impl Pad {
    pub(super) fn multiple(&mut self, id: &str, text: &str, sel: Range<usize>, cx: &mut Context<Self>) {
        let all = id.starts_with("MULTISELECTALL");
        let skip = id == "MULTISELECTSSKIP";
        let mut ranges = self.doc().selections.clone();
        if ranges.first() != Some(&sel) {
            ranges.clear();
        }
        if id == "MULTISELECTUNDO" {
            if ranges.len() > 1 {
                ranges.remove(0);
                self.select_ranges(ranges, cx);
            }
            return;
        }
        if !skip {
            self.workspace.multi_match =
                MatchOptions { case: id.contains("MATCHCASE"), word: id.ends_with("WHOLEWORD") };
        }
        let selected = self.token(text, sel.clone());
        if selected.is_empty() {
            return;
        }
        if sel.is_empty() && !all {
            self.select_ranges(vec![selected], cx);
            return;
        }
        let options = &self.workspace.multi_match;
        let query = Query {
            find: text[selected.clone()].into(),
            case: options.case,
            word: options.word,
            ..Default::default()
        };
        let Ok(pattern) = query.literal() else {
            return;
        };
        if ranges.is_empty() || all {
            ranges = vec![selected.clone()];
        }
        let after = pattern.find_iter(text).filter(|m| m.start() >= selected.end);
        let before = pattern.find_iter(text).take_while(|m| m.end() <= selected.start);
        let mut matches = after.chain(before).map(|m| m.range());
        if all {
            ranges.extend(matches);
            ranges.reverse();
        } else if let Some(next) = matches.find(|r| !ranges.iter().any(|s| s.start < r.end && r.start < s.end)) {
            if skip {
                ranges.remove(0);
            }
            ranges.insert(0, next);
        } else if skip && ranges.len() > 1 {
            ranges.remove(1);
        }
        self.workspace.rectangle = None;
        self.select_ranges(ranges, cx);
    }
}

pub fn summary(text: &Rope, ranges: &[Range<usize>], rectangle: bool, extra: usize) -> String {
    if ranges.len() < 2 {
        return String::new();
    }
    let mut lines = Vec::new();
    let mut total = 0;
    let mut max = 0;
    let mut min = usize::MAX;
    for range in ranges {
        let first = text.offset_to_point(range.start).row;
        let last = text.offset_to_point(range.end).row;
        let chars = text.slice(range.clone()).chars().count() + (last - first) * extra;
        total += chars;
        max = max.max(chars);
        min = min.min(chars);
        if !rectangle && ranges.len() <= 99 {
            let end = last + usize::from(first == last || text.line_start_offset(last) != range.end);
            lines.push(first..end);
        }
    }
    if rectangle {
        let op = if max == min { "=" } else { "->" };
        return format!("Sel: {}x{} {op} {}", grouped(ranges.len()), grouped(max), grouped(total));
    }
    let touched = if ranges.len() > 99 {
        "...".into()
    } else {
        lines.sort_unstable_by_key(|r| r.start);
        let mut end = 0;
        let mut touched = 0;
        for line in lines {
            touched += line.end.saturating_sub(end.max(line.start));
            end = end.max(line.end);
        }
        grouped(touched)
    };
    format!("Sel {} : {} | {touched}", grouped(ranges.len()), grouped(total))
}
