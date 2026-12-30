//! O sangue no chão do Jardim: as poças que os caídos deixam e os espinhos de Akane.

use crate::combat::Shape;
use crate::data::BlazeDef;
use crate::enemy::EntityId;
use crate::gear::AffixKind;
use crate::map::Map;
use crate::math::{Vec2, ticks, vec2};
use crate::player::PLAYER_RADIUS;
use crate::strike::pierce;
use crate::venom::SPLASH;
use crate::world::{Event, World};

pub const POOL_S: f32 = 12.0;
pub const POOL_RADIUS: f32 = 10.0;
/// Poças mais perto que isso viram uma só.
const SAME_POOL: f32 = 8.0;
/// Passos em que os espinhos ficam de pé depois de subir.
pub const THORN_UP: u32 = 16;

/// Uma poça. Um golpe de espada a desfaz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pool {
    pub pos: Vec2,
    pub left: u32,
    /// Alguém vai sair dela.
    pub bubbling: bool,
}

/// O que sobe de um círculo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Burst {
    /// Espinhos de sangue, que deixam uma poça.
    Blood,
    /// O fogo da forja.
    Fire,
    /// O veneno dos frascos e de Murasaki, que deixa uma poça verde.
    Venom,
    /// As raízes de Galhada, que ferem sem elemento.
    Root,
}

impl Burst {
    /// A resistência que reduz o dano deste círculo.
    pub(crate) fn resist(self) -> Option<AffixKind> {
        match self {
            Burst::Blood => Some(AffixKind::BloodRes),
            Burst::Fire => Some(AffixKind::FireRes),
            Burst::Venom => Some(AffixKind::VenomRes),
            Burst::Root => None,
        }
    }
}

/// Um círculo de espinhos ou de fogo: primeiro a marca no chão, depois a subida.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thorn {
    pub kind: Burst,
    pub pos: Vec2,
    pub radius: f32,
    /// Passos até subir e, daí em diante, passos de pé.
    pub wait: u32,
    /// Quanto o aviso dura ao todo.
    pub warned: u32,
    pub up: u32,
    damage: f32,
}

/// O fogo que a Lanterna Assombrada deixa no chão: primeiro o aviso, depois a área que queima.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blaze {
    pub pos: Vec2,
    pub radius: f32,
    /// Passos até acender e quanto o aviso dura ao todo.
    pub wait: u32,
    pub warned: u32,
    /// Passos que ainda queima, depois de aceso.
    pub left: u32,
    /// Quem deixou, para o limite de cada Lanterna.
    pub source: EntityId,
    every: u32,
    damage: f32,
}

impl Blaze {
    pub(crate) fn new(source: EntityId, pos: Vec2, def: BlazeDef, damage: f32) -> Self {
        Blaze {
            pos,
            radius: def.radius,
            wait: ticks(def.warn_s),
            warned: ticks(def.warn_s),
            left: ticks(def.burn_s),
            source,
            every: ticks(def.every_s),
            damage: damage * def.power,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Blood {
    pub pools: Vec<Pool>,
    pub thorns: Vec<Thorn>,
    pub blazes: Vec<Blaze>,
    /// Há quantos passos o jogador está parado em um fogo aceso.
    scorching: u32,
}

impl Blood {
    pub(crate) fn clear(&mut self) {
        self.pools.clear();
        self.thorns.clear();
        self.blazes.clear();
        self.scorching = 0;
    }

    /// Quantos fogos de quem este número identifica ainda estão no chão.
    pub(crate) fn blazes_of(&self, source: EntityId) -> usize {
        self.blazes.iter().filter(|b| b.source == source).count()
    }

    pub fn spill(&mut self, pos: Vec2) {
        let left = ticks(POOL_S);
        let near = |p: &&mut Pool| (p.pos - pos).length() < SAME_POOL;
        if let Some(pool) = self.pools.iter_mut().find(near) {
            pool.left = left;
        } else {
            self.pools.push(Pool {
                pos,
                left,
                bubbling: false,
            });
        }
    }

    /// As poças a até `within` de um ponto, da mais próxima à mais distante.
    pub fn near(&self, from: Vec2, within: f32) -> Vec<Vec2> {
        let far = |p: &Vec2| (*p - from).length();
        let mut found: Vec<Vec2> = self.pools.iter().map(|p| p.pos).collect();
        found.retain(|p| far(p) <= within);
        found.sort_by(|a, b| far(a).total_cmp(&far(b)));
        found
    }

    pub fn has(&self, pos: Vec2) -> bool {
        self.pools.iter().any(|p| p.pos == pos)
    }

    /// Bebe a poça deste lugar. Devolve se ela ainda estava lá.
    pub(crate) fn take(&mut self, pos: Vec2) -> bool {
        let before = self.pools.len();
        self.pools.retain(|p| p.pos != pos);
        self.pools.len() < before
    }

    /// Faz a poça borbulhar, e a mantém até alguém sair dela em `steps` passos.
    pub(crate) fn bubble(&mut self, pos: Vec2, steps: u32) {
        if let Some(pool) = self.pools.iter_mut().find(|p| p.pos == pos) {
            pool.bubbling = true;
            pool.left = pool.left.max(steps + 2);
        }
    }

    pub(crate) fn mark(&mut self, kind: Burst, (pos, radius): (Vec2, f32), wait: u32, damage: f32) {
        self.thorns.push(Thorn {
            kind,
            pos,
            radius,
            wait,
            warned: wait,
            up: 0,
            damage,
        });
    }

    /// Desfaz as poças que `reached` alcança.
    fn wash(&mut self, reached: impl Fn(Vec2) -> bool, events: &mut Vec<Event>) {
        self.pools.retain(|pool| {
            let gone = reached(pool.pos);
            if gone {
                events.push(Event::PoolBroken { pos: pool.pos });
            }
            !gone
        });
    }
}

/// Se um corpo cabe neste ponto, longe das paredes.
pub(crate) fn roomy(map: &Map, at: Vec2) -> bool {
    [(-9.0, -9.0), (9.0, -9.0), (-9.0, 9.0), (9.0, 9.0)]
        .iter()
        .all(|&(x, y)| !map.solid_at(at + vec2(x, y)))
}

impl World {
    /// Um golpe de espada desfaz as poças que alcança.
    pub(crate) fn wash_pools(
        &mut self,
        from: Vec2,
        shape: Shape,
        dir: Vec2,
        events: &mut Vec<Event>,
    ) {
        self.blood
            .wash(|at| shape.reaches(from, dir, at, POOL_RADIUS), events);
    }

    /// O que voa também desfaz poças por onde passa.
    pub(crate) fn wash_under_waves(&mut self, events: &mut Vec<Event>) {
        let waves = &self.waves;
        let over = |at: Vec2| waves.iter().any(|w| w.washes(at, POOL_RADIUS));
        self.blood.wash(over, events);
    }

    /// Passa o tempo dos fogos no chão. Só fere quem fica dentro de um já aceso, em intervalos, e
    /// uma parede entre os dois protege.
    fn blazes_burn(&mut self, events: &mut Vec<Event>) {
        for blaze in &mut self.blood.blazes {
            match blaze.wait {
                0 => blaze.left -= 1,
                _ => blaze.wait -= 1,
            }
        }
        self.blood.blazes.retain(|b| b.left > 0);
        let at = self.player.pos;
        let under = self.blood.blazes.iter().find(|b| {
            b.wait == 0
                && (b.pos - at).length() < b.radius + PLAYER_RADIUS * 0.5
                && self.map.open_line(b.pos, at)
        });
        let Some(&blaze) = under.filter(|_| !self.player.invulnerable()) else {
            self.blood.scorching = 0;
            return;
        };
        self.blood.scorching += 1;
        if self.blood.scorching >= blaze.every {
            self.blood.scorching = 0;
            self.player.scorch(blaze.damage, AffixKind::FireRes, events);
        }
    }

    /// Passa o tempo das poças e faz os espinhos subirem.
    pub(crate) fn blood_flows(&mut self, events: &mut Vec<Event>) {
        if !self.blood.pools.is_empty() && !self.map.bloody() {
            self.blood.pools.clear();
        }
        for pool in &mut self.blood.pools {
            pool.left -= 1;
        }
        self.blood.pools.retain(|p| p.left > 0);
        self.blazes_burn(events);

        let margin = self.margin();
        let (mut escaped, mut spilled) = (false, Vec::new());
        let mut green = Vec::new();
        for thorn in &mut self.blood.thorns {
            if thorn.wait > 1 {
                thorn.wait -= 1;
                continue;
            }
            if thorn.wait == 1 {
                thorn.wait = 0;
                if thorn.kind == Burst::Blood {
                    spilled.push(thorn.pos);
                }
                if thorn.kind == Burst::Venom {
                    green.push((thorn.pos, thorn.radius));
                }
                events.push(Event::ThornsRose { pos: thorn.pos });
                let gap = self.player.pos - thorn.pos;
                if gap.length() < thorn.radius + PLAYER_RADIUS + margin {
                    if self.player.fresh_dodge() {
                        escaped = true;
                    } else if !self.player.invulnerable() {
                        pierce(
                            &mut self.player,
                            thorn.damage,
                            gap.normalized(),
                            thorn.kind.resist(),
                            events,
                        );
                        if thorn.kind == Burst::Venom {
                            self.player.take_venom(SPLASH, events);
                        }
                    }
                }
            }
            thorn.up += 1;
        }
        self.blood.thorns.retain(|t| t.up < THORN_UP);
        for (pos, radius) in green {
            self.venom.spill(pos, radius);
        }
        for pos in spilled {
            if self.map.bloody() {
                self.blood.spill(pos);
            }
        }
        if escaped {
            self.dodged(events);
        }
    }
}
