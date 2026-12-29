//! Controles con el mismo aspecto que los del teléfono.

use crate::glass::Glass;
use crate::theme::Palette;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CursorIcon, FontFamily, FontId, Rect, Sense, Stroke,
};
use std::sync::Arc;

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

/// Usa la letra de Windows (Segoe UI) si está; si no, la de egui.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let load = |fonts: &mut egui::FontDefinitions, name: &str, file: &str| {
        let bytes = std::fs::read(format!(r"{windows}\Fonts\{file}")).ok()?;
        fonts
            .font_data
            .insert(name.to_owned(), egui::FontData::from_owned(bytes));
        Some(name.to_owned())
    };
    let normal = load(&mut fonts, "segoe", "segoeui.ttf");
    let strong = load(&mut fonts, "segoe_bold", "seguisb.ttf");
    let base = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut bold_list = base.clone();
    if let Some(name) = strong {
        bold_list.insert(0, name);
    }
    let mut normal_list = base;
    if let Some(name) = normal {
        normal_list.insert(0, name);
    }
    fonts.families.insert(FontFamily::Proportional, normal_list);
    fonts.families.insert(bold_family(), bold_list);
    ctx.set_fonts(fonts);
}

pub fn label(ui: &mut egui::Ui, text: impl Into<String>, size: f32, color: Color32) {
    ui.label(egui::RichText::new(text).size(size).color(color));
}

pub fn strong(ui: &mut egui::Ui, text: impl Into<String>, size: f32, color: Color32) {
    ui.label(
        egui::RichText::new(text)
            .size(size)
            .family(bold_family())
            .color(color),
    );
}

pub fn card(ui: &mut egui::Ui, p: Palette, title: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border.gamma_multiply(0.6)))
        .rounding(18.0)
        .inner_margin(18.0)
        .show(ui, |ui| {
            // Sin esto cada tarjeta toma el ancho de su texto.
            ui.set_width(ui.available_width());
            strong(ui, title, 10.5, p.muted);
            ui.add_space(6.0);
            content(ui);
        });
    ui.add_space(6.0);
}

/// Selector de opciones con pastilla verde que se desliza.
pub fn segmented(ui: &mut egui::Ui, p: Palette, key: &str, options: &[&str], value: &mut usize) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click_and_drag());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let inset = 3.0;
    let slot = (rect.width() - inset * 2.0) / options.len() as f32;
    if response.clicked() || response.dragged() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let index = ((pointer.x - rect.left() - inset) / slot).floor().max(0.0) as usize;
            *value = index.min(options.len() - 1);
        }
    }
    let position = ui
        .ctx()
        .animate_value_with_time(egui::Id::new(key), *value as f32, 0.18);
    let painter = ui.painter();
    painter.rect_filled(rect, 12.0, p.field);
    let pill = Rect::from_min_size(
        pos2(rect.left() + inset + position * slot, rect.top() + inset),
        vec2(slot, rect.height() - inset * 2.0),
    );
    painter.rect_filled(pill, 9.0, p.green);
    for (i, name) in options.iter().enumerate() {
        let center = pos2(
            rect.left() + inset + slot * (i as f32 + 0.5),
            rect.center().y,
        );
        let color = if (position - i as f32).abs() < 0.5 {
            Color32::WHITE
        } else {
            p.muted
        };
        painter.text(center, Align2::CENTER_CENTER, *name, bold(14.0), color);
    }
}

/// Fila con interruptor; se puede tocar en cualquier parte.
pub fn toggle_row(ui: &mut egui::Ui, p: Palette, text: &str, on: &mut bool) {
    let (row, response) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.clicked() {
        *on = !*on;
    }
    let ctx = ui.ctx();
    let t = ctx.animate_bool_with_time(response.id, *on, 0.16);
    let hover = ctx.animate_bool(response.id.with("hover"), response.hovered());
    let painter = ui.painter();
    painter.text(
        pos2(row.left(), row.center().y),
        Align2::LEFT_CENTER,
        text,
        regular(13.5),
        p.text,
    );
    // Apagado: contorno y punto pequeño. Encendido: verde y punto grande.
    let track = Rect::from_min_size(
        pos2(row.right() - 40.0, row.center().y - 11.0),
        vec2(40.0, 22.0),
    );
    let knob = pos2(
        egui::lerp((track.left() + 11.0)..=(track.right() - 11.0), t),
        track.center().y,
    );
    painter.rect_filled(track, 11.0, p.green.gamma_multiply(t));
    if t < 1.0 {
        painter.rect_stroke(
            track.shrink(0.75),
            10.25,
            Stroke::new(1.5, p.muted.gamma_multiply(1.0 - t)),
        );
    }
    if hover > 0.0 {
        painter.circle_filled(knob, 14.0, p.green.gamma_multiply(0.18 * hover));
    }
    painter.circle_filled(knob, 5.0 + 3.0 * t, mix(p.muted, Color32::WHITE, t));
}

/// Color intermedio entre `a` (t = 0) y `b` (t = 1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let channel = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

/// Botón flotante de vidrio en el rectángulo indicado.
pub fn glass_button(
    ui: &mut egui::Ui,
    glass: Option<&Arc<Glass>>,
    rect: Rect,
    key: &str,
    text: &str,
    color: Color32,
) -> bool {
    let response = ui
        .interact(rect, egui::Id::new(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let ctx = ui.ctx();
    let hover = ctx.animate_bool(egui::Id::new((key, "hover")), response.hovered());
    let press = ctx.animate_bool_with_time(
        egui::Id::new((key, "press")),
        response.is_pointer_button_down_on(),
        0.1,
    );
    // Responde como un botón real: se levanta un poco y se hunde al presionar.
    let shape = rect.expand(hover - 2.5 * press);
    let radius = shape.height() / 2.0;
    let painter = ui.painter();
    match glass {
        Some(glass) => glass.button(painter, shape, color),
        None => {
            painter.rect_filled(shape, radius, color);
        }
    }
    let rim = 28.0 + 32.0 * hover + 40.0 * press;
    painter.rect_stroke(
        shape,
        radius,
        Stroke::new(1.0, Color32::from_white_alpha(rim as u8)),
    );
    let at = shape.center();
    painter.text(
        at + vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        text,
        bold(15.0),
        Color32::from_black_alpha(90),
    );
    painter.text(at, Align2::CENTER_CENTER, text, bold(15.0), Color32::WHITE);
    response.clicked()
}
