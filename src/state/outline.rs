use super::*;
use crate::editor::{
    outline::{self, Symbol},
    search::Cancellation,
};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

#[derive(Default)]
struct View {
    filter: SharedString,
    sorted: bool,
    folded: HashSet<usize>,
    selected: usize,
}

pub struct Item {
    pub name: String,
    pub depth: usize,
    pub target: Range<usize>,
    pub branch: bool,
    pub open: bool,
}

pub struct Outline {
    pub field: Entity<InputState>,
    pub tree: FocusHandle,
    pub rows: Vec<Item>,
    pub scroll: UniformListScrollHandle,
    views: HashMap<usize, View>,
    current: usize,
    request: Option<(usize, u64, String)>,
    pending: bool,
    stop: Cancellation,
    symbols: Vec<Symbol>,
    name: String,
}

impl Outline {
    pub fn new(w: &mut Window, cx: &mut Context<Pad>) -> Self {
        let field = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe(&field, |pad, _, event: &gpui_kit::component::input::InputEvent, cx| {
            if matches!(event, gpui_kit::component::input::InputEvent::Change) {
                pad.outline.filter(cx);
                cx.notify();
            }
        })
        .detach();
        Self {
            field,
            tree: cx.focus_handle(),
            rows: vec![],
            scroll: Default::default(),
            views: HashMap::new(),
            current: 0,
            request: None,
            pending: false,
            stop: Default::default(),
            symbols: vec![],
            name: String::new(),
        }
    }

    fn filter(&mut self, cx: &App) {
        let text = self.field.read(cx).value();
        let view = self.views.entry(self.current).or_default();
        if text != view.filter {
            view.filter = text;
            view.selected = 0;
            self.rebuild();
        }
    }

    pub fn sorted(&self) -> bool {
        self.views.get(&self.current).is_some_and(|v| v.sorted)
    }
    pub fn selected(&self) -> usize {
        self.views.get(&self.current).map_or(0, |v| v.selected)
    }

    pub fn select(&mut self, index: usize) {
        let index = index.min(self.rows.len().saturating_sub(1));
        self.views.entry(self.current).or_default().selected = index;
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
    }

    fn rebuild(&mut self) {
        let view = self.views.entry(self.current).or_default();
        let term = view.filter.to_lowercase();
        let filtered = !term.is_empty();
        let open = filtered || !view.folded.contains(&usize::MAX);
        self.rows =
            vec![Item { name: self.name.clone(), depth: 0, target: usize::MAX..usize::MAX, branch: true, open }];
        if open {
            let sort = |items: &mut Vec<&Symbol>| {
                if view.sorted {
                    items.sort_by_cached_key(|s| s.name.to_lowercase())
                }
            };
            let mut symbols = self.symbols.iter().collect();
            sort(&mut symbols);
            for s in symbols {
                let matched = !filtered || s.name.to_lowercase().contains(&term);
                let mut children: Vec<_> =
                    s.children.iter().filter(|c| matched || c.name.to_lowercase().contains(&term)).collect();
                if !matched && children.is_empty() {
                    continue;
                }
                let open = filtered || !view.folded.contains(&s.range.start);
                self.rows.push(Item {
                    name: s.name.clone(),
                    depth: 1,
                    target: s.range.clone(),
                    branch: !children.is_empty(),
                    open,
                });
                if open {
                    sort(&mut children);
                    self.rows.extend(children.into_iter().map(|c| Item {
                        name: c.name.clone(),
                        depth: 2,
                        target: c.range.clone(),
                        branch: false,
                        open: false,
                    }));
                }
            }
        }
        self.select(self.selected());
    }
}

impl Pad {
    fn outline_request(&self) -> (usize, u64, String) {
        (self.doc().id, self.smart.revision, self.doc().language.clone())
    }

    pub fn update_outline(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.dock.active != "VIEW_FUNC_LIST" {
            if self.outline.request.take().is_some() {
                self.outline.stop.cancel();
                self.outline.symbols.clear();
                self.outline.rows.clear();
            }
            return;
        }
        let request = self.outline_request();
        let name = self.doc().name.clone();
        if self.outline.request.as_ref() == Some(&request) {
            if name != self.outline.name {
                self.outline.name = name;
                self.outline.rebuild();
            }
            return;
        }
        let text = self.input().read(cx).value();
        let outline = &mut self.outline;
        if outline.current != request.0 {
            outline.views.retain(|id, _| self.docs.iter().any(|d| d.id == *id));
            outline.current = request.0;
            let view = outline.views.entry(request.0).or_insert_with(|| View {
                sorted: self.settings.enabled("OUTLINE_DEFAULT"),
                ..Default::default()
            });
            outline.field.update(cx, |field, cx| field.set_value(view.filter.clone(), w, cx));
            outline.symbols.clear();
            outline.rows.clear();
        }
        outline.name = name;
        outline.stop.cancel();
        outline.stop = Cancellation::default();
        let stop = outline.stop.clone();
        let guard = stop.clone();
        outline.pending = true;
        outline.request = Some(request.clone());
        let language = request.2.clone();
        let folder = self.workspace.languages.function_lists.clone();
        self.work(
            w,
            cx,
            move || Ok(outline::parse_in(folder.as_deref(), &text, &language, &stop)),
            move |pad, symbols, _, cx| {
                if !guard.cancelled()
                    && pad.workspace.dock.active == "VIEW_FUNC_LIST"
                    && request == pad.outline_request()
                {
                    pad.outline.pending = false;
                    match symbols {
                        Ok(items) => pad.outline.symbols = items,
                        Err(error) => {
                            pad.outline.symbols.clear();
                            pad.alert(error, cx)
                        }
                    }
                    pad.outline.rebuild();
                }
            },
        );
    }

    pub fn outline_command(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.dock.active != "VIEW_FUNC_LIST" {
            return;
        }
        let current = self.outline.current;
        match id {
            "OUTLINE_DEFAULT" => {
                let value = !self.settings.enabled(id);
                self.settings.options.insert(id.into(), value);
            }
            "OUTLINE_SORT" => {
                let view = self.outline.views.entry(current).or_default();
                view.sorted = !view.sorted;
                self.outline.rebuild();
            }
            "OUTLINE_RELOAD" => {
                self.outline.request = None;
                self.update_outline(w, cx);
            }
            "OUTLINE_OPEN" => {
                if self.outline.pending || self.outline.request.as_ref() != Some(&self.outline_request()) {
                    return;
                }
                let Some(row) = self.outline.rows.get(self.outline.selected()) else { return };
                if row.branch {
                    let folded = &mut self.outline.views.entry(current).or_default().folded;
                    if !folded.remove(&row.target.start) {
                        folded.insert(row.target.start);
                    }
                    self.outline.rebuild();
                } else {
                    self.highlight(row.target.clone(), cx);
                    self.focus(w, cx);
                }
            }
            _ => (),
        }
    }

    pub fn outline_key(&mut self, k: &Keystroke, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.workspace.dock.active != "VIEW_FUNC_LIST" {
            return false;
        }
        let field = self.outline.field.clone();
        let typing = field.read(cx).focus_handle(cx).is_focused(w);
        if !typing && !self.outline.tree.is_focused(w) {
            return false;
        }
        let i = self.outline.selected().min(self.outline.rows.len().saturating_sub(1));
        let row = self.outline.rows.get(i);
        match k.key.as_str() {
            "escape" => {
                field.update(cx, |f, cx| f.set_value("", w, cx));
                self.outline.filter(cx);
                if !typing {
                    self.focus(w, cx)
                }
            }
            "tab" if typing => self.outline.tree.focus(w, cx),
            "tab" => field.update(cx, |f, cx| f.focus(w, cx)),
            _ if typing => return true,
            "enter" => self.dispatch("OUTLINE_OPEN", w, cx),
            "left" if row.is_some_and(|r| r.branch && r.open) => self.dispatch("OUTLINE_OPEN", w, cx),
            "right" if row.is_some_and(|r| r.branch && !r.open) => self.dispatch("OUTLINE_OPEN", w, cx),
            "left" => {
                let parent =
                    self.outline.rows[..i].iter().rposition(|r| r.depth < self.outline.rows[i].depth).unwrap_or(0);
                self.outline.select(parent);
            }
            "right" if row.is_some_and(|r| r.branch && r.open) => self.outline.select(i + 1),
            "up" => self.outline.select(i.saturating_sub(1)),
            "down" => self.outline.select(i + 1),
            "home" => self.outline.select(0),
            "end" => self.outline.select(usize::MAX),
            _ => return false,
        }
        cx.notify();
        w.prevent_default();
        cx.stop_propagation();
        true
    }
}
