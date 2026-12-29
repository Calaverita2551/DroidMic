//! Los mismos colores que la app de Android, en oscuro y en claro.

use eframe::egui::{self, Color32};

pub const SYSTEM: u8 = 0;
pub const DARK: u8 = 1;
pub const LIGHT: u8 = 2;

#[derive(Clone, Copy)]
pub struct Palette {
    pub light: bool,
    pub green: Color32,
    pub red: Color32,
    pub gray: Color32,
    pub amber: Color32,
    pub bg: Color32,
    pub card: Color32,
    pub field: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub border: Color32,
    pub off: Color32,
}

impl Palette {
    pub fn new(light: bool) -> Self {
        let pick = |dark: [u8; 3], clear: [u8; 3]| {
            let [r, g, b] = if light { clear } else { dark };
            Color32::from_rgb(r, g, b)
        };
        Self {
            light,
            green: pick([28, 122, 80], [52, 199, 89]),
            red: Color32::from_rgb(225, 30, 45),
            gray: pick([78, 88, 99], [138, 146, 158]),
            amber: Color32::from_rgb(240, 180, 60),
            bg: pick([15, 18, 22], [242, 242, 247]),
            card: pick([26, 31, 37], [255, 255, 255]),
            field: pick([37, 44, 52], [234, 236, 241]),
            text: pick([255, 255, 255], [22, 26, 31]),
            muted: pick([151, 162, 174], [100, 109, 120]),
            border: pick([52, 61, 70], [214, 218, 225]),
            off: pick([78, 88, 99], [198, 202, 209]),
        }
    }

    /// Ajusta los controles propios de egui (campo de texto, selección).
    pub fn visuals(&self) -> egui::Visuals {
        let mut v = if self.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        v.override_text_color = Some(self.text);
        v.panel_fill = self.bg;
        v.extreme_bg_color = self.field;
        v.selection.bg_fill = self.green.gamma_multiply(0.5);
        v.selection.stroke.color = self.green;
        v
    }
}

/// `true` si Windows está configurado con apps en tema claro.
#[cfg(windows)]
pub fn system_is_light() -> bool {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let name = wide("AppsUseLightTheme");
    let mut value: u32 = 0;
    let mut size: u32 = 4;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        )
    };
    status == 0 && value != 0
}

#[cfg(not(windows))]
pub fn system_is_light() -> bool {
    false
}
