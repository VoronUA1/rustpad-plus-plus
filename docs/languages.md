# Languages

Rustpad++ identifies a document from its extension. Choose a different language from the Language menu or set the initial language in **Settings → Preferences → New Document**.

Language entries and comment delimiters are stored in [languages.json](../assets/languages.json). [completion.json](../assets/completion.json) contains vocabulary and call signatures. Syntax highlighting depends on the installed editor engine's bundled grammars. Some menu entries have no dedicated grammar.

Use **Settings → Style Configurator** to choose the editor palette and adjust language colors. Use the style import command to load global colors from a style XML file.

## User-defined languages

Markdown definitions for light and dark mode are bundled with the application. Opening a file with the extension `md` or `markdown` selects the definition for the active theme.

Choose **Language → User Defined Language → Define your language...**. Use **Create new...** for a blank language or **Save as...** to copy the current definition. Enter extensions separated by spaces, such as `logic lg`. The unnamed User-Defined entry is a scratch definition and lasts for the current session.

- **Folder & Default** sets the default style and the opening, middle and closing tokens for code and comment folds.
- **Keywords Lists** contains eight groups. Prefix mode also matches longer words starting with an entry.
- **Comment & Number** sets line and block comments, numeric prefixes, suffixes and decimal separators.
- **Operators & Delimiters** defines operators and eight sets of opening, escape and closing sequences. Use **Styler** to choose colors, text emphasis and nesting rules. Font names and sizes are preserved in XML. The editor uses its document font for individual tokens.

Use Ctrl+Tab to switch pages, Tab to move between fields and Escape to dismiss the current dialog. Dock keeps the editor visible alongside the language definition. Closing the language editor saves named definitions. Select the language from the Language menu to apply it to an open file.

**Import...** reads one or more UserLang definitions from XML. **Export...** writes the selected named definition. Rustpad++ also reads `userDefineLang.xml` and XML files in the `userDefineLangs` directory at startup. Edits and removals are stored in `rustpad-languages.xml` in the profile directory. Original files remain unchanged.
