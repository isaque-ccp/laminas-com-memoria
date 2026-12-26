//! Golpes aplicados nos inimigos e recebidos pelo jogador.

use crate::combat::{DamageInput, PostureHit, Push, damage};
use crate::data::{ClassId, EnemyDef, EnemyKind, GameData, SwordDef, SwordId};
use crate::enemy::{Enemy, Touch};
use crate::field::Wave;
use crate::gear::AffixKind;
use crate::math::Vec2;
use crate::player::{Action, AttackState, FOCUS_POWER, GuardResult, Move, Player, resolve_guard};
use crate::rules::{Landing, Strike};
use crate::lands::Realm;
use crate::trick::{Shot, ShotKind};
use crate::world::{BURN_POWER, DOSE_PACE, DOSE_POWER, Echo, Event};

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
    /// O tipo do golpe e o que a regra da classe multiplicou nele.
    pub strike: Strike,
    pub boost: f32,
    /// Se o alvo estava de costas ou no aviso quando o golpe encostou.
    pub exposed: bool,
}

impl Blow {
    /// O dano em quem está com a postura inteira.
    pub fn amount(&self) -> i32 {
        damage(&self.damage)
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
            posture: PostureHit::Points(posture),
            heavy: false,
            light: false,
            skill: true,
            shot: false,
            push,
            dir,
            ..self.clone()
        }
    }
}

pub(crate) fn blow_of(attack: &AttackState, player: &Player, sword: &SwordDef, dir: Vec2) -> Blow {
    let class_mult = match player.class {
        ClassId::Knight => attack.impact_bonus,
        _ => player.class_mult(false),
    };
    let bonus = attack.outfit.as_deref().copied().unwrap_or(player.bonus);
    let sheet = player.with_weapon(bonus.sheet, Some(sword.id));
    Blow {
        sword: sword.id,
        damage: DamageInput {
            base: player.base_of(sword),
            mv: attack.power(),
            level: player.level,
            strength: player.strength,
            sword_level: player.memory(sword.id).level,
            class_mult: class_mult
                * attack.cast.boost
                * (1.0 + sheet.get(AffixKind::Edge))
                * (player.edge(sword.id) / player.birth_of(sword.id))
                * attack.swap_power
                * player.relic_power(),
            posture_broken: false,
            crit: attack.crit,
        },
        posture: match attack.posture(sword) {
            PostureHit::Points(points) => {
                let weight = 1.0 + sheet.get(AffixKind::Weight);
                PostureHit::Points(points * weight * attack.cast.boost)
            }
            PostureHit::Fraction(part) => PostureHit::Fraction(part * attack.cast.boost),
            other => other,
        },
        heavy: attack.heavy(),
        light: matches!(attack.mv, Move::Light(_)),
        skill: matches!(attack.mv, Move::Skill(_)),
        shot: false,
        mods: attack.cast.mods.clone(),
        stamp: attack.stamp,
        push: attack.push(),
        dir,
        strike: Strike::of(attack.mv),
        boost: attack.cast.boost,
        exposed: false,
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
    let dir = blow.dir;
    let mut blow = blow.clone();
    let hit = Landing {
        enemy,
        distance,
        dir,
    };
    player.rule_aim(&mut blow, hit);
    let done = strike_at(enemy, def, (touch, &blow), events);
    if done.is_some() {
        let hit = Landing {
            enemy,
            distance,
            dir,
        };
        player.rule_landed(&blow, hit);
    }
    done
}

/// O que a arma de um reino põe em quem ela acerta: fogo, da Forja, e veneno, do Pântano. `light_s`
/// é o tempo do leve dela.
pub(crate) fn brand(
    (realm, sword): (Option<Realm>, SwordId),
    enemy: &mut Enemy,
    blow: &Blow,
    light_s: f32,
) {
    let pulse = |power: f32| blow.offshoot(power, 0.0, 0.0, blow.dir).amount();
    match realm {
        Some(Realm::Forge) => enemy.ignite(pulse(BURN_POWER / light_s), sword),
        // A Presa cuida das doses dela à parte.
        Some(Realm::Venom) if !sword.exclusive() => {
            enemy.dose(1, pulse(DOSE_POWER * DOSE_PACE / light_s), sword);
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
    let amount = blow.modified_hit(enemy)?;
    enemy.hp -= amount as f32;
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
        crit: blow.damage.crit,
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
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, def.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
            blocked(player, (def.damage, taken), enemy.dir, resist, events);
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
            player.landed_hit(struck.then_some((sword.id, sword.light_s)), events);
            player.remember(sword.id, Move::Counter, true);
        }
        _ if player.unstoppable() => player.endure(def.damage, resist, events),
        _ => player.hurt(def.damage, enemy.dir, resist, events),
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
}

fn parried(player: &mut Player, events: &mut Vec<Event>) {
    events.push(Event::Parried);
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
        ShotKind::Crescent => None,
    };
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, shot.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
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
    let thorn = player.thorn(sword);
    let blow = blow_of(&thorn, player, sword, dir);
    let mut blow = blow.offshoot(RETURN_POWER, RETURN_POSTURE, 10.0, dir);
    // Devolver é um ataque, e não um estilhaço: pode ser crítico, e é um contra-ataque.
    blow.strike = Strike::Counter;
    blow.damage.crit = thorn.crit;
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
