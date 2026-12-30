use gpui_kit::component::input::{Rope, RopeExt};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Space,
    Word,
    Symbol,
    Upper,
    Lower,
    Digit,
    Other,
    Separator,
}

fn classify(c: char, part: bool, extra: &str) -> Class {
    if c.is_whitespace() {
        return Class::Space;
    }
    if part {
        if c == '_' || extra.contains(c) {
            Class::Separator
        } else if !c.is_ascii() {
            Class::Other
        } else if c.is_ascii_lowercase() {
            Class::Lower
        } else if c.is_ascii_uppercase() {
            Class::Upper
        } else if c.is_ascii_digit() {
            Class::Digit
        } else {
            Class::Symbol
        }
    } else if c.is_alphanumeric() || c == '_' || extra.contains(c) {
        Class::Word
    } else {
        Class::Symbol
    }
}

struct Walk<'a> {
    text: &'a Rope,
    index: usize,
    left: bool,
    part: bool,
    extra: &'a str,
}

impl Walk<'_> {
    fn next(&self) -> Option<(Class, usize)> {
        let mut i = self.index;
        if self.left {
            i = i.checked_sub(1)?;
            while !self.text.is_char_boundary(i) {
                i -= 1
            }
        }
        let c = self.text.char_at(i)?;
        Some((classify(c, self.part, self.extra), if self.left { i } else { i + c.len_utf8() }))
    }
    fn eat(&mut self, class: Class) -> bool {
        if let Some((kind, i)) = self.next()
            && kind == class
        {
            self.index = i;
            true
        } else {
            false
        }
    }
    fn skip(&mut self, class: Class) {
        while self.eat(class) {}
    }
    fn component(&mut self) {
        self.skip(Class::Separator);
        let Some((kind, pos)) = self.next() else { return };
        self.index = pos;
        if !self.left && kind == Class::Upper {
            if self.eat(Class::Lower) {
                self.skip(Class::Lower);
                return;
            }
            while let Some((Class::Upper, next)) = self.next() {
                let old = self.index;
                self.index = next;
                if matches!(self.next(), Some((Class::Lower, _))) {
                    self.index = old;
                    break;
                }
            }
        } else {
            self.skip(kind);
            if self.left && kind == Class::Lower {
                self.eat(Class::Upper);
            }
        }
    }
}

pub fn navigate(text: &Rope, index: usize, action: &str, extra: &str) -> usize {
    let left = action.contains("LEFT");
    let part = action.contains("PART");
    let mut walk = Walk { text, index, left, part, extra };
    if part {
        walk.component()
    } else {
        let skip_first = left != action.ends_with("END");
        if skip_first {
            walk.skip(Class::Space)
        }
        if let Some((kind, _)) = walk.next() {
            walk.skip(kind)
        }
        if !skip_first {
            walk.skip(Class::Space)
        }
    }
    walk.index
}
