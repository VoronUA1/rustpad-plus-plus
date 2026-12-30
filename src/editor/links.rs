use std::ops::Range;

pub const SCHEMES: &str = "svn:// cvs:// git:// imap:// irc:// irc6:// ircs:// ldap:// ldaps:// news: telnet:// gopher:// ssh:// sftp:// smb:// skype: snmp:// spotify: steam:// sms: slack:// chrome:// bitcoin:";
const STANDARD: &str = "ftp:// http:// https:// mailto: file://";

enum Part {
    Path,
    Query,
    Value,
    Quoted(char),
    Closed,
    Fragment,
}

fn plain(c: char) -> bool {
    c > ' '
        && !matches!(
            c,
            '"' | '#' | '<' | '>' | '{' | '}' | '?' | '\x7f' | '\u{a0}' | '\u{2002}'
                ..='\u{200b}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
}

fn extent(text: &str) -> usize {
    use Part::*;
    let mut part = Path;
    for (i, c) in text.char_indices() {
        part = match (part, c) {
            (Path, '?') => Query,
            (Path | Query, '#') => Fragment,
            (Query | Closed, '&' | '+' | '=' | ';') => Value,
            (Value, '\'' | '"' | '\u{60}') => Quoted(c),
            (Value, '(') => Quoted(')'),
            (Value, '[') => Quoted(']'),
            (Value, '{') => Quoted('}'),
            (Value, _) if plain(c) => Query,
            (Quoted(q), _) if q == c => Closed,
            (Quoted(q), _) if c >= ' ' => Quoted(q),
            (Fragment, '?') => Fragment,
            (state @ (Query | Fragment | Path), _) if plain(c) => state,
            _ => return i,
        }
    }
    text.len()
}

fn unpaired(text: &str, open: char, close: char) -> bool {
    let mut depth = 0;
    for c in text.chars().rev() {
        if c == close {
            depth += 1;
        } else if c == open {
            if depth == 0 {
                return false;
            }
            depth -= 1;
        }
    }
    depth == 0
}

fn trim(mut text: &str, before: Option<char>) -> usize {
    if let Some(q @ ('\'' | '\u{60}')) = before {
        text = text.strip_suffix(q).unwrap_or(text);
    }
    loop {
        text = text.trim_end_matches(['.', ',', ':', ';', '?', '!', '#']);
        let Some(close @ (')' | ']')) = text.chars().next_back() else { break };
        let rest = &text[..text.len() - 1];
        if !unpaired(rest, if close == ')' { '(' } else { '[' }, close) {
            break;
        }
        text = rest;
    }
    text.len()
}

fn valid_port(text: &str) -> bool {
    let Some(tail) = text.strip_prefix("//") else { return true };
    let authority = tail.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    host.ends_with(']') || host.rsplit_once(':').is_none_or(|(_, port)| port.bytes().all(|c| c.is_ascii_digit()))
}

pub fn ranges(text: &str, custom: &str) -> Vec<Range<usize>> {
    let mut result = Vec::new();
    let bytes = text.as_bytes();
    let mut skip = 0;
    for (colon, _) in text.match_indices(':') {
        if colon < skip {
            continue;
        }
        let mut start = colon;
        while start > 0 && bytes[start - 1].is_ascii_alphabetic() {
            start -= 1;
        }
        if start == colon || start > 0 && (bytes[start - 1].is_ascii_digit() || bytes[start - 1] == b'_') {
            continue;
        }
        let tail = &text[start..];
        if !STANDARD
            .split_whitespace()
            .chain(custom.split_whitespace())
            .any(|scheme| tail.get(..scheme.len()).is_some_and(|s| s.eq_ignore_ascii_case(scheme)))
        {
            continue;
        }
        let end = colon + 1 + extent(&text[colon + 1..]);
        if end <= colon + 1 || !valid_port(&text[colon + 1..end]) {
            skip = end;
            continue;
        }
        skip = start + trim(&text[start..end], text[..start].chars().next_back());
        result.push(start..skip);
    }
    result
}
