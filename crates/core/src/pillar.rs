//! As regras dos doze pilares da árvore de passivas. Os efeitos de dano leem os pilares do `Outfit`
//! do começo do golpe; os de defesa e recursos leem o jogador na hora.

use crate::ailment::Theme;
use crate::data::SwordId;
use crate::enemy::{Enemy, MAX_DOSES};
use crate::gear::AffixKind;
use crate::loot::Bonus;
use crate::modifier::ModId;
use crate::player::Player;
use crate::stats::{Sheet, Source};
use crate::tree::Pillar;
use crate::world::{Event, World};

/// Tudo ou Nada: +60% de dano do crítico e 20% a menos sem crítico.
const ALL_OR_NOTHING_CRUEL: f32 = 0.60;
const ALL_OR_NOTHING_PENALTY: f32 = 0.80;
/// Passo de Vento: esquiva pela metade.
const WIND_STEP_DODGE: f32 = 0.50;
/// Praga: golpe direto 25% menor.
const PLAGUE_DIRECT: f32 = 0.75;
/// Coração em Chamas: queimadura 40% mais forte e alcance para espalhar ao morrer.
const BURNING_HEART_BURN: f32 = 1.40;
pub const BURN_SPREAD_REACH: f32 = 40.0;
/// Magia de Sangue: skills 25% mais fortes.
const BLOOD_MAGIC_SKILL: f32 = 1.25;
/// Muralha: +15% de guarda, limite a 65%, passo 10% menor e esquiva 50% mais cara.
const RAMPART_GUARD: f32 = 0.15;
pub const RAMPART_GUARD_CAP: f32 = 0.65;
const RAMPART_WALK: f32 = 0.90;
const RAMPART_DODGE: f32 = 1.50;
/// Golpe Certo: 20% a mais em vida e postura.
const SURE_BLOW_POWER: f32 = 1.20;
/// Pacto Rubro: limite de vida por acerto dobrado e frasco de vida pela metade.
pub const RED_PACT_LIFE_HIT_CAP: f32 = 0.08;
const RED_PACT_FLASK: f32 = 0.50;
/// Lâmina Fantasma: 20% a menos de vida máxima.
const PHANTOM_BLADE_LIFE: f32 = 0.80;
/// Febre: pulsos 50% mais fortes e golpe direto 15% menor.
const FEVER_PULSE: f32 = 1.50;
const FEVER_DIRECT: f32 = 0.85;
/// Mente sobre Carne: 30% do dano na vida sai da mana e recuperação de mana pela metade.
const MIND_OVER_FLESH_SHARE: f32 = 0.30;
const MIND_OVER_FLESH_MANA: f32 = 0.50;
/// Dor é Força: até 40% a mais de dano pela vida que falta e cura recebida 30% menor.
const PAIN_IS_POWER_MAX: f32 = 0.40;
const PAIN_IS_POWER_HEAL: f32 = 0.70;

/// O que os pilares guardam durante a luta. Descansar e cair zeram tudo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PillarState {
    /// Lâmina Fantasma: a esquiva perfeita garante crítico no próximo golpe.
    pub phantom_crit: bool,
}

/// Os pilares que valiam no começo de um golpe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pillars(pub(crate) u16);

impl Pillars {
    pub(crate) fn has(self, pillar: Pillar) -> bool {
        self.0 & (1 << pillar as u32) != 0
    }

    /// Multiplicador no dano direto de um golpe: nunca entra em pulsos.
    pub(crate) fn direct_mult(self, crit: bool) -> f32 {
        let mut mult = 1.0;
        if self.has(Pillar::AllOrNothing) && !crit {
            mult *= ALL_OR_NOTHING_PENALTY;
        }
        if self.has(Pillar::Plague) {
            mult *= PLAGUE_DIRECT;
        }
        if self.has(Pillar::Fever) {
            mult *= FEVER_DIRECT;
        }
        if self.has(Pillar::SureBlow) {
            mult *= SURE_BLOW_POWER;
        }
        mult
    }

    /// Multiplicador no dano geral do golpe (skills de Magia de Sangue e vida que falta de Dor é Força).
    pub(crate) fn power_mult(self, skill: bool, player: &Player) -> f32 {
        let mut mult = 1.0;
        if skill && self.has(Pillar::BloodMagic) {
            mult *= BLOOD_MAGIC_SKILL;
        }
        if self.has(Pillar::PainIsPower) {
            let gone = (1.0 - player.pool() / player.max_pool().max(1.0)).clamp(0.0, 1.0);
            mult *= 1.0 + PAIN_IS_POWER_MAX * gone;
        }
        mult
    }

    /// Multiplicador no dano na postura.
    pub(crate) fn posture_mult(self) -> f32 {
        if self.has(Pillar::SureBlow) {
            SURE_BLOW_POWER
        } else {
            1.0
        }
    }

    /// Multiplicador da força de uma queimadura.
    pub(crate) fn burn_mult(self) -> f32 {
        if self.has(Pillar::BurningHeart) {
            BURNING_HEART_BURN
        } else {
            1.0
        }
    }

    /// Limite de doses de veneno que este golpe aplica.
    pub(crate) fn max_doses(self) -> u8 {
        if self.has(Pillar::Plague) {
            MAX_DOSES * 2
        } else {
            MAX_DOSES
        }
    }

    /// Coração em Chamas impede envenenar e sangrar.
    pub(crate) fn forbids_ailment(self, theme: Theme) -> bool {
        self.has(Pillar::BurningHeart) && matches!(theme, Theme::Venom | Theme::Blood)
    }

    /// Golpe Certo vence qualquer fonte de crítico.
    pub(crate) fn forbids_crit(self) -> bool {
        self.has(Pillar::SureBlow)
    }
}

/// Status somados à `Sheet` pelos pilares da árvore.
pub(crate) fn add_tree_stats(pillar: Pillar, sheet: &mut Sheet) {
    match pillar {
        Pillar::AllOrNothing => sheet.add(AffixKind::Cruel, ALL_OR_NOTHING_CRUEL),
        Pillar::Rampart => sheet.add(AffixKind::Guard, RAMPART_GUARD),
        _ => {}
    }
}

/// Limite próprio de um jogador quando um pilar muda o teto de um status.
pub(crate) fn cap_override(bonus: &Bonus, kind: AffixKind) -> Option<f32> {
    match kind {
        AffixKind::Guard if bonus.pillar(Pillar::Rampart) => Some(RAMPART_GUARD_CAP),
        AffixKind::LifeHit if bonus.pillar(Pillar::RedPact) => Some(RED_PACT_LIFE_HIT_CAP),
        _ => None,
    }
}

/// Pacto Rubro dobra o total de vida por acerto (incluindo o da arma).
pub(crate) fn scale_stat(bonus: &Bonus, kind: AffixKind, raw: f32) -> f32 {
    if kind == AffixKind::LifeHit && bonus.pillar(Pillar::RedPact) {
        raw * 2.0
    } else {
        raw
    }
}

/// Mantém a soma de `Player::sources` igual a `Player::stat_raw` quando Pacto Rubro dobra a vida por acerto.
pub(crate) fn scale_sources(player: &Player, kind: AffixKind, found: &mut Vec<(Source, f32)>) {
    if kind != AffixKind::LifeHit || !player.pillar(Pillar::RedPact) {
        return;
    }
    let sum: f32 = found.iter().map(|p| p.1).sum();
    if sum <= 0.0 {
        return;
    }
    if let Some(tree) = found.iter_mut().find(|p| p.0 == Source::Tree) {
        tree.1 += sum;
    } else {
        found.push((Source::Tree, sum));
    }
}

/// Multiplica um pulso quando Febre está valendo no alvo.
pub(crate) fn fever_scale(fever: bool, (amount, sword): (i32, SwordId)) -> (i32, SwordId) {
    if fever {
        (((amount as f32) * FEVER_PULSE).round().max(1.0) as i32, sword)
    } else {
        (amount, sword)
    }
}

impl Enemy {
    /// Se o inimigo está queimando agora (por arma, chance, espalhamento ou Brasa).
    pub(crate) fn is_burning(&self) -> bool {
        self.burning > 0 || self.suffers(ModId::Brasa)
    }

    /// Se o inimigo está envenenado agora (por doses, Peçonha ou conjunto do Veneno).
    pub(crate) fn is_poisoned(&self) -> bool {
        self.doses > 0 || self.suffers(ModId::Peconha) || (self.bleed.is_some() && self.poisoned)
    }
}

impl Player {
    /// Limite de doses de veneno que este jogador aplica.
    pub fn max_doses(&self) -> u8 {
        self.bonus.pillars().max_doses()
    }

    /// Multiplicador total de cura recebida (status de Cura e Dor é Força).
    pub fn heal_mult(&self) -> f32 {
        (1.0 + self.stat(AffixKind::Mend)) * self.pillar_heal_mult()
    }

    pub(crate) fn pillar_walk_speed(&self) -> f32 {
        if self.pillar(Pillar::Rampart) {
            RAMPART_WALK
        } else {
            1.0
        }
    }

    pub(crate) fn pillar_dodge_cost(&self) -> f32 {
        let mut mult = 1.0;
        if self.pillar(Pillar::WindStep) {
            mult *= WIND_STEP_DODGE;
        }
        if self.pillar(Pillar::Rampart) {
            mult *= RAMPART_DODGE;
        }
        mult
    }

    /// Passo de Vento desativa bloqueio, aparo e contra-ataque da defesa.
    pub(crate) fn can_guard(&self) -> bool {
        !self.pillar(Pillar::WindStep)
    }

    pub(crate) fn pillar_life_mult(&self) -> f32 {
        if self.pillar(Pillar::PhantomBlade) {
            PHANTOM_BLADE_LIFE
        } else {
            1.0
        }
    }

    pub(crate) fn pillar_heal_mult(&self) -> f32 {
        if self.pillar(Pillar::PainIsPower) {
            PAIN_IS_POWER_HEAL
        } else {
            1.0
        }
    }

    pub(crate) fn pillar_life_flask_mult(&self) -> f32 {
        if self.pillar(Pillar::RedPact) {
            RED_PACT_FLASK
        } else {
            1.0
        }
    }

    pub(crate) fn pillar_mana_gain_mult(&self) -> f32 {
        if self.pillar(Pillar::MindOverFlesh) {
            MIND_OVER_FLESH_MANA
        } else {
            1.0
        }
    }

    pub(crate) fn pillar_max_mana(&self, base: f32, bonus: f32) -> f32 {
        if self.pillar(Pillar::BloodMagic) {
            0.0
        } else {
            base + bonus
        }
    }

    /// Se há recurso para pagar uma skill de custo `cost` (mana, ou vida/escudo com Magia de Sangue).
    pub(crate) fn can_pay_skill(&self, cost: f32) -> bool {
        if cost <= 0.0 {
            return true;
        }
        if self.pillar(Pillar::BloodMagic) {
            if self.ethereal_body() {
                self.ward >= cost
            } else {
                // Recusa se a vida chegaria a zero.
                self.hp > cost
            }
        } else {
            self.mana >= cost
        }
    }

    /// Paga o custo da skill com Magia de Sangue, sem quebrar sequência nem iniciar espera do escudo
    /// quando sai da vida. Devolve `true` se Magia de Sangue assumiu o pagamento.
    pub(crate) fn pillar_pay_skill(&mut self, cost: f32, events: &mut Vec<Event>) -> bool {
        if !self.pillar(Pillar::BloodMagic) {
            return false;
        }
        if cost > 0.0 {
            if self.ethereal_body() {
                self.pay_life(cost, events);
            } else {
                self.hp = (self.hp - cost).max(0.0);
            }
        }
        true
    }

    /// Mente sobre Carne: depois do escudo e das reduções, 30% do dano que chegaria à vida sai da mana,
    /// só enquanto houver mana.
    pub(crate) fn mind_soak(&mut self, to_life: f32) -> f32 {
        if !self.pillar(Pillar::MindOverFlesh) || to_life <= 0.0 || self.mana <= 0.0 {
            return to_life;
        }
        let paid = (to_life * MIND_OVER_FLESH_SHARE).min(self.mana);
        self.mana -= paid;
        to_life - paid
    }

    /// Lâmina Fantasma arma o próximo golpe depois de uma esquiva perfeita.
    pub(crate) fn pillar_perfect_dodge(&mut self) {
        if self.pillar(Pillar::PhantomBlade) {
            self.pillars.phantom_crit = true;
        }
    }

    /// Resolve o crítico de pilares no início do golpe: Golpe Certo sempre vence.
    pub(crate) fn pillar_crit(&mut self, worn: &Bonus, crit: bool) -> bool {
        let phantom = std::mem::take(&mut self.pillars.phantom_crit);
        if worn.pillars().forbids_crit() {
            return false;
        }
        crit || (phantom && worn.pillar(Pillar::PhantomBlade))
    }

    /// Devolver Lâmina Fantasma limpa o crítico pendente.
    pub(crate) fn pillars_follow(&mut self) {
        if !self.pillar(Pillar::PhantomBlade) {
            self.pillars.phantom_crit = false;
        }
    }

    /// Se Febre multiplica os pulsos sofridos por este inimigo agora.
    pub(crate) fn fever_on(&self, enemy: &Enemy) -> bool {
        self.pillar(Pillar::Fever) && enemy.is_burning() && enemy.is_poisoned()
    }
}

impl World {
    /// Reações de pilares ao fim do passo, antes das recompensas e da remoção dos caídos.
    /// Coração em Chamas passa o fogo de quem morreu queimando a inimigos a até 40 px, sem cruzar
    /// paredes, mantendo o tempo e a força que faltavam. Cada caído espalha uma vez só.
    pub(crate) fn pillars_react(&mut self) {
        if !self.player.alive() || !self.player.pillar(Pillar::BurningHeart) {
            return;
        }
        let sources: Vec<_> = self
            .enemies
            .iter()
            .filter(|e| e.hp <= 0.0)
            .filter_map(|e| {
                let burn = e.burn_state();
                let brasa = e.marks.burn_wound();
                (burn.is_some() || brasa.is_some()).then_some((e.id, e.pos, burn, brasa))
            })
            .collect();
        for (dead_id, dead_pos, burn, brasa) in sources {
            for enemy in &mut self.enemies {
                if enemy.id == dead_id || enemy.hp <= 0.0 || enemy.airborne() {
                    continue;
                }
                if (enemy.pos - dead_pos).length() > BURN_SPREAD_REACH {
                    continue;
                }
                if !self.map.clear(dead_pos, enemy.pos) {
                    continue;
                }
                if let Some(burn) = burn {
                    enemy.catch_burn(burn);
                }
                if let Some(brasa) = &brasa {
                    enemy.marks.catch_brasa(brasa.clone());
                }
            }
        }
    }
}
