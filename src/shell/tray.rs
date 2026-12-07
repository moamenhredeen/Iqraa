//! System tray icon with menu (Windows).

#[cfg(windows)]
mod imp {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    use crate::shell::{ICON_RGBA, ICON_SIZE, ShellEvent, send};

    const OPEN: &str = "open";
    const FETCH: &str = "fetch";
    const QUIT: &str = "quit";

    /// Keeps the tray icon alive; dropping it removes the icon.
    pub struct Tray(TrayIcon);

    impl Tray {
        /// Creates the tray icon. Must run on the main (event loop) thread.
        pub fn create() -> Option<Self> {
            let menu = Menu::new();
            let items = (
                MenuItem::with_id(OPEN, "Open Iqraa", true, None),
                MenuItem::with_id(FETCH, "Fetch all now", true, None),
                PredefinedMenuItem::separator(),
                MenuItem::with_id(QUIT, "Quit", true, None),
            );
            if let Err(e) = menu.append_items(&[&items.0, &items.1, &items.2, &items.3]) {
                tracing::error!(error = %e, "could not build tray menu");
                return None;
            }
            let icon = Icon::from_rgba(ICON_RGBA.to_vec(), ICON_SIZE, ICON_SIZE).ok()?;

            TrayIconEvent::set_event_handler(Some(|event| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } =
                    event
                {
                    send(ShellEvent::ShowWindow);
                }
            }));
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(|event: MenuEvent| match event.id.as_ref() {
                OPEN => send(ShellEvent::ShowWindow),
                FETCH => send(ShellEvent::FetchAll),
                QUIT => send(ShellEvent::Quit),
                _ => {}
            })));

            match TrayIconBuilder::new()
                .with_icon(icon)
                .with_tooltip("Iqraa")
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .build()
            {
                Ok(tray) => Some(Self(tray)),
                Err(e) => {
                    tracing::error!(error = %e, "could not create tray icon");
                    None
                }
            }
        }

        pub fn set_tooltip(&self, text: &str) {
            if let Err(e) = self.0.set_tooltip(Some(text)) {
                tracing::warn!(error = %e, "could not update tray tooltip");
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    /// No tray on this platform.
    pub struct Tray;

    impl Tray {
        pub fn create() -> Option<Self> {
            None
        }

        pub fn set_tooltip(&self, _text: &str) {}
    }
}

pub use imp::Tray;
