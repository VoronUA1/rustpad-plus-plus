use super::*;
use crate::editor::{lines, search};
use anyhow::ensure;

impl Pad {
    fn replace_open_files(&mut self, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        let selected = self.active;
        let re = self.query.compile()?;
        let mut count = 0;
        let mut files = 0;
        let mut locked = 0;
        for i in 0..self.docs.len() {
            let doc = &self.docs[i];
            if doc.readonly || doc.monitoring || doc.saving {
                locked += 1;
                continue;
            }
            let text = doc.input.read(cx).value();
            let found = re.find_iter(&text).count();
            if found == 0 {
                continue;
            }
            let next = self.query.replaced(&text)?;
            self.active = i;
            self.replace(0..text.len(), next, false, w, cx);
            count += found;
            files += 1;
        }
        self.active = selected;
        self.message = format!("{count} occurrences replaced in {files} documents.");
        if locked > 0 {
            self.message.push_str(&format!(" {locked} documents skipped."))
        }
        Ok(())
    }

    fn find_directory(&mut self, choose: bool, w: &mut Window, cx: &mut Context<Self>) {
        let dir = self.doc().path.as_ref().and_then(|p| p.parent()).map(std::path::Path::to_owned);
        self.work(
            w,
            cx,
            move || {
                if !choose {
                    return Ok(dir);
                }
                let mut dialog = rfd::FileDialog::new();
                if let Some(p) = dir {
                    dialog = dialog.set_directory(p)
                }
                Ok(dialog.pick_folder())
            },
            |pad, dir, w, cx| {
                if pad.dialog == "FINDINFILES"
                    && let Some(path) = dir
                {
                    pad.fields[2]
                        .update(cx, |f, cx| f.set_value(crate::foundation::platform::display(&path), w, cx));
                }
            },
        )
    }

    pub fn find_action(&mut self, choice: &str, w: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        self.query.find = self.field(0, cx);
        self.query.replace = self.field(1, cx);
        self.query.directory = self.field(2, cx);
        self.query.filter = self.field(3, cx);
        self.message.clear();
        cx.notify();
        match choice {
            "FIND" | "FINDINFILES" | "REPLACE" | "MARK" => {
                self.dialog = choice.into();
                return Ok(());
            }
            "clear" => {
                self.mark(0, vec![], cx);
                if self.query.bookmark {
                    self.set_bookmarks(Default::default(), &self.input().read(cx).value(), cx)
                }
                return Ok(());
            }
            "copy_marks" => {
                let text = self.input().read(cx).value();
                let marked = self.doc().marks[0]
                    .get_ranges(cx)
                    .into_iter()
                    .filter_map(|range| text.get(range))
                    .collect::<Vec<_>>();
                if !marked.is_empty() {
                    self.copy(marked.join("\n"), cx)
                }
                return Ok(());
            }
            "directory" | "parent" => {
                self.find_directory(choice == "directory", w, cx);
                return Ok(());
            }
            "swap" => {
                let a = self.query.find.clone();
                self.fields[0].update(cx, |f, cx| f.set_value(self.query.replace.clone(), w, cx));
                self.fields[1].update(cx, |f, cx| f.set_value(a, w, cx));
                return Ok(());
            }
            "replace_open" => return self.replace_open_files(w, cx),
            _ => {}
        }
        let re = self.query.compile()?;
        let input = self.input();
        let text = input.read(cx).value();
        let sel = input.read(cx).selected_range();
        let limited = self.query.in_selection && self.dialog != "FINDINFILES";
        let range = if limited {
            let r = self.query.scope.clone();
            ensure!(
                text.get(r.clone()).is_some() && !r.is_empty(),
                "Select text before searching in a selection."
            );
            r
        } else {
            0..text.len()
        };
        let source = &text[range.clone()];
        let backward = (choice == "prev") ^ self.query.backward;
        match choice {
            "next" | "prev" | "replace" => {
                let local = sel.start.saturating_sub(range.start).min(source.len())
                    ..sel.end.saturating_sub(range.start).min(source.len());
                if choice == "replace" && re.find_at(source, local.start).is_some_and(|m| m.range() == local) {
                    ensure!(!self.doc().readonly && !self.doc().monitoring, "Read-only document");
                    let value = self.query.replaced(&source[local.clone()])?;
                    let length = value.len();
                    self.replace(sel, value, false, w, cx);
                    if limited {
                        self.query.scope.end = range.end - local.len() + length
                    }
                    let new_text = self.input().read(cx).value();
                    let end = if limited { self.query.scope.end } else { new_text.len() };
                    let at = if backward { local.start } else { local.start + length };
                    if let Some(found) = self.query.next(&new_text[range.start..end], at..at, backward)? {
                        self.highlight(found.start + range.start..found.end + range.start, cx)
                    }
                } else if let Some(found) = self.query.next(source, local, backward)? {
                    self.highlight(found.start + range.start..found.end + range.start, cx)
                } else {
                    self.message = "No matches found".into()
                }
            }
            "replace_all" => {
                ensure!(!self.doc().readonly && !self.doc().monitoring, "Read-only document");
                let count = re.find_iter(source).count();
                if count > 0 {
                    let next = self.query.replaced(source)?;
                    if limited {
                        self.query.scope = range.start..range.start + next.len()
                    }
                    self.replace(range, next, limited, w, cx);
                }
                self.message = format!("{count} occurrences replaced.")
            }
            "count" => self.message = format!("{} matches", re.find_iter(source).count()),
            "mark" | "bookmark" => {
                let mut matches: Vec<_> =
                    re.find_iter(source).map(|m| m.start() + range.start..m.end() + range.start).collect();
                self.message = format!("{} matches", matches.len());
                if !self.query.purge {
                    matches.extend(self.doc().marks[0].get_ranges(cx));
                    matches.sort_by_key(|r| r.start);
                    matches.dedup()
                }
                if choice == "bookmark" || self.query.bookmark {
                    let mut rows: std::collections::BTreeSet<_> =
                        matches.iter().map(|m| lines::number(&text, m.start)).collect();
                    if !self.query.purge {
                        rows.extend(
                            self.doc().bookmarks.get_ranges(cx).into_iter().map(|r| lines::number(&text, r.start)),
                        )
                    }
                    self.set_bookmarks(rows, &text, cx)
                }
                self.mark(0, matches, cx)
            }
            "files" => {
                let query = self.query.clone();
                self.search_generation += 1;
                let serial = self.search_generation;
                self.cancel(w, cx);
                self.work(
                    w,
                    cx,
                    move || query.files(),
                    move |pad, hits, _, _| {
                        if serial == pad.search_generation {
                            pad.workspace.results = hits;
                            pad.workspace.results_visible = true;
                            pad.workspace.hit = 0
                        }
                    },
                )
            }
            _ => {
                let mut hits = vec![];
                for d in &self.docs {
                    if choice == "all" || d.id == self.doc().id {
                        let path = PathBuf::from(d.title());
                        if limited && choice != "all" {
                            search::collect(source, &re, &path, &mut hits);
                            let skip = lines::number(&text, range.start);
                            for hit in &mut hits {
                                hit.row += skip
                            }
                        } else {
                            search::collect(&d.input.read(cx).value(), &re, &path, &mut hits)
                        }
                    }
                }
                self.workspace.results = hits;
                self.workspace.results_visible = true;
                self.workspace.hit = 0;
                self.cancel(w, cx)
            }
        }
        Ok(())
    }
}
