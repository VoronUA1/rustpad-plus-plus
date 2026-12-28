use gpui_kit::{AssetSource, SharedString, assets::AllAssets};
use std::borrow::Cow;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        let data: &'static [u8] = match path {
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
            _ => return AllAssets.load(path),
        };
        Ok(Some(Cow::Borrowed(data)))
    }
    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        AllAssets.list(path)
    }
}
