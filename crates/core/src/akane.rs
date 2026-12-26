//! Os golpes de Akane, a Hemomante. A sequência e as pausas são as mesmas de todo chefe.

use std::f32::consts::TAU;

use crate::blood::{Blood, Burst, roomy};
use crate::boss::{Boss, BossMove, Plan, Stage};
use crate::data::{AkaneDef, EnemyDef, EnemyKind, GameData};
use crate::enemy::{Enemy, EnemyState};
use crate::math::{TICK_RATE, Vec2, ticks};
use crate::trick::Shot;
use crate::world::Event;

pub(crate) const PHASE_ONE: [Plan; 4] = [
    &[BossMove::Lances],
    &[BossMove::Thorns],
    &[BossMove::Dive],
    &[BossMove::Drink],
];
pub(crate) const PHASE_TWO: [Plan; 7] = [
    &[BossMove::Blade, BossMove::Thorns],
    &[BossMove::Thorns, BossMove::Lances],
    &[BossMove::Dive, BossMove::Blade],
    &[BossMove::Lances, BossMove::Dive],
    &[BossMove::Thorns, BossMove::Blade],
    &[BossMove::Drink, BossMove::Lances],
    &[BossMove::Moon],
];
pub(crate) const PHASE_THREE: [Plan; 6] = [
    &[BossMove::Rain, BossMove::Blade],
    &[BossMove::Dive, BossMove::Blade, BossMove::Lances],
    &[BossMove::Lances, BossMove::Rain],
    &[BossMove::Thorns, BossMove::Dive, BossMove::Blade],
    &[BossMove::Blade, BossMove::Drink, BossMove::Lances],
    &[BossMove::Moon, BossMove::Blade],
];
/// A poça de saída precisa ficar a esta distância da de entrada.
const APART: f32 = 24.0;
/// Quantas vezes tenta achar lugar para cada círculo.
const TRIES: usize = 8;

impl Boss {
    /// Troca um golpe que precisa de sangue quando não há sangue para ele.
    pub(crate) fn possible(
        &self,
        next: BossMove,
        body: &Enemy,
        data: &GameData,
        blood: &Blood,
    ) -> BossMove {
        let akane = &data.akane;
        let near = blood.near(body.pos, akane.drink_reach).len();
        let hurt = body.hp <= data.enemy(self.kind).hp * akane.drink_below;
        match next {
            BossMove::Drink if near == 0 || !hurt || self.drinks >= akane.drinks => {
                BossMove::Lances
            }
            BossMove::Dive if near < 2 => BossMove::Thorns,
            _ => next,
        }
    }

    /// As poças que ela bebe agora, das mais próximas.
    pub fn cup(&self, body: &Enemy, akane: &AkaneDef, blood: &Blood) -> Vec<Vec2> {
        let mut pools = blood.near(body.pos, akane.drink_reach);
        pools.truncate(akane.drink_pools);
        pools
    }

    /// Se desfizeram o sangue de que o golpe dependia.
    pub(crate) fn lost_the_blood(&self, body: &Enemy, data: &GameData, blood: &Blood) -> bool {
        match self.move_ {
            BossMove::Drink => self.cup(body, &data.akane, blood).is_empty(),
            BossMove::Dive => body.submerged && !blood.has(body.mark),
            _ => false,
        }
    }

    /// Recua antes de lançar, ou anda até a poça em que vai mergulhar.
    pub(crate) fn prepare(
        &mut self,
        body: &mut Enemy,
        def: &EnemyDef,
        data: &GameData,
        to_target: Vec2,
        stage: &mut Stage,
    ) {
        let akane = &data.akane;
        if self.move_ == BossMove::Dive {
            let Some(&pool) = stage.blood.near(body.pos, f32::INFINITY).first() else {
                self.interrupt(body, data);
                return;
            };
            let way = pool - body.pos;
            if way.length() > 3.0 && self.t < ticks(akane.dive_approach_s) {
                let step = (def.speed / TICK_RATE).min(way.length());
                body.shift(def, stage.map, way.normalized() * step);
            } else {
                body.state = EnemyState::Windup {
                    left: ticks(akane.dive_sink_s),
                };
            }
            return;
        }
        if to_target.length() < akane.back_from && self.t < ticks(akane.back_s) {
            body.advance(def, stage.map, -akane.back_speed / TICK_RATE);
            return;
        }
        body.state = self.windup(data).unwrap_or(EnemyState::Windup {
            left: ticks(akane.thorns_windup_s),
        });
    }

    /// Fim do primeiro aviso do mergulho: some e passa a borbulhar em outra poça. Devolve `false`
    /// para qualquer outro golpe.
    pub(crate) fn dive_in(
        &mut self,
        body: &mut Enemy,
        data: &GameData,
        target: Option<Vec2>,
        stage: &mut Stage,
    ) -> bool {
        if self.move_ != BossMove::Dive || self.part > 0 {
            return false;
        }
        let around = target.unwrap_or(body.pos);
        let pools = stage.blood.near(around, f32::INFINITY);
        let exit = pools
            .iter()
            .find(|p| (**p - body.pos).length() > APART && roomy(stage.map, **p));
        let Some(&exit) = exit else {
            self.interrupt(body, data);
            return true;
        };
        let rise = ticks(data.akane.dive_rise_s);
        self.part = 1;
        stage.blood.bubble(exit, rise);
        body.pos = exit;
        body.mark = exit;
        body.submerged = true;
        body.state = EnemyState::Windup { left: rise };
        true
    }

    /// O que o golpe solta no mundo no momento em que sai.
    pub(crate) fn cast(
        &mut self,
        body: &mut Enemy,
        data: &GameData,
        target: Option<Vec2>,
        stage: &mut Stage,
    ) {
        if self.kind != EnemyKind::Akane {
            return;
        }
        let (def, akane, pos) = (data.enemy(self.kind), &data.akane, body.pos);
        match self.move_ {
            BossMove::Lances => {
                let power = def.damage * akane.lance_power;
                stage.shots.push(Shot::lance(body.id, pos, body.dir, power));
                // Na segunda fase, a última lança abre em leque. Na terceira, todas.
                if self.phase == 3 || (self.phase == 2 && self.part == 2) {
                    for turn in [-akane.lance_fan, akane.lance_fan] {
                        let dir = body.dir.turned(turn);
                        stage.shots.push(Shot::lance(body.id, pos, dir, power));
                    }
                }
                stage.events.push(Event::Lance { pos });
            }
            BossMove::Moon => {
                // Cada roda sai no meio das falhas da anterior.
                let gap = TAU / akane.moon_lances as f32;
                let start = body.dir.turned(gap * 0.5 * self.part as f32);
                for n in 0..akane.moon_lances {
                    let dir = start.turned(gap * n as f32);
                    let power = def.damage * akane.moon_power;
                    stage.shots.push(Shot::lance(body.id, pos, dir, power));
                }
                stage.events.push(Event::Lance { pos });
            }
            BossMove::Thorns | BossMove::Rain => {
                let count = match self.move_ {
                    BossMove::Rain => akane.rain_circles,
                    _ => akane.thorns[usize::from(self.phase) - 1],
                };
                self.sow(akane, (count, def.damage), target.unwrap_or(pos), stage);
            }
            BossMove::Dive => {
                body.submerged = false;
                stage.blood.take(body.mark);
                let radius = akane.dive_radius;
                stage.events.push(Event::Emerged { pos, radius });
            }
            BossMove::Drink => {
                let mut amount = 0;
                for pool in self.cup(body, akane, stage.blood) {
                    stage.blood.take(pool);
                    amount += body.heal(def, def.hp * akane.drink_heal);
                }
                stage.events.push(Event::Drank { pos, amount });
            }
            _ => {}
        }
    }

    /// Marca um círculo embaixo do jogador e os outros em volta, sem sair da arena.
    fn sow(&self, akane: &AkaneDef, (count, damage): (u32, f32), target: Vec2, stage: &mut Stage) {
        let mut spots = vec![target];
        for _ in 1..count {
            for _ in 0..TRIES {
                let turn = stage.rng.below(360) as f32 / 360.0 * TAU;
                let far = akane.thorn_radius * 2.0
                    + stage
                        .rng
                        .below((akane.thorn_spread - akane.thorn_radius * 2.0).max(1.0) as usize)
                        as f32;
                let spot = target + crate::math::vec2(turn.cos(), turn.sin()) * far;
                let clear = spots
                    .iter()
                    .all(|s| (*s - spot).length() > akane.thorn_radius * 1.7);
                let here = stage.map.arena_of(spot) == Some(self.kind) && roomy(stage.map, spot);
                if clear && here {
                    spots.push(spot);
                    break;
                }
            }
        }
        for spot in spots {
            stage.blood.mark(
                Burst::Blood,
                (spot, akane.thorn_radius),
                ticks(akane.thorn_delay_s),
                damage * akane.thorn_power,
            );
        }
    }
}
