use crate::state::Pad;
use gpui_kit::{Context, Window};
use std::{path::PathBuf, sync::mpsc::Receiver, time::Duration};

pub fn paths(urls: Vec<String>) -> Vec<PathBuf> {
    urls.into_iter().filter_map(|value| url::Url::parse(&value).ok()?.to_file_path().ok()).collect()
}

pub fn listen(files: Receiver<Vec<PathBuf>>, w: &mut Window, cx: &mut Context<Pad>) {
    let weak = cx.weak_entity();
    w.spawn(cx, async move |cx| {
        let mut pending = Vec::new();
        loop {
            cx.background_executor().timer(Duration::from_millis(200)).await;
            pending.extend(files.try_iter().flatten());
            if pending.is_empty() {
                continue;
            }
            let result = cx.update(|w, cx| {
                weak.update(cx, |pad, cx| {
                    if !pad.waiting && !pad.exiting && pad.dialog.is_empty() {
                        w.activate_window();
                        pad.open_paths(std::mem::take(&mut pending), w, cx);
                    }
                })
            });
            if !matches!(result, Ok(Ok(()))) {
                break;
            }
        }
    })
    .detach();
}
