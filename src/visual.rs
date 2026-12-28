use crate::{
    assets::Assets,
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::*;
use std::path::PathBuf;
const EXAMPLE: &str = "fn main() {\n    let message = \"Rustpad++\";\n    println!(\"{}\", message);\n}\n";
pub fn capture(path: PathBuf) -> anyhow::Result<()> {
    catalog::init()?;
    std::fs::create_dir_all(&path)?;
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        let bounds = Bounds::centered(None, size(px(1180.), px(720.)), cx);
        let options = WindowOptions {
            show: false,
            focus: false,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        let settings = Settings { updates: false, ..Default::default() };
        let result = gpui_kit::open_window(options, cx, |w, cx| cx.new(|cx| Pad::new(settings, vec![], w, cx)));
        let Ok((handle, pad)) = result else {
            cx.quit();
            return;
        };
        cx.spawn(async move |cx| {
            let _ = cx.update_window(handle, |_, w, _| w.resize(size(px(1180.), px(720.))));
            cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
            let mut screens = vec![
                "editor".to_string(),
                "zoom".into(),
                "turkish".into(),
                "switch".into(),
                "style".into(),
                "bespin".into(),
                "languages".into(),
            ];
            screens.extend((0..24).map(|i| format!("page-{i}")));
            screens.extend(["search".to_owned(), "file".to_owned()]);
            for screen in screens {
                let _ = cx.update_window(handle, |_, w, cx| {
                    pad.update(cx, |pad, cx| match screen.as_str() {
                        "editor" => {
                            for _ in 0..4 {
                                pad.blank(w, cx)
                            }
                            pad.dispatch("LANG_RUST", w, cx);
                            pad.replace(0..0, EXAMPLE.to_owned(), false, w, cx)
                        }
                        "zoom" => {
                            for _ in 0..6 {
                                pad.dispatch("VIEW_ZOOMIN", w, cx)
                            }
                        }
                        "turkish" => {
                            pad.settings.values.insert("COMBO_LOCALIZATION".into(), "Türkçe".into());
                            pad.open_menu(0, cx)
                        }
                        "switch" => {
                            pad.settings.values.remove("COMBO_LOCALIZATION");
                            pad.dispatch("VIEW_ZOOMRESTORE", w, cx);
                            pad.cycle_tabs(true, w, cx)
                        }
                        "style" => {
                            pad.finish_switch(false, w, cx);
                            pad.settings.choose_preset("VS2019-Dark");
                            pad.dispatch("LANGSTYLE_CONFIG_DLG", w, cx)
                        }
                        "bespin" => {
                            pad.pick_choice("SWITCH2THEME_COMBO", "Bespin".into(), 0, w, cx);
                            pad.workspace.form.style = 1
                        }
                        "languages" => {
                            pad.cancel(w, cx);
                            pad.open_form(true, w, cx);
                            pad.open_combo("LANGUAGES_COMBO", cx)
                        }
                        "search" => {
                            pad.cancel(w, cx);
                            pad.dispatch("SEARCH_FIND", w, cx)
                        }
                        "file" => {
                            pad.cancel(w, cx);
                            pad.open_menu(0, cx)
                        }
                        _ => {
                            if pad.dialog != "settings" {
                                pad.cancel(w, cx);
                                pad.open_form(false, w, cx)
                            }
                            if let Some(page) = screen.strip_prefix("page-").and_then(|p| p.parse().ok()) {
                                pad.show_page(page, w, cx)
                            }
                        }
                    });
                    w.refresh()
                });
                cx.background_executor().timer(std::time::Duration::from_millis(90)).await;
                let capture = cx.update_window(handle, |_, w, cx| {
                    let _ = w.draw(cx);
                    w.render_to_image()?.save(path.join(format!("{screen}.png")))?;
                    Ok::<_, anyhow::Error>(())
                });
                if let Err(e) = capture.and_then(std::convert::identity) {
                    let _ = std::fs::write(path.join("error.txt"), e.to_string());
                    break;
                }
            }
            cx.update(|cx| cx.quit());
        })
        .detach()
    });
    Ok(())
}
