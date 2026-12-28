use chrono::{Local, NaiveDate, NaiveDateTime, Timelike};
use std::fmt::Write;

pub fn preview(pattern: &str) -> String {
    NaiveDate::from_ymd_opt(1985, 10, 26)
        .and_then(|day| day.and_hms_opt(16, 24, 42))
        .map_or_else(String::new, |sample| custom(sample, pattern))
}

pub fn insert(id: &str, pattern: &str, reverse: bool) -> String {
    format_at(Local::now().naive_local(), id, pattern, reverse)
}

pub fn format_at(timestamp: NaiveDateTime, id: &str, pattern: &str, reverse: bool) -> String {
    let date = match id {
        "INSERT_DATETIME_SHORT" => timestamp.format("%x"),
        "INSERT_DATETIME_LONG" => timestamp.format("%A, %B %-d, %Y"),
        _ => return custom(timestamp, pattern),
    };
    let time = timestamp.format("%H:%M");
    if reverse { format!("{date} {time}") } else { format!("{time} {date}") }
}

fn custom(timestamp: NaiveDateTime, pattern: &str) -> String {
    if pattern.contains('%') && !pattern.contains("yyyy") {
        let mut value = String::new();
        if write!(value, "{}", timestamp.format(pattern)).is_ok() {
            return value;
        }
    }
    let mut output = String::new();
    let mut chars = pattern.chars().peekable();
    let mut literal = false;
    while let Some(ch) = chars.next() {
        if ch == '\'' {
            if chars.next_if_eq(&ch).is_some() {
                output.push(ch)
            } else {
                literal = !literal;
            }
            continue;
        }
        if literal || !"dMyHhmstg".contains(ch) {
            output.push(ch);
            continue;
        }
        let mut count = 1;
        while chars.next_if_eq(&ch).is_some() {
            count += 1
        }
        let part = match (ch, count) {
            ('d', 1) => "%-d",
            ('d', 2) => "%d",
            ('d', 3) => "%a",
            ('d', _) => "%A",
            ('M', 1) => "%-m",
            ('M', 2) => "%m",
            ('M', 3) => "%b",
            ('M', _) => "%B",
            ('y', 1) => "%-y",
            ('y', 2) => "%y",
            ('y', _) => "%Y",
            ('H', 1) => "%-H",
            ('H', _) => "%H",
            ('h', 1) => "%-I",
            ('h', _) => "%I",
            ('m', 1) => "%-M",
            ('m', _) => "%M",
            ('s', 1) => "%-S",
            ('s', _) => "%S",
            ('t', 1) => {
                if timestamp.hour() < 12 {
                    "A"
                } else {
                    "P"
                }
            }
            ('t', _) => "%p",
            _ => "AD",
        };
        output.push_str(&timestamp.format(part).to_string());
    }
    output
}
