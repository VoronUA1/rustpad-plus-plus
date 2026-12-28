use serde::Deserialize;
use std::path::Path;
use std::sync::OnceLock;
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Menu {
    pub label: String,
    pub id: String,
    pub items: Vec<Menu>,
    pub keys: Vec<String>,
}

impl Menu {
    pub fn command(label: impl Into<String>, id: impl Into<String>) -> Self {
        Self { label: label.into(), id: id.into(), ..Self::default() }
    }
    pub fn all(&self) -> impl Iterator<Item = &Menu> {
        let mut stack = vec![self];
        std::iter::from_fn(move || {
            let item = stack.pop()?;
            stack.extend(item.items.iter().rev());
            Some(item)
        })
    }
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Language {
    pub name: String,
    pub ext: String,
    pub comment_line: String,
    pub comment_start: String,
    pub comment_end: String,
}
static LANGUAGES: OnceLock<Vec<Language>> = OnceLock::new();
static MENUS: OnceLock<Vec<Menu>> = OnceLock::new();
pub fn init() -> anyhow::Result<()> {
    let _ = MENUS.set(serde_json::from_str(include_str!("../../locales/en.json"))?);
    let _ = LANGUAGES.set(serde_json::from_str(include_str!("../../assets/languages.json"))?);
    Ok(())
}
pub fn menus() -> &'static [Menu] {
    MENUS.get().map(Vec::as_slice).unwrap_or_default()
}
pub fn command(id: &str) -> Option<&'static Menu> {
    menus().iter().flat_map(Menu::all).find(|m| m.id == id)
}
pub fn language(id: &str) -> &'static Language {
    let key = match id {
        "TEXT" => "normal",
        "JS" => "javascript",
        "FLASH" => "actionscript",
        "AU3" => "autoit",
        "GOLANG" => "go",
        "STTXT" => "fcST",
        "PS" => "postscript",
        "ASCII" => "nfo",
        "FORTRAN_77" => "fortran77",
        "OBJC" => "objc",
        "MAKEFILE" => "makefile",
        other => other,
    };
    let langs = LANGUAGES.get_or_init(Vec::new);
    langs.iter().find(|l| l.name.eq_ignore_ascii_case(key)).unwrap_or(&langs[0])
}
pub fn detect(path: &Path) -> String {
    let ext = path.extension().or_else(|| path.file_name()).unwrap_or_default().to_string_lossy();
    menus()
        .iter()
        .flat_map(Menu::all)
        .filter_map(|m| m.id.strip_prefix("LANG_"))
        .find(|id| language(id).ext.split_whitespace().any(|s| s.eq_ignore_ascii_case(&ext)))
        .unwrap_or("TEXT")
        .into()
}
pub fn syntax(id: &str) -> String {
    match id {
        "TEXT" => "plain".into(),
        "CS" => "csharp".into(),
        "CPP" => "cpp".into(),
        "JS" => "javascript".into(),
        _ => language(id).name.clone(),
    }
}
pub const TOOLBAR: &str = include_str!("../../assets/toolbar.txt");
