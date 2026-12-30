use crate::foundation::{Settings, catalog, lexer};
use std::{collections::HashMap, ops::Range};

#[derive(Clone, PartialEq)]
pub struct Group {
    pub color: Option<u32>,
    pub background: Option<u32>,
    pub font: u8,
    words: String,
    defaults: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct Keywords {
    language: String,
    pub groups: Vec<Group>,
}

impl Keywords {
    pub fn new(settings: &Settings, language: &str) -> Option<Self> {
        let name = catalog::language(language).name.to_lowercase();
        let prefix = settings.lexer_key(&name, "");
        let colors = format!("{name}.words.");
        if !settings.values.range(prefix.clone()..).next().is_some_and(|(key, _)| key.starts_with(&prefix))
            && !settings.colors.range(colors.clone()..).next().is_some_and(|(key, _)| key.starts_with(&colors))
        {
            return None;
        }
        let lexer = lexer::get(&name)?;
        let mut groups = Vec::new();
        for row in lexer.rows.iter().filter(|row| !row.1.is_empty()) {
            let words = settings.lexer_value(&name, &row.1);
            let key = row.key(&name);
            let color = settings.colors.get(&key).copied();
            let background = settings.colors.get(&format!("{key}.background")).copied();
            let font = settings.lexer_value(&name, &format!("font.{}", row.1)).parse().ok();
            let custom = color.is_some() || background.is_some() || font.is_some();
            if words.is_empty() && !custom {
                continue;
            }
            groups.push(Group {
                color: color
                    .filter(|_| !settings.enabled("GLOBAL_FG_CHECK"))
                    .or_else(|| settings.syntax_color(&name, row.slot())),
                background,
                font: font.unwrap_or(row.2),
                words: words.to_owned(),
                defaults: if custom { lexer.keywords(&row.1) } else { "" },
            });
        }
        (!groups.is_empty()).then(|| Self { language: language.into(), groups })
    }

    pub fn ranges(&self, text: &str) -> Vec<(Range<usize>, usize)> {
        let mut words = HashMap::new();
        for (i, group) in self.groups.iter().enumerate() {
            for word in group.defaults.split_whitespace().chain(group.words.split_whitespace()) {
                words.insert(word, i);
            }
        }
        let lang = catalog::language(&self.language);
        let mut ranges = Vec::new();
        let mut pos = 0;
        while let Some(ch) = text[pos..].chars().next() {
            let rest = &text[pos..];
            if !lang.comment_line.is_empty() && rest.starts_with(&lang.comment_line) {
                pos += rest.find('\n').unwrap_or(rest.len());
            } else if !lang.comment_start.is_empty()
                && !lang.comment_end.is_empty()
                && rest.starts_with(&lang.comment_start)
            {
                pos += lang.comment_start.len();
                pos = text[pos..].find(&lang.comment_end).map_or(text.len(), |n| pos + n + lang.comment_end.len());
            } else if matches!(ch, '"' | '\'' | '\u{60}') {
                pos += ch.len_utf8();
                let mut escape = false;
                for c in text[pos..].chars() {
                    pos += c.len_utf8();
                    if !escape && (c == ch || c == '\n') {
                        break;
                    }
                    escape = !escape && c == '\\';
                }
            } else if ch.is_alphanumeric() || ch == '_' {
                let start = pos;
                pos += rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
                if let Some(&group) = words.get(&text[start..pos]) {
                    ranges.push((start..pos, group));
                }
            } else {
                pos += ch.len_utf8();
            }
        }
        ranges
    }
}
