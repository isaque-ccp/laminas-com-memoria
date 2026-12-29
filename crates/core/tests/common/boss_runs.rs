//! Robô atento, com arma e skills da classe, sem frascos.

use crate::common::*;
use laminas_core::boon::Boon;
use laminas_core::boss::BossMove;
use laminas_core::data::{
    ClassId::{self, *},
    EnemyKind::{self, Akane, Bragar, Murasaki},
    SwordId::{self, *},
};
use laminas_core::enemy::EnemyState::{Recover, Strike, Stunned, Windup};
use laminas_core::input::Input;
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::{Vec2, vec2};
use laminas_core::player::Action;
use laminas_core::skill::SkillId::{self, *};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const NEW: [ClassId; 4] = [Assassin, Archer, Mage, Monk];
const WEAK_REACH: f32 = 8.0;

pub fn piece(w: &mut World, sword: SwordId, origin: Option<Realm>, rarity: Rarity) {
    let mut gear = w.roll_gear(Item::Weapon(sword), rarity);
    gear.affixes.clear();
    gear.origin = origin;
    gear.level = origin.map_or_else(|| reference_level(sword), Realm::level);
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
}

pub fn weapon_for(kind: EnemyKind, class: ClassId) -> SwordId {
    if NEW.contains(&class) {
        return class.starters()[0];
    }
    match class {
        Knight => match kind {
            Bragar => LancaDoPortao,
            Akane => HasteCarmesim,
            _ => CaudaLonga,
        },
        Berserker => match kind {
            Bragar => Aticador,
            Akane => Podadeira,
            _ => Mandibula,
        },
        _ => match kind {
            Bragar => FioDaForja,
            Akane => FerraoRubro,
            _ => LinguaBifida,
        },
    }
}

pub fn boss_world(class: ClassId, kind: EnemyKind, sword: SwordId, seed: u64) -> World {
    let (place, marker, offset, level) = match kind {
        Bragar => (Place::Forge, Marker::Arena, 80.0, 10),
        Akane => (Place::Palace, Marker::Clearing, 70.0, 20),
        _ => (Place::Nest, Marker::Throne, 130.0, 30),
    };
    let mut w = World::new_game(data(), all_lands(), class, seed);
    assert!(w.choose_starter(class.starters()[0]));
    cross(&mut w, place);
    w.player.pos = w.map.first(marker).unwrap() + vec2(0.0, offset);
    w.flags.bragar = kind != Bragar;
    if kind == Murasaki {
        (w.flags.akane, w.flags.vassals) = (true, [true; 6]);
        w.enemies.retain(|e| e.kind == Murasaki);
        w.player.boons = vec![Boon::IronSkin, Boon::ThickBlood];
    }
    prepare(&mut w, level, sword);
    piece(
        &mut w,
        sword,
        place.realm().filter(|_| sword.traveler()),
        Rarity::Rare,
    );
    w.player.loadout = Default::default();
    for (slot, skill) in SkillId::of_class(class).into_iter().enumerate() {
        if !w.player.knows(skill) {
            w.player.loadout.taught.push(skill);
        }
        assert!(w.player.put_skill(slot, Some(skill)));
    }
    w
}

pub fn read_boss(w: &World, kind: EnemyKind, sword: SwordId) -> Input {
    let Some(her) = w.enemies.iter().find(|e| e.kind == kind) else {
        return NONE;
    };
    let to = her.pos - w.player.pos;
    let dist = to.length();
    let dir = to.normalized();
    let ranged = matches!(sword, FimDeTarde | VelaDeOsso);
    let hit = Input {
        mv: dir * 0.01,
        ..LIGHT
    };
    let reach = if ranged {
        120.0
    } else {
        w.data.sword(sword).reach + w.data.enemy(kind).size - 1.0
    };
    let exposed = matches!(her.state, Recover { .. } | Stunned { .. });
    if kind == Murasaki {
        let Some(boss) = &w.boss else { return NONE };
        if let Some(n) = her.weak {
            let way = her.coils[n] - w.player.pos;
            let near = if ranged {
                110.0
            } else {
                w.data.sword(sword).reach + WEAK_REACH
            };
            return if way.length() < near {
                Input {
                    mv: way.normalized() * 0.01,
                    ..LIGHT
                }
            } else {
                Input {
                    mv: way.normalized(),
                    ..NONE
                }
            };
        }
        let mut input = read_serpent(w, her, boss);
        input.skills = [false; 3];
        if !ranged
            && !her.submerged
            && her.weak.is_none()
            && !input.dodge
            && (input == NONE || input.light || exposed)
            && !w.green_at(w.player.pos)
            && leave_circles(w).is_none()
        {
            if dist < reach {
                return hit;
            }
            if !input.light {
                return Input { mv: dir, ..NONE };
            }
        }
        if ranged
            && !input.dodge
            && (input == NONE || input.light || exposed)
            && dist < reach
            && !her.submerged
            && her.weak.is_none()
            && !w.green_at(w.player.pos)
            && leave_circles(w).is_none()
        {
            return hit;
        }
        return input;
    }
    if let Some(input) = leave_circles(w) {
        return input;
    }
    let aside = vec2(dir.y, -dir.x);
    let free = matches!(w.player.action, Action::Free | Action::Attack(_));
    let dodge = Input {
        mv: if ranged && dist > 60.0 { aside } else { dir },
        dodge: true,
        ..NONE
    };
    let go = |mv: Vec2| Input { mv, ..NONE };
    if kind == Akane
        && free
        && w.shots
            .iter()
            .any(|s| (s.pos - w.player.pos).length() < 30.0)
    {
        return dodge;
    }
    if her.submerged {
        return if dist < 48.0 { go(dir * -1.0) } else { NONE };
    }
    if exposed || w.boss.as_ref().is_some_and(|b| b.move_ == BossMove::Drink) {
        return if dist < reach { hit } else { go(dir) };
    }
    match her.state {
        Windup { left } if left <= 2 && free && (kind == Bragar || dist < 60.0) => dodge,
        Windup { .. } | Strike { .. } if dist > reach.min(55.0) => go(dir),
        Windup { .. } | Strike { .. } => go(aside),
        _ if kind == Bragar && dist < 40.0 && ranged => go(dir * -1.0),
        _ => NONE,
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BossRun {
    pub wins: u32,
    pub seconds: f32,
    pub casts_per_min: f32,
}

pub fn fight_boss(
    class: ClassId,
    kind: EnemyKind,
    seeds: u32,
    skills_only: bool,
) -> BossRun {
    let sword = weapon_for(kind, class);
    let cap_min = if kind == Murasaki { 6 } else { 5 };
    let mut wins = 0;
    let mut win_steps = 0u64;
    let mut total_steps = 0u64;
    let mut casts = 0u32;
    for seed in 1..=seeds {
        let mut w = boss_world(class, kind, sword, seed.into());
        let mut slot = 0;
        let mut ended = cap_min as u64 * 3600;
        for step in 1..=cap_min * 3600 {
            let mut input = read_boss(&w, kind, sword);
            let p = &w.player;
            let distance = w
                .enemies
                .iter()
                .find(|e| e.kind == kind)
                .map_or(0.0, |e| {
                    let parts = e.coils.iter().chain([&e.pos]);
                    parts
                        .map(|&at| (at - p.pos).length())
                        .fold(f32::INFINITY, f32::min)
                });
            let close = matches!(
                p.loadout.slots[slot],
                Some(PrisaoDeGelo | MilPontos | CemPunhos)
            );
            let chosen = if close && distance > 40.0 { 0 } else { slot };
            if input.light {
                if skills_only {
                    input.light = false;
                    if p.can_cast(chosen, &w.data) {
                        input.skills[chosen] = true;
                    }
                } else if w.finishable().is_some() {
                    input.light = false;
                    input.heavy = w.steps.is_multiple_of(2);
                } else if p.can_cast(chosen, &w.data) {
                    input.skills[chosen] = true;
                } else if sword == VelaDeOsso && p.soul.candles == 3 && p.stamina >= 25.0 {
                    input.light = false;
                    input.heavy = p.action == Action::Free;
                }
            }
            let mut done = false;
            for e in w.step(&input) {
                match e {
                    Event::Skill(_) => {
                        casts += 1;
                        slot = 1 - chosen;
                    }
                    Event::BossDefeated | Event::AkaneDefeated | Event::MurasakiDefeated => {
                        wins += 1;
                        win_steps += step as u64;
                        ended = step as u64;
                        done = true;
                    }
                    Event::Died => {
                        ended = step as u64;
                        done = true;
                    }
                    _ => {}
                }
            }
            if done {
                break;
            }
        }
        total_steps += ended;
    }
    BossRun {
        wins,
        seconds: if wins > 0 {
            win_steps as f32 / wins as f32 / 60.0
        } else {
            cap_min as f32 * 60.0
        },
        casts_per_min: casts as f32 / (total_steps as f32 / 3600.0).max(0.01),
    }
}
