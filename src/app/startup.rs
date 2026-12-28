use crate::foundation::{
    Settings, platform,
    session::{Recovered, Store, Tab},
};
use std::{path::PathBuf, sync::Arc};
#[derive(Default)]
pub struct Startup {
    pub store: Option<Arc<Store>>,
    pub tabs: Vec<Recovered>,
    pub missing: Vec<Tab>,
    pub active: usize,
    pub paths: Vec<PathBuf>,
}
impl Startup {
    pub fn load(paths: Vec<PathBuf>, settings: &Settings) -> anyhow::Result<Self> {
        Self::from_directory(&platform::config(), paths, settings)
    }
    pub fn from_directory(
        dir: &std::path::Path,
        mut paths: Vec<PathBuf>,
        settings: &Settings,
    ) -> anyhow::Result<Self> {
        let store = Store::open(dir)?;
        let mut tabs = vec![];
        let mut active = 0;
        let mut missing = vec![];
        if let Some(store) = &store
            && settings.restore
        {
            if settings.snapshot
                && let Some(session) = store.read()?
            {
                for (idx, tab) in session.tabs.into_iter().enumerate() {
                    if idx == session.active {
                        active = tabs.len()
                    }
                    if tab.draft.is_some() {
                        if let Some(item) = tab.recover()? {
                            tabs.push(item)
                        }
                    } else {
                        match tab.clone().recover() {
                            Ok(Some(item)) => tabs.push(item),
                            Ok(None) | Err(_) if settings.enabled("CHECK_KEEPABSENTFILESINSESSION") => {
                                missing.push(tab)
                            }
                            Err(_) => missing.push(tab),
                            Ok(None) => {}
                        }
                    }
                }
            } else if paths.is_empty() {
                paths.extend(settings.session.iter().filter(|p| p.is_file()).cloned())
            }
        }
        Ok(Self { store, tabs, active, paths, missing })
    }
}
