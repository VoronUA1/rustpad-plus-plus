use anyhow::{Result, ensure};
use std::path::Path;

pub const VARIABLES: [(&str, &str); 11] = [
    ("FULL_CURRENT_PATH", "Full path to active file"),
    ("CURRENT_DIRECTORY", "Active file's directory"),
    ("FILE_NAME", "Active file's name"),
    ("NAME_PART", "File name without extension"),
    ("EXT_PART", "File extension (with .)"),
    ("CURRENT_WORD", "Selected word or word under caret"),
    ("RUSTPAD_DIRECTORY", "Rustpad++ directory"),
    ("RUSTPAD_FULL_FILE_PATH", "Full path of Rustpad++"),
    ("CURRENT_LINE", "Line number of caret"),
    ("CURRENT_COLUMN", "Column number of caret"),
    ("CURRENT_LINESTR", "Current line text"),
];

pub fn quote(path: &Path) -> String {
    let value = crate::foundation::platform::display(path);
    if value.contains([' ', '\t', '"']) { format!("\"{}\"", value.replace('"', "\\\"")) } else { value }
}

fn split(source: &str) -> Result<Vec<String>> {
    let mut args = Vec::new();
    let mut arg = String::new();
    let mut quote = None;
    let mut started = false;
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch.is_whitespace() && quote.is_none() {
            if started {
                args.push(std::mem::take(&mut arg));
                started = false;
            }
            continue;
        }
        if ch == '\\' && quote != Some('\'') {
            let mut count = 1;
            while chars.next_if_eq(&'\\').is_some() {
                count += 1
            }
            if chars.peek() == Some(&'"') {
                arg.extend(std::iter::repeat_n('\\', count / 2));
                if count % 2 != 0 {
                    chars.next();
                    arg.push('"');
                }
            } else {
                arg.extend(std::iter::repeat_n('\\', count))
            }
        } else if quote == Some(ch) {
            quote = None
        } else if quote.is_none() && (ch == '"' || ch == '\'' && !started && !cfg!(windows)) {
            quote = Some(ch)
        } else {
            arg.push(ch)
        }
        started = true;
    }
    ensure!(quote.is_none(), "Unclosed quotation mark");
    if started {
        args.push(arg)
    }
    Ok(args)
}

fn expand(mut source: &str, variable: &impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    while let Some(start) = source.find(['$', '%']) {
        out.push_str(&source[..start]);
        source = &source[start..];
        let pair = if source.starts_with("$(") {
            Some((2, ')'))
        } else if source.starts_with('%') {
            Some((1, '%'))
        } else {
            None
        };
        if let Some((skip, delimiter)) = pair
            && let Some(end) = source[skip..].find(delimiter)
        {
            let name = &source[skip..skip + end];
            let value = if delimiter == '%' { std::env::var(name).ok() } else { variable(name) };
            if let Some(value) = value {
                out.push_str(&value);
                source = &source[skip + end + 1..];
                continue;
            }
        }
        out.push(char::from(source.as_bytes()[0]));
        source = &source[1..];
    }
    out.push_str(source);
    out
}

pub fn arguments(source: &str, variable: impl Fn(&str) -> Option<String>) -> Result<Vec<String>> {
    let args: Vec<_> = split(source)?.into_iter().map(|s| expand(&s, &variable)).collect();
    ensure!(args.first().is_some_and(|arg| !arg.trim().is_empty()), "Enter a program to run");
    Ok(args)
}
