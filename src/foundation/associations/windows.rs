use super::{Handlers, extension};
use anyhow::{Result, ensure};
use windows_registry::CURRENT_USER;

pub struct System;
const CLASSES: &str = r"Software\Classes";
const NAME: &str = "Rustpad++.File";

impl Handlers for System {
    fn identifier(&self) -> &'static str {
        NAME
    }
    fn target(&self, ext: &str) -> Result<String> {
        extension(ext).ok_or_else(|| anyhow::anyhow!("Invalid file extension"))
    }
    fn current(&self, target: &str) -> Result<Option<String>> {
        let key = CURRENT_USER.open(format!(r"{CLASSES}\{target}"));
        let key = match key {
            Ok(key) => key,
            Err(e) if e.code().0 == 0x80070002_u32 as i32 => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        match key.get_string("") {
            Ok(name) => Ok(Some(name)),
            Err(e) if e.code().0 == 0x80070002_u32 as i32 => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    fn set(&self, target: &str, handler: Option<&str>) -> Result<()> {
        ensure!(extension(target).as_deref() == Some(target), "Invalid file extension");
        let classes = CURRENT_USER.create(CLASSES)?;
        if handler == Some(NAME) {
            let app = classes.create(NAME)?;
            app.set_string("", "Rustpad++ Document")?;
            let path = std::env::current_exe()?;
            let exe = crate::foundation::platform::display(&path);
            app.create(r"shell\open\command")?.set_string("", format!(r#""{exe}" -- "%1""#))?;
            app.create("DefaultIcon")?.set_string("", format!(r#""{exe}",0"#))?;
        } else if self.current(target)?.as_deref() != Some(NAME) {
            return Ok(());
        }
        let key = classes.create(target)?;
        match handler {
            Some(value) => key.set_string("", value)?,
            None => key.remove_value("")?,
        }
        Ok(())
    }
}
