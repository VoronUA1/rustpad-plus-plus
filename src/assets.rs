use gpui_kit::{AssetSource, SharedString, assets::AllAssets};
use std::borrow::Cow;

pub mod fluent;
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        if let Some(key) = path.strip_prefix("fluent/") {
            return fluent::load(key);
        }
        let data: &'static [u8] = match path {
            "tabs/unsaved_alt.ico" => include_bytes!("../assets/tabs/unsaved_alt.ico"),
            "tabs/saved_alt.ico" => include_bytes!("../assets/tabs/saved_alt.ico"),
            "tabs/readonly_alt.ico" => include_bytes!("../assets/tabs/readonly_alt.ico"),
            "tabs/empty.ico" => include_bytes!("../assets/tabs/empty.ico"),
            "tabs/unsaved.ico" => include_bytes!("../assets/tabs/unsaved.ico"),
            "tabs/readonly.ico" => include_bytes!("../assets/tabs/readonly.ico"),
            "tabs/monitoring.ico" => include_bytes!("../assets/tabs/monitoring.ico"),
            "tabs/readonly_sys.ico" => include_bytes!("../assets/tabs/readonly_sys.ico"),
            "tabs/readonly_sys_light.ico" => include_bytes!("../assets/tabs/readonly_sys_light.ico"),
            "tabs/readonly_sys_alt.ico" => include_bytes!("../assets/tabs/readonly_sys_alt.ico"),
            "tabs/pinTabButton_pinned.ico" => include_bytes!("../assets/tabs/pinTabButton_pinned.ico"),
            "tabs/pinTabButton.ico" => include_bytes!("../assets/tabs/pinTabButton.ico"),
            "tabs/closeTabButton.ico" => include_bytes!("../assets/tabs/closeTabButton.ico"),
            "closeTabButton.png" => include_bytes!("../assets/closeTabButton.png"),
            "monitoring.png" => include_bytes!("../assets/monitoring.png"),
            "pinTabButton.png" => include_bytes!("../assets/pinTabButton.png"),
            "pinTabButton_pinned.png" => include_bytes!("../assets/pinTabButton_pinned.png"),
            "readonly.png" => include_bytes!("../assets/readonly.png"),
            "saved.png" => include_bytes!("../assets/saved.png"),
            "unsaved.png" => include_bytes!("../assets/unsaved.png"),

            "dark/EDIT_COPY.png" => include_bytes!("../assets/dark/EDIT_COPY.png"),
            "dark/EDIT_CUT.png" => include_bytes!("../assets/dark/EDIT_CUT.png"),
            "dark/EDIT_PASTE.png" => include_bytes!("../assets/dark/EDIT_PASTE.png"),
            "dark/EDIT_REDO.png" => include_bytes!("../assets/dark/EDIT_REDO.png"),
            "dark/EDIT_UNDO.png" => include_bytes!("../assets/dark/EDIT_UNDO.png"),
            "dark/FILE_CLOSE.png" => include_bytes!("../assets/dark/FILE_CLOSE.png"),
            "dark/FILE_CLOSEALL.png" => include_bytes!("../assets/dark/FILE_CLOSEALL.png"),
            "dark/FILE_NEW.png" => include_bytes!("../assets/dark/FILE_NEW.png"),
            "dark/FILE_OPEN.png" => include_bytes!("../assets/dark/FILE_OPEN.png"),
            "dark/FILE_PRINT.png" => include_bytes!("../assets/dark/FILE_PRINT.png"),
            "dark/FILE_SAVE.png" => include_bytes!("../assets/dark/FILE_SAVE.png"),
            "dark/FILE_SAVEALL.png" => include_bytes!("../assets/dark/FILE_SAVEALL.png"),
            "dark/LANG_USER_DLG.png" => include_bytes!("../assets/dark/LANG_USER_DLG.png"),
            "dark/MACRO_PLAYBACKRECORDEDMACRO.png" => {
                include_bytes!("../assets/dark/MACRO_PLAYBACKRECORDEDMACRO.png")
            }
            "dark/MACRO_RUNMULTIMACRODLG.png" => include_bytes!("../assets/dark/MACRO_RUNMULTIMACRODLG.png"),
            "dark/MACRO_SAVECURRENTMACRO.png" => include_bytes!("../assets/dark/MACRO_SAVECURRENTMACRO.png"),
            "dark/MACRO_STARTRECORDINGMACRO.png" => include_bytes!("../assets/dark/MACRO_STARTRECORDINGMACRO.png"),
            "dark/MACRO_STOPRECORDINGMACRO.png" => include_bytes!("../assets/dark/MACRO_STOPRECORDINGMACRO.png"),
            "dark/SEARCH_FIND.png" => include_bytes!("../assets/dark/SEARCH_FIND.png"),
            "dark/SEARCH_REPLACE.png" => include_bytes!("../assets/dark/SEARCH_REPLACE.png"),
            "dark/VIEW_ALL_CHARACTERS.png" => include_bytes!("../assets/dark/VIEW_ALL_CHARACTERS.png"),
            "dark/VIEW_DOC_MAP.png" => include_bytes!("../assets/dark/VIEW_DOC_MAP.png"),
            "dark/VIEW_DOCLIST.png" => include_bytes!("../assets/dark/VIEW_DOCLIST.png"),
            "dark/VIEW_FILEBROWSER.png" => include_bytes!("../assets/dark/VIEW_FILEBROWSER.png"),
            "dark/VIEW_FUNC_LIST.png" => include_bytes!("../assets/dark/VIEW_FUNC_LIST.png"),
            "dark/VIEW_INDENT_GUIDE.png" => include_bytes!("../assets/dark/VIEW_INDENT_GUIDE.png"),
            "dark/VIEW_MONITORING.png" => include_bytes!("../assets/dark/VIEW_MONITORING.png"),
            "dark/VIEW_SYNSCROLLH.png" => include_bytes!("../assets/dark/VIEW_SYNSCROLLH.png"),
            "dark/VIEW_SYNSCROLLV.png" => include_bytes!("../assets/dark/VIEW_SYNSCROLLV.png"),
            "dark/VIEW_WRAP.png" => include_bytes!("../assets/dark/VIEW_WRAP.png"),
            "dark/VIEW_ZOOMIN.png" => include_bytes!("../assets/dark/VIEW_ZOOMIN.png"),
            "dark/VIEW_ZOOMOUT.png" => include_bytes!("../assets/dark/VIEW_ZOOMOUT.png"),
            "light/EDIT_COPY.png" => include_bytes!("../assets/light/EDIT_COPY.png"),
            "light/EDIT_CUT.png" => include_bytes!("../assets/light/EDIT_CUT.png"),
            "light/EDIT_PASTE.png" => include_bytes!("../assets/light/EDIT_PASTE.png"),
            "light/EDIT_REDO.png" => include_bytes!("../assets/light/EDIT_REDO.png"),
            "light/EDIT_UNDO.png" => include_bytes!("../assets/light/EDIT_UNDO.png"),
            "light/FILE_CLOSE.png" => include_bytes!("../assets/light/FILE_CLOSE.png"),
            "light/FILE_CLOSEALL.png" => include_bytes!("../assets/light/FILE_CLOSEALL.png"),
            "light/FILE_NEW.png" => include_bytes!("../assets/light/FILE_NEW.png"),
            "light/FILE_OPEN.png" => include_bytes!("../assets/light/FILE_OPEN.png"),
            "light/FILE_PRINT.png" => include_bytes!("../assets/light/FILE_PRINT.png"),
            "light/FILE_SAVE.png" => include_bytes!("../assets/light/FILE_SAVE.png"),
            "light/FILE_SAVEALL.png" => include_bytes!("../assets/light/FILE_SAVEALL.png"),
            "light/LANG_USER_DLG.png" => include_bytes!("../assets/light/LANG_USER_DLG.png"),
            "light/MACRO_PLAYBACKRECORDEDMACRO.png" => {
                include_bytes!("../assets/light/MACRO_PLAYBACKRECORDEDMACRO.png")
            }
            "light/MACRO_RUNMULTIMACRODLG.png" => include_bytes!("../assets/light/MACRO_RUNMULTIMACRODLG.png"),
            "light/MACRO_SAVECURRENTMACRO.png" => include_bytes!("../assets/light/MACRO_SAVECURRENTMACRO.png"),
            "light/MACRO_STARTRECORDINGMACRO.png" => {
                include_bytes!("../assets/light/MACRO_STARTRECORDINGMACRO.png")
            }
            "light/MACRO_STOPRECORDINGMACRO.png" => include_bytes!("../assets/light/MACRO_STOPRECORDINGMACRO.png"),
            "light/SEARCH_FIND.png" => include_bytes!("../assets/light/SEARCH_FIND.png"),
            "light/SEARCH_REPLACE.png" => include_bytes!("../assets/light/SEARCH_REPLACE.png"),
            "light/VIEW_ALL_CHARACTERS.png" => include_bytes!("../assets/light/VIEW_ALL_CHARACTERS.png"),
            "light/VIEW_DOC_MAP.png" => include_bytes!("../assets/light/VIEW_DOC_MAP.png"),
            "light/VIEW_DOCLIST.png" => include_bytes!("../assets/light/VIEW_DOCLIST.png"),
            "light/VIEW_FILEBROWSER.png" => include_bytes!("../assets/light/VIEW_FILEBROWSER.png"),
            "light/VIEW_FUNC_LIST.png" => include_bytes!("../assets/light/VIEW_FUNC_LIST.png"),
            "light/VIEW_INDENT_GUIDE.png" => include_bytes!("../assets/light/VIEW_INDENT_GUIDE.png"),
            "light/VIEW_MONITORING.png" => include_bytes!("../assets/light/VIEW_MONITORING.png"),
            "light/VIEW_SYNSCROLLH.png" => include_bytes!("../assets/light/VIEW_SYNSCROLLH.png"),
            "light/VIEW_SYNSCROLLV.png" => include_bytes!("../assets/light/VIEW_SYNSCROLLV.png"),
            "light/VIEW_WRAP.png" => include_bytes!("../assets/light/VIEW_WRAP.png"),
            "light/VIEW_ZOOMIN.png" => include_bytes!("../assets/light/VIEW_ZOOMIN.png"),
            "light/VIEW_ZOOMOUT.png" => include_bytes!("../assets/light/VIEW_ZOOMOUT.png"),
            "dark/fb_root_open.ico" => include_bytes!("../assets/dark/fb_root_open.ico"),
            "dark/fb_root_close.ico" => include_bytes!("../assets/dark/fb_root_close.ico"),
            "dark/outline_leaf.ico" => include_bytes!("../assets/dark/outline_leaf.ico"),
            "dark/outline_node.ico" => include_bytes!("../assets/dark/outline_node.ico"),
            "dark/project_file.ico" => include_bytes!("../assets/dark/project_file.ico"),
            "dark/project_file_invalid.ico" => include_bytes!("../assets/dark/project_file_invalid.ico"),
            "dark/project_folder_close.ico" => include_bytes!("../assets/dark/project_folder_close.ico"),
            "dark/project_folder_open.ico" => include_bytes!("../assets/dark/project_folder_open.ico"),
            "dark/project_root.ico" => include_bytes!("../assets/dark/project_root.ico"),
            "dark/project_work_space.ico" => include_bytes!("../assets/dark/project_work_space.ico"),
            "dark/project_work_space_dirty.ico" => include_bytes!("../assets/dark/project_work_space_dirty.ico"),
            "light/fb_root_open.ico" => include_bytes!("../assets/light/fb_root_open.ico"),
            "light/fb_root_close.ico" => include_bytes!("../assets/light/fb_root_close.ico"),
            "light/outline_leaf.ico" => include_bytes!("../assets/light/outline_leaf.ico"),
            "light/outline_node.ico" => include_bytes!("../assets/light/outline_node.ico"),
            "light/project_file.ico" => include_bytes!("../assets/light/project_file.ico"),
            "light/project_file_invalid.ico" => include_bytes!("../assets/light/project_file_invalid.ico"),
            "light/project_folder_close.ico" => include_bytes!("../assets/light/project_folder_close.ico"),
            "light/project_folder_open.ico" => include_bytes!("../assets/light/project_folder_open.ico"),
            "light/project_root.ico" => include_bytes!("../assets/light/project_root.ico"),
            "light/project_work_space.ico" => include_bytes!("../assets/light/project_work_space.ico"),
            "light/project_work_space_dirty.ico" => include_bytes!("../assets/light/project_work_space_dirty.ico"),
            _ => return AllAssets.load(path),
        };
        Ok(Some(Cow::Borrowed(data)))
    }
    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        AllAssets.list(path)
    }
}
