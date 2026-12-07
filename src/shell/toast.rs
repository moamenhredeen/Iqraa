//! Windows toast notifications.

/// Shows a toast; clicking it opens the main window. Errors are only logged
/// (e.g. app id not registered on a dev machine).
#[cfg(windows)]
pub fn show(title: &str, body: &str) {
    use super::{AUMID, ShellEvent, send};

    let result = tauri_winrt_notification::Toast::new(AUMID)
        .title(title)
        .text1(body)
        .on_activated(|_| {
            send(ShellEvent::ShowWindow);
            Ok(())
        })
        .show();
    if let Err(e) = result {
        tracing::warn!(error = %e, "could not show toast (run scripts/dev-register.ps1 on dev machines)");
    }
}

#[cfg(not(windows))]
pub fn show(_title: &str, _body: &str) {}
