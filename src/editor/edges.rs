use super::rectangle::next;
use crate::foundation::Settings;

impl Settings {
    pub fn set_edge_columns(&mut self, value: &str) {
        if !value.bytes().all(|b| b.is_ascii_digit() || b == b' ') {
            return;
        }
        let positions = value.split_ascii_whitespace().filter(|v| v.len() < 5).collect::<Vec<_>>();
        if positions.len() != 1 {
            self.options.remove("CHECK_EDGEBGMODE");
        }
        self.values.insert("COLUMNPOS_EDIT".into(), positions.join(" "));
    }

    pub fn edge_columns(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.values
            .get("COLUMNPOS_EDIT")
            .into_iter()
            .flat_map(|s| s.split_ascii_whitespace())
            .filter_map(|v| v.parse::<usize>().ok())
            .filter(|&v| v <= 8192)
    }
}

pub fn split(text: &str, width: usize, tabs: usize) -> String {
    let mut out = String::with_capacity(text.len());
    for (row, mut line) in text.split('\n').enumerate() {
        if row != 0 {
            out.push('\n')
        }
        while !line.is_empty() {
            let mut column = 0;
            let mut boundary = 0;
            let mut end = line.len();
            for (i, ch) in line.char_indices() {
                column = next(column, ch, tabs.max(1));
                if column > width && i > 0 {
                    end = if boundary == 0 { i } else { boundary };
                    break;
                }
                if ch.is_whitespace() {
                    boundary = i + ch.len_utf8()
                }
            }
            out.push_str(&line[..end]);
            line = &line[end..];
            if !line.is_empty() {
                out.push('\n')
            }
        }
    }
    out
}
