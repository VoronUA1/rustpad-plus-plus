mod rules;
use crate::foundation::udl::Language;
use gpui_kit::component::input::FoldRange;
pub use rules::STYLES;
use rules::{Rule, Rules};
use std::ops::Range;

#[derive(Default)]
pub struct Highlight {
    pub spans: Vec<(Range<usize>, usize)>,
    pub folds: Vec<FoldRange>,
}

impl Highlight {
    fn comment_folds(&mut self, text: &str) {
        let mut start = None;
        let mut count = 0;
        let mut offset = 0;
        let mut spans = self.spans.iter().peekable();
        for (row, line) in text.split_inclusive('\n').enumerate() {
            let first = offset + line.len() - line.trim_start().len();
            offset += line.len();
            while spans.peek().is_some_and(|(range, _)| range.end <= first) {
                spans.next();
            }
            if first < offset && spans.peek().is_some_and(|(_, style)| *style == 2) {
                start.get_or_insert(row);
            } else if let Some(begin) = start.take()
                && row > begin + 1
            {
                self.folds.push(FoldRange::new(begin, row));
            }
            count = row + 1;
        }
        if let Some(begin) = start
            && count > begin + 1
        {
            self.folds.push(FoldRange::new(begin, count))
        }
    }

    fn compact(&mut self, text: &str) {
        let mut next = text
            .lines()
            .enumerate()
            .map(|(i, s)| if s.trim().is_empty() { usize::MAX } else { i })
            .collect::<Vec<_>>();
        let mut limit = next.len();
        for row in next.iter_mut().rev() {
            limit = limit.min(*row);
            *row = limit;
        }
        for fold in &mut self.folds {
            if let Some(end) = next.get(fold.end_line) {
                fold.end_line = *end
            }
        }
    }

    fn add(&mut self, start: usize, end: usize, style: usize) {
        if let Some((range, last)) = self.spans.last_mut()
            && *last == style
            && range.end == start
        {
            range.end = end;
        } else {
            self.spans.push((start..end, style));
        }
    }
}

fn word(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn matches(text: &str, token: &str, ignore: bool) -> Option<usize> {
    if text.starts_with(token) {
        return Some(token.len());
    }
    if !ignore {
        return None;
    }
    let mut chars = text.chars();
    for c in token.chars() {
        if !chars.next()?.to_lowercase().eq(c.to_lowercase()) {
            return None;
        }
    }
    Some(text.len() - chars.as_str().len())
}

fn any(text: &str, values: &[String], ignore: bool) -> Option<usize> {
    values.iter().filter_map(|token| matches(text, token, ignore)).max()
}

struct Scanner<'a> {
    text: &'a str,
    rules: &'a Rules,
    stack: Vec<(&'a Rule, usize)>,
    folders: Vec<usize>,
    row: usize,
    start: usize,
    visible: bool,
    result: Highlight,
}

impl<'a> Scanner<'a> {
    fn fold(&mut self, start: usize) {
        if self.row > start {
            self.result.folds.push(FoldRange::new(start, self.row))
        }
    }

    fn end_region(&mut self) {
        if let Some((rule, row)) = self.stack.pop()
            && rule.style == 1
            && self.rules.fold_comments
        {
            self.result.folds.push(FoldRange::new(row, self.row + 1))
        }
    }

    fn accepts(&self, rule: &Rule, style: usize, mask: u32) -> Option<usize> {
        if rule.style == 15 {
            if !matches!(style, 1 | 2) {
                return None;
            }
        } else if style != 0 && mask & rule.bit == 0 {
            return None;
        }
        if rule.style == 2
            && (self.rules.pure == 1 && self.start != 0 && !self.text[..self.start].ends_with('\n')
                || self.rules.pure == 2 && self.visible)
        {
            return None;
        }
        let tail = &self.text[self.start..];
        let mut len = matches(tail, &rule.token, self.rules.ignore)?;
        if rule.bounded {
            if self.text[..self.start].chars().next_back().is_some_and(word) {
                return None;
            }
            if rule.prefix {
                len += tail[len..].find(|c| !word(c)).unwrap_or(tail.len() - len);
            } else if tail[len..].chars().next().is_some_and(word) {
                return None;
            }
        }
        Some(len)
    }

    fn step(&mut self, ch: char) -> (usize, usize) {
        let tail = &self.text[self.start..];
        let mut style = 0;
        let mut mask = u32::MAX;
        if let Some(&(rule, _)) = self.stack.last()
            && let Some(region) = &rule.region
        {
            style = rule.style;
            mask = region.nesting;
            if let Some(n) = any(tail, &region.escape, self.rules.ignore) {
                let next = tail[n..].chars().next();
                if style != 2 || next == Some('\n') {
                    return (n + next.map_or(0, char::len_utf8), style);
                }
            }
            if ch == '\n' && (style == 2 || region.close.iter().any(|s| s == "EOL")) {
                self.end_region();
                return (1, style);
            }
            if let Some(n) = any(tail, &region.close, self.rules.ignore)
                && &tail[..n] != "EOL"
            {
                self.end_region();
                return (n, style);
            }
        }
        if let Some(rules) = self.rules.table.get(&self.rules.key(ch)) {
            for rule in rules {
                let Some(len) = self.accepts(rule, style, mask) else { continue };
                if rule.fold >= 2
                    && let Some(row) = self.folders.pop()
                {
                    if rule.fold == 2 {
                        self.fold(row)
                    } else if self.row > row {
                        self.result.folds.push(FoldRange::new(row, self.row + 1))
                    }
                }
                if matches!(rule.fold, 1 | 2) {
                    self.folders.push(self.row)
                }
                if rule.region.is_some() {
                    self.stack.push((rule, self.row))
                }
                return (len, rule.style);
            }
        }
        if mask & (1 << 26) != 0
            && !ch.is_whitespace()
            && !self.text[..self.start].chars().next_back().is_some_and(word)
            && let Some(number) = self.rules.numbers.as_ref().and_then(|re| re.find(tail))
            && !tail[number.end()..].chars().next().is_some_and(word)
        {
            return (number.end(), 3);
        }
        (ch.len_utf8(), style)
    }

    fn scan(mut self) -> Highlight {
        while let Some(ch) = self.text[self.start..].chars().next() {
            let (len, style) = self.step(ch);
            let end = self.start + len;
            self.result.add(self.start, end, style);
            for c in self.text[self.start..end].chars() {
                if c == '\n' {
                    self.row += 1;
                    self.visible = false
                } else if !c.is_whitespace() {
                    self.visible = true
                }
            }
            self.start = end;
        }
        if self.rules.fold_comments {
            self.result.comment_folds(self.text)
        }
        self.result.folds.sort_by_key(|r| r.start_line);
        self.result
    }
}

pub fn highlight(text: &str, language: &Language) -> Highlight {
    let rules = Rules::new(language);
    let mut result = Scanner {
        text,
        rules: &rules,
        stack: vec![],
        folders: vec![],
        row: 0,
        start: 0,
        visible: false,
        result: Highlight::default(),
    }
    .scan();
    if language.global.get("foldCompact").is_some_and(|s| s == "yes") {
        result.compact(text)
    }
    result
}
