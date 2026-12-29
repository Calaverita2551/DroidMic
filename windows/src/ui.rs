//! Interfaz con el mismo lenguaje visual que la app de Android.

use super::*;
use crate::idioma::{message, t};
use crate::theme::{self, Palette};
use crate::widgets::*;
use eframe::egui::{pos2, vec2, Align2, Color32, Rect, Sense, Stroke};

/// Alto del encabezado que flota sobre la lista.
const HEADER: f32 = 100.0;
/// El contenido va en una columna centrada, como en el teléfono.
const COLUMN: f32 = 440.0;

fn margin(width: f32) -> f32 {
    ((width - COLUMN) / 2.0).max(20.0)
}

/// Cambios en Ajustes que todavía no se guardan.
#[derive(Clone)]
pub struct Draft {
    language: usize,
    theme: usize,
    sounds: bool,
    auto_start: bool,
    output_name: String,
    opened: Instant,
}

fn qr_code(ui: &mut egui::Ui, data: &str) {
    let Ok(code) = qrcode::QrCode::new(data) else {
        return;
    };
    let width = code.width();
    let side = 184.0;
    let (rect, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let painter = ui.painter();
    // Fondo blanco con margen de 4 módulos para que la cámara lo lea.
    painter.rect_filled(rect, 14.0, Color32::WHITE);
    let module = side / (width + 8) as f32;
    for (i, color) in code.to_colors().into_iter().enumerate() {
        if color == qrcode::Color::Dark {
            let column = (i % width + 4) as f32;
            let row = (i / width + 4) as f32;
            let corner = rect.min + vec2(column * module, row * module);
            let square = Rect::from_min_size(corner, egui::Vec2::splat(module + 0.4));
            painter.rect_filled(square, 0.0, Color32::BLACK);
        }
    }
}

// Barra de volumen que sube rápido y baja suave.
fn level_bar(ui: &mut egui::Ui, p: Palette, level: f32) {
    let size = vec2(ui.available_width(), 6.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, p.field);
    if level > 0.005 {
        let mut filled = rect;
        filled.set_width((rect.width() * level.min(1.0)).max(6.0));
        painter.rect_filled(filled, 3.0, p.green);
    }
}

impl eframe::App for DroidMicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_appearance(ctx);
        // La X de la ventana: preguntar en vez de cerrar.
        if ctx.input(|i| i.viewport().close_requested()) && !self.background.is_quitting() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.background.show();
            self.ask_close = true;
        }
        if !self.background.is_hidden() {
            // Más cuadros por segundo solo mientras hay animación.
            let running = self.shared.running.load(Ordering::SeqCst);
            ctx.request_repaint_after(Duration::from_millis(if running { 33 } else { 250 }));
        }
        if self.ip_checked.elapsed() >= Duration::from_secs(3) {
            self.local_ip = local_ip();
            self.ip_checked = Instant::now();
        }

        let p = self.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(p.bg))
            .show(ctx, |ui| self.main_screen(ui, p));

        if self.settings.is_some() {
            self.settings_dialog(ctx, p);
        }
        if self.ask_close {
            self.close_dialog(ctx, p);
        }
    }
}

impl DroidMicApp {
    fn english(&self) -> bool {
        self.config.language == "en"
    }

    fn palette(&self) -> Palette {
        Palette::new(match self.config.theme {
            theme::LIGHT => true,
            theme::DARK => false,
            _ => self.system_light,
        })
    }

    // Tema, idioma, icono y barra de título; solo cuando algo cambia.
    fn apply_appearance(&mut self, ctx: &egui::Context) {
        if self.theme_checked.elapsed() >= Duration::from_secs(1) {
            self.system_light = theme::system_is_light();
            self.theme_checked = Instant::now();
        }
        let p = self.palette();
        let english = self.english();
        // egui puede cambiar sus colores solo; se vuelven a poner los nuestros.
        if ctx.style().visuals.panel_fill != p.bg {
            ctx.set_visuals(p.visuals());
        }
        if self.applied == Some((p.light, english)) {
            return;
        }
        self.applied = Some((p.light, english));
        ctx.set_visuals(p.visuals());
        self.logo = load_logo(ctx, p.light);
        ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(Arc::new(window_icon(
            p.light,
        )))));
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(
            t(english, "DroidMic para Windows").into(),
        ));
        self.background
            .apply(p.light, t(english, "Abrir DroidMic"), t(english, "Salir"));
    }

    fn main_screen(&mut self, ui: &mut egui::Ui, p: Palette) {
        let full = ui.max_rect();
        let running = self.shared.running.load(Ordering::SeqCst);
        // El receptor deja su pico de volumen; aquí se suaviza.
        let peak = self.shared.level.swap(0, Ordering::Relaxed) as f32 / 1000.0;
        let target = if running { peak.sqrt() } else { 0.0 };
        self.level = target.max(self.level * 0.85);
        let packets = self.shared.packets.load(Ordering::Relaxed);
        if packets != self.packets_seen {
            self.packets_seen = packets;
            self.packet_time = Some(Instant::now());
        }

        // La lista ocupa toda la ventana y pasa por debajo del vidrio.
        egui::ScrollArea::vertical()
            .id_source("main_scroll")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                egui::Frame::none()
                    .inner_margin(egui::Margin {
                        left: margin(full.width()),
                        right: margin(full.width()),
                        top: HEADER,
                        bottom: 88.0,
                    })
                    .show(ui, |ui| self.cards(ui, p));
            });

        self.header(ui, p, full, running);

        // Botón flotante.
        let color_t = ui.ctx().animate_bool(egui::Id::new("main_color"), running);
        let button = Rect::from_min_max(
            pos2(full.left() + margin(full.width()), full.bottom() - 66.0),
            pos2(full.right() - margin(full.width()), full.bottom() - 18.0),
        );
        let text = if running {
            "Detener receptor"
        } else {
            "Iniciar receptor"
        };
        let glass = self.glass.clone();
        if glass_button(
            ui,
            glass.as_ref(),
            button,
            "main_button",
            t(self.english(), text),
            mix(p.green, p.red, color_t),
        ) {
            if self.config.sounds {
                sound::play(!running);
            }
            if running {
                self.stop();
            } else {
                self.start();
            }
        }
    }

    fn header(&mut self, ui: &mut egui::Ui, p: Palette, full: Rect, running: bool) {
        let area = Rect::from_min_size(full.min, vec2(full.width(), HEADER + 18.0));
        match &self.glass {
            Some(glass) => glass.header(ui.painter(), area, p.bg, 0.0),
            None => {
                let solid = Rect::from_min_size(full.min, vec2(full.width(), HEADER - 10.0));
                ui.painter().rect_filled(solid, 0.0, p.bg);
            }
        }
        // Lo que está tapado no se puede tocar.
        let cover = Rect::from_min_size(full.min, vec2(full.width(), HEADER - 10.0));
        ui.interact(cover, egui::Id::new("header_cover"), Sense::click());

        let side = margin(full.width());
        let center = pos2(full.left() + side + 32.0, full.top() + 50.0);
        // Las ondas nacen fuera del micrófono, nunca por detrás.
        if running {
            let time = ui.input(|i| i.time) as f32;
            for offset in [0.0, 0.5] {
                let phase = (time / 1.8 + offset).fract();
                ui.painter().circle_stroke(
                    center,
                    28.0 + 10.0 * phase,
                    Stroke::new(1.5, p.green.gamma_multiply(0.8 * (1.0 - phase))),
                );
            }
        } else {
            ui.painter()
                .circle_stroke(center, 30.0, Stroke::new(1.0, p.border));
        }
        // El micrófono crece un poco con tu voz.
        let size = 42.0 * (1.0 + 0.12 * self.level.min(1.0));
        ui.painter().image(
            self.logo.id(),
            Rect::from_center_size(center, vec2(size, size)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let x = full.left() + side + 78.0;
        ui.painter().text(
            pos2(x, full.top() + 40.0),
            Align2::LEFT_CENTER,
            "DroidMic",
            bold(27.0),
            p.text,
        );
        ui.painter().text(
            pos2(x, full.top() + 66.0),
            Align2::LEFT_CENTER,
            t(self.english(), "Tu teléfono como micrófono de Windows"),
            regular(12.5),
            p.muted,
        );

        let gear = Rect::from_center_size(
            pos2(full.right() - side - 18.0, full.top() + 40.0),
            vec2(36.0, 36.0),
        );
        let response = ui
            .interact(gear, egui::Id::new("gear"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hover = ui
            .ctx()
            .animate_bool(egui::Id::new("gear_hover"), response.hovered());
        ui.painter()
            .circle_filled(gear.center(), 18.0, mix(p.card, p.field, hover));
        ui.painter()
            .circle_stroke(gear.center(), 18.0, Stroke::new(1.0, p.border));
        gear_icon(ui.painter(), gear.center(), mix(p.muted, p.text, hover));
        if response.clicked() {
            self.settings = Some(Draft {
                language: usize::from(self.english()),
                theme: usize::from(self.config.theme.min(theme::LIGHT)),
                sounds: self.config.sounds,
                auto_start: self.config.auto_start,
                output_name: self.config.output_name.clone(),
                opened: Instant::now(),
            });
        }
    }

    fn cards(&mut self, ui: &mut egui::Ui, p: Palette) {
        let en = self.english();
        let running = self.shared.running.load(Ordering::SeqCst);
        let packets = self.shared.packets.load(Ordering::Relaxed);
        let receiving = running
            && packets > 0
            && self
                .packet_time
                .map_or(false, |time| time.elapsed() < Duration::from_secs(1));

        let level = self.level;
        card(ui, p, t(en, "ESTADO DE CONEXIÓN"), |ui| {
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(vec2(18.0, 24.0), Sense::hover());
                let color = if receiving {
                    p.green
                } else if running {
                    p.amber
                } else {
                    p.gray
                };
                ui.painter()
                    .circle_filled(dot.center(), 8.0, color.gamma_multiply(0.22));
                ui.painter().circle_filled(dot.center(), 4.0, color);
                let status = if receiving {
                    "Recibiendo audio del teléfono"
                } else if running {
                    "Esperando audio del teléfono"
                } else {
                    "Receptor detenido"
                };
                strong(ui, t(en, status), 17.0, p.text);
            });
            let info = if receiving {
                let delay = self.shared.delay_ms.load(Ordering::Relaxed);
                let rate = self.shared.output_rate.load(Ordering::Relaxed);
                format!("{rate} Hz · {delay} ms")
            } else {
                t(en, "Audio por Wi-Fi · UDP 50005").to_string()
            };
            label(ui, info, 12.0, p.muted);
            ui.add_space(8.0);
            level_bar(ui, p, level);
            let rejected = self.shared.rejected.load(Ordering::Relaxed);
            if running && rejected > 20 && packets == 0 {
                let warning = t(
                    en,
                    "Llega audio que no puedo abrir: vuelve a escanear el QR desde el teléfono.",
                );
                label(ui, warning, 12.0, p.red);
            }
            let error = self.shared.last_error.lock().unwrap().clone();
            if !error.is_empty() {
                label(ui, format!("Error: {}", message(en, &error)), 12.0, p.red);
            }
        });

        let mut change_code = false;
        // El QR lleva la IP y la clave: es la única forma de emparejar.
        let link = self.local_ip.map(|ip| {
            format!(
                "droidmic://pair?ip={ip}&code={}",
                normalize_code(&self.config.code)
            )
        });
        card(ui, p, t(en, "TU TELÉFONO"), |ui| match &link {
            Some(link) => {
                ui.vertical_centered(|ui| {
                    ui.add_space(4.0);
                    qr_code(ui, link);
                    ui.add_space(10.0);
                    strong(
                        ui,
                        t(en, "Escanéalo desde DroidMic en tu teléfono"),
                        14.0,
                        p.text,
                    );
                    label(
                        ui,
                        t(en, "La PC y el teléfono deben estar en el mismo Wi-Fi."),
                        12.0,
                        p.muted,
                    );
                    ui.add_space(6.0);
                    let button = egui::Button::new(
                        egui::RichText::new(t(en, "Desvincular y crear otro QR"))
                            .size(12.0)
                            .color(p.muted),
                    )
                    .frame(false);
                    change_code = ui
                        .add_enabled(!running, button)
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_disabled_hover_text(t(en, "Para cambiarlo, detén el receptor."))
                        .clicked();
                });
            }
            None => {
                strong(ui, t(en, "Sin conexión de red"), 17.0, p.text);
                label(
                    ui,
                    t(en, "Conecta la PC al Wi-Fi para ver el QR."),
                    12.0,
                    p.muted,
                );
            }
        });
        if change_code {
            self.config.code = new_code();
            self.config.save();
        }

        let mirror = self.shared.mirror_status.lock().unwrap().clone();
        let device = self.shared.device_name.lock().unwrap().clone();
        card(ui, p, "AUDIO", |ui| {
            let name = if device.is_empty() {
                self.config.output_name.clone()
            } else {
                device.clone()
            };
            strong(ui, t(en, "Salida de audio"), 14.0, p.text);
            label(ui, name, 12.0, p.muted);
            divider(ui, p);
            strong(ui, t(en, "Escucharte en la PC"), 14.0, p.text);
            if running && !mirror.is_empty() {
                label(ui, message(en, &mirror), 12.0, p.green);
            } else {
                label(ui, t(en, "Se activa desde el teléfono."), 12.0, p.muted);
            }
            divider(ui, p);
            label(
                ui,
                t(
                    en,
                    "Recomendado: CABLE Input. En Discord/OBS selecciona CABLE Output como micrófono.",
                ),
                11.5,
                p.muted,
            );
        });
    }

    fn settings_dialog(&mut self, ctx: &egui::Context, p: Palette) {
        let Some(mut draft) = self.settings.clone() else {
            return;
        };
        let en = self.english();
        let glass = self.glass.clone();
        let mut close = false;
        let mut save = false;
        let screen = ctx.screen_rect();
        let size = vec2(
            (screen.width() - 40.0).min(400.0),
            (screen.height() - 32.0).min(530.0),
        );
        // La ventana sube un poco y el fondo se oscurece al abrir.
        let progress = (draft.opened.elapsed().as_secs_f32() / 0.22).min(1.0);
        let ease = 1.0 - (1.0 - progress).powi(3);
        if progress < 1.0 {
            ctx.request_repaint();
        }
        let center = screen.center() + vec2(0.0, 18.0 * (1.0 - ease));
        let panel = Rect::from_center_size(center, size);
        egui::Area::new(egui::Id::new("settings"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.set_clip_rect(screen);
                // Fondo oscurecido que además bloquea lo de atrás.
                ui.allocate_rect(screen, Sense::click_and_drag());
                ui.painter().rect_filled(
                    screen,
                    0.0,
                    Color32::from_black_alpha((160.0 * ease) as u8),
                );
                ui.painter().rect_filled(panel, 24.0, p.card);

                ui.allocate_ui_at_rect(panel, |ui| {
                    ui.set_clip_rect(panel.shrink(1.0));
                    egui::ScrollArea::vertical()
                        .id_source("settings_scroll")
                        .max_height(panel.height())
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            egui::Frame::none()
                                .inner_margin(egui::Margin {
                                    left: 20.0,
                                    right: 20.0,
                                    top: 66.0,
                                    bottom: 80.0,
                                })
                                .show(ui, |ui| {
                                    ui.set_width(panel.width() - 40.0);
                                    settings_body(ui, p, en, &mut draft);
                                });
                        });
                });

                // Título sobre vidrio desenfocado.
                let top = Rect::from_min_size(panel.min, vec2(panel.width(), 76.0));
                match &glass {
                    Some(glass) => glass.header(ui.painter(), top, p.card, 24.0),
                    None => {
                        let solid = Rect::from_min_size(panel.min, vec2(panel.width(), 56.0));
                        ui.painter().rect_filled(solid, 24.0, p.card);
                    }
                }
                ui.interact(
                    Rect::from_min_size(panel.min, vec2(panel.width(), 56.0)),
                    egui::Id::new("settings_cover"),
                    Sense::click(),
                );
                ui.painter().text(
                    panel.min + vec2(20.0, 34.0),
                    Align2::LEFT_CENTER,
                    t(en, "Configuración"),
                    bold(20.0),
                    p.text,
                );

                // Botones de vidrio flotando abajo.
                let half = (panel.width() - 40.0 - 12.0) / 2.0;
                let left = Rect::from_min_size(
                    pos2(panel.left() + 20.0, panel.bottom() - 60.0),
                    vec2(half, 44.0),
                );
                let right = left.translate(vec2(half + 12.0, 0.0));
                close = glass_button(ui, glass.as_ref(), left, "cancel", t(en, "Cancelar"), p.red);
                save = glass_button(ui, glass.as_ref(), right, "save", t(en, "Guardar"), p.green);
                ui.painter()
                    .rect_stroke(panel, 24.0, Stroke::new(1.0, p.border));
            });

        if save {
            self.config.language = if draft.language == 1 { "en" } else { "es" }.into();
            self.config.theme = draft.theme as u8;
            self.config.sounds = draft.sounds;
            self.config.auto_start = draft.auto_start;
            self.config.output_name = draft.output_name.trim().to_string();
            if self.config.output_name.is_empty() {
                self.config.output_name = Config::default().output_name;
            }
            self.config.save();
        }
        self.settings = if save || close { None } else { Some(draft) };
    }

    fn close_dialog(&mut self, ctx: &egui::Context, p: Palette) {
        let en = self.english();
        let tray = self.background.available();
        let glass = self.glass.clone();
        let screen = ctx.screen_rect();
        let size = vec2((screen.width() - 40.0).min(380.0), 232.0);
        let panel = Rect::from_center_size(screen.center(), size);
        let mut hide = false;
        let mut quit = false;
        let mut cancel = false;
        egui::Area::new(egui::Id::new("close"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                ui.set_clip_rect(screen);
                ui.allocate_rect(screen, Sense::click_and_drag());
                ui.painter()
                    .rect_filled(screen, 0.0, Color32::from_black_alpha(178));
                ui.painter().rect_filled(panel, 26.0, p.card);
                ui.painter()
                    .rect_stroke(panel, 26.0, Stroke::new(1.0, p.border));
                ui.painter().text(
                    pos2(panel.center().x, panel.top() + 32.0),
                    Align2::CENTER_CENTER,
                    t(en, "¿Qué quieres hacer?"),
                    bold(19.0),
                    p.text,
                );
                let row = |index: f32| {
                    Rect::from_min_size(
                        pos2(panel.left() + 20.0, panel.top() + 60.0 + index * 54.0),
                        vec2(panel.width() - 40.0, 44.0),
                    )
                };
                let first = if tray {
                    "Seguir en segundo plano"
                } else {
                    "Minimizar"
                };
                let glass = glass.as_ref();
                hide = glass_button(ui, glass, row(0.0), "hide", t(en, first), p.green);
                quit = glass_button(ui, glass, row(1.0), "quit", t(en, "Salir y detener"), p.red);
                cancel = glass_button(ui, glass, row(2.0), "stay", t(en, "Cancelar"), p.gray);
            });
        if hide {
            self.ask_close = false;
            if tray {
                self.background.hide();
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
        }
        if quit {
            self.stop();
            self.background.quit(ctx);
        }
        if cancel {
            self.ask_close = false;
        }
    }
}

// Línea fina entre filas de una misma tarjeta.
fn divider(ui: &mut egui::Ui, p: Palette) {
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border);
    ui.add_space(6.0);
}

// Engrane dibujado con líneas; se ve nítido a cualquier tamaño.
fn gear_icon(painter: &egui::Painter, center: egui::Pos2, color: Color32) {
    let step = std::f32::consts::TAU / 8.0;
    let mut points = Vec::with_capacity(32);
    for tooth in 0..8 {
        let angle = tooth as f32 * step;
        for (offset, radius) in [(-0.34, 6.4), (-0.17, 8.6), (0.17, 8.6), (0.34, 6.4)] {
            let a = angle + offset * step;
            points.push(center + vec2(a.cos(), a.sin()) * radius);
        }
    }
    let stroke = Stroke::new(1.4, color);
    painter.add(egui::Shape::closed_line(points, stroke));
    painter.circle_stroke(center, 2.6, stroke);
}

fn settings_body(ui: &mut egui::Ui, p: Palette, en: bool, draft: &mut Draft) {
    label(ui, t(en, "Idioma"), 12.0, p.muted);
    segmented(
        ui,
        p,
        "language",
        &["Español", "English"],
        &mut draft.language,
    );
    ui.add_space(8.0);
    label(ui, t(en, "Apariencia"), 12.0, p.muted);
    let themes = [t(en, "Sistema"), t(en, "Oscuro"), t(en, "Claro")];
    segmented(ui, p, "theme", &themes, &mut draft.theme);
    ui.add_space(12.0);
    egui::Frame::none()
        .fill(p.field)
        .rounding(14.0)
        .inner_margin(egui::Margin {
            left: 14.0,
            right: 14.0,
            top: 2.0,
            bottom: 2.0,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            toggle_row(
                ui,
                p,
                t(en, "Sonidos al iniciar y detener"),
                &mut draft.sounds,
            );
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(line, 0.0, p.border);
            toggle_row(
                ui,
                p,
                t(en, "Iniciar el receptor al abrir"),
                &mut draft.auto_start,
            );
        });
    ui.add_space(12.0);
    label(ui, t(en, "Salida de Windows"), 12.0, p.muted);
    egui::Frame::none()
        .fill(p.field)
        .rounding(12.0)
        .inner_margin(egui::Margin {
            left: 14.0,
            right: 14.0,
            top: 11.0,
            bottom: 11.0,
        })
        .show(ui, |ui| {
            let field = egui::TextEdit::singleline(&mut draft.output_name)
                .frame(false)
                .desired_width(f32::INFINITY);
            ui.add(field);
        });
    label(
        ui,
        t(
            en,
            "La salida cambia la próxima vez que inicies el receptor.",
        ),
        11.0,
        p.muted,
    );
    about(ui, p, en);
}

/// Acerca de: versión, privacidad y créditos.
fn about(ui: &mut egui::Ui, p: Palette, en: bool) {
    ui.add_space(12.0);
    label(ui, t(en, "Acerca de"), 12.0, p.muted);
    label(
        ui,
        concat!("DroidMic ", env!("CARGO_PKG_VERSION")),
        15.0,
        p.text,
    );
    for line in [
        "El audio va cifrado de tu teléfono a tu PC por tu red Wi-Fi.",
        "Hecho en Rust con egui y otras librerías libres.",
        "Usa VB-CABLE de VB-Audio (donationware): www.vb-cable.com",
    ] {
        label(ui, t(en, line), 11.0, p.muted);
    }
    // Los archivos de licencias van junto al .exe (los pone el instalador).
    let folder = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
    let Some(folder) = folder else {
        return;
    };
    for (name, file) in [
        ("Ver créditos", "AVISOS.txt"),
        ("Ver licencias", "THIRD_PARTY_LICENSES.txt"),
    ] {
        let path = folder.join(file);
        if path.is_file() && ui.link(t(en, name)).clicked() {
            let _ = std::process::Command::new("notepad").arg(path).spawn();
        }
    }
}
