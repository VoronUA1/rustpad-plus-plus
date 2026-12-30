use super::*;
use crate::editor::printing::{PrintJob, layout::Paper};
use anyhow::{Context as _, Result, ensure};
use std::{
    io::Write,
    process::{Command, Stdio},
};

impl Pad {
    pub fn print_document(&mut self, immediate: bool, w: &mut Window, cx: &mut Context<Self>) {
        let doc = self.doc();
        let input = doc.editor_in(self.workspace.right_active).read(cx);
        let text = input.value();
        let selection = input.selected_range();
        let name = doc.name.clone();
        let path = doc.path.clone();
        let mut settings = self.settings.clone();
        settings.tabs = self.tab_width();
        self.work(
            w,
            cx,
            move || {
                let job = PrintJob::new(&settings, &name, path.as_deref(), &text, selection);
                submit(&job, immediate)
            },
            |_, (), _, _| {},
        )
    }
}

#[cfg(windows)]
pub(crate) fn submit(job: &PrintJob, immediate: bool) -> Result<()> {
    windows_print(job, immediate, false)
}

#[cfg(windows)]
pub(crate) fn windows_print(job: &PrintJob, immediate: bool, preview: bool) -> Result<()> {
    use std::{
        io::{BufRead, BufReader},
        os::windows::process::CommandExt,
    };
    let script = include_str!("printing.ps1");
    let args = format!("$immediate={}\n$preview={}\n{script}", u8::from(immediate), u8::from(preview));
    let mut child = Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", &args])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Cannot start the Windows print service")?;
    let mut input = std::io::BufWriter::new(child.stdin.take().context("Print input unavailable")?);
    let mut output = BufReader::new(child.stdout.take().context("Print response unavailable")?);
    let exchange = (|| -> Result<()> {
        serde_json::to_writer(&mut input, job)?;
        input.write_all(b"\n")?;
        input.flush()?;
        let mut response = String::new();
        output.read_line(&mut response)?;
        if response.trim() == "cancel" {
            return Ok(());
        }
        ensure!(!response.is_empty(), "Print service closed unexpectedly.");
        let paper: Paper = serde_json::from_str(&response)?;
        let layout = job.layout(paper)?;
        serde_json::to_writer(&mut input, &layout)?;
        input.write_all(b"\n")?;
        input.flush()?;
        response.clear();
        output.read_line(&mut response)?;
        ensure!(response.trim() == "done", "Printing did not finish.");
        Ok(())
    })();
    drop(input);
    let result = child.wait_with_output()?;
    if !result.status.success() && !result.stderr.is_empty() {
        anyhow::bail!("Could not print. {}", String::from_utf8_lossy(&result.stderr).trim())
    }
    exchange
}

#[cfg(unix)]
pub(crate) fn submit(job: &PrintJob, immediate: bool) -> Result<()> {
    let selection = job.start < job.end;
    if !immediate {
        let scope = if selection { "the selected text" } else { "this document" };
        let answer = rfd::MessageDialog::new()
            .set_title("Print")
            .set_description(format!("Print {scope} from {} on the default printer?", job.title))
            .set_buttons(rfd::MessageButtons::OkCancel)
            .show();
        if answer != rfd::MessageDialogResult::Ok {
            return Ok(());
        }
    }
    let [left, right, top, bottom] = job.margins.map(|v| (v as f64 * 72. / 25.4).round().max(12.));
    let layout = job.layout(Paper { width: 595. - left - right, height: 842. - top - bottom, selection })?;
    let mut command = Command::new("lp");
    command.args(["-t", &job.title, "-o", "document-format=text/plain", "-o", "media=A4"]);
    for (name, value) in [
        ("page-left", left),
        ("page-right", right),
        ("page-top", top),
        ("page-bottom", bottom),
        ("cpi", 72. / (job.size as f64 * 0.64)),
        ("lpi", 72. / layout.line_height),
    ] {
        command.arg("-o").arg(format!("{name}={value:.2}"));
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("Cannot start lp. Install CUPS and configure a default printer.")?;
    let written = child.stdin.take().context("Print input unavailable")?.write_all(layout.plain_text().as_bytes());
    let result = child.wait_with_output()?;
    ensure!(result.status.success(), "Could not print. {}", String::from_utf8_lossy(&result.stderr).trim());
    written?;
    Ok(())
}
