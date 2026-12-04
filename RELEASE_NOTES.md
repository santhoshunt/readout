Readout 0.3.0 adds split view, a tab switcher, a tasks panel, presentation mode, direct PDF export and text that can fill a wide monitor.

## New

- **Fit text to the window.** Settings, Reading, Column width has Narrow, Medium, Wide and Full presets and a slider. Full makes the text use the whole window; Ctrl+Alt+W toggles it.
- **Split view.** Ctrl+\ shows the last used tab beside the current one. Right-click a tab and choose "Open in split view" to pick one. Clicking the right-hand tab swaps the two sides.
- **Tab switcher.** Hold Ctrl and press Tab to step through tabs in the order you last used them; release Ctrl to open one.
- **Same-name files told apart.** Two tabs called `plan.md` show their parent folder after the name.
- **Tab menu.** Right-click a tab to close it, close the others or the tabs to its left or right, pin it, copy its path, reveal it in File Explorer, show it in the explorer panel, open it in your editor, bookmark it or open it in split view. Pinned tabs show a pin icon.
- **Settings button.** The gear at the top right of the tab bar opens Settings (Ctrl+, still works).
- **Watch from the explorer.** The eye switch next to an explorer folder watches it for changes.
- **Quick open** highlights the matched letters, and has three new prefixes: `?` searches the text of every file, `%` lists open tabs and `*` lists bookmarks. Ctrl+D bookmarks the current file.
- **Tasks panel.** The TASKS tab in the left panel (Ctrl+Shift+K) lists every unticked `- [ ]` task in your open and watched folders. Tick one to save it to the file, or click it to open the file at that line.
- **Export as PDF** (Ctrl+Alt+E) saves a PDF straight to a file, without the print dialog.
- **Save diagrams.** Click a Mermaid or Graphviz diagram, then Save SVG or Save PNG.
- **Heading links.** Hover a heading and click `#` to copy a Markdown link to it.
- **Reading progress.** A thin bar at the top of the document, and how far through and how many minutes are left in the status bar.
- **Presentation mode** (F11) shows the document full screen as slides, split at each horizontal rule (`---`), or at each level 1 and 2 heading when the document has none. Arrow keys move, Esc leaves.

## Changed

- Settings are regrouped into General, Appearance, Reading, Files and folders, Editing, Updates, Shortcuts and About, with a sub-heading for each group.
- Ctrl+Tab and Ctrl+Shift+Tab open the tab switcher instead of moving one tab along the strip.
- "Print or save as PDF" is now "Print"; Export as PDF saves the file directly.

## Install

Download `Readout_0.3.0_x64-setup.exe` below and run it. It installs for the current user without admin rights. The installer isn't code-signed yet, so Windows SmartScreen may show "Windows protected your PC". Choose More info, then Run anyway.
