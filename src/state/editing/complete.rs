use super::*;
use crate::foundation::library::{Entry, Library};
use std::collections::{BTreeMap, BTreeSet};
type Words = BTreeMap<String, Vec<String>>;
static API: std::sync::LazyLock<Library<Words>> = include!(concat!(env!("OUT_DIR"), "/completion.rs"));

fn dictionary(language: &str) -> Option<&'static Words> {
    API.get(&catalog::language(language).name.to_lowercase())
}
fn identifier(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Pad {
    pub fn insert_pair(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.doc().readonly || self.doc().monitoring || key.is_empty() {
            return false;
        }
        let s = &self.settings;
        let close = match key {
            "(" if s.enabled("AUTOCPARENTHESES_CHECK") => ")",
            "[" if s.enabled("AUTOCBRACKET_CHECK") => "]",
            "{" if s.enabled("AUTOCCURLYBRACKET_CHECK") => "}",
            "\"" if s.enabled("AUTOC_DOUBLEQUOTESCHECK") => "\"",
            "'" if s.enabled("AUTOC_QUOTESCHECK") => "'",
            _ => {
                let Some(close) = (1..=3).find_map(|i| {
                    if s.values.get(&format!("MACHEDPAIROPEN_EDIT{i}"))?.as_str() != key {
                        return None;
                    }
                    s.values.get(&format!("MACHEDPAIRCLOSE_EDIT{i}")).filter(|s| !s.is_empty())
                }) else {
                    return false;
                };
                close.as_str()
            }
        };
        let input = self.input();
        let range = input.read(cx).selected_range();
        let start = range.start + key.len();
        let content = &input.read(cx).value()[range.clone()];
        let end = start + content.len();
        self.replace(range, format!("{key}{content}{close}"), false, w, cx);
        self.highlight(start..end, cx);
        true
    }
    pub fn autocomplete(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let s = &self.settings;
        let editor = self.input();
        let input = editor.read(cx);
        if !s.enabled("AUTOC_ENABLECHECK")
            || !input.selected_range().is_empty()
            || self.waiting
            || !self.dialog.is_empty()
            || !input.focus_handle(cx).is_focused(w)
            || input.text().len() > 1024 * 1024 && !s.enabled("CHECK_PERFORMANCE_ALLOWAUTOCOMPLETION")
        {
            return;
        }
        self.complete("AUTO", w, cx)
    }

    pub(super) fn complete(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let input = self.input();
        let text = input.read(cx).value();
        let at = input.read(cx).cursor();
        let head = &text[..at];
        let language = self.doc().language.clone();
        if id.starts_with("FUNCCALLTIP") {
            let name = head
                .rsplit_once('(')
                .map_or(head, |(s, _)| s)
                .trim_end()
                .rsplit(|c| !identifier(c))
                .next()
                .unwrap_or_default();
            let mut tips = dictionary(&language).and_then(|api| api.get(name)).cloned().unwrap_or_default();
            tips.extend(
                tools::functions(&text)
                    .into_iter()
                    .map(|(_, line)| line)
                    .filter(|s| s.contains(&format!("{name}("))),
            );
            if tips.is_empty() {
                self.alert("No matching function signature.", cx);
                return;
            }
            let n = tips.len();
            self.workspace.overload = match id {
                "FUNCCALLTIP_NEXT" => (self.workspace.overload + 1) % n,
                "FUNCCALLTIP_PREVIOUS" => (self.workspace.overload + n - 1) % n,
                _ => 0,
            };
            let tip = &tips[self.workspace.overload];
            self.alert(format!("{}/{}    {tip}", self.workspace.overload + 1, n), cx);
            return;
        }
        if id == "AUTOCOMPLETE_PATH" {
            let token = head.rsplit(['\n', '\t', '"', '\'', ' ']).next().unwrap_or_default();
            let (dir, prefix) = token.rfind(['\\', '/']).map_or(("", token), |i| token.split_at(i + 1));
            let folder =
                self.doc().path.as_ref().and_then(|p| p.parent()).unwrap_or(std::path::Path::new(".")).join(dir);
            let prefix = prefix.to_owned();
            let source = self.doc().id;
            self.work(
                w,
                cx,
                move || {
                    let mut items = BTreeSet::new();
                    for entry in std::fs::read_dir(folder)?.flatten() {
                        let mut label = entry.file_name().to_string_lossy().into_owned();
                        if label.starts_with(&prefix) {
                            if entry.file_type()?.is_dir() {
                                label.push(std::path::MAIN_SEPARATOR)
                            }
                            items.insert(label);
                        }
                    }
                    Ok((items, prefix))
                },
                move |pad, (items, prefix), w, cx| {
                    if source == pad.doc().id
                        && at == pad.input().read(cx).cursor()
                        && text == pad.input().read(cx).value()
                    {
                        pad.suggest(items, &prefix, false, w, cx)
                    }
                },
            );
            return;
        }
        let prefix = head.rsplit(|c| !identifier(c)).next().unwrap_or_default();
        let auto = id == "AUTO";
        if auto
            && (prefix.chars().count() < self.settings.number("AUTOC_CHAR_SLIDER", 1).clamp(1, 9)
                || self.settings.enabled("AUTOC_IGNORENUMBERS") && prefix.chars().all(|c| c.is_ascii_digit()))
        {
            return;
        }
        let mut words: BTreeSet<_> = if auto && self.settings.enabled("AUTOC_FUNCRADIO") {
            BTreeSet::new()
        } else {
            text.split(|c| !identifier(c))
                .filter(|s| s.starts_with(prefix) && s.len() > prefix.len())
                .map(String::from)
                .collect()
        };
        if (id == "AUTOCOMPLETE" || auto && !self.settings.enabled("AUTOC_WORDRADIO"))
            && let Some(api) = dictionary(&language)
        {
            words.extend(api.keys().filter(|s| s.starts_with(prefix) && s.len() > prefix.len()).cloned())
        }
        self.suggest(words, prefix, auto, w, cx)
    }

    fn suggest(
        &mut self,
        words: BTreeSet<String>,
        prefix: &str,
        auto: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let items: Vec<_> = words
            .into_iter()
            .take(100)
            .map(|word| {
                let id = format!("complete:{}", &word[prefix.len()..]);
                Menu::command(word, id)
            })
            .collect();
        if !auto && items.len() == 1 {
            return self.dispatch(&items[0].id, w, cx);
        }
        if items.is_empty() {
            return;
        }
        let at = self
            .input()
            .read(cx)
            .cursor_layout()
            .map(|(bounds, h)| bounds.origin + point(px(0.), h))
            .unwrap_or(point(px(80.), px(100.)));
        self.menu = Popup { levels: vec![(items, at.x.into(), at.y.into())], root: None, selected: vec![0] };
        cx.notify()
    }

    pub(super) fn column_selection(&self, text: &str, a: usize, b: usize, cx: &mut Context<Self>) {
        let col = |p| text[..p].rsplit('\n').next().unwrap_or_default().chars().count();
        let left = col(a).min(col(b));
        let right = col(a).max(col(b));
        let mut offset = lines::block(text, a.min(b)..a.min(b)).start;
        self.input().update(cx, |input, cx| {
            for (row, line) in text[offset..].split('\n').enumerate() {
                if offset > a.max(b) {
                    break;
                }
                let pos = |n| offset + line.char_indices().nth(n).map_or(line.len(), |(idx, _)| idx);
                let range = pos(left)..pos(right);
                if row == 0 {
                    input.set_selected_range(range, cx)
                } else {
                    input.add_selection(range, cx)
                }
                offset += line.len() + 1;
            }
        })
    }
}
