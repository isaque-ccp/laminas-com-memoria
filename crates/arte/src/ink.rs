//! Desenho por formas: cada parte do corpo é uma camada com sombra de anime e contorno próprio.

pub type Rgba = [u8; 4];

/// Contorno, sombra, base, luz e brilho de um material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ramp(pub [u32; 5]);

pub const INK: u32 = 0x1b1430;

/// De onde vem a luz: de cima, à esquerda e um pouco de frente.
const LIGHT: (f32, f32, f32) = (-0.52, -0.70, 0.49);

pub fn hex(rgb: u32) -> Rgba {
    let [_, r, g, b] = rgb.to_be_bytes();
    [r, g, b, 255]
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t.clamp(0.0, 1.0)).round() as u8
    })
}

/// Número fixo por posição, para variar sem parecer repetido.
pub fn noise(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

/// O mesmo número, entre 0 e 1.
pub fn chance(x: i32, y: i32) -> f32 {
    (noise(x, y) & 0xffff) as f32 / 65535.0
}

/// Ruído suave que se repete a cada `period` células.
pub fn smooth(x: f32, y: f32, period: i32, seed: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (ease(x - x0), ease(y - y0));
    let at = |dx: i32, dy: i32| {
        let wrap = |v: i32| v.rem_euclid(period);
        chance(
            wrap(x0 as i32 + dx) + seed * 131,
            wrap(y0 as i32 + dy) - seed * 57,
        )
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let low = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    top + (low - top) * fy
}

#[derive(Clone)]
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<Rgba>,
}

impl Sheet {
    pub fn new(w: usize, h: usize) -> Self {
        Sheet {
            w,
            h,
            pixels: vec![[0; 4]; w * h],
        }
    }

    /// Pinta um ponto, misturando se a cor for meio transparente.
    pub fn put(&mut self, x: i32, y: i32, p: Rgba) {
        if p[3] == 0 || x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let under = &mut self.pixels[y as usize * self.w + x as usize];
        if p[3] == 255 || under[3] == 0 {
            *under = p;
        } else {
            let alpha = p[3].max(under[3]);
            *under = mix(*under, p, f32::from(p[3]) / 255.0);
            under[3] = alpha;
        }
    }

    pub fn dot(&mut self, x: i32, y: i32, rgb: u32) {
        self.put(x, y, hex(rgb));
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        for py in y..y + h {
            for px in x..x + w {
                self.dot(px, py, rgb);
            }
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Rgba {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return [0; 4];
        }
        self.pixels[y as usize * self.w + x as usize]
    }

    pub fn full(&self, x: i32, y: i32) -> bool {
        self.get(x, y)[3] > 0
    }

    pub fn paste(&mut self, other: &Sheet, x: i32, y: i32) {
        for oy in 0..other.h as i32 {
            for ox in 0..other.w as i32 {
                self.put(x + ox, y + oy, other.get(ox, oy));
            }
        }
    }

    /// Junta quadros do mesmo tamanho, `per_row` por linha.
    pub fn grid(frames: &[Sheet], per_row: usize) -> Sheet {
        let (w, h) = (frames[0].w, frames[0].h);
        let mut out = Sheet::new(w * per_row, h * frames.len().div_ceil(per_row));
        for (i, frame) in frames.iter().enumerate() {
            out.paste(frame, (i % per_row * w) as i32, (i / per_row * h) as i32);
        }
        out
    }

    /// Põe uma parte por cima, com uma linha escura onde ela cobre outra.
    pub fn lay(&mut self, part: &Part) {
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if part.sheet.full(x, y) || !self.full(x, y) {
                    continue;
                }
                let beside = [(0, 1), (0, -1), (1, 0), (-1, 0)]
                    .into_iter()
                    .find(|(dx, dy)| part.sheet.full(x + dx, y + dy));
                if let Some((dx, dy)) = beside {
                    self.put(x, y, part.edge(x + dx, y + dy));
                }
            }
        }
        self.paste(&part.sheet, 0, 0);
    }

    /// Põe uma parte por cima sem linha, para detalhes.
    pub fn lay_soft(&mut self, part: &Part) {
        self.paste(&part.sheet, 0, 0);
    }

    /// Contorna a silhueta inteira.
    pub fn outlined(self, rgb: u32) -> Sheet {
        let mut out = self.clone();
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let beside = [(0, 1), (0, -1), (1, 0), (-1, 0)]
                    .into_iter()
                    .any(|(dx, dy)| self.get(x + dx, y + dy)[3] == 255);
                if !self.full(x, y) && beside {
                    out.dot(x, y, rgb);
                }
            }
        }
        out
    }

    pub fn png(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.w as u32, self.h as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut w| w.write_image_data(self.pixels.as_flattened()))
            .expect("gravar em memória não falha");
        bytes
    }
}

/// Uma parte de um desenho, com o material de cada ponto para saber a cor do contorno.
pub struct Part {
    pub sheet: Sheet,
    edges: Vec<u32>,
    /// Se só pinta por cima do que a parte já tem.
    clip: bool,
}

pub type Point = (f32, f32);

fn tone_of(nx: f32, ny: f32, nz: f32) -> usize {
    let l = nx * LIGHT.0 + ny * LIGHT.1 + nz * LIGHT.2;
    match l {
        l if l < 0.12 => 1,
        l if l < 0.78 => 2,
        _ => 3,
    }
}

impl Part {
    pub fn new(w: usize, h: usize) -> Self {
        Part {
            sheet: Sheet::new(w, h),
            edges: vec![INK; w * h],
            clip: false,
        }
    }

    pub fn of(sheet: &Sheet) -> Self {
        Part::new(sheet.w, sheet.h)
    }

    /// Daqui em diante só pinta dentro do que já foi desenhado.
    pub fn inside(&mut self) -> &mut Self {
        self.clip = true;
        self
    }

    fn edge(&self, x: i32, y: i32) -> Rgba {
        hex(self.edges[y as usize * self.sheet.w + x as usize])
    }

    pub fn px(&mut self, x: i32, y: i32, ramp: Ramp, tone: usize) {
        if x < 0 || y < 0 || x as usize >= self.sheet.w || y as usize >= self.sheet.h {
            return;
        }
        if self.clip && !self.sheet.full(x, y) {
            return;
        }
        self.sheet.dot(x, y, ramp.0[tone]);
        self.edges[y as usize * self.sheet.w + x as usize] = ramp.0[0];
    }

    fn each(
        &mut self,
        (x0, y0, x1, y1): (f32, f32, f32, f32),
        mut f: impl FnMut(&mut Self, i32, i32),
    ) {
        let (w, h) = (self.sheet.w as i32, self.sheet.h as i32);
        for y in (y0.floor() as i32).max(0)..=(y1.ceil() as i32).min(h - 1) {
            for x in (x0.floor() as i32).max(0)..=(x1.ceil() as i32).min(w - 1) {
                f(self, x, y);
            }
        }
    }

    pub fn ball(&mut self, (cx, cy): Point, (rx, ry): Point, ramp: Ramp) -> &mut Self {
        self.each((cx - rx, cy - ry, cx + rx, cy + ry), |s, x, y| {
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let d = u * u + v * v;
            if d <= 1.0 {
                s.px(x, y, ramp, tone_of(u, v, (1.0 - d).sqrt()));
            }
        });
        self
    }

    /// Elipse de um tom só.
    pub fn disc(&mut self, (cx, cy): Point, (rx, ry): Point, ramp: Ramp, tone: usize) -> &mut Self {
        self.each((cx - rx, cy - ry, cx + rx, cy + ry), |s, x, y| {
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            if u * u + v * v <= 1.0 {
                s.px(x, y, ramp, tone);
            }
        });
        self
    }

    /// Braço, perna, galho: um cilindro que pode afinar.
    pub fn limb(&mut self, a: Point, ra: f32, b: Point, rb: f32, ramp: Ramp) -> &mut Self {
        let r = ra.max(rb);
        let area = (
            a.0.min(b.0) - r,
            a.1.min(b.1) - r,
            a.0.max(b.0) + r,
            a.1.max(b.1) + r,
        );
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (dx * dx + dy * dy).max(0.001);
        self.each(area, |s, x, y| {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
            let (ox, oy) = (px - dx * t, py - dy * t);
            let r = ra + (rb - ra) * t;
            let d = ox.hypot(oy) / r;
            if d <= 1.0 {
                s.px(x, y, ramp, tone_of(ox / r, oy / r, (1.0 - d * d).sqrt()));
            }
        });
        self
    }

    /// Linha de limbos por vários pontos, afinando do primeiro ao último.
    pub fn trail(&mut self, points: &[Point], from: f32, to: f32, ramp: Ramp) -> &mut Self {
        let n = (points.len() - 1) as f32;
        for (i, pair) in points.windows(2).enumerate() {
            let r = |i: f32| from + (to - from) * i / n;
            self.limb(pair[0], r(i as f32), pair[1], r(i as f32 + 1.0), ramp);
        }
        self
    }

    /// Polígono. `tone` recebe a posição de 0 a 1 dentro da caixa do polígono.
    pub fn poly_by(
        &mut self,
        points: &[Point],
        ramp: Ramp,
        tone: impl Fn(f32, f32) -> usize,
    ) -> &mut Self {
        let fold = |f: fn(f32, f32) -> f32, start: f32| {
            points
                .iter()
                .fold((start, start), |acc, p| (f(acc.0, p.0), f(acc.1, p.1)))
        };
        let (x0, y0) = fold(f32::min, f32::INFINITY);
        let (x1, y1) = fold(f32::max, f32::NEG_INFINITY);
        self.each((x0, y0, x1, y1), |s, x, y| {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut inside = false;
            for i in 0..points.len() {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            if inside {
                let (u, v) = (
                    (px - x0) / (x1 - x0).max(0.01),
                    (py - y0) / (y1 - y0).max(0.01),
                );
                s.px(x, y, ramp, tone(u, v));
            }
        });
        self
    }

    pub fn poly(&mut self, points: &[Point], ramp: Ramp, tone: usize) -> &mut Self {
        self.poly_by(points, ramp, |_, _| tone)
    }

    /// Polígono com luz à esquerda e sombra à direita.
    pub fn lit(&mut self, points: &[Point], ramp: Ramp) -> &mut Self {
        self.poly_by(points, ramp, |u, v| match u + v * 0.25 {
            t if t < 0.24 => 3,
            t if t > 0.84 => 1,
            _ => 2,
        })
    }

    pub fn line(&mut self, a: Point, b: Point, ramp: Ramp, tone: usize) -> &mut Self {
        let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0);
        for i in 0..=steps as i32 {
            let t = i as f32 / steps;
            let x = a.0 + (b.0 - a.0) * t;
            let y = a.1 + (b.1 - a.1) * t;
            self.px(x.floor() as i32, y.floor() as i32, ramp, tone);
        }
        self
    }

    pub fn dots(&mut self, spots: &[(i32, i32)], ramp: Ramp, tone: usize) -> &mut Self {
        for &(x, y) in spots {
            self.px(x, y, ramp, tone);
        }
        self
    }
}

/// Lâmina com fio, sulco e ponta, a partir da guarda.
pub fn blade(sheet: &mut Sheet, from: Point, angle: f32, len: f32, wide: f32, steel: Ramp) {
    let (sin, cos) = angle.sin_cos();
    let at = |along: f32, side: f32| {
        (
            from.0 + cos * along - sin * side,
            from.1 + sin * along + cos * side,
        )
    };
    let mut part = Part::of(sheet);
    part.poly(
        &[
            at(0.0, -wide),
            at(len - wide * 1.5, -wide),
            at(len, wide * 0.2),
            at(len - wide, wide),
            at(0.0, wide),
        ],
        steel,
        2,
    );
    part.inside();
    part.poly(
        &[
            at(0.0, -wide),
            at(len, -wide),
            at(len, -wide * 0.1),
            at(0.0, -wide * 0.1),
        ],
        steel,
        4,
    );
    sheet.lay(&part);
}

/// As cores do mundo. Sombras puxam para o violeta e luzes para o amarelo.
pub mod paint {
    use super::Ramp;

    pub const SKIN: Ramp = Ramp([0x7a3b45, 0xe09a80, 0xffd2ab, 0xffe6c9, 0xfff6e6]);
    pub const TAN: Ramp = Ramp([0x5e2b35, 0xb8705a, 0xe2a17a, 0xf5c094, 0xffdcb4]);
    pub const NIGHT: Ramp = Ramp([0x151026, 0x251f45, 0x3a3168, 0x5c50a0, 0x9a92e0]);
    pub const GOLDEN: Ramp = Ramp([0x7a4320, 0xd18a34, 0xf7c95c, 0xffe594, 0xfff8d2]);
    pub const FLAME: Ramp = Ramp([0x5c1430, 0xa82438, 0xe2453c, 0xff8148, 0xffc070]);
    pub const RED: Ramp = Ramp([0x560f30, 0x9c1f3f, 0xd93a48, 0xf66a5c, 0xffa184]);
    pub const NAVY: Ramp = Ramp([0x131437, 0x1f2a5e, 0x31488f, 0x4c70bd, 0x86a9e6]);
    pub const BLUE: Ramp = Ramp([0x15285c, 0x23499a, 0x3a78d0, 0x62a8ee, 0xa8dcff]);
    pub const STEEL: Ramp = Ramp([0x2c2d4d, 0x68709a, 0xa5b0cf, 0xd8e2f0, 0xffffff]);
    pub const IRON: Ramp = Ramp([0x1b1a33, 0x3a3b5c, 0x5e6288, 0x8a92b4, 0xc4cce2]);
    pub const CLOTH: Ramp = Ramp([0x514a72, 0xb3a9c8, 0xebe4ea, 0xfffbf2, 0xffffff]);
    pub const BONE: Ramp = Ramp([0x4a3b52, 0xb8a690, 0xe9dcbf, 0xfdf6df, 0xffffff]);
    pub const LEATHER: Ramp = Ramp([0x2f1626, 0x59303a, 0x8a5040, 0xb87850, 0xdca674]);
    pub const FUR: Ramp = Ramp([0x33203a, 0x6b5058, 0xa58a78, 0xd4bd9e, 0xf3e4c8]);
    pub const GRAY: Ramp = Ramp([0x25203c, 0x45405f, 0x686487, 0x908eb0, 0xc3c4da]);
    pub const LEAF: Ramp = Ramp([0x143a3a, 0x23694c, 0x3f9a50, 0x7cc957, 0xc6ec7a]);
    pub const MOSS: Ramp = Ramp([0x1c3340, 0x2f5a4c, 0x4c8252, 0x7dab5c, 0xb5d27a]);
    pub const JADE: Ramp = Ramp([0x0f3d4d, 0x17756b, 0x2cb383, 0x74e39a, 0xd8ffc4]);
    pub const PINK: Ramp = Ramp([0x7d2a5e, 0xd1608f, 0xf79cb8, 0xffc8d6, 0xfff0f2]);
    pub const PURPLE: Ramp = Ramp([0x26124a, 0x4b2a86, 0x7646bd, 0xa678e2, 0xdcb8ff]);
    pub const GOLD: Ramp = Ramp([0x5c2f1e, 0xb0702a, 0xecb23e, 0xffdf74, 0xfffbd0]);
    pub const STRAW: Ramp = Ramp([0x553126, 0xa06c3e, 0xd6a558, 0xf2d080, 0xfff0b4]);
    pub const EMBER: Ramp = Ramp([0x7a1f2c, 0xd9482e, 0xff8b36, 0xffd057, 0xfffbd4]);
    pub const WISP: Ramp = Ramp([0x23328a, 0x3b7be0, 0x6cc7ff, 0xbdf2ff, 0xffffff]);
    pub const TILE: Ramp = Ramp([0x15193a, 0x27325f, 0x3f5488, 0x6a86b5, 0xa9c4dc]);
    pub const WOOD: Ramp = Ramp([0x2a1529, 0x512c37, 0x7c4a40, 0xa66d4c, 0xcf9a68]);
    pub const STONE: Ramp = Ramp([0x24223f, 0x4d4d70, 0x7b7d9c, 0xa9aebf, 0xd6dbdf]);
    pub const BLOOD: Ramp = Ramp([0x3a0a24, 0x7a1534, 0xb92340, 0xe24a55, 0xff8f86]);
    pub const PALE: Ramp = Ramp([0x4b3f63, 0xa89bb5, 0xddd3dc, 0xf6f0f0, 0xffffff]);
    pub const AUTUMN: Ramp = Ramp([0x561332, 0xa3263a, 0xdf4c34, 0xff8a3a, 0xffcd62]);
}
