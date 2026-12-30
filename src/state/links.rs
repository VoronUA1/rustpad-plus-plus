use super::*;
use crate::editor::links;
use gpui_kit::component::input::{RangeDecoration, RangeDecorationCollection, TextDecoration};
use std::ops::Range;

#[derive(Clone)]
pub struct Decorations {
    pub matching: TextDecorationCollection,
    pub syntax: TextDecorationCollection,
    pub links: TextDecorationCollection,
    pub frames: RangeDecorationCollection,
}

impl Decorations {
    pub fn new(input: &mut EditorState, cx: &mut Context<EditorState>) -> Self {
        Self {
            matching: input.create_decorations_collection(vec![], cx),
            syntax: input.create_decorations_collection(vec![], cx),
            links: input.create_decorations_collection(vec![], cx),
            frames: input.create_range_decorations_collection(vec![], cx),
        }
    }

    fn clear(&self, cx: &mut App) {
        self.links.clear(cx);
        self.frames.clear(cx);
    }

    fn show(&self, ranges: Vec<Range<usize>>, request: &Request, cx: &mut App) {
        let color = if request.dark { rgb(0x75bfff) } else { rgb(0x005cc5) };
        let style = HighlightStyle {
            color: Some(color.into()),
            underline: request.underline.then_some(UnderlineStyle {
                thickness: px(1.),
                color: Some(color.into()),
                wavy: false,
            }),
            ..Default::default()
        };
        if request.frame {
            self.frames.set(
                ranges.iter().cloned().map(|r| RangeDecoration::new(r).with_color(color.into())).collect(),
                cx,
            );
        }
        self.links.set(ranges.into_iter().map(|r| TextDecoration::new(r, style)).collect(), cx);
    }
}

#[derive(PartialEq)]
struct Request {
    editor: EntityId,
    revision: u64,
    region: Range<usize>,
    schemes: String,
    underline: bool,
    frame: bool,
    dark: bool,
}

#[derive(Default)]
pub struct Preview {
    last: Option<Request>,
    marks: Option<Decorations>,
    generation: u64,
}

impl Pad {
    fn link_request(&self, right: bool, cx: &App) -> Option<Request> {
        if self.docs.is_empty() || !self.settings.enabled("CHECK_CLICKABLELINK_ENABLE") {
            return None;
        }
        let editor = self.visible_doc(right)?.editor_in(right);
        let input = editor.read(cx);
        if self.settings.large(input.text().len())
            && !self.settings.enabled("CHECK_PERFORMANCE_ALLOWCLICKABLELINK")
        {
            return None;
        }
        let region = smart::visible(input);
        if region.is_empty() {
            return None;
        }
        Some(Request {
            editor: editor.entity_id(),
            revision: self.smart.revision,
            region,
            schemes: self.control_value("URISCHEMES_EDIT"),
            underline: !self.settings.enabled("CHECK_CLICKABLELINK_NOUNDERLINE"),
            frame: self.settings.enabled("CHECK_CLICKABLELINK_FULLBOXMODE"),
            dark: self.dark,
        })
    }

    pub(super) fn update_links(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        for right in [false, true] {
            let next = self.link_request(right, cx);
            let slot = usize::from(right);
            let preview = &mut self.workspace.links[slot];
            if preview.last == next {
                continue;
            }
            preview.generation += 1;
            let generation = preview.generation;
            if let Some(marks) = preview.marks.take() {
                marks.clear(cx);
            }
            preview.last = next;
            let Some(request) = preview.last.as_ref() else { continue };
            let region = request.region.clone();
            let schemes = request.schemes.clone();
            let Some(doc) = self.visible_doc(right) else { continue };
            let text = doc.editor_in(right).read(cx).text().clone();
            let marks = if doc.right == right {
                doc.decorations.clone()
            } else if let Some(mirror) = &doc.mirror {
                mirror.decorations.clone()
            } else {
                continue;
            };
            self.workspace.links[slot].marks = Some(marks.clone());
            self.work(
                w,
                cx,
                move || {
                    let base = region.start;
                    let value = text.slice(region).to_string();
                    Ok(links::ranges(&value, &schemes).into_iter().map(|r| base + r.start..base + r.end).collect())
                },
                move |pad, ranges, _, cx| {
                    let preview = &pad.workspace.links[slot];
                    if generation == preview.generation
                        && preview.last == pad.link_request(right, cx)
                        && let Some(request) = &preview.last
                    {
                        marks.show(ranges, request, cx);
                    }
                },
            );
        }
    }

    pub fn follow_link(
        &mut self,
        right: bool,
        position: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.waiting
            || !self.dialog.is_empty()
            || !self.menu.levels.is_empty()
            || !self.workspace.switching.is_empty()
        {
            return false;
        }
        let preview = &self.workspace.links[usize::from(right)];
        let Some(marks) = &preview.marks else { return false };
        if preview.last != self.link_request(right, cx) {
            return false;
        }
        let Some(doc) = self.visible_doc(right) else { return false };
        let editor = doc.editor_in(right).clone();
        let input = editor.read(cx);
        let Some(range) = marks
            .links
            .get_ranges(cx)
            .into_iter()
            .find(|r| input.range_to_bounds(r).is_some_and(|bounds| bounds.contains(&position)))
        else {
            return false;
        };
        let value = input.text().slice(range.clone()).to_string();
        let Ok(url) = url::Url::parse(&value) else { return false };
        self.switch_view(right, w, cx);
        self.highlight(range.start..range.start, cx);
        self.focus(w, cx);
        match url.scheme() {
            "http" | "https" | "mailto" => cx.open_url(url.as_str()),
            "javascript" | "data" | "vbscript" | "shell" => return false,
            _ => {
                self.dialog = "open_link".into();
                self.workspace.link_target = Some(url.to_string());
                self.message = url.to_string();
                cx.notify();
            }
        }
        true
    }
}
