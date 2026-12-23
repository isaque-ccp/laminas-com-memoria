//! Golpes aplicados nos inimigos e recebidos pelo jogador.

use crate::combat::{DamageInput, PostureHit, Push, damage};
use crate::data::{ClassId, EnemyDef, GameData, SwordDef, SwordId};
use crate::enemy::Enemy;
use crate::field::Wave;
use crate::math::Vec2;
use crate::player::{Action, AttackState, FOCUS_POWER, GuardResult, Move, Player, resolve_guard};
use crate::trick::Shot;
use crate::world::{Echo, Event};

/// O crescente do duelista, devolvido.
const RETURN_POWER: f32 = 2.4;
const RETURN_POSTURE: f32 = 60.0;

/// Um golpe do jogador prestes a ser aplicado em um inimigo.
#[derive(Clone, Debug)]
pub(crate) struct Blow {
    pub sword: SwordId,
    pub damage: DamageInput,
    pub posture: PostureHit,
    pub heavy: bool,
    pub light: bool,
    pub technique: bool,
    pub push: f32,
    pub dir: Vec2,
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
            technique: true,
            push,
            dir,
            ..*self
        }
    }
}

pub(crate) fn blow_of(attack: &AttackState, player: &Player, sword: &SwordDef, dir: Vec2) -> Blow {
    let class_mult = match player.class {
        ClassId::Knight => attack.impact_bonus,
        ClassId::Ronin | ClassId::Berserker => player.class_mult(false),
    };
    Blow {
        sword: sword.id,
        damage: DamageInput {
            base: sword.base,
            mv: attack.power(),
            level: player.level,
            strength: player.strength,
            sword_level: player.memory(sword.id).level,
            class_mult,
            posture_broken: false,
            crit: attack.crit,
        },
        posture: attack.posture(sword),
        heavy: attack.heavy(),
        light: matches!(attack.mv, Move::Light(_)),
        technique: matches!(attack.mv, Move::Technique(_)),
        push: attack.push(),
        dir,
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
    if blow.light && enemy.guarding && enemy.dir.dot(blow.dir) <= 0.0 {
        events.push(Event::EnemyBlocked { pos: enemy.pos });
        return None;
    }
    let amount = damage(&DamageInput {
        posture_broken: enemy.stunned(),
        ..blow.damage
    });
    enemy.hp -= amount as f32;
    enemy.push = Push::new(blow.dir, blow.push);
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
    if enemy.hp <= 0.0 {
        events.push(Event::EnemyDefeated {
            pos,
            kind: enemy.kind,
        });
    }
    Some(amount)
}

/// O jogador recebe o golpe de um inimigo, com a defesa que tiver.
pub(crate) fn receive(
    player: &mut Player,
    enemy: &mut Enemy,
    def: &EnemyDef,
    data: &GameData,
    events: &mut Vec<Event>,
) {
    let toward = (enemy.pos - player.pos).normalized();
    if let (Action::Thorns { .. }, Some(id)) = (&player.action, player.sword()) {
        let sword = data.sword(id);
        let thorn = AttackState::thorn(sword);
        let blow = blow_of(&thorn, player, sword, toward).sharpened(player);
        strike(enemy, def, &blow, events);
        enemy.root(def);
        events.push(Event::Rooted { pos: enemy.pos });
        player.landed_hit(true);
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
            blocked(player, (def.damage, taken), enemy.dir, events);
        }
        (GuardResult::Parried, _) => {
            parried(player, events);
            enemy.stagger(def);
            if enemy.shake(def, PostureHit::Fraction(0.5)) {
                events.push(Event::PostureBroken { pos: enemy.pos });
            }
        }
        (GuardResult::Countered, Some(sword)) => {
            player.defended();
            let attack = player.counter(sword, toward, Some(enemy.id));
            enemy.stagger(def);
            let blow = blow_of(&attack, player, sword, toward).sharpened(player);
            strike(enemy, def, &blow, events);
            player.landed_hit(false);
            player.remember(sword.id, Move::Counter, true);
        }
        _ if player.unstoppable() => player.endure(def.damage, events),
        _ => player.hurt(def.damage, enemy.dir, events),
    }
}

/// O bloqueio segurou um golpe de `incoming` de dano e deixou passar `taken`.
fn blocked(player: &mut Player, (incoming, taken): (f32, f32), dir: Vec2, events: &mut Vec<Event>) {
    events.push(Event::Blocked);
    if player.sword() == Some(SwordId::Juramento) {
        player.soul.swear(incoming);
    }
    player.defended();
    player.chip(taken, dir, events);
}

fn parried(player: &mut Player, events: &mut Vec<Event>) {
    events.push(Event::Parried);
    if player.sword() == Some(SwordId::EspinhoDaRainha) {
        player.soul.grow_rose();
    }
    player.defended();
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
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, shot.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
            blocked(player, (shot.damage, taken), shot.dir, events);
            return false;
        }
        (GuardResult::Parried, _) => parried(player, events),
        (GuardResult::Countered, Some(sword)) => {
            player.defended();
            player.counter(sword, toward, None);
        }
        _ if player.unstoppable() => {
            player.endure(shot.damage, events);
            return false;
        }
        _ => {
            player.hurt(shot.damage, shot.dir, events);
            return false;
        }
    }
    true
}

/// O corte que volta para quem o lançou, com a força da espada na mão.
pub(crate) fn return_shot(player: &Player, shot: &Shot, data: &GameData) -> Option<Wave> {
    let sword = data.sword(player.sword()?);
    let dir = shot.dir * -1.0;
    let blow = blow_of(&AttackState::thorn(sword), player, sword, dir);
    let blow = blow.offshoot(RETURN_POWER, RETURN_POSTURE, 10.0, dir);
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
