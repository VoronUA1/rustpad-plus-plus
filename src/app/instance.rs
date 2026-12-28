use super::arguments::OpenOptions;
use crate::{foundation::platform, state::Pad};
use anyhow::{Result, ensure};
use gpui_kit::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Serialize, Deserialize)]
pub struct Request {
    pub paths: Vec<PathBuf>,
    pub options: OpenOptions,
}

pub struct Inbox(tempfile::TempDir);

impl Inbox {
    pub fn create(profile: &Path) -> Result<Self> {
        let root = profile.join("backup");
        let dir = tempfile::Builder::new().prefix("instance-").tempdir_in(&root)?;
        let Some(name) = dir.path().file_name().and_then(|s| s.to_str()) else {
            anyhow::bail!("Invalid window address")
        };
        platform::write(&root.join("active-window"), name.as_bytes())?;
        Ok(Self(dir))
    }

    pub fn send(profile: &Path, paths: &[PathBuf], options: &OpenOptions) -> Result<bool> {
        let root = profile.join("backup");
        let name = fs::read_to_string(root.join("active-window"))?;
        ensure!(
            name.strip_prefix("instance-")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric())),
            "Invalid window address"
        );
        let dir = root.join(name);
        ensure!(!dir.is_symlink(), "Invalid window folder");
        let message = Request {
            paths: paths.iter().map(std::path::absolute).collect::<std::io::Result<_>>()?,
            options: options.clone(),
        };
        let mut tmp = tempfile::Builder::new().prefix("open-").tempfile_in(&dir)?;
        serde_json::to_writer(tmp.as_file_mut(), &message)?;
        let target = tmp.path().with_extension("json");
        drop(tmp.persist_noclobber(&target)?);
        for _ in 0..40 {
            if !target.try_exists()? {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let acknowledged = target.with_extension("received");
        match fs::remove_file(target) {
            Ok(()) => Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(fs::remove_file(acknowledged).is_ok()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn receive(&self) -> Result<Vec<Request>> {
        let mut requests = vec![];
        for entry in fs::read_dir(self.0.path())?.flatten() {
            let path = entry.path();
            if !entry.file_type()?.is_file() || path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(message) = serde_json::from_slice::<Request>(&bytes) else { continue };
            if fs::rename(&path, path.with_extension("received")).is_ok() {
                requests.push(message)
            }
        }
        Ok(requests)
    }

    pub fn listen(mut self, w: &mut Window, cx: &mut Context<Pad>) {
        let weak = cx.weak_entity();
        w.spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(400)).await;
                let ready = cx.update(|_, cx| {
                    weak.update(cx, |pad, _| !pad.waiting && pad.dialog.is_empty() && !pad.exiting)
                });
                let Ok(ready) = ready.and_then(std::convert::identity) else { break };
                if !ready {
                    continue;
                }
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let requests = self.receive();
                        (self, requests)
                    })
                    .await;
                self = result.0;
                let Ok(requests) = result.1 else { break };
                if requests.is_empty() {
                    continue;
                }
                let _ = cx.update(|w, cx| {
                    weak.update(cx, |pad, cx| {
                        w.activate_window();
                        cx.activate(true);
                        for request in requests {
                            if !request.paths.is_empty() {
                                pad.open_arguments(request.paths, request.options, w, cx)
                            }
                        }
                    })
                });
            }
        })
        .detach();
    }
}
