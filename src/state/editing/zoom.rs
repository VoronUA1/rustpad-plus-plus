use super::*;

const ZOOM: [&str; 2] = ["ZOOM_MAIN", "ZOOM_SECONDARY"];

impl Pad {
    pub fn zoom(&self, right: bool) -> i32 {
        let size = i32::from(self.settings.font_size());
        self.settings
            .values
            .get(ZOOM[usize::from(right)])
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or_default()
            .clamp(6 - size, (96 - size).min(60))
    }

    pub fn change_zoom(&mut self, command: &str, right: bool, cx: &mut Context<Self>) {
        let current = self.zoom(right);
        let size = i32::from(self.settings.font_size());
        let next = match command {
            "VIEW_ZOOMIN" => current + 1,
            "VIEW_ZOOMOUT" => current - 1,
            "VIEW_ZOOM_SYNC" => {
                let enabled = !self.settings.enabled(command);
                self.settings.options.insert(command.into(), enabled);
                current
            }
            _ => 0,
        }
        .clamp(6 - size, (96 - size).min(60));
        for (index, key) in ZOOM.iter().enumerate() {
            if index == usize::from(right) || self.settings.enabled("VIEW_ZOOM_SYNC") {
                self.settings.values.insert((*key).into(), next.to_string());
            }
        }
        self.recovery.changed = true;
        cx.notify()
    }
}
