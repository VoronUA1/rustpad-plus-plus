use super::*;
use crate::foundation::associations::{self, GROUPS, extension};

#[derive(Default)]
pub struct Associations {
    pub provider: Option<associations::Provider>,
    pub group: Option<usize>,
    available: String,
    selected: String,
    registered: Vec<String>,
    busy: bool,
    pub error: String,
}

impl Associations {
    pub fn custom(&self) -> bool {
        self.group == Some(GROUPS.len() - 1)
    }
    pub fn choices(&self, id: &str) -> Vec<String> {
        match id {
            "REGEXT_LANG_LIST" => GROUPS.iter().map(|(name, _)| (*name).into()).collect(),
            "REGEXT_LANGEXT_LIST" => {
                self.group.and_then(|index| GROUPS.get(index)).map_or_else(Vec::new, |(_, list)| {
                    list.split_whitespace()
                        .filter(|ext| !self.registered.iter().any(|item| item == ext))
                        .map(str::to_owned)
                        .collect()
                })
            }
            "REGEXT_REGISTEREDEXTS_LIST" => self.registered.clone(),
            _ => Vec::new(),
        }
    }
    pub fn value(&self, id: &str) -> String {
        match id {
            "REGEXT_LANG_LIST" => self.group.and_then(|index| GROUPS.get(index)).map_or("", |item| item.0).into(),
            "REGEXT_LANGEXT_LIST" => self.available.clone(),
            "REGEXT_REGISTEREDEXTS_LIST" => self.selected.clone(),
            _ => String::new(),
        }
    }

    fn action(&self, add: bool, typed: &str) -> Option<(String, bool)> {
        if self.busy {
            return None;
        }
        let input = if !add {
            &self.selected
        } else if self.custom() {
            typed
        } else {
            &self.available
        };
        let ext = extension(input)?;
        (self.registered.contains(&ext) != add).then_some((ext, add))
    }
}

impl Pad {
    pub(super) fn select_association(&mut self, id: &str, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let form = &mut self.workspace.form;
        let state = &mut form.associations;
        let Some(value) = state.choices(id).get(index).cloned() else { return };
        state.error.clear();
        match id {
            "REGEXT_LANG_LIST" => {
                state.group = Some(index);
                state.available.clear();
                if let Some(scroll) = form.lists.get("REGEXT_LANGEXT_LIST") {
                    scroll.scroll_to_top_of_item(0)
                }
                if state.custom() {
                    self.fields[0].update(cx, |f, cx| f.focus(w, cx))
                }
            }
            "REGEXT_LANGEXT_LIST" => state.available = value,
            "REGEXT_REGISTEREDEXTS_LIST" => state.selected = value,
            _ => return,
        }
        cx.notify()
    }

    pub fn association_active(&self, id: &str, cx: &App) -> bool {
        let add = id == "ADDFROMLANGEXT_BUTTON";
        (add || id == "REMOVEEXT_BUTTON")
            && self.workspace.form.associations.action(add, &self.field(0, cx)).is_some()
    }

    pub fn change_association(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(action) =
            self.workspace.form.associations.action(id == "ADDFROMLANGEXT_BUTTON", &self.field(0, cx))
        else {
            return;
        };
        self.load_associations(Some(action), w, cx)
    }

    pub(super) fn load_associations(
        &mut self,
        action: Option<(String, bool)>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.workspace.form.associations;
        if state.busy {
            return;
        }
        let provider = state.provider.unwrap_or(associations::refresh);
        state.busy = true;
        state.error.clear();
        let request = std::sync::Arc::new(());
        self.workspace.form.association_request = Some(request.clone());
        let operation = action.clone();
        self.work(
            w,
            cx,
            move || Ok(provider(operation)),
            move |pad, result, w, cx| {
                let form = &mut pad.workspace.form;
                if !form.association_request.as_ref().is_some_and(|old| std::sync::Arc::ptr_eq(old, &request)) {
                    return;
                }
                let state = &mut form.associations;
                state.busy = false;
                match result {
                    Ok(items) => {
                        state.registered = items;
                        if let Some((ext, add)) = action {
                            if add && state.available == ext {
                                state.available.clear()
                            }
                            if !add && state.selected == ext {
                                state.selected.clear()
                            }
                            if add
                                && state.custom()
                                && pad.dialog == "settings"
                                && form.page == 10
                                && extension(&pad.fields[0].read(cx).value()).as_deref() == Some(ext.as_str())
                            {
                                pad.fields[0].update(cx, |f, cx| f.set_value("", w, cx));
                            }
                        }
                    }
                    Err(e) => state.error = format!("{e:#}"),
                }
            },
        );
        cx.notify()
    }
}
