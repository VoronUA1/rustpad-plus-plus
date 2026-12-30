use super::Handlers;
use anyhow::{Result, ensure};
use std::process::Command;

pub struct System;

fn launch_services(action: &str, key: &str, value: &str) -> Result<String> {
    let script = r#"
ObjC.import('CoreServices')
function run(args) {
    const action = args[0], key = $(args[1])
    if (action === 'type') {
        return ObjC.unwrap($.UTTypeCreatePreferredIdentifierForTag($.kUTTagClassFilenameExtension,key,null))
    }
    if (action === 'read') {
        const app = $.LSCopyDefaultRoleHandlerForContentType(key,$.kLSRolesEditor)
        return app ? ObjC.unwrap(app) : ''
    }
    return String($.LSSetDefaultRoleHandlerForContentType(key,$.kLSRolesEditor,$(args[2])))
}
"#;
    let output = Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", script, action, key, value])
        .output()?;
    ensure!(output.status.success(), "Launch Services could not access the file association");
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
impl Handlers for System {
    fn identifier(&self) -> &'static str {
        "dev.bariskisir.rustpad-plus-plus"
    }
    fn target(&self, ext: &str) -> Result<String> {
        let kind = launch_services("type", ext.trim_start_matches('.'), "")?;
        ensure!(!kind.is_empty(), "Unknown file type");
        Ok(kind)
    }
    fn current(&self, target: &str) -> Result<Option<String>> {
        let app = launch_services("read", target, "")?;
        Ok((!app.is_empty()).then_some(app))
    }
    fn set(&self, target: &str, handler: Option<&str>) -> Result<()> {
        let status = launch_services("write", target, handler.unwrap_or(""))?;
        ensure!(status == "0", "Launch Services returned {status}");
        Ok(())
    }
}
