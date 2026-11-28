//! Tray icon Bel Sekolah.
//!
//! Menu: Buka, Bunyikan Sekarang, Jeda Hari Ini, Keluar.
//! Tooltip menampilkan bel berikutnya. Aksi klik menu langsung dijalankan lewat
//! `MenuEvent::set_event_handler` agar tetap responsif walaupun window di-tray.

use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem},
};

#[derive(Clone, Copy)]
pub enum TrayAction {
    Open,
    Ring,
    PauseToday,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    pause_item: CheckMenuItem,
    last_tooltip: String,
}

impl Tray {
    pub fn new(
        ctx: egui::Context,
        on_action: Box<dyn Fn(TrayAction) + Send + Sync + 'static>,
    ) -> Result<Self, String> {
        let menu = Menu::new();
        let open = MenuItem::new("Buka", true, None);
        let ring = MenuItem::new("Bunyikan Sekarang", true, None);
        let pause = CheckMenuItem::new("Jeda Hari Ini", true, false, None);
        let quit = MenuItem::new("Keluar", true, None);
        menu.append(&open).map_err(|e| e.to_string())?;
        menu.append(&ring).map_err(|e| e.to_string())?;
        menu.append(&pause).map_err(|e| e.to_string())?;
        menu.append(&quit).map_err(|e| e.to_string())?;

        let open_id = open.id().clone();
        let ring_id = ring.id().clone();
        let pause_id = pause.id().clone();
        let quit_id = quit.id().clone();

        let icon = Icon::from_rgba(bell_icon_rgba(), 32, 32).map_err(|e| e.to_string())?;
        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Bel Sekolah")
            .with_icon(icon)
            .build()
            .map_err(|e| e.to_string())?;

        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let id = event.id();
            let action = if id == &open_id {
                Some(TrayAction::Open)
            } else if id == &ring_id {
                Some(TrayAction::Ring)
            } else if id == &pause_id {
                Some(TrayAction::PauseToday)
            } else if id == &quit_id {
                Some(TrayAction::Quit)
            } else {
                None
            };
            if let Some(action) = action {
                on_action(action);
                ctx.request_repaint();
            }
        }));

        Ok(Self {
            icon: tray_icon,
            pause_item: pause,
            last_tooltip: String::new(),
        })
    }

    /// Sinkronkan tanda centang "Jeda Hari Ini" di menu tray dengan status aplikasi.
    pub fn set_paused(&self, paused: bool) {
        if self.pause_item.is_checked() != paused {
            self.pause_item.set_checked(paused);
        }
    }

    /// Tooltip hanya ditulis ulang kalau teksnya berubah (hemat panggilan Win32).
    pub fn set_tooltip(&mut self, text: &str) {
        if text == self.last_tooltip {
            return;
        }
        if self.icon.set_tooltip(Some(text)).is_ok() {
            self.last_tooltip = text.to_string();
        }
    }
}

/// Ikon system tray 32x32 RGBA dari `assets/icon_32.rgba` (selaras dengan ikon aplikasi).
fn bell_icon_rgba() -> Vec<u8> {
    include_bytes!("../assets/icon_32.rgba").to_vec()
}
