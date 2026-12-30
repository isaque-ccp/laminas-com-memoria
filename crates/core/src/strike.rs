//! Golpes aplicados nos inimigos e recebidos pelo jogador.

use std::sync::Arc;

use crate::ailment::{Ailing, Theme, afflict};
use crate::ascent::Deed;
use crate::combat::{DamageInput, PostureHit, Push, damage};
use crate::data::{ClassId, EnemyDef, EnemyKind, GameData, SwordDef, SwordId};
use crate::enemy::{Enemy, Touch};
use crate::field::Wave;
use crate::gear::AffixKind;
use crate::loot::Bonus;
use crate::math::Vec2;
use crate::pillar::Pillars;
use crate::player::{Action, AttackState, FOCUS_POWER, GuardResult, Move, Player, resolve_guard};
use crate::rules::{Landing, Strike};
use crate::lands::Realm;
use crate::tree::Pillar;
use crate::trick::{Shot, ShotKind};
use crate::world::{BURN_POWER, DOSE_PACE, DOSE_POWER, Echo, Event};

/// O que um golpe leva do momento em que começou: o vestido, a arma na mão e os status dela. Trocar de
/// peça, ou mudá-la, não mexe no que já saiu.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Outfit {
    /// A soma já com os status da arma.
    pub bonus: Bonus,
    /// Ajuste da base pelo nível e pelo tema da peça.
    birth: f32,
    /// O mesmo ajuste já com o grau da peça.
    strength: f32,
    deed_power: f32,
    saved_class: Option<f32>,
    pub realm: Option<Realm>,
}

impl Player {
    pub(crate) fn outfit_for(&self, sword: SwordId) -> Arc<Outfit> {
        let mut bonus = self.bonus;
        bonus.sheet = self.with_weapon(bonus.sheet, Some(sword));
        Arc::new(Outfit {
            bonus,
            birth: self.birth_of(sword),
            strength: self.edge(sword),
            deed_power: self.deed_power(),
            saved_class: self.saved_class_power(),
            realm: self.realm_of(sword),
        })
    }
}

/// O crescente do duelista, devolvido.
const RETURN_POWER: f32 = 2.4;
const RETURN_POSTURE: f32 = 60.0;
/// Parte do golpe que passa pelas escamas do corpo.
const SCALES: f32 = 0.5;

/// Um golpe do jogador prestes a ser aplicado em um inimigo.
#[derive(Clone, Debug)]
pub(crate) struct Blow {
    pub sword: SwordId,
    pub damage: DamageInput,
    pub posture: PostureHit,
    pub heavy: bool,
    pub light: bool,
    pub skill: bool,
    /// Flecha ou orbe de arma: qualquer escudo erguido segura, seja o golpe leve ou pesado.
    pub shot: bool,
    pub mods: crate::modifier::Modifiers,
    /// O ataque de onde este golpe veio. Sem número, o Bastião não vale nele.
    pub stamp: Option<u32>,
    pub push: f32,
    pub dir: Vec2,
    /// O tipo do golpe.
    pub strike: Strike,
    /// Se o alvo estava de costas ou no aviso quando o golpe encostou.
    pub exposed: bool,
    /// Quanto o status de tipo multiplica o dano direto de uma skill. Os golpes que nascem deste não
    /// o levam.
    pub tinge: f32,
    /// O que ele leva para os efeitos que deixar.
    pub ail: Ailing,
    /// Os pilares que valiam no começo do golpe.
    pub(crate) pillars: Pillars,
    pub deeds_a: crate::deeds_a::DeedHit,
    /// Notáveis capturadas quando o golpe começou.
    pub(crate) deeds: u64,
    /// Se este golpe consumiu o golpe preparado do Assassino.
    pub(crate) prepared: bool,
    /// Se o Ki estava cheio quando o golpe começou.
    pub(crate) full_ki: bool,
    /// Disparo de arma ou projétil de skill (para Ponta Dura).
    pub(crate) ranged: bool,
    /// Sorteio de crítico do começo do ataque e a Precisão base.
    pub(crate) crit_roll: f32,
    pub(crate) base_keen: f32,
}

impl Blow {
    pub(crate) fn pillar(&self, pillar: Pillar) -> bool {
        self.pillars.has(pillar)
    }

    pub(crate) fn deed(&self, deed: Deed) -> bool {
        self.deeds & (1 << deed as u32) != 0
    }

    /// O dano em quem está com a postura inteira.
    pub fn amount(&self) -> i32 {
        self.dealt(self.damage)
    }

    /// O dano direto, com o tipo da skill e os pilares de golpe direto.
    pub fn dealt(&self, mut hit: DamageInput) -> i32 {
        hit.class_mult *= self.tinge * self.pillars.direct_mult(hit.crit);
        damage(&hit)
    }

    /// Mais forte enquanto dura o fio de uma esquiva perfeita.
    pub fn sharpened(&self, player: &Player) -> Blow {
        let mut blow = self.clone();
        if player.focus > 0 {
            blow.damage.mv *= FOCUS_POWER;
        }
        blow
    }

    /// Com o Bastião, se ele valer para este ataque agora.
    pub fn braced(&self, player: &Player) -> Blow {
        let mut blow = self.clone();
        blow.damage.class_mult *= player.relic.bastion_power(self.stamp);
        blow
    }

    /// O que sobra dele no corpo de uma serpente.
    fn on_scales(&self) -> Blow {
        let mut blow = self.clone();
        blow.damage.mv *= SCALES;
        blow.posture = match self.posture {
            PostureHit::Points(points) => PostureHit::Points(points * SCALES),
            PostureHit::Fraction(part) => PostureHit::Fraction(part * SCALES),
            PostureHit::Break => PostureHit::Fraction(0.4 * SCALES),
        };
        blow
    }

    /// Um golpe que nasce deste, como um estilhaço, com a força `mv` e sem crítico.
    pub fn offshoot(&self, mv: f32, posture: f32, push: f32, dir: Vec2) -> Blow {
        Blow {
            damage: DamageInput {
                mv,
                crit: false,
                ..self.damage
            },
            posture: PostureHit::Points(posture * (1.0 + self.ail.weight) * self.pillars.posture_mult()),
            tinge: 1.0,
            heavy: false,
            light: false,
            skill: true,
            shot: false,
            prepared: false,
            full_ki: false,
            ranged: false,
            crit_roll: 1.0,
            push,
            dir,
            ..self.clone()
        }
    }
}

pub(crate) fn blow_of(attack: &AttackState, player: &Player, sword: &SwordDef, dir: Vec2) -> Blow {
    let worn = attack.outfit.clone();
    let worn = worn.unwrap_or_else(|| player.outfit_for(sword.id));
    let class_mult = match player.class {
        ClassId::Knight => attack.impact_bonus,
        _ => worn.saved_class.unwrap_or_else(|| player.class_mult_with(false, &worn.bonus)),
    };
    let bonus = &worn.bonus;
    let pillars = bonus.pillars();
    let skill = match attack.mv {
        Move::Skill(id) => Some(id),
        _ => None,
    };
    let skilled = skill.map_or(0.0, |_| {
        bonus.get(AffixKind::Skill) + bonus.tag_damage_for(attack.cast.tags)
    });
    let ail = Ailing {
        power: [AffixKind::Fire, AffixKind::Venom, AffixKind::Blood].map(|k| bonus.get(k)),
        chance: [AffixKind::Burn, AffixKind::Poison, AffixKind::Bleed].map(|k| bonus.get(k)),
        linger: bonus.get(AffixKind::Linger),
        weight: bonus.giant_stat(bonus.get(AffixKind::Weight)),
        feeds: (bonus.get(AffixKind::ManaHit), bonus.get(AffixKind::LifeHit)),
        area: bonus.get(AffixKind::Area),
        light_s: sword.light_s,
        realm: worn.realm,
        venom_set: bonus.venom,
        seed: attack.cast.seed,
    };
    let theme: Option<Theme> = skill.and_then(|id| id.theme());
    let posture_mult = attack.cast.boost * pillars.posture_mult();
    Blow {
        sword: sword.id,
        damage: DamageInput {
            base: sword.base * worn.birth,
            mv: attack.power(),
            level: player.level,
            sword_level: player.memory(sword.id).level,
            class_mult: class_mult
                * attack.cast.boost
                * (1.0 + bonus.get(AffixKind::Edge))
                * (worn.strength / worn.birth)
                * attack.swap_power
                * worn.deed_power
                * worn.bonus.counter_power(attack.mv)
                * crate::deeds_b::still_power(attack.still, &worn)
                * player.relic_power()
                * (1.0 + skilled)
                * pillars.power_mult(skill.is_some(), player),
            posture_broken: false,
            crit: attack.crit && !pillars.forbids_crit(),
            cruel: bonus.get(AffixKind::Cruel),
        },
        posture: match attack.posture(sword) {
            PostureHit::Points(points) => {
                let weight = 1.0 + ail.weight;
                PostureHit::Points(points * weight * posture_mult)
            }
            PostureHit::Fraction(part) => {
                PostureHit::Fraction(part * posture_mult * worn.bonus.giant())
            }
            other => other,
        },
        heavy: attack.heavy(),
        light: matches!(attack.mv, Move::Light(_)),
        skill: skill.is_some(),
        shot: false,
        mods: attack.cast.mods.clone(),
        stamp: attack.stamp,
        push: attack.push(),
        dir,
        strike: Strike::of(attack.mv),
        exposed: false,
        tinge: 1.0 + theme.map_or(0.0, |theme| ail.power_of(theme)),
        ail,
        pillars,
        deeds_a: worn.bonus.deed_hit(attack.mv),
        deeds: worn.bonus.deeds_bits(),
        prepared: attack.cast.prepared,
        full_ki: attack.full_ki,
        ranged: false,
        crit_roll: attack.crit_roll,
        base_keen: bonus.get(AffixKind::Keen),
    }
}

/// Um golpe do jogador encosta em um inimigo, passando pela regra da classe. Devolve o dano, como
/// `strike_at`.
pub(crate) fn land(
    player: &mut Player,
    enemy: &mut Enemy,
    def: &EnemyDef,
    (touch, blow): (Touch, &Blow),
    events: &mut Vec<Event>,
) -> Option<i32> {
    let distance = (touch.at - player.pos).length();
    let mut blow = blow.clone();
    let hit = Landing {
        enemy,
        def,
        distance,
    };
    player.rule_aim(&mut blow, hit);
    blow.aim_deeds_a(enemy);
    if blow.pillars.forbids_crit() {
        blow.damage.crit = false;
    }
    let done = strike_at(enemy, def, (touch, &blow), events);
    if let Some(amount) = done {
        player.landed_deeds_a(&blow, enemy, touch.at, amount);
        let hit = Landing {
            enemy,
            def,
            distance,
        };
        player.rule_landed(&blow, hit, amount);
    }
    done
}

/// O que a arma de um reino põe em quem ela acerta: fogo, da Forja, e veneno, do Pântano.
pub(crate) fn brand(enemy: &mut Enemy, blow: &Blow) {
    if enemy.hp <= 0.0 {
        return;
    }
    let light_s = blow.ail.light_s;
    match blow.ail.realm {
        Some(Realm::Forge) => enemy.ignite(blow.pulse(BURN_POWER / light_s, Theme::Fire)),
        // A Presa cuida das doses dela à parte.
        Some(Realm::Venom)
            if !blow.sword.exclusive() && !blow.pillars.forbids_ailment(Theme::Venom) =>
        {
            let mv = DOSE_POWER * DOSE_PACE / light_s * crate::deeds_b::dose_mult(blow);
            let pulse = blow.pulse(mv, Theme::Venom);
            enemy.dose(1, pulse, blow.pillars.max_doses());
        }
        _ => {}
    }
}

/// Aplica um golpe do jogador em um inimigo. Devolve o dano, ou `None` se ele defendeu,
/// está no ar ou já caiu.
pub(crate) fn strike(
    enemy: &mut Enemy,
    def: &EnemyDef,
    blow: &Blow,
    events: &mut Vec<Event>,
) -> Option<i32> {
    if enemy.hp <= 0.0 || enemy.airborne() {
        return None;
    }
    enemy.alert();
    let held = blow.light || blow.shot || (def.shielded && !blow.skill);
    if held && enemy.guarding && !enemy.frozen() && enemy.dir.dot(blow.dir) <= 0.0 {
        events.push(Event::EnemyBlocked { pos: enemy.pos });
        // Um escudo de ferro segura até o pesado, mas não a força dele.
        if !blow.light && enemy.shake(def, blow.posture) {
            events.push(Event::PostureBroken { pos: enemy.pos });
        }
        return None;
    }
    let crit = blow.damage.crit && !blow.pillars.forbids_crit();
    let (amount, raw) = blow.modified_hit(enemy)?;
    enemy.hp -= amount as f32;
    afflict(enemy, blow, raw);
    crate::deeds_b::dirty_blade(enemy, blow);
    if !enemy.frozen() {
        enemy.push = Push::new(blow.dir, blow.push);
    }
    if !enemy.hit_by.contains(&blow.sword) {
        enemy.hit_by.push(blow.sword);
    }
    let (id, pos) = (enemy.id, enemy.pos);
    events.push(Event::Hit {
        id,
        pos,
        amount,
        heavy: blow.heavy,
        crit,
    });
    if enemy.shake(def, blow.posture) {
        events.push(Event::PostureBroken { pos });
    }
    if enemy.kind == EnemyKind::Leech && enemy.tricking() {
        // Um golpe a faz largar a poça.
        enemy.stagger(def);
    }
    if enemy.hp <= 0.0 {
        events.push(Event::EnemyDefeated {
            pos,
            kind: enemy.kind,
        });
    }
    Some(amount)
}

/// Aplica um golpe na parte do corpo em que ele pegou. Os anéis de uma serpente seguram metade.
pub(crate) fn strike_at(
    enemy: &mut Enemy,
    def: &EnemyDef,
    (touch, blow): (Touch, &Blow),
    events: &mut Vec<Event>,
) -> Option<i32> {
    let Some(ring) = touch.coil else {
        return strike(enemy, def, blow, events);
    };
    let before = events.len();
    let done = strike(enemy, def, &blow.on_scales(), events);
    for event in &mut events[before..] {
        if let Event::Hit { pos, .. } = event {
            *pos = touch.at;
        }
    }
    if done.is_some() && enemy.weak == Some(ring) {
        enemy.loosened += if blow.light { 1 } else { 2 };
    }
    done
}

/// O jogador recebe o golpe de um inimigo, com a defesa que tiver.
pub(crate) fn receive(
    player: &mut Player,
    enemy: &mut Enemy,
    def: &EnemyDef,
    resist: Option<AffixKind>,
    data: &GameData,
    events: &mut Vec<Event>,
) {
    let toward = (enemy.pos - player.pos).normalized();
    if let (Action::Thorns { .. }, Some(id)) = (&player.action, player.sword()) {
        let sword = data.sword(id);
        let mut thorn = player.thorn(sword);
        thorn.stamp = player.next_stamp();
        let blow = blow_of(&thorn, player, sword, toward);
        let blow = blow.sharpened(player).braced(player);
        let touch = Touch {
            at: enemy.pos,
            coil: None,
        };
        if land(player, enemy, def, (touch, &blow), events).is_some() {
            player.relic.take_bastion(blow.stamp);
        }
        enemy.root(def);
        events.push(Event::Rooted { pos: enemy.pos });
        player.landed_hit(None, events);
        if id == SwordId::EspinhoDaRainha {
            player.soul.grow_rose();
        }
        return;
    }
    let facing_it = player.facing.vec().dot(toward) >= 0.0;
    let sword = player
        .sword()
        .map(|id| data.sword(id))
        .filter(|_| facing_it);
    // O coice empurra para trás de Galhada, e não para onde ele olha.
    let kicked = enemy.stag_move() == Some(crate::enemy::StagMove::Kick);
    let push = if kicked { (player.pos - enemy.pos).normalized() } else { enemy.dir };
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, def.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
            player.on_block(enemy.id, data);
            blocked(player, (def.damage, taken), push, resist, events);
        }
        (GuardResult::Parried, _) => {
            parried(player, events);
            enemy.stagger(def);
            if enemy.shake(def, PostureHit::Fraction(0.5)) {
                events.push(Event::PostureBroken { pos: enemy.pos });
            }
        }
        (GuardResult::Countered, Some(sword)) => {
            player.sparked = true;
            player.defended(events);
            let attack = player.counter(sword, toward, Some(enemy.id));
            enemy.stagger(def);
            let blow = blow_of(&attack, player, sword, toward).sharpened(player);
            let touch = Touch {
                at: enemy.pos,
                coil: None,
            };
            let struck = land(player, enemy, def, (touch, &blow), events).is_some();
            // O resto do contra-ataque já não rende mana.
            if struck && let Action::Attack(attack) = &mut player.action {
                attack.landed = true;
            }
            player.landed_hit(struck.then_some(blow.feed()), events);
            player.remember(sword.id, Move::Counter, true);
        }
        _ if player.unstoppable() => player.endure(def.damage, resist, events),
        _ => player.hurt(def.damage, push, resist, events),
    }
}

/// Algo que sobe do chão: não há lâmina para aparar.
pub(crate) fn pierce(
    player: &mut Player,
    damage: f32,
    dir: Vec2,
    resist: Option<AffixKind>,
    events: &mut Vec<Event>,
) {
    if player.unstoppable() {
        player.endure(damage, resist, events);
    } else {
        player.hurt(damage, dir, resist, events);
    }
}

/// O bloqueio segurou um golpe de `incoming` de dano e deixou passar `taken`.
fn blocked(
    player: &mut Player,
    (incoming, taken): (f32, f32),
    dir: Vec2,
    resist: Option<AffixKind>,
    events: &mut Vec<Event>,
) {
    events.push(Event::Blocked);
    if player.sword() == Some(SwordId::Juramento) {
        player.soul.swear(incoming);
    }
    player.defended(events);
    player.chip(taken, dir, resist, events);
    player.returning_light();
}

fn parried(player: &mut Player, events: &mut Vec<Event>) {
    events.push(Event::Parried);
    player.on_parry();
    player.sparked = true;
    if player.sword() == Some(SwordId::EspinhoDaRainha) {
        player.soul.grow_rose();
    }
    player.defended(events);
    player.release();
}

/// O jogador recebe um corte que veio voando. Devolve `true` se o mandou de volta.
pub(crate) fn take_shot(
    player: &mut Player,
    shot: &Shot,
    data: &GameData,
    events: &mut Vec<Event>,
) -> bool {
    if matches!(player.action, Action::Thorns { .. }) {
        return true;
    }
    let toward = shot.dir * -1.0;
    let facing_it = player.facing.vec().dot(toward) >= 0.0;
    let sword = player
        .sword()
        .map(|id| data.sword(id))
        .filter(|_| facing_it);
    let resist = match shot.kind {
        ShotKind::Lance => Some(AffixKind::BloodRes),
        ShotKind::Crescent | ShotKind::Bone => None,
    };
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, shot.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
            player.on_block(shot.source, data);
            blocked(player, (shot.damage, taken), shot.dir, resist, events);
            return false;
        }
        (GuardResult::Parried, _) => parried(player, events),
        (GuardResult::Countered, Some(sword)) => {
            player.sparked = true;
            player.defended(events);
            player.counter(sword, toward, None);
        }
        _ if player.unstoppable() => {
            player.endure(shot.damage, resist, events);
            return false;
        }
        _ => {
            player.hurt(shot.damage, shot.dir, resist, events);
            return false;
        }
    }
    true
}

/// O corte que volta para quem o lançou, com a força da espada na mão.
pub(crate) fn return_shot(player: &mut Player, shot: &Shot, data: &GameData) -> Option<Wave> {
    let sword = data.sword(player.sword()?);
    let dir = shot.dir * -1.0;
    let mut thorn = player.thorn(sword);
    // Devolver não é a skill Roseira: o Dano de skill não entra.
    thorn.mv = Move::Counter;
    let blow = blow_of(&thorn, player, sword, dir);
    let mut blow = blow.offshoot(RETURN_POWER, RETURN_POSTURE, 10.0, dir);
    // Devolver é um ataque, e não um estilhaço: pode ser crítico, e é um contra-ataque.
    blow.strike = Strike::Counter;
    blow.damage.crit = thorn.crit && !blow.pillars.forbids_crit();
    Some(Wave::returned(shot.pos, blow))
}

/// Tira vida sem empurrar nem interromper: sangue e fio.
pub(crate) fn wound(
    enemy: &mut Enemy,
    (amount, sword): (i32, SwordId),
    echo: Echo,
    events: &mut Vec<Event>,
) {
    if enemy.hp <= 0.0 {
        return;
    }
    enemy.alert();
    enemy.hp -= amount as f32;
    if !enemy.hit_by.contains(&sword) {
        enemy.hit_by.push(sword);
    }
    events.push(Event::Echo {
        id: enemy.id,
        pos: enemy.pos,
        amount,
        echo,
    });
    if enemy.hp <= 0.0 {
        events.push(Event::EnemyDefeated {
            pos: enemy.pos,
            kind: enemy.kind,
        });
    }
}
