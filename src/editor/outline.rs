mod definition;
mod parser;
mod profile;
use crate::editor::search::Cancellation;
use regex::Regex;
use std::ops::Range;

#[cfg(test)]
pub fn validate() -> anyhow::Result<usize> {
    definition::validate()
}

pub struct Symbol {
    pub name: String,
    pub range: Range<usize>,
    pub children: Vec<Symbol>,
}

fn patterns(language: &str) -> Result<(Regex, Regex), regex::Error> {
    let (group, function) = match language {
        "RUST" => (
            r"^\b\B$",
            r#"^\s*(?:(?:pub(?:\([^)]*\))?|const|async|unsafe|extern(?:\s+"[^"]+")?)\s+)*fn\s+(?:r#)?(\w+)"#,
        ),
        "PYTHON" => (r"^\s*class\s+(\w+)", r"^\s*(?:async\s+)?def\s+(\w+)"),
        "GO" => (r"^\s*type\s+(\w+)\s+(?:struct|interface)", r"^\s*func\s+(?:\([^)]*\)\s*)?(\w+)"),
        "JAVASCRIPT" | "JS" | "TYPESCRIPT" => (
            r"^\s*(?:export\s+)?(?:default\s+)?class\s+([\w$]+)",
            r"^\s*(?:(?:export|default|async|static|public|private)\s+)*(?:function\s*\*?\s*([\w$]+)|(?:let|var|const)\s+([\w$]+)\s*=\s*(?:async\s*)?(?:function|\([^)]*\)\s*=>|\w+\s*=>)|([\w$]+)\s*\([^)]*\)\s*\{)",
        ),
        _ => (
            r"^\s*(?:(?:public|private|export|protected|abstract|final|static|pub|sealed)\s+)*(?:class|interface|struct|trait|impl|namespace)\s+([\w:]+)",
            r"^\s*(?:(?:pub|public|private|static|async|export|protected|virtual|override|inline|abstract|final|extern|const|unsafe)\s+)*(?:(?:fn|def|function|func|sub|Sub|Function)\s+([\w:$]+)|(?:[\w:<>,\[\]?*&]+\s+)+[*&]*([\w:~]+)\s*\()",
        ),
    };
    Ok((Regex::new(group)?, Regex::new(function)?))
}

fn code(line: &str, block: &mut bool, python: bool) -> String {
    let mut bytes = line.as_bytes().to_vec();
    let mut quote = None;
    let mut i = 0;
    while i < bytes.len() {
        let current = bytes[i];
        let next = bytes.get(i + 1).copied();
        if *block {
            bytes[i] = b' ';
            if current == b'*' && next == Some(b'/') {
                bytes[i + 1] = b' ';
                *block = false;
                i += 1;
            }
        } else if let Some(delimiter) = quote {
            if current == delimiter {
                quote = None
            } else if current == b'\\' {
                i += 1
            } else if matches!(current, b'{' | b'}') {
                bytes[i] = b' ';
            }
        } else if matches!(current, b'"' | b'\'' | b'\x60') {
            quote = Some(current);
        } else if python && current == b'#' || !python && current == b'/' && next == Some(b'/') {
            bytes.truncate(i);
            break;
        } else if !python && current == b'/' && next == Some(b'*') {
            bytes[i..i + 2].fill(b' ');
            *block = true;
            i += 1;
        }
        i += 1;
    }
    String::from_utf8(bytes).unwrap_or_default()
}

pub fn parse_in(
    folder: Option<&std::path::Path>,
    text: &str,
    language: &str,
    stop: &Cancellation,
) -> anyhow::Result<Vec<Symbol>> {
    if let Some(folder) = folder
        && let Some(def) = profile::load(folder, language)?
    {
        return def.parser()?.symbols(text, stop);
    }
    Ok(parse(text, language, stop))
}

pub fn parse(text: &str, language: &str, stop: &Cancellation) -> Vec<Symbol> {
    if let Some(def) = definition::get(language)
        && let Ok(parser) = def.parser()
        && let Ok(symbols) = parser.symbols(text, stop)
        && !symbols.is_empty()
    {
        return symbols;
    }
    let Ok((group, function)) = patterns(language) else { return vec![] };
    let mut result: Vec<Symbol> = vec![];
    let mut offset = 0;
    let mut block = false;
    let mut parent = None;
    let mut depth = 0usize;
    let python = language == "PYTHON";
    for line in text.split_inclusive('\n') {
        if stop.cancelled() {
            return vec![];
        }
        let start = offset;
        offset += line.len();
        let line = code(line, &mut block, python);
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        if python && parent.is_some_and(|(_, base)| indent <= base) {
            parent = None
        }
        let is_group = group.is_match(&line);
        let regex = if is_group { &group } else { &function };
        if let Some(captures) = regex.captures(&line)
            && let Some(found) = captures.iter().skip(1).flatten().next()
            && !matches!(found.as_str(), "if" | "switch" | "for" | "while" | "catch")
            && !trimmed.starts_with("return ")
            && !trimmed.starts_with("throw ")
        {
            let symbol = Symbol {
                name: found.as_str().to_owned(),
                range: start + found.start()..start + found.end(),
                children: vec![],
            };
            if is_group {
                parent = Some((result.len(), if python { indent } else { depth }));
                result.push(symbol);
            } else if let Some((i, _)) = parent {
                result[i].children.push(symbol);
            } else {
                result.push(symbol);
            }
        }
        if !python {
            for c in line.bytes() {
                match c {
                    b'{' => depth += 1,
                    b'}' => {
                        depth = depth.saturating_sub(1);
                        if parent.is_some_and(|(_, base)| depth <= base) {
                            parent = None
                        }
                    }
                    b';' if parent.is_some_and(|(_, base)| depth <= base) => parent = None,
                    _ => (),
                }
            }
        }
    }
    result
}
