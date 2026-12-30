use super::{Settings, locale::Locale, platform};
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Opening {
    Prompt(Locale),
    Allow,
    Skip,
}

impl Settings {
    pub fn large_file_opening(&self) -> Opening {
        if self.enabled("CHECK_PERFORMANCE_SUPPRESS2GBWARNING") {
            Opening::Allow
        } else {
            Opening::Prompt(self.locale())
        }
    }
}

impl Opening {
    pub fn approve(self, path: &Path, size: u64) -> bool {
        self.decide(size, |locale, supported| {
            let (question, buttons) = if supported {
                (
                    "Opening a huge file of 2GB+ could take several minutes.\nDo you want to open it?",
                    MessageButtons::YesNo,
                )
            } else {
                ("File is too big to be opened by Rustpad++.", MessageButtons::Ok)
            };
            let description = format!("{}\n\n{}", platform::display(path), locale.translate(question));
            let answer = MessageDialog::new()
                .set_level(MessageLevel::Warning)
                .set_title(locale.translate("Opening huge file warning"))
                .set_description(description)
                .set_buttons(buttons)
                .show();
            answer == MessageDialogResult::Yes
        })
    }

    pub fn decide(self, size: u64, confirm: impl FnOnce(Locale, bool) -> bool) -> bool {
        let reserve = (size / 6).min(1 << 20);
        if size.saturating_add(reserve) <= i32::MAX as u64 {
            return true;
        }
        let supported = usize::BITS > 32;
        match self {
            Self::Prompt(locale) => confirm(locale, supported) && supported,
            Self::Allow => supported,
            Self::Skip => false,
        }
    }
}
