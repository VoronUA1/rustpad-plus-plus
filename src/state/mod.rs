mod commands;
mod documents;
mod editing;
pub mod options;
mod preferences;
pub(crate) mod printing;
mod theme;
mod utilities;

use crate::editor::{
    encoding::Format,
    search::{Hit, Query},
};
use crate::foundation::{Appearance, Settings, catalog::Menu};
use crate::updates::ReleaseInfo;
use gpui_kit::{
    component::{
        Theme, ThemeMode,
        input::{EditorState, GutterDecorationCollection, InputState, TextDecorationCollection},
    },
    *,
};
use std::{collections::VecDeque, path::PathBuf, time::SystemTime};

pub struct Document {
    pub id: usize,
    pub input: Entity<EditorState>,
    pub path: Option<PathBuf>,
    pub name: String,
    pub saved: SharedString,
    pub format: Format,
    pub original: Format,
    pub dirty: bool,
    pub readonly: bool,
    pub pinned: bool,
    pub color: usize,
    pub language: String,
    pub modified: Option<SystemTime>,
    pub bookmarks: GutterDecorationCollection,
    pub marks: Vec<TextDecorationCollection>,
    pub anchor: Option<usize>,
    pub monitoring: bool,
    pub changes: Vec<usize>,
    pub saving: bool,
}
impl Document {
    pub fn changed(&self) -> bool {
        self.dirty || self.format != self.original
    }
    pub fn title(&self) -> String {
        self.path.as_ref().map_or_else(|| self.name.clone(), |p| crate::foundation::platform::display(p))
    }
}

#[derive(Default)]
pub struct Popup {
    pub root: Option<usize>,
    pub levels: Vec<(Vec<Menu>, f32, f32)>,
    pub selected: Vec<usize>,
}

#[derive(Default)]
pub struct Workspace {
    pub syntax: String,
    pub form: options::Form,
    pub panel: String,
    pub folder: Option<PathBuf>,
    pub entries: Vec<(PathBuf, bool)>,
    pub clipboard: Vec<String>,
    pub results: Vec<Hit>,
    pub hit: usize,
    pub results_visible: bool,
    pub second: Option<usize>,
    pub mirror: Option<(usize, Entity<EditorState>)>,
    pub right_active: bool,
    pub overload: usize,
    pub last_scroll: Point<Pixels>,
    pub before_settings: Option<Settings>,
    pub distraction: bool,
    pub compact: bool,
    pub hide_tabs: bool,
    pub symbols: bool,
    pub sync_v: bool,
    pub sync_h: bool,
    pub recent_tabs: Vec<usize>,
    pub switching: Vec<usize>,
    pub switch_index: usize,
    pub right_down: bool,
    pub wheel_switch: bool,
    pub overtype: bool,
    pub rectangle: Option<crate::editor::rectangle::Rectangle>,
    pub tab_scroll: ScrollHandle,
}

pub struct Pad {
    _keys: Subscription,
    pub docs: Vec<Document>,
    pub active: usize,
    pub settings: Settings,
    pub dark: bool,
    pub menu: Popup,
    pub dialog: String,
    pub message: String,
    pub fields: Vec<Entity<InputState>>,
    pub query: Query,
    pub workspace: Workspace,
    pub recording: bool,
    pub recorded: Vec<String>,
    pub release: Option<ReleaseInfo>,
    pub wheel_pixels: [f32; 3],
    pub pinch: [f32; 2],
    pub closed: Vec<PathBuf>,
    pub save_queue: VecDeque<usize>,
    pub closing: VecDeque<usize>,
    pub exiting: bool,
    pub serial: usize,
    pub untitled: usize,
    pub title: String,
    pub search_generation: usize,
    pub pending_close: Vec<usize>,
    pub waiting: bool,
    pub recovery: documents::Recovery,
}

impl Pad {
    pub fn new(settings: Settings, paths: Vec<PathBuf>, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let fields: Vec<_> = (0..10).map(|_| cx.new(|cx| InputState::new(w, cx))).collect();
        for (index, field) in fields.iter().take(crate::editor::printing::PARTS.len()).enumerate() {
            let focus = field.read(cx).focus_handle(cx);
            cx.on_focus(&focus, w, move |pad, _, cx| {
                if pad.dialog == "settings" && pad.workspace.form.page == 14 {
                    pad.workspace.form.print_part = Some(index);
                    cx.notify()
                }
            })
            .detach();
            cx.subscribe(field, move |pad, _, event: &gpui_kit::component::input::InputEvent, cx| {
                if pad.dialog == "settings"
                    && pad.workspace.form.page == 14
                    && matches!(event, gpui_kit::component::input::InputEvent::Change)
                {
                    pad.workspace.form.print_part = Some(index);
                    cx.notify()
                }
            })
            .detach();
        }
        cx.subscribe(&fields[0], |pad: &mut Self, field, event: &gpui_kit::component::input::InputEvent, cx| {
            if pad.dialog == "settings"
                && pad.workspace.form.page == 18
                && matches!(event, gpui_kit::component::input::InputEvent::Change)
            {
                cx.notify();
            }
            if pad.dialog == "FINDINCREMENT" && matches!(event, gpui_kit::component::input::InputEvent::Change) {
                pad.query.find = field.read(cx).value().to_string();
                let input = pad.input();
                if let Ok(re) = pad.query.compile()
                    && let Some(m) = re.find(&input.read(cx).value())
                {
                    pad.highlight(m.range(), cx)
                }
            }
        })
        .detach();
        let primary = w.window_handle();
        let entity = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |event, w, cx| {
            if w.window_handle() == primary {
                let _ = entity.update(cx, |pad, cx| pad.key(event, w, cx));
            }
        });
        let mut pad = Self {
            _keys: keys,
            docs: vec![],
            active: 0,
            settings,
            dark: false,
            menu: Popup::default(),
            dialog: String::new(),
            message: String::new(),
            fields,
            query: Query { wrap: true, recursive: true, filter: "*".into(), ..Default::default() },
            workspace: Workspace::default(),
            recording: false,
            recorded: vec![],
            release: None,
            wheel_pixels: [0.; 3],
            pinch: [0.; 2],
            closed: vec![],
            save_queue: VecDeque::new(),
            closing: VecDeque::new(),
            exiting: false,
            serial: 0,
            untitled: 0,
            title: String::new(),
            search_generation: 0,
            pending_close: vec![],
            waiting: false,
            recovery: documents::Recovery::default(),
        };
        pad.theme(w, cx);
        pad.blank(w, cx);
        let weak = cx.weak_entity();
        w.on_window_should_close(cx, move |w, cx| {
            let _ = weak.update(cx, |pad, cx| pad.dispatch("FILE_EXIT", w, cx));
            false
        });
        cx.observe_window_appearance(w, |pad, w, cx| {
            if pad.settings.theme == Appearance::System {
                pad.theme(w, cx)
            }
        })
        .detach();
        if !paths.is_empty() {
            pad.open_paths(paths, w, cx)
        }
        if pad.settings.updates {
            pad.updates(false, w, cx)
        }
        pad.watch(w, cx);
        pad
    }

    pub fn doc(&self) -> &Document {
        &self.docs[self.active]
    }
    pub fn current(&mut self) -> &mut Document {
        &mut self.docs[self.active]
    }
    pub fn input(&self) -> Entity<EditorState> {
        self.doc().input.clone()
    }
    pub fn focus(&self, w: &mut Window, cx: &mut Context<Self>) {
        self.input().update(cx, |input, cx| input.focus(w, cx));
        cx.notify()
    }
    pub fn alert(&mut self, message: impl ToString, cx: &mut Context<Self>) {
        self.message = message.to_string();
        self.dialog = "message".into();
        cx.notify()
    }
    pub fn work<T: Send + 'static>(
        &self,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let weak = cx.weak_entity();
        let task = cx.background_executor().spawn(async move { job() });
        w.spawn(cx, async move |cx| {
            let result = task.await;
            let _ = cx.update(|w, cx| {
                weak.update(cx, |pad, cx| {
                    match result {
                        Ok(value) => done(pad, value, w, cx),
                        Err(error) => pad.alert(format!("{error:#}"), cx),
                    }
                    cx.notify()
                })
            });
        })
        .detach()
    }
}
