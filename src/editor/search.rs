use regex::{Regex, RegexBuilder};
use std::ops::Range;
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
pub struct Query {
    pub find: String,
    pub replace: String,
    pub case: bool,
    pub word: bool,
    pub regex: bool,
    pub extended: bool,
    pub wrap: bool,
    pub backward: bool,
    pub in_selection: bool,
    pub scope: Range<usize>,
    pub recursive: bool,
    pub hidden: bool,
    pub bookmark: bool,
    pub purge: bool,
    pub dot_newline: bool,
    pub directory: String,
    pub filter: String,
}

impl Query {
    fn expand(&self, value: &str) -> String {
        if self.extended {
            value.replace("\\r\\n", "\n").replace("\\n", "\n").replace("\\t", "\t").replace("\\r", "\n")
        } else {
            value.into()
        }
    }
    pub fn compile(&self) -> anyhow::Result<Regex> {
        anyhow::ensure!(!self.find.is_empty(), "Enter text to find");
        let mut pattern = if self.regex { self.find.clone() } else { regex::escape(&self.expand(&self.find)) };
        if self.word {
            pattern = format!(r"\b(?:{pattern})\b")
        }
        Ok(RegexBuilder::new(&pattern)
            .dot_matches_new_line(self.dot_newline)
            .multi_line(true)
            .case_insensitive(!self.case)
            .build()?)
    }
    pub fn next(&self, text: &str, sel: Range<usize>, back: bool) -> anyhow::Result<Option<Range<usize>>> {
        let re = self.compile()?;
        let matches = || re.find_iter(text).map(|m| m.range()).filter(|m| !m.is_empty() || *m != sel);
        let result = if back {
            matches()
                .take_while(|m| m.end <= sel.start)
                .last()
                .or_else(|| self.wrap.then(|| matches().last()).flatten())
        } else {
            matches().find(|m| m.start >= sel.end).or_else(|| self.wrap.then(|| matches().next()).flatten())
        };
        Ok(result)
    }
    pub fn replaced(&self, text: &str) -> anyhow::Result<String> {
        let re = self.compile()?;
        Ok(if self.regex {
            re.replace_all(text, &self.replace).into_owned()
        } else {
            re.replace_all(text, regex::NoExpand(&self.expand(&self.replace))).into_owned()
        })
    }
    pub fn files(&self) -> anyhow::Result<Vec<Hit>> {
        let re = self.compile()?;
        let filters = self
            .filter
            .split_whitespace()
            .map(|s| format!("^{}$", regex::escape(s).replace("\\*", ".*").replace("\\?", ".")))
            .collect::<Vec<_>>()
            .join("|");
        let filter = RegexBuilder::new(&filters).case_insensitive(true).build()?;
        let mut hits = vec![];
        let mut dirs = vec![PathBuf::from(&self.directory)];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir)?.flatten() {
                let ty = entry.file_type()?;
                if ty.is_dir() {
                    if self.recursive && (self.hidden || !entry.file_name().to_string_lossy().starts_with('.')) {
                        dirs.push(entry.path());
                    }
                    continue;
                }
                if !ty.is_file()
                    || !filter.is_match(&entry.file_name().to_string_lossy())
                    || entry.metadata()?.len() > 32 * 1024 * 1024
                {
                    continue;
                }
                let Ok(data) = std::fs::read(entry.path()) else { continue };
                let Ok((text, _)) = super::encoding::decode(&data, None) else { continue };
                if text.contains('\0') {
                    continue;
                }
                collect(&text, &re, &entry.path(), &mut hits);
                if hits.len() >= 10000 {
                    return Ok(hits);
                }
            }
        }
        Ok(hits)
    }
}

pub struct Hit {
    pub path: PathBuf,
    pub row: usize,
    pub preview: String,
}

pub fn collect(text: &str, re: &Regex, path: &Path, hits: &mut Vec<Hit>) {
    for (row, line) in text.lines().enumerate() {
        if hits.len() >= 10000 {
            break;
        }
        if re.is_match(line) {
            hits.push(Hit { path: path.to_owned(), row, preview: line.trim().chars().take(240).collect() })
        }
    }
}

pub fn matching(text: &str, caret: usize) -> Option<Range<usize>> {
    let (at, c) =
        text.char_indices().find(|(i, c)| (*i == caret || *i + 1 == caret) && "[]{}()<>".contains(*c))?;
    let pairs = "()[]{}<>";
    let pos = pairs.find(c)?;
    let other = pairs.as_bytes()[pos ^ 1] as char;
    let mut depth = 0;
    let mut visit = |(i, ch): (usize, char)| {
        if ch == c {
            depth += 1
        }
        if ch == other {
            depth -= 1
        }
        (depth == 0).then_some(at.min(i)..at.max(i) + 1)
    };
    if pos % 2 == 0 {
        text.char_indices().skip_while(|(i, _)| *i < at).find_map(&mut visit)
    } else {
        text[..=at].char_indices().rev().find_map(visit)
    }
}
