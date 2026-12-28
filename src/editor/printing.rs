pub mod layout;
use crate::foundation::Settings;
use chrono::Local;
use serde::Serialize;
use std::{ops::Range, path::Path};

pub const VARIABLES: [(&str, &str); 7] = [
    ("Full file name path", "$(FULL_CURRENT_PATH)"),
    ("File name", "$(FILE_NAME)"),
    ("File directory", "$(CURRENT_DIRECTORY)"),
    ("Page", "$(CURRENT_PRINTING_PAGE)"),
    ("Short date format", "$(SHORT_DATE)"),
    ("Long date format", "$(LONG_DATE)"),
    ("Time", "$(TIME)"),
];

pub const PARTS: [(&str, &str); 6] = [
    ("EDIT_HLEFT", "Header Left part"),
    ("EDIT_HMIDDLE", "Header Middle part"),
    ("EDIT_HRIGHT", "Header Right part"),
    ("EDIT_FLEFT", "Footer Left part"),
    ("EDIT_FMIDDLE", "Footer Middle part"),
    ("EDIT_FRIGHT", "Footer Right part"),
];

pub const MARGINS: [&str; 4] = ["EDIT_ML", "EDIT_MR", "EDIT_MT", "EDIT_MB"];

#[derive(Serialize)]
pub struct Band {
    pub parts: [Vec<String>; 3],
    pub font: String,
    pub size: usize,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Serialize)]
pub struct PrintJob {
    pub title: String,
    #[serde(skip)]
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub first_line: usize,
    pub numbers: bool,
    pub breaks: bool,
    pub tabs: usize,
    pub margins: [usize; 4],
    pub header: Band,
    pub footer: Band,
    pub font: String,
    pub size: usize,
    pub foreground: u32,
    pub background: u32,
}

impl PrintJob {
    pub fn new(s: &Settings, name: &str, path: Option<&Path>, text: &str, selection: Range<usize>) -> Self {
        let now = Local::now();
        let full = path.map_or_else(|| name.to_owned(), crate::foundation::platform::display);
        let directory = path.and_then(Path::parent).map(crate::foundation::platform::display).unwrap_or_default();
        let values = [
            full,
            name.to_owned(),
            directory,
            String::new(),
            now.format("%x").to_string(),
            now.format("%A, %B %-d, %Y").to_string(),
            now.format("%H:%M").to_string(),
        ];
        let band = |prefix, first: usize| {
            let font = s.values.get(&format!("COMBO_{prefix}FONTNAME")).filter(|name| !name.is_empty());
            Band {
                parts: std::array::from_fn(|i| {
                    let template = s.values.get(PARTS[first + i].0).map_or("", String::as_str);
                    expand(template, &values)
                }),
                font: font.map_or_else(|| s.font_family().to_owned(), Clone::clone),
                size: s.number(&format!("COMBO_{prefix}FONTSIZE"), 9).clamp(6, 72),
                bold: s.enabled(&format!("CHECK_{prefix}BOLD")),
                italic: s.enabled(&format!("CHECK_{prefix}ITALIC")),
            }
        };
        let ink = s.color("foreground").unwrap_or(0);
        let paper = s.color("background").unwrap_or(0xffffff);
        let brightness = 299 * ((ink >> 16) & 255) + 587 * ((ink >> 8) & 255) + 114 * (ink & 255);
        let (foreground, background) = if s.enabled("RADIO_WYSIWYG") {
            (ink, paper)
        } else if s.enabled("RADIO_INVERT") {
            (ink ^ 0xffffff, paper ^ 0xffffff)
        } else if s.enabled("RADIO_BW") || brightness > 180000 {
            (0, 0xffffff)
        } else {
            (ink, 0xffffff)
        };
        let start = text.floor_char_boundary(selection.start.min(text.len()));
        let end = text.floor_char_boundary(selection.end.clamp(start, text.len()));
        Self {
            title: name.to_owned(),
            text: text.to_owned(),
            start,
            end,
            first_line: super::lines::number(text, start) + 1,
            numbers: s.enabled("CHECK_PRINTLINENUM"),
            breaks: s.enabled("CHECK_PRINTFORMFEED"),
            tabs: s.tabs.clamp(1, 16),
            margins: MARGINS.map(|id| s.number(id, 0).min(999)),
            header: band("H", 0),
            footer: band("F", 3),
            font: s.font_family().to_owned(),
            size: ((usize::from(s.font_size()) * 3 + 2) / 4).clamp(6, 72),
            foreground,
            background,
        }
    }
}

fn expand(mut template: &str, values: &[String; 7]) -> Vec<String> {
    let mut result = vec![];
    let mut segment = String::new();
    while let Some((before, after)) = template.split_once("$(") {
        segment.push_str(before);
        let Some((key, rest)) = after.split_once(')') else {
            segment.push_str("$(");
            template = after;
            break;
        };
        match VARIABLES.iter().position(|(_, token)| &token[2..token.len() - 1] == key) {
            Some(3) => result.push(std::mem::take(&mut segment)),
            Some(index) => segment.push_str(&values[index]),
            None => segment.push_str(&format!("$({key})")),
        }
        template = rest;
    }
    segment.push_str(template);
    result.push(segment);
    result
}
