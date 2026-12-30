use crate::editor::search::Cancellation;
use gpui_kit::component::input::{Rope, RopeExt};
use regex::Regex;
use std::{ops::Range, sync::LazyLock};

#[derive(Default, Debug)]
pub struct Highlights {
    pub tags: Vec<Range<usize>>,
    pub attributes: Vec<Range<usize>>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Markup {
    pub case_sensitive: bool,
    pub attributes: bool,
    pub embedded: bool,
}

struct Tag {
    span: Range<usize>,
    name: Range<usize>,
    closing: bool,
    single: bool,
}

fn starts(text: &Rope, at: usize, prefix: &str) -> bool {
    text.chars_at(at).take(prefix.len()).eq(prefix.chars())
}

fn skip(text: &Rope, start: usize, end: &str, stop: &Cancellation) -> usize {
    for (pos, ch) in text.char_indices_at(start) {
        if stop.cancelled() {
            break;
        }
        if end.starts_with(ch) && starts(text, pos, end) {
            return pos + end.len();
        }
    }
    text.len()
}

fn next_tag(text: &Rope, mut start: usize, embedded: bool, stop: &Cancellation) -> Option<Tag> {
    while start < text.len() && !stop.cancelled() {
        let (left, ch) = text.char_indices_at(start).find(|(_, ch)| *ch == '<' || stop.cancelled())?;
        if ch != '<' {
            return None;
        }
        let first = text.char_at(left + 1)?;
        if first == '!' {
            start = if starts(text, left, "<!--") {
                if embedded { left + 4 } else { skip(text, left + 4, "-->", stop) }
            } else if starts(text, left, "<![CDATA[") {
                skip(text, left + 9, "]]>", stop)
            } else {
                skip(text, left + 2, ">", stop)
            };
            continue;
        }
        if matches!(first, '?' | '%') && !embedded {
            start = skip(text, left + 2, if first == '?' { "?>" } else { "%>" }, stop);
            continue;
        }
        let closing = first == '/';
        let name = left + 1 + usize::from(closing);
        if !text.char_at(name).is_some_and(|ch| ch.is_alphabetic() || matches!(ch, ':' | '_')) {
            start = left + 1;
            continue;
        }
        let mut end = name;
        let mut quote = None;
        let mut previous = ' ';
        for (pos, ch) in text.char_indices_at(name) {
            if stop.cancelled() {
                return None;
            }
            if let Some(q) = quote {
                if q == ch {
                    quote = None
                }
            } else if pos == end && (ch.is_alphanumeric() || matches!(ch, ':' | '_' | '.' | '-')) {
                end += ch.len_utf8();
            } else if matches!(ch, '\'' | '"') {
                quote = Some(ch);
            } else if ch == '>' {
                return Some(Tag { span: left..pos + 1, name: name..end, closing, single: previous == '/' });
            } else if ch == '<' {
                start = pos;
                break;
            }
            previous = ch;
            start = pos + ch.len_utf8();
        }
    }
    None
}

impl Tag {
    fn contains(&self, caret: usize) -> bool {
        self.span.start < caret && caret < self.span.end
    }
    fn highlights(&self, text: &Rope, closing: Option<Range<usize>>, attrs: bool) -> Highlights {
        static ATTRIBUTE: LazyLock<Option<Regex>> =
            LazyLock::new(|| Regex::new(r#"[^\s"'=<>/]+\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'=<>]+)"#).ok());
        let tail = self.span.end - 1 - usize::from(self.single);
        let mut tags = vec![self.span.start..self.name.end, tail..self.span.end];
        tags.extend(closing);
        let mut attributes = Vec::new();
        if attrs
            && self.name.end < tail
            && let Some(pattern) = ATTRIBUTE.as_ref()
        {
            let offset = self.name.end;
            let values = text.slice(offset..tail).to_string();
            attributes.extend(pattern.find_iter(&values).map(|m| offset + m.start()..offset + m.end()));
        }
        Highlights { tags, attributes }
    }
}

impl Markup {
    fn name(self, text: &Rope, tag: &Tag) -> String {
        let mut name = text.slice(tag.name.clone()).to_string();
        if !self.case_sensitive {
            name.make_ascii_lowercase()
        }
        name
    }

    pub fn find(self, text: &Rope, caret: usize, stop: &Cancellation) -> Option<Highlights> {
        let mut start = 0;
        let mut opening = None;
        let mut name = String::new();
        let mut depth = 0;
        let mut stack = Vec::new();
        let mut raw = None;
        let mut closing_name = None;
        for (pos, ch) in text.char_indices_at(caret).reversed() {
            if stop.cancelled() {
                return None;
            }
            if ch == '>' {
                break;
            }
            if ch == '<' {
                if starts(text, pos, "</") {
                    let tag = next_tag(text, pos, self.embedded, stop)?;
                    if tag.contains(caret) {
                        closing_name = Some(self.name(text, &tag))
                    }
                }
                break;
            }
        }
        while let Some(tag) = next_tag(text, start, self.embedded, stop) {
            if tag.span.start >= caret && opening.is_none() {
                break;
            }
            start = tag.span.end;
            let key = self.name(text, &tag);
            if let Some(raw_name) = &raw {
                if !tag.closing || raw_name != &key {
                    continue;
                }
                raw = None;
            }
            if !self.embedded
                && !self.case_sensitive
                && !tag.single
                && !tag.closing
                && matches!(key.as_str(), "script" | "style")
            {
                raw = Some(key.clone());
            }
            if tag.single {
                if tag.contains(caret) {
                    return Some(tag.highlights(text, None, self.attributes));
                }
                continue;
            }
            if let Some(target) = &closing_name {
                if &key != target {
                    continue;
                }
                if tag.closing {
                    let open: Option<Tag> = stack.pop();
                    if tag.contains(caret) {
                        return Some(open?.highlights(text, Some(tag.span), self.attributes));
                    }
                } else {
                    stack.push(tag)
                }
                continue;
            }
            if tag.contains(caret) && !tag.closing {
                opening = Some(tag);
                name = key;
                depth = 1;
            } else if key == name {
                if tag.closing {
                    depth -= 1;
                    if depth == 0 {
                        return Some(opening?.highlights(text, Some(tag.span), self.attributes));
                    }
                } else {
                    depth += 1
                }
            }
        }
        None
    }
}
