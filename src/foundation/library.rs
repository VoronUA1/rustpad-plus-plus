use serde::de::DeserializeOwned;
use std::sync::OnceLock;

pub struct Entry<T> {
    name: &'static str,
    source: &'static str,
    data: OnceLock<Option<T>>,
}

impl<T> Entry<T> {
    pub const fn new(name: &'static str, source: &'static str) -> Self {
        Self { name, source, data: OnceLock::new() }
    }
}

pub struct Library<T: 'static>(Vec<Entry<T>>);

impl<T: DeserializeOwned> Library<T> {
    pub fn new(entries: Vec<Entry<T>>) -> Self {
        Self(entries)
    }

    pub fn keys(&self) -> impl Iterator<Item = &'static str> {
        self.0.iter().map(|entry| entry.name)
    }

    pub fn get(&self, key: &str) -> Option<&T> {
        let i = self.0.binary_search_by(|entry| entry.name.cmp(key)).ok()?;
        let entry = &self.0[i];
        entry.data.get_or_init(|| serde_json::from_str(entry.source).ok()).as_ref()
    }
}
