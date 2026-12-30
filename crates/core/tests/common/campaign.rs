//! Percurso pelos mapas reais, da vila até Murasaki.

#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::VecDeque;

use crate::common::plans::{Build, Plan};
use crate::common::*;
use laminas_core::workshop::Item;
use laminas_core::boss::{Boss, BossMove};
use laminas_core::data::{ClassId, EnemyKind, SwordId, SwordKind};
use laminas_core::enemy::{Enemy, EnemyState, EntityId};
use laminas_core::flask::FlaskKind;
use laminas_core::gear::GearId;
use laminas_core::ground::Focus;
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::{Drop, Prize};
use laminas_core::map::{Map, Marker, TILE, tile_of};
use laminas_core::math::{Vec2, vec2};
use laminas_core::loadout::LESSON_COST;
use laminas_core::modifier::{ModId, ModKind};
use laminas_core::player::Action;
use laminas_core::progress::MAX_LEVEL;
use laminas_core::tree::{ATTACK_FIRST, LIFE_FIRST};
use laminas_core::save::{from_text, to_text};
use laminas_core::skill::SkillId;
use laminas_core::trick::Shot;
use laminas_core::world::{Event, World};

/// Direção do próximo bloco no caminho mais curto até `to`, ou `None` se já chegou.
fn route(map: &Map, from: Vec2, to: Vec2) -> Option<Vec2> {
    let (start, goal) = (tile_of(from), tile_of(to));
    let index = |(x, y): (i32, i32)| y as usize * map.w + x as usize;
    // Procura do destino para o jogador, para saber o primeiro passo.
    let mut next = vec![None; map.w * map.h];
    let mut queue = VecDeque::from([goal]);
    next[index(goal)] = Some(goal);
    while let Some(at) = queue.pop_front() {
        if at == start {
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let near = (at.0 + dx, at.1 + dy);
            if !map.solid(near.0, near.1) && next[index(near)].is_none() {
                next[index(near)] = Some(at);
                queue.push_back(near);
            }
        }
    }
    let step = next[index(start)]?;
    let center = vec2(step.0 as f32 + 0.5, step.1 as f32 + 0.5) * TILE;
    (step != start).then(|| center - from)
}

// Para atravessar uma área, prefere o chão da trilha. Guarda as setas até a
// porta enquanto o destino não muda, mesmo se uma luta o tirar do caminho.
fn trail(w: &World, to: Vec2) -> Input {
    use laminas_core::map::Tile::*;
    type Key = (Place, u64, (i32, i32));
    thread_local! {
        static WAY: RefCell<Option<(Key, Vec<Vec2>)>> = const { RefCell::new(None) };
    }
    let map = &w.map;
    let goal = tile_of(to);
    let key = (w.place, map.seed(), goal);
    let index = |(x, y): (i32, i32)| y as usize * map.w + x as usize;
    WAY.with_borrow_mut(|cache| {
        if cache.as_ref().is_none_or(|(old, _)| *old != key) {
            let mut next = vec![Vec2::ZERO; map.w * map.h];
            let mut cost = vec![u32::MAX; next.len()];
            cost[index(goal)] = 0;
            let mut queue = BinaryHeap::from([Reverse((0, goal))]);
            while let Some(Reverse((dist, (x, y)))) = queue.pop() {
                if cost[index((x, y))] != dist { continue }
                let step = match map.tile(x, y) {
                    Floor if w.place == Place::Foundry => 12,
                    Path | Floor | Bridge | Torii => 1,
                    _ => 12,
                };
                for p in [(x-1,y), (x+1,y), (x,y-1), (x,y+1)] {
                    if !map.solid(p.0, p.1) && dist + step < cost[index(p)] {
                        cost[index(p)] = dist + step;
                        next[index(p)] = vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE;
                        queue.push(Reverse((dist + step, p)));
                    }
                }
            }
            *cache = Some((key, next));
        }
        let next = cache.as_ref().unwrap().1[index(tile_of(w.player.pos))];
        Input { mv: (next - w.player.pos).normalized(), ..NONE }
    })
}

fn walk(w: &World, to: Vec2) -> Input {
    type Key = (Place, u64, u64, (i32, i32), (i32, i32));
    thread_local! {
        static LAST: Cell<Option<(Key, Option<Vec2>)>> = const { Cell::new(None) };
    }
    // O caminho só muda quando alguém troca de bloco ou uma grade se mexe.
    let from = w.player.pos;
    let key = (w.place, w.map.seed(), w.steps / 20, tile_of(from), tile_of(to));
    let kept = LAST.get().filter(|(k, _)| *k == key).map(|(_, next)| next);
    let next = kept.unwrap_or_else(|| route(&w.map, from, to).map(|way| from + way));
    LAST.set(Some((key, next)));
    Input {
        mv: next.map_or(Vec2::ZERO, |next| next - from).normalized(),
        ..NONE
    }
}

/// Quem mais incomoda agora: o inimigo à vista mais próximo, menos o que o robô desistiu de alcançar.
fn threat(w: &World, shunned: Option<EntityId>) -> Option<&Enemy> {
    let from = w.player.pos;
    w.enemies
        .iter()
        .filter(|e| !matches!(e.state, EnemyState::Idle | EnemyState::Return { .. }))
        .filter(|e| Some(e.id) != shunned)
        // Quem atira mantém distância. Os outros vêm até o alcance do leve.
        .filter(|e| e.horde.is_none() || e.kind == EnemyKind::Acolyte
            || e.attacking() || (e.pos - from).length() < 28.0)
        .filter(|e| (e.pos - from).length() < 90.0 && w.map.clear(from, e.pos))
        .min_by(|a, b| (a.pos - from).length().total_cmp(&(b.pos - from).length()))
}

/// Vai até a peça que interessa e a pega: arma nova ou mais forte e peça melhor que a vestida.
/// Devolve também qual, para o robô poder desistir dela como desiste de um inimigo.
fn plunder(w: &World, given_up: &[u32]) -> Option<(u32, Input)> {
    let wanted = |drop: &&Drop| match &drop.prize {
        Prize::Orb | Prize::Craft(_) => false,
        Prize::Gear(gear) => match gear.item {
            Item::Weapon(id) => !w.player.owned.contains(&id)
                || gear.strength() > w.player.edge(id),
            _ => gear
                .item
                .slot()
                .is_some_and(|s| w.player.worn(s).is_none_or(|g| gear.rarity > g.rarity)),
        },
    };
    let from = w.player.pos;
    // Não volta sem querer por um portal ao tentar pegar uma peça sobre ele.
    let pieces = w.drops.iter().filter(wanted).filter(|d| {
        !w.map.markers().iter().any(|(m, p)| matches!(m, Marker::Exit(_)) && (*p - d.pos).length() < 2.0 * TILE)
    });
    let pieces = pieces.filter(|d| !given_up.contains(&d.id));
    let near = pieces
        .filter(|d| w.map.reachable(from, d.pos))
        .min_by(|a, b| (a.pos - from).length().total_cmp(&(b.pos - from).length()))?;
    let close = (near.pos - from).length() < 20.0;
    let input = match w.focus() {
        // Com duas peças juntas, um toque leva a da frente e o próximo, a outra.
        Some(Focus::Drop(_)) if close => INTERACT,
        // No mesmo bloco, o caminho já acabou: chega mais perto em linha reta.
        _ if tile_of(from) == tile_of(near.pos) => Input {
            mv: (near.pos - from).normalized(),
            ..NONE
        },
        _ => walk(w, near.pos),
    };
    Some((near.id, input))
}

/// Quem está distraído ignora um terço dos avisos.
fn looks_away(w: &World, distracted: bool) -> bool {
    distracted && (w.steps / 90).is_multiple_of(3)
}

/// Monta a build pedida à medida que o jogo deixa: as skills quando as aprende e os
/// modificadores na ordem dela.
fn follow(w: &mut World, plan: &Plan) {
    let open = w.player.open_slots();
    for (slot, skill) in plan.skills.into_iter().enumerate().take(open) {
        if w.player.loadout.slots[slot] == Some(skill) {
            continue;
        }
        let lesson = skill.class().is_some_and(|c| c != plan.class) && w.flags.bragar;
        if lesson && !w.player.knows(skill) {
            // A Forja abre de qualquer lugar, e as sobras pagam a aula.
            if w.player.workshop.fragments < LESSON_COST {
                w.player.recycle();
            }
            w.learn(skill);
        }
        if w.player.knows(skill) {
            assert!(w.player.put_skill(slot, Some(skill)));
        } else if skill.class().is_none() {
            // A arma mais forte pode não ensinar a técnica que falta ao plano.
            let teaches = |id| SkillId::taught_by(id) == skill;
            if !w.player.sword().is_some_and(teaches)
                && let Some(id) = w.player.owned.iter().copied().find(|&id| teaches(id))
            {
                assert!(w.player.equip(0, id));
            }
        }
    }
    while w.owed_mods() > 0 {
        let mut wanted = plan.mods.into_iter().map(|(id, _)| id);
        let owned = &w.player.loadout.mods;
        let id = wanted.find(|id| !owned.contains(id)).unwrap();
        assert!(w.choose_mod(id));
    }
    for (id, slot) in plan.mods {
        let fits = w.player.loadout.fits;
        let on = fits.iter().any(|f| [f.form, f.effect].contains(&Some(id)));
        if on || !w.player.loadout.mods.contains(&id) || slot >= w.player.open_slots() {
            continue;
        }
        let taken = match id.kind() {
            ModKind::Form => fits[slot].form,
            ModKind::Effect => fits[slot].effect,
        };
        let two = slot == 0 && w.flags.bragar;
        if taken.is_none() && (two || fits[slot] == Default::default()) {
            w.fit(slot, id);
        }
    }
}

fn train(w: &mut World, plan: Option<&Plan>) {
    if let Some(plan) = plan {
        return follow(w, plan);
    }
    let p = &mut w.player;
    if p.open_slots() >= 2 && p.loadout.slots[1].is_none() {
        assert!(p.put_skill(1, Some(SkillId::of_class(p.class)[1])));
    }
    if p.open_slots() == 3
        && p.loadout.slots[2].is_none()
        && let Some(id) = p.owned.iter().copied().find(|&id| p.mastered(id))
    {
        assert!(p.put_skill(2, Some(SkillId::taught_by(id))));
    }
    while w.owed_mods() > 0 {
        use ModId::*;
        let slots = w.player.loadout.slots;
        let (id, slot) = [
            (Peconha, 1),
            (Pavio, 0),
            (Sangria, 2),
            (Leque, 1),
            (Retorno, 1),
            (Brasa, 0),
        ]
        .into_iter()
        .filter(|(id, _)| !w.player.loadout.mods.contains(id))
        .find_map(|(id, preferred)| {
            let accepts = |&slot: &usize| slots[slot].is_some_and(|s| id.fits(s));
            [preferred, 0, 1, 2]
                .into_iter()
                .find(accepts)
                .map(|slot| (id, slot))
        })
        .expect("falta uma skill compatível com os modificadores restantes");
        assert!(w.choose_mod(id));
        assert!(w.fit(slot, id));
    }
}

fn cast(w: &World, foe: &Enemy) -> [bool; 3] {
    let mut buttons = [false; 3];
    let slots = w.player.loadout.slots;
    let group = w
        .enemies
        .iter()
        .any(|e| e.id != foe.id && (e.pos - w.player.pos).length() < 34.0);
    let slot = if group {
        0
    } else if foe.elite() && slots[2].is_some() {
        2
    } else {
        usize::from(slots[1].is_some())
    };
    buttons[slot] = w.player.can_cast(slot, &w.data);
    buttons
}

/// Sai da frente dos avisos e bate nas aberturas.
fn fight(w: &World, foe: &Enemy, distracted: bool) -> Input {
    let to = foe.pos - w.player.pos;
    let aside = vec2(to.y, -to.x).normalized();
    let ready = matches!(w.player.action, Action::Free | Action::Attack(_));
    let boss = foe.kind.boss();
    let hit = Input {
        mv: to.normalized() * 0.01,
        light: true,
        skills: cast(w, foe),
        ..NONE
    };
    let open = matches!(
        foe.state,
        EnemyState::Recover { .. } | EnemyState::Stunned { .. }
    );
    let drinks = |b: &Boss| b.kind == foe.kind && b.move_ == BossMove::Drink;
    let drinking = w.boss.as_ref().is_some_and(drinks);
    let missed = foe.attacking() && looks_away(w, distracted);
    if !looks_away(w, distracted) && ready && !w.player.recently_hurt() {
        let near = |s: &Shot| (s.pos - w.player.pos).length() < 30.0;
        if w.shots.iter().any(near) {
            return Input {
                mv: aside,
                dodge: true,
                ..NONE
            };
        }
    }
    match foe.state {
        _ if foe.submerged && to.length() < 48.0 => Input {
            mv: to.normalized() * -1.0,
            ..NONE
        },
        _ if foe.submerged => NONE,
        // Enquanto ela bebe está aberta, e bater nela é o que quebra a postura.
        _ if drinking && to.length() < 28.0 => hit,
        _ if drinking => walk(w, foe.pos),
        _ if missed && to.length() < 28.0 => hit,
        _ if missed => walk(w, foe.pos),
        EnemyState::Windup { left: 1..=3 } if foe.kind == EnemyKind::Duelist && ready => {
            Input { mv: to.normalized() * 0.01, ..GUARD }
        }
        EnemyState::Windup { left } if left <= 2 && ready => Input {
            mv: aside,
            dodge: true,
            ..NONE
        },
        EnemyState::Windup { .. } | EnemyState::Strike { .. } => Input { mv: aside, ..NONE },
        _ if (open || !(foe.guarding || boss)) && to.length() < 28.0 => hit,
        _ if boss && !open && to.length() < 60.0 => Input {
            mv: to.normalized() * -1.0,
            ..NONE
        },
        // Rodeia quem está de guarda, mas insiste no caminho se ele não vier.
        _ if foe.guarding && !open && to.length() < 34.0 && (w.steps / 60).is_multiple_of(2) => {
            Input { mv: aside, ..NONE }
        }
        _ if boss && !open => NONE,
        _ => walk(w, foe.pos),
    }
}

#[derive(Debug, Default)]
pub struct Journey {
    /// Níveis ao entrar na Fortaleza e ao cruzar a porta da arena de Bragar.
    pub arrival: [u32; 2],
    pub cast: [bool; 3],
    pub minutes: f32,
    pub deaths: u32,
    pub level: u32,
    pub swords: usize,
    /// Minuto em que cada acontecimento chegou.
    pub log: Vec<String>,
}

/// Põe na mão a arma que mais machuca por segundo, como faria quem lê o inventário. Fica com as
/// curtas, que é como o robô sabe lutar. As do viajante ficam na mochila: ele ainda não as joga.
fn arm(w: &mut World) {
    let force = |id: SwordId| {
        let sword = w.data.sword(id);
        sword.base / sword.light_s * w.player.edge(id)
    };
    let short = |id: &SwordId| w.data.sword(*id).kind != SwordKind::Greatsword && !id.traveler();
    let mine = w.player.owned.iter().copied().filter(short);
    let best = mine.max_by(|a, b| force(*a).total_cmp(&force(*b)));
    if let Some(id) = best {
        w.player.equip(0, id);
    }
}

/// O próximo lugar a visitar, na ordem em que um jogador curioso iria. `lost` é quantas vezes já
/// perdeu para o chefe de agora.
fn goal(w: &World, lost: u32) -> Option<(Place, Marker)> {
    use Place::*;
    let ready = |level: u32| w.player.level >= (level + lost / 2).min(MAX_LEVEL);
    let vassal = |place: Place, pair: [usize; 2], boss: Option<Marker>| {
        let left = pair.into_iter().find(|n| !w.flags.vassals[*n]);
        let next = left.map(|n| Marker::Spawn(EnemyKind::VASSALS[n]));
        next.or(boss).map(|marker| (place, marker))
    };
    // Quem ainda não tem nível treina no mundo feito para ele.
    let train = |places: [Place; 2], fire: u8| {
        let away = !places.contains(&w.place);
        away.then_some((places[0], Marker::Campfire(fire)))
    };
    if w.player.owned.is_empty() {
        Some((Village, Marker::Smith))
    } else if !w.flags.bragar {
        if ready(3) && !w.flags.chests[0] {
            Some((Thicket, Marker::Chest(0)))
        } else if ready(4) && !w.flags.chests[1] {
            Some((Howling, Marker::Chest(1)))
        } else if w.player.level >= 5 && !w.flags.midway {
            Some((Heart, Marker::Champion(EnemyKind::Skeleton)))
        } else if ready(6) && !w.flags.stone {
            Some((Outskirts, Marker::Stone))
        } else if ready(7) && !w.flags.duelist {
            Some((Graveyard, Marker::Spawn(EnemyKind::Duelist)))
        } else if ready(10) {
            vassal(Forge, [0, 1], Some(Marker::Arena))
        } else {
            let area = Place::AREAS[w.player.level.min(9) as usize - 1];
            train([area, area], area.fires().unwrap()[0])
        }
    } else if !w.flags.akane {
        if ready(20) {
            vassal(Palace, [2, 3], Some(Marker::Clearing))
        } else {
            train([Crimson, Palace], 3)
        }
    } else if ready(30) {
        vassal(Nest, [4, 5], Some(Marker::Throne))
    } else {
        train([Swamp, Nest], 6)
    }
}

/// O destino neste mapa: o próprio lugar ou a porta que leva para mais perto dele.
fn toward(w: &World, place: Place, marker: Marker) -> Option<Vec2> {
    if place == w.place {
        // Presa num canto, a chefe ataca de longe e não vem: quem luta vai até ela.
        if w.arena_locked
            && let Some(boss) = w.boss.as_ref().filter(|b| b.kind != EnemyKind::Murasaki)
            && let Some(foe) = w.enemies.iter().find(|e| e.kind == boss.kind)
        {
            return Some(foe.pos);
        }
        if let Marker::Champion(kind) = marker {
            return w.enemies.iter().find(|e| e.kind == kind && e.den.is_some()).map(|e| e.pos);
        }
        // O vassalo pode ter saído do ponto antes de o jogador chegar.
        if let Marker::Spawn(kind) = marker
            && let Some(foe) = w.enemies.iter().find(|e| e.kind == kind && e.den.is_none() && e.horde.is_none())
        {
            return Some(foe.pos);
        }
        return w.map.first(marker);
    }
    let next = next_stop(w.place, place);
    let doors = w.map.find(Marker::Exit(next));
    doors.get(doors.len() / 2).copied()
}

fn wear_if_better(w: &mut World, id: GearId) {
    let gear = w.player.gear_by(id).unwrap();
    if let Some(slot) = gear.item.slot()
        && w.player.worn(slot).is_none_or(|old| (gear.rarity, gear.level) > (old.rarity, old.level))
    {
        assert!(w.wear(id));
    }
}

/// Aprende primeiro com a arma que ensina a técnica. Depois usa a melhor peça da família pedida.
fn pursue(w: &mut World, build: Build) {
    let p = &w.player;
    let wanted = w.data.sword(build.sword).kind;
    let missing = build.skills.iter().find(|&&s| s.class().is_none() && !p.knows(s));
    let rank = |id| {
        let sword = w.data.sword(id);
        let teaches = missing == Some(&SkillId::taught_by(id));
        let best = p.gear().iter().filter(|g| g.sword() == Some(id))
            .map(|g| g.pace(&w.data, 0.0)).fold(0.0, f32::max);
        (teaches, sword.kind == wanted, best)
    };
    let best = p.owned.iter().copied().max_by(|&a, &b| rank(a).partial_cmp(&rank(b)).unwrap());
    if let Some(sword) = best {
        let pieces = p.gear().iter().filter(|g| g.sword() == Some(sword));
        let top = pieces.max_by(|a, b| a.strength().total_cmp(&b.strength())).unwrap();
        if p.sword() != best || p.gear_of(sword) != Some(top) {
            assert!(w.player.equip_gear(0, top.id));
        }
    }
}

fn assemble(w: &mut World, build: Build) {
    for (slot, &skill) in build.skills.iter().enumerate().take(w.player.open_slots()) {
        if w.player.loadout.slots[slot] == Some(skill) {
            continue;
        }
        if !w.player.knows(skill) && skill.class().is_some() && w.flags.bragar {
            if w.player.workshop.fragments < LESSON_COST {
                w.player.recycle();
            }
            w.learn(skill);
        }
        if w.player.knows(skill) {
            assert!(w.player.put_skill(slot, Some(skill)));
        }
    }
    while w.owed_mods() > 0 {
        let mut order = build.mods.iter().copied().chain(ModId::ALL);
        let id = order.find(|m| !w.player.loadout.mods.contains(m)).unwrap();
        assert!(w.choose_mod(id));
    }
    if w.player.loadout.slots[0] == Some(build.skills[0]) {
        for id in ModId::ALL {
            if !build.mods.contains(&id) {
                w.unfit(id);
            }
        }
        for &id in build.mods.iter().take(if w.flags.bragar { 2 } else { 1 }) {
            if w.player.loadout.mods.contains(&id) {
                assert!(w.fit(0, id));
            }
        }
    }
}

pub fn play(
    class: ClassId,
    starter: SwordId,
    seed: u64,
    distracted: bool,
    plan: Option<&Plan>,
    build: Option<Build>,
    spend: bool,
) -> Journey {
    run(class, starter, seed, distracted, plan, build, if spend { Trip::Full } else { Trip::NoTree })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trip { Full, NoTree, Trail, Detours }

pub fn pace(class: ClassId, seed: u64, trip: Trip) -> Journey {
    run(class, class.starters()[0], seed, false, None, None, trip)
}

fn first_goal(w: &World, trip: Trip) -> (Place, Marker) {
    use Place::*;
    if w.player.owned.is_empty() { return (Village, Marker::Smith) }
    for place in Place::AREAS {
        if place == Heart && !w.flags.midway {
            return (Heart, Marker::Champion(EnemyKind::Skeleton));
        }
        if trip == Trip::Detours && place.optional() && !w.flags.lairs[place.area_level().unwrap() as usize - 1] {
            if w.place == place && let Some(foe) = w.enemies.iter().find(|e| e.den.is_some()) {
                return (place, Marker::Champion(foe.kind));
            }
            return (place, Marker::Den(0));
        }
    }
    let guard = (0..2).find(|&i| !w.flags.vassals[i]);
    (Forge, guard.map_or(Marker::Arena, |i| Marker::Spawn(EnemyKind::VASSALS[i])))
}

fn run(
    class: ClassId,
    starter: SwordId,
    seed: u64,
    distracted: bool,
    plan: Option<&Plan>,
    build: Option<Build>,
    trip: Trip,
) -> Journey {
    let spend = trip != Trip::NoTree;
    let measuring = matches!(trip, Trip::Trail | Trip::Detours);
    let mut w = World::new_game(data(), all_lands(), class, seed);
    let first = plan.map_or((SkillId::of_class(class)[0], ModId::Brasa), |p| {
        (p.skills[0], p.mods[0].0)
    });
    let first = build.map_or(first, |b| {
        let skill = b.skills[0];
        if skill.class() == Some(class) {
            (skill, b.mods.first().copied().unwrap_or(ModId::Brasa))
        } else {
            (SkillId::of_class(class)[0], ModId::Brasa)
        }
    });
    assert!(w.start_build(first.0, first.1));
    let mut used = [false; 3];
    let mut next = 0;
    let mut journey = Journey::default();
    // Quando só restam presas longe, atravessar o reino leva mais de meio minuto.
    let patience = if build.is_some() { 75 } else { 30 };
    let mut camp = None;
    let (mut resting, mut lost) = (false, 0);
    // Um inimigo do outro lado de um lago pode segurar o robô no mesmo lugar. Depois de dez segundos
    // sem sair dele, esquece esse inimigo por vinte.
    let (mut stood, mut since) = (Vec2::ZERO, 0);
    let (mut shunned, mut shuns_until) = (None, 0);
    // O mesmo com uma peça atrás de uma quina, em que o corpo para.
    let (mut chased, mut given_up) = (None, Vec::new());
    // E um do outro lado de uma parede o faz andar de um lado a outro sem nunca acertar.
    let mut hit_at = 0;
    // Conta só o tempo dentro da provação, sem incluir a viagem até o baú.
    let mut wave_idle = 0;
    // Quem está caçando, para não ir e voltar entre dois à mesma distância.
    let mut prey: Option<EntityId> = None;
    let mut closest: (EntityId, f32) = (0, 0.0);
    for step in 0..130u32 * 60 * 60 {
        if measuring && step >= 45 * 3600 {
            panic!("{class:?} {seed} {trip:?} parado em {:?} {:?}, rumo a {:?}", w.place, w.player.pos, first_goal(&w, trip));
        }
        // No meio do caminho, sai e volta pelo jogo salvo.
        if !measuring && step == 8 * 60 * 60 {
            camp = None;
            w = from_text(&to_text(&w), data(), all_lands()).unwrap();
        }
        if let Some(build) = build {
            assemble(&mut w, build);
        } else {
            train(&mut w, plan);
        }
        while spend && w.player.points > 0 {
            w.grow_towards(if w.player.points.is_multiple_of(2) {
                &LIFE_FIRST
            } else {
                &ATTACK_FIRST
            });
        }
        if (w.player.pos - stood).length() > 72.0 || w.arena_locked {
            (stood, since) = (w.player.pos, step);
        }
        let stuck = step - since > 600;
        if w.trial.is_none() {
            wave_idle = 0;
        } else {
            wave_idle += 1;
        }
        // Quem ainda se aproxima da presa tem ao menos dez segundos: sem isso o robô desistia ao
        // chegar, e ia e voltava entre duas presas distantes para sempre.
        if let Some(foe) = w.enemies.iter().find(|e| Some(e.id) == prey) {
            let gap = (foe.pos - w.player.pos).length();
            if closest.0 != foe.id {
                closest = (foe.id, gap);
            } else if gap + 16.0 < closest.1 {
                closest.1 = gap;
                hit_at = hit_at.max((step + 600).saturating_sub(patience * 60));
            }
        }
        if step - since > 600 || step - hit_at > patience * 60 {
            shunned = threat(&w, None).map(|e| e.id).or(prey);
            given_up.extend(chased.take());
            (since, hit_at, shuns_until, prey) = (step, step, step + 1200, None);
        }
        // Em uma provação não dá para esquecer ninguém: a onda só acaba com todos no chão.
        // Nem o vassalo ou campeão que o caminho pede: o robô ficaria parado ao lado.
        let sought = w.enemies.iter().any(|e| {
            let marker = if e.den.is_some() { Marker::Champion(e.kind) } else { Marker::Spawn(e.kind) };
            Some(e.id) == shunned && e.horde.is_none() && goal(&w, lost) == Some((w.place, marker))
        });
        if step >= shuns_until || w.trial.is_some() || sought {
            shunned = None;
        }
        let weak = w.player.hp < w.player.max_hp * 0.4;
        resting = (resting || weak) && w.player.hp < w.player.max_hp;
        if !resting { camp = None; }
        let serpent = w.boss.as_ref().filter(|b| b.kind == EnemyKind::Murasaki);
        let serpent = serpent.filter(|_| !looks_away(&w, distracted) && w.player.alive());
        let serpent = serpent.and_then(|boss| {
            let mut foes = w.enemies.iter();
            let her = foes.find(|e| e.kind == EnemyKind::Murasaki)?;
            Some(read_serpent(&w, her, boss))
        });
        let input = if let Some(input) = serpent {
            input
        } else if let Some(input) = leave_circles(&w).filter(|_| !looks_away(&w, distracted)) {
            input
        } else if let Some(foe) = build.and(w.boss.as_ref())
            .and_then(|b| w.enemies.iter().find(|e| e.kind == b.kind))
            .or_else(|| threat(&w, shunned))
        {
            let mut input = fight(&w, foe, distracted);
            if stuck && w.player.sword() == Some(SwordId::FimDeTarde) {
                // Junto à parede uma flecha pode bater na quina para sempre.
                let dir = (foe.pos - w.player.pos).normalized();
                input = Input { mv: vec2(-dir.y, dir.x), dodge: true, ..NONE };
            }
            if build.is_some() && foe.kind.boss() && (foe.pos - w.player.pos).length() > 105.0 {
                input = Input { mv: (foe.pos - w.player.pos).normalized(), ..NONE };
            }
            if (build.is_some() || measuring) && matches!(w.player.sword(), Some(SwordId::FimDeTarde | SwordId::VelaDeOsso))
                && !foe.submerged && !foe.guarding && !input.dodge && step - hit_at < 600
                && (foe.pos - w.player.pos).length() < 105.0
                && (!foe.attacking() || w.boss.as_ref().is_some_and(|b| b.move_ == BossMove::Drink))
            {
                let to = foe.pos - w.player.pos;
                input = Input { mv: to.normalized() * 0.01, ..LIGHT };
            }
            input
        } else if let Some((piece, input)) =
            plunder(&w, &given_up).filter(|_| !w.arena_locked)
        {
            chased = Some(piece);
            input
        } else {
            // Uma família que não é da classe pode demorar a cair. Continua
            // treinando no Pântano até poder usar a montagem antes do Ninho.
            let seeking = build.is_some_and(|b| {
                w.flags.akane && !w.player.owned.iter()
                    .any(|&id| w.data.sword(id).kind == w.data.sword(b.sword).kind)
            });
            let place = if measuring {
                let (place, marker) = first_goal(&w, trip);
                Some(toward(&w, place, marker).unwrap())
            } else if resting && !w.arena_locked && w.trial.is_none() {
                let from = w.player.pos;
                // Uma curva pode deixar outra fogueira mais perto em linha reta.
                // Mantém a escolha até descansar ou trocar de mapa.
                if camp.is_none() {
                    let fires = w.map.markers().iter().filter_map(|(m, p)| matches!(m, Marker::Campfire(_)).then_some(*p));
                    let fires = fires.filter(|at| w.map.reachable(from, *at + vec2(0.0, TILE)));
                    camp = fires.min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()));
                }
                camp
            } else {
                // Durante uma provação, só importa quem veio com ela.
                let goal = if seeking {
                    (w.place != Place::Swamp).then_some((Place::Swamp, Marker::Campfire(6)))
                } else {
                    goal(&w, lost)
                };
                goal
                    .filter(|_| w.trial.is_none())
                    .and_then(|(place, m)| toward(&w, place, m))
            };
            // Sem destino, procura o inimigo mais próximo para treinar.
            let hunted = || {
                let from = w.player.pos;
                let away = |e: &Enemy| {
                    let trial = w.trial.as_ref();
                    trial.is_some_and(|t| (e.pos - t.at).length() > 150.0)
                };
                let foes = w
                    .enemies
                    .iter()
                    .filter(|e| !e.elite() || (e.kind == EnemyKind::Gardener && w.trial.is_some()));
                // Na campanha, só enfrenta bandos que já entraram na luta.
                let foes = foes.filter(|e| e.horde.is_none() && !away(e));
                let foes: Vec<_> = foes.filter(|e| Some(e.id) != shunned).collect();
                let far = |e: &&&Enemy| (e.pos - from).length();
                let same = foes.iter().find(|e| Some(e.id) == prey);
                // Só caça quem ainda ensina. Quando esses acabam, descansar os traz de volta.
                let best = match (w.flags.bragar, w.flags.akane) {
                    (_, true) => EnemyKind::Viper,
                    (true, _) => EnemyKind::Leech,
                    _ if w.place.world() == Place::Edge => EnemyKind::Wolf,
                    _ => EnemyKind::Skeleton,
                };
                let teaches = |e: &&&Enemy| {
                    let level = w.data.foe(e).level;
                    level + 7 >= w.player.level || level >= w.data.enemy(best).level
                };
                let near = || {
                    let mut near: Vec<_> = foes.iter().filter(teaches).collect();
                    near.sort_by(|a, b| far(a).total_cmp(&far(b)));
                    near.into_iter().find(|e| w.map.reachable(from, e.pos))
                };
                let chosen = same.or_else(near)?;
                prey = Some(chosen.id);
                Some(chosen.pos)
            };
            match place.or_else(hunted) {
                Some(to)
                    if place.is_some()
                        && w.nearby().is_some_and(|m| w.map.first(m) == Some(to))
                        && (to - w.player.pos).length() < 20.0 =>
                {
                    INTERACT
                }
                Some(to) if w.place.area_level().is_some() && w.map.markers().iter().any(|(m, p)| {
                    matches!(m, Marker::Exit(_) | Marker::Champion(_)) && *p == to
                }) => trail(&w, to),
                Some(to) => walk(&w, to),
                None if w.trial.is_some() => NONE,
                // Todos caíram: descansar faz os monstros voltarem.
                None => {
                    resting = true;
                    w.player.hp -= 1.0;
                    NONE
                }
            }
        };
        let mut input = input;
        if let Some(build) = build
            && input.light
            && let slot = next % build.skills.len()
            && let known = w.player.loadout.slots[slot] == Some(build.skills[slot])
            && let button = if known { slot } else { 0 }
            && w.player.can_cast(button, &w.data)
        {
            input.skills = [false; 3];
            input.skills[button] = true;
            if build.skills[0] == SkillId::TiroRecuado && w.trial.is_none() {
                // O recuo na beira de um lago pode deixar a presa fora da trilha.
                let behind = w.player.pos - input.mv.normalized() * 48.0;
                let delta = behind - w.player.pos;
                if (w.map.slide(w.player.pos, laminas_core::player::PLAYER_HALF, delta) - behind).length() > 1.0 {
                    input.skills = [false; 3];
                }
            }
        }
        if build.is_some() && input.light && w.player.soul.candles == 3
            && w.player.sword() == Some(SwordId::VelaDeOsso) && w.player.stamina >= 25.0
        {
            input.light = false;
            input.heavy = w.player.action == Action::Free;
        }
        if wave_idle >= 600 && let Some(trial) = &w.trial {
            // Sem acertar por dez segundos, muda de posição. Arco colado no alvo
            // e inimigos do outro lado de uma quina exigem outro ângulo de ataque.
            if w.player.action == Action::Free {
                if let Some(foe) = threat(&w, None)
                    && w.player.sword() == Some(SwordId::FimDeTarde)
                    && (foe.pos - w.player.pos).length() < 28.0
                {
                    input = Input { mv: (foe.pos - w.player.pos).normalized(), ..GUARD };
                } else {
                    input = walk(&w, trial.at);
                    input.dodge = true;
                }
                wave_idle = 0;
            } else {
                input = NONE;
            }
        } else if stuck && !input.dodge {
            // Quem volta por um portal só entra nele de novo depois de parar.
            input = NONE;
        }
        // Na travessia sem descanso, usa o frasco também fora das arenas.
        let danger = threat(&w, None).is_some_and(|e| {
            matches!(e.state, EnemyState::Windup { .. } | EnemyState::Strike { .. })
        }) || w.shots.iter().any(|s| (s.pos - w.player.pos).length() < 45.0);
        if (w.arena_locked || measuring)
            && !input.dodge
            && !danger
            && w.player.action == Action::Free
            && w.player.hp < w.player.max_hp * if measuring { 0.65 } else { 0.45 }
            && w.player.sipping(FlaskKind::Life).is_none()
            && w.player.flasks[FlaskKind::Life.index()].uses > 0
        {
            input = Input {
                flasks: [true, false],
                ..NONE
            };
        }
        for event in w.step(&input) {
            if matches!(event, Event::Entered(_) | Event::Died) { camp = None; }
            if event == Event::Entered(Place::Forge) { journey.arrival[0] = w.player.level; }
            if event == Event::ArenaLocked && w.place == Place::Forge {
                journey.arrival[1] = w.player.level;
                if measuring {
                    for place in Place::AREAS.into_iter().filter(|p| p.optional()) {
                        assert_eq!(w.visited(place), trip == Trip::Detours);
                        assert_eq!(w.flags.lairs[place.area_level().unwrap() as usize - 1], trip == Trip::Detours);
                    }
                    journey.deaths = w.deaths;
                    return journey;
                }
            }
            if let Event::Skill(id) = event {
                let slot = w
                    .player
                    .loadout
                    .slots
                    .iter()
                    .position(|&s| s == Some(id))
                    .unwrap();
                journey.cast[slot] = true;
                if let Some(build) = build
                    && build.skills.get(slot) == Some(&id)
                {
                    next += 1;
                    let sword = w.player.sword().unwrap();
                    if w.data.sword(sword).kind == w.data.sword(build.sword).kind {
                        used[slot] = true;
                    }
                }
            }
            if matches!(event, Event::Hit { .. }) {
                hit_at = step;
                wave_idle = 0;
            }
            if matches!(event, Event::BossDefeated | Event::AkaneDefeated) {
                lost = 0;
            }
            let what = match event {
                Event::Talk(0) if w.player.owned.is_empty() => {
                    w.choose_starter(starter);
                    "ferreiro".to_string()
                }
                Event::SwordFound(id) => {
                    if let Some(b) = build { pursue(&mut w, b) } else { arm(&mut w) }
                    format!("{id:?}")
                }
                Event::Taken {
                    item: Item::Weapon(id),
                    rarity,
                    gear,
                    ..
                } => {
                    // A peça nova não troca a da mão sozinha.
                    if w.player.gear_by(gear).unwrap().strength() > w.player.edge(id) {
                        assert!(w.player.equip_gear(0, gear));
                    }
                    if let Some(b) = build { pursue(&mut w, b) } else { arm(&mut w) }
                    format!("{:?} {:?}", id, rarity)
                }
                Event::Taken {
                    gear, item, rarity, ..
                } => {
                    wear_if_better(&mut w, gear);
                    format!("{item:?} {rarity:?}")
                }
                Event::Treasure(t) => {
                    w.refuse(&t, &[]);
                    for reward in t.rewards {
                        wear_if_better(&mut w, reward.piece);
                    }
                    if let Some(b) = build {
                        pursue(&mut w, b);
                    }
                    "baú".into()
                }
                Event::LevelUp(n) => format!("nível {n}"),
                Event::Died => {
                    lost += u32::from(w.place.castle());
                    "morte".into()
                }
                Event::TrialWave(n) => format!("onda {n}"),
                Event::TrialLost => "desistiu".into(),
                Event::SealBroken { kind } => format!("venceu {kind:?}"),
                Event::Entered(place) => format!("entrou em {place:?}"),
                Event::ArenaLocked => "entrou na arena".into(),
                Event::BossDefeated => "venceu Bragar".into(),
                Event::AkaneDefeated => "venceu Akane".into(),
                Event::MurasakiDefeated => "venceu Murasaki".into(),
                Event::SwordLevel { id, level: 5 } => {
                    if let Some(b) = build {
                        pursue(&mut w, b);
                    }
                    format!("dominou {id:?}")
                }
                _ => continue,
            };
            journey
                .log
                .push(format!("{:.1} {what}", step as f32 / 3600.0));
        }
        if w.flags.murasaki {
            journey.minutes = step as f32 / 3600.0;
            break;
        }
    }
    if journey.minutes == 0.0 {
        let foes = w
            .enemies
            .iter()
            .filter(|e| (e.pos - w.player.pos).length() < 300.0);
        let foes: Vec<_> = foes
            .map(|e| (e.kind, e.pos - w.player.pos, e.state))
            .collect();
        journey.log.push(format!(
            "parado em {:?} {:?} {:?} {:?} {:?}: {foes:?}",
            w.place, w.player.pos, w.player.sword(), w.player.action, w.trial
        ));
    }
    if let Some(b) = build {
        let p = &w.player;
        let fit = p.loadout.fits[0];
        let mut mods: Vec<_> = [fit.form, fit.effect].into_iter().flatten().collect();
        mods.sort_by_key(|m| *m as usize);
        assert!(journey.minutes > 0.0 && used[..b.skills.len()].iter().all(|&v| v)
            && p.sword().is_some_and(|s| w.data.sword(s).kind == w.data.sword(b.sword).kind)
            && mods == b.mods && p.loadout.slots.iter().flatten().take(b.skills.len()).eq(b.skills),
            "{b:?} {used:?} {:?} {:?} {journey:?}", p.sword(), p.loadout);
    }
    assert_eq!(w.owed_mods(), 0);
    if let Some(plan) = plan {
        assert_eq!(
            w.player.loadout.slots,
            plan.skills.map(Some),
            "{} aos {:.1} min, nível {}, {:?}",
            plan.name, journey.minutes, w.player.level, journey.log.last()
        );
    }
    if spend {
        // A recompensa da última luta pode ter acabado de dar mais um nível.
        let tail: Vec<_> = journey.log.iter().rev().take(15).collect();
        assert!(
            w.player.tree_nodes().len() >= 29,
            "{class:?} nível {} deaths {}: {tail:?}",
            w.player.level,
            w.deaths
        );
    } else {
        assert!(w.player.tree_nodes().is_empty());
        assert_eq!(w.player.points, w.player.level - 1);
    }
    journey.deaths = w.deaths;
    journey.level = w.player.level;
    journey.swords = w.player.owned.len();
    journey
}
