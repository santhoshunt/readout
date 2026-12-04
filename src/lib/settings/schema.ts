export type SettingKind = 'select' | 'text' | 'toggle' | 'number' | 'folders' | 'button' | 'info' | 'width'
/** `group` is the sub-heading inside a section. */
export type SettingDef = { id: string; section: string; group: string; label: string; help?: string; keywords: string[]; kind: SettingKind }

export const sections = ['General', 'Appearance', 'Reading', 'Files and folders', 'Editing', 'Updates', 'Shortcuts', 'About']

/** Width presets for the text column, in pixels. Full is the fit-to-window toggle. */
export const widthPresets = [
  { label: 'Narrow', width: 720 },
  { label: 'Medium', width: 860 },
  { label: 'Wide', width: 1200 },
]

export const schema: SettingDef[] = [
  { id: 'showExplorer', section: 'General', group: 'Panels', label: 'Show the explorer', help: 'Ctrl+B also toggles it. Drag its edge to resize.', keywords: ['sidebar', 'files', 'tree', 'panel', 'collapse'], kind: 'toggle' },
  { id: 'showOutline', section: 'General', group: 'Panels', label: 'Show the outline', help: 'Headings of the current file, on the right. Ctrl+Alt+B toggles it.', keywords: ['toc', 'headings', 'contents', 'panel', 'collapse'], kind: 'toggle' },
  { id: 'theme', section: 'Appearance', group: 'Theme', label: 'Theme', help: 'Follow Windows matches the Windows light or dark setting.', keywords: ['dark', 'light', 'system', 'mode'], kind: 'select' },
  { id: 'colors', section: 'Appearance', group: 'Theme', label: 'Element colors', help: 'Pick a color for each heading level, link, code block and more.', keywords: ['color', 'colour', 'heading', 'link', 'code', 'theme', 'palette'], kind: 'button' },
  { id: 'fontFamily', section: 'Reading', group: 'Text', label: 'Font', help: 'Any installed font name.', keywords: ['font', 'typeface', 'family'], kind: 'text' },
  { id: 'fontSize', section: 'Reading', group: 'Text', label: 'Font size', help: 'Ctrl+= and Ctrl+- change it, Ctrl+0 resets to 15.', keywords: ['size', 'zoom', 'text', 'bigger', 'smaller'], kind: 'number' },
  { id: 'fitWidth', section: 'Reading', group: 'Column width', label: 'Fit text to the window', help: 'The text uses the full width of the window. Ctrl+Alt+W toggles it.', keywords: ['width', 'wide', 'full', 'monitor', 'fit', 'window', 'viewport', 'maximum'], kind: 'toggle' },
  { id: 'maxWidth', section: 'Reading', group: 'Column width', label: 'Column width', help: 'Maximum width of the text column when it does not fit the window.', keywords: ['width', 'column', 'wide', 'narrow', 'preset'], kind: 'width' },
  { id: 'followMode', section: 'Reading', group: 'Behaviour', label: 'Follow mode', help: 'Scroll to the end when a file changes, like tail -f. Ctrl+Alt+F toggles it.', keywords: ['tail', 'follow', 'bottom', 'scroll', 'live'], kind: 'toggle' },
  { id: 'watchFolders', section: 'Files and folders', group: 'Watching', label: 'Watched folders', help: 'New and changed Markdown files here get badges in the explorer.', keywords: ['watch', 'agent', 'badge', 'new', 'changed', 'monitor'], kind: 'folders' },
  { id: 'excludeFolders', section: 'Files and folders', group: 'Watching', label: 'Skip folders named', help: 'Comma separated. Applies to watching, quick open, search and the tasks panel.', keywords: ['exclude', 'ignore', 'node_modules', 'skip'], kind: 'text' },
  { id: 'allowEdits', section: 'Editing', group: 'In Readout', label: 'Allow editing', help: 'Task checkboxes save to the file, and F2 opens the split source editor. Turn off to keep Readout read-only.', keywords: ['edit', 'checkbox', 'task', 'write', 'read-only', 'f2', 'source'], kind: 'toggle' },
  { id: 'editorPreset', section: 'Editing', group: 'Open in editor', label: 'F4 opens the file in', help: 'Clickable file paths in documents use the same command.', keywords: ['editor', 'cursor', 'vs code', 'code', 'f4', 'edit'], kind: 'select' },
  { id: 'editorCommand', section: 'Editing', group: 'Open in editor', label: 'Command template', help: 'Placeholders: {file}, {line}, {folder}.', keywords: ['editor', 'command', 'line', 'goto'], kind: 'text' },
  { id: 'autoUpdate', section: 'Updates', group: 'Updates', label: 'Check for updates automatically', help: 'Off by default. When on, Readout asks github.com once a day whether a newer release exists, and asks you before installing. Nothing else is sent.', keywords: ['update', 'upgrade', 'version', 'auto', 'network', 'privacy'], kind: 'toggle' },
  { id: 'checkNow', section: 'Updates', group: 'Updates', label: 'Check for updates now', keywords: ['update', 'upgrade', 'version', 'new'], kind: 'button' },
  { id: 'about', section: 'About', group: 'Readout', label: 'Version', help: 'MIT licensed. github.com/santhoshunt/readout', keywords: ['version', 'about', 'license'], kind: 'info' },
]

/** Case-insensitive, in-order match against the label and keywords. */
export function matches(def: SettingDef, query: string) {
  const q = query.trim().toLowerCase()
  if (!q) return true
  return [def.label, def.section, def.group, ...def.keywords].some((t) => t.toLowerCase().includes(q))
}

/** The settings of one section, in order, with the group sub-heading they start under. */
export function grouped(section: string) {
  const out: { group: string; defs: SettingDef[] }[] = []
  for (const d of schema.filter((x) => x.section === section)) {
    const last = out[out.length - 1]
    if (last && last.group === d.group) last.defs.push(d)
    else out.push({ group: d.group, defs: [d] })
  }
  return out
}
