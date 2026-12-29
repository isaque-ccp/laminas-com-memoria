//! As quatro classes novas: Assassino, Arqueiro, Mago e Monge.
//! Quadros de 64×64 alinhados às mesmas poses e pontos de mão (`HANDS`) das três antigas.

use crate::figure::{CELL, Face, Pose, View, poses};
use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

/// Meio do quadro de 64×64.
const C: f32 = 32.0;

/// Paletas próprias das quatro classes novas, mantendo sombras frias e luzes quentes.
/// Carvão tem luzes um pouco mais altas para destacar sobre a pedra escura da Fortaleza.
pub(crate) const CHARCOAL: Ramp = Ramp([0x141022, 0x292440, 0x453f64, 0x6c6692, 0xa29cc8]);
pub(crate) const VIOLET: Ramp = Ramp([0x28104a, 0x58289c, 0x8d48de, 0xc082fa, 0xebd0ff]);
pub(crate) const FOREST: Ramp = Ramp([0x102c28, 0x1e5640, 0x32824a, 0x5eb256, 0xa8de74]);
pub(crate) const CHESTNUT: Ramp = Ramp([0x2c1424, 0x582a30, 0x8a453a, 0xc06e4e, 0xeaae78]);
pub(crate) const ARCANE: Ramp = Ramp([0x101134, 0x1a225c, 0x2a3c8c, 0x4664bc, 0x7c9ee4]);
pub(crate) const SAFFRON: Ramp = Ramp([0x5a2216, 0xb8581a, 0xea8e26, 0xffbe4a, 0xffec98]);
pub(crate) const BEADS: Ramp = Ramp([0x2c1018, 0x6a2226, 0xa63e30, 0xd8724a, 0xffb880]);
pub(crate) const ESPRESSO: Ramp = Ramp([0x160f22, 0x2d2034, 0x48354a, 0x6f556c, 0xa68ca4]);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hero {
    Assassin,
    Archer,
    Mage,
    Monk,
}

impl Hero {
    pub(crate) const ALL: [Hero; 4] = [Hero::Assassin, Hero::Archer, Hero::Mage, Hero::Monk];
}

pub(crate) struct Palette {
    pub(crate) skin: Ramp,
    pub(crate) hair: Ramp,
    pub(crate) eyes: Ramp,
    pub(crate) coat: Ramp,
    pub(crate) pants: Ramp,
    pub(crate) boots: Ramp,
}

pub(crate) fn palette(hero: Hero) -> Palette {
    match hero {
        Hero::Assassin => Palette {
            skin: SKIN,
            hair: NIGHT,
            eyes: JADE,
            coat: CHARCOAL,
            pants: CHARCOAL,
            boots: CHARCOAL,
        },
        Hero::Archer => Palette {
            skin: SKIN,
            hair: CHESTNUT,
            eyes: GOLD,
            coat: FOREST,
            pants: MOSS,
            boots: LEATHER,
        },
        Hero::Mage => Palette {
            skin: SKIN,
            hair: PALE,
            eyes: EMBER,
            coat: ARCANE,
            pants: NIGHT,
            boots: LEATHER,
        },
        Hero::Monk => Palette {
            skin: TAN,
            hair: ESPRESSO,
            eyes: BLUE,
            coat: SAFFRON,
            pants: CLOTH,
            boots: LEATHER,
        },
    }
}

fn part() -> Part {
    Part::new(CELL, CELL)
}

/// Os 48 quadros de cada classe nova, na ordem de `ClassId`:
/// Assassino, Arqueiro, Mago e Monge.
pub fn frames() -> Vec<Sheet> {
    let mut out = Vec::with_capacity(4 * 48);
    for hero in Hero::ALL {
        for view in [View::Front, View::Side, View::Back] {
            let view_poses = poses(view);
            out.extend(view_poses.iter().map(|pose| draw_hero(hero, view, *pose)));
            out.push(rolling(hero));
            let side = view == View::Side;
            out.push(draw_hero(
                hero,
                view,
                Pose {
                    down: 2.0,
                    lean: if side { -3.0 } else { 1.0 },
                    feet: if side {
                        [(-4.0, 0.0), (5.0, 1.0)]
                    } else {
                        [(-1.5, 0.0), (1.5, 0.0)]
                    },
                    weapon: (C - 11.0, 42.0),
                    other: (C + 11.0, 41.0),
                    wind: 2.0,
                    face: Face::Pain,
                },
            ));
        }
    }
    out
}

struct Rig {
    hero: Hero,
    view: View,
    pose: Pose,
    c: Palette,
    out: Sheet,
}

fn draw_hero(hero: Hero, view: View, pose: Pose) -> Sheet {
    let mut rig = Rig {
        hero,
        view,
        pose,
        c: palette(hero),
        out: Sheet::new(CELL, CELL),
    };
    let behind = view != View::Back;
    if behind {
        rig.flowing();
    }
    if view == View::Side {
        rig.arm(false);
    }
    rig.legs();
    if view == View::Back {
        rig.arm(true);
        rig.arm(false);
    }
    rig.torso();
    if view == View::Front {
        rig.arm(false);
        rig.arm(true);
    }
    rig.collar();
    if !behind {
        rig.flowing();
    }
    rig.head();
    if view == View::Side {
        rig.arm(true);
    }
    rig.out.outlined(INK)
}

impl Rig {
    fn up(&self, x: f32, y: f32) -> Point {
        (C + x + self.pose.lean, y + self.pose.down)
    }

    fn ups(&self, points: &[Point]) -> Vec<Point> {
        points.iter().map(|p| self.up(p.0, p.1)).collect()
    }

    fn lay(&mut self, p: Part) {
        self.out.lay(&p);
    }

    fn wave(&self, offset: f32) -> f32 {
        (self.pose.wind + offset * 1.3).sin()
    }

    /// Cachecol longo em faixa única com curva em S viva (diferente das duas fitas retas do Ronin).
    fn scarf_banner(&mut self, points: &[Point], from: f32, to: f32, ramp: Ramp) {
        let w = self.pose.wind;
        let moved: Vec<Point> = points
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| self.up(x, y + (w + i as f32 * 1.35).sin() * i as f32 * 0.95))
            .collect();
        let mut p = part();
        p.trail(&moved, from, to, ramp);
        p.inside();
        for pair in moved.windows(2) {
            p.line((pair[0].0, pair[0].1 + 1.0), (pair[1].0, pair[1].1 + 1.0), ramp, 1);
        }
        self.lay(p);
    }

    /// Elementos esvoaçantes ou nas costas: cachecol longo, capa curta e aljava, faixa do monge.
    fn flowing(&mut self) {
        let s0 = self.wave(0.0);
        let s1 = self.wave(1.0);
        match (self.hero, self.view) {
            (Hero::Assassin, View::Front) => {
                // Cauda longa violeta saindo em onda em S fluida.
                self.scarf_banner(
                    &[
                        (4.5, 35.0),
                        (11.5, 37.0),
                        (18.0, 35.5),
                        (23.5, 40.5),
                        (26.8, 46.5),
                    ],
                    3.7,
                    1.1,
                    VIOLET,
                );
            }
            (Hero::Assassin, View::Side) => {
                self.scarf_banner(
                    &[
                        (-3.5, 35.0),
                        (-11.0, 35.5),
                        (-17.5, 40.0),
                        (-21.5, 45.5),
                        (-24.8, 46.5),
                    ],
                    3.8,
                    1.1,
                    VIOLET,
                );
            }
            (Hero::Assassin, View::Back) => {
                self.scarf_banner(
                    &[
                        (-1.5, 34.0),
                        (-7.5, 39.0),
                        (-13.5, 45.5),
                        (-18.5, 50.5),
                    ],
                    3.8,
                    1.2,
                    VIOLET,
                );
                let mut p = part();
                p.disc(self.up(0.0, 34.5), (1.8, 1.5), STEEL, 3);
                self.lay(p);
            }
            (Hero::Archer, View::Front) => {
                // Aljava espiando atrás do ombro esquerdo (direita do quadro) com penas de flechas.
                self.quiver_front();
                // Capa curta de caçador, terminando na altura do quadril com corte angular.
                let mut p = part();
                p.lit(
                    &self.ups(&[
                        (-9.5, 34.0),
                        (9.5, 34.0),
                        (13.5 + s0, 46.0),
                        (8.0, 48.0),
                        (-8.0, 48.0),
                        (-13.5 + s0, 46.0),
                    ]),
                    FOREST,
                );
                p.inside();
                p.line(
                    self.up(-13.0 + s0, 45.8),
                    self.up(13.0 + s0, 45.8),
                    LEATHER,
                    2,
                );
                self.lay(p);
            }
            (Hero::Archer, View::Side) => {
                // Capa curta de caçador esvoaçando até o quadril (mais curta que a do Cavaleiro).
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (1.5, 33.5),
                        (-6.5, 33.5),
                        (-14.5, 40.5 + s0 * 1.3),
                        (-19.5, 46.5 + s1 * 1.4),
                        (-11.0, 47.5),
                        (-2.0, 43.5),
                    ]),
                    FOREST,
                    |u, v| {
                        if u + v * 0.3 > 0.85 {
                            1
                        } else if u < 0.35 {
                            3
                        } else {
                            2
                        }
                    },
                );
                p.inside();
                p.line(
                    self.up(-18.5, 46.0 + s1 * 1.4),
                    self.up(-10.0, 47.0),
                    LEATHER,
                    2,
                );
                self.lay(p);
                self.quiver_side();
            }
            (Hero::Archer, View::Back) => {
                // Capa curta em ponta dupla com aljava atravessada por cima.
                let mut p = part();
                p.lit(
                    &self.ups(&[
                        (-9.5, 33.5),
                        (9.5, 33.5),
                        (12.5 + s0, 45.5),
                        (5.5, 48.0),
                        (0.0, 45.5),
                        (-5.5, 48.0),
                        (-12.5 + s0, 45.5),
                    ]),
                    FOREST,
                );
                p.inside();
                for x in [-5.0, 5.0] {
                    p.line(self.up(x, 36.0), self.up(x * 1.3 + s0, 47.0), FOREST, 1);
                }
                p.line(
                    self.up(-12.0 + s0, 45.5),
                    self.up(12.0 + s0, 45.5),
                    LEATHER,
                    2,
                );
                self.lay(p);
                self.quiver_back();
            }
            (Hero::Monk, View::Side) => {
                // Ponta curta da faixa caindo junto ao quadril com leve balanço no passo.
                let mut p = part();
                p.poly(
                    &self.ups(&[
                        (-5.5, 42.5),
                        (-2.5, 42.5),
                        (-5.0 + s0 * 1.4, 51.5),
                        (-9.2 + s1 * 1.6, 50.8),
                    ]),
                    SAFFRON,
                    2,
                );
                p.inside();
                p.line(
                    self.up(-8.2 + s1 * 1.6, 50.2),
                    self.up(-5.2 + s0 * 1.4, 51.0),
                    CLOTH,
                    3,
                );
                self.lay(p);
            }
            (Hero::Monk, View::Back) => {
                // Nó da faixa açafrão caindo limpo no centro das costas.
                let mut p = part();
                p.ball(self.up(0.0, 43.2), (2.8, 2.2), SAFFRON);
                p.poly(
                    &self.ups(&[
                        (-2.2, 43.5),
                        (2.2, 43.5),
                        (3.6 + s0 * 0.8, 52.0),
                        (-2.8 + s0 * 0.8, 52.0),
                    ]),
                    SAFFRON,
                    2,
                );
                p.inside();
                p.line(self.up(0.0, 44.0), self.up(0.4 + s0 * 0.8, 51.5), SAFFRON, 1);
                p.line(
                    self.up(-2.5 + s0 * 0.8, 51.2),
                    self.up(3.2 + s0 * 0.8, 51.2),
                    CLOTH,
                    3,
                );
                self.lay(p);
            }
            _ => {}
        }
    }

    fn quiver_front(&mut self) {
        let mut p = part();
        for (ox, oy) in [(9.5, 22.5), (13.0, 24.5), (15.5, 27.5)] {
            p.limb(
                self.up(ox - 2.5, oy + 4.5),
                1.0,
                self.up(ox, oy),
                1.0,
                WOOD,
            );
            p.poly(
                &self.ups(&[
                    (ox - 1.5, oy + 0.5),
                    (ox + 1.8, oy - 1.6),
                    (ox + 2.4, oy + 1.2),
                    (ox - 0.4, oy + 2.4),
                ]),
                CLOTH,
                3,
            );
            p.line(
                self.up(ox - 0.5, oy + 1.0),
                self.up(ox + 1.5, oy - 0.8),
                RED,
                2,
            );
        }
        self.lay(p);
        let mut p = part();
        p.limb(self.up(6.0, 35.0), 3.4, self.up(11.0, 28.0), 3.2, LEATHER);
        p.inside();
        p.line(self.up(8.0, 28.5), self.up(13.5, 28.5), GOLD, 2);
        self.lay(p);
    }

    fn quiver_side(&mut self) {
        let mut p = part();
        for (ox, oy) in [(-11.0, 22.0), (-14.2, 24.5), (-16.0, 28.0)] {
            p.limb(
                self.up(ox + 3.0, oy + 4.0),
                1.0,
                self.up(ox, oy),
                1.0,
                WOOD,
            );
            p.poly(
                &self.ups(&[
                    (ox + 1.5, oy + 0.5),
                    (ox - 1.8, oy - 1.6),
                    (ox - 2.4, oy + 1.2),
                    (ox + 0.4, oy + 2.4),
                ]),
                CLOTH,
                3,
            );
            p.line(
                self.up(ox + 0.5, oy + 1.0),
                self.up(ox - 1.5, oy - 0.8),
                RED,
                2,
            );
        }
        self.lay(p);
        let mut p = part();
        p.limb(self.up(-4.5, 41.0), 3.2, self.up(-11.2, 28.0), 3.6, LEATHER);
        p.inside();
        p.line(self.up(-14.2, 28.5), self.up(-8.0, 30.0), GOLD, 2);
        self.lay(p);
    }

    fn quiver_back(&mut self) {
        let mut p = part();
        for (ox, oy) in [(8.0, 22.0), (11.5, 24.0), (14.2, 27.0), (6.0, 24.2)] {
            p.limb(
                self.up(ox - 2.0, oy + 5.0),
                0.9,
                self.up(ox, oy),
                0.9,
                WOOD,
            );
            p.poly(
                &self.ups(&[
                    (ox - 1.2, oy + 0.6),
                    (ox + 1.8, oy - 1.5),
                    (ox + 2.2, oy + 1.2),
                    (ox - 0.3, oy + 2.2),
                ]),
                CLOTH,
                3,
            );
            p.line(
                self.up(ox - 0.4, oy + 0.9),
                self.up(ox + 1.4, oy - 0.7),
                RED,
                2,
            );
        }
        self.lay(p);
        let mut p = part();
        p.limb(self.up(7.5, 33.0), 1.4, self.up(-7.5, 44.5), 1.4, LEATHER);
        p.limb(self.up(-5.0, 44.0), 3.1, self.up(9.0, 28.8), 3.7, LEATHER);
        p.inside();
        p.line(self.up(5.5, 29.2), self.up(12.2, 31.2), GOLD, 2);
        p.line(self.up(-1.0, 37.0), self.up(4.5, 39.5), LEATHER, 1);
        self.lay(p);
    }

    fn legs(&mut self) {
        let side = self.view == View::Side;
        let hip_y = 45.0 + self.pose.down * 0.6;
        let tall_boots = matches!(self.hero, Hero::Archer | Hero::Assassin);
        let wide_pants = self.hero == Hero::Monk;
        let under_robe = self.hero == Hero::Mage;
        for i in [1, 0] {
            let (dx, lift) = self.pose.feet[i];
            let sign = if i == 0 { -1.0 } else { 1.0 };
            let hip = if side {
                (C + self.pose.lean * 0.5, hip_y)
            } else {
                (C + sign * 3.6 + self.pose.lean * 0.4, hip_y)
            };
            let foot = if side {
                (C + dx, 53.0 - lift)
            } else {
                (C + sign * 4.4 + dx, 53.0 - lift)
            };
            let mut p = part();
            let toe = if side { 1.8 } else { 0.0 };
            p.ball(
                (foot.0 + toe, foot.1 + 1.0),
                (if side { 3.9 } else { 3.3 }, 2.3),
                self.c.boots,
            );
            if tall_boots {
                p.limb((foot.0, foot.1 - 4.0), 2.9, foot, 2.7, self.c.boots);
                if self.hero == Hero::Assassin {
                    p.inside();
                    p.line(
                        (foot.0 - 3.0, foot.1 - 3.6),
                        (foot.0 + 3.0, foot.1 - 3.6),
                        VIOLET,
                        3,
                    );
                }
            } else if self.hero == Hero::Monk {
                p.limb((foot.0, foot.1 - 3.2), 2.5, foot, 2.4, CLOTH);
                p.inside();
                p.line(
                    (foot.0 - 2.8, foot.1 - 2.0),
                    (foot.0 + 2.8, foot.1 - 1.0),
                    SAFFRON,
                    2,
                );
            }
            self.lay(p);
            if under_robe {
                continue;
            }
            let mut p = part();
            let ankle = (foot.0, foot.1 - if tall_boots { 4.0 } else { 2.4 });
            let knee = (
                (hip.0 + ankle.0) / 2.0 + if side { lift * 0.6 + 0.6 } else { 0.0 },
                (hip.1 + ankle.1) / 2.0 - lift * 0.3,
            );
            if wide_pants {
                p.limb(hip, 4.0, knee, 4.4, self.c.pants);
                p.limb(knee, 4.2, ankle, 2.9, self.c.pants);
                p.inside();
                p.line((hip.0, hip.1), (knee.0 - 0.5, knee.1 + 3.0), self.c.pants, 1);
            } else {
                p.limb(hip, 3.5, knee, 3.1, self.c.pants);
                p.limb(knee, 3.1, ankle, 2.7, self.c.pants);
            }
            self.lay(p);
        }
    }

    fn torso(&mut self) {
        let side = self.view == View::Side;
        let k = if side { 0.76 } else { 1.0 };
        let shape = |this: &Self, points: &[Point]| -> Vec<Point> {
            points.iter().map(|p| this.up(p.0 * k, p.1)).collect()
        };
        match self.hero {
            Hero::Assassin => {
                // Pontas da túnica leve de carvão com borda violeta brilhante.
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[
                            (-7.0, 43.0),
                            (7.0, 43.0),
                            (9.0, 50.0),
                            (2.0, 48.0),
                            (0.0, 46.5),
                            (-2.0, 48.0),
                            (-9.0, 50.0),
                        ],
                    ),
                    CHARCOAL,
                );
                p.inside();
                p.line(self.up(-8.5 * k, 49.0), self.up(8.5 * k, 49.0), VIOLET, 3);
                self.lay(p);
                // Couraça leve ajustada em carvão com placas de aço-escuro e correias violeta.
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[(-7.2, 33.5), (7.2, 33.5), (6.8, 44.5), (-6.8, 44.5)],
                    ),
                    CHARCOAL,
                );
                p.inside();
                if self.view == View::Front {
                    p.poly(
                        &shape(
                            self,
                            &[(-4.6, 34.5), (4.6, 34.5), (3.4, 41.2), (-3.4, 41.2)],
                        ),
                        IRON,
                        2,
                    );
                    p.line(self.up(-4.8, 35.0), self.up(4.8, 41.5), STEEL, 3);
                    p.line(self.up(4.8, 35.0), self.up(-4.8, 41.5), IRON, 3);
                    p.disc(self.up(0.0, 38.2), (1.3, 1.3), VIOLET, 4);
                }
                p.poly_by(
                    &shape(
                        self,
                        &[(-7.5, 42.0), (7.5, 42.0), (7.5, 44.5), (-7.5, 44.5)],
                    ),
                    VIOLET,
                    |u, _| if u > 0.72 { 1 } else { 2 },
                );
                p.disc(self.up(0.0, 43.2), (1.5, 1.3), STEEL, 4);
                self.lay(p);
            }
            Hero::Archer => {
                // Barra verde-floresta fendida da túnica de caçador.
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[
                            (-7.5, 43.0),
                            (7.5, 43.0),
                            (9.0, 49.5),
                            (1.5, 49.0),
                            (0.0, 47.0),
                            (-1.5, 49.0),
                            (-9.0, 49.5),
                        ],
                    ),
                    FOREST,
                );
                p.inside();
                p.line(self.up(-8.5 * k, 48.5), self.up(8.5 * k, 48.5), LEATHER, 2);
                self.lay(p);
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[(-7.5, 33.5), (7.5, 33.5), (7.0, 44.5), (-7.0, 44.5)],
                    ),
                    FOREST,
                );
                p.inside();
                if self.view == View::Front {
                    p.poly(
                        &shape(self, &[(-2.8, 33.5), (2.8, 33.5), (0.0, 39.0)]),
                        CLOTH,
                        2,
                    );
                    p.poly(
                        &shape(
                            self,
                            &[(3.5, 33.5), (6.2, 33.5), (-3.8, 43.5), (-6.5, 43.5)],
                        ),
                        LEATHER,
                        2,
                    );
                    p.line(self.up(4.5, 34.0), self.up(-4.5, 43.0), LEATHER, 3);
                }
                p.poly_by(
                    &shape(
                        self,
                        &[(-7.8, 41.8), (7.8, 41.8), (7.8, 44.8), (-7.8, 44.8)],
                    ),
                    LEATHER,
                    |u, _| if u > 0.75 { 1 } else { 2 },
                );
                p.disc(self.up(0.0, 43.3), (1.7, 1.5), GOLD, 3);
                self.lay(p);
            }
            Hero::Mage => {
                // Manto comprido azul profundo com caimento em A e barra larga balançando ao vento.
                let sway = self.wave(0.0) * 3.0;
                let sway2 = self.wave(1.1) * 2.0;
                let stride = (self.pose.feet[0].0 - self.pose.feet[1].0).abs() * 0.16;
                let mut p = part();
                let hem = if side {
                    self.ups(&[
                        (-6.0, 33.5),
                        (6.0, 33.5),
                        (8.0 + sway * 0.35, 43.5),
                        (11.4 + stride + sway * 0.6, 52.4),
                        (3.8 + sway2 * 0.5, 53.6),
                        (-4.5 + sway * 0.65, 52.6),
                        (-13.6 - stride + sway, 51.6),
                        (-9.2 + sway * 0.45, 43.5),
                    ])
                } else {
                    self.ups(&[
                        (-7.0, 33.5),
                        (7.0, 33.5),
                        (8.8 + sway * 0.35, 43.5),
                        (13.0 + sway, 52.4),
                        (5.5 + sway2 * 0.5, 53.6),
                        (0.0 + sway * 0.45, 52.8),
                        (-5.5 - sway2 * 0.5, 53.6),
                        (-13.0 + sway, 52.4),
                        (-8.8 + sway * 0.35, 43.5),
                    ])
                };
                p.lit(&hem, ARCANE);
                p.inside();
                if !side {
                    p.line(self.up(-4.5, 42.0), self.up(-7.8 + sway, 53.0), ARCANE, 1);
                    p.line(self.up(4.5, 42.0), self.up(7.8 + sway, 53.0), ARCANE, 1);
                } else {
                    p.line(self.up(-2.0, 41.0), self.up(-6.2 + sway, 52.5), ARCANE, 1);
                    p.line(self.up(3.0, 42.0), self.up(6.0 + sway * 0.5, 52.5), ARCANE, 3);
                }
                // Debrum laranja-brasa na barra inteira.
                p.poly(
                    &self.ups(&[
                        (-17.0, 50.0),
                        (17.0, 50.0),
                        (17.0, 54.2),
                        (-17.0, 54.2),
                    ]),
                    EMBER,
                    2,
                );
                p.line(self.up(-16.0, 50.4), self.up(16.0, 50.4), EMBER, 3);
                if self.view == View::Front {
                    p.poly(
                        &self.ups(&[
                            (-2.2, 34.0),
                            (2.2, 34.0),
                            (2.8 + sway * 0.4, 51.0),
                            (-2.8 + sway * 0.4, 51.0),
                        ]),
                        ARCANE,
                        1,
                    );
                    p.line(
                        self.up(-2.2, 34.0),
                        self.up(-2.7 + sway * 0.4, 50.5),
                        EMBER,
                        2,
                    );
                    p.line(
                        self.up(2.2, 34.0),
                        self.up(2.7 + sway * 0.4, 50.5),
                        EMBER,
                        2,
                    );
                    for y in [38.0, 46.5] {
                        p.disc(self.up(sway * 0.15, y), (1.3, 1.3), EMBER, 3);
                    }
                } else if self.view == View::Back {
                    // Emblema rúnico discreto em brasa nas costas do manto.
                    let (rx, ry) = self.up(sway * 0.2, 47.0);
                    p.poly(
                        &[
                            (rx, ry - 2.6),
                            (rx + 2.4, ry),
                            (rx, ry + 2.6),
                            (rx - 2.4, ry),
                        ],
                        EMBER,
                        3,
                    );
                    p.disc((rx, ry), (1.0, 1.0), ARCANE, 2);
                }
                p.poly(
                    &shape(
                        self,
                        &[(-8.0, 41.5), (8.0, 41.5), (8.2, 43.8), (-8.2, 43.8)],
                    ),
                    EMBER,
                    2,
                );
                p.disc(self.up(0.0, 42.6), (1.6, 1.4), GOLD, 3);
                self.lay(p);
            }
            Hero::Monk => {
                // Aba branca e ponta da faixa açafrão sobre as calças largas.
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[(-7.2, 42.5), (7.2, 42.5), (8.2, 48.5), (-8.2, 48.5)],
                    ),
                    CLOTH,
                );
                if self.view == View::Front {
                    p.poly(
                        &shape(
                            self,
                            &[(-2.2, 43.0), (2.2, 43.0), (3.0, 51.0), (-2.5, 50.5)],
                        ),
                        SAFFRON,
                        2,
                    );
                }
                self.lay(p);
                // Tronco: ombro direito nu bem visível e manto açafrão cruzando do ombro esquerdo.
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[(-7.8, 33.5), (7.8, 33.5), (6.8, 44.0), (-6.8, 44.0)],
                    ),
                    self.c.skin,
                );
                p.inside();
                match self.view {
                    View::Front => {
                        // Sombra sutil do peitoral no ombro nu.
                        p.line(self.up(-4.5, 37.5), self.up(-1.5, 38.0), self.c.skin, 1);
                        p.poly(
                            &shape(
                                self,
                                &[(-7.5, 39.5), (7.5, 39.5), (7.5, 44.0), (-7.5, 44.0)],
                            ),
                            CLOTH,
                            2,
                        );
                        p.lit(
                            &shape(
                                self,
                                &[
                                    (1.5, 33.0),
                                    (8.5, 33.0),
                                    (8.0, 43.5),
                                    (-7.5, 43.5),
                                    (-7.5, 41.0),
                                ],
                            ),
                            SAFFRON,
                        );
                        p.line(self.up(1.5, 33.5), self.up(-7.0, 41.2), SAFFRON, 3);
                    }
                    View::Side => {
                        p.poly(
                            &shape(
                                self,
                                &[(-7.5, 39.0), (7.5, 39.0), (7.5, 44.0), (-7.5, 44.0)],
                            ),
                            CLOTH,
                            2,
                        );
                        p.lit(
                            &shape(
                                self,
                                &[
                                    (-8.0, 33.0),
                                    (0.5, 33.0),
                                    (7.5, 39.5),
                                    (7.5, 43.5),
                                    (-8.0, 43.5),
                                ],
                            ),
                            SAFFRON,
                        );
                    }
                    View::Back => {
                        p.poly(
                            &shape(
                                self,
                                &[(-7.5, 39.5), (7.5, 39.5), (7.5, 44.0), (-7.5, 44.0)],
                            ),
                            CLOTH,
                            2,
                        );
                        p.lit(
                            &shape(
                                self,
                                &[
                                    (-8.5, 33.0),
                                    (-1.5, 33.0),
                                    (7.5, 41.0),
                                    (7.5, 43.5),
                                    (-8.0, 43.5),
                                ],
                            ),
                            SAFFRON,
                        );
                    }
                }
                p.poly_by(
                    &shape(
                        self,
                        &[(-7.8, 41.5), (7.8, 41.5), (7.8, 44.5), (-7.8, 44.5)],
                    ),
                    SAFFRON,
                    |u, _| if u > 0.72 { 1 } else { 2 },
                );
                p.line(self.up(-7.5 * k, 41.8), self.up(7.5 * k, 41.8), CLOTH, 3);
                self.lay(p);
            }
        }
    }

    fn arm(&mut self, weapon: bool) {
        let hand = if weapon {
            self.pose.weapon
        } else {
            self.pose.other
        };
        let from = match self.view {
            View::Side => self.up(if weapon { -0.5 } else { 1.5 }, 36.5),
            View::Front => self.up(if weapon { -7.8 } else { 7.8 }, 36.0),
            View::Back => self.up(if weapon { 7.8 } else { -7.8 }, 36.0),
        };
        let elbow = (
            (from.0 + hand.0) / 2.0
                + if self.view == View::Side {
                    -1.0
                } else {
                    (from.0 - C).signum()
                },
            (from.1 + hand.1) / 2.0 + 0.8,
        );
        match self.hero {
            Hero::Assassin => {
                // Manga justa de carvão e braçadeira de aço-escuro com detalhe violeta (sem marrom).
                let mut p = part();
                p.limb(from, 2.8, elbow, 2.6, CHARCOAL);
                p.limb(elbow, 2.6, hand, 2.4, IRON);
                p.ball(hand, (2.3, 2.3), CHARCOAL);
                p.inside();
                p.line(
                    (elbow.0 - 1.5, elbow.1 + 1.0),
                    (elbow.0 + 1.5, elbow.1 + 1.0),
                    VIOLET,
                    3,
                );
                self.lay(p);
                let mut p = part();
                p.ball((from.0, from.1 - 0.6), (3.5, 2.8), CHARCOAL);
                p.inside();
                p.line(
                    (from.0 - 3.5, from.1 + 1.0),
                    (from.0 + 3.5, from.1 + 1.0),
                    VIOLET,
                    3,
                );
                self.lay(p);
            }
            Hero::Archer => {
                let mut p = part();
                p.limb(from, 2.9, elbow, 2.7, FOREST);
                let cuff = (elbow.0 * 0.4 + hand.0 * 0.6, elbow.1 * 0.4 + hand.1 * 0.6);
                p.limb(elbow, 2.7, cuff, 2.7, LEATHER);
                p.limb(cuff, 2.5, hand, 2.2, self.c.skin);
                p.ball(hand, (2.3, 2.3), self.c.skin);
                self.lay(p);
            }
            Hero::Mage => {
                let sleeve = (
                    elbow.0 * 0.35 + hand.0 * 0.65,
                    elbow.1 * 0.35 + hand.1 * 0.65,
                );
                let mut p = part();
                p.limb(from, 3.2, elbow, 3.5, ARCANE);
                p.limb(elbow, 3.5, sleeve, 4.1, ARCANE);
                p.inside();
                let dir = (sleeve.0 - elbow.0, sleeve.1 - elbow.1);
                let len = dir.0.hypot(dir.1).max(0.1);
                let tip = (sleeve.0 + dir.0 / len * 3.0, sleeve.1 + dir.1 / len * 3.0);
                p.disc(tip, (3.2, 1.5), EMBER, 3);
                self.lay(p);
                let mut p = part();
                p.ball((hand.0, hand.1 + 0.5), (2.2, 2.2), self.c.skin);
                self.lay(p);
            }
            Hero::Monk => {
                let mut p = part();
                p.limb(from, 3.2, elbow, 2.8, self.c.skin);
                let wrap_start = (
                    elbow.0 * 0.72 + hand.0 * 0.28,
                    elbow.1 * 0.72 + hand.1 * 0.28,
                );
                p.limb(elbow, 2.8, wrap_start, 2.7, self.c.skin);
                // Faixas firmes no antebraço e nos nós dos dedos, com dobras marcadas.
                p.limb(wrap_start, 2.8, hand, 2.5, CLOTH);
                p.ball(hand, (2.4, 2.4), CLOTH);
                p.inside();
                let mid = (
                    (wrap_start.0 + hand.0) * 0.5,
                    (wrap_start.1 + hand.1) * 0.5,
                );
                p.line(
                    (wrap_start.0 - 2.0, wrap_start.1),
                    (wrap_start.0 + 2.0, wrap_start.1 + 1.4),
                    CLOTH,
                    1,
                );
                p.line(
                    (mid.0 - 2.0, mid.1 - 0.8),
                    (mid.0 + 2.0, mid.1 + 1.0),
                    CLOTH,
                    1,
                );
                p.line(
                    (hand.0 - 1.5, hand.1 - 0.6),
                    (hand.0 + 1.5, hand.1 + 0.8),
                    CLOTH,
                    1,
                );
                self.lay(p);
                // Ombro nu firme no lado descoberto; pano açafrão só no outro ombro.
                if weapon {
                    let mut p = part();
                    p.ball((from.0, from.1 - 0.5), (3.4, 3.0), self.c.skin);
                    self.lay(p);
                } else {
                    let mut p = part();
                    p.ball((from.0, from.1 - 0.4), (3.9, 3.3), SAFFRON);
                    self.lay(p);
                }
            }
        }
    }

    fn collar(&mut self) {
        let k = if self.view == View::Side { 0.75 } else { 1.0 };
        match self.hero {
            Hero::Assassin => {
                let mut p = part();
                p.ball(self.up(0.0, 33.8), (8.4 * k, 3.8), VIOLET);
                p.inside();
                p.line(self.up(-6.5 * k, 34.2), self.up(2.5 * k, 36.0), VIOLET, 1);
                p.line(self.up(-5.0 * k, 32.6), self.up(4.0 * k, 33.0), VIOLET, 3);
                self.lay(p);
            }
            Hero::Archer => {
                let mut p = part();
                p.poly(
                    &self.ups(&[
                        (-8.5 * k, 33.5),
                        (8.5 * k, 33.5),
                        (9.5 * k, 37.0),
                        (0.0, 38.0),
                        (-9.5 * k, 37.0),
                    ]),
                    FOREST,
                    2,
                );
                p.inside();
                p.line(self.up(-8.0 * k, 36.5), self.up(8.0 * k, 36.5), FOREST, 1);
                if self.view == View::Front {
                    p.disc(self.up(0.0, 35.8), (1.7, 1.5), GOLD, 3);
                }
                self.lay(p);
            }
            Hero::Mage => {
                let mut p = part();
                p.poly(
                    &self.ups(&[
                        (-9.2 * k, 33.5),
                        (9.2 * k, 33.5),
                        (10.5 * k, 38.2),
                        (0.0, 39.8),
                        (-10.5 * k, 38.2),
                    ]),
                    ARCANE,
                    2,
                );
                p.inside();
                p.line(self.up(-10.0 * k, 37.6), self.up(0.0, 39.2), EMBER, 3);
                p.line(self.up(0.0, 39.2), self.up(10.0 * k, 37.6), EMBER, 2);
                if self.view == View::Front {
                    p.disc(self.up(0.0, 35.5), (1.6, 1.6), EMBER, 3);
                }
                self.lay(p);
            }
            Hero::Monk => {
                // Contas de madeira separadas em curva U sobre o peito, deixando o ombro nu livre.
                let spots: &[Point] = match self.view {
                    View::Front => &[
                        (-5.2, 33.8),
                        (-3.4, 36.0),
                        (-1.2, 37.6),
                        (1.2, 37.6),
                        (3.4, 36.0),
                        (5.2, 33.8),
                    ],
                    View::Side => &[(-4.2, 33.6), (-1.4, 35.4), (1.8, 36.6), (4.8, 35.0)],
                    View::Back => &[
                        (-5.6, 33.4),
                        (-2.8, 35.0),
                        (0.0, 35.6),
                        (2.8, 35.0),
                        (5.6, 33.4),
                    ],
                };
                for &(bx, by) in spots {
                    let mut p = part();
                    p.ball(self.up(bx, by), (1.7, 1.7), BEADS);
                    self.lay(p);
                }
            }
        }
    }

    fn head(&mut self) {
        match self.view {
            View::Front => self.head_front(),
            View::Side => self.head_side(),
            View::Back => self.head_back(),
        }
    }

    fn head_front(&mut self) {
        let hair = self.c.hair;
        match self.hero {
            Hero::Assassin => {
                let mut p = part();
                p.poly(
                    &self.ups(&[
                        (-12.2, 29.0),
                        (-12.2, 16.5),
                        (-5.5, 8.5),
                        (2.5, 5.5),
                        (9.5, 11.0),
                        (12.2, 18.5),
                        (12.2, 29.0),
                        (8.0, 34.0),
                        (-8.0, 34.0),
                    ]),
                    CHARCOAL,
                    1,
                );
                self.lay(p);
            }
            Hero::Mage => {
                let mut p = part();
                p.ball(self.up(0.0, 22.0), (10.8, 10.2), hair);
                for side in [-1.0, 1.0] {
                    p.poly(
                        &self.ups(&[
                            (side * 6.5, 22.0),
                            (side * 11.5, 24.0),
                            (side * 11.0, 36.0),
                            (side * 7.5, 34.0),
                        ]),
                        hair,
                        if side < 0.0 { 2 } else { 1 },
                    );
                }
                self.lay(p);
            }
            Hero::Archer => {
                let mut p = part();
                p.ball(self.up(0.0, 22.0), (10.8, 10.2), hair);
                self.lay(p);
            }
            Hero::Monk => {
                let mut p = part();
                p.ball(self.up(0.0, 22.0), (10.2, 9.8), hair);
                self.lay(p);
            }
        }
        if self.hero != Hero::Assassin {
            let mut p = part();
            p.ball(self.up(-8.8, 26.5), (1.9, 2.5), self.c.skin);
            p.ball(self.up(8.8, 26.5), (1.9, 2.5), self.c.skin);
            self.lay(p);
        }
        let mut p = part();
        p.ball(self.up(0.0, 23.5), (8.8, 8.3), self.c.skin);
        p.poly(
            &self.ups(&[
                (-8.4, 25.0),
                (8.4, 25.0),
                (5.8, 31.0),
                (2.0, 33.3),
                (-2.0, 33.3),
                (-5.8, 31.0),
            ]),
            self.c.skin,
            2,
        );
        p.inside();
        p.poly(
            &self.ups(&[
                (5.4, 24.0),
                (10.0, 24.0),
                (5.8, 32.0),
                (2.4, 33.5),
                (3.4, 31.0),
            ]),
            self.c.skin,
            1,
        );
        let shadow_low = match self.hero {
            Hero::Assassin | Hero::Mage => 24.5,
            _ => 22.8,
        };
        p.poly(
            &self.ups(&[
                (-9.0, 18.0),
                (9.0, 18.0),
                (9.0, shadow_low),
                (-9.0, shadow_low),
            ]),
            self.c.skin,
            1,
        );
        self.lay(p);
        self.eyes_front();
        self.headgear_front();
    }

    fn eyes_front(&mut self) {
        let (ox, oy) = (
            C as i32 + self.pose.lean.round() as i32,
            self.pose.down.round() as i32,
        );
        let (skin, eyes) = (self.c.skin.0, self.c.eyes.0);
        let mut put = |x: i32, y: i32, rgb: u32| self.out.dot(x, y + oy, rgb);
        for side in [-1, 1] {
            let at = |i: i32| if side < 0 { ox - 6 + i } else { ox + 5 - i };
            match self.pose.face {
                Face::Open | Face::Fierce => {
                    for i in 0..4 {
                        put(at(i), 24, INK);
                    }
                    put(at(-1), 25, INK);
                    let rows = [
                        [0xffffff, INK, INK],
                        [0xffffff, eyes[1], INK],
                        [0xf4ecff, eyes[2], eyes[1]],
                        [skin[1], eyes[3], eyes[2]],
                    ];
                    for (y, row) in rows.iter().enumerate() {
                        for (i, rgb) in row.iter().enumerate() {
                            put(at(i as i32), 25 + y as i32, *rgb);
                        }
                    }
                    put(if side < 0 { at(1) } else { at(2) }, 25, 0xffffff);
                    if self.pose.face == Face::Fierce {
                        put(at(3), 23, INK);
                        put(at(2), 23, INK);
                        put(at(3), 24, INK);
                        put(at(0), 24, skin[2]);
                        put(at(3), 25, INK);
                    }
                }
                Face::Blink => {
                    for i in 0..3 {
                        put(at(i), 27, INK);
                    }
                    put(at(-1), 26, INK);
                }
                Face::Pain => {
                    for (i, y) in [(0, 25), (1, 26), (2, 27), (1, 28), (0, 29)] {
                        put(at(i), y, INK);
                    }
                }
            }
        }
        match self.pose.face {
            Face::Fierce => {
                for x in -2..2 {
                    put(ox + x, 31, 0x8a2f3c);
                }
                put(ox - 1, 31, 0xffffff);
                put(ox, 31, 0xffffff);
            }
            Face::Pain => {
                put(ox - 1, 31, 0x8a2f3c);
                put(ox, 31, 0x8a2f3c);
                put(ox - 1, 30, 0x8a2f3c);
                put(ox, 30, 0x8a2f3c);
            }
            _ => {
                put(ox - 1, 31, skin[0]);
                put(ox, 31, skin[0]);
            }
        }
    }

    /// Pluma de caçador macia e arqueada, com barriga larga e ponta dourada (sem parecer flecha).
    fn draw_feather(&mut self, base: Point, dir: f32) {
        let mut p = part();
        let pts = self.ups(&[
            (base.0, base.1 + 0.4),
            (base.0 + dir * 1.4, base.1 - 4.8),
            (base.0 + dir * 4.5, base.1 - 9.4),
            (base.0 + dir * 8.4, base.1 - 11.4),
            (base.0 + dir * 9.8, base.1 - 10.6),
            (base.0 + dir * 8.0, base.1 - 7.4),
            (base.0 + dir * 6.0, base.1 - 3.6),
            (base.0 + dir * 2.4, base.1 - 0.4),
        ]);
        p.poly_by(&pts, RED, |_, v| {
            if v < 0.35 {
                3
            } else if v > 0.78 {
                1
            } else {
                2
            }
        });
        p.inside();
        // Ponta dourada quente e nervura delicada para ler como pluma viva.
        p.disc(
            self.up(base.0 + dir * 8.0, base.1 - 10.2),
            (2.2, 1.8),
            GOLD,
            3,
        );
        p.line(
            self.up(base.0 + dir * 0.8, base.1 - 0.8),
            self.up(base.0 + dir * 6.8, base.1 - 8.6),
            RED,
            4,
        );
        self.lay(p);
    }

    fn headgear_front(&mut self) {
        let hair = self.c.hair;
        let shine = Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]);
        match self.hero {
            Hero::Assassin => {
                let mut p = part();
                for tip in [
                    [(-7.5, 19.0), (-2.0, 19.0), (-5.5, 25.0)],
                    [(-2.5, 19.0), (3.5, 19.0), (0.0, 25.5)],
                    [(2.5, 19.0), (7.5, 19.0), (5.5, 24.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                self.lay(p);
                // Capuz pontudo e orgânico em carvão, com dobra de luz e borda violeta clara.
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (-11.8, 31.0),
                        (-12.4, 21.0),
                        (-10.0, 12.0),
                        (-3.5, 7.2),
                        (3.0, 4.8),
                        (7.5, 8.5),
                        (11.4, 14.5),
                        (12.4, 22.0),
                        (11.8, 31.0),
                        (8.8, 32.5),
                        (9.0, 22.0),
                        (4.8, 18.2),
                        (0.0, 19.5),
                        (-4.8, 18.2),
                        (-9.0, 22.0),
                        (-8.8, 32.5),
                    ]),
                    CHARCOAL,
                    |u, v| match u + v * 0.25 {
                        t if t < 0.34 => 3,
                        t if t > 0.78 => 1,
                        _ => 2,
                    },
                );
                p.inside();
                // Dobra clara no alto esquerdo do capuz para destacar no fundo escuro.
                p.trail(
                    &self.ups(&[(-8.5, 14.5), (-3.5, 9.5), (2.2, 6.4)]),
                    1.3,
                    0.7,
                    CHARCOAL,
                );
                p.line(self.up(-8.8, 13.5), self.up(2.0, 6.2), CHARCOAL, 4);
                p.line(self.up(-9.2, 22.0), self.up(0.0, 19.2), VIOLET, 3);
                p.line(self.up(0.0, 19.2), self.up(9.2, 22.0), VIOLET, 2);
                self.lay(p);
            }
            Hero::Archer => {
                // Pena elegante varrida para fora e para cima.
                self.draw_feather((-9.2, 16.8), -1.0);
                // Cabelo castanho vivo com pontas nas têmporas.
                let mut p = part();
                p.ball(self.up(0.0, 18.0), (10.8, 7.2), hair);
                for tip in [
                    [(-11.0, 18.0), (-6.0, 18.0), (-10.0, 29.0)],
                    [(6.0, 18.0), (11.0, 18.0), (10.0, 29.0)],
                    [(-8.5, 18.5), (-1.5, 18.0), (-6.0, 25.0)],
                    [(-2.5, 18.0), (4.5, 18.0), (1.5, 25.5)],
                    [(3.0, 18.0), (9.0, 18.5), (7.5, 24.5)],
                    [(2.0, 12.5), (8.5, 14.0), (11.0, 8.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-6.5, 15.0), (-1.5, 13.5), (4.0, 14.5)]),
                    1.3,
                    0.6,
                    shine,
                );
                self.lay(p);
                // Bandana fina de couro curvada na testa com broche dourado prendendo a pena.
                let mut p = part();
                p.lit(
                    &self.ups(&[
                        (-10.8, 17.6),
                        (0.0, 16.8),
                        (10.8, 17.6),
                        (10.5, 19.4),
                        (0.0, 18.6),
                        (-10.5, 19.4),
                    ]),
                    LEATHER,
                );
                p.inside();
                p.disc(self.up(-8.2, 18.2), (1.4, 1.4), GOLD, 3);
                self.lay(p);
            }
            Hero::Mage => {
                let mut p = part();
                for tip in [
                    [(-9.5, 19.0), (-5.5, 19.0), (-9.2, 31.0)],
                    [(5.5, 19.0), (9.5, 19.0), (9.2, 31.0)],
                    [(-6.5, 19.5), (-1.0, 19.5), (-4.0, 24.5)],
                    [(0.0, 19.5), (6.0, 19.5), (3.5, 24.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                self.lay(p);
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (-18.5, 21.0),
                        (-12.0, 17.0),
                        (12.0, 17.0),
                        (18.5, 21.0),
                        (11.0, 23.0),
                        (0.0, 21.2),
                        (-11.0, 23.0),
                    ]),
                    ARCANE,
                    |u, v| {
                        if v > 0.65 {
                            1
                        } else if u < 0.35 {
                            3
                        } else {
                            2
                        }
                    },
                );
                p.lit(
                    &self.ups(&[
                        (-10.5, 18.5),
                        (-8.0, 11.0),
                        (-1.5, 6.0),
                        (8.0, 3.8),
                        (11.5, 7.5),
                        (6.0, 10.5),
                        (10.5, 18.5),
                    ]),
                    ARCANE,
                );
                p.inside();
                p.poly(
                    &self.ups(&[(-10.5, 15.8), (10.5, 15.8), (11.0, 18.4), (-11.0, 18.4)]),
                    EMBER,
                    2,
                );
                p.line(self.up(-9.5, 16.2), self.up(6.0, 16.2), EMBER, 3);
                p.line(self.up(-17.5, 21.0), self.up(-10.5, 22.4), EMBER, 2);
                p.line(self.up(10.5, 22.4), self.up(17.5, 21.0), EMBER, 1);
                p.disc(self.up(0.0, 17.0), (1.7, 1.5), GOLD, 3);
                self.lay(p);
            }
            Hero::Monk => {
                // Cabelo curto com franja viva e têmporas nítidas + coque alto firme.
                let mut p = part();
                p.ball(self.up(0.0, 18.0), (10.2, 6.8), hair);
                for tip in [
                    [(-10.2, 18.0), (-6.8, 18.0), (-9.4, 25.5)],
                    [(6.8, 18.0), (10.2, 18.0), (9.4, 25.5)],
                    [(-8.0, 18.2), (-3.0, 17.8), (-6.0, 23.8)],
                    [(-3.5, 17.8), (3.0, 17.8), (-0.4, 24.2)],
                    [(2.5, 17.8), (8.2, 18.2), (6.0, 23.8)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-6.0, 15.5), (-1.5, 14.0), (3.5, 15.0)]),
                    1.2,
                    0.6,
                    shine,
                );
                self.lay(p);
                let mut p = part();
                p.ball(self.up(0.0, 9.4), (4.4, 3.6), hair);
                p.inside();
                p.disc(self.up(-1.2, 8.4), (1.5, 1.0), shine, 3);
                self.lay(p);
                let mut p = part();
                p.poly(
                    &self.ups(&[(-3.6, 11.4), (3.6, 11.4), (3.3, 12.8), (-3.3, 12.8)]),
                    SAFFRON,
                    2,
                );
                self.lay(p);
            }
        }
    }

    fn head_side(&mut self) {
        let hair = self.c.hair;
        let shine = Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]);
        let mut p = part();
        match self.hero {
            Hero::Assassin => {
                p.poly(
                    &self.ups(&[
                        (-11.0, 31.0),
                        (-13.5, 22.0),
                        (-19.0, 16.5),
                        (-12.5, 11.0),
                        (-3.5, 9.5),
                        (5.0, 11.5),
                        (10.0, 18.0),
                        (6.0, 32.0),
                    ]),
                    CHARCOAL,
                    1,
                );
            }
            Hero::Mage => {
                p.ball(self.up(-2.0, 21.5), (10.0, 10.2), hair);
                p.poly(
                    &self.ups(&[
                        (-10.5, 22.0),
                        (-3.0, 22.0),
                        (-4.5, 36.0),
                        (-8.5, 38.0),
                        (-11.5, 35.0),
                    ]),
                    hair,
                    2,
                );
            }
            _ => {
                p.ball(self.up(-2.0, 21.5), (10.0, 10.0), hair);
            }
        }
        self.lay(p);
        let mut p = part();
        p.ball(self.up(2.0, 23.5), (7.5, 8.0), self.c.skin);
        p.poly(
            &self.ups(&[
                (-4.0, 25.0),
                (9.2, 24.0),
                (10.2, 27.4),
                (8.5, 29.0),
                (8.1, 31.0),
                (4.4, 33.3),
                (-1.0, 31.5),
            ]),
            self.c.skin,
            2,
        );
        p.inside();
        let shadow_low = match self.hero {
            Hero::Assassin | Hero::Mage => 24.5,
            _ => 22.8,
        };
        p.poly(
            &self.ups(&[
                (-6.0, 18.0),
                (10.0, 18.0),
                (10.0, shadow_low),
                (-6.0, shadow_low),
            ]),
            self.c.skin,
            1,
        );
        p.poly(
            &self.ups(&[(-5.0, 28.0), (2.0, 31.0), (4.0, 34.0), (-4.0, 34.0)]),
            self.c.skin,
            1,
        );
        self.lay(p);
        self.eyes_side();
        match self.hero {
            Hero::Assassin => {
                let mut p = part();
                p.poly(&self.ups(&[(2.0, 19.0), (9.0, 19.0), (7.5, 24.5)]), hair, 2);
                self.lay(p);
                // Capuz de perfil bem esculpido: topo arredondado e ponta afiada caindo atrás.
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (-11.0, 31.5),
                        (-12.5, 22.5),
                        (-19.5, 16.5),
                        (-12.0, 10.8),
                        (-3.0, 9.2),
                        (4.5, 11.2),
                        (11.0, 17.2),
                        (10.5, 21.0),
                        (3.5, 20.5),
                        (-0.2, 24.5),
                        (-1.0, 32.5),
                    ]),
                    CHARCOAL,
                    |u, v| match u + v * 0.25 {
                        t if t < 0.34 => 3,
                        t if t > 0.78 => 1,
                        _ => 2,
                    },
                );
                p.inside();
                p.line(self.up(-12.0, 11.5), self.up(3.0, 10.5), CHARCOAL, 4);
                p.line(self.up(-17.5, 16.5), self.up(-4.0, 20.5), CHARCOAL, 1);
                p.line(self.up(10.5, 20.0), self.up(1.0, 22.5), VIOLET, 3);
                p.line(self.up(0.0, 24.0), self.up(-1.0, 32.0), VIOLET, 2);
                self.lay(p);
            }
            Hero::Archer => {
                self.draw_feather((-6.2, 16.4), -1.0);
                let mut p = part();
                p.ball(self.up(-1.0, 17.0), (10.2, 6.8), hair);
                for tip in [
                    [(-3.0, 17.0), (3.0, 17.0), (-1.0, 28.0)],
                    [(0.5, 17.0), (6.5, 17.0), (4.5, 24.5)],
                    [(4.0, 15.5), (9.8, 18.0), (9.5, 25.0)],
                    [(-9.0, 18.0), (-2.0, 17.0), (-6.0, 29.5)],
                    [(-11.0, 18.0), (-5.5, 18.0), (-11.5, 27.0)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-7.0, 15.0), (-2.0, 13.5), (3.0, 14.0)]),
                    1.3,
                    0.6,
                    shine,
                );
                self.lay(p);
                let mut p = part();
                p.lit(
                    &self.ups(&[(-10.8, 17.6), (9.0, 17.2), (9.2, 19.0), (-10.8, 19.4)]),
                    LEATHER,
                );
                p.inside();
                p.disc(self.up(-3.0, 18.2), (1.4, 1.3), GOLD, 3);
                self.lay(p);
            }
            Hero::Mage => {
                let mut p = part();
                for tip in [
                    [(-2.5, 19.0), (2.5, 19.0), (-1.5, 31.5)],
                    [(2.5, 19.0), (8.5, 19.0), (7.5, 24.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                self.lay(p);
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (-17.5, 19.5),
                        (-8.0, 16.5),
                        (10.0, 17.5),
                        (16.5, 21.0),
                        (8.0, 22.2),
                        (-10.0, 21.8),
                    ]),
                    ARCANE,
                    |u, v| {
                        if v > 0.65 {
                            1
                        } else if u < 0.35 {
                            3
                        } else {
                            2
                        }
                    },
                );
                p.lit(
                    &self.ups(&[
                        (-10.0, 18.0),
                        (-15.5, 7.0),
                        (-11.0, 4.0),
                        (-2.0, 8.5),
                        (7.5, 13.0),
                        (9.5, 18.5),
                    ]),
                    ARCANE,
                );
                p.inside();
                p.poly(
                    &self.ups(&[(-10.0, 15.6), (9.5, 16.2), (10.0, 18.8), (-10.5, 18.2)]),
                    EMBER,
                    2,
                );
                p.line(self.up(-16.5, 20.0), self.up(15.5, 21.2), EMBER, 3);
                p.disc(self.up(7.0, 17.5), (1.6, 1.4), GOLD, 3);
                self.lay(p);
            }
            Hero::Monk => {
                let mut p = part();
                p.ball(self.up(-1.2, 17.5), (9.8, 6.6), hair);
                for tip in [
                    [(-2.5, 18.0), (3.5, 17.5), (0.0, 25.0)],
                    [(3.0, 16.5), (9.0, 18.0), (8.2, 23.5)],
                    [(-9.5, 18.0), (-3.0, 17.5), (-7.0, 27.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-6.5, 15.0), (-1.5, 13.8), (3.0, 14.5)]),
                    1.2,
                    0.6,
                    shine,
                );
                self.lay(p);
                let mut p = part();
                p.ball(self.up(-3.8, 10.0), (4.2, 3.6), hair);
                p.inside();
                p.disc(self.up(-5.0, 9.0), (1.4, 1.0), shine, 3);
                self.lay(p);
                let mut p = part();
                p.poly(
                    &self.ups(&[(-6.8, 11.8), (-0.4, 11.4), (-0.8, 13.0), (-6.6, 13.4)]),
                    SAFFRON,
                    2,
                );
                self.lay(p);
            }
        }
    }

    fn eyes_side(&mut self) {
        let (ox, oy) = (
            C as i32 + self.pose.lean.round() as i32,
            self.pose.down.round() as i32,
        );
        let eyes = self.c.eyes.0;
        let skin = self.c.skin.0;
        let mut put = |x: i32, y: i32, rgb: u32| self.out.dot(ox + x, y + oy, rgb);
        match self.pose.face {
            Face::Open | Face::Fierce => {
                for x in 4..8 {
                    put(x, 24, INK);
                }
                put(3, 25, INK);
                for (y, row) in [
                    [0xffffff, INK, INK],
                    [0xffffff, eyes[1], INK],
                    [0xf4ecff, eyes[2], eyes[1]],
                    [skin[1], eyes[3], eyes[2]],
                ]
                .iter()
                .enumerate()
                {
                    for (x, rgb) in row.iter().enumerate() {
                        put(4 + x as i32, 25 + y as i32, *rgb);
                    }
                }
                put(5, 25, 0xffffff);
                if self.pose.face == Face::Fierce {
                    put(7, 25, INK);
                    put(4, 24, skin[2]);
                    put(8, 24, INK);
                    put(6, 31, 0xffffff);
                }
                put(7, 31, skin[0]);
            }
            Face::Blink => {
                for x in 4..7 {
                    put(x, 27, INK);
                }
                put(7, 31, skin[0]);
            }
            Face::Pain => {
                for (x, y) in [
                    (4, 25),
                    (5, 26),
                    (6, 27),
                    (5, 28),
                    (4, 29),
                    (7, 31),
                    (6, 31),
                    (7, 30),
                ] {
                    put(x, y, INK);
                }
            }
        }
    }

    fn head_back(&mut self) {
        let hair = self.c.hair;
        let shine = Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]);
        match self.hero {
            Hero::Assassin => {
                // Capuz pontudo com bico caído nas costas e dobras bem marcadas.
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (-11.4, 31.0),
                        (-12.2, 20.0),
                        (-9.5, 11.5),
                        (-2.0, 6.2),
                        (4.5, 5.2),
                        (9.5, 11.0),
                        (12.2, 19.5),
                        (11.4, 31.0),
                        (5.5, 34.5),
                        (0.5, 37.5),
                        (-4.5, 34.5),
                    ]),
                    CHARCOAL,
                    |u, v| match u + v * 0.25 {
                        t if t < 0.34 => 3,
                        t if t > 0.78 => 1,
                        _ => 2,
                    },
                );
                p.inside();
                p.line(self.up(-6.0, 11.0), self.up(3.0, 6.5), CHARCOAL, 4);
                p.line(self.up(2.0, 7.0), self.up(0.5, 36.0), CHARCOAL, 1);
                p.line(self.up(-6.5, 23.0), self.up(-2.5, 34.0), CHARCOAL, 1);
                p.line(self.up(6.5, 23.0), self.up(3.5, 34.0), CHARCOAL, 1);
                self.lay(p);
            }
            Hero::Archer => {
                self.draw_feather((9.2, 16.8), 1.0);
                let mut p = part();
                p.ball(self.up(0.0, 21.5), (10.6, 10.6), hair);
                for tip in [
                    [(-10.8, 22.0), (-4.0, 26.5), (-9.5, 34.5)],
                    [(-5.5, 25.0), (0.0, 27.5), (-3.0, 35.5)],
                    [(0.0, 27.5), (5.5, 25.0), (3.5, 35.5)],
                    [(4.0, 26.5), (10.8, 22.0), (9.5, 34.5)],
                    [(-9.0, 12.5), (-2.0, 12.0), (-11.0, 7.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-6.5, 16.5), (-1.0, 14.5), (5.0, 16.0)]),
                    1.4,
                    0.6,
                    shine,
                );
                for (a, b) in [
                    ((-5.0, 21.0), (-7.0, 31.0)),
                    ((0.0, 22.0), (0.0, 32.0)),
                    ((5.0, 21.0), (7.0, 31.0)),
                ] {
                    p.line(self.up(a.0, a.1), self.up(b.0, b.1), hair, 1);
                }
                self.lay(p);
                let mut p = part();
                p.lit(
                    &self.ups(&[(-10.8, 17.6), (10.8, 17.6), (10.6, 19.4), (-10.6, 19.4)]),
                    LEATHER,
                );
                self.lay(p);
            }
            Hero::Mage => {
                // Cabelo prateado longo em mechas pontudas por baixo do chapéu.
                let mut p = part();
                p.lit(
                    &self.ups(&[
                        (-10.5, 21.0),
                        (10.5, 21.0),
                        (10.8, 32.0),
                        (8.0, 37.0),
                        (4.5, 33.0),
                        (0.5, 38.0),
                        (-3.5, 33.5),
                        (-7.5, 37.0),
                        (-10.8, 32.0),
                    ]),
                    hair,
                );
                p.inside();
                p.trail(
                    &self.ups(&[(-7.5, 26.0), (-1.5, 24.5), (5.5, 26.0)]),
                    1.4,
                    0.7,
                    shine,
                );
                for (a, b) in [
                    ((-6.0, 23.0), (-7.2, 35.0)),
                    ((-1.5, 23.0), (-2.5, 33.0)),
                    ((3.0, 23.0), (4.2, 33.0)),
                    ((7.0, 23.0), (7.8, 35.0)),
                ] {
                    p.line(self.up(a.0, a.1), self.up(b.0, b.1), hair, 1);
                }
                self.lay(p);
                let mut p = part();
                p.poly_by(
                    &self.ups(&[
                        (-18.5, 21.0),
                        (-12.0, 17.0),
                        (12.0, 17.0),
                        (18.5, 21.0),
                        (11.0, 23.5),
                        (0.0, 24.0),
                        (-11.0, 23.5),
                    ]),
                    ARCANE,
                    |u, v| {
                        if v > 0.65 {
                            1
                        } else if u < 0.35 {
                            3
                        } else {
                            2
                        }
                    },
                );
                p.lit(
                    &self.ups(&[
                        (-10.5, 18.5),
                        (-6.0, 10.5),
                        (-11.5, 7.5),
                        (-8.0, 3.8),
                        (1.5, 6.0),
                        (8.0, 11.0),
                        (10.5, 18.5),
                    ]),
                    ARCANE,
                );
                p.inside();
                p.poly(
                    &self.ups(&[(-10.5, 15.8), (10.5, 15.8), (11.0, 18.4), (-11.0, 18.4)]),
                    EMBER,
                    2,
                );
                p.line(self.up(-17.5, 21.5), self.up(17.5, 21.5), EMBER, 2);
                self.lay(p);
            }
            Hero::Monk => {
                let mut p = part();
                p.ball(self.up(0.0, 21.5), (10.0, 10.0), hair);
                p.inside();
                p.trail(
                    &self.ups(&[(-6.0, 16.5), (-1.0, 14.5), (4.5, 15.5)]),
                    1.3,
                    0.6,
                    shine,
                );
                p.line(self.up(-4.0, 23.0), self.up(-4.0, 30.5), hair, 1);
                p.line(self.up(0.0, 23.0), self.up(0.0, 31.0), hair, 1);
                p.line(self.up(4.0, 23.0), self.up(4.0, 30.5), hair, 1);
                self.lay(p);
                let mut p = part();
                p.ball(self.up(0.0, 9.6), (4.4, 3.6), hair);
                p.inside();
                p.disc(self.up(-1.2, 8.6), (1.4, 1.0), shine, 3);
                self.lay(p);
                let mut p = part();
                p.poly(
                    &self.ups(&[(-3.6, 11.6), (3.6, 11.6), (3.3, 13.0), (-3.3, 13.0)]),
                    SAFFRON,
                    2,
                );
                self.lay(p);
            }
        }
    }
}

/// Encolhido, rolando. O jogo gira este quadro na esquiva.
fn rolling(hero: Hero) -> Sheet {
    let c = palette(hero);
    let mut out = Sheet::new(CELL, CELL);
    let mut p = part();
    match hero {
        Hero::Assassin => {
            p.trail(
                &[(24.0, 24.0), (16.0, 31.0), (15.0, 41.0)],
                3.4,
                1.2,
                VIOLET,
            );
        }
        Hero::Archer => {
            p.trail(
                &[(24.0, 24.0), (17.0, 31.0), (18.0, 39.0)],
                3.2,
                1.4,
                FOREST,
            );
            p.poly(
                &[(24.0, 22.0), (18.0, 16.0), (15.0, 18.5), (21.0, 24.0)],
                RED,
                2,
            );
        }
        Hero::Mage => {
            p.trail(
                &[(24.0, 24.0), (16.0, 32.0), (17.0, 42.0)],
                3.8,
                1.6,
                ARCANE,
            );
            p.trail(
                &[(18.0, 36.0), (16.0, 41.0), (21.0, 44.0)],
                1.6,
                1.0,
                EMBER,
            );
        }
        Hero::Monk => {
            p.trail(
                &[(24.0, 24.0), (17.0, 31.0), (17.0, 40.0)],
                2.8,
                1.1,
                SAFFRON,
            );
        }
    }
    out.lay(&p);
    let mut p = part();
    p.ball((32.0, 33.0), (11.0, 11.0), c.coat);
    if hero == Hero::Mage {
        p.inside();
        p.line((22.0, 37.0), (42.0, 37.0), EMBER, 2);
    }
    out.lay(&p);
    let mut p = part();
    p.trail(
        &[(38.0, 26.0), (42.0, 34.0), (36.0, 41.0)],
        4.2,
        3.5,
        c.pants,
    );
    p.ball((32.0, 42.5), (4.0, 3.0), c.boots);
    out.lay(&p);
    let mut p = part();
    match hero {
        Hero::Assassin => {
            p.ball((29.0, 29.0), (8.6, 8.6), CHARCOAL);
            p.poly(&[(21.0, 29.0), (26.0, 21.0), (14.0, 22.0)], CHARCOAL, 2);
            p.inside();
            p.line((23.0, 32.0), (34.0, 24.0), VIOLET, 3);
        }
        Hero::Mage => {
            p.ball((29.0, 29.0), (8.2, 8.2), c.hair);
            p.poly(
                &[(16.0, 29.0), (36.0, 21.0), (19.0, 14.0)],
                ARCANE,
                2,
            );
            p.inside();
            p.line((17.0, 28.0), (35.0, 21.5), EMBER, 3);
        }
        Hero::Monk => {
            p.ball((29.0, 29.0), (8.2, 8.2), c.hair);
            p.ball((23.0, 22.0), (3.4, 3.0), c.hair);
            p.disc((24.8, 23.6), (2.2, 1.4), SAFFRON, 2);
        }
        Hero::Archer => {
            p.ball((29.0, 29.0), (8.4, 8.4), c.hair);
            p.line((22.0, 26.0), (35.0, 24.0), LEATHER, 2);
        }
    }
    out.lay(&p);
    let mut p = part();
    let hand_color = if hero == Hero::Monk { CLOTH } else { c.skin };
    let arm_color = if hero == Hero::Monk { c.skin } else { c.coat };
    p.limb((25.0, 38.0), 3.1, (35.0, 37.0), 2.7, arm_color);
    p.ball((36.5, 36.5), (2.5, 2.5), hand_color);
    out.lay(&p);
    out.outlined(INK)
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::path::Path;

    use crate::figure::{self, CELL, HANDS};
    use crate::ink::Sheet;
    use crate::scenes;

    /// SHA-256 dos pixels RGBA (1024×576) das três classes originais em `player.png`.
    const OLD_PLAYER_SHA256: &str =
        "ebb68bc6f6def40b433e7976be8583b6c9170fd464bb10b0f68d78379257320a";
    /// SHA-256 dos pixels RGBA (576×112) dos três retratos originais em `portraits.png`.
    const OLD_PORTRAITS_SHA256: &str =
        "243510d8c2a8d77e0f9f5635dda1bffbbf3c6d0e215557819d3a57801d108d1d";

    fn sha256_hex(data: &[u8]) -> String {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
            0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
            0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
            0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
            0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
            0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
            0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
            0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
            0xc67178f2,
        ];
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let bit_len = (data.len() as u64) * 8;
        let mut msg = data.to_vec();
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_be_bytes());
        for chunk in msg.as_chunks::<64>().0 {
            let mut w = [0u32; 64];
            for i in 0..16 {
                w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
                *slot = slot.wrapping_add(delta);
            }
        }
        h.iter().map(|v| format!("{v:08x}")).collect()
    }

    fn crop_bytes(sheet: &Sheet, w: usize, h: usize) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                bytes.extend_from_slice(&sheet.pixels[y * sheet.w + x]);
            }
        }
        bytes
    }

    fn read_png(path: &Path) -> Sheet {
        let decoder = png::Decoder::new(std::io::BufReader::new(
            File::open(path).expect("arquivo PNG existe"),
        ));
        let mut reader = decoder.read_info().expect("cabeçalho PNG válido");
        let mut buf = vec![0; reader.output_buffer_size().expect("tamanho conhecido")];
        let info = reader.next_frame(&mut buf).expect("quadro PNG válido");
        assert_eq!(info.color_type, png::ColorType::Rgba);
        let pixels = buf[..info.buffer_size()]
            .as_chunks::<4>()
            .0
            .to_vec();
        Sheet {
            w: info.width as usize,
            h: info.height as usize,
            pixels,
        }
    }

    #[test]
    fn old_player_frames_are_pixel_identical() {
        let sheet = figure::player();
        assert_eq!((sheet.w, sheet.h), (CELL * 16, CELL * 21));
        let old_region = crop_bytes(&sheet, CELL * 16, CELL * 9);
        assert_eq!(
            sha256_hex(&old_region),
            OLD_PLAYER_SHA256,
            "os 144 quadros das três classes antigas mudaram"
        );
        let disk = read_png(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/sprites/player.png"),
        );
        assert_eq!((disk.w, disk.h), (sheet.w, sheet.h));
        assert_eq!(
            disk.pixels, sheet.pixels,
            "assets/sprites/player.png desatualizado"
        );
    }

    #[test]
    fn old_portraits_are_pixel_identical() {
        let sheet = scenes::portraits();
        assert_eq!((sheet.w, sheet.h), (192 * 7, 112));
        let old_region = crop_bytes(&sheet, 192 * 3, 112);
        assert_eq!(
            sha256_hex(&old_region),
            OLD_PORTRAITS_SHA256,
            "os três retratos antigos mudaram"
        );
        let disk = read_png(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/sprites/portraits.png"),
        );
        assert_eq!((disk.w, disk.h), (sheet.w, sheet.h));
        assert_eq!(
            disk.pixels, sheet.pixels,
            "assets/sprites/portraits.png desatualizado"
        );
    }

    #[test]
    fn new_classes_align_with_weapon_hands_and_have_distinct_silhouettes() {
        let sheet = figure::player();
        assert_eq!((sheet.w, sheet.h), (CELL * 16, CELL * 21));
        for class in 3..7 {
            for (view, hands) in HANDS.iter().enumerate() {
                let top = (class * 3 + view) * CELL;
                for col in 0..16 {
                    let left = col * CELL;
                    let filled_x = |x: usize| {
                        (0..CELL).any(|y| sheet.pixels[(top + y) * sheet.w + left + x][3] > 0)
                    };
                    let first_x = (0..CELL).find(|&x| filled_x(x)).expect("quadro vazio");
                    let last_x = (0..CELL).rfind(|&x| filled_x(x)).unwrap();
                    assert!(
                        first_x > 0 && last_x < CELL - 1,
                        "cortado na horizontal em classe {class} vista {view} col {col}"
                    );
                }
                for (pose_idx, col) in [(0, 0usize), (1, 10), (2, 11), (3, 13)] {
                    let (hx, hy) = hands[pose_idx];
                    let left = col * CELL;
                    let mut near = 0;
                    for dy in -3..=3 {
                        for dx in -3..=3 {
                            let x = (hx.round() as i32 + dx).clamp(0, CELL as i32 - 1) as usize;
                            let y = (hy.round() as i32 + dy).clamp(0, CELL as i32 - 1) as usize;
                            if sheet.pixels[(top + y) * sheet.w + left + x][3] == 255 {
                                near += 1;
                            }
                        }
                    }
                    assert!(
                        near >= 10,
                        "mão desalinhada de HANDS em classe {class} vista {view} col {col}: {near}"
                    );
                }
            }
        }
        // Cada classe nova tem silhueta distinta de todas as outras seis classes.
        for view in 0..3 {
            for a in 0..7 {
                for b in (a + 1)..7 {
                    if b < 3 {
                        continue;
                    }
                    let top_a = (a * 3 + view) * CELL;
                    let top_b = (b * 3 + view) * CELL;
                    let mut diff = 0usize;
                    for y in 0..CELL {
                        for x in 0..CELL {
                            let pa = sheet.pixels[(top_a + y) * sheet.w + x][3] > 0;
                            let pb = sheet.pixels[(top_b + y) * sheet.w + x][3] > 0;
                            if pa != pb {
                                diff += 1;
                            }
                        }
                    }
                    assert!(
                        diff >= 80,
                        "silhuetas parecidas demais entre classes {a} e {b} na vista {view}: {diff} px"
                    );
                }
            }
        }
    }

    #[test]
    fn all_seven_portraits_fill_canvas_and_are_distinct() {
        let sheet = scenes::portraits();
        assert_eq!((sheet.w, sheet.h), (192 * 7, 112));
        for i in 0..7 {
            let x0 = i * 192;
            for y in 0..104 {
                for x in x0..x0 + 192 {
                    assert_eq!(
                        sheet.pixels[y * sheet.w + x][3], 255,
                        "pixel transparente no retrato {i} em ({},{y})",
                        x - x0
                    );
                }
            }
            for y in 104..112 {
                for x in x0..x0 + 192 {
                    assert_eq!(
                        sheet.pixels[y * sheet.w + x][3], 0,
                        "pixel fora da área no retrato {i} em ({},{y})",
                        x - x0
                    );
                }
            }
        }
        for a in 0..7 {
            for b in (a + 1)..7 {
                let mut diff = 0usize;
                for y in 0..104 {
                    for x in 0..192 {
                        if sheet.pixels[y * sheet.w + a * 192 + x]
                            != sheet.pixels[y * sheet.w + b * 192 + x]
                        {
                            diff += 1;
                        }
                    }
                }
                assert!(
                    diff > 5000,
                    "retratos {a} e {b} parecidos demais: {diff} px"
                );
            }
        }
    }
}
