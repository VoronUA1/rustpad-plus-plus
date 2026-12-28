# Rustpad++ user guide

## Recover work

The primary editor instance keeps its session in `backup/session.json` under the profile directory. Open **? → Debug Info** to locate the profile. The default profile uses the platform configuration directory. A custom `RUSTPAD_CONFIG_DIR` overrides it.

Both **Remember current session for next launch** and **Enable session snapshot and periodic backup** are enabled initially. While documents change, the editor writes a snapshot every seven seconds. Exiting writes a final snapshot, including any changes since the last timer tick. Opening the editor again restores the tabs and active selection.

The snapshot contains unsaved text in plain text. Use a private profile location. A snapshot is a recovery copy. Use **File → Save** to update a document on disk. Closing a single modified tab still asks whether to save it. Discarding a tab removes it from the next snapshot.

Only one running instance owns the session lock for a profile. By default, subsequent launches forward their file paths and cursor options to the primary window. If that window cannot accept the request, a separate window opens. Other instances prompt for unsaved documents on exit. If a session write fails, the primary window stays open. If another process has edited the file, use Save As to preserve both versions.

## Back up a saved file

Under **Settings → Preferences → Backup**, select a backup mode. Simple backup stores the previous file with a `.bak` suffix. Verbose backup includes a timestamp. A custom backup directory can keep those files together. The default mode is None.

## Edit and search

Use Ctrl+F to find, Ctrl+H to replace and Ctrl+Shift+F to search files. Search results open at the matching line. Use the Language menu to switch syntax highlighting. A cloned view shares the text while keeping a separate cursor. Hold Ctrl and tap Tab to preview open documents in order of recent use. Shift reverses the direction. Release Ctrl to switch or press Escape to cancel. Disable MRU behaviour in Preferences to follow tab order. Press F10 to open the menu if it is hidden.

## Keyboard and mouse

Hold Ctrl while scrolling over the editor to zoom with a mouse wheel or two fingers on a touchpad. Pinching also zooms on devices that report pinch gestures. Ctrl and the keypad plus or minus keys do the same. Ctrl and keypad divide restores the default size. The View menu can synchronize zoom between panes. Shift and the wheel scroll horizontally.

Hold the right mouse button and scroll over the editor to cycle through documents. Release the button to select the highlighted document.

Over the tab strip, Ctrl and the wheel cycle through tabs. Add Shift to jump to the first or last tab. Shift and the wheel move the current tab. When tabs are locked, this selects an adjacent tab and stops at the ends.

Use Alt+Shift and the arrow keys to select a rectangle. Typing replaces the selected columns across lines.

Press Insert or click INS on the status bar to toggle overtype mode. Ctrl+Up and Ctrl+Down scroll one line. Ctrl+[ and Ctrl+] move between paragraphs. Add Shift to select the intervening text.

Ctrl+D duplicates a selection or the current line. Ctrl+L cuts the line, Ctrl+Shift+X copies it and Ctrl+Shift+L deletes it. Ctrl+T swaps the current line with the one above. Ctrl+Shift+Backspace and Ctrl+Shift+Delete delete to the start or end of the line.

## Customize appearance

Choose the interface language under **Settings → Preferences → General → Localization**. The menu and dialog labels update immediately. Close Preferences to keep the selection or press Escape to cancel. Untranslated labels use English.

Choose a preset in **Settings → Style Configurator**. The first two entries are Default (stylers.xml) and VS2019-Dark. Existing profiles retain their selected preset. Select Default Style to change general foreground, background, typeface and size. Select a language to adjust token colors. Save & Close keeps the preview. Cancel restores the previous configuration. Use the Dark Mode page for the application frame.

## Configuration

The editor writes `preferences.json` in the profile directory. Close all editor windows before changing it externally. The [schema](schemas/settings.schema.json) describes the stored values.

## Launch options

Open a file at a specific location with `rustpad-plus-plus -n10 -c4 example.rs`. Lines and character columns start at one. The `-p` option uses a zero-based byte position. Use `--` before file names that begin with a dash.

| Option | Effect |
| --- | --- |
| `-ro` | Open supplied files read-only |
| `-monitor` | Follow changes to clean files |
| `-lrust` | Set the language for the supplied files to Rust |
| `-openSession path` | Load paths from a session file |
| `-notabbar` | Hide the tab bar in this window |
| `-nosession` or `-multiInst` | Run independently of the saved session |

## Search scope

Use In selection to restrict a search to the original selection. Replace All in All Opened Documents edits writable buffers and skips read-only or monitored files. Review the changed documents before saving. Find in Files accepts space-separated wildcards, for example `*.rs *.toml`.

## Insert dates

Use **Settings → Preferences → Multi-Instance & Date** to choose a custom date format. The preview uses October 26, 1985 at 16:24:42. Inserting a date uses the current local time. Select the reverse-order option to put the date first in the short and long formats. That setting leaves the custom format unchanged.

| Pattern | Preview |
| --- | --- |
| `yyyy-MM-dd HH:mm:ss` | 1985-10-26 16:24:42 |
| `H:m d/M/yyyy` | 16:24 26/10/1985 |
| `ddd 'at' hh:mm t` | Sat at 04:24 P |

## Keyboard controls in Preferences

Use Up, Down, Home and End to move through the preference pages while a text field is inactive. In an open drop-down list, use the arrow keys or type the first letter of an item. Press Enter to choose the highlighted item or Escape to dismiss the list. Press Escape again to cancel the dialog.

## Windows and saved sessions

In **Settings → Preferences → Multi-Instance & Date**, select the behavior for other launches. The default reuses the primary window. **Always in multi-instance mode** opens another window while leaving the primary window in charge of draft recovery. The panel checkboxes control which previously open sidebar can appear in independent windows. The editor remembers the last open sidebar when the main window exits.

**Open session in a new instance** opens a saved file list in a separate window when the current window already contains documents. An empty window loads the list directly. On exit, this mode updates the list of saved files and the active file in a simple XML session created by Rustpad++. JSON sessions store paths only. Relative paths are resolved from the session file's parent directory.

A linked session records file paths. Draft text stays in the primary profile. An independent window prompts for unsaved documents before exit. Sessions with missing files, additional XML metadata or unreadable documents are opened without automatic rewriting. If another program changes a linked session on disk, use **File → Save Session** to create a separate copy.

## Print

**File → Print** uses the current editor text, including unsaved changes. On Windows the native dialog offers a page range and an option to print the selection when present. **Print Now** sends the selection or document to the default printer immediately.

Under **Settings → Preferences → Print**, choose line numbers, form feed page breaks and margins in millimeters. Select a header or footer field before using **Add**. The available variables are the full path, file name, directory, page number, short or long date and time. The six fields have independent text. Header and footer fonts, sizes and bold or italic styles are configured separately.

Windows uses Windows PowerShell and the system print service. Text and options pass through an input pipe. The body uses one foreground and background pair from the selected mode. Syntax token colors are not reproduced. macOS and Linux use the CUPS `lp` command and a default printer with plain text support. The CUPS path uses A4 text layout with line numbers and headers or footers. It does not apply color or font styles.
