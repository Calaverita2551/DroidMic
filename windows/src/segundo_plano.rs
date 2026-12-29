//! Icono junto al reloj de Windows y ocultar/mostrar la ventana.
//!
//! Con la ventana oculta, eframe deja de llamar a `update`, así que los clics
//! del icono se atienden aquí mismo y la ventana se muestra con Win32.

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IsIconic, SetForegroundWindow, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW,
};

pub struct SegundoPlano {
    hwnd: Option<isize>,
    // El icono desaparece si se destruye, por eso se guarda aquí.
    tray: Option<TrayIcon>,
    // Opciones del menú, para cambiarles el idioma.
    items: Option<(MenuItem, MenuItem)>,
    hidden: Arc<AtomicBool>,
    quitting: Arc<AtomicBool>,
}

impl SegundoPlano {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let hwnd = match cc.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => Some(h.hwnd.get()),
            _ => None,
        };
        let hidden = Arc::new(AtomicBool::new(false));
        let quitting = Arc::new(AtomicBool::new(false));
        let created = hwnd.and_then(|hwnd| {
            create_tray(hwnd, cc.egui_ctx.clone(), hidden.clone(), quitting.clone())
                .map_err(|e| eprintln!("Bandeja: {e:#}"))
                .ok()
        });
        let (tray, items) = match created {
            Some((tray, open, exit)) => (Some(tray), Some((open, exit))),
            None => (None, None),
        };
        Self {
            hwnd,
            tray,
            items,
            hidden,
            quitting,
        }
    }

    /// Icono, idioma del menú y color de la barra de título.
    pub fn apply(&self, light: bool, open: &str, exit: &str) {
        if let Some(tray) = &self.tray {
            if let Ok(icon) = icon(light) {
                let _ = tray.set_icon(Some(icon));
            }
        }
        if let Some((open_item, exit_item)) = &self.items {
            open_item.set_text(open);
            exit_item.set_text(exit);
        }
        if let Some(hwnd) = self.hwnd {
            let dark: i32 = i32::from(!light);
            // 20 = DWMWA_USE_IMMERSIVE_DARK_MODE
            unsafe {
                DwmSetWindowAttribute(hwnd as HWND, 20, (&dark as *const i32).cast(), 4);
            }
        }
    }

    pub fn available(&self) -> bool {
        self.tray.is_some()
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden.load(Ordering::SeqCst)
    }

    pub fn is_quitting(&self) -> bool {
        self.quitting.load(Ordering::SeqCst)
    }

    pub fn hide(&self) {
        if let (Some(hwnd), true) = (self.hwnd, self.available()) {
            self.hidden.store(true, Ordering::SeqCst);
            unsafe { ShowWindow(hwnd as HWND, SW_HIDE) };
        }
    }

    pub fn show(&self) {
        if let Some(hwnd) = self.hwnd {
            self.hidden.store(false, Ordering::SeqCst);
            show_window(hwnd);
        }
    }

    pub fn quit(&self, ctx: &egui::Context) {
        self.quitting.store(true, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn show_window(hwnd: isize) {
    let hwnd = hwnd as HWND;
    unsafe {
        let mode = if IsIconic(hwnd) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        ShowWindow(hwnd, mode);
        SetForegroundWindow(hwnd);
    }
}

fn create_tray(
    hwnd: isize,
    ctx: egui::Context,
    hidden: Arc<AtomicBool>,
    quitting: Arc<AtomicBool>,
) -> anyhow::Result<(TrayIcon, MenuItem, MenuItem)> {
    let menu = Menu::new();
    let open = MenuItem::new("Abrir DroidMic", true, None);
    let exit = MenuItem::new("Salir", true, None);
    menu.append(&open)?;
    menu.append(&exit)?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("DroidMic")
        .with_icon(icon(false)?)
        .build()?;

    let restore = move |ctx: &egui::Context| {
        hidden.store(false, Ordering::SeqCst);
        show_window(hwnd);
        ctx.request_repaint();
    };

    let click_restore = restore.clone();
    let click_ctx = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            click_restore(&click_ctx);
        }
    }));

    let open_id = open.id().clone();
    let exit_id = exit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == open_id {
            restore(&ctx);
        } else if event.id == exit_id {
            quitting.store(true, Ordering::SeqCst);
            restore(&ctx);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }));

    Ok((tray, open, exit))
}

// Logo del micrófono (píxeles RGBA de 32x32, ver carpeta assets).
fn icon(light: bool) -> anyhow::Result<Icon> {
    let pixels: &[u8] = if light {
        include_bytes!("../assets/icon32_light.rgba")
    } else {
        include_bytes!("../assets/icon32_dark.rgba")
    };
    Ok(Icon::from_rgba(pixels.to_vec(), 32, 32)?)
}
