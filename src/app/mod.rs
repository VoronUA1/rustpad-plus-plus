pub(crate) mod arguments;
mod batch;
pub(crate) mod instance;
pub(crate) mod open_files;
mod paths;
pub(crate) mod startup;

use crate::{
    assets::Assets,
    foundation::{Settings, catalog},
    state::Pad,
};
use arguments::Arguments;
use gpui_kit::*;

pub fn run(args: impl IntoIterator<Item = std::ffi::OsString>) -> anyhow::Result<()> {
    let mut flags = Arguments::parse(args)?;
    if flags.help {
        rfd::MessageDialog::new().set_title("Rustpad++").set_description(arguments::HELP).show();
        return Ok(());
    }
    let custom = flags.settings_dir.is_some();
    if let Some(dir) = flags.settings_dir.take() {
        crate::foundation::platform::configure(dir)?
    }
    catalog::init()?;
    crate::updates::cleanup_old_binary();
    let mut settings = Settings::load()?;
    let shared = settings.enabled("WITHCLOUD_RADIO");
    let mut cloud = crate::foundation::cloud::Profile::default();
    if custom {
        settings.options.remove("WITHCLOUD_RADIO");
        cloud.isolated = true;
    } else {
        match crate::foundation::cloud::Profile::load(&mut settings) {
            Ok(profile) => cloud = profile,
            Err(err) => {
                cloud.isolated = true;
                settings.options.remove("WITHCLOUD_RADIO");
                rfd::MessageDialog::new()
                    .set_title("Rustpad++")
                    .set_description(format!("Using local settings. {err:#}"))
                    .show();
            }
        }
    }
    if flags.batch(&settings)? {
        return Ok(());
    }
    let separate_session = flags.docs.session.is_some() && settings.enabled("SESSIONININST_RADIO");
    let startup = if flags.isolated || separate_session {
        startup::Startup {
            paths: flags.paths,
            languages: crate::foundation::udl::Library::load(
                &settings.resource_dir(&crate::foundation::platform::config()),
            ),
            ..Default::default()
        }
    } else {
        startup::Startup::load(flags.paths, &settings)?
    };
    if shared && cloud.isolated {
        settings.options.insert("WITHCLOUD_RADIO".into(), true);
    }
    if let Some(store) = &startup.store {
        store.bind_cloud(cloud)?;
    }
    let isolated = startup.store.is_none();
    let profile = crate::foundation::platform::config();
    if isolated
        && !flags.isolated
        && !separate_session
        && !flags.hide_tabs
        && flags.launch == arguments::Launch::default()
        && !settings.enabled("MULTIINST_RADIO")
        && instance::Inbox::send(&profile, &startup.paths, &flags.docs).unwrap_or(false)
    {
        return Ok(());
    }
    settings.prepare_history();
    let inbox = if isolated { None } else { instance::Inbox::create(&profile).ok() };
    let app = gpui_kit::application().with_assets(Assets);
    let (send, files) = std::sync::mpsc::channel();
    if cfg!(target_os = "macos") {
        app.on_open_urls(move |urls| {
            let paths = open_files::paths(urls);
            if !paths.is_empty() {
                let _ = send.send(paths);
            }
        });
    }
    app.run(move |cx| {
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
                if cfg!(target_os = "macos") {
                    open_files::listen(files, window, cx)
                }
                pad.apply_launch(flags.launch);
                if flags.hide_tabs {
                    pad.workspace.hide_tabs = true
                }
                if let Some(inbox) = inbox {
                    inbox.listen(window, cx)
                }
                pad.workspace.languages = startup.languages;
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
