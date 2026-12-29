//! Vidrio con OpenGL: copia lo que ya está dibujado detrás y lo muestra
//! desenfocado (encabezados) o refractado (botones).

use eframe::egui::{self, Color32, Rect};
use eframe::glow::{self, HasContext as _};
use std::sync::Arc;

type Program = <glow::Context as glow::HasContext>::Program;
type Texture = <glow::Context as glow::HasContext>::Texture;
type VertexArray = <glow::Context as glow::HasContext>::VertexArray;
type Location = <glow::Context as glow::HasContext>::UniformLocation;

const VERTEX: &str = r#"#version 140
out vec2 uv;
void main() {
    vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const FRAGMENT: &str = r#"#version 140
in vec2 uv;
out vec4 color;
uniform sampler2D tex;
uniform vec2 size;
uniform vec2 radii;    // esquinas de arriba y de abajo
uniform float blur;
uniform float lens;
uniform vec4 tint;
uniform float header;  // 1 = encabezado que se desvanece hacia abajo

float shape(vec2 p) {
    float r = p.y > size.y * 0.5 ? radii.x : radii.y;
    vec2 q = abs(p - size * 0.5) - (size * 0.5 - r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec2 p = uv * size;
    float d = shape(p);
    vec2 at = p;
    if (lens > 0.0) {
        float edge = clamp(1.0 + d / lens, 0.0, 1.0);
        vec2 normal = vec2(shape(p + vec2(1.0, 0.0)) - shape(p - vec2(1.0, 0.0)),
                           shape(p + vec2(0.0, 1.0)) - shape(p - vec2(0.0, 1.0)));
        at = p - normalize(normal + vec2(0.00001)) * edge * edge * lens;
    }
    vec3 sum = vec3(0.0);
    float total = 0.0;
    for (int x = -6; x <= 6; x++) {
        for (int y = -6; y <= 6; y++) {
            float w = exp(-float(x * x + y * y) / 18.0);
            sum += texture(tex, (at + vec2(float(x), float(y)) * blur / 6.0) / size).rgb * w;
            total += w;
        }
    }
    vec3 behind = sum / total;
    float cover = clamp(0.5 - d, 0.0, 1.0);
    if (header > 0.5) {
        float t = 1.0 - uv.y;
        float mask = 1.0 - clamp((t - 0.65) / 0.35, 0.0, 1.0);
        float shade = t < 0.65 ? mix(0.88, 0.65, t / 0.65) : mix(0.65, 0.0, (t - 0.65) / 0.35);
        float a = shade + mask * (1.0 - shade);
        vec3 rgb = tint.rgb * shade + behind * mask * (1.0 - shade);
        color = vec4(rgb, a) * cover;
    } else {
        vec3 rgb = mix(behind, tint.rgb, tint.a);
        color = vec4(rgb, 1.0) * cover;
    }
}
"#;

#[derive(Clone, Copy)]
struct Look {
    top: f32,
    bottom: f32,
    blur: f32,
    lens: f32,
    tint: [f32; 4],
    header: bool,
}

pub struct Glass {
    program: Program,
    vertices: VertexArray,
    texture: Texture,
    size: Option<Location>,
    radii: Option<Location>,
    blur: Option<Location>,
    lens: Option<Location>,
    tint: Option<Location>,
    header: Option<Location>,
}

impl Glass {
    /// `None` si la tarjeta de video no puede; la app se ve igual pero sin efecto.
    pub fn new(gl: &glow::Context) -> Option<Arc<Self>> {
        unsafe {
            let program = gl.create_program().ok()?;
            for (kind, source) in [
                (glow::VERTEX_SHADER, VERTEX),
                (glow::FRAGMENT_SHADER, FRAGMENT),
            ] {
                let shader = gl.create_shader(kind).ok()?;
                gl.shader_source(shader, source);
                gl.compile_shader(shader);
                if !gl.get_shader_compile_status(shader) {
                    eprintln!("Vidrio: {}", gl.get_shader_info_log(shader));
                    return None;
                }
                gl.attach_shader(program, shader);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                eprintln!("Vidrio: {}", gl.get_program_info_log(program));
                return None;
            }
            let texture = gl.create_texture().ok()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            for (name, value) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            Some(Arc::new(Self {
                program,
                vertices: gl.create_vertex_array().ok()?,
                texture,
                size: gl.get_uniform_location(program, "size"),
                radii: gl.get_uniform_location(program, "radii"),
                blur: gl.get_uniform_location(program, "blur"),
                lens: gl.get_uniform_location(program, "lens"),
                tint: gl.get_uniform_location(program, "tint"),
                header: gl.get_uniform_location(program, "header"),
            }))
        }
    }

    /// Fondo de encabezado: desenfoque que se desvanece hacia abajo.
    pub fn header(self: &Arc<Self>, painter: &egui::Painter, rect: Rect, color: Color32, top: f32) {
        let look = Look {
            top,
            bottom: 0.0,
            blur: 16.0,
            lens: 0.0,
            tint: rgba(color, 1.0),
            header: true,
        };
        self.paint(painter, rect, look);
    }

    /// Botón en forma de cápsula que refracta lo que pasa por detrás.
    pub fn button(self: &Arc<Self>, painter: &egui::Painter, rect: Rect, color: Color32) {
        let radius = rect.height() / 2.0;
        let look = Look {
            top: radius,
            bottom: radius,
            blur: 5.0,
            lens: 14.0,
            tint: rgba(color, 0.78),
            header: false,
        };
        self.paint(painter, rect, look);
    }

    fn paint(self: &Arc<Self>, painter: &egui::Painter, rect: Rect, look: Look) {
        let glass = self.clone();
        let callback = eframe::egui_glow::CallbackFn::new(move |info, renderer| {
            let area = info.viewport_in_pixels();
            glass.draw(
                renderer.gl(),
                [
                    area.left_px,
                    area.from_bottom_px,
                    area.width_px,
                    area.height_px,
                ],
                info.pixels_per_point,
                look,
            );
        });
        painter.add(egui::PaintCallback {
            rect,
            callback: Arc::new(callback),
        });
    }

    fn draw(&self, gl: &glow::Context, area: [i32; 4], scale: f32, look: Look) {
        let [x, y, width, height] = area;
        if x < 0 || y < 0 || width <= 0 || height <= 0 {
            return;
        }
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            // Foto de lo que ya se dibujó en ese rectángulo.
            gl.copy_tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8, x, y, width, height, 0);
            gl.use_program(Some(self.program));
            gl.uniform_2_f32(self.size.as_ref(), width as f32, height as f32);
            gl.uniform_2_f32(self.radii.as_ref(), look.top * scale, look.bottom * scale);
            gl.uniform_1_f32(self.blur.as_ref(), look.blur * scale);
            gl.uniform_1_f32(self.lens.as_ref(), look.lens * scale);
            let [r, g, b, a] = look.tint;
            gl.uniform_4_f32(self.tint.as_ref(), r, g, b, a);
            gl.uniform_1_f32(self.header.as_ref(), if look.header { 1.0 } else { 0.0 });
            gl.bind_vertex_array(Some(self.vertices));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
        }
    }
}

fn rgba(color: Color32, alpha: f32) -> [f32; 4] {
    [
        f32::from(color.r()) / 255.0,
        f32::from(color.g()) / 255.0,
        f32::from(color.b()) / 255.0,
        alpha,
    ]
}
