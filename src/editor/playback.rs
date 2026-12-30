use gpui_kit::component::input::{Rope, RopeExt};
use std::ops::Range;

pub struct Playback {
    pub text: Rope,
    pub selection: Range<usize>,
    pub overtype: bool,
    prefix: usize,
    suffix: usize,
}

impl Playback {
    pub fn new(text: &Rope, selection: Range<usize>, overtype: bool) -> Self {
        Self { text: text.clone(), selection, overtype, prefix: text.len(), suffix: text.len() }
    }
    fn replace(&mut self, value: &str) {
        self.prefix = self.prefix.min(self.selection.start);
        self.suffix = self.suffix.min(self.text.len() - self.selection.end);
        self.text.replace(self.selection.clone(), value);
    }
    pub fn change(&self, original: &Rope) -> Option<(Range<usize>, String)> {
        if self.prefix + self.suffix > original.len() || original == &self.text {
            return None;
        }
        Some((
            self.prefix..original.len() - self.suffix,
            self.text.slice(self.prefix..self.text.len() - self.suffix).to_string(),
        ))
    }
    fn previous(&self, index: usize) -> usize {
        let mut offset = index.saturating_sub(1);
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }
    fn next(&self, index: usize) -> usize {
        index + self.text.char_at(index).map_or(0, char::len_utf8)
    }
    fn vertical(&self, index: usize, down: bool) -> usize {
        let row = self.text.offset_to_point(index).row;
        let target = if down { (row + 1).min(self.text.lines_len() - 1) } else { row.saturating_sub(1) };
        let column = self.text.slice(self.text.line_start_offset(row)..index).chars().count();
        let start = self.text.line_start_offset(target);
        let end = self.text.line_end_offset(target);
        start + self.text.slice(start..end).chars().take(column).map(char::len_utf8).sum::<usize>()
    }
    fn step(&mut self, cmd: &str) {
        let start = self.selection.start;
        let end = self.selection.end;
        let position = match cmd {
            "key:left" if start == end => self.previous(start),
            "key:left" => start,
            "key:right" if start == end => self.next(end),
            "key:right" => end,
            "key:home" => self.text.line_start_offset(self.text.offset_to_point(start).row),
            "key:end" => self.text.line_end_offset(self.text.offset_to_point(end).row),
            "key:down" | "key:up" => self.vertical(end, cmd == "key:down"),
            "key:backspace" | "EDIT_DELETE" => {
                if start == end {
                    if cmd == "key:backspace" {
                        self.selection.start = self.previous(start)
                    } else {
                        self.selection.end = self.next(end)
                    }
                }
                self.replace("");
                self.selection.start
            }
            "EDIT_SELECTALL" => {
                self.selection = 0..self.text.len();
                return;
            }
            _ => {
                let Some(text) = cmd.strip_prefix("insert:") else { return };
                if self.overtype && start == end && !text.chars().any(char::is_control) {
                    let length = self
                        .text
                        .slice(start..)
                        .chars()
                        .take_while(|&c| c != '\n')
                        .take(text.chars().count())
                        .map(char::len_utf8)
                        .sum::<usize>();
                    self.selection.end += length;
                }
                self.replace(text);
                start + text.len()
            }
        };
        self.selection = position..position;
    }
    pub fn supports(commands: &[String]) -> bool {
        commands.iter().all(|cmd| {
            cmd.starts_with("insert:")
                || cmd.starts_with("key:")
                || matches!(cmd.as_str(), "EDIT_DELETE" | "EDIT_SELECTALL")
        })
    }
    pub fn run(mut self, commands: &[String], times: Option<usize>) -> Self {
        let mut progress = Progress::new(&self.text, self.selection.end);
        for _ in 0..times.unwrap_or(usize::MAX) {
            for cmd in commands {
                self.step(cmd)
            }
            if times.is_none() && !progress.advance(&self.text, self.selection.end) {
                break;
            }
        }
        self
    }
}

pub struct Progress {
    row: usize,
    lines: usize,
    direction: std::cmp::Ordering,
    remaining: usize,
}
impl Progress {
    pub fn new(text: &Rope, cursor: usize) -> Self {
        Self {
            row: text.offset_to_point(cursor).row,
            lines: text.lines_len(),
            direction: std::cmp::Ordering::Equal,
            remaining: text.lines_len(),
        }
    }
    pub fn advance(&mut self, text: &Rope, cursor: usize) -> bool {
        let row = text.offset_to_point(cursor).row;
        let lines = text.lines_len();
        let direction = row.cmp(&self.row);
        let shrinking = lines < self.lines;
        if !shrinking && (direction.is_eq() || !self.direction.is_eq() && direction != self.direction) {
            return false;
        }
        if !direction.is_eq() {
            self.direction = direction
        }
        self.remaining = self.remaining.saturating_sub(row.abs_diff(self.row).max(1));
        self.row = row;
        self.lines = lines;
        self.remaining > 0
    }
}
