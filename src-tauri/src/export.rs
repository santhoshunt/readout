use std::sync::mpsc;
use std::time::Duration;

use tauri::WebviewWindow;

use crate::error::{AppError, AppResult};

type Done = Result<(), String>;

fn io(message: impl Into<String>) -> AppError {
    AppError::Io(std::io::Error::other(message.into()))
}

/// Saves the page on screen as a PDF without the print dialog, through WebView2's PrintToPdf.
/// The front end hides the app chrome and switches to the light theme before calling this,
/// the same print stylesheet that window.print() uses.
#[tauri::command]
pub async fn print_pdf(window: WebviewWindow, dest: String) -> AppResult<()> {
    if !dest.to_lowercase().ends_with(".pdf") {
        return Err(AppError::ReadOnly("PDF exports are saved as .pdf files.".into()));
    }
    let (tx, rx) = mpsc::channel::<Done>();
    window
        .with_webview(move |wv| {
            if let Err(e) = start(wv, &dest, tx.clone()) {
                let _ = tx.send(Err(format!("{e}")));
            }
        })
        .map_err(|e| io(e.to_string()))?;
    // PrintToPdf reports back on the WebView thread; wait for it off the async runtime.
    let done = tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(120)))
        .await
        .map_err(|e| io(e.to_string()))?
        .map_err(|_| io("Timed out while writing the PDF."))?;
    done.map_err(io)
}

#[cfg(windows)]
fn start(wv: tauri::webview::PlatformWebview, path: &str, tx: mpsc::Sender<Done>) -> windows::core::Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_7, ICoreWebView2Environment6};
    use webview2_com::PrintToPdfCompletedHandler;
    use windows::core::{HSTRING, Interface};

    unsafe {
        let core7: ICoreWebView2_7 = wv.controller().CoreWebView2()?.cast()?;
        let env6: ICoreWebView2Environment6 = wv.environment().cast()?;
        let settings = env6.CreatePrintSettings()?;
        // Backgrounds keep code blocks, tables and alerts shaded; the header and footer would show the app's internal URL.
        settings.SetShouldPrintBackgrounds(true)?;
        settings.SetShouldPrintHeaderAndFooter(false)?;
        let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, ok| {
            let _ = tx.send(match result {
                Err(e) => Err(format!("{e}")),
                Ok(()) if !ok => Err("WebView2 could not write the PDF. Check that the folder is writable and the file isn't open.".into()),
                Ok(()) => Ok(()),
            });
            Ok(())
        }));
        core7.PrintToPdf(&HSTRING::from(path), &settings, &handler)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn start(_wv: tauri::webview::PlatformWebview, _path: &str, _tx: mpsc::Sender<Done>) -> Result<(), String> {
    Err("Saving a PDF directly works on Windows only. Use Print instead.".into())
}
