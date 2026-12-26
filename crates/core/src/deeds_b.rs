//! As ascendências do Assassino, do Arqueiro, do Mago e do Monge (8 ascendências, 32 notáveis).
//! Toda regra de combate dessas notáveis mora aqui; os outros arquivos só chamam ganchos curtos.

use crate::ailment::Theme;
use crate::ascent::Deed;
use crate::data::{ClassId, SwordId};
use crate::enemy::{Enemy, EntityId};
use crate::math::{Vec2, ticks};
use crate::modifier::ModId;
use crate::player::{AttackState, Player};
use crate::rules::{Landing, MAX_KI, OPENING_S};
use crate::strike::{Blow, Outfit, blow_of, wound};
use crate::tree::Pillar;
use crate::world::{DOSE_PACE, DOSE_POWER, Echo, Event, World};

/// Distância a partir da qual um golpe conta como "de longe" (Ponta Dura e Fôlego de Caça).
pub const FAR_DISTANCE: f32 = 60.0;
/// Alcance de espalhamento e explosão (Contágio, Combustão e Onda).
pub const SPREAD_REACH: f32 = 40.0;
/// Distância em que alguém queimando ativa Pele de Cinza.
pub const NEAR_BURN_REACH: f32 = 80.0;

const DOUBLE_DOSE: f32 = 2.0;
const COLD_HAND: f32 = 1.25;
const END_OF_LINE_HP: f32 = 0.30;
const END_OF_LINE_POWER: f32 = 1.25;
pub(crate) const FAR_EYE_POWER: f32 = 0.45;
const STILL_TARGET_S: f32 = 1.0;
const STILL_TARGET_POWER: f32 = 1.15;
const HARD_TIP_CRIT: f32 = 0.15;
const HUNTERS_BREATH: f32 = 4.0;
const MARKED_PREY: f32 = 1.12;
const TRAIL_SPEED: f32 = 1.10;
const OLD_WOUND_MULT: f32 = 2.0;
const GATHER_MANA: f32 = 10.0;
const GATHER_LIFE: f32 = 0.03;
const COMBUSTION_SHARE: f32 = 0.60;
const LIVING_FIRE: f32 = 1.20;
const FERTILE_EMBER_MANA: f32 = 12.0;
const ASH_SKIN_REDUCTION: f32 = 0.12;
pub(crate) const ARCANE_ECHO_POWER: f32 = 1.45;
const SPRING_MULT: f32 = 1.50;
const FOURTH_WORD_EVERY: u32 = 4;
const ARCANE_VEIL_SHARE: f32 = 0.30;
const LIT_KI_POWER: f32 = 1.35;
pub(crate) const CENTER_KI_LOST: u8 = 1;
const BREATHE_LIFE: f32 = 0.05;
const CLOSED_BODY_PER_KI: f32 = 0.02;
const FULL_FIST_SPEED: f32 = 1.15;
const WAVE_SHARE: f32 = 0.40;
const BONE_AND_WILL_LIFE: f32 = 1.10;
const BONE_AND_WILL_STAMINA: f32 = 1.15;

/// O que as notáveis destas classes guardam durante a luta. Descansar, cair e trocar de
/// ascendência zeram tudo; nada vai para o save.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeedsBState {
    /// Passos seguidos sem andar nem esquivar (Alvo Parado).
    pub(crate) still: u32,
    /// Último inimigo ferido por um golpe direto (Presa Marcada).
    pub(crate) marked: Option<EntityId>,
    /// Se algum inimigo vivo sangra neste passo (Rastro).
    pub(crate) bleeding_foe: bool,
    /// Se algum inimigo vivo queima por perto neste passo (Pele de Cinza).
    pub(crate) burning_near: bool,
    /// Skills usadas desde o último descanso com Quarta Palavra.
    pub(crate) skills_cast: u32,
    /// Ondas de Punho de Ferro pendentes neste passo: (alvo, centro, dano, espada).
    pub(crate) waves: Vec<(EntityId, Vec2, i32, SwordId)>,
    /// Inimigos que morreram por pulso de fogo ou sangue neste passo.
    pub(crate) died_burning: Vec<EntityId>,
    pub(crate) died_bleeding: Vec<EntityId>,
}

pub(crate) fn is_burning(enemy: &Enemy) -> bool {
    enemy.burning > 0 || enemy.suffers(ModId::Brasa)
}

pub(crate) fn is_bleeding(enemy: &Enemy) -> bool {
    (enemy.bleeding() && !enemy.poisoned) || enemy.suffers(ModId::Sangria)
}

pub(crate) fn is_poisoned(enemy: &Enemy) -> bool {
    enemy.doses > 0 || enemy.suffers(ModId::Peconha) || (enemy.bleeding() && enemy.poisoned)
}

/// Dose Dupla: cada dose de veneno vale por duas na força.
pub(crate) fn dose_mult(blow: &Blow) -> f32 {
    if blow.deed(Deed::DoubleDose) {
        DOUBLE_DOSE
    } else {
        1.0
    }
}

/// Ferida Velha: o sangramento da chance dura o dobro.
pub(crate) fn old_wound_mult(blow: &Blow) -> f32 {
    if blow.deed(Deed::OldWound) {
        OLD_WOUND_MULT
    } else {
        1.0
    }
}

/// Lâmina Suja: crítico sempre envenena, sem enfraquecer uma dose mais forte já presente.
pub(crate) fn dirty_blade(enemy: &mut Enemy, blow: &Blow) {
    if !blow.damage.crit
        || !blow.deed(Deed::DirtyBlade)
        || blow.pillars.forbids_ailment(Theme::Venom)
        || enemy.hp <= 0.0
    {
        return;
    }
    let mv = DOSE_POWER * DOSE_PACE / blow.ail.light_s * dose_mult(blow);
    let mut pulse = blow.pulse(mv, Theme::Venom);
    // Nunca enfraquece um veneno mais forte já agindo no inimigo.
    pulse.damage = pulse.damage.max(enemy.dose_damage());
    enemy.dose(1, pulse, blow.pillars.max_doses());
}

/// Ki Aceso: a skill paga com Ki causa 35% a mais.
pub(crate) fn skill_boost(ki_paid: bool, worn: &Outfit) -> f32 {
    if ki_paid && worn.bonus.deed(Deed::LitKi) {
        LIT_KI_POWER
    } else {
        1.0
    }
}

/// Multiplicador de dano por Alvo Parado, capturado no começo do golpe.
pub(crate) fn still_power(still: bool, worn: &Outfit) -> f32 {
    if still && worn.bonus.deed(Deed::StillTarget) {
        STILL_TARGET_POWER
    } else {
        1.0
    }
}

/// Punho Cheio: multiplicador de velocidade no começo do ataque.
pub(crate) fn quicken_mult(attack: &AttackState) -> f32 {
    let has = attack
        .outfit
        .as_ref()
        .is_some_and(|w| w.bonus.deed(Deed::FullFist));
    if attack.full_ki && has {
        FULL_FIST_SPEED
    } else {
        1.0
    }
}

impl Player {
    /// Se a próxima skill sai sem custo de mana pela Quarta Palavra.
    pub fn fourth_word_ready(&self) -> bool {
        self.deed(Deed::FourthWord)
            && self.deeds_b.skills_cast % FOURTH_WORD_EVERY == FOURTH_WORD_EVERY - 1
    }

    /// Quantas skills já foram contadas no ciclo da Quarta Palavra (0 a 3).
    pub fn fourth_word_count(&self) -> u8 {
        if self.deed(Deed::FourthWord) {
            (self.deeds_b.skills_cast % FOURTH_WORD_EVERY) as u8
        } else {
            0
        }
    }

    /// O inimigo marcado pela Presa Marcada, se houver.
    pub fn marked_prey(&self) -> Option<EntityId> {
        self.deed(Deed::MarkedPrey)
            .then_some(self.deeds_b.marked)
            .flatten()
    }

    /// Se Alvo Parado já está ativo (1 segundo sem andar nem esquivar).
    pub fn still_target_ready(&self) -> bool {
        self.deed(Deed::StillTarget) && self.deeds_b.still >= ticks(STILL_TARGET_S)
    }

    pub(crate) fn deeds_b_still_now(&self) -> bool {
        self.deeds_b.still >= ticks(STILL_TARGET_S)
    }

    /// Atualiza o contador de ficar parado ao fim de cada passo.
    pub(crate) fn deeds_b_step(&mut self) {
        let moving = self.walking || matches!(self.action, crate::player::Action::Dodge { .. });
        self.deeds_b.still = if moving {
            0
        } else {
            self.deeds_b.still.saturating_add(1)
        };
    }

    /// Rastro: +10% de velocidade de andar enquanto alguém sangra.
    pub(crate) fn deeds_b_walk_mult(&self) -> f32 {
        if self.deed(Deed::Trail) && self.deeds_b.bleeding_foe {
            TRAIL_SPEED
        } else {
            1.0
        }
    }

    /// Passo Vazio: com golpe preparado, esquivar não gasta fôlego.
    pub(crate) fn deeds_b_dodge_free(&self) -> bool {
        self.deed(Deed::EmptyStep) && self.opening_left() > 0
    }

    /// Pele de Cinza e Corpo Fechado: reduções multiplicativas sobre o dano recebido.
    pub(crate) fn deeds_b_damage_taken_mult(&self) -> f32 {
        let mut mult = 1.0;
        if self.deed(Deed::AshSkin) && self.deeds_b.burning_near {
            mult *= 1.0 - ASH_SKIN_REDUCTION;
        }
        if self.deed(Deed::ClosedBody) && self.rule.ki > 0 {
            mult *= 1.0 - CLOSED_BODY_PER_KI * f32::from(self.rule.ki);
        }
        mult
    }

    /// Fonte: mana volta 50% mais rápido.
    pub(crate) fn deeds_b_mana_regen_mult(&self) -> f32 {
        if self.deed(Deed::Spring) {
            SPRING_MULT
        } else {
            1.0
        }
    }

    /// Osso e Vontade: fôlego volta 15% mais rápido.
    pub(crate) fn deeds_b_stamina_regen_mult(&self) -> f32 {
        if self.deed(Deed::BoneAndWill) {
            BONE_AND_WILL_STAMINA
        } else {
            1.0
        }
    }

    /// Osso e Vontade: 10% a mais de vida máxima.
    pub(crate) fn deeds_b_life_mult(&self) -> f32 {
        if self.deed(Deed::BoneAndWill) {
            BONE_AND_WILL_LIFE
        } else {
            1.0
        }
    }

    /// Punho Cheio: 15% a mais de velocidade de ataque com Ki cheio.
    pub(crate) fn deeds_b_attack_speed_mult(&self) -> f32 {
        if self.deed(Deed::FullFist) && self.rule.ki == MAX_KI {
            FULL_FIST_SPEED
        } else {
            1.0
        }
    }

    /// Vento que Junta: esquiva perfeita dá 1 de Ki.
    pub(crate) fn deeds_b_perfect_dodge(&mut self) {
        if self.deed(Deed::GatheringWind) && self.rule.ki < MAX_KI {
            self.rule.ki += 1;
        }
    }

    /// Quarta Palavra: conta o uso e devolve `true` se esta skill sai grátis.
    pub(crate) fn deeds_b_fourth_word_pay(&mut self) -> bool {
        if !self.deed(Deed::FourthWord) {
            return false;
        }
        let free = self.deeds_b.skills_cast % FOURTH_WORD_EVERY == FOURTH_WORD_EVERY - 1;
        self.deeds_b.skills_cast = self.deeds_b.skills_cast.wrapping_add(1);
        free
    }

    /// Véu Arcano: gastar mana devolve 30% em escudo, até o máximo, sem mexer na espera.
    pub(crate) fn deeds_b_arcane_veil(&mut self, spent: f32) {
        if spent > 0.0 && self.deed(Deed::ArcaneVeil) && self.max_ward > 0.0 {
            self.ward = (self.ward + spent * ARCANE_VEIL_SHARE).min(self.max_ward);
        }
    }

    /// Sopro: a skill paga com Ki cura 5% da vida.
    pub(crate) fn deeds_b_breathe(&mut self, events: &mut Vec<Event>) {
        if self.deed(Deed::Breathe) {
            self.heal(self.max_hp * BREATHE_LIFE, events);
        }
    }

    /// Regras de alvo no momento em que o golpe encosta (`rule_aim`).
    pub(crate) fn deeds_b_aim(&self, blow: &mut Blow, hit: Landing) {
        if blow.prepared && blow.deed(Deed::ColdHand) && is_poisoned(hit.enemy) {
            blow.damage.class_mult *= COLD_HAND;
        }
        if blow.deed(Deed::EndOfTheLine) && hit.enemy.hp < hit.def.hp * END_OF_LINE_HP {
            blow.damage.class_mult *= END_OF_LINE_POWER;
        }
        if blow.deed(Deed::MarkedPrey) && self.deeds_b.marked == Some(hit.enemy.id) {
            blow.damage.class_mult *= MARKED_PREY;
        }
        if blow.skill && blow.deed(Deed::LivingFire) && is_burning(hit.enemy) {
            blow.damage.class_mult *= LIVING_FIRE;
        }
        // Ponta Dura: +15% de chance de crítico para disparos de longe (Golpe Certo sempre vence).
        if (blow.shot || blow.ranged)
            && hit.distance >= FAR_DISTANCE
            && blow.deed(Deed::HardTip)
            && !blow.damage.crit
            && !blow.pillar(Pillar::SureBlow)
            && blow.crit_roll < blow.base_keen + HARD_TIP_CRIT
        {
            blow.damage.crit = true;
        }
    }

    /// Regras depois de um acerto direto (`rule_landed`).
    pub(crate) fn deeds_b_landed(&mut self, blow: &Blow, hit: Landing, amount: i32) {
        if blow.deed(Deed::HuntersBreath) && hit.distance >= FAR_DISTANCE {
            self.stamina = (self.stamina + HUNTERS_BREATH).min(self.max_stamina);
        }
        if self.deed(Deed::MarkedPrey) {
            self.deeds_b.marked = Some(hit.enemy.id);
        }
        if blow.heavy && blow.full_ki && blow.deed(Deed::Wave) {
            self.deeds_b
                .waves
                .push((hit.enemy.id, hit.enemy.pos, amount, blow.sword));
        }
    }

    /// Dano de um golpe leve da arma na mão (sem crítico e sem fio), para Combustão.
    fn deeds_b_light_hit(&self, data: &crate::data::GameData) -> Option<i32> {
        let sword = data.sword(self.sword()?);
        let attack = AttackState::light(sword);
        Some(blow_of(&attack, self, sword, Vec2::ZERO).amount())
    }
}

impl World {
    /// Atualiza o que o jogador percebe nos inimigos vivos (Rastro e Pele de Cinza).
    pub(crate) fn deeds_b_sense(&mut self) {
        let pos = self.player.pos;
        self.player.deeds_b.bleeding_foe = self
            .enemies
            .iter()
            .any(|e| e.hp > 0.0 && is_bleeding(e));
        self.player.deeds_b.burning_near = self
            .enemies
            .iter()
            .any(|e| e.hp > 0.0 && is_burning(e) && (e.pos - pos).length() <= NEAR_BURN_REACH);
    }

    /// Registra inimigo que caiu exatamente por um pulso de fogo ou sangramento neste passo.
    pub(crate) fn deeds_b_note_bleed_death(
        &mut self,
        id: EntityId,
        was_burning: bool,
        was_bleeding: bool,
    ) {
        if was_burning {
            self.player.deeds_b.died_burning.push(id);
        }
        if was_bleeding {
            self.player.deeds_b.died_bleeding.push(id);
        }
    }

    /// Reações do passo: Onda, Contágio, Combustão, Sem Rastro, Recolher e Brasa Fértil.
    /// Corre antes de `reward` e de `enemies.retain`: mortes causadas aqui dão xp, loot e frascos,
    /// mas não disparam outra onda/explosão em cadeia no mesmo passo.
    pub(crate) fn deeds_b_react(&mut self, events: &mut Vec<Event>) {
        let waves = std::mem::take(&mut self.player.deeds_b.waves);
        let died_burning = std::mem::take(&mut self.player.deeds_b.died_burning);
        let died_bleeding = std::mem::take(&mut self.player.deeds_b.died_bleeding);
        if !self.player.alive() {
            return;
        }

        // 1) Onda (Punho de Ferro): 40% do pesado em 40 px ao redor do alvo, nunca no alvo nem atravessando parede.
        for (target_id, center, dealt, sword) in waves {
            let splash = (dealt as f32 * WAVE_SHARE).round().max(1.0) as i32;
            events.push(Event::Blast {
                pos: center,
                radius: SPREAD_REACH,
            });
            for enemy in &mut self.enemies {
                if enemy.id == target_id
                    || enemy.hp <= 0.0
                    || enemy.airborne()
                    || (enemy.pos - center).length() > SPREAD_REACH
                    || !self.map.clear(center, enemy.pos)
                {
                    continue;
                }
                wound(enemy, (splash, sword), Echo::Relic, events);
            }
        }

        // Retrato dos inimigos já caídos antes de qualquer explosão deste passo: evita cadeia sem fim.
        let fallen: Vec<_> = self
            .enemies
            .iter()
            .filter(|e| e.hp <= 0.0)
            .map(|e| {
                let burned = is_burning(e) || died_burning.contains(&e.id);
                let bled = is_bleeding(e) || died_bleeding.contains(&e.id);
                (e.id, e.pos, e.dose_pack(), burned, bled)
            })
            .collect();

        if fallen.is_empty() {
            return;
        }

        let contagion =
            self.player.deed(Deed::Contagion) && !self.player.pillar(Pillar::BurningHeart);
        let combustion = self.player.deed(Deed::Combustion);
        let fertile = self.player.deed(Deed::FertileEmber);
        let gather = self.player.deed(Deed::Gather);
        let traceless = self.player.deed(Deed::Traceless);

        let blast_info = if combustion {
            self.player.sword().and_then(|sword| {
                let light = self.player.deeds_b_light_hit(&self.data)?;
                let dmg = (light as f32 * COMBUSTION_SHARE).round().max(1.0) as i32;
                Some((dmg, sword))
            })
        } else {
            None
        };

        if traceless && self.player.class == ClassId::Assassin {
            self.player.rule.opening = ticks(OPENING_S);
        }

        let max_doses = self.player.max_doses();
        for (dead_id, origin, doses, burned, bled) in fallen {
            // Contágio: passa as doses para inimigos vivos em 40 px sem atravessar parede.
            if contagion && let Some(pack) = doses {
                for enemy in &mut self.enemies {
                    if enemy.id == dead_id
                        || enemy.hp <= 0.0
                        || enemy.airborne()
                        || (enemy.pos - origin).length() > SPREAD_REACH
                        || !self.map.clear(origin, enemy.pos)
                    {
                        continue;
                    }
                    enemy.receive_doses(pack, max_doses);
                }
            }
            // Combustão: quem morre queimando explode por 60% de um leve em 40 px, sem atravessar parede.
            if burned && let Some((amount, sword)) = blast_info {
                events.push(Event::Blast {
                    pos: origin,
                    radius: SPREAD_REACH,
                });
                for enemy in &mut self.enemies {
                    if enemy.id == dead_id
                        || enemy.hp <= 0.0
                        || enemy.airborne()
                        || (enemy.pos - origin).length() > SPREAD_REACH
                        || !self.map.clear(origin, enemy.pos)
                    {
                        continue;
                    }
                    wound(enemy, (amount, sword), Echo::Ember, events);
                }
            }
            if burned && fertile {
                self.player.gain_mana(FERTILE_EMBER_MANA);
            }
            if bled && gather {
                self.player.gain_mana(GATHER_MANA);
                self.player.heal(self.player.max_hp * GATHER_LIFE, events);
            }
        }
    }
}
