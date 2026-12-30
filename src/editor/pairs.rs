use crate::foundation::Settings;

const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "keygen", "link", "meta", "param", "source",
    "track", "wbr",
];

fn after_open(text: &str, start: &str, end: &str) -> bool {
    text.rfind(start).is_some_and(|at| !text[at + start.len()..].contains(end))
}

pub fn tag(head: &str, language: &str) -> Option<String> {
    if !matches!(language, "HTML" | "XML") || head.ends_with('/') || head.ends_with("--") {
        return None;
    }
    let head = &head[head.ceil_char_boundary(head.len().saturating_sub(16384))..];
    let (before, body) = head.rsplit_once('<')?;
    if body.is_empty()
        || body.starts_with(['!', '?', '/'])
        || after_open(before, "<!--", "-->")
        || after_open(before, "<![CDATA[", "]]>")
    {
        return None;
    }
    let (name, attrs) = body.split_at(body.find(char::is_whitespace).unwrap_or(body.len()));
    if name.len() > 253
        || !name.starts_with(|c: char| c.is_alphabetic() || matches!(c, '_' | ':'))
        || !name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'))
    {
        return None;
    }
    let mut quote = None;
    for c in attrs.chars() {
        if quote == Some(c) {
            quote = None
        } else if quote.is_none() {
            if c == '>' {
                return None;
            }
            if matches!(c, '\'' | '"') {
                quote = Some(c)
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if language == "HTML" {
        let lower = before.to_ascii_lowercase();
        if VOID.iter().any(|tag| tag.eq_ignore_ascii_case(name))
            || after_open(&lower, "<script", "</script>")
            || after_open(&lower, "<style", "</style>")
        {
            return None;
        }
    }
    Some(format!("</{name}>"))
}

pub fn custom<'a>(s: &'a Settings, key: &str) -> Option<&'a str> {
    (1..=3).find_map(|i| {
        if s.values.get(&format!("MACHEDPAIROPEN_EDIT{i}"))?.as_str() != key {
            return None;
        }
        s.values.get(&format!("MACHEDPAIRCLOSE_EDIT{i}")).filter(|s| !s.is_empty()).map(String::as_str)
    })
}

pub fn standard(s: &Settings, key: &str) -> Option<&'static str> {
    match key {
        "(" if s.enabled("AUTOCPARENTHESES_CHECK") => Some(")"),
        "[" if s.enabled("AUTOCBRACKET_CHECK") => Some("]"),
        "{" if s.enabled("AUTOCCURLYBRACKET_CHECK") => Some("}"),
        "\"" if s.enabled("AUTOC_DOUBLEQUOTESCHECK") => Some("\""),
        "'" if s.enabled("AUTOC_QUOTESCHECK") => Some("'"),
        _ => None,
    }
}

pub fn allowed(text: &str, at: usize, quote: bool) -> bool {
    let prev = text[..at].chars().next_back().unwrap_or(' ');
    let next = text[at..].chars().next().unwrap_or(' ');
    let blank = |c| matches!(c, ' ' | '\n' | '\r' | '\t' | '\0');
    if !quote {
        return blank(next) || ")]}".contains(next);
    }
    blank(prev) && (blank(next) || ")]}".contains(next))
        || "([{".contains(prev) && blank(next)
        || matches!((prev, next), ('(', ')') | ('[', ']') | ('{', '}'))
}
