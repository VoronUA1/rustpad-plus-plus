use super::{Query, replacement};
use anyhow::{Result, ensure};
use pcre2::bytes::{CaptureLocations, Regex, RegexBuilder};
use std::ops::Range;

pub enum Pattern {
    Literal(regex::Regex),
    Expression(Regex),
}

pub(super) struct Groups<'a> {
    locations: &'a CaptureLocations,
    names: &'a [Option<String>],
}

impl Groups<'_> {
    pub fn get(&self, index: usize) -> Option<Range<usize>> {
        self.locations.get(index).map(|(a, b)| a..b)
    }
    pub fn name(&self, name: &str) -> Option<Range<usize>> {
        self.get(self.names.iter().position(|s| s.as_deref() == Some(name))?)
    }
    pub fn len(&self) -> usize {
        self.locations.len()
    }
}

impl Pattern {
    pub(super) fn visit(
        &self,
        text: &str,
        accept: impl FnMut(Range<usize>, Option<Groups<'_>>) -> bool,
    ) -> Result<()> {
        self.visit_from(text, 0, accept)
    }

    fn visit_from(
        &self,
        text: &str,
        mut offset: usize,
        mut accept: impl FnMut(Range<usize>, Option<Groups<'_>>) -> bool,
    ) -> Result<()> {
        ensure!(text.is_char_boundary(offset), "Invalid search position");
        match self {
            Self::Literal(re) if offset > 0 => {
                while let Some(found) = re.find_at(text, offset) {
                    if !accept(found.range(), None) || found.is_empty() {
                        break;
                    }
                    offset = found.end();
                }
            }
            Self::Literal(re) => {
                for m in re.find_iter(text) {
                    if !accept(m.range(), None) {
                        break;
                    }
                }
            }
            Self::Expression(re) => {
                let mut locations = re.capture_locations();
                let mut previous = None;
                while let Some(found) = re.captures_read_at(&mut locations, text.as_bytes(), offset)? {
                    let range = found.start()..found.end();
                    ensure!(
                        text.get(range.clone()).is_some() && range.start >= offset,
                        "Match crosses a character boundary"
                    );
                    let empty = range.is_empty();
                    if (!empty || previous != Some(range.start))
                        && !accept(range, Some(Groups { locations: &locations, names: re.capture_names() }))
                    {
                        break;
                    }
                    offset = found.end();
                    previous = Some(offset);
                    if empty {
                        if offset == text.len() {
                            break;
                        }
                        offset = text.ceil_char_boundary(offset + 1);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn count(&self, text: &str) -> Result<usize> {
        let mut count = 0;
        self.visit(text, |_, _| {
            count += 1;
            true
        })?;
        Ok(count)
    }

    pub fn ranges(&self, text: &str, base: usize) -> Result<Vec<Range<usize>>> {
        let mut ranges = Vec::new();
        self.visit(text, |r, _| {
            ranges.push(base + r.start..base + r.end);
            true
        })?;
        Ok(ranges)
    }

    #[cfg(test)]
    pub fn is_match(&self, text: &str) -> bool {
        match self {
            Self::Literal(re) => re.is_match(text),
            Self::Expression(re) => re.is_match(text.as_bytes()).unwrap_or(false),
        }
    }
}

impl Query {
    pub fn literal(&self) -> Result<regex::Regex> {
        ensure!(!self.find.is_empty(), "Enter text to find");
        let mut pattern = regex::escape(&self.expand(&self.find));
        if self.word {
            pattern = format!(r"\b(?:{pattern})\b")
        }
        Ok(regex::RegexBuilder::new(&pattern).multi_line(true).case_insensitive(!self.case).build()?)
    }

    pub fn compile(&self) -> Result<Pattern> {
        if !self.regex {
            return Ok(Pattern::Literal(self.literal()?));
        }
        ensure!(!self.find.is_empty(), "Enter text to find");
        let pattern = self.find.replace(r"\<", r"\b(?=\w)").replace(r"\>", r"(?<=\w)\b");
        Ok(Pattern::Expression(
            RegexBuilder::new()
                .utf(true)
                .ucp(true)
                .caseless(!self.case)
                .multi_line(true)
                .dotall(self.dot_newline)
                .build(&pattern)?,
        ))
    }

    pub fn next(&self, text: &str, sel: Range<usize>, back: bool) -> Result<Option<Range<usize>>> {
        self.next_match(&self.compile()?, text, sel, back)
    }

    pub fn next_match(
        &self,
        re: &Pattern,
        text: &str,
        sel: Range<usize>,
        back: bool,
    ) -> Result<Option<Range<usize>>> {
        let mut direct = None;
        let mut wrapped = None;
        if !back {
            re.visit_from(text, sel.end, |range, _| {
                if range.is_empty() && range == sel {
                    return true;
                }
                direct = Some(range);
                false
            })?;
            if direct.is_some() || !self.wrap || sel.end == 0 {
                return Ok(direct);
            }
        }
        re.visit(text, |range, _| {
            if range.is_empty() && range == sel {
                return true;
            }
            if !back {
                wrapped = Some(range);
                return false;
            }
            if range.end <= sel.start {
                direct = Some(range.clone())
            } else if direct.is_some() || !self.wrap {
                return false;
            }
            wrapped = Some(range);
            true
        })?;
        Ok(direct.or(if self.wrap { wrapped } else { None }))
    }

    fn replacement(&self, text: &str, groups: Option<Groups<'_>>) -> String {
        match groups {
            Some(groups) => replacement::expand(text, &groups, &self.replace),
            None => self.expand(&self.replace),
        }
    }

    pub fn replacement_at(&self, re: &Pattern, text: &str, selection: &Range<usize>) -> Result<Option<String>> {
        let mut result = None;
        re.visit_from(text, selection.start, |r, groups| {
            if r == *selection {
                result = Some(self.replacement(text, groups))
            }
            false
        })?;
        if result.is_some() || selection.start == 0 || !self.regex || !self.find.contains(r"\K") {
            return Ok(result);
        }
        re.visit(text, |r, groups| {
            if r == *selection {
                result = Some(self.replacement(text, groups))
            }
            r.start < selection.start
        })?;
        Ok(result)
    }

    #[cfg(test)]
    pub fn replaced(&self, text: &str) -> Result<String> {
        let (count, output) = self.replace_matches(&self.compile()?, text)?;
        Ok(if count == 0 { text.to_owned() } else { output })
    }

    pub fn replace_matches(&self, re: &Pattern, text: &str) -> Result<(usize, String)> {
        let mut output = String::new();
        let mut count = 0;
        let mut end = 0;
        re.visit(text, |r, groups| {
            if count == 0 {
                output.reserve(text.len());
            }
            count += 1;
            output.push_str(&text[end..r.start]);
            output.push_str(&self.replacement(text, groups));
            end = r.end;
            true
        })?;
        if count > 0 {
            output.push_str(&text[end..]);
        }
        Ok((count, output))
    }
}
