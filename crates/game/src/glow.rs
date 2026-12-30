//! Luz e clima: escurece a imagem com a cor do lugar, acende as lanternas e solta pétalas,
//! folhas, vaga-lumes, brasas e névoa. Nada aqui guarda estado: tudo sai do relógio.

use std::f32::consts::TAU;

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;

use crate::camera::{VIEW_H, VIEW_W};
use crate::scenery::{Lamp, Region, Scenery, scatter};
use crate::sprites::{Look, Sheet, Sprites, snap};

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}";
const FRAGMENT: &str = "#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}";

/// O mapa de luz e as duas misturas que ele usa.
pub struct Glow {
    target: RenderTarget,
    /// Sem placa que aceite a mistura, o jogo fica sem luz, mas funciona.
    multiply: Option<Material>,
    add: Option<Material>,
}

impl Glow {
    pub fn new() -> Self {
        let target = render_target(VIEW_W as u32, VIEW_H as u32);
        target.texture.set_filter(FilterMode::Linear);
        let blend = |source, destination| {
            let shader = ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            };
            let params = MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, source, destination)),
                    // A transparência da tela continua cheia.
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            };
            load_material(shader, params).ok()
        };
        Glow {
            target,
            multiply: blend(
                BlendFactor::Zero,
                BlendFactor::Value(BlendValue::SourceColor),
            ),
            add: blend(
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::One,
            ),
        }
    }

    /// Prepara o mapa de luz desta vista. Vem antes de desenhar o mundo.
    pub fn prepare(
        &self,
        sprites: &Sprites,
        scenery: &Scenery,
        lamps: &[Lamp],
        view: Rect,
        clock: u32,
    ) {
        set_camera(&Camera2D {
            render_target: Some(self.target.clone()),
            ..Camera2D::from_display_rect(view)
        });
        let middle = view.center();
        let [r, g, b] = scenery.ambient(middle.x, middle.y);
        clear_background(Color::new(r, g, b, 1.0));
        clouds(sprites, view, clock);
        if let Some(add) = &self.add {
            gl_use_material(add);
            for lamp in lamps {
                let beat = flicker(lamp, clock);
                let tint = Color {
                    a: 0.62 * beat,
                    ..lamp.color
                };
                disc(sprites, lamp, lamp.radius * beat, tint);
            }
            gl_use_default_material();
        }
    }

    /// Aplica a luz sobre o que já foi desenhado.
    pub fn apply(&self, sprites: &Sprites, lamps: &[Lamp], view: Rect, clock: u32) {
        if let Some(multiply) = &self.multiply {
            gl_use_material(multiply);
            let params = DrawTextureParams {
                dest_size: Some(view.size()),
                flip_y: true,
                ..Default::default()
            };
            draw_texture_ex(&self.target.texture, view.x, view.y, WHITE, params);
            gl_use_default_material();
        }
        self.shining(|| {
            for lamp in lamps {
                let tint = Color {
                    a: 0.16,
                    ..lamp.color
                };
                disc(
                    sprites,
                    lamp,
                    lamp.radius * 0.6 * flicker(lamp, clock),
                    tint,
                );
            }
        });
    }

    /// Desenha somando luz.
    pub fn shining(&self, draw: impl FnOnce()) {
        if let Some(add) = &self.add {
            gl_use_material(add);
            draw();
            gl_use_default_material();
        }
    }

    /// Raios de sol entre as copas da floresta.
    pub fn rays(&self, scenery: &Scenery, view: Rect, clock: u32) {
        self.shining(|| {
            const GAP: f32 = 74.0;
            let first = ((view.x - VIEW_H) / GAP).floor() as i32;
            for i in first..first + 9 {
                let n = scatter(i, 77);
                let x = i as f32 * GAP + (n % 50) as f32;
                let place = scenery.region(x + 60.0, view.center().y);
                if !matches!(place, Region::Edge | Region::Meadow | Region::Grove)
                    || n >> 8 & 3 == 0
                {
                    continue;
                }
                let pulse = (clock as f32 / 150.0 + i as f32 * 1.7).sin() * 0.5 + 0.5;
                let wide = 12.0 + (n >> 12) as f32 % 18.0;
                let color = if place == Region::Grove {
                    Color::new(1.0, 0.86, 0.58, 0.04 + 0.05 * pulse)
                } else {
                    Color::new(1.0, 0.95, 0.70, 0.035 + 0.045 * pulse)
                };
                // O raio fica preso ao mundo na horizontal e atravessa a tela inteira.
                let lean = view.h * 0.55;
                let (top, low) = (view.y, view.bottom());
                let a = vec2(x + lean, top);
                let b = vec2(x + lean + wide, top);
                let c = vec2(x + wide * 1.6, low);
                let d = vec2(x, low);
                draw_triangle(a, b, c, color);
                draw_triangle(a, c, d, color);
            }
        });
    }
}

fn disc(sprites: &Sprites, lamp: &Lamp, radius: f32, tint: Color) {
    let whole = Rect::new(0.0, 0.0, 128.0, 128.0);
    let to = Rect::new(lamp.x - radius, lamp.y - radius, radius * 2.0, radius * 2.0);
    sprites.piece(Sheet::Light, whole, to, tint);
}

fn flicker(lamp: &Lamp, clock: u32) -> f32 {
    let t = clock as f32;
    1.0 + 0.035 * (t / 7.0 + lamp.x).sin() + 0.025 * (t / 3.3 + lamp.y).sin()
}

/// Sombras de nuvens que passam devagar pelo mundo.
fn clouds(sprites: &Sprites, view: Rect, clock: u32) {
    let color = Color::new(0.30, 0.34, 0.62, 0.16);
    let drift = clock as f32 * 0.07;
    haze(sprites, view, 420.0, (drift, drift * 0.35), color);
}

/// Cobre a vista com a textura de névoa, presa ao mundo e se movendo.
fn haze(sprites: &Sprites, view: Rect, size: f32, (dx, dy): (f32, f32), color: Color) {
    let whole = Rect::new(0.0, 0.0, 256.0, 256.0);
    let start = |from: f32, shift: f32| ((from - shift) / size).floor() * size + shift;
    let (x0, y0) = (start(view.x, dx), start(view.y, dy));
    for row in 0..=(view.h / size) as i32 + 1 {
        for col in 0..=(view.w / size) as i32 + 1 {
            let (x, y) = (x0 + col as f32 * size, y0 + row as f32 * size);
            sprites.piece(Sheet::Haze, whole, Rect::new(x, y, size, size), color);
        }
    }
}

/// Névoa baixa do cemitério, das ruínas e do Jardim, na frente dos personagens.
pub fn fog(sprites: &Sprites, scenery: &Scenery, view: Rect, clock: u32) {
    // A névoa aparece aos poucos, conforme as regiões tomam a tela.
    let (mut rose, mut lilac) = (0.0, 0.0);
    let spots = (0..15).map(|i| {
        let x = view.x + view.w * (i % 5) as f32 / 4.0;
        let y = view.y + view.h * (i / 5) as f32 / 2.0;
        match scenery.region(x, y) {
            Region::Cemetery => 1.0,
            Region::Heart => 0.55,
            Region::Ruins => 0.35,
            Region::Garden => {
                rose += 0.8 / 15.0;
                0.8
            }
            Region::Palace => {
                rose += 0.5 / 15.0;
                0.5
            }
            Region::Forge | Region::Foundry => {
                rose += 0.3 / 15.0;
                0.3
            }
            Region::Swamp => {
                lilac += 1.0 / 15.0;
                1.0
            }
            Region::Nest => {
                lilac += 0.4 / 15.0;
                0.4
            }
            _ => 0.0,
        }
    });
    let thick = spots.sum::<f32>() / 15.0;
    if thick < 0.05 {
        return;
    }
    let t = clock as f32;
    // Rosada no Jardim, roxa no pântano e azulada nos outros lugares.
    let (warm, dusk) = (rose / thick, lilac / thick);
    let mixed =
        |cold: f32, pink: f32, violet: f32| cold + (pink - cold) * warm + (violet - cold) * dusk;
    let color = Color::new(
        mixed(0.72, 1.0, 0.70),
        mixed(0.76, 0.66, 0.44),
        mixed(1.0, 0.78, 1.0),
        0.15 * thick,
    );
    haze(sprites, view, 300.0, (t * 0.12, t * 0.03), color);
    haze(sprites, view, 210.0, (-t * 0.08, t * 0.02), color);
}

/// O que flutua no ar de cada região.
pub fn air(sprites: &Sprites, scenery: &Scenery, glow: &Glow, view: Rect, clock: u32) {
    let t = clock as f32;
    let (w, h) = (view.w + 40.0, view.h + 40.0);
    // Cada partícula dá a volta na tela, mas anda junto com o mundo.
    let wrap = |v: f32, from: f32, size: f32| from - 20.0 + (v - from).rem_euclid(size);
    let mut lights = Vec::new();
    for i in 0..46 {
        let n = scatter(i, 901);
        let (bx, by) = ((n % 997) as f32, (n >> 10) as f32 % 991.0);
        let phase = (n >> 20) as f32 % 60.0;
        let sway = (t / 34.0 + phase).sin();
        let fall = 0.20 + (n >> 5 & 7) as f32 * 0.03;
        let (x, y) = (
            wrap(bx - t * 0.22 + sway * 7.0, view.x, w),
            wrap(by + t * fall, view.y, h),
        );
        let leaf = |frame: u32, tint: Color| {
            let look = Look {
                turn: t / 26.0 + phase,
                tint,
                ..Look::default()
            };
            sprites.draw(Sheet::Fx, frame, (x - 8.0, y - 8.0), look);
        };
        match scenery.region(x, y) {
            Region::Village if i % 3 < 2 => leaf(11 + i as u32 % 3, WHITE),
            Region::Village => {}
            Region::Edge if i % 3 == 0 => leaf(11 + i as u32 % 3, WHITE),
            Region::Edge if i % 6 == 1 => leaf(15, WHITE),
            Region::Edge => {}
            Region::Thicket if i % 4 == 0 => leaf(15, Color::new(0.75, 0.90, 0.80, 1.0)),
            Region::Thicket if i % 9 == 1 => {
                lights.push((x, y, 5.0, Color::new(0.75, 1.0, 0.65, 0.5), phase));
            }
            Region::Thicket => {}
            Region::Meadow if i % 5 == 0 => leaf(15, WHITE),
            Region::Meadow => {}
            Region::Grove if i % 2 == 0 => leaf(14, WHITE),
            Region::Grove => {}
            Region::Heart if i % 5 == 0 => {
                let (x, y) = (
                    wrap(bx + (t / 80.0 + phase).sin() * 20.0, view.x, w),
                    wrap(by + (t / 65.0 + phase).cos() * 10.0 - t * 0.04, view.y, h),
                );
                lights.push((x, y, 9.0, Color::new(0.55, 0.95, 0.80, 0.5), phase));
            }
            Region::Heart if i % 7 == 1 => leaf(15, Color::new(0.65, 0.72, 0.86, 1.0)),
            Region::Heart => {}
            Region::Cemetery if i % 3 == 0 => {
                // Fogos-fátuos vagam devagar em vez de cair.
                let (x, y) = (
                    wrap(bx + (t / 90.0 + phase).sin() * 26.0, view.x, w),
                    wrap(by + (t / 70.0 + phase).cos() * 12.0 - t * 0.05, view.y, h),
                );
                lights.push((x, y, 13.0, Color::new(0.45, 0.85, 1.0, 0.55), phase));
            }
            Region::Cemetery => {}
            Region::Ruins if i % 4 == 0 => leaf(14, WHITE),
            Region::Ruins if i % 4 == 1 => {
                lights.push((x, y, 6.0, Color::new(0.95, 1.0, 0.55, 0.6), phase));
            }
            Region::Ruins => {}
            Region::Garden if i % 2 == 0 => {
                leaf(11 + i as u32 % 3, Color::new(0.72, 0.16, 0.30, 1.0));
            }
            Region::Garden => {}
            Region::Palace if i % 4 == 0 => {
                leaf(11 + i as u32 % 3, Color::new(0.80, 0.14, 0.28, 1.0));
            }
            Region::Palace if i % 4 == 1 => {
                lights.push((x, y, 6.0, Color::new(1.0, 0.36, 0.42, 0.6), phase));
            }
            Region::Palace => {}
            // Esporos verdes que sobem e bolhas roxas.
            Region::Swamp | Region::Nest if i % 3 == 0 => {
                let y = wrap(by - t * (0.10 + fall * 0.5), view.y, h);
                let color = if i % 2 == 0 {
                    Color::new(0.52, 1.0, 0.38, 0.6)
                } else {
                    Color::new(0.74, 0.44, 1.0, 0.6)
                };
                lights.push((x, y, 8.0, color, phase));
            }
            Region::Swamp | Region::Nest => {}
            Region::Arena | Region::Foundry | Region::Forge => {
                let y = wrap(by - t * (0.35 + fall), view.y, h);
                lights.push((x, y, 5.0, Color::new(1.0, 0.50, 0.20, 0.7), phase));
            }
        }
    }
    glow.shining(|| {
        for (x, y, radius, color, phase) in lights {
            let beat = ((t / 40.0 + phase * TAU).sin() * 0.5 + 0.5).max(0.15);
            let lamp = Lamp {
                x,
                y,
                radius,
                color,
            };
            let tint = Color {
                a: color.a * beat,
                ..color
            };
            disc(sprites, &lamp, radius, tint);
            let dot = Color {
                a: beat,
                ..Color::new(1.0, 1.0, 0.9, 1.0)
            };
            draw_rectangle(snap(x) - 0.5, snap(y) - 0.5, 1.0, 1.0, dot);
        }
    });
}
