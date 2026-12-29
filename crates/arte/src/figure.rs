//! As pessoas: três espadachins e os moradores da vila. Quadros de 64×64, com os pés em y = 56.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

pub const CELL: usize = 64;
/// Meio do corpo.
const C: f32 = 32.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Who {
    Ronin,
    Knight,
    Berserker,
    Smith,
    Elder,
    Girl,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Front,
    Side,
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Face {
    Open,
    Blink,
    Fierce,
    Pain,
}

#[derive(Clone, Copy)]
pub(crate) struct Pose {
    /// Quanto o tronco desce e quanto ele se inclina para o lado.
    pub(crate) down: f32,
    pub(crate) lean: f32,
    /// Deslocamento para o lado e altura de cada pé.
    pub(crate) feet: [Point; 2],
    /// A mão da espada e a outra.
    pub(crate) weapon: Point,
    pub(crate) other: Point,
    /// Panos ao vento, de 0 a 2π.
    pub(crate) wind: f32,
    pub(crate) face: Face,
}

struct Cloth {
    skin: Ramp,
    hair: Ramp,
    eyes: Ramp,
    coat: Ramp,
    trim: Ramp,
    pants: Ramp,
    boots: Ramp,
    scarf: Ramp,
}

fn cloth(who: Who) -> Cloth {
    let (skin, hair, eyes, coat, trim, pants, boots, scarf) = match who {
        Who::Ronin => (SKIN, NIGHT, BLUE, NAVY, CLOTH, GRAY, LEATHER, RED),
        Who::Knight => (SKIN, GOLDEN, BLUE, STEEL, GOLD, IRON, STEEL, BLUE),
        Who::Berserker => (TAN, FLAME, GOLD, LEATHER, FUR, LEATHER, FUR, GOLD),
        Who::Smith => (TAN, NIGHT, LEATHER, LEATHER, CLOTH, IRON, LEATHER, CLOTH),
        Who::Elder => (SKIN, CLOTH, LEATHER, MOSS, CLOTH, LEATHER, STRAW, STRAW),
        Who::Girl => (SKIN, GOLDEN, JADE, PURPLE, PINK, PURPLE, WOOD, PINK),
    };
    Cloth {
        skin,
        hair,
        eyes,
        coat,
        trim,
        pants,
        boots,
        scarf,
    }
}

fn part() -> Part {
    Part::new(CELL, CELL)
}

struct Rig {
    who: Who,
    view: View,
    pose: Pose,
    c: Cloth,
    out: Sheet,
}

/// Uma pessoa em uma pose.
fn person(who: Who, view: View, pose: Pose) -> Sheet {
    let mut rig = Rig {
        who,
        view,
        pose,
        c: cloth(who),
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
    /// Um ponto do tronco, já com a respiração e a inclinação.
    fn up(&self, x: f32, y: f32) -> Point {
        (C + x + self.pose.lean, y + self.pose.down)
    }

    fn ups(&self, points: &[Point]) -> Vec<Point> {
        points.iter().map(|p| self.up(p.0, p.1)).collect()
    }

    fn lay(&mut self, part: Part) {
        self.out.lay(&part);
    }

    /// Cachecol, capa e rabo de cavalo, atrás do corpo (ou por cima, de costas).
    fn flowing(&mut self) {
        let w = self.pose.wind;
        let wave = |i: f32| (w + i * 1.3).sin();
        match (self.who, self.view) {
            (Who::Ronin, View::Front) => {
                // Rabo de cavalo alto e as duas pontas do cachecol.
                let mut p = part();
                p.trail(
                    &self.ups(&[
                        (5.0, 14.0),
                        (10.0, 13.0 + wave(0.0)),
                        (14.0, 18.0),
                        (15.0 + wave(1.0), 25.0),
                    ]),
                    3.6,
                    1.0,
                    self.c.hair,
                );
                self.lay(p);
                self.scarf_tail(
                    &[(5.0, 35.0), (11.0, 36.0), (17.0, 35.0), (22.0, 38.0)],
                    2.8,
                );
                self.scarf_tail(
                    &[(5.0, 36.0), (10.0, 40.0), (15.0, 41.0), (19.0, 45.0)],
                    2.4,
                );
            }
            (Who::Ronin, View::Side) => {
                let mut p = part();
                p.trail(
                    &self.ups(&[
                        (-6.0, 15.0),
                        (-12.0, 13.0 + wave(0.0)),
                        (-17.0, 17.0),
                        (-20.0, 23.0 + wave(1.0)),
                    ]),
                    3.8,
                    1.0,
                    self.c.hair,
                );
                self.lay(p);
                self.scarf_tail(
                    &[(-4.0, 35.0), (-11.0, 35.0), (-18.0, 33.0), (-25.0, 36.0)],
                    2.8,
                );
                self.scarf_tail(
                    &[(-4.0, 36.0), (-10.0, 39.0), (-16.0, 39.0), (-21.0, 43.0)],
                    2.4,
                );
            }
            (Who::Ronin, View::Back) => {
                self.scarf_tail(
                    &[(-3.0, 35.0), (-9.0, 39.0), (-13.0, 43.0), (-17.0, 45.0)],
                    2.6,
                );
                self.scarf_tail(&[(1.0, 35.0), (0.0, 41.0), (-3.0, 46.0), (-4.0, 51.0)], 2.8);
            }
            (Who::Knight, View::Front) => {
                let mut p = part();
                let s = wave(0.0);
                p.lit(
                    &self.ups(&[
                        (-9.0, 34.0),
                        (9.0, 34.0),
                        (13.0 + s, 52.0),
                        (8.0, 54.0),
                        (-8.0, 54.0),
                        (-13.0 + s, 52.0),
                    ]),
                    self.c.scarf,
                );
                self.lay(p);
            }
            (Who::Knight, View::Side) => {
                let mut p = part();
                let (a, b) = (wave(0.0) * 1.5, wave(1.0) * 1.5);
                p.poly_by(
                    &self.ups(&[
                        (2.0, 33.0),
                        (-6.0, 33.0),
                        (-13.0, 42.0 + a),
                        (-19.0, 51.0 + b),
                        (-12.0, 54.0),
                        (-5.0, 53.0),
                        (0.0, 46.0),
                    ]),
                    self.c.scarf,
                    |u, v| {
                        if u + v * 0.3 > 0.9 {
                            1
                        } else if u < 0.35 {
                            3
                        } else {
                            2
                        }
                    },
                );
                self.lay(p);
            }
            (Who::Knight, View::Back) => {
                let mut p = part();
                let s = wave(0.0);
                let shape = self.ups(&[
                    (-8.0, 33.0),
                    (8.0, 33.0),
                    (11.0 + s, 51.0),
                    (6.0, 54.0),
                    (0.0, 52.5),
                    (-6.0, 54.0),
                    (-11.0 + s, 51.0),
                ]);
                p.lit(&shape, self.c.scarf);
                p.inside();
                for x in [-4.0, 4.0] {
                    let (a, b) = (self.up(x, 38.0), self.up(x * 1.4 + s, 54.0));
                    p.line(a, b, self.c.scarf, 1);
                }
                // O brasão dourado.
                let (x, y) = self.up(0.0, 42.0);
                p.ball((x, y), (3.0, 3.0), GOLD);
                p.disc((x + 1.2, y - 0.6), (2.0, 2.0), self.c.scarf, 2);
                self.lay(p);
            }
            (Who::Berserker, View::Side) => {
                let mut p = part();
                p.trail(
                    &self.ups(&[
                        (-4.0, 18.0),
                        (-13.0, 22.0),
                        (-17.0, 29.0 + wave(0.0)),
                        (-18.0, 37.0 + wave(1.0)),
                    ]),
                    6.5,
                    1.2,
                    self.c.hair,
                );
                p.trail(
                    &self.ups(&[(-6.0, 26.0), (-11.0, 32.0), (-12.0, 40.0 + wave(0.5))]),
                    4.5,
                    0.8,
                    self.c.hair,
                );
                self.lay(p);
            }
            (Who::Berserker, View::Front) => {
                let mut p = part();
                for side in [-1.0, 1.0] {
                    p.trail(
                        &self.ups(&[
                            (side * 6.0, 20.0),
                            (side * 13.0, 28.0),
                            (side * 13.0 + wave(0.0), 39.0),
                        ]),
                        6.0,
                        0.9,
                        self.c.hair,
                    );
                }
                self.lay(p);
            }
            (Who::Berserker, View::Back) => {
                let mut p = part();
                for (x, len) in [
                    (-9.0, 40.0),
                    (8.0, 41.0),
                    (-4.0, 45.0),
                    (4.0, 44.0),
                    (0.0, 47.0),
                ] {
                    p.trail(
                        &self.ups(&[(x * 0.8, 24.0), (x * 1.2, 34.0), (x * 1.1 + wave(x), len)]),
                        5.0,
                        0.8,
                        self.c.hair,
                    );
                }
                self.lay(p);
            }
            (Who::Girl, View::Front) => {
                let mut p = part();
                for side in [-1.0, 1.0] {
                    p.trail(
                        &self.ups(&[
                            (side * 9.0, 22.0),
                            (side * 13.0, 28.0),
                            (side * 12.0 + wave(0.0) * 0.7, 40.0),
                        ]),
                        4.0,
                        1.2,
                        self.c.hair,
                    );
                }
                self.lay(p);
            }
            _ => {}
        }
    }

    fn scarf_tail(&mut self, points: &[Point], thick: f32) {
        let w = self.pose.wind;
        let moved: Vec<Point> = points
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| self.up(x, y + (w + i as f32 * 1.4).sin() * i as f32 * 0.8))
            .collect();
        let mut p = part();
        p.trail(&moved, thick, thick * 0.55, self.c.scarf);
        self.lay(p);
    }

    fn legs(&mut self) {
        let side = self.view == View::Side;
        let wide = matches!(self.who, Who::Ronin);
        let robe = matches!(self.who, Who::Elder | Who::Girl);
        let hip_y = 45.0 + self.pose.down * 0.6;
        // De lado, a perna de trás vem primeiro.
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
            // O pé.
            let toe = if side { 1.8 } else { 0.0 };
            p.ball(
                (foot.0 + toe, foot.1 + 1.0),
                (if side { 4.0 } else { 3.4 }, 2.4),
                self.c.boots,
            );
            if matches!(self.who, Who::Knight | Who::Berserker) {
                p.limb((foot.0, foot.1 - 4.0), 3.0, foot, 2.8, self.c.boots);
            }
            self.lay(p);
            let mut p = part();
            let ankle = (
                foot.0,
                foot.1
                    - if matches!(self.who, Who::Knight | Who::Berserker) {
                        4.0
                    } else {
                        1.0
                    },
            );
            let knee = (
                (hip.0 + ankle.0) / 2.0 + if side { lift * 0.6 + 0.6 } else { 0.0 },
                (hip.1 + ankle.1) / 2.0 - lift * 0.3,
            );
            if wide {
                // Hakama: calça larga que se abre embaixo.
                p.limb(hip, 3.8, knee, 4.0, self.c.pants);
                p.limb(knee, 4.0, ankle, 4.4, self.c.pants);
                p.inside();
                p.line(
                    (hip.0, hip.1),
                    (ankle.0 - 0.5, ankle.1 + 4.0),
                    self.c.pants,
                    1,
                );
            } else if !robe {
                p.limb(hip, 3.6, knee, 3.2, self.c.pants);
                p.limb(knee, 3.2, ankle, 2.8, self.c.pants);
                if self.who == Who::Knight {
                    p.ball((knee.0, knee.1), (2.2, 2.0), STEEL);
                }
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
        let mut p = part();
        match self.who {
            Who::Ronin => {
                // Barra do quimono, peito e faixa.
                p.lit(
                    &shape(
                        self,
                        &[(-7.5, 43.0), (7.5, 43.0), (9.0, 50.0), (-9.0, 50.0)],
                    ),
                    self.c.coat,
                );
                self.lay(p);
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[(-7.5, 33.0), (7.5, 33.0), (7.5, 45.0), (-7.5, 45.0)],
                    ),
                    self.c.coat,
                );
                p.inside();
                if self.view == View::Front {
                    p.poly(
                        &shape(self, &[(-3.5, 33.0), (3.5, 33.0), (0.0, 41.0)]),
                        CLOTH,
                        2,
                    );
                    p.poly(
                        &shape(self, &[(-1.8, 33.0), (1.8, 33.0), (0.0, 37.5)]),
                        self.c.skin,
                        1,
                    );
                    p.line(self.up(4.0, 33.0), self.up(-1.0, 43.0), self.c.coat, 3);
                }
                p.poly_by(
                    &shape(
                        self,
                        &[(-8.0, 42.0), (8.0, 42.0), (8.0, 45.0), (-8.0, 45.0)],
                    ),
                    RED,
                    |u, _| if u > 0.75 { 1 } else { 2 },
                );
                p.line(self.up(-8.0 * k, 43.0), self.up(8.0 * k, 43.0), GOLD, 2);
                self.lay(p);
            }
            Who::Knight => {
                p.lit(
                    &shape(
                        self,
                        &[
                            (-7.5, 43.0),
                            (7.5, 43.0),
                            (9.0, 49.5),
                            (3.0, 48.0),
                            (0.0, 50.0),
                            (-3.0, 48.0),
                            (-9.0, 49.5),
                        ],
                    ),
                    self.c.coat,
                );
                p.inside();
                if !side {
                    p.poly(
                        &shape(
                            self,
                            &[(-2.6, 43.0), (2.6, 43.0), (2.6, 51.0), (-2.6, 51.0)],
                        ),
                        BLUE,
                        2,
                    );
                }
                self.lay(p);
                let mut p = part();
                p.ball(self.up(0.0, 38.5), (8.2 * k, 7.0), self.c.coat);
                p.lit(
                    &shape(
                        self,
                        &[(-6.0, 41.0), (6.0, 41.0), (6.5, 45.0), (-6.5, 45.0)],
                    ),
                    IRON,
                );
                p.inside();
                if self.view == View::Front {
                    p.line(self.up(-0.5, 33.0), self.up(-0.5, 41.0), self.c.coat, 1);
                    p.poly(
                        &shape(self, &[(-4.0, 36.0), (0.0, 34.5), (4.0, 36.0), (0.0, 40.5)]),
                        GOLD,
                        2,
                    );
                    p.poly(
                        &shape(self, &[(-2.0, 36.6), (0.0, 35.8), (2.0, 36.6), (0.0, 39.0)]),
                        BLUE,
                        3,
                    );
                }
                p.line(self.up(-7.0 * k, 43.0), self.up(7.0 * k, 43.0), GOLD, 2);
                self.lay(p);
            }
            Who::Berserker => {
                p.lit(
                    &shape(
                        self,
                        &[
                            (-7.5, 42.0),
                            (7.5, 42.0),
                            (9.5, 49.0),
                            (6.0, 47.5),
                            (3.0, 50.0),
                            (0.0, 47.5),
                            (-3.0, 50.0),
                            (-6.0, 47.5),
                            (-9.5, 49.0),
                        ],
                    ),
                    FUR,
                );
                self.lay(p);
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[(-8.0, 33.0), (8.0, 33.0), (6.5, 44.0), (-6.5, 44.0)],
                    ),
                    self.c.skin,
                );
                p.inside();
                if self.view == View::Front {
                    // Peito, pintura de guerra e ataduras.
                    p.line(self.up(-5.0, 37.5), self.up(-1.0, 38.0), self.c.skin, 1);
                    p.line(self.up(1.0, 38.0), self.up(5.0, 37.5), self.c.skin, 1);
                    p.line(self.up(0.0, 35.0), self.up(0.0, 41.0), self.c.skin, 1);
                    p.poly(
                        &shape(
                            self,
                            &[(3.0, 33.0), (6.0, 33.0), (-4.0, 43.0), (-7.0, 43.0)],
                        ),
                        LEATHER,
                        2,
                    );
                    p.dots(
                        &[(35, 36), (33, 38), (31, 40)]
                            .map(|(x, y)| (x, y + self.pose.down as i32)),
                        GOLD,
                        3,
                    );
                }
                if self.view == View::Back {
                    p.line(self.up(0.0, 35.0), self.up(0.0, 42.0), self.c.skin, 1);
                }
                p.poly_by(
                    &shape(
                        self,
                        &[(-8.0, 41.5), (8.0, 41.5), (8.0, 44.5), (-8.0, 44.5)],
                    ),
                    CLOTH,
                    |u, v| if u > 0.8 || v > 0.6 { 1 } else { 2 },
                );
                self.lay(p);
            }
            Who::Smith => {
                p.lit(
                    &shape(
                        self,
                        &[(-8.5, 33.0), (8.5, 33.0), (8.0, 47.0), (-8.0, 47.0)],
                    ),
                    CLOTH,
                );
                self.lay(p);
                let mut p = part();
                p.lit(
                    &shape(
                        self,
                        &[
                            (-4.0, 34.0),
                            (4.0, 34.0),
                            (7.0, 39.0),
                            (7.5, 50.0),
                            (-7.5, 50.0),
                            (-7.0, 39.0),
                        ],
                    ),
                    LEATHER,
                );
                p.inside();
                p.poly(
                    &shape(
                        self,
                        &[(-3.0, 43.0), (3.0, 43.0), (3.0, 46.5), (-3.0, 46.5)],
                    ),
                    LEATHER,
                    1,
                );
                p.line(self.up(-3.0, 43.0), self.up(3.0, 43.0), LEATHER, 3);
                self.lay(p);
            }
            Who::Elder => {
                p.lit(
                    &shape(
                        self,
                        &[(-7.0, 33.0), (7.0, 33.0), (8.5, 53.0), (-8.5, 53.0)],
                    ),
                    self.c.coat,
                );
                p.inside();
                p.poly(
                    &shape(self, &[(-3.0, 33.0), (3.0, 33.0), (0.0, 40.0)]),
                    CLOTH,
                    2,
                );
                p.line(self.up(1.0, 40.0), self.up(1.0, 53.0), self.c.coat, 1);
                p.poly(
                    &shape(
                        self,
                        &[(-8.0, 42.0), (8.0, 42.0), (8.0, 44.5), (-8.0, 44.5)],
                    ),
                    STRAW,
                    2,
                );
                self.lay(p);
            }
            Who::Girl => {
                p.lit(
                    &shape(
                        self,
                        &[
                            (-6.5, 33.0),
                            (6.5, 33.0),
                            (6.0, 42.0),
                            (8.5, 53.0),
                            (-8.5, 53.0),
                            (-6.0, 42.0),
                        ],
                    ),
                    self.c.coat,
                );
                p.inside();
                p.poly(
                    &shape(self, &[(-2.5, 33.0), (2.5, 33.0), (0.0, 38.5)]),
                    PINK,
                    4,
                );
                for (x, y) in [(-5.0, 48.0), (4.0, 46.5), (-1.0, 51.0), (6.0, 51.0)] {
                    let (x, y) = self.up(x, y);
                    p.disc((x, y), (1.5, 1.5), PINK, 3);
                    p.px(x as i32, y as i32, GOLD, 3);
                }
                p.poly_by(
                    &shape(
                        self,
                        &[(-7.0, 39.0), (7.0, 39.0), (7.0, 44.0), (-7.0, 44.0)],
                    ),
                    PINK,
                    |u, v| {
                        if u > 0.8 {
                            1
                        } else if v < 0.3 {
                            3
                        } else {
                            2
                        }
                    },
                );
                p.line(self.up(-7.0, 41.5), self.up(7.0, 41.5), GOLD, 2);
                self.lay(p);
            }
        }
    }

    /// `right` é o braço da espada.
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
        let mut p = part();
        match self.who {
            Who::Ronin | Who::Elder | Who::Girl => {
                // Manga larga de quimono, aberta no punho.
                let sleeve = (
                    elbow.0 * 0.35 + hand.0 * 0.65,
                    elbow.1 * 0.35 + hand.1 * 0.65,
                );
                p.limb(from, 3.2, elbow, 3.4, self.c.coat);
                p.limb(elbow, 3.4, sleeve, 4.0, self.c.coat);
                p.inside();
                let cuff = (sleeve.0 - elbow.0, sleeve.1 - elbow.1);
                let long = cuff.0.hypot(cuff.1).max(0.1);
                let tip = (
                    sleeve.0 + cuff.0 / long * 3.4,
                    sleeve.1 + cuff.1 / long * 3.4,
                );
                p.disc(tip, (3.0, 1.4), self.c.trim, 2);
                self.lay(p);
                let mut p = part();
                p.ball((hand.0, hand.1 + 0.6), (2.2, 2.2), self.c.skin);
                self.lay(p);
            }
            Who::Knight => {
                p.limb(from, 2.8, elbow, 2.7, IRON);
                p.limb(elbow, 2.7, hand, 2.6, self.c.coat);
                p.ball(hand, (2.6, 2.6), self.c.coat);
                self.lay(p);
                let mut p = part();
                p.ball((from.0, from.1 - 0.8), (4.6, 4.0), self.c.coat);
                p.inside();
                p.line(
                    (from.0 - 5.0, from.1 + 1.8),
                    (from.0 + 5.0, from.1 + 1.8),
                    GOLD,
                    2,
                );
                self.lay(p);
            }
            Who::Berserker | Who::Smith => {
                p.limb(from, 3.4, elbow, 3.1, self.c.skin);
                p.limb(elbow, 3.1, hand, 2.6, self.c.skin);
                p.ball(hand, (2.6, 2.6), self.c.skin);
                if self.who == Who::Berserker {
                    let mid = ((elbow.0 + hand.0) / 2.0, (elbow.1 + hand.1) / 2.0);
                    p.limb(
                        mid,
                        2.9,
                        (mid.0 * 0.5 + hand.0 * 0.5, mid.1 * 0.5 + hand.1 * 0.5),
                        2.9,
                        CLOTH,
                    );
                }
                self.lay(p);
                if self.who == Who::Smith {
                    let mut p = part();
                    p.limb(
                        from,
                        4.0,
                        (from.0 * 0.6 + elbow.0 * 0.4, from.1 * 0.6 + elbow.1 * 0.4),
                        4.0,
                        CLOTH,
                    );
                    self.lay(p);
                }
            }
        }
    }

    /// O que fica no pescoço, por cima do peito.
    fn collar(&mut self) {
        let k = if self.view == View::Side { 0.75 } else { 1.0 };
        let mut p = part();
        match self.who {
            Who::Ronin => {
                p.ball(self.up(0.0, 34.0), (8.0 * k, 3.6), self.c.scarf);
                p.inside();
                p.line(self.up(-6.0, 34.0), self.up(1.0, 36.0), self.c.scarf, 1);
            }
            Who::Berserker => {
                for x in [-8.0, -4.5, 4.5, 8.0, -1.5, 1.5] {
                    p.ball(
                        self.up(x * k, 34.0 + (x as i32 % 2) as f32),
                        (3.6, 3.6),
                        FUR,
                    );
                }
                p.inside();
                for x in [-9, -5, -1, 4, 8] {
                    let (px, py) = self.up(x as f32 * k, 36.0);
                    p.line((px, py - 2.0), (px, py), FUR, 1);
                }
            }
            Who::Knight => {
                p.ball(self.up(0.0, 33.5), (5.0 * k, 2.4), GOLD);
            }
            _ => return,
        }
        self.lay(p);
    }

    fn head(&mut self) {
        match self.view {
            View::Front => self.head_front(),
            View::Side => self.head_side(),
            View::Back => self.head_back(),
        }
    }

    fn head_front(&mut self) {
        let c = |this: &Self, points: &[Point]| this.ups(points);
        let hair = self.c.hair;
        // Cabelo de trás.
        let mut p = part();
        if self.who != Who::Smith {
            p.ball(self.up(0.0, 22.0), (11.0, 10.5), hair);
        }
        self.lay(p);
        // Orelhas e rosto, com o queixo mais fino.
        let mut p = part();
        p.ball(self.up(-9.0, 26.5), (2.0, 2.6), self.c.skin);
        p.ball(self.up(9.0, 26.5), (2.0, 2.6), self.c.skin);
        self.lay(p);
        let mut p = part();
        p.ball(self.up(0.0, 23.5), (9.0, 8.5), self.c.skin);
        p.poly(
            &c(
                self,
                &[
                    (-8.6, 25.0),
                    (8.6, 25.0),
                    (6.0, 31.0),
                    (2.0, 33.4),
                    (-2.0, 33.4),
                    (-6.0, 31.0),
                ],
            ),
            self.c.skin,
            2,
        );
        p.inside();
        p.poly(
            &c(
                self,
                &[
                    (5.6, 24.0),
                    (10.0, 24.0),
                    (6.0, 32.0),
                    (2.4, 33.6),
                    (3.4, 31.0),
                ],
            ),
            self.c.skin,
            1,
        );
        // Sombra da franja.
        p.poly(
            &c(
                self,
                &[(-9.0, 18.0), (9.0, 18.0), (9.0, 23.0), (-9.0, 23.0)],
            ),
            self.c.skin,
            1,
        );
        self.lay(p);
        self.eyes_front();
        self.fringe_front();
    }

    fn eyes_front(&mut self) {
        let (ox, oy) = (
            C as i32 + self.pose.lean.round() as i32,
            self.pose.down.round() as i32,
        );
        let (skin, eyes) = (self.c.skin.0, self.c.eyes.0);
        let mut put = |x: i32, y: i32, rgb: u32| self.out.dot(x, y + oy, rgb);
        for side in [-1, 1] {
            // Coluna 0 é a de fora do rosto.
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
                    // O brilho no olho fica sempre à esquerda, de onde vem a luz.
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
            // Bochecha.
            if matches!(self.who, Who::Girl | Who::Knight) {
                put(at(0), 30, 0xff9c94);
                put(at(-1), 30, 0xff9c94);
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
        if self.who == Who::Berserker {
            // Pintura de guerra embaixo dos olhos.
            for (x, y) in [(-5, 29), (-5, 30), (-4, 30), (4, 29), (4, 30), (3, 30)] {
                put(ox + x, y, 0xd93a48);
            }
        }
    }

    fn fringe_front(&mut self) {
        let hair = self.c.hair;
        let mut p = part();
        match self.who {
            Who::Ronin => {
                p.ball(self.up(0.0, 18.0), (11.0, 7.5), hair);
                for tip in [
                    [(-11.5, 17.0), (-6.0, 17.0), (-10.5, 29.0)],
                    [(-8.0, 18.0), (-2.0, 18.0), (-5.5, 26.0)],
                    [(-3.5, 18.0), (3.5, 18.0), (0.5, 27.0)],
                    [(2.0, 18.0), (8.0, 18.0), (6.5, 25.5)],
                    [(6.0, 17.0), (11.5, 17.0), (10.5, 29.0)],
                    [(-11.0, 20.0), (-9.0, 11.0), (-15.0, 14.0)],
                    [(-8.0, 14.0), (3.0, 12.0), (6.0, 6.5)],
                    [(-3.0, 13.0), (8.0, 13.0), (11.5, 9.0)],
                    [(8.0, 12.0), (11.0, 19.0), (15.0, 13.0)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-7.0, 16.0), (-3.0, 14.0), (2.0, 14.5)]),
                    1.2,
                    0.6,
                    Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]),
                );
                p.line(self.up(-2.5, 19.0), self.up(-4.5, 24.0), hair, 1);
                p.line(self.up(3.5, 19.0), self.up(1.5, 25.0), hair, 1);
                p.line(self.up(8.0, 19.0), self.up(9.5, 26.0), hair, 1);
            }
            Who::Knight => {
                p.ball(self.up(0.0, 18.0), (11.0, 7.8), hair);
                for tip in [
                    [(-11.5, 17.0), (-6.5, 17.0), (-9.5, 31.0)],
                    [(6.5, 17.0), (11.5, 17.0), (9.5, 31.0)],
                    [(-9.0, 18.0), (1.0, 17.0), (-6.5, 25.0)],
                    [(-3.0, 17.0), (8.0, 17.0), (3.5, 26.0)],
                    [(4.0, 17.0), (10.0, 17.0), (8.0, 25.0)],
                    [(-3.0, 13.0), (4.0, 13.0), (6.0, 7.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-7.0, 15.5), (-2.0, 13.5), (4.0, 14.5)]),
                    1.4,
                    0.7,
                    Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]),
                );
                p.line(self.up(-1.0, 18.0), self.up(-5.0, 23.0), hair, 1);
                p.line(self.up(5.0, 18.0), self.up(4.0, 24.0), hair, 1);
                self.lay(p);
                // Tiara de aço com uma pedra azul.
                p = part();
                p.poly(
                    &self.ups(&[
                        (-11.0, 18.5),
                        (11.0, 18.5),
                        (10.5, 20.0),
                        (0.0, 21.5),
                        (-10.5, 20.0),
                    ]),
                    STEEL,
                    2,
                );
                p.inside();
                p.line(self.up(-10.0, 18.5), self.up(8.0, 18.5), STEEL, 4);
                self.lay(p);
                p = part();
                p.ball(self.up(0.0, 20.0), (2.2, 2.6), BLUE);
            }
            Who::Berserker => {
                p.ball(self.up(0.0, 17.5), (12.0, 8.0), hair);
                for tip in [
                    [(-13.0, 18.0), (-7.0, 17.0), (-12.5, 31.0)],
                    [(7.0, 17.0), (13.0, 18.0), (12.5, 31.0)],
                    [(-9.0, 18.0), (-2.0, 18.0), (-7.0, 25.0)],
                    [(-4.0, 18.0), (4.0, 18.0), (-1.0, 25.5)],
                    [(1.0, 18.0), (9.0, 18.0), (6.0, 25.0)],
                    [(-13.0, 19.0), (-9.0, 10.0), (-18.0, 12.0)],
                    [(-9.0, 13.0), (-2.0, 11.0), (-11.0, 4.5)],
                    [(-3.0, 12.0), (4.0, 12.0), (1.0, 3.0)],
                    [(3.0, 12.0), (9.0, 13.0), (12.0, 5.0)],
                    [(9.0, 10.0), (13.0, 19.0), (18.0, 12.0)],
                    [(-13.0, 22.0), (-10.0, 17.0), (-18.0, 21.0)],
                    [(13.0, 22.0), (10.0, 17.0), (18.0, 21.0)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-8.0, 15.0), (-3.0, 12.5), (3.0, 13.5)]),
                    1.5,
                    0.7,
                    Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]),
                );
                for (a, b) in [
                    ((-3.0, 18.0), (-6.0, 23.0)),
                    ((2.0, 18.0), (0.0, 24.0)),
                    ((8.0, 17.0), (10.0, 28.0)),
                    ((-9.0, 18.0), (-11.0, 27.0)),
                ] {
                    p.line(self.up(a.0, a.1), self.up(b.0, b.1), hair, 1);
                }
            }
            Who::Smith => {
                p.ball(self.up(0.0, 18.0), (10.0, 7.0), hair);
                self.lay(p);
                p = part();
                p.lit(
                    &self.ups(&[(-10.5, 17.5), (10.5, 17.5), (10.0, 21.5), (-10.0, 21.5)]),
                    CLOTH,
                );
                p.inside();
                for x in [-7.0, -2.5, 2.0, 6.5] {
                    p.disc(self.up(x, 19.5), (1.2, 1.2), NAVY, 2);
                }
                self.lay(p);
                // Barba cheia.
                p = part();
                p.poly(
                    &self.ups(&[
                        (-9.5, 27.0),
                        (-6.0, 29.0),
                        (-2.5, 28.5),
                        (2.5, 28.5),
                        (6.0, 29.0),
                        (9.5, 27.0),
                        (7.5, 34.0),
                        (0.0, 39.0),
                        (-7.5, 34.0),
                    ]),
                    hair,
                    2,
                );
                p.inside();
                p.line(self.up(-2.0, 31.5), self.up(2.0, 31.5), hair, 1);
                p.line(self.up(-4.0, 32.0), self.up(-3.0, 36.0), hair, 3);
                p.line(self.up(3.0, 33.0), self.up(2.0, 36.0), hair, 1);
            }
            Who::Elder => {
                // Barba e sobrancelhas brancas sob um chapéu de palha.
                p.poly(
                    &self.ups(&[
                        (-7.0, 29.0),
                        (-2.0, 29.5),
                        (2.0, 29.5),
                        (7.0, 29.0),
                        (4.5, 36.0),
                        (0.0, 42.0),
                        (-4.5, 36.0),
                    ]),
                    CLOTH,
                    2,
                );
                p.inside();
                p.line(self.up(1.0, 31.0), self.up(0.5, 39.0), CLOTH, 1);
                self.lay(p);
                p = part();
                p.poly_by(
                    &self.ups(&[
                        (-17.0, 21.0),
                        (-9.0, 14.0),
                        (0.0, 8.0),
                        (9.0, 14.0),
                        (17.0, 21.0),
                        (0.0, 24.0),
                    ]),
                    STRAW,
                    |u, v| {
                        if u + v * 0.3 < 0.4 {
                            3
                        } else if u > 0.72 {
                            1
                        } else {
                            2
                        }
                    },
                );
                p.inside();
                for x in [-11.0, -5.0, 0.0, 5.0, 11.0] {
                    p.line(self.up(0.0, 9.0), self.up(x, 23.0), STRAW, 1);
                }
            }
            Who::Girl => {
                p.ball(self.up(0.0, 18.0), (11.0, 7.6), hair);
                for tip in [
                    [(-11.5, 17.0), (-6.5, 17.0), (-10.0, 33.0)],
                    [(6.5, 17.0), (11.5, 17.0), (10.0, 33.0)],
                    [(-9.0, 18.0), (0.0, 18.0), (-6.0, 24.5)],
                    [(-4.0, 18.0), (4.0, 18.0), (0.0, 24.5)],
                    [(0.0, 18.0), (9.0, 18.0), (6.0, 24.5)],
                ] {
                    p.poly(&self.ups(&tip), hair, 2);
                }
                p.inside();
                p.trail(
                    &self.ups(&[(-7.0, 15.5), (-2.0, 13.5), (4.0, 14.5)]),
                    1.4,
                    0.7,
                    Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]),
                );
                self.lay(p);
                // Coque e flor no cabelo.
                p = part();
                p.ball(self.up(0.0, 10.0), (5.0, 4.0), hair);
                self.lay(p);
                p = part();
                for i in 0..5 {
                    let a = i as f32 * TAU / 5.0 - PI / 2.0;
                    p.disc(
                        self.up(8.0 + a.cos() * 2.0, 15.0 + a.sin() * 2.0),
                        (1.6, 1.6),
                        PINK,
                        3,
                    );
                }
                p.disc(self.up(8.0, 15.0), (1.1, 1.1), GOLD, 3);
            }
        }
        self.lay(p);
    }

    fn head_side(&mut self) {
        let hair = self.c.hair;
        let mut p = part();
        p.ball(self.up(-2.0, 21.5), (10.5, 10.5), hair);
        self.lay(p);
        let mut p = part();
        p.ball(self.up(2.0, 23.5), (7.6, 8.2), self.c.skin);
        p.poly(
            &self.ups(&[
                (-4.0, 25.0),
                (9.4, 24.0),
                (10.4, 27.4),
                (8.6, 29.0),
                (8.2, 31.0),
                (4.5, 33.4),
                (-1.0, 31.5),
            ]),
            self.c.skin,
            2,
        );
        p.inside();
        p.poly(
            &self.ups(&[(-6.0, 18.0), (10.0, 18.0), (10.0, 23.0), (-6.0, 23.0)]),
            self.c.skin,
            1,
        );
        p.poly(
            &self.ups(&[(-5.0, 28.0), (2.0, 31.0), (4.0, 34.0), (-4.0, 34.0)]),
            self.c.skin,
            1,
        );
        self.lay(p);
        // Olho, sobrancelha e boca.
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
        if self.who == Who::Berserker {
            for (x, y) in [(4, 29), (4, 30), (5, 30)] {
                put(x, y, 0xd93a48);
            }
        }
        let shine = Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]);
        let mut p = part();
        p.ball(self.up(-1.0, 17.0), (10.5, 7.0), hair);
        let wild = self.who == Who::Berserker;
        let tips: &[[Point; 3]] = if wild {
            &[
                [(-4.0, 17.0), (3.0, 17.0), (-3.0, 30.0)],
                [(1.0, 17.0), (7.0, 17.0), (4.0, 24.5)],
                [(5.0, 15.0), (10.0, 18.0), (10.5, 24.0)],
                [(-10.0, 18.0), (-3.0, 17.0), (-8.0, 31.0)],
                [(-11.0, 14.0), (-6.0, 10.0), (-17.0, 8.0)],
                [(-7.0, 12.0), (0.0, 11.0), (-9.0, 3.0)],
                [(-2.0, 12.0), (5.0, 12.0), (1.0, 3.5)],
                [(-11.0, 21.0), (-9.0, 15.0), (-19.0, 17.0)],
                [(4.0, 11.0), (9.0, 16.0), (11.0, 8.0)],
            ]
        } else {
            &[
                [(-3.0, 17.0), (3.0, 17.0), (-1.0, 28.5)],
                [(0.0, 17.0), (6.0, 17.0), (4.0, 25.0)],
                [(4.0, 15.0), (10.0, 18.0), (9.5, 25.5)],
                [(-9.0, 18.0), (-2.0, 17.0), (-6.0, 30.0)],
                [(-11.5, 18.0), (-6.0, 18.0), (-12.0, 28.0)],
                [(-8.0, 13.0), (4.0, 11.0), (-9.0, 6.5)],
                [(-3.0, 12.0), (7.0, 14.0), (-1.0, 7.5)],
            ]
        };
        for tip in tips {
            p.poly(&self.ups(tip), hair, 2);
        }
        p.inside();
        p.trail(
            &self.ups(&[(-7.0, 15.5), (-2.0, 13.5), (3.0, 14.0)]),
            1.4,
            0.7,
            shine,
        );
        p.line(self.up(-3.0, 18.0), self.up(-5.0, 28.0), hair, 1);
        p.line(self.up(2.0, 18.0), self.up(0.5, 25.0), hair, 1);
        p.line(self.up(6.0, 17.0), self.up(5.5, 22.0), hair, 1);
        self.lay(p);
        if self.who == Who::Knight {
            let mut p = part();
            p.poly(
                &self.ups(&[(-11.5, 19.0), (9.5, 18.0), (10.0, 20.0), (-11.5, 21.0)]),
                STEEL,
                2,
            );
            p.inside();
            p.line(self.up(-11.0, 18.5), self.up(9.0, 18.0), STEEL, 4);
            self.lay(p);
            let mut p = part();
            p.ball(self.up(8.5, 19.3), (1.8, 2.4), BLUE);
            self.lay(p);
        }
        if self.who == Who::Ronin {
            let mut p = part();
            p.poly(
                &self.ups(&[(-9.0, 12.0), (-5.0, 11.0), (-4.0, 16.0), (-8.0, 17.0)]),
                RED,
                2,
            );
            self.lay(p);
        }
    }

    fn head_back(&mut self) {
        let hair = self.c.hair;
        let mut p = part();
        p.ball(self.up(0.0, 21.5), (11.0, 11.0), hair);
        let tips: &[[Point; 3]] = if self.who == Who::Berserker {
            &[
                [(-13.0, 19.0), (-9.0, 10.0), (-18.0, 12.0)],
                [(-9.0, 13.0), (-2.0, 11.0), (-11.0, 4.5)],
                [(-3.0, 12.0), (4.0, 12.0), (1.0, 3.0)],
                [(3.0, 12.0), (9.0, 13.0), (12.0, 5.0)],
                [(9.0, 10.0), (13.0, 19.0), (18.0, 12.0)],
                [(-11.0, 24.0), (-4.0, 28.0), (-11.0, 36.0)],
                [(11.0, 24.0), (4.0, 28.0), (11.0, 36.0)],
            ]
        } else {
            &[
                [(-11.0, 23.0), (-4.0, 27.0), (-9.0, 34.0)],
                [(-6.0, 26.0), (0.0, 28.0), (-3.0, 35.0)],
                [(0.0, 28.0), (6.0, 26.0), (3.5, 35.0)],
                [(4.0, 27.0), (11.0, 23.0), (9.0, 34.0)],
                [(-8.0, 13.0), (3.0, 12.0), (-6.0, 7.0)],
                [(-3.0, 13.0), (8.0, 14.0), (-1.0, 7.5)],
            ]
        };
        for tip in tips {
            p.poly(&self.ups(tip), hair, 2);
        }
        p.inside();
        let shine = Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]);
        p.trail(
            &self.ups(&[(-7.0, 17.0), (-1.0, 14.5), (5.0, 16.0)]),
            1.5,
            0.7,
            shine,
        );
        for (a, b) in [
            ((-5.0, 21.0), (-7.0, 30.0)),
            ((0.0, 22.0), (0.0, 31.0)),
            ((5.0, 21.0), (7.0, 30.0)),
        ] {
            p.line(self.up(a.0, a.1), self.up(b.0, b.1), hair, 1);
        }
        self.lay(p);
        match self.who {
            Who::Knight => {
                let mut p = part();
                p.poly(
                    &self.ups(&[(-11.5, 19.0), (11.5, 19.0), (11.0, 21.0), (-11.0, 21.0)]),
                    STEEL,
                    2,
                );
                p.inside();
                p.line(self.up(-11.0, 18.5), self.up(8.0, 18.5), STEEL, 4);
                self.lay(p);
            }
            Who::Ronin => {
                // Rabo de cavalo preso com fita vermelha.
                let s = self.pose.wind.sin();
                let mut p = part();
                p.trail(
                    &self.ups(&[
                        (0.0, 14.0),
                        (2.0 + s * 0.5, 22.0),
                        (3.0 + s, 31.0),
                        (1.0 + s * 2.0, 38.0),
                    ]),
                    4.2,
                    1.0,
                    hair,
                );
                self.lay(p);
                let mut p = part();
                p.ball(self.up(0.0, 14.5), (3.6, 2.4), RED);
                self.lay(p);
            }
            _ => {}
        }
    }
}

/// Onde fica a mão da espada em cada vista: solta, no preparo, no golpe e na defesa.
/// O jogo usa os mesmos lugares para desenhar a espada (`render.rs`).
pub(crate) const HANDS: [[Point; 4]; 3] = [
    [(21.0, 45.0), (41.0, 39.0), (32.0, 46.0), (35.0, 42.0)],
    [(33.0, 46.0), (27.0, 37.0), (44.0, 41.0), (41.0, 40.0)],
    [(43.0, 45.0), (23.0, 39.0), (32.0, 36.0), (28.0, 39.0)],
];

pub(crate) fn poses(view: View) -> Vec<Pose> {
    let hands = HANDS[view as usize];
    let side = view == View::Side;
    let rest_other = match view {
        View::Front => (43.0, 45.0),
        View::Side => (36.0, 45.0),
        View::Back => (21.0, 45.0),
    };
    let stance = if side {
        [(-3.0, 0.0), (3.0, 0.0)]
    } else {
        [(0.0, 0.0); 2]
    };
    let rest = Pose {
        down: 0.0,
        lean: 0.0,
        feet: stance,
        weapon: hands[0],
        other: rest_other,
        wind: 0.0,
        face: Face::Open,
    };
    let mut all = Vec::new();
    // Respirando.
    for i in 0..4 {
        let down = [0.0, 0.0, 1.0, 1.0][i];
        all.push(Pose {
            down,
            weapon: (hands[0].0, hands[0].1 + down),
            other: (rest_other.0, rest_other.1 + down),
            wind: i as f32 * TAU / 4.0,
            ..rest
        });
    }
    // Andando.
    for i in 0..6 {
        let phase = i as f32 * TAU / 6.0;
        let (s, c) = phase.sin_cos();
        let feet = if side {
            [(c * 7.0, s.max(0.0) * 4.0), (-c * 7.0, (-s).max(0.0) * 4.0)]
        } else {
            [
                (0.4, s.max(0.0) * 4.0 - c * 0.8),
                (-0.4, (-s).max(0.0) * 4.0 + c * 0.8),
            ]
        };
        let down = if s.abs() > 0.5 { -1.0 } else { 0.0 };
        let swing = if side { -c * 6.0 } else { 0.0 };
        let raise = if side { -(c.abs()) * 1.5 } else { c * 1.5 };
        all.push(Pose {
            down,
            lean: if side { 1.0 } else { 0.0 },
            feet,
            weapon: (hands[0].0 + swing * 0.35, hands[0].1 + down + raise * 0.6),
            other: (rest_other.0 - swing, rest_other.1 + down - raise),
            wind: phase * 2.0,
            face: Face::Open,
        });
    }
    let lunge = |dir: f32| {
        if side {
            [(-7.0 * dir, 0.0), (6.0, 0.0)]
        } else {
            [(-2.0, 0.0), (2.0, 0.0)]
        }
    };
    // Preparo, golpe, fim do golpe e defesa.
    let near = |p: Point| (p.0 + if side { -2.0 } else { 2.0 }, p.1 + 2.0);
    all.push(Pose {
        down: 2.0,
        lean: if side { -2.0 } else { 0.0 },
        feet: lunge(0.6),
        weapon: hands[1],
        other: near(hands[1]),
        wind: 1.0,
        face: Face::Fierce,
    });
    for (wind, extra) in [(2.5, 0.0), (4.0, 1.0)] {
        all.push(Pose {
            down: 2.0 + extra,
            lean: if side { 3.0 } else { 0.0 },
            feet: lunge(1.2),
            weapon: hands[2],
            other: near(hands[2]),
            wind,
            face: Face::Fierce,
        });
    }
    all.push(Pose {
        down: 2.0,
        lean: 0.0,
        feet: lunge(0.8),
        weapon: hands[3],
        other: near(hands[3]),
        wind: 0.5,
        face: Face::Fierce,
    });
    all
}

/// Encolhido, rolando. Serve para as três vistas, porque o jogo gira o quadro.
fn rolling(who: Who) -> Sheet {
    let c = cloth(who);
    let mut out = Sheet::new(CELL, CELL);
    let mut p = part();
    p.trail(
        &[(24.0, 24.0), (18.0, 30.0), (17.0, 38.0)],
        3.0,
        1.2,
        c.scarf,
    );
    out.lay(&p);
    let mut p = part();
    p.ball((32.0, 33.0), (11.0, 11.0), c.coat);
    out.lay(&p);
    let mut p = part();
    p.trail(
        &[(38.0, 26.0), (42.0, 34.0), (36.0, 41.0)],
        4.2,
        3.6,
        c.pants,
    );
    p.ball((32.0, 42.5), (4.0, 3.0), c.boots);
    out.lay(&p);
    let mut p = part();
    p.ball((29.0, 29.0), (8.5, 8.5), c.hair);
    for tip in [
        [(21.0, 30.0), (24.0, 22.0), (15.0, 24.0)],
        [(24.0, 23.0), (31.0, 21.0), (24.0, 16.0)],
        [(30.0, 21.0), (36.0, 24.0), (36.0, 17.0)],
    ] {
        p.poly(&tip, c.hair, 2);
    }
    p.inside();
    p.trail(
        &[(24.0, 27.0), (28.0, 24.0)],
        1.4,
        0.8,
        Ramp([
            c.hair.0[0],
            c.hair.0[3],
            c.hair.0[3],
            c.hair.0[4],
            c.hair.0[4],
        ]),
    );
    out.lay(&p);
    let mut p = part();
    p.limb((25.0, 38.0), 3.2, (35.0, 37.0), 2.8, c.coat);
    p.ball((36.5, 36.5), (2.4, 2.4), c.skin);
    out.lay(&p);
    out.outlined(INK)
}

/// Linhas: frente, lado direito e costas de cada classe. Colunas: 4 parado, 6 andando, preparo,
/// golpe, fim do golpe, defesa, esquiva e dano.
pub fn player() -> Sheet {
    let mut frames = Vec::new();
    for who in [Who::Ronin, Who::Knight, Who::Berserker] {
        for view in [View::Front, View::Side, View::Back] {
            let poses = poses(view);
            frames.extend(poses.iter().map(|pose| person(who, view, *pose)));
            frames.push(rolling(who));
            let side = view == View::Side;
            frames.push(person(
                who,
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
    frames.extend(crate::heroes::frames());
    Sheet::grid(&frames, 16)
}

/// Ferreiro, ancião e moça da vila, uma linha cada, com quatro quadros parados.
pub fn people() -> Sheet {
    let mut frames = Vec::new();
    for who in [Who::Smith, Who::Elder, Who::Girl] {
        for i in 0..4 {
            let mut pose = poses(View::Front)[i];
            if i == 3 {
                pose.face = Face::Blink;
            }
            if who == Who::Girl {
                // As mãos juntas na frente.
                pose.weapon = (30.0, 45.0 + pose.down);
                pose.other = (34.0, 45.0 + pose.down);
            }
            let body = person(who, View::Front, pose);
            let mut sheet = Sheet::new(CELL, CELL);
            match who {
                Who::Smith => {
                    // O martelo sobe e desce no ombro.
                    let y = pose.down;
                    let mut p = part();
                    p.limb((20.0, 47.0 + y), 1.3, (13.0, 34.0 + y), 1.3, WOOD);
                    sheet.lay(&p);
                    let mut p = part();
                    p.lit(
                        &[
                            (7.0, 33.0 + y),
                            (15.0, 28.0 + y),
                            (18.0, 33.0 + y),
                            (10.0, 38.0 + y),
                        ],
                        IRON,
                    );
                    sheet.lay(&p);
                }
                Who::Elder => {
                    let mut p = part();
                    p.trail(
                        &[(20.0, 55.0), (20.0, 32.0), (17.0, 28.0), (20.0, 25.0)],
                        1.4,
                        1.4,
                        WOOD,
                    );
                    sheet.lay(&p);
                }
                _ => {}
            }
            let mut sheet = sheet.outlined(INK);
            sheet.paste(&body, 0, 0);
            frames.push(sheet);
        }
    }
    Sheet::grid(&frames, 4)
}

/// As cores de cada classe, para os retratos.
pub fn class_colors(index: usize) -> [Ramp; 8] {
    let c = cloth([Who::Ronin, Who::Knight, Who::Berserker][index]);
    [
        c.skin, c.hair, c.eyes, c.coat, c.trim, c.pants, c.boots, c.scarf,
    ]
}
