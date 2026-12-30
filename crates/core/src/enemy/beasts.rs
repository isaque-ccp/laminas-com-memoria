//! Os golpes do Javali de Musgo, do Arqueiro de Ossos e de Galhada: a investida que bate nas
//! árvores, o salto para trás e o coice.

use super::{Enemy, EnemyState, LOSES_SIGHT};
use crate::data::{EnemyDef, EnemyKind, TrickDef};
use crate::map::Map;
use crate::math::{Vec2, ticks, vec2};

/// Quanto quem bate em uma árvore fica tonto.
pub const CRASH_S: f32 = 2.0;
/// Há quanto tempo o jogador precisa estar nas costas de Galhada para levar o coice.
const BEHIND_S: f32 = 0.40;
/// O que conta como costas: o cosseno do ângulo com a frente, para preparar e para acertar.
const BEHIND: f32 = -0.5;
pub const KICKED: f32 = -0.3;
/// Quantos pixels a investida pode sair da faixa antes de contar como batida.
const STRAY: f32 = 3.0;
/// A que distância a Lanterna chega entre um fogo e outro, e quantos passos espera para o próximo.
pub(super) const HOVER: f32 = 28.0;
pub(super) const HOVER_WAIT: u32 = 90;

/// O golpe que Galhada está preparando ou dando.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagMove {
    Charge,
    Kick,
    /// As raízes: o chão só é marcado quando o golpe sai.
    Roots,
}

/// O que estes golpes precisam lembrar entre um passo e outro.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moves {
    /// A investida acabou em um obstáculo sólido ou na beira da água.
    pub crashed: bool,
    halted: bool,
    kicking: bool,
    /// Quanto a investida já saiu da faixa avisada, para um lado ou para o outro.
    strayed: f32,
    /// Passos seguidos com o jogador nas costas.
    behind: u32,
    /// Passos que faltam do salto para trás, o passo dele e a espera até o próximo.
    hop: u32,
    hop_step: Vec2,
    hop_wait: u32,
}

impl Moves {
    /// Um golpe novo apaga o que sobrou do anterior.
    pub(super) fn start(&mut self) {
        (self.crashed, self.halted, self.kicking, self.hop) = (false, false, false, 0);
        self.strayed = 0.0;
    }
}

fn half(def: &EnemyDef) -> Vec2 {
    vec2(def.size - 1.0, def.size - 2.0)
}

impl Enemy {
    /// Se o ataque em andamento é uma investida.
    pub(super) fn charges(&self) -> bool {
        self.kind == EnemyKind::Boar
            || self.kind == EnemyKind::Stag && !self.special && !self.charging.kicking
    }

    /// A direção travada da investida, do aviso até o fim da corrida.
    pub fn charge_dir(&self) -> Option<Vec2> {
        (self.charges() && self.attacking()).then_some(self.dir)
    }

    /// Se está tonto por ter batido.
    pub fn crashed(&self) -> bool {
        self.stunned() && self.charging.crashed
    }

    /// Se está no ar de um salto para trás.
    pub fn hopping(&self) -> bool {
        self.charging.hop > 0 && self.state == EnemyState::Chase
    }

    /// O golpe de Galhada, do aviso até o fim.
    pub fn stag_move(&self) -> Option<StagMove> {
        (self.kind == EnemyKind::Stag && self.attacking()).then_some(
            match (self.charging.kicking, self.special) {
                (true, _) => StagMove::Kick,
                (_, true) => StagMove::Roots,
                _ => StagMove::Charge,
            },
        )
    }

    /// Para onde o arqueiro mira durante o aviso, e se a linha já travou.
    pub fn aim(&self, def: &EnemyDef) -> Option<(Vec2, bool)> {
        match self.state {
            EnemyState::Windup { left } if def.lock_s > 0.0 => {
                Some((self.dir, left <= ticks(def.lock_s)))
            }
            _ => None,
        }
    }

    /// Se a mira já não acompanha mais o jogador.
    pub(super) fn aim_locked(&self, def: &EnemyDef, left: u32) -> bool {
        self.charges()
            || self.charging.kicking
            || def.lock_s > 0.0 && left <= ticks(def.lock_s)
    }

    /// Um passo da investida. Parar em árvore, muro ou lápide deixa tonto; na água, só para.
    pub(super) fn charge(&mut self, def: &EnemyDef, map: &Map) {
        let step = def.lunge / ticks(def.lunge_s) as f32;
        let before = self.pos;
        self.advance(def, map, step);
        let moved = self.pos - before;
        self.charging.strayed += moved.dot(vec2(-self.dir.y, self.dir.x));
        // Raspar de lado desvia no máximo alguns pixels: a corrida nunca sai da faixa do aviso.
        if moved.dot(self.dir) < step * 0.75 || self.charging.strayed.abs() > STRAY {
            if map.walled(before + self.dir * (step + 2.0), half(def)) {
                self.charging.crashed = true;
            } else {
                self.charging.halted = true;
            }
        }
    }

    /// Como fica quem teve a corrida interrompida neste passo.
    pub(super) fn end_of_run(&mut self, def: &EnemyDef) -> Option<EnemyState> {
        if !self.charges() {
            return None;
        }
        if self.charging.crashed {
            return Some(EnemyState::Stunned {
                left: ticks(CRASH_S),
            });
        }
        std::mem::take(&mut self.charging.halted).then_some(EnemyState::Recover {
            left: ticks(def.rest_s),
        })
    }

    /// Conta quem está nas costas e, quando demora, prepara o coice.
    pub(super) fn mind_back(&mut self, def: &EnemyDef, target: Option<Vec2>) {
        self.charging.hop_wait = self.charging.hop_wait.saturating_sub(1);
        if self.state != EnemyState::Chase {
            self.charging.hop = 0;
        }
        let Some(kick) = def.kick else { return };
        let open = matches!(self.state, EnemyState::Chase | EnemyState::Recover { .. });
        let behind = target.is_some_and(|t| {
            let to = t - self.pos;
            to.length() <= kick.range + def.size && to.normalized().dot(self.dir) < BEHIND
        });
        self.charging.behind = if open && behind { self.charging.behind + 1 } else { 0 };
        if self.charging.behind >= ticks(BEHIND_S) {
            self.charging.behind = 0;
            self.charging.start();
            self.charging.kicking = true;
            self.special = false;
            self.strikes_left = 1;
            self.state = EnemyState::Windup {
                left: ticks(kick.windup_s),
            };
        }
    }

    /// O coice em andamento.
    pub(super) fn kick(&self, def: &EnemyDef) -> Option<TrickDef> {
        def.kick.filter(|_| self.charging.kicking)
    }

    /// Se o coice alcança quem está atrás. Uma árvore ou um muro no meio protege.
    pub(super) fn kicks(&self, kick: TrickDef, target: Option<Vec2>, margin: f32, map: &Map) -> bool {
        target.is_some_and(|t| {
            let to = t - self.pos;
            to.length() - margin < kick.reach
                && to.normalized().dot(self.dir) < KICKED
                && map.open_line(self.pos, t)
        })
    }

    /// O salto para trás de quem atira. Devolve se este passo foi dele.
    pub(super) fn hops(&mut self, def: &EnemyDef, target: Option<Vec2>, map: &Map) -> bool {
        let Some(hop) = def.hop else { return false };
        if self.charging.hop > 0 {
            self.charging.hop -= 1;
            self.shift(def, map, self.charging.hop_step);
            return true;
        }
        let Some(target) = target else { return false };
        if self.charging.hop_wait > 0 || (target - self.pos).length() >= hop.near {
            return false;
        }
        // Para trás e, se não der, de lado. Nunca para dentro de parede ou água, nem para tão longe
        // de casa que desistiria de voltar.
        let back = (self.pos - target).normalized();
        let way = [0.0, 0.6, -0.6, 1.2, -1.2].into_iter().find_map(|turn| {
            let way = back.turned(turn) * hop.far;
            let near_home = (self.pos + way - self.home).length() <= def.sight * LOSES_SIGHT;
            let free = (1..=8).all(|n| !map.blocked(self.pos + way * (n as f32 / 8.0), half(def)));
            (near_home && free).then_some(way)
        });
        let Some(way) = way else { return false };
        let steps = ticks(hop.hop_s);
        self.charging.hop = steps;
        self.charging.hop_step = way * (1.0 / steps as f32);
        self.charging.hop_wait = ticks(hop.every_s);
        true
    }
}
