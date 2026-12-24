//! Como as Duas Irmãs, o Caminho Longo e as Mãos Vazias aparecem lutando: o rastro de cada golpe no
//! tamanho que a regra usa, a adaga no ar, a arma na mão, o soco carregando, os golpes finais e o que
//! cada uma guarda.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use laminas_core::branch::Branch;
use laminas_core::combat::Shape;
use laminas_core::data::{SwordId, SwordKind};
use laminas_core::field::Wave;
use laminas_core::lands::Realm;
use laminas_core::melee::ROAD_RADIUS;
use laminas_core::player::{Action, AttackState, Move, Phase, Player};
use laminas_core::soul::{MAX_HEAT, MAX_PACE};
use macroquad::prelude::*;

use crate::aura;
use crate::sprites::{Look, Sheet, Sprites};

/// Quadros de `shots.png`, `fx.png` e `souls.png` usados aqui.
const DAGGER_SPIN: u32 = 4;
const PUNCH: u32 = 21;
const BURST: u32 = 22;
const GLINT: u32 = 9;
const HONED_MARK: u32 = 21;
const PACE_MARK: u32 = 27;
const HEAT_MARK: u32 = 29;
/// Quanto do quadro da arma some quando uma das adagas está no ar: a de baixo.
const LONE_DAGGER: f32 = 6.0;
/// O punho fica à frente do meio do quadro dele.
const KNUCKLES: f32 = 4.0;
/// Passos que um corte das adagas fica na tela.
const CUT_LIFE: u32 = 6;

const NIGHT: Color = aura::NIGHT;

/// A cor da peça na mão: a da arma, ou a do reino em que ela nasceu.
pub fn color(player: &Player, sword: SwordId) -> Color {
    match player.realm_of(sword).filter(|_| sword.traveler()) {
        Some(Realm::Forge) => Color::new(1.0, 0.56, 0.16, 1.0),
        Some(Realm::Blood) => aura::CRIMSON,
        Some(Realm::Venom) => aura::VENOM,
        None => aura::color_of(sword),
    }
}

/// O segundo tom do rastro, que separa bem a peça de um reino da do ferreiro.
fn accent(player: &Player, sword: SwordId) -> Color {
    match player.realm_of(sword).filter(|_| sword.traveler()) {
        Some(Realm::Forge) => aura::GOLDEN,
        Some(Realm::Blood) => aura::PINK,
        Some(Realm::Venom) => aura::VIOLET,
        None => WHITE,
    }
}

/// Um toque da cor do reino nos desenhos prontos, que só têm a versão do ferreiro.
fn tint(player: &Player, sword: SwordId) -> Color {
    if player.realm_of(sword).is_none() {
        return WHITE;
    }
    let c = color(player, sword);
    let mix = |v: f32| 0.6 + v * 0.4;
    Color::new(mix(c.r), mix(c.g), mix(c.b), 1.0)
}

fn melee(kind: SwordKind) -> bool {
    matches!(kind, SwordKind::Daggers | SwordKind::Pole | SwordKind::Fists)
}

/// O que a arma na mão guarda: quantos acesos, de quantos, e o quadro aceso em `souls.png`.
pub fn kept(player: &Player, sword: SwordId) -> Option<(u8, u8, u32)> {
    Some(match sword {
        SwordId::DuasIrmas => (u8::from(player.honed()), 1, HONED_MARK),
        SwordId::CaminhoLongo => (player.pace(), MAX_PACE, PACE_MARK),
        SwordId::MaosVazias => (player.heat(), MAX_HEAT, HEAT_MARK),
        _ => return None,
    })
}

/// Quanto cortar do quadro da arma, por baixo: com uma adaga no ar, a mão fica só com a outra.
pub fn crop(player: &Player, sword: SwordId) -> f32 {
    if sword == SwordId::DuasIrmas && player.dagger_out() {
        LONE_DAGGER
    } else {
        0.0
    }
}

/// Quanto o jogador sai do chão nos dois saltos.
pub fn lift(attack: &AttackState) -> f32 {
    // `cut` vai de -1 a 0 na preparação e de 0 a 1 no corte.
    let done = match attack.mv {
        Move::Branch(Branch::Vault) => attack.cut(),
        Move::Branch(Branch::PoleVault) => 1.0 + attack.cut(),
        _ => return 0.0,
    };
    (done.clamp(0.0, 1.0) * PI).sin() * 14.0
}

/// Se o golpe leva o corpo e deixa vultos, mesmo sem ser uma estocada.
pub fn lunges(attack: &AttackState) -> bool {
    match attack.mv {
        Move::Branch(Branch::PoleVault) => attack.phase() != Phase::Recovery,
        Move::Branch(Branch::Vault | Branch::Knee) => attack.phase() == Phase::Active,
        Move::Transition => {
            attack.phase() == Phase::Active
                && matches!(attack.kind, SwordKind::Daggers | SwordKind::Fists)
        }
        _ => false,
    }
}

/// Um pedaço do rastro, medido a partir do meio do jogador. Os ângulos são os da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// Um crescente que varre de `from` a `to`, com a borda de fora em `radius`.
    Arc {
        radius: f32,
        from: f32,
        to: f32,
        wide: f32,
    },
    Line {
        from: Vec2,
        to: Vec2,
        wide: f32,
    },
    /// A volta toda, até onde o golpe chega.
    Ring { radius: f32, wide: f32 },
    /// O golpe de cima: sobe atrás da cabeça e cai à frente.
    Slam { radius: f32, wide: f32 },
    Fist { at: Vec2, angle: f32, scale: f32 },
    Burst { at: Vec2, step: u32, scale: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    /// De qual corte ou volta do golpe ele é.
    #[cfg_attr(not(test), allow(dead_code))]
    pub strike: usize,
    pub mark: Mark,
    pub alpha: f32,
}

fn polar(angle: f32, far: f32) -> Vec2 {
    Vec2::from_angle(angle) * far
}

/// Até onde e quanto para cada lado o golpe alcança.
fn spread(area: Option<Shape>) -> (f32, f32) {
    match area {
        Some(Shape::Arc { reach, cos }) if cos <= -1.0 => (reach, PI),
        Some(Shape::Arc { reach, cos }) => (reach, cos.min(1.0).acos()),
        Some(Shape::Thrust { reach }) => (reach, 0.15),
        None => (0.0, 0.0),
    }
}

/// Os rastros que aparecem neste passo do golpe, de um jogador virado para `facing`.
pub fn strokes(attack: &AttackState, area: Option<Shape>, facing: f32) -> Vec<Stroke> {
    if !melee(attack.kind) || matches!(attack.mv, Move::Skill(_)) {
        return Vec::new();
    }
    let (windup, active) = attack.steps();
    let cutting = active - windup;
    let life = match (attack.kind, attack.mv) {
        (SwordKind::Daggers, Move::Light(_) | Move::Transition) => CUT_LIFE,
        (_, Move::Branch(Branch::Flurry)) => 5,
        (_, Move::Branch(Branch::Windmill)) => 6,
        (_, Move::Branch(Branch::Whirl)) => 8,
        _ => cutting + 5,
    };
    let mut out = Vec::new();
    for (k, start) in attack.strikes().into_iter().enumerate() {
        let Some(age) = attack.t.checked_sub(start).filter(|&age| age < life) else {
            continue;
        };
        let alpha = (2.0 * (life - age) as f32 / life as f32).min(1.0);
        // O golpe já acertou a área toda: o rastro nasce quase inteiro e completa em um passo.
        let reveal = ((age + 2) as f32 / 3.0).min(1.0);
        let mut push = |mark| {
            out.push(Stroke {
                strike: k,
                mark,
                alpha,
            });
        };
        plan(attack, spread(area), facing, (k, age, reveal), &mut push);
    }
    // A vara e o moinho mostram até onde chegam enquanto duram.
    if attack.mv == Move::Branch(Branch::Windmill) && attack.phase() == Phase::Active {
        let (radius, _) = spread(area);
        let spin = attack.t as f32 * 1.3;
        for side in [0.0, PI] {
            out.push(Stroke {
                strike: 0,
                mark: Mark::Arc {
                    radius: radius - 9.0,
                    from: facing + spin + side - 1.9,
                    to: facing + spin + side,
                    wide: 5.0,
                },
                alpha: 0.85,
            });
        }
    }
    out
}

/// O desenho de um corte: o `k`-ésimo do golpe, com `age` passos de vida.
fn plan(
    attack: &AttackState,
    (reach, half): (f32, f32),
    f: f32,
    (k, age, reveal): (usize, u32, f32),
    push: &mut impl FnMut(Mark),
) {
    let arc = |radius: f32, from: f32, to: f32, wide: f32| Mark::Arc {
        radius,
        from,
        to: from + (to - from) * reveal,
        wide,
    };
    let sweep = |dir: f32, radius: f32, wide: f32| arc(radius, f - dir * half, f + dir * half, wide);
    let burst = |at: Vec2, scale: f32| Mark::Burst {
        at,
        step: (age / 2).min(2),
        scale,
    };
    let side = Vec2::from_angle(f + FRAC_PI_2);
    match (attack.kind, attack.mv) {
        (SwordKind::Daggers, Move::Light(_) | Move::Transition) => {
            let wide = if attack.mv == Move::Transition { 6.0 } else { 4.5 };
            // Dois crescentes que vão e voltam e, afiadas, mais dois riscos em cruz.
            let cross = |way: f32| Mark::Line {
                from: polar(f - way * half * 0.85, reach),
                to: polar(f + way * half * 0.7, reach * 0.3),
                wide: 3.5,
            };
            push(match k {
                0 => sweep(1.0, reach, wide),
                1 => sweep(-1.0, reach - 5.0, wide),
                2 => cross(1.0),
                _ => cross(-1.0),
            });
        }
        // A adaga atirada só deixa o risco da mão que a soltou.
        (SwordKind::Daggers, Move::Heavy) if attack.throws => push(Mark::Line {
            from: polar(f, 7.0),
            to: polar(f, 7.0 + 16.0 * reveal),
            wide: 2.5,
        }),
        (SwordKind::Daggers, Move::Heavy) => push(sweep(1.0, reach, 7.0)),
        (SwordKind::Daggers, Move::Branch(Branch::Vault)) => {
            let spin = f + attack.t as f32 * 0.55;
            for half_turn in [0.0, PI] {
                push(arc(reach, spin + half_turn, spin + half_turn + 2.6, 5.0));
            }
        }
        (SwordKind::Daggers, Move::Branch(Branch::Whirl)) => {
            // Cada lâmina de um lado, e a segunda volta roda ao contrário.
            let way = if k == 0 { 1.0 } else { -1.0 };
            for (blade, radius) in [(0.0, reach), (PI, reach - 7.0)] {
                push(arc(radius, f + blade, f + blade + way * 2.9, 5.0));
            }
        }
        (SwordKind::Daggers, _) => {
            push(sweep(1.0, reach, 6.0));
            push(sweep(-1.0, reach - 6.0, 6.0));
        }
        (SwordKind::Pole, Move::Light(n)) => {
            let way = if n == 2 { -1.0 } else { 1.0 };
            push(sweep(way, reach, if n == 3 { 10.0 } else { 7.5 }));
        }
        (SwordKind::Pole, Move::Heavy) => {
            push(Mark::Slam {
                radius: reach * reveal,
                wide: 5.5,
            });
            push(sweep(1.0, reach, 4.0));
            push(burst(polar(f, reach - 6.0), 0.7));
        }
        (SwordKind::Pole, Move::Branch(Branch::PoleVault)) => {
            let grown = 0.55 + 0.45 * reveal;
            push(Mark::Ring {
                radius: reach * grown,
                wide: 5.0,
            });
            for n in 0..8 {
                let angle = f + n as f32 * TAU / 8.0 + 0.4;
                push(Mark::Line {
                    from: polar(angle, reach * 0.45),
                    to: polar(angle, reach * grown - 3.0),
                    wide: 2.5,
                });
            }
        }
        (SwordKind::Pole, Move::Branch(Branch::Windmill)) => push(Mark::Ring {
            radius: reach,
            wide: 3.0,
        }),
        (SwordKind::Pole, Move::Finisher) => {
            push(Mark::Slam {
                radius: reach * reveal,
                wide: 9.0,
            });
            push(sweep(1.0, reach, 8.0));
        }
        (SwordKind::Pole, _) => push(arc(reach, f - half + 0.15, f + half - 0.15, 7.5)),
        (SwordKind::Fists, Move::Light(n)) => {
            // Um punho de cada vez; o terceiro vai no meio, maior. O soco é a própria faixa na mão.
            let (off, size) = match n {
                1 => (-5.0, 0.45),
                2 => (5.0, 0.45),
                _ => (0.0, 0.65),
            };
            let tip = polar(f, reach - 1.0) + side * off;
            push(Mark::Line {
                from: tip - polar(f, 12.0),
                to: tip - polar(f, 3.0),
                wide: 2.5,
            });
            push(burst(tip, size));
            push(sweep(1.0, reach, 2.0));
        }
        (SwordKind::Fists, Move::Branch(Branch::Flurry)) => {
            // Na sequência os punhos se multiplicam, um de cada lado.
            let off = [-7.0, 7.0, -3.0, 3.0][k.min(3)];
            push(Mark::Fist {
                at: polar(f, reach - 4.0) + side * off,
                angle: f,
                scale: 0.65,
            });
            push(burst(polar(f, reach - 1.0) + side * off, 0.5));
            push(sweep(if k % 2 == 0 { 1.0 } else { -1.0 }, reach, 2.0));
        }
        (SwordKind::Fists, Move::Branch(Branch::Knee)) => {
            push(sweep(1.0, reach, 7.0));
            push(sweep(-1.0, reach - 8.0, 3.0));
            push(burst(polar(f, reach - 6.0), 0.85));
        }
        // O soco carregado, o da troca e o golpe final: o tamanho conta a força.
        (SwordKind::Fists, mv) => {
            let force = attack.punch_strength().unwrap_or(if mv == Move::Finisher {
                1.0
            } else {
                0.6
            });
            push(sweep(1.0, reach, 2.0 + 5.0 * force));
            push(burst(polar(f, reach), 0.55 + 0.8 * force));
            // O rastro do braço: dois riscos ao lado, mais longos quanto mais força.
            for off in [-7.0, 7.0] {
                let to = polar(f, reach - 6.0) + side * off;
                push(Mark::Line {
                    from: to - polar(f, 8.0 + 12.0 * force),
                    to,
                    wide: 2.0 + 2.0 * force,
                });
            }
        }
        _ => {}
    }
}

/// Uma faixa que segue os pontos, grossa como `wide` manda em cada um, de 0 a 1 do caminho.
fn ribbon(points: &[Vec2], wide: impl Fn(f32) -> f32, color: Color) {
    let last = points.len().saturating_sub(1);
    let edge = |i: usize| {
        let ahead = points[(i + 1).min(last)] - points[i.saturating_sub(1)];
        let aside = ahead.normalize_or_zero().perp() * wide(i as f32 / last as f32) / 2.0;
        (points[i] + aside, points[i] - aside)
    };
    for i in 0..last {
        let ((a, b), (c, d)) = (edge(i), edge(i + 1));
        draw_triangle(a, b, c, color);
        draw_triangle(b, d, c, color);
    }
}

fn faded(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

/// As camadas de um rastro: contorno escuro, a cor, o segundo tom e o fio branco.
struct Ink {
    body: Color,
    accent: Color,
    alpha: f32,
}

impl Ink {
    fn ribbon(&self, points: &[Vec2], wide: f32) {
        // A cauda some fina e a ponta, por onde a arma vai, é a parte grossa.
        let taper = |u: f32| (u.powf(0.55) * (1.0 - u.powi(8))).max(0.12);
        ribbon(points, |u| wide * taper(u) + 2.0, faded(NIGHT, 0.6 * self.alpha));
        ribbon(points, |u| wide * taper(u), faded(self.body, self.alpha));
        ribbon(points, |u| wide * taper(u) * 0.42, faded(self.accent, self.alpha));
        ribbon(points, |u| taper(u).min(1.0), faded(WHITE, 0.9 * self.alpha));
    }

    fn line(&self, from: Vec2, to: Vec2, wide: f32) {
        let points: Vec<Vec2> = (0..=6).map(|i| from.lerp(to, i as f32 / 6.0)).collect();
        self.ribbon(&points, wide);
    }

    /// O arco por dentro de `radius`: a borda de fora fica onde a regra acaba.
    fn arc(&self, center: Vec2, radius: f32, (from, to): (f32, f32), wide: f32) {
        let steps = ((to - from).abs() * 7.0).ceil().max(3.0) as usize;
        let points: Vec<Vec2> = (0..=steps)
            .map(|i| {
                let angle = from + (to - from) * i as f32 / steps as f32;
                center + polar(angle, radius - wide / 2.0)
            })
            .collect();
        self.ribbon(&points, wide);
    }

    fn ring(&self, center: Vec2, radius: f32, wide: f32) {
        let circle = |r: f32, thick: f32, color: Color| {
            let points: Vec<Vec2> = (0..=36)
                .map(|i| center + polar(i as f32 * TAU / 36.0, r))
                .collect();
            ribbon(&points, |_| thick, color);
        };
        let inside = radius - wide / 2.0;
        circle(inside, wide + 1.5, faded(NIGHT, 0.55 * self.alpha));
        circle(inside, wide, faded(self.body, self.alpha));
        circle(radius - 1.0, 1.0, faded(self.accent, self.alpha));
    }
}

fn shot(sprites: &Sprites, frame: u32, at: Vec2, look: Look) {
    sprites.draw(Sheet::Shots, frame, (at.x - 16.0, at.y - 16.0), look);
}

fn paint(sprites: &Sprites, center: Vec2, facing: f32, mark: Mark, ink: &Ink, tinted: Color) {
    let look = |turn: f32, scale: f32| Look {
        turn,
        scale,
        flip_y: turn.cos() < -0.01,
        tint: faded(tinted, ink.alpha),
        ..Look::default()
    };
    match mark {
        Mark::Arc {
            radius,
            from,
            to,
            wide,
        } => ink.arc(center, radius, (from, to), wide),
        Mark::Line { from, to, wide } => ink.line(center + from, center + to, wide),
        Mark::Ring { radius, wide } => ink.ring(center, radius, wide),
        Mark::Slam { radius, wide } => {
            let ahead = polar(facing, 1.0);
            let points: Vec<Vec2> = (0..=14)
                .map(|i| {
                    let u = i as f32 / 14.0 * FRAC_PI_2;
                    center + ahead * (radius * u.sin()) - vec2(0.0, radius * 0.6 * u.cos())
                })
                .collect();
            ink.ribbon(&points, wide);
        }
        Mark::Fist { at, angle, scale } => {
            let at = center + at - polar(angle, KNUCKLES * scale);
            shot(sprites, PUNCH, at, look(angle, scale));
        }
        Mark::Burst { at, step, scale } => {
            let look = Look {
                scale,
                tint: faded(tinted, ink.alpha),
                ..Look::default()
            };
            shot(sprites, BURST + step, center + at, look);
        }
    }
}

fn angle_of(player: &Player) -> f32 {
    let dir = player.facing.vec();
    dir.y.atan2(dir.x)
}

/// O meio do corpo, de onde saem os golpes.
fn middle(player: &Player, attack: &AttackState) -> Vec2 {
    vec2(player.pos.x, player.pos.y - 5.0 - lift(attack))
}

/// Desenha o rastro do golpe das armas de perto do viajante. Devolve `false` para as outras.
pub fn slash(sprites: &Sprites, player: &Player, area: Option<Shape>, attack: &AttackState) -> bool {
    if !melee(attack.kind) || matches!(attack.mv, Move::Skill(_)) {
        return false;
    }
    let (center, facing) = (middle(player, attack), angle_of(player));
    let sword = attack.sword;
    // Afiadas, o fio dos cortes fica dourado.
    let sharp = matches!(attack.mv, Move::Light(_))
        && attack.kind == SwordKind::Daggers
        && (attack.cuts == 4 || (attack.cuts == 2 && player.dagger_out()));
    for stroke in strokes(attack, area, facing) {
        let ink = Ink {
            body: color(player, sword),
            accent: if attack.crit || sharp {
                aura::GOLDEN
            } else {
                accent(player, sword)
            },
            alpha: stroke.alpha,
        };
        paint(sprites, center, facing, stroke.mark, &ink, tint(player, sword));
        if let (true, Mark::Arc { radius, to, .. }) = (sharp, stroke.mark) {
            let at = center + polar(to, radius - 2.0);
            let look = Look {
                scale: 0.9,
                tint: faded(WHITE, stroke.alpha),
                ..Look::default()
            };
            sprites.draw(Sheet::Fx, GLINT, (at.x - 8.0, at.y - 8.0), look);
        }
    }
    true
}

/// O soco juntando força: um anel que se fecha em volta do jogador e faíscas puxadas para a mão.
pub fn charging(sprites: &Sprites, player: &Player, hand: Vec2, clock: u32) {
    let (Some(sword @ SwordId::MaosVazias), Some(part)) = (player.sword(), player.draw()) else {
        return;
    };
    let center = vec2(player.pos.x, player.pos.y - 7.0);
    let ink = Ink {
        body: color(player, sword),
        accent: accent(player, sword),
        alpha: 1.0,
    };
    let full = part >= 1.0;
    let beat = if full { (clock / 3 % 2) as f32 } else { 0.0 };
    let radius = 14.0 + beat;
    let start = -FRAC_PI_2;
    draw_circle_lines(center.x, center.y, radius - 1.5, 1.0, faded(NIGHT, 0.45));
    ink.arc(center, radius, (start, start + TAU * part), 2.0 + 2.0 * part);
    let fist = hand - polar(angle_of(player), 5.0 * part);
    for n in 0..5 {
        let way = polar(n as f32 * TAU / 5.0 + clock as f32 * 0.07, 1.0);
        let near = 1.0 - ((clock + n * 4) % 20) as f32 / 20.0;
        let from = fist + way * (4.0 + near * 10.0);
        ink.line(from + way * 3.0 * part, from, 1.5 + part);
    }
    if full {
        let look = Look {
            scale: 1.4,
            ..Look::default()
        };
        sprites.draw(Sheet::Fx, GLINT, (fist.x - 8.0, fist.y - 8.0), look);
    }
}

/// Como a arma fica na mão nos golpes destas três: para onde aponta e onde fica o meio do desenho.
pub fn held(player: &Player, hand: Vec2) -> Option<(f32, Vec2)> {
    let kind = match player.sword()? {
        SwordId::DuasIrmas => SwordKind::Daggers,
        SwordId::CaminhoLongo => SwordKind::Pole,
        SwordId::MaosVazias => SwordKind::Fists,
        _ => return None,
    };
    // Na esquiva quem manda é a pose dela.
    if matches!(player.action, Action::Dodge { .. }) {
        return None;
    }
    let f = angle_of(player);
    let side = if f.cos() < -0.01 { -1.0 } else { 1.0 };
    // O meio do desenho fica 12 pixels à frente do cabo.
    let at = |angle: f32, slide: f32| Some((angle, hand + polar(angle, 12.0 + slide)));
    let attack = match &player.action {
        Action::Attack(a) if a.kind == kind && !matches!(a.mv, Move::Skill(_)) => Some(a),
        _ => None,
    };
    // Qual corte está saindo e quanto dele já passou.
    let cutting = attack.and_then(|a| {
        let strikes = a.strikes();
        let k = strikes.iter().rposition(|&start| start <= a.t)?;
        let done = ((a.t - strikes[k] + 1) as f32 / 2.0).min(1.0);
        (a.phase() != Phase::Windup).then_some((k, done))
    });
    match kind {
        SwordKind::Fists => {
            // Os punhos apontam sempre para a frente: vão e voltam, sem girar.
            let (slide, off) = match (&player.action, attack) {
                (Action::Charge { t, .. }, _) => {
                    let part = player.draw().unwrap_or(0.0);
                    let shake = if part >= 1.0 { (t % 4 / 2) as f32 } else { 0.0 };
                    (-4.0 - 6.0 * part - shake, 0.0)
                }
                (_, Some(a)) => match (a.phase(), cutting) {
                    (Phase::Windup, _) => (-7.0, 0.0),
                    (Phase::Active, Some((k, _))) => {
                        let turn = match a.mv {
                            Move::Light(n) => u32::from(n),
                            _ => k as u32,
                        };
                        (7.0, if turn % 2 == 0 { 2.5 } else { -2.5 })
                    }
                    _ => (-1.0, 0.0),
                },
                _ => (-4.0, 0.0),
            };
            let aside = polar(f + FRAC_PI_2, off);
            Some((f, hand + polar(f, 12.0 + slide) + aside))
        }
        SwordKind::Daggers => {
            let a = attack?;
            match (a.mv, cutting) {
                (Move::Branch(_), _) => at(f + a.t as f32 * 0.85, -2.0),
                (Move::Heavy, _) if a.phase() == Phase::Windup => at(f - side * 1.9, -3.0),
                (Move::Heavy, _) => at(f, 3.0),
                (_, Some((k, done))) => {
                    let way = if k % 2 == 0 { 1.0 } else { -1.0 };
                    at(f + way * (2.0 * done - 1.0), 2.0)
                }
                _ => at(f - 1.0, -2.0),
            }
        }
        _ => {
            let body = vec2(player.pos.x, player.pos.y - 8.0);
            if matches!(player.action, Action::Guard { .. }) {
                // Atravessado na frente do corpo.
                return Some((f + FRAC_PI_2, body + polar(f, 9.0)));
            }
            let a = attack?;
            let cut = a.cut();
            match a.mv {
                Move::Light(n) => {
                    let way = if n == 2 { -1.0 } else { 1.0 };
                    let done = (cut * 3.0).clamp(0.0, 1.0);
                    at(f + way * (2.0 * done - 1.0) * FRAC_PI_2, 0.0)
                }
                Move::Heavy | Move::Finisher => {
                    let done = (cut * 2.0).clamp(0.0, 1.0);
                    at(f - side * 2.3 * (1.0 - done), 0.0)
                }
                Move::Branch(Branch::Windmill) => {
                    let angle = f + a.t as f32 * 1.3;
                    Some((angle, body + polar(angle, 2.0) - vec2(0.0, lift(a))))
                }
                // Fincada no chão à frente enquanto ele passa por cima.
                Move::Branch(Branch::PoleVault) if a.phase() == Phase::Windup => {
                    at(FRAC_PI_2 - side * 0.5, -4.0)
                }
                Move::Transition => {
                    let angle = f - PI + TAU * (cut * 1.5).clamp(0.0, 1.0);
                    Some((angle, body + polar(angle, 8.0)))
                }
                _ => at(f, 4.0),
            }
        }
    }
}

/// A adaga no ar, girando, com o risco do caminho na cor da peça.
pub fn flying_dagger(sprites: &Sprites, player: &Player, wave: &Wave, clock: u32) {
    let sword = SwordId::DuasIrmas;
    let at = vec2(wave.pos.x, wave.pos.y - 5.0);
    let back = -vec2(wave.dir.x, wave.dir.y);
    let ink = Ink {
        body: color(player, sword),
        accent: accent(player, sword),
        alpha: 0.9,
    };
    let aside = back.perp() * 3.0;
    ink.line(at + back * 26.0, at + back * 6.0, 3.0);
    ink.line(at + back * 18.0 + aside, at + back * 8.0 + aside, 1.5);
    let step = clock / 2 % 4;
    // Na volta, gira ao contrário.
    let step = if wave.returning() { 3 - step } else { step };
    let look = Look {
        tint: tint(player, sword),
        ..Look::default()
    };
    shot(sprites, DAGGER_SPIN + step, at, look);
}

/// A adaga chegando de volta à mão.
pub fn catch(sprites: &Sprites, player: &Player, at: Vec2, t: f32) {
    let sword = SwordId::DuasIrmas;
    let at = at - vec2(0.0, 9.0);
    let ink = Ink {
        body: color(player, sword),
        accent: accent(player, sword),
        alpha: 1.0 - t * t,
    };
    let far = 13.0 - 9.0 * t;
    for turn in [0.0, PI] {
        ink.arc(at, far, (turn - 0.7, turn + 0.7), 2.5);
    }
    let look = Look {
        scale: 1.2 - 0.5 * t,
        tint: faded(WHITE, 1.0 - t),
        ..Look::default()
    };
    sprites.draw(Sheet::Fx, GLINT, (at.x - 8.0, at.y - 8.0), look);
}

/// O que cada uma acrescenta ao golpe final, em cima do alvo.
pub fn flourish(sprites: &Sprites, player: &Player, sword: SwordId, target: Vec2, t: f32) {
    let at = target - vec2(0.0, 6.0);
    let ink = Ink {
        body: color(player, sword),
        accent: accent(player, sword),
        alpha: (2.0 - 2.0 * t).min(1.0),
    };
    let tinted = faded(tint(player, sword), ink.alpha);
    let away = (at - vec2(player.pos.x, player.pos.y - 6.0)).normalize_or_zero();
    match sword {
        // As duas chegam de lados opostos e se cruzam.
        SwordId::DuasIrmas => {
            let come = (t * 2.2).min(1.0);
            for side in [-1.0, 1.0] {
                let from = at + vec2(side * (30.0 - 26.0 * come), -side * (14.0 - 12.0 * come));
                let way = at - from;
                let look = Look {
                    turn: way.y.atan2(way.x),
                    tint: tinted,
                    ..Look::default()
                };
                shot(sprites, DAGGER_SPIN, from, look);
            }
            if come >= 1.0 {
                for way in [vec2(1.0, -0.8), vec2(1.0, 0.8)] {
                    ink.line(at - way * 17.0, at + way * 17.0, 4.0);
                }
            }
        }
        // Uma onda que joga longe quem está em volta.
        SwordId::CaminhoLongo => {
            let grown = 1.0 - (1.0 - (t * 1.4).min(1.0)).powi(3);
            ink.ring(target - vec2(0.0, 5.0), 10.0 + (ROAD_RADIUS - 10.0) * grown, 4.0);
            for n in 0..6 {
                let way = polar(n as f32 * TAU / 6.0 + 0.3, 1.0);
                ink.line(at + way * ROAD_RADIUS * 0.4, at + way * ROAD_RADIUS * grown, 3.0);
            }
        }
        // A palma abre e o alvo vai embora.
        _ => {
            let angle = away.y.atan2(away.x);
            for n in 0..3 {
                let far = 6.0 + t * 30.0 + n as f32 * 8.0;
                ink.arc(at, far, (angle - 0.9, angle + 0.9), 4.0 - n as f32);
            }
            let look = Look {
                scale: 1.1 + t * 0.6,
                tint: tinted,
                ..Look::default()
            };
            shot(sprites, BURST + ((t * 3.0) as u32).min(2), at, look);
        }
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::input::Input;
    use laminas_core::lands::Realm;
    use laminas_core::loot::Rarity;
    use laminas_core::workshop::Item;
    use laminas_core::player::{Action, AttackState, Player};
    use laminas_core::world::World;

    use super::*;

    fn world(sword: SwordId) -> World {
        let data = crate::load_data(&crate::root()).unwrap();
        let lands = crate::load_lands(&crate::root()).unwrap();
        let mut w = World::new_game(data, lands, ClassId::Knight, 1);
        assert!(w.choose_starter(SwordId::VentoRaso));
        hold(&mut w, sword, None);
        w
    }

    fn hold(w: &mut World, sword: SwordId, origin: Option<Realm>) {
        let mut gear = w.roll_gear(Item::Weapon(sword), Rarity::Celestial);
        gear.origin = origin;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.player.equip_gear(0, w.player.gear().last().unwrap().id));
    }

    fn press(w: &mut World, input: Input) -> AttackState {
        w.step(&input);
        match &w.player.action {
            Action::Attack(a) => a.clone(),
            other => panic!("sem golpe: {other:?}"),
        }
    }

    fn light() -> Input {
        Input {
            light: true,
            ..Input::default()
        }
    }

    /// Os cortes que aparecem em cada passo do golpe.
    fn cuts_seen(w: &World, attack: &AttackState) -> Vec<usize> {
        let area = attack.area(w.data.sword(attack.sword));
        let mut seen: Vec<usize> = (0..=attack.total)
            .flat_map(|t| {
                let mut at = attack.clone();
                at.t = t;
                strokes(&at, area, 0.0).into_iter().map(|s| s.strike)
            })
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    }

    #[test]
    fn every_cut_of_the_daggers_leaves_its_own_trail() {
        let mut w = world(SwordId::DuasIrmas);
        let mut attack = press(&mut w, light());
        assert_eq!(cuts_seen(&w, &attack), [0, 1]);
        attack.cuts = 4;
        assert_eq!(cuts_seen(&w, &attack), [0, 1, 2, 3]);
        // E os quatro não são o mesmo desenho repetido.
        let area = attack.area(w.data.sword(attack.sword));
        attack.t = *attack.strikes().last().unwrap();
        let marks: Vec<Mark> = strokes(&attack, area, 0.0).into_iter().map(|s| s.mark).collect();
        for (i, mark) in marks.iter().enumerate() {
            assert!(!marks[..i].contains(mark), "{mark:?}");
        }
    }

    #[test]
    fn a_sweep_reaches_exactly_as_far_as_the_rule() {
        let mut w = world(SwordId::CaminhoLongo);
        let mut attack = press(&mut w, light());
        let sword = w.data.sword(attack.sword).clone();
        // Um passo depois de nascer, o crescente já está inteiro.
        attack.t = attack.strikes()[0] + 1;
        let marks = strokes(&attack, attack.area(&sword), 0.0);
        let arc = marks.iter().find_map(|s| match s.mark {
            Mark::Arc { radius, from, to, .. } => Some((radius, (to - from).abs())),
            _ => None,
        });
        // Meia volta à frente, como a regra: cosseno zero.
        let (radius, span) = arc.expect("a varrida é um arco");
        assert_eq!(radius, sword.reach);
        assert!((span - std::f32::consts::PI).abs() < 0.01, "{span}");
    }

    #[test]
    fn nothing_is_drawn_before_the_cut() {
        let mut w = world(SwordId::MaosVazias);
        let mut attack = press(&mut w, light());
        let area = attack.area(w.data.sword(attack.sword));
        attack.t = attack.steps().0;
        assert!(strokes(&attack, area, 0.0).is_empty());
    }

    #[test]
    fn a_piece_shows_the_colour_of_the_realm_it_was_born_in() {
        let mut w = world(SwordId::CaminhoLongo);
        let shade = |player: &Player| {
            let c = color(player, SwordId::CaminhoLongo);
            [c.r, c.g, c.b]
        };
        let smith = aura::color_of(SwordId::CaminhoLongo);
        assert_eq!(shade(&w.player), [smith.r, smith.g, smith.b]);
        let mut seen = vec![shade(&w.player)];
        for realm in Realm::ALL {
            let mut born = world(SwordId::CaminhoLongo);
            hold(&mut born, SwordId::CaminhoLongo, Some(realm));
            w = born;
            assert!(!seen.contains(&shade(&w.player)), "{realm:?}");
            seen.push(shade(&w.player));
        }
    }

    #[test]
    fn each_weapon_shows_what_it_keeps_in_its_own_frames() {
        let mark = |sword| {
            let w = world(sword);
            kept(&w.player, sword)
        };
        assert_eq!(mark(SwordId::DuasIrmas), Some((0, 1, 21)));
        assert_eq!(mark(SwordId::CaminhoLongo), Some((0, 4, 27)));
        assert_eq!(mark(SwordId::MaosVazias), Some((0, 5, 29)));
        assert_eq!(mark(SwordId::VentoRaso), None);
        let mut w = world(SwordId::DuasIrmas);
        w.player.soul.honed = true;
        w.player.soul.pace = 3;
        w.player.soul.heat = 2;
        assert_eq!(kept(&w.player, SwordId::DuasIrmas), Some((1, 1, 21)));
        assert_eq!(kept(&w.player, SwordId::CaminhoLongo), Some((3, 4, 27)));
        assert_eq!(kept(&w.player, SwordId::MaosVazias), Some((2, 5, 29)));
    }

    #[test]
    fn a_thrown_dagger_leaves_only_one_in_the_hand() {
        let mut w = world(SwordId::DuasIrmas);
        assert_eq!(crop(&w.player, SwordId::DuasIrmas), 0.0);
        w.player.soul.thrown = true;
        assert!(crop(&w.player, SwordId::DuasIrmas) > 0.0);
        assert_eq!(crop(&w.player, SwordId::VentoRaso), 0.0);
    }

    #[test]
    fn the_vaults_leave_the_ground_and_a_light_does_not() {
        let mut w = world(SwordId::CaminhoLongo);
        let mut attack = press(&mut w, light());
        for t in 0..attack.total {
            attack.t = t;
            assert_eq!(lift(&attack), 0.0);
        }
        attack.mv = Move::Branch(Branch::PoleVault);
        attack.t = attack.steps().0 / 2;
        assert!(lift(&attack) > 6.0);
    }
}
