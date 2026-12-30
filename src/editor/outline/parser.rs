use super::{
    Cancellation, Symbol,
    definition::{Parser, Rule},
};
use anyhow::Result;
use pcre2::bytes::Regex;
use std::{collections::HashMap, ops::Range};

fn extract(text: &str, mut area: Range<usize>, expressions: &[Regex]) -> Result<Option<Range<usize>>> {
    for re in expressions {
        let subject = &text.as_bytes()[area.clone()];
        let mut found = None;
        for item in re.find_iter(subject) {
            let m = item?;
            if m.end() > m.start() {
                found = Some(area.start + m.start()..area.start + m.end());
                break;
            }
        }
        let Some(range) = found else { return Ok(None) };
        area = range;
    }
    Ok(Some(area))
}

struct Scan<'a> {
    text: &'a str,
    stop: &'a Cancellation,
    comments: Vec<Range<usize>>,
    groups: HashMap<String, usize>,
    symbols: Vec<Symbol>,
}

impl Scan<'_> {
    fn ignored(&self, at: usize) -> bool {
        let i = self.comments.partition_point(|r| r.end <= at);
        self.comments.get(i).is_some_and(|r| r.contains(&at))
    }

    fn closing(&self, start: usize, open: &Regex, close: &Regex) -> Result<usize> {
        let mut depth = 1;
        let text = self.text.as_bytes();
        let mut pos = start;
        let mut opening = open.find_at(text, pos)?;
        let mut closing = close.find_at(text, pos)?;
        while let Some(end) = closing {
            if self.stop.cancelled() {
                break;
            }
            if let Some(begin) = opening
                && begin.start() < end.start()
            {
                if begin.end() <= pos {
                    break;
                }
                if !self.ignored(begin.start()) {
                    depth += 1
                }
                pos = begin.end();
                opening = open.find_at(text, pos)?;
            } else {
                if end.end() <= pos {
                    break;
                }
                if !self.ignored(end.start()) {
                    depth -= 1
                }
                pos = end.end();
                if depth == 0 {
                    return Ok(pos);
                }
                closing = close.find_at(text, pos)?;
            }
        }
        Ok(self.text.len())
    }

    fn add(&mut self, name: Range<usize>, parent: Option<Range<usize>>) {
        let Some(label) = self.text.get(name.clone()) else { return };
        let symbol = Symbol { name: label.into(), range: name, children: vec![] };
        if let Some(parent) = parent
            && let Some(title) = self.text.get(parent.clone())
            && !title.is_empty()
        {
            let idx = *self.groups.entry(title.into()).or_insert_with(|| {
                self.symbols.push(Symbol { name: title.into(), range: parent, children: vec![] });
                self.symbols.len() - 1
            });
            self.symbols[idx].children.push(symbol);
        } else {
            self.symbols.push(symbol)
        }
    }

    fn functions(&mut self, rule: &Rule, region: Range<usize>, parent: Option<Range<usize>>) -> Result<()> {
        let subject = &self.text.as_bytes()[..region.end];
        let mut pos = region.start;
        while pos < region.end && !self.stop.cancelled() {
            let Some(m) = rule.main.find_at(subject, pos)? else { break };
            if m.end() <= pos {
                break;
            }
            if m.end() == region.end {
                break;
            }
            pos = m.end();
            let area = m.start()..m.end();
            if area.is_empty() {
                continue;
            }
            let Some(name) = extract(self.text, area.clone(), &rule.names)? else { continue };
            if self.ignored(name.start) {
                continue;
            }
            let owner = if parent.is_some() || rule.groups.is_empty() {
                parent.clone()
            } else {
                extract(self.text, area, &rule.groups)?
            };
            if owner.as_ref().is_none_or(|r| !self.ignored(r.start)) {
                self.add(name, owner);
            }
        }
        Ok(())
    }

    fn groups(&mut self, parser: &Parser) -> Result<Vec<Range<usize>>> {
        let mut spans = vec![];
        let (Some(group), Some(method)) = (&parser.group, &parser.method) else { return Ok(spans) };
        let mut pos = 0;
        while pos < self.text.len() && !self.stop.cancelled() {
            let Some(m) = group.main.find_at(self.text.as_bytes(), pos)? else { break };
            if m.end() <= pos {
                break;
            }
            pos = m.end();
            if self.ignored(m.start()) {
                continue;
            }
            let Some(name) = extract(self.text, m.start()..m.end(), &group.groups)? else { continue };
            if let Some((open, close)) = &parser.boundaries {
                pos = self.closing(pos, open, close)?
            }
            let range = m.start()..pos;
            if pos < self.text.len() {
                self.functions(method, range.clone(), Some(name))?;
            }
            spans.push(range);
        }
        Ok(spans)
    }
}

impl Parser {
    pub(super) fn symbols(&self, text: &str, stop: &Cancellation) -> Result<Vec<Symbol>> {
        let mut scan = Scan { text, stop, comments: vec![], groups: HashMap::new(), symbols: vec![] };
        if let Some(comment) = &self.comment {
            for hit in comment.find_iter(text.as_bytes()) {
                if stop.cancelled() {
                    return Ok(vec![]);
                }
                let hit = hit?;
                scan.comments.push(hit.start()..hit.end());
            }
        }
        let spans = scan.groups(self)?;
        if let Some(function) = &self.function {
            let mut start = 0;
            for span in spans {
                scan.functions(function, start..span.start, None)?;
                start = span.end;
            }
            scan.functions(function, start..text.len(), None)?;
        }
        Ok(scan.symbols)
    }
}
