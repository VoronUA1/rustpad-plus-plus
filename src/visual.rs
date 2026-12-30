mod editor;
mod screens;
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
            for screen in screens::selected() {
                let _ = cx.update_window(handle, |_, w, cx| {
                    pad.update(cx, |pad, cx| match screen.as_str() {
                        "editor" => {
                            for _ in 0..4 {
                                pad.blank(w, cx)
                            }
                            pad.dispatch("LANG_RUST", w, cx);
                            pad.replace(0..0, EXAMPLE.to_owned(), false, w, cx)
                        }
                        "udl"=>pad.dispatch("LANG_USER_DLG",w,cx),
                        "udl-keys"=>pad.language_action("tab:1",w,cx),
                        "udl-comments"=>{
                            pad.workspace.languages.scratch.lists.insert("Comments".into(),"00// 01 02 03/* 04*/".into());
                            pad.language_action("tab:2",w,cx)
                        }
                        "udl-delimiters"=>pad.language_action("tab:3",w,cx),
                        "udl-style"=>pad.language_action("style:DELIMITERS1",w,cx),
                        "udl-docked"=>{pad.language_action("IDCANCEL",w,cx);pad.language_action("DOCK_BUTTON",w,cx)}
                        "move-view"=>pad.dispatch("VIEW_GOTO_ANOTHER_VIEW",w,cx),
                        "clone-view"=>{pad.dispatch("VIEW_SWITCHTO_OTHER_VIEW",w,cx);pad.replace(0..0,"Shared draft".into(),false,w,cx);pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW",w,cx)}
                        "second-view"=>{pad.dispatch("VIEW_TAB_PREV",w,cx);pad.dispatch("VIEW_DOCLIST",w,cx);}
                        "rotate-view"=>pad.split_menu(point(px(701.),px(240.)),cx),
                        "stacked-view"=>{pad.dispatch("SPLIT_LEFT",w,cx);pad.resize_split(38,cx);}
                        "document-list"=>{
                            for name in ["src/main.rs","src/visual.rs","Cargo.toml"] {
                                pad.add(Some(name.into()),EXAMPLE.into(),pad.settings.new_format(),None,w,cx);
                            }
                            pad.dispatch("VIEW_DOCLIST",w,cx);
                        }
                        "document-options"=>pad.list_options(point(px(85.),px(112.)),cx),
                        "tab-context"=>{pad.dispatch("PIN",w,cx);pad.dispatch("VIEW_TAB_COLOUR_3",w,cx);pad.tab_menu(gpui_kit::point(gpui_kit::px(80.),gpui_kit::px(72.)),cx)}
 "tab-colors"=>{let i=pad.menu.levels[0].0.len()-1;pad.choose(0,i,w,cx)}
                        "tab-vertical"=>{pad.menu=Default::default();for option in ["CHECK_TAB_VERTICAL","CHECK_TAB_ALTICONS"] {pad.settings.options.insert(option.into(),true);}pad.select(1,w,cx);}
                        "tab-rename"=>pad.dispatch("FILE_RENAME",w,cx),
                        "run"=>{pad.workspace.run.last="rustpad-plus-plus ".to_owned();pad.dispatch("EXECUTE",w,cx)}
                        "save-command"=>pad.run_action("save",w,cx),
                        "run-variables"=>pad.run_action("variables",w,cx),
                        "repeat"=>{pad.recorded=vec!["insert:x".into()];pad.dispatch("MACRO_RUNMULTIMACRODLG",w,cx)}
                        "mapper"=>pad.dispatch("SETTING_SHORTCUT_MAPPER",w,cx),
                        "editor-keys"=>pad.open_mapper(4,w,cx),
                        "mapper-edit"=>pad.mapper_action("modify",w,cx),
                        "windows"=>pad.dispatch("WINDOW_WINDOWS",w,cx),
                        "windows-sorted"=>pad.windows_column(crate::state::table::Column::Name,cx),
                        "map"=>{
                            let sample=(0..55).map(|i|format!("fn example_{i}() {{\n    let value = {i};\n    println!(\"{{value}}\");\n}}\n\n")).collect::<String>();
                            pad.replace(0..0,sample,false,w,cx);
                            pad.highlight(3..12,cx);
                            pad.dispatch("VIEW_DOC_MAP",w,cx);
                        }
                        "map-scroll"=>pad.map_scroll(55.*pad.workspace.dock.map.line,cx),
                        "map-folders"=>pad.folder("src".into(),w,cx),
                        "map-outline"|"map-tabs"=>pad.dispatch("VIEW_FUNC_LIST",w,cx),
                        "map-preview"=>{
                            pad.settings.options.insert("CHECK_ENABLEDOCPEEKER".into(),true);
                            pad.settings.options.insert("CHECK_ENABLEDOCPEEKONMAP".into(),true);
                            let id=pad.doc().id;
                            pad.select(1,w,cx);
                            pad.tab_hover(id,true,Bounds::new(point(px(452.),px(50.)),size(px(113.),px(30.))),w,cx);
                        }
                        "outline"=>{pad.replace(0..0,"fn zero() {}\nfn count() {}\n".into(),false,w,cx);pad.dispatch("VIEW_FUNC_LIST",w,cx);}
                        "outline-sort"=>pad.dispatch("OUTLINE_SORT",w,cx),
                        "folders"=>{pad.folder("src".into(),w,cx);pad.folder("tests".into(),w,cx);}
                        "folder-menu"=>{pad.browser_select(0,w,cx);pad.browser_menu(false,point(px(100.),px(162.)),w,cx);}
                        "projects" => {
                            use crate::foundation::projects::Node;
                            pad.dispatch("VIEW_PROJECT_PANEL_1",w,cx);
                            let tree=&mut pad.projects.trees[0];
                            tree.add(vec![Node::folder("Rustpad++".into())]);
                            tree.add(vec![Node::folder("src".into()),Node::file("Cargo.toml".into())]);
                            tree.add(vec![Node::file("main.rs".into()),Node::file("visual.rs".into())]);
                        }
                        "project-menu"=>pad.project_menu(true,point(px(28.),px(125.)),w,cx),
                        "project-search"=>pad.dispatch("PROJECT_FIND",w,cx),
                        "status-eol" => pad.status_menu("EOL Conversion", point(px(935.),px(709.)),cx),
                        id if id.starts_with("changes-")||id.starts_with("edges")||id.starts_with("associations")||id.starts_with("symbols-") || id.starts_with("toolbar-") || matches!(id,"hide"|"summary"|"tag-pair"|"brace-pair"|"tag-option")=>editor::show(id,pad,w,cx),
                        "goto" => pad.dispatch("SEARCH_GOTOLINE",w,cx),
                        "range" => {pad.cancel(w,cx); pad.dispatch("SEARCH_FINDCHARINRANGE",w,cx)},
                        "column" => {pad.cancel(w,cx); pad.dispatch("EDIT_COLUMNMODE",w,cx)},
                        "numbers" => {pad.column_option("n",w,cx);pad.column_option("h",w,cx);pad.column_option("l",w,cx)},
                        "zoom" => {
                            pad.cancel(w,cx);
                            pad.menu = Default::default();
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
                        "new-encoding"=>{pad.open_form(false,w,cx);pad.show_page(7,w,cx);pad.toggle_option("RADIO_OTHERCP",w,cx);pad.pick_choice("COMBO_OTHERCP","Windows-1254".into(),4,w,cx);}
                        "current-line"=>{pad.cancel(w,cx);pad.toggle_option("RADIO_CLM_FRAME",w,cx);pad.settings.values.insert("CARETLINEFRAME_WIDTH_SLIDER".into(),"3".into());}
                        "history-menu"=>{pad.cancel(w,cx);pad.settings.recent=vec!["notes.txt".into(),"example.rs".into()];pad.open_menu(0,cx);}
                        "lexer-fields" => {pad.cancel(w,cx);pad.open_form(true,w,cx);pad.pick_choice("LANGUAGES_COMBO","Rust".into(),0,w,cx);pad.pick_choice("STYLES_LIST","KEYWORDS 1".into(),7,w,cx);}
                        "style" => {
                            pad.finish_switch(false, w, cx);
                            pad.settings.choose_preset("VS2019-Dark");pad.theme(w,cx);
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
                        "smart"=>{
                            pad.cancel(w,cx);
                            pad.menu = Default::default();
                            let start=EXAMPLE.find("message").unwrap_or_default();
                            pad.highlight(start..start+7,cx)
                        }
                        "incremental"=>pad.dispatch("SEARCH_FINDINCREMENT",w,cx),
                        "incremental-top"=>{
                            pad.incremental_action("INC_TOP",w,cx);
                            pad.incremental_action("INC_HIGHLIGHT",w,cx);
                            pad.incremental_action("INC_NEXT",w,cx)
                        }
                        "search" => {
                            pad.incremental_action("INC_CLOSE",w,cx);
                            pad.highlight(0..0,cx);
                            pad.cancel(w, cx);
                            pad.dispatch("SEARCH_FIND", w, cx)
                        }
                        "links" => {
                            pad.cancel(w,cx);
                            pad.replace(0..0,"See https://example.org/guide_(editor).\nContact mailto:editor@example.org".into(),false,w,cx);
                        }
                        "completion" => {pad.cancel(w,cx);pad.blank(w,cx);pad.dispatch("LANG_PYTHON",w,cx);pad.focus(w,cx);pad.replace(0..0,"pr".into(),false,w,cx);pad.dispatch("EDIT_AUTOCOMPLETE",w,cx);}
                        "signature" => {pad.blank(w,cx);pad.dispatch("LANG_C",w,cx);pad.focus(w,cx);pad.replace(0..0,"printf(".into(),false,w,cx);pad.autocomplete(w,cx);}
                        "indent-rust" => {let choices=pad.choices("LIST_TABSETTNG",cx);if let Some(idx)=choices.iter().position(|label|label=="Rust"){pad.pick_choice("LIST_TABSETTNG","Rust".into(),idx,w,cx);}}
                        "save-all" => pad.dispatch("FILE_SAVEALL",w,cx),
                        "window-tabs" => {
                            pad.cancel(w,cx);
                            pad.blank(w,cx);
                            pad.tab_dropdown(w,cx);
                        }
                        "window-menu" => {
                            if let Some(i)=catalog::menus().iter().position(|menu|menu.label=="Window"){pad.open_menu(i,cx);}
                        }
                        "cloud-links" => {
                            pad.open_form(false,w,cx);
                            if let Some(index)=crate::foundation::appearance::FORMS.iter().position(|page|page.title=="Cloud & Link"){
                                pad.show_page(index,w,cx);
                                pad.toggle_option("WITHCLOUD_RADIO",w,cx);
                            }
                        }
                        "link-frame" => pad.toggle_option("CHECK_CLICKABLELINK_FULLBOXMODE",w,cx),
                        "regex" => {
                            pad.query.regex=true;
                            pad.fields[0].update(cx,|i,cx|i.set_value(r"fn\s+(\w+)",w,cx));
                        }
                        "regex-replace" => {
                            pad.answer("REPLACE",w,cx);
                            pad.fields[1].update(cx,|i,cx|i.set_value(r"fn \U$1\E",w,cx));
                        }
                        "results" => {
                            pad.fields[0].update(cx,|i,cx|i.set_value("message",w,cx));
                            pad.answer("all",w,cx);
                            pad.dispatch("SEARCH_FIND",w,cx);
                            pad.fields[0].update(cx,|i,cx|i.set_value("fn",w,cx));
                            pad.answer("all",w,cx)
                        }
                        "refine"=>pad.dispatch("FINDER_REFINE",w,cx),
                        "refined"=>{
                            pad.fields[0].update(cx,|i,cx|i.set_value("let",w,cx));
                            pad.answer("ok",w,cx)
                        }
                        "result-menu"=>{
                            pad.result_menu(point(px(132.),px(560.)),cx)
                        }
                        "find-files" => {
                            pad.workspace.results_visible=false;
                            pad.dispatch("SEARCH_FINDINFILES",w,cx)
                        }
                        "reload" => {
                            pad.cancel(w,cx);
                            pad.dialog = "external".into();
                            pad.message = "example.rs\n\nAnother program modified this file. Reload it and discard your unsaved changes?".into();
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
                if screen.starts_with("toolbar-")||screen.starts_with("map")||matches!(screen.as_str(),"completion"|"signature"|"outline"|"outline-sort"|"folders"|"projects"){
                    let _ = cx.update_window(handle, |_, w, cx| { let _=w.draw(cx); });
                    cx.background_executor().timer(std::time::Duration::from_millis(180)).await;
                }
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
