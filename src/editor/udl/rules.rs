use crate::foundation::udl::{Language, indexed};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Region {
    pub escape: Vec<String>,
    pub close: Vec<String>,
    pub nesting: u32,
}

pub(super) struct Rule {
    pub token: String,
    pub style: usize,
    pub bit: u32,
    pub region: Option<Region>,
    pub fold: usize,
    pub bounded: bool,
    pub prefix: bool,
}

pub(super) struct Rules {
    pub table: HashMap<char, Vec<Rule>>,
    pub ignore: bool,
    pub pure: u8,
    pub fold_comments: bool,
    pub numbers: Option<regex::Regex>,
}

pub const STYLES: [&str; 24] = [
    "DEFAULT",
    "COMMENTS",
    "LINE COMMENTS",
    "NUMBERS",
    "KEYWORDS1",
    "KEYWORDS2",
    "KEYWORDS3",
    "KEYWORDS4",
    "KEYWORDS5",
    "KEYWORDS6",
    "KEYWORDS7",
    "KEYWORDS8",
    "OPERATORS",
    "FOLDER IN CODE1",
    "FOLDER IN CODE2",
    "FOLDER IN COMMENT",
    "DELIMITERS1",
    "DELIMITERS2",
    "DELIMITERS3",
    "DELIMITERS4",
    "DELIMITERS5",
    "DELIMITERS6",
    "DELIMITERS7",
    "DELIMITERS8",
];

pub fn alternatives(text: &str) -> Vec<String> {
    if let Some(group) = text.strip_prefix("((").and_then(|v| v.strip_suffix("))")) {
        group.split_whitespace().map(String::from).collect()
    } else if text.is_empty() {
        Vec::new()
    } else {
        vec![text.into()]
    }
}

fn words(text: &str) -> Vec<String> {
    let mut rest = text.trim();
    let mut result = Vec::new();
    while let Some(first) = rest.chars().next() {
        if matches!(first, '\'' | '"')
            && let Some((word, next)) = rest[1..].split_once(first)
        {
            result.push(word.into());
            rest = next.trim_start();
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            result.push(rest[..end].into());
            rest = rest[end..].trim_start();
        }
    }
    result
}

fn numbers(l: &Language, ignore: bool) -> Option<regex::Regex> {
    let parts = |name: &str| {
        let list = l.list(&format!("Numbers, {name}"));
        let mut values = list.split_whitespace().map(regex::escape).collect::<Vec<_>>();
        values.sort_by_key(|s| std::cmp::Reverse(s.len()));
        values.join("|")
    };
    let decimal = match l.global.get("decimalSeparator").map(String::as_str) {
        Some("1") => ",",
        Some("2") => "[.,]",
        _ => r"\.",
    };
    let mut options = Vec::new();
    for i in [2, 1] {
        let prefix = parts(&format!("prefix{i}"));
        let extras = parts(&format!("extras{i}"));
        let suffix = parts(&format!("suffix{i}"));
        let digits = if extras.is_empty() { "[0-9]+".into() } else { format!("(?:[0-9]|{extras})+") };
        let end = if suffix.is_empty() { String::new() } else { format!("(?:{suffix})?") };
        if !prefix.is_empty() {
            options.push(format!("(?:{prefix}){digits}{end}"))
        }
        if i == 1 {
            options.push(format!(r"(?:{digits}(?:{decimal}[0-9]+)?|{decimal}[0-9]+)(?:[Ee][+-]?[0-9]+)?{end}"));
        } else if !suffix.is_empty() {
            options.push(format!("{digits}(?:{suffix})"))
        }
    }
    let mut pattern = format!("(?:{})", options.join("|"));
    let range = parts("range");
    if !range.is_empty() {
        pattern = format!("{pattern}(?:(?:{range}){pattern})?")
    }
    regex::RegexBuilder::new(&format!("^{pattern}")).case_insensitive(ignore).build().ok()
}

impl Rules {
    pub fn key(&self, ch: char) -> char {
        if self.ignore { ch.to_lowercase().next().unwrap_or(ch) } else { ch }
    }

    fn insert(&mut self, rule: Rule) {
        if let Some(ch) = rule.token.chars().next() {
            self.table.entry(self.key(ch)).or_default().push(rule)
        }
    }

    fn regions(&mut self, l: &Language, style: usize, bit: u32, fields: &[Vec<String>]) {
        let nesting = l
            .styles
            .get(STYLES[style])
            .and_then(|s| s.get("nesting"))
            .and_then(|n| n.parse().ok())
            .unwrap_or_default();
        for (index, open) in fields[0].iter().enumerate() {
            let group = |n: usize| {
                fields[n].get(index).or_else(|| fields[n].first()).map(|s| alternatives(s)).unwrap_or_default()
            };
            for token in alternatives(open) {
                self.insert(Rule {
                    token,
                    style,
                    bit,
                    region: Some(Region { escape: group(1), close: group(2), nesting }),
                    fold: 0,
                    bounded: false,
                    prefix: false,
                });
            }
        }
    }

    pub fn new(l: &Language) -> Self {
        let ignore = l.global.get("caseIgnored").is_some_and(|s| s == "yes");
        let mut rules = Self {
            table: HashMap::new(),
            ignore,
            pure: l.global.get("forcePureLC").and_then(|s| s.parse().ok()).unwrap_or_default(),
            fold_comments: l.global.get("allowFoldOfComments").is_some_and(|s| s == "yes"),
            numbers: numbers(l, ignore),
        };
        let mut comments = indexed(l.list("Comments"), 5);
        rules.regions(l, 2, 1 << 9, &comments[..3]);
        comments.insert(4, Vec::new());
        rules.regions(l, 1, 1 << 8, &comments[3..]);
        for (i, parts) in indexed(l.list("Delimiters"), 24).as_chunks::<3>().0.iter().enumerate() {
            rules.regions(l, i + 16, 1 << i, parts);
        }
        for (i, name) in ["code1", "code2", "comment"].iter().enumerate() {
            for (j, kind) in ["open", "middle", "close"].iter().enumerate() {
                for token in words(l.list(&format!("Folders in {name}, {kind}"))) {
                    rules.insert(Rule {
                        token,
                        style: 13 + i,
                        bit: 0,
                        region: None,
                        fold: j + 1,
                        bounded: i != 0,
                        prefix: false,
                    });
                }
            }
        }
        for i in 0..8 {
            let key = format!("Keywords{}", i + 1);
            let prefix = l.prefix.get(&key).is_some_and(|s| s == "yes");
            for token in words(l.list(&key)) {
                rules.insert(Rule {
                    token,
                    style: 4 + i,
                    bit: 1 << (i + 10),
                    region: None,
                    fold: 0,
                    bounded: true,
                    prefix,
                });
            }
        }
        for i in 0..2 {
            for token in words(l.list(&format!("Operators{}", i + 1))) {
                rules.insert(Rule {
                    token,
                    style: 12,
                    bit: 1 << (i + 24),
                    region: None,
                    fold: 0,
                    bounded: i == 1,
                    prefix: false,
                });
            }
        }
        for bucket in rules.table.values_mut() {
            bucket.sort_by_key(|rule| std::cmp::Reverse(rule.token.len()))
        }
        rules
    }
}
