use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::error::{AppError, AppResult};
use crate::render::{PLAIN_TEXT_LIMIT, read_text};
use crate::seen;
use crate::workspace::{normalize, path_key};

/// The last write Readout made to each file, as (mtime, length). The watcher compares events
/// against it so the app's own saves don't reload the tab or show up as "changed".
pub struct OwnWrites(pub Mutex<HashMap<String, (u64, u64)>>);

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SourceFile {
    pub text: String,
    pub mtime_ms: u64,
    pub crlf: bool,
    pub lossy: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SavedFile {
    pub mtime_ms: u64,
}

pub fn is_own_write(app: &AppHandle, path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let now = (seen::mtime_ms(&meta), meta.len());
    app.state::<OwnWrites>()
        .0
        .lock()
        .unwrap()
        .get(&path_key(path))
        == Some(&now)
}

fn mtime_of(path: &Path) -> u64 {
    std::fs::metadata(path)
        .map(|m| seen::mtime_ms(&m))
        .unwrap_or(0)
}

fn check_writable(app: &AppHandle, text: &str, lossy: bool) -> AppResult<()> {
    if !crate::settings::current(app).editing.allow_edits {
        return Err(AppError::ReadOnly(
            "Editing is switched off in Settings.".into(),
        ));
    }
    if lossy {
        return Err(AppError::ReadOnly(
            "This file isn't UTF-8, so Readout won't write it.".into(),
        ));
    }
    if text.len() > PLAIN_TEXT_LIMIT {
        return Err(AppError::ReadOnly(
            "Files over 10 MB are read-only in Readout.".into(),
        ));
    }
    Ok(())
}

fn check_unchanged(path: &Path, base_mtime_ms: u64) -> AppResult<()> {
    if base_mtime_ms != 0 && mtime_of(path) != base_mtime_ms {
        return Err(AppError::Conflict(
            "The file changed on disk since Readout last read it.".into(),
        ));
    }
    Ok(())
}

/// Writes next to the file and renames over it, so a crash never leaves a half-written file.
fn write_atomic(app: &AppHandle, path: &Path, text: &str) -> AppResult<SavedFile> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.readout.tmp"));
    std::fs::write(&tmp, text)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    let meta = std::fs::metadata(path)?;
    let mtime_ms = seen::mtime_ms(&meta);
    app.state::<OwnWrites>()
        .0
        .lock()
        .unwrap()
        .insert(path_key(path), (mtime_ms, meta.len()));
    // Your own edit is, by definition, seen.
    let _ = seen::mark_seen(app.clone(), path.to_string_lossy().to_string());
    Ok(SavedFile { mtime_ms })
}

/// Editors work in "\n"; files that used CRLF get it back on save.
fn with_line_endings(text: &str, crlf: bool) -> String {
    let lf = text.replace("\r\n", "\n");
    if crlf { lf.replace('\n', "\r\n") } else { lf }
}

#[tauri::command]
pub fn read_source(path: String) -> AppResult<SourceFile> {
    let p = normalize(Path::new(&path));
    let (text, lossy) = read_text(&p)?;
    Ok(SourceFile {
        crlf: text.contains("\r\n"),
        mtime_ms: mtime_of(&p),
        text,
        lossy,
    })
}

#[tauri::command]
pub fn save_file(
    app: AppHandle,
    path: String,
    text: String,
    base_mtime_ms: u64,
    force: bool,
) -> AppResult<SavedFile> {
    let p = normalize(Path::new(&path));
    let (current, lossy) = read_text(&p)?;
    check_writable(&app, &current, lossy)?;
    if !force {
        check_unchanged(&p, base_mtime_ms)?;
    }
    write_atomic(
        &app,
        &p,
        &with_line_endings(&text, current.contains("\r\n")),
    )
}

/// Byte index of the space or x inside "[ ]" when `line` is a task list item, including tasks
/// inside block quotes and alerts ("> - [ ] ..."). None for anything else.
pub(crate) fn task_box(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut i = 0;
    loop {
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'>' {
            i += 1;
        } else {
            break;
        }
    }
    match bytes.get(i) {
        Some(b'-' | b'*' | b'+') => i += 1,
        Some(b'0'..=b'9') => {
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            match bytes.get(i) {
                Some(b'.' | b')') => i += 1,
                _ => return None,
            }
        }
        _ => return None,
    }
    let spaces = bytes[i..]
        .iter()
        .take_while(|&&b| b == b' ' || b == b'\t')
        .count();
    if spaces == 0 {
        return None;
    }
    i += spaces;
    match bytes.get(i..i + 3) {
        Some([b'[', b' ' | b'x' | b'X', b']']) => Some(i + 1),
        _ => None,
    }
}

#[tauri::command]
pub fn toggle_task(
    app: AppHandle,
    path: String,
    line: u32,
    checked: bool,
    base_mtime_ms: u64,
) -> AppResult<SavedFile> {
    let p = normalize(Path::new(&path));
    let (text, lossy) = read_text(&p)?;
    check_writable(&app, &text, lossy)?;
    check_unchanged(&p, base_mtime_ms)?;
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    let idx = (line as usize).checked_sub(1).filter(|&i| i < lines.len());
    let target = idx.and_then(|i| task_box(&lines[i]).map(|b| (i, b)));
    let Some((i, at)) = target else {
        return Err(AppError::Conflict(
            "That line no longer holds a task.".into(),
        ));
    };
    lines[i].replace_range(at..at + 1, if checked { "x" } else { " " });
    write_atomic(&app, &p, &lines.concat())
}

/// The file the user picked in the last export save dialog. Export writes accept only this path,
/// once, so a script in a document can't write files anywhere it likes.
pub struct ExportGrant(pub Mutex<Option<PathBuf>>);

const EXPORT_KINDS: [(&str, &str); 4] = [
    ("html", "Web page"),
    ("svg", "SVG image"),
    ("png", "PNG image"),
    ("pdf", "PDF document"),
];

/// Shows the save dialog for an export and remembers the chosen file. None when cancelled.
#[tauri::command]
pub async fn pick_export(
    app: AppHandle,
    title: String,
    default_path: String,
    ext: String,
) -> AppResult<Option<String>> {
    let Some((ext, name)) = EXPORT_KINDS.iter().find(|(e, _)| *e == ext) else {
        return Err(AppError::ReadOnly("Unknown export type.".into()));
    };
    let suggested = Path::new(&default_path);
    let mut dialog = app.dialog().file().set_title(title).add_filter(*name, &[*ext]);
    if let Some(dir) = suggested.parent().filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    if let Some(file) = suggested.file_name() {
        dialog = dialog.set_file_name(file.to_string_lossy());
    }
    // An async command runs off the main thread, so blocking here doesn't freeze the window.
    let picked = dialog.blocking_save_file().and_then(|p| p.into_path().ok());
    *app.state::<ExportGrant>().0.lock().unwrap() = picked.clone();
    Ok(picked.map(|p| p.to_string_lossy().to_string()))
}

/// Ok when `dest` is the granted file and has one of `exts`.
pub(crate) fn check_grant(granted: Option<PathBuf>, dest: &str, exts: &[&str]) -> AppResult<PathBuf> {
    let refused = || AppError::ReadOnly("Exports are saved only to the file picked in the save dialog.".into());
    let granted = granted.ok_or_else(refused)?;
    if path_key(&granted) != path_key(Path::new(dest)) {
        return Err(refused());
    }
    let ext = granted
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !exts.contains(&ext.as_str()) {
        return Err(refused());
    }
    Ok(granted)
}

/// Uses up the grant: a second write to the same file needs a new pick.
pub(crate) fn take_grant(app: &AppHandle, dest: &str, exts: &[&str]) -> AppResult<PathBuf> {
    let granted = app.state::<ExportGrant>().0.lock().unwrap().take();
    check_grant(granted, dest, exts)
}

/// Writes an exported page or diagram to the .html or .svg file picked in the save dialog.
#[tauri::command]
pub fn write_export(app: AppHandle, dest: String, content: String) -> AppResult<()> {
    let path = take_grant(&app, &dest, &["html", "svg"])?;
    std::fs::write(path, content)?;
    Ok(())
}

/// Writes an exported diagram image to the .png file picked in the save dialog.
#[tauri::command]
pub fn write_export_bytes(app: AppHandle, dest: String, bytes: Vec<u8>) -> AppResult<()> {
    let path = take_grant(&app, &dest, &["png"])?;
    std::fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_box_finds_the_box_in_list_items_only() {
        assert_eq!(task_box("- [ ] a"), Some(3));
        assert_eq!(task_box("  * [x] a"), Some(5));
        assert_eq!(task_box("> - [X] quoted"), Some(5));
        assert_eq!(task_box("12) [ ] numbered"), Some(5));
        assert_eq!(task_box("- a [ ] b"), None);
        assert_eq!(task_box("-[ ] no space"), None);
        assert_eq!(task_box("plain text"), None);
    }

    #[test]
    fn with_line_endings_restores_crlf() {
        assert_eq!(with_line_endings("a\nb\n", true), "a\r\nb\r\n");
        assert_eq!(with_line_endings("a\r\nb\n", false), "a\nb\n");
    }

    #[test]
    fn check_grant_accepts_only_the_picked_file() {
        let picked = PathBuf::from(r"C:\Exports\plan.pdf");
        assert!(check_grant(Some(picked.clone()), r"C:\Exports\plan.pdf", &["pdf"]).is_ok());
        assert!(check_grant(Some(picked.clone()), r"c:\exports\PLAN.pdf", &["pdf"]).is_ok());
        assert!(check_grant(Some(picked.clone()), r"C:\Windows\evil.pdf", &["pdf"]).is_err());
        assert!(check_grant(Some(picked), r"C:\Exports\plan.pdf", &["html"]).is_err());
        assert!(check_grant(None, r"C:\Exports\plan.pdf", &["pdf"]).is_err());
    }
}
