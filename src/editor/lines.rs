use crate::foundation::catalog::Language;
use std::{collections::HashSet, ops::Range};

pub fn block(text: &str, selection: Range<usize>) -> Range<usize> {
    let start = text[..selection.start].rfind('\n').map_or(0, |i| i + 1);
    let end = if !selection.is_empty() && text[..selection.end].ends_with('\n') {
        selection.end - 1
    } else {
        text[selection.end..].find('\n').map_or(text.len(), |i| selection.end + i)
    };
    start..end
}

pub fn number(text: &str, offset: usize) -> usize {
    text[..offset].bytes().filter(|b| *b == b'\n').count()
}
pub fn offset(text: &str, row: usize) -> usize {
    if row == 0 { 0 } else { text.match_indices('\n').nth(row - 1).map_or(text.len(), |(i, _)| i + 1) }
}

pub fn case(id: &str, text: &str) -> String {
    let mut start = true;
    let mut out = String::new();
    let mut random = std::hash::RandomState::new();
    for c in text.chars() {
        let upper = match id {
            "UPPERCASE" => true,
            "LOWERCASE" => false,
            "INVERTCASE" => c.is_lowercase(),
            "RANDOMCASE" => {
                use std::hash::BuildHasher;
                let b = random.hash_one(c) % 2 == 0;
                random = std::hash::RandomState::new();
                b
            }
            _ => start,
        };
        if upper {
            out.extend(c.to_uppercase())
        } else if id.ends_with("_BLEND") {
            out.push(c)
        } else {
            out.extend(c.to_lowercase())
        }
        if id.starts_with("SENTENCE") {
            if c.is_alphabetic() {
                start = false
            } else if ".!?\n".contains(c) {
                start = true
            }
        } else {
            start = !c.is_alphanumeric()
        }
    }
    out
}

fn sort(id: &str, lines: &mut [&str]) {
    if id.ends_with("REVERSE_ORDER") {
        lines.reverse();
        return;
    }
    if id.ends_with("RANDOMLY") {
        use std::hash::BuildHasher;
        let rng = std::collections::hash_map::RandomState::new();
        lines.sort_by_cached_key(|s| rng.hash_one(s));
        return;
    }
    lines.sort_by(|a, b| {
        let order = if id.contains("LENGTH") {
            a.chars().count().cmp(&b.chars().count())
        } else if id.contains("CASE_INSENS") || id.contains("LOCALE") {
            a.to_lowercase().cmp(&b.to_lowercase())
        } else if id.contains("INTEGER") || id.contains("DECIMAL") {
            let parse = |s: &str| {
                let value = s.split_whitespace().next().unwrap_or_default();
                if id.contains("INTEGER") {
                    value.parse::<i128>().unwrap_or(0) as f64
                } else if id.contains("COMMA") {
                    value.replace(',', ".").parse::<f64>().unwrap_or_default()
                } else {
                    value.parse::<f64>().unwrap_or_default()
                }
            };
            parse(a).total_cmp(&parse(b))
        } else {
            a.cmp(b)
        };
        if id.ends_with("_DESCENDING") { order.reverse() } else { order }
    })
}

pub fn transform(id: &str, text: &str, lang: &Language, width: usize) -> Option<String> {
    let mut lines: Vec<_> = text.split('\n').collect();
    let end = text.ends_with('\n');
    if end {
        lines.pop();
    }
    let spaces = " ".repeat(width);
    match id {
        "REMOVE_ANY_DUP_LINES" => {
            let mut seen = HashSet::new();
            lines.retain(|l| seen.insert(*l));
        }
        "REMOVE_CONSECUTIVE_DUP_LINES" => lines.dedup(),
        "REMOVEEMPTYLINES" => lines.retain(|s| !s.is_empty()),
        "REMOVEEMPTYLINESWITHBLANK" => lines.retain(|s| !s.trim().is_empty()),
        "JOIN_LINES" | "EOL2WS" => return Some(lines.join(" ")),
        "TRIMALL" => return Some(lines.iter().map(|s| s.trim()).collect::<Vec<_>>().join(" ")),
        "SPLIT_LINES" => return Some(lines.iter().flat_map(|s| wrap(s, 80)).collect::<Vec<_>>().join("\n")),
        _ if id.starts_with("SORTLINES_") => sort(id, &mut lines),
        _ => {
            let token = if lang.comment_line.is_empty() { "//" } else { &lang.comment_line };
            let uncomment = id == "BLOCK_UNCOMMENT"
                || id == "BLOCK_COMMENT"
                    && lines.iter().filter(|s| !s.trim().is_empty()).all(|s| s.trim_start().starts_with(token));
            let mut result = Vec::new();
            for line in &lines {
                let body = line.trim_start();
                let indent = &line[..line.len() - body.len()];
                result.push(match id {
                    "TRIMTRAILING" => line.trim_end().into(),
                    "TRIMLINEHEAD" => body.into(),
                    "TRIM_BOTH" => line.trim().into(),
                    "TAB2SW" => line.replace('\t', &spaces),
                    "SW2TAB_ALL" => line.replace(&spaces, "\t"),
                    "SW2TAB_LEADING" => format!("{}{body}", indent.replace(&spaces, "\t")),
                    "BLOCK_COMMENT_SET" | "BLOCK_COMMENT" | "BLOCK_UNCOMMENT" => {
                        if uncomment {
                            format!(
                                "{indent}{}",
                                body.strip_prefix(token).map_or(body, |s| s.strip_prefix(' ').unwrap_or(s))
                            )
                        } else {
                            format!("{indent}{token} {body}")
                        }
                    }
                    _ => return None,
                });
            }
            let mut output = result.join("\n");
            if end && !result.is_empty() {
                output.push('\n')
            }
            return Some(output);
        }
    }
    let mut output = lines.join("\n");
    if end && !lines.is_empty() {
        output.push('\n')
    }
    Some(output)
}

fn wrap(mut line: &str, width: usize) -> Vec<&str> {
    let mut lines = vec![];
    while let Some((limit, _)) = line.char_indices().nth(width) {
        let index = line[..limit].rfind(' ').filter(|&i| i > 0).unwrap_or(limit);
        lines.push(&line[..index]);
        line = line[index..].trim_start();
    }
    lines.push(line);
    lines
}

pub fn move_block(text: &str, range: Range<usize>, down: bool) -> Option<(Range<usize>, String, Range<usize>)> {
    let chunk = &text[range.clone()];
    if down && range.end < text.len() {
        let next = block(text, range.end + 1..range.end + 1);
        let start = range.start + next.len() + 1;
        Some((range.start..next.end, format!("{}\n{chunk}", &text[next]), start..start + chunk.len()))
    } else if !down && range.start > 0 {
        let prev = block(text, range.start - 1..range.start - 1);
        let start = prev.start;
        Some((start..range.end, format!("{chunk}\n{}", &text[prev]), start..start + chunk.len()))
    } else {
        None
    }
}
pub fn folds(text: &str) -> Vec<gpui_kit::component::input::FoldRange> {
    use gpui_kit::component::input::FoldRange;
    let mut ranges = vec![];
    let mut stack: Vec<(usize, usize)> = vec![];
    let mut previous = None;
    for (row, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        while stack.last().is_some_and(|&(_, level)| level >= indent) {
            if let Some((start, _)) = stack.pop() {
                ranges.push(FoldRange::new(start, row))
            }
        }
        if let Some((prev, depth)) = previous
            && indent > depth
        {
            stack.push((prev, depth))
        }
        previous = Some((row, indent))
    }
    let end = text.lines().count();
    for (start, _) in stack {
        ranges.push(FoldRange::new(start, end))
    }
    ranges.sort_by_key(|r| r.start_line);
    ranges
}
