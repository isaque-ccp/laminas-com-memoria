//! A regra de cada classe. Cada momento da luta tem a sua função, para uma ascendência poder trocar
//! uma delas sem refazer a classe. Nenhuma regra cita uma arma.
//!
//! - Assassino (Abertura): `rule_dodge` abre a janela, `rule_landed` prepara o golpe e `rule_start`
//!   o gasta.
//! - Arqueiro (Olho de Falcão): `rule_aim`, pela distância até o alvo.
//! - Mago (Ressonância): `rule_start`, pela última skill usada.
//! - Monge (Ki): `rule_landed` junta, `rule_ready` e `rule_pay` gastam e `rule_hurt` tira.
//!
//! `rule_step` conta o tempo das janelas de todos.

use crate::ascent::Deed;
use crate::data::{ClassId, EnemyDef};
use crate::deeds_b::{ARCANE_ECHO_POWER, CENTER_KI_LOST, FAR_EYE_POWER};
use crate::enemy::{Enemy, EnemyState};
use crate::math::{Vec2, ticks};
use crate::player::{DODGE_S, Move, Player};
use crate::skill::SkillId;
use crate::strike::Blow;

/// Quanto o golpe preparado espera, a janela depois de uma esquiva e quanto ele vale.
pub const OPENING_S: f32 = 3.0;
const DODGE_WINDOW_S: f32 = 0.6;
const OPENING_POWER: f32 = 1.35;
/// Entre estas distâncias o Olho de Falcão vai de nada ao máximo.
const HAWK_FROM: f32 = 40.0;
const HAWK_TO: f32 = 120.0;
const HAWK_POWER: f32 = 0.3;
/// Quanto a última skill ainda conta e quanto uma diferente ganha.
pub const RESONANCE_S: f32 = 20.0;
const RESONANCE_POWER: f32 = 1.3;
/// O Ki que paga uma skill.
pub const MAX_KI: u8 = 5;
/// O Ki que um golpe levado tira.
const KI_LOST: u8 = 2;
/// Ataques que o Ki lembra. Um disparo ainda no ar não conta de novo.
const KI_MEMORY: usize = 8;

/// De que tipo é um golpe, para o Ki contar a variedade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strike {
    Light,
    Heavy,
    /// Pesado no meio de um combo.
    Combo,
    /// Contra-ataque.
    Counter,
    Skill,
}

impl Strike {
    pub fn of(mv: Move) -> Self {
        match mv {
            // O golpe de troca conta como um leve.
            Move::Light(_) | Move::Transition => Strike::Light,
            Move::Heavy | Move::Finisher => Strike::Heavy,
            Move::Branch(_) => Strike::Combo,
            Move::Counter => Strike::Counter,
            Move::Skill(_) => Strike::Skill,
        }
    }
}

/// O que as regras guardam durante a luta. Descansar e cair zeram tudo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    /// Assassino: passos que o golpe preparado ainda espera.
    pub opening: u32,
    /// Assassino: passos que restam depois de uma esquiva para um acerto preparar o golpe.
    pub after_dodge: u32,
    /// Mago: a última skill usada e os passos em que ela ainda conta.
    pub last_skill: Option<(SkillId, u32)>,
    /// Monge: o Ki e o tipo do último acerto.
    pub ki: u8,
    pub last_strike: Option<Strike>,
    /// Os ataques que já contaram para o Ki.
    pub(crate) counted: Vec<u32>,
}

/// Um golpe encostando em um alvo. A distância é do jogador até o ponto tocado, e `dir`, para onde o
/// golpe vai.
#[derive(Clone, Copy)]
pub(crate) struct Landing<'a> {
    pub enemy: &'a Enemy,
    pub def: &'a EnemyDef,
    pub distance: f32,
    /// Para onde o golpe vai, para as regras que olham a direção.
    #[allow(dead_code)]
    pub dir: Vec2,
}

impl Player {
    /// Passos que o golpe preparado do Assassino ainda espera. Zero é nenhum.
    pub fn opening_left(&self) -> u32 {
        self.rule.opening
    }

    /// Passos em que a última skill do Mago ainda conta.
    pub fn resonance_left(&self) -> u32 {
        self.rule.last_skill.map_or(0, |(_, left)| left)
    }

    /// Se esta skill, usada agora, ressoa.
    pub fn resonates(&self, skill: SkillId) -> bool {
        self.rule.last_skill.is_some_and(|(last, _)| last != skill)
    }

    /// O Ki do Monge, até `MAX_KI`.
    pub fn ki(&self) -> u8 {
        self.rule.ki
    }

    /// Quanto o Olho de Falcão multiplica o dano a esta distância.
    pub fn hawk_eye(&self, distance: f32) -> f32 {
        hawk_eye_with(self.class, distance, self.deed(Deed::FarEye))
    }

    /// A cada passo.
    pub(crate) fn rule_step(&mut self) {
        let rule = &mut self.rule;
        rule.opening = rule.opening.saturating_sub(1);
        rule.after_dodge = rule.after_dodge.saturating_sub(1);
        rule.last_skill = rule
            .last_skill
            .and_then(|(skill, left)| Some((skill, left.checked_sub(1)?)));
    }

    /// Uma esquiva começou.
    pub(crate) fn rule_dodge(&mut self) {
        if self.class == ClassId::Assassin {
            // A janela conta do fim da esquiva, que não deixa golpear.
            self.rule.after_dodge = ticks(DODGE_S) + ticks(DODGE_WINDOW_S);
        }
    }

    /// Um golpe ou uma skill começa. Devolve quanto multiplica o dano, a postura e os efeitos dele,
    /// e se consumiu um golpe preparado do Assassino.
    pub(crate) fn rule_start(&mut self, _strike: Strike, skill: Option<SkillId>) -> (f32, bool) {
        match self.class {
            ClassId::Assassin if std::mem::take(&mut self.rule.opening) > 0 => {
                (OPENING_POWER, true)
            }
            ClassId::Mage => {
                let Some(skill) = skill else { return (1.0, false) };
                let resonates = self.resonates(skill);
                self.rule.last_skill = Some((skill, ticks(RESONANCE_S)));
                let power = if self.deed(Deed::ArcaneEcho) {
                    ARCANE_ECHO_POWER
                } else {
                    RESONANCE_POWER
                };
                (if resonates { power } else { 1.0 }, false)
            }
            _ => (1.0, false),
        }
    }

    /// Antes de o golpe tirar vida: pode mudar a força dele por causa do alvo.
    pub(crate) fn rule_aim(&self, blow: &mut Blow, hit: Landing) {
        blow.damage.class_mult *= hawk_eye_with(self.class, hit.distance, blow.deed(Deed::FarEye));
        // Olhado antes do golpe, que pode tirar o inimigo do aviso.
        blow.exposed = hit.enemy.dir.dot(self.pos - hit.enemy.pos) < 0.0
            || matches!(hit.enemy.state, EnemyState::Windup { .. });
        self.deeds_b_aim(blow, hit);
    }

    /// O golpe acertou.
    pub(crate) fn rule_landed(&mut self, blow: &Blow, hit: Landing, amount: i32) {
        match self.class {
            // Só o golpe preparado sai multiplicado no Assassino, e ele não prepara outro.
            ClassId::Assassin if !blow.prepared => {
                if blow.exposed || self.rule.after_dodge > 0 {
                    self.rule.opening = ticks(OPENING_S);
                }
            }
            ClassId::Monk => self.gather_ki(blow),
            _ => {}
        }
        self.deeds_b_landed(blow, hit, amount);
    }

    fn gather_ki(&mut self, blow: &Blow) {
        let rule = &mut self.rule;
        if let Some(stamp) = blow.stamp {
            if rule.counted.contains(&stamp) {
                return;
            }
            if rule.counted.len() == KI_MEMORY {
                rule.counted.remove(0);
            }
            rule.counted.push(stamp);
        }
        if rule.last_strike.replace(blow.strike) == Some(blow.strike) || rule.ki == MAX_KI {
            return;
        }
        rule.ki += 1;
    }

    /// Se uma skill pode sair sem mana nenhuma. Quando pode, `rule_pay` tem de pagá-la.
    pub fn rule_ready(&self) -> bool {
        self.class == ClassId::Monk && self.rule.ki == MAX_KI
    }

    /// Uma skill vai sair. Devolve `true` se a regra pagou por ela.
    pub(crate) fn rule_pay(&mut self) -> bool {
        let paid = self.rule_ready();
        if paid {
            self.rule.ki = 0;
        }
        paid
    }

    /// O jogador levou um golpe.
    pub(crate) fn rule_hurt(&mut self) {
        let lost = if self.deed(Deed::Center) { CENTER_KI_LOST } else { KI_LOST };
        self.rule.ki = self.rule.ki.saturating_sub(lost);
    }
}

fn hawk_eye_with(class: ClassId, distance: f32, far_eye: bool) -> f32 {
    if class != ClassId::Archer {
        return 1.0;
    }
    let far = ((distance - HAWK_FROM) / (HAWK_TO - HAWK_FROM)).clamp(0.0, 1.0);
    1.0 + (if far_eye { FAR_EYE_POWER } else { HAWK_POWER }) * far
}
