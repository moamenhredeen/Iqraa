//! Single instance per user session (Windows): a named mutex marks the running
//! instance; a named event lets a second launch ask it to show its window.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    /// This process is the only instance and should start normally.
    Primary,
    /// Another instance runs and was asked to show itself; exit now.
    Secondary,
}

#[cfg(windows)]
pub fn claim() -> Claim {
    use std::time::Duration;

    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

    use super::{ShellEvent, send};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }
    let mutex_name = wide("Local\\Iqraa.Reader.Instance");
    let event_name = wide("Local\\Iqraa.Reader.Show");

    // SAFETY: plain Win32 calls with valid NUL-terminated names; handles are
    // either closed here or intentionally kept open for the process lifetime.
    unsafe {
        let mutex = CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr());
        if mutex.is_null() {
            tracing::warn!("could not create instance mutex; continuing as primary");
            return Claim::Primary;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            // We were launched by the user, so we may pass on the right to
            // take the foreground to the running instance.
            AllowSetForegroundWindow(ASFW_ANY);
            // The primary may still be starting: retry briefly.
            for _ in 0..10 {
                let event = OpenEventW(EVENT_MODIFY_STATE, 0, event_name.as_ptr());
                if !event.is_null() {
                    SetEvent(event);
                    CloseHandle(event);
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            return Claim::Secondary;
        }

        // Primary: auto-reset event, watched by a thread for the process lifetime.
        let event = CreateEventW(std::ptr::null(), 0, 0, event_name.as_ptr());
        if event.is_null() {
            tracing::warn!("could not create show event; second launches cannot hand over");
            return Claim::Primary;
        }
        let event = event as usize; // HANDLE is a raw pointer; move it as an integer
        std::thread::Builder::new()
            .name("iqraa-instance".into())
            .spawn(move || {
                while WaitForSingleObject(event as _, INFINITE) == WAIT_OBJECT_0 {
                    send(ShellEvent::ShowWindow);
                }
            })
            .ok();
        // `mutex` stays open until the process exits (released by the OS, also on crash).
        Claim::Primary
    }
}

#[cfg(not(windows))]
pub fn claim() -> Claim {
    Claim::Primary
}
