use anyhow::{Result, ensure};
const SECTION: &str = "[Default Applications]";
pub(super) fn entries(text: &str, target: &str) -> (Option<usize>, Option<usize>) {
    let mut section = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.starts_with('[') {
            if section.is_some() {
                break;
            }
            if line == SECTION {
                section = Some(i)
            }
        } else if section.is_some() && line.split_once('=').is_some_and(|(key, _)| key.trim() == target) {
            return (section, Some(i));
        }
    }
    (section, None)
}

pub fn update(text: &str, target: &str, value: Option<&str>) -> Result<String> {
    let mut lines = text.lines().map(str::to_owned).collect::<Vec<_>>();
    let (section, entry) = entries(text, target);
    if let Some(i) = entry {
        lines.remove(i);
    }
    if let Some(value) = value {
        ensure!(!value.contains(['\n', '\r']), "Invalid desktop entry");
        let at = section.unwrap_or_else(|| {
            lines.push(SECTION.into());
            lines.len() - 1
        });
        lines.insert(entry.unwrap_or(at + 1), format!("{target}={value}"));
    }
    Ok(lines.join("\n") + "\n")
}
