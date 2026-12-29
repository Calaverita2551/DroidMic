// En la versión final no se abre la ventana negra de consola
// (cerrarla mataba la app aunque estuviera en segundo plano).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod auth;
mod config;
mod crypto;
mod discovery;
mod glass;
mod idioma;
mod segundo_plano;
mod sound;
mod theme;
mod ui;
mod widgets;

use anyhow::{anyhow, Context, Result};
use audio::AudioQueue;
use config::Config;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use crypto::Decryptor;
use eframe::egui;
use segundo_plano::SegundoPlano;
use std::env;
use std::net::{IpAddr, UdpSocket};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const PORT: u16 = 50005;

#[derive(Default)]
struct Shared {
    running: AtomicBool,
    packets: AtomicU64,
    delay_ms: AtomicU64,
    output_rate: AtomicU64,
    rejected: AtomicU64,
    /// Volumen más alto recibido desde el último cuadro (0 a 1000).
    level: AtomicU64,
    last_error: Mutex<String>,
    device_name: Mutex<String>,
    /// Qué pasa con el «escucharte» que pide el teléfono.
    mirror_status: Mutex<String>,
}

struct DroidMicApp {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
    config: Config,
    local_ip: Option<IpAddr>,
    ip_checked: Instant,
    ask_close: bool,
    background: SegundoPlano,
    logo: egui::TextureHandle,
    /// Vidrio y desenfoque; `None` si la tarjeta de video no puede.
    glass: Option<Arc<glass::Glass>>,
    settings: Option<ui::Draft>,
    system_light: bool,
    theme_checked: Instant,
    /// Tema claro e idioma que ya se aplicaron a la ventana.
    applied: Option<(bool, bool)>,
    level: f32,
    packets_seen: u64,
    packet_time: Option<Instant>,
}

fn load_logo(ctx: &egui::Context, light: bool) -> egui::TextureHandle {
    let pixels: &[u8] = if light {
        include_bytes!("../assets/mic128_light.rgba")
    } else {
        include_bytes!("../assets/mic128_dark.rgba")
    };
    ctx.load_texture(
        "mic",
        egui::ColorImage::from_rgba_unmultiplied([128, 128], pixels),
        egui::TextureOptions::LINEAR,
    )
}

fn window_icon(light: bool) -> egui::IconData {
    let pixels: &[u8] = if light {
        include_bytes!("../assets/icon64_light.rgba")
    } else {
        include_bytes!("../assets/icon64_dark.rgba")
    };
    egui::IconData {
        rgba: pixels.to_vec(),
        width: 64,
        height: 64,
    }
}
impl DroidMicApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        widgets::install_fonts(&cc.egui_ctx);
        discovery::start();
        let mut config = Config::load();
        if normalize_code(&config.code).len() != 8 {
            config.code = new_code();
            config.save();
        }
        let auto_start = config.auto_start;
        let mut app = Self {
            shared: Arc::new(Shared::default()),
            worker: None,
            config,
            local_ip: local_ip(),
            ip_checked: Instant::now(),
            ask_close: false,
            background: SegundoPlano::new(cc),
            logo: load_logo(&cc.egui_ctx, false),
            glass: cc.gl.as_ref().and_then(|gl| glass::Glass::new(gl)),
            settings: None,
            system_light: theme::system_is_light(),
            theme_checked: Instant::now(),
            applied: None,
            level: 0.0,
            packets_seen: 0,
            packet_time: None,
        };
        if auto_start {
            app.start();
        }
        app
    }
    fn start(&mut self) {
        if self.shared.running.swap(true, Ordering::SeqCst) {
            return;
        }
        self.shared.packets.store(0, Ordering::Relaxed);
        self.shared.rejected.store(0, Ordering::Relaxed);
        self.config.save();
        let key = normalize_code(&self.config.code);
        *self.shared.last_error.lock().unwrap() = String::new();
        let shared = self.shared.clone();
        let preferred = self.config.output_name.clone();
        self.worker = Some(thread::spawn(move || {
            if let Err(e) = run_receiver(shared.clone(), preferred, key) {
                *shared.last_error.lock().unwrap() = format!("{e:#}");
            }
            shared.running.store(false, Ordering::SeqCst);
        }));
    }
    fn stop(&mut self) {
        self.shared.running.store(false, Ordering::SeqCst);
    }
}
// IP de la PC en la red local. connect() en UDP no envía ningún dato:
// solo hace que Windows elija la tarjeta de red que usaría para salir.
fn local_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase()
}

// Sin 0/O ni 1/I para que sea fácil de copiar.
fn new_code() -> String {
    const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut random = [0u8; 8];
    getrandom::getrandom(&mut random).expect("Windows no entregó números aleatorios");
    random
        .iter()
        .map(|b| LETTERS[usize::from(b % 32)] as char)
        .collect()
}

// Abre una salida de audio que suena lo que se vaya metiendo en la cola.
fn open_output(device: &cpal::Device) -> Result<(cpal::Stream, Arc<Mutex<AudioQueue>>, u32)> {
    let supported = device
        .default_output_config()
        .context("No se pudo consultar la configuración de audio")?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels as usize;
    let rate = config.sample_rate.0;
    let queue = Arc::new(Mutex::new(AudioQueue::new(rate)));
    let q = queue.clone();
    let stream = match format {
        SampleFormat::F32 => device.build_output_stream(
            &config,
            move |out: &mut [f32], _| {
                let mut q = q.lock().unwrap();
                for frame in out.chunks_mut(channels) {
                    let s = q.next_sample() as f32 / 32768.0;
                    for x in frame {
                        *x = s;
                    }
                }
            },
            |e| eprintln!("Audio: {e}"),
            None,
        )?,
        SampleFormat::I16 => device.build_output_stream(
            &config,
            move |out: &mut [i16], _| {
                let mut q = q.lock().unwrap();
                for frame in out.chunks_mut(channels) {
                    let s = q.next_sample();
                    for x in frame {
                        *x = s;
                    }
                }
            },
            |e| eprintln!("Audio: {e}"),
            None,
        )?,
        SampleFormat::U16 => device.build_output_stream(
            &config,
            move |out: &mut [u16], _| {
                let mut q = q.lock().unwrap();
                for frame in out.chunks_mut(channels) {
                    let s = q.next_sample();
                    let v = (s as i32 + 32768).clamp(0, 65535) as u16;
                    for x in frame {
                        *x = v;
                    }
                }
            },
            |e| eprintln!("Audio: {e}"),
            None,
        )?,
        other => return Err(anyhow!("Formato de salida no soportado: {other:?}")),
    };
    stream
        .play()
        .context("No se pudo iniciar la salida de audio")?;
    Ok((stream, queue, rate))
}

// Segunda salida: los audífonos (o bocinas) predeterminados de Windows.
struct Mirror {
    _stream: cpal::Stream,
    queue: Arc<Mutex<AudioQueue>>,
}

fn open_mirror(host: &cpal::Host, main_output: &str) -> Result<(Mirror, String)> {
    let device = host
        .default_output_device()
        .ok_or_else(|| anyhow!("Windows no tiene una salida predeterminada"))?;
    let name = device.name()?;
    // Si es la misma que ya recibe el audio (o el cable), no se oiría en los audífonos.
    if name == main_output || name.to_lowercase().contains("cable") {
        return Err(anyhow!(
            "Pon tus audífonos como salida predeterminada de Windows"
        ));
    }
    let (_stream, queue, _) = open_output(&device)?;
    Ok((Mirror { _stream, queue }, name))
}

fn run_receiver(shared: Arc<Shared>, preferred: String, key: String) -> Result<()> {
    let socket = UdpSocket::bind(("0.0.0.0", PORT))
        .context("No se pudo abrir el puerto UDP 50005. ¿Ya hay otro DroidMic abierto?")?;
    socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    let host = cpal::default_host();
    let mut selected = None;
    for dev in host.output_devices()? {
        if let Ok(name) = dev.name() {
            if name.to_lowercase().contains(&preferred.to_lowercase()) {
                selected = Some((dev, name));
                break;
            }
        }
    }
    let (device, name) = match selected {
        Some(v) => v,
        None => {
            let d = host
                .default_output_device()
                .ok_or_else(|| anyhow!("No se encontró un dispositivo de salida"))?;
            let n = d.name().unwrap_or_else(|_| "Salida predeterminada".into());
            (d, n)
        }
    };
    *shared.device_name.lock().unwrap() = name.clone();
    let (_stream, queue, rate) = open_output(&device)?;
    shared.output_rate.store(rate.into(), Ordering::Relaxed);
    let mut packet = [0u8; 4096];
    let mut decryptor = Decryptor::new(&key);
    let mut last_ack: Option<Instant> = None;
    let mut mirror: Option<Mirror> = None;
    let mut mirror_failed = false;
    let mut last_audio = Instant::now();
    while shared.running.load(Ordering::SeqCst) {
        // El teléfono dejó de mandar: se sueltan los audífonos.
        if mirror.is_some() && last_audio.elapsed() >= Duration::from_secs(1) {
            mirror = None;
            shared.mirror_status.lock().unwrap().clear();
        }
        match socket.recv_from(&mut packet) {
            Ok((len, addr)) => {
                let Some(pcm) = decryptor.open(&packet[..len]) else {
                    shared.rejected.fetch_add(1, Ordering::Relaxed);
                    continue;
                };
                last_audio = Instant::now();
                if !decryptor.mirror() {
                    if mirror.is_some() || mirror_failed {
                        mirror = None;
                        mirror_failed = false;
                        shared.mirror_status.lock().unwrap().clear();
                    }
                } else if mirror.is_none() && !mirror_failed {
                    let message = match open_mirror(&host, &name) {
                        Ok((opened, output)) => {
                            mirror = Some(opened);
                            format!("Escuchándote por: {output}")
                        }
                        Err(e) => {
                            mirror_failed = true;
                            format!("No puedo reproducir tu voz: {e}")
                        }
                    };
                    *shared.mirror_status.lock().unwrap() = message;
                }
                if let Some(mirror) = &mirror {
                    mirror.queue.lock().unwrap().push(
                        pcm.chunks_exact(2)
                            .map(|b| i16::from_le_bytes([b[0], b[1]])),
                    );
                }
                let peak = pcm
                    .chunks_exact(2)
                    .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
                    .max()
                    .unwrap_or(0);
                shared
                    .level
                    .fetch_max(u64::from(peak) * 1000 / 32768, Ordering::Relaxed);
                let mut q = queue.lock().unwrap();
                q.push(
                    pcm.chunks_exact(2)
                        .map(|b| i16::from_le_bytes([b[0], b[1]])),
                );
                shared.delay_ms.store(q.delay_ms(), Ordering::Relaxed);
                shared.packets.fetch_add(1, Ordering::Relaxed);
                drop(q);
                // Dos veces por segundo se le avisa al teléfono que sí está llegando.
                if last_ack.map_or(true, |t| t.elapsed() >= Duration::from_millis(500)) {
                    if let Some(ack) = decryptor.ack() {
                        let _ = socket.send_to(&ack, addr);
                        last_ack = Some(Instant::now());
                    }
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut
                    // Windows lo reporta si el teléfono ya cerró y le llegó un aviso tarde.
                    || e.kind() == std::io::ErrorKind::ConnectionReset => {}
            Err(e) => return Err(e.into()),
        }
    }
    shared.mirror_status.lock().unwrap().clear();
    Ok(())
}
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 720.0])
            .with_min_inner_size([400.0, 520.0])
            .with_title("DroidMic para Windows")
            .with_icon(window_icon(false)),
        ..Default::default()
    };
    eframe::run_native(
        "DroidMic para Windows",
        options,
        Box::new(|cc| Box::new(DroidMicApp::new(cc))),
    )
}
