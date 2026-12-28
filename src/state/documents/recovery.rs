use super::*;
use crate::foundation::session::{Recovered, Session, Store, Tab};
use std::sync::Arc;

#[derive(Default)]
pub struct Recovery {
    pub store: Option<Arc<Store>>,
    pub linked: Option<crate::foundation::session_file::SessionFile>,
    pub missing: Vec<Tab>,
    pub serial: u64,
    pub elapsed: u32,
    pub changed: bool,
    pub writing: bool,
}

impl Pad {
    pub fn snapshot(&self, cx: &App) -> Session {
        let mut tabs: Vec<_> = self
            .docs
            .iter()
            .map(|doc| {
                let input = doc.input.read(cx);
                Tab {
                    name: doc.name.clone(),
                    path: doc.path.clone(),
                    draft: doc.changed().then(|| input.value().to_string()),
                    language: doc.language.clone(),
                    modified: doc.modified,
                    encoding: doc.format.encoding.clone(),
                    ending: doc.format.eol.into(),
                    selection: input.selected_range(),
                    scroll: input.scroll_y_f64(),
                    bookmarked: doc.bookmarks.get_ranges(cx).into_iter().map(|r| r.start).collect(),
                    pinned: doc.pinned,
                    readonly: doc.readonly,
                    color: doc.color,
                }
            })
            .collect();
        if !self.recovery.missing.is_empty() {
            tabs.extend(
                self.recovery.missing.iter().filter(|tab| !self.docs.iter().any(|d| d.path == tab.path)).cloned(),
            );
        }
        Session { active: self.active, tabs }
    }
    pub fn restore_tabs(&mut self, tabs: Vec<Recovered>, selected: usize, w: &mut Window, cx: &mut Context<Self>) {
        if tabs.is_empty() {
            return;
        }
        self.docs.clear();
        self.untitled = 0;
        for item in tabs {
            let tab = item.tab;
            let name = tab.name;
            if let Some(n) = name.strip_prefix("new ").and_then(|n| n.parse::<usize>().ok()) {
                self.untitled = self.untitled.max(n)
            }
            let length = item.content.len();
            let start = item.content.floor_char_boundary(tab.selection.start.min(length));
            let end = item.content.floor_char_boundary(tab.selection.end.clamp(start, length));
            self.add(tab.path, item.content, item.format, tab.modified, w, cx);
            let large = self.settings.large(length);
            let d = self.current();
            d.name = name;
            d.language = tab.language;
            d.original = item.original;
            d.saved = item.saved.into();
            d.dirty = item.changed;
            d.color = tab.color;
            d.pinned = tab.pinned;
            d.readonly = tab.readonly;
            d.input.update(cx, |input, cx| {
                if !large {
                    input.set_highlighter(catalog::syntax(&d.language), cx);
                }
                input.set_selected_range(start..end, cx);
                input.set_scroll_y_f64(tab.scroll, cx)
            });
            let text = d.input.read(cx).value();
            let rows = tab
                .bookmarked
                .into_iter()
                .filter(|&p| text.is_char_boundary(p))
                .map(|p| crate::editor::lines::number(&text, p))
                .collect();
            self.set_bookmarks(rows, &text, cx)
        }
        self.select(selected.min(self.docs.len() - 1), w, cx);
        self.recovery.changed = false;
    }

    pub fn snapshots_enabled(&self) -> bool {
        self.settings.restore && self.settings.snapshot && self.recovery.store.is_some()
    }

    pub fn checkpoint(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.waiting || self.recovery.writing || !self.snapshots_enabled() || !self.recovery.changed {
            return;
        }
        let Some(store) = self.recovery.store.clone() else { return };
        let snapshot = self.snapshot(cx);
        self.recovery.serial += 1;
        let serial = self.recovery.serial;
        self.recovery.changed = false;
        self.recovery.writing = true;
        self.work(
            w,
            cx,
            move || Ok(store.write(serial, Some(snapshot))),
            |pad, result, w, cx| {
                pad.recovery.writing = false;
                if let Err(err) = result {
                    pad.recovery.changed = true;
                    if pad.dialog.is_empty() && !pad.waiting {
                        pad.alert(format!("Could not back up the session. {err:#}"), cx)
                    }
                } else if pad.recovery.changed {
                    pad.checkpoint(w, cx)
                }
            },
        )
    }

    pub fn finish_exit(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let store = self.recovery.store.clone();
        let linked = self.recovery.linked.take().filter(|_| self.settings.enabled("SESSIONININST_RADIO"));
        if store.is_none() && linked.is_none() {
            cx.quit();
            return;
        }
        let paths: Vec<_> = self.docs.iter().filter_map(|doc| doc.path.clone()).collect();
        let active = paths.iter().position(|p| Some(p) == self.doc().path.as_ref()).unwrap_or_default();
        let snapshot = self.snapshots_enabled().then(|| self.snapshot(cx));
        self.waiting = true;
        self.settings.session = if self.settings.restore { paths.clone() } else { vec![] };
        self.remember_panel();
        let settings = self.settings.clone();
        self.recovery.serial += 1;
        let serial = self.recovery.serial;
        self.work(
            w,
            cx,
            move || {
                let save = || -> anyhow::Result<()> {
                    if let Some(store) = store {
                        store.write(serial, snapshot)?;
                        store.save_settings(serial, &settings)?;
                    }
                    if let Some(file) = linked {
                        file.update(&paths, active)?
                    }
                    Ok(())
                };
                Ok(save())
            },
            |pad, result, _, cx| {
                pad.waiting = false;
                match result {
                    Ok(()) => cx.quit(),
                    Err(e) => {
                        pad.exiting = false;
                        pad.pending_close.clear();
                        pad.alert(
                            format!("The session could not be saved. Your documents are still open.\n{e:#}"),
                            cx,
                        )
                    }
                }
            },
        )
    }
}
