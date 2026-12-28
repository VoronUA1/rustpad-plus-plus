use super::{Band, PrintJob};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Paper {
    pub width: f64,
    pub height: f64,
    pub selection: bool,
}

#[derive(Serialize)]
pub struct Page {
    pub header: [String; 3],
    pub lines: Vec<String>,
    pub footer: [String; 3],
}

#[derive(Serialize)]
pub struct Layout {
    pub pages: Vec<Page>,
    pub columns: usize,
    pub rows: usize,
    pub header_height: f64,
    pub line_height: f64,
    pub footer_height: f64,
}

impl Band {
    fn height(&self) -> f64 {
        if self.parts.iter().all(|parts| parts.len() == 1 && parts[0].is_empty()) {
            0.
        } else {
            self.size as f64 * 1.6 + 5.
        }
    }
    fn render(&self, page: usize) -> [String; 3] {
        let number = page.to_string();
        std::array::from_fn(|i| self.parts[i].join(&number))
    }
}

impl PrintJob {
    pub fn layout(&self, paper: Paper) -> Result<Layout> {
        let header_height = self.header.height();
        let footer_height = self.footer.height();
        let line_height = self.size as f64 * 1.35;
        let rows = ((paper.height - header_height - footer_height) / line_height) as usize;
        let columns = (paper.width / (self.size as f64 * 0.64)) as usize;
        ensure!(
            (1..=10000).contains(&rows) && (10..=10000).contains(&columns),
            "Margins or font size leave too little printable space."
        );
        let selected = paper.selection && self.start < self.end;
        let text = if selected { &self.text[self.start..self.end] } else { &self.text };
        let first = if selected { self.first_line } else { 1 };
        let number_width = if self.numbers {
            (first + text.bytes().filter(|&c| c == b'\n').count()).to_string().len() + 2
        } else {
            0
        };
        ensure!(columns > number_width, "No space for text beside the line numbers.");
        let mut pages = vec![self.page(1)];
        for (i, line) in text.split('\n').enumerate() {
            let mut current = if self.numbers {
                format!("{:>width$}  ", first + i, width = number_width - 2)
            } else {
                String::new()
            };
            let mut used = number_width;
            for c in line.chars() {
                if c == '\u{c}' && self.breaks {
                    if used > number_width {
                        Self::push(&mut pages, rows, current, self);
                    }
                    pages.push(self.page(pages.len() + 1));
                    current = " ".repeat(number_width);
                    used = number_width;
                    continue;
                }
                let repeats = if c == '\t' { self.tabs - (used - number_width) % self.tabs } else { 1 };
                for _ in 0..repeats {
                    if used == columns {
                        Self::push(&mut pages, rows, current, self);
                        current = " ".repeat(number_width);
                        used = number_width;
                    }
                    current.push(if c.is_control() { ' ' } else { c });
                    used += 1;
                }
            }
            Self::push(&mut pages, rows, current, self);
        }
        Ok(Layout { pages, columns, rows, header_height, line_height, footer_height })
    }
    fn page(&self, number: usize) -> Page {
        Page { header: self.header.render(number), lines: vec![], footer: self.footer.render(number) }
    }
    fn push(pages: &mut Vec<Page>, rows: usize, line: String, job: &Self) {
        if pages.last().is_none_or(|page| page.lines.len() == rows) {
            pages.push(job.page(pages.len() + 1));
        }
        if let Some(page) = pages.last_mut() {
            page.lines.push(line)
        }
    }
}

#[cfg(any(unix, test))]
impl Layout {
    pub fn plain_text(&self) -> String {
        let band = |parts: &[String; 3]| {
            let width = self.columns / 3;
            let [a, b, c] = parts.each_ref().map(|text| text.chars().take(width).collect::<String>());
            format!("{a:<width$}{b:^width$}{c:>width$}")
        };
        let mut output = String::new();
        for (number, page) in self.pages.iter().enumerate() {
            if number > 0 {
                output.push('\u{c}');
            }
            if self.header_height > 0. {
                output.push_str(&band(&page.header));
                output.push('\n');
            }
            output.push_str(&page.lines.join("\n"));
            if self.footer_height > 0. {
                output.push_str(&"\n".repeat(self.rows - page.lines.len() + 1));
                output.push_str(&band(&page.footer));
            }
        }
        output
    }
}
