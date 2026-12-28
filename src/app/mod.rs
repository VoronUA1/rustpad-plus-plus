pub(crate) mod arguments;
pub(crate) mod instance;
pub(crate) mod startup;

use crate::{
    assets::Assets,
    foundation::{Settings, catalog},
    state::Pad,
};
use arguments::Arguments;
use gpui_kit::*;

pub fn run(args: impl IntoIterator<Item = std::ffi::OsString>) -> anyhow::Result<()> {
    let flags = Arguments::parse(args)?;
    catalog::init()?;
    crate::updates::cleanup_old_binary();
    let settings = Settings::load()?;
    let separate_session = flags.docs.session.is_some() && settings.enabled("SESSIONININST_RADIO");
    let startup = if flags.isolated || separate_session {
        startup::Startup { paths: flags.paths, ..Default::default() }
    } else {
        startup::Startup::load(flags.paths, &settings)?
    };
    let isolated = startup.store.is_none();
    let profile = crate::foundation::platform::config();
    if isolated
        && !flags.isolated
        && !separate_session
        && !flags.hide_tabs
        && !settings.enabled("MULTIINST_RADIO")
        && instance::Inbox::send(&profile, &startup.paths, &flags.docs).unwrap_or(false)
    {
        return Ok(());
    }
    let inbox = if isolated { None } else { instance::Inbox::create(&profile).ok() };
    gpui_kit::application().with_assets(Assets).run(move |cx| {
        gpui_kit::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let available = cx.primary_display().map(|d| d.visible_bounds().size).unwrap_or(size(px(1280.), px(800.)));
        let bounds = Bounds::centered(
            None,
            size(px(1160.).min(available.width - px(52.)), px(760.).min(available.height - px(82.))),
            cx,
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(520.), px(320.))),
            titlebar: Some(TitlebarOptions { title: Some("Rustpad++".into()), ..Default::default() }),
            app_id: Some("Rustpad++".into()),
            ..Default::default()
        };
        if let Err(error) = gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| {
                let mut pad = Pad::new(settings, vec![], window, cx);
                if flags.hide_tabs {
                    pad.workspace.hide_tabs = true
                }
                if let Some(inbox) = inbox {
                    inbox.listen(window, cx)
                }
                pad.recovery.store = startup.store;
                pad.recovery.missing = startup.missing;
                pad.restore_tabs(startup.tabs, startup.active, window, cx);
                pad.restore_panel(isolated, window, cx);
                if pad.settings.enabled("CHECK_ADDNEWDOCONSTARTUP")
                    && (pad.docs.len() > 1 || pad.doc().changed() || pad.doc().path.is_some())
                {
                    pad.blank(window, cx)
                }
                if !startup.paths.is_empty() || flags.docs.session.is_some() {
                    pad.open_arguments(startup.paths, flags.docs, window, cx)
                }
                pad
            })
        }) {
            rfd::MessageDialog::new().set_title("Rustpad++").set_description(error.to_string()).show();
            cx.quit()
        }
        cx.activate(true);
    });
    Ok(())
}
