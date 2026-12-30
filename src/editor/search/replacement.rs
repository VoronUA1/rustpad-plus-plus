use super::pattern::Groups;
use std::str::Chars;

#[derive(Default, Clone, Copy)]
enum Case {
    #[default]
    Original,
    Lower,
    Upper,
}

struct Format<'a, 's> {
    captures: &'a Groups<'s>,
    text: &'s str,
    output: String,
    mode: Case,
    letter: Option<Case>,
}

fn take(chars: &mut Chars<'_>, test: impl Fn(char) -> bool) -> String {
    let mut result = String::new();
    while let Some(ch) = chars.clone().next().filter(|&ch| test(ch)) {
        result.push(ch);
        chars.next();
    }
    result
}

fn group(chars: &mut Chars<'_>) -> String {
    if chars.as_str().starts_with('{') {
        chars.next();
        let name = take(chars, |ch| ch != '}');
        chars.next();
        name
    } else {
        take(chars, |ch| ch.is_ascii_digit())
    }
}

impl<'s> Format<'_, 's> {
    fn emit(&mut self, ch: char) {
        match self.letter.take().unwrap_or(self.mode) {
            Case::Original => self.output.push(ch),
            Case::Lower => self.output.extend(ch.to_lowercase()),
            Case::Upper => self.output.extend(ch.to_uppercase()),
        }
    }

    fn value(&self, name: &str) -> Option<&'s str> {
        let m = match name {
            "&" | "MATCH" => self.captures.get(0),
            "PREMATCH" => return self.text.get(..self.captures.get(0)?.start),
            "POSTMATCH" => return self.text.get(self.captures.get(0)?.end..),
            "+" | "LAST_PAREN_MATCH" => (1..self.captures.len()).rev().find_map(|i| self.captures.get(i)),
            _ => match name.parse::<usize>() {
                Ok(i) => self.captures.get(i),
                Err(_) => self.captures.name(name),
            },
        }?;
        self.text.get(m)
    }

    fn insert(&mut self, name: &str) {
        if let Some(text) = self.value(name) {
            for ch in text.chars() {
                self.emit(ch)
            }
        }
    }

    fn dollar(&mut self, chars: &mut Chars<'_>) {
        let Some(next) = chars.clone().next() else { return self.emit('$') };
        if next == '{' || next.is_ascii_digit() {
            self.insert(&group(chars));
            return;
        }
        chars.next();
        match next {
            '$' => self.emit('$'),
            '&' => self.insert("&"),
            '\u{60}' => self.insert("PREMATCH"),
            '\'' => self.insert("POSTMATCH"),
            '+' if chars.as_str().starts_with('{') => self.insert(&group(chars)),
            '+' => self.insert("+"),
            c if c.is_alphabetic() || c == '_' => {
                let mut name = c.to_string();
                name.push_str(&take(chars, |c| c.is_alphanumeric() || c == '_'));
                self.insert(&name);
            }
            c => {
                self.emit('$');
                self.emit(c)
            }
        }
    }

    fn escape(&mut self, chars: &mut Chars<'_>) {
        let Some(ch) = chars.next() else { return self.emit('\\') };
        match ch {
            '1'..='9' => self.insert(&ch.to_string()),
            'g' if chars.as_str().starts_with('{') => self.insert(&group(chars)),
            'n' => self.emit('\n'),
            'r' => self.emit('\r'),
            't' => self.emit('\t'),
            '0' => self.emit('\0'),
            'a' => self.emit('\x07'),
            'b' => self.emit('\x08'),
            'f' => self.emit('\x0c'),
            'v' => self.emit('\x0b'),
            'e' => self.emit('\x1b'),
            'L' => self.mode = Case::Lower,
            'U' => self.mode = Case::Upper,
            'l' => self.letter = Some(Case::Lower),
            'u' => self.letter = Some(Case::Upper),
            'E' => {
                self.mode = Case::Original;
                self.letter = None
            }
            'x' => {
                let value =
                    if chars.as_str().starts_with('{') { group(chars) } else { chars.by_ref().take(2).collect() };
                if let Some(c) = u32::from_str_radix(&value, 16).ok().and_then(char::from_u32) {
                    self.emit(c)
                }
            }
            _ => self.emit(ch),
        }
    }

    fn section(&mut self, chars: &mut Chars<'_>, active: bool, depth: usize) -> bool {
        while let Some(ch) = chars.next() {
            match ch {
                '(' if depth < 32 && chars.as_str().starts_with('?') => {
                    chars.next();
                    let name = group(chars);
                    let matched = self.value(&name).is_some();
                    if self.section(chars, active && matched, depth + 1) {
                        self.section(chars, active && !matched, depth + 1);
                    }
                }
                ')' if depth > 0 => return false,
                ':' if depth > 0 => return true,
                '\\' if !active => {
                    chars.next();
                }
                _ if !active => {}
                '\\' => self.escape(chars),
                '$' => self.dollar(chars),
                _ => self.emit(ch),
            }
        }
        false
    }
}

pub(super) fn expand(text: &str, captures: &Groups<'_>, replacement: &str) -> String {
    let mut format = Format { captures, text, output: String::new(), mode: Case::Original, letter: None };
    format.section(&mut replacement.chars(), true, 0);
    format.output.replace("\r\n", "\n").replace('\r', "\n")
}
