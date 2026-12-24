//! A luta contra Murasaki, a Serpente, no trono do Ninho de Escamas.

mod common;

use common::*;
use laminas_core::boon::Boon;
use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::{COIL_GAP, Enemy, EnemyState};
use laminas_core::input::Input;
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

fn center(w: &World) -> Vec2 {
    w.map.first(Marker::Throne).unwrap()
}

/// O jogador acabou de entrar na sala do trono, com os dois guardas vencidos.
fn facing_her(class: ClassId, seed: u64) -> World {
    let mut w = inside(Place::Nest, class, seed);
    w.flags.bragar = true;
    w.flags.akane = true;
    w.flags.vassals = [true; 6];
    w.enemies.retain(|e| e.kind == EnemyKind::Murasaki);
    w.player.pos = center(&w) + vec2(0.0, 130.0);
    w
}

fn her(w: &World) -> &Enemy {
    let mut enemies = w.enemies.iter();
    enemies.find(|e| e.kind == EnemyKind::Murasaki).unwrap()
}

fn her_mut(w: &mut World) -> &mut Enemy {
    let mut enemies = w.enemies.iter_mut();
    enemies.find(|e| e.kind == EnemyKind::Murasaki).unwrap()
}

/// Faz Murasaki começar um golpe agora.
fn order(w: &mut World, move_: BossMove) {
    let mut boss = w.boss.take().unwrap();
    let data = w.data.clone();
    boss.begin(move_, her_mut(w), &data);
    w.boss = Some(boss);
}

/// A luta já começou, com o jogador ao lado dela, à espera do golpe pedido.
fn facing_move(move_: BossMove) -> World {
    let mut w = facing_her(ClassId::Ronin, 1);
    w.step(&NONE);
    run(&mut w, NONE, 70);
    w.player.hp = w.player.max_hp;
    order(&mut w, move_);
    w
}

fn until(w: &mut World, input: Input, stop: impl Fn(&World) -> bool) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..900 {
        if stop(w) {
            return events;
        }
        events.extend(w.step(&input));
    }
    panic!("não chegou: {:?} {:?}", w.boss, her(w).state);
}

fn warning(w: &World) -> bool {
    matches!(her(w).state, EnemyState::Windup { .. })
}

fn moving(w: &World) -> BossMove {
    w.boss.as_ref().unwrap().move_
}

#[test]
fn she_sleeps_coiled_until_the_door_closes() {
    let mut w = facing_her(ClassId::Ronin, 1);
    let before = her(&w).coils.clone();
    assert_eq!(before.len(), 21);
    assert!(w.step(&NONE).contains(&Event::ArenaLocked));
    assert_eq!(w.boss.as_ref().unwrap().kind, EnemyKind::Murasaki);
    assert_eq!(w.doorstep, Some(Place::Nest));
    let gate = center(&w) + vec2(0.0, 16.0 * 16.0);
    assert!(w.map.solid_at(gate));
}

#[test]
fn the_body_follows_the_head_and_never_breaks() {
    let mut w = facing_her(ClassId::Ronin, 2);
    for _ in 0..60 * 60 {
        w.player.hp = 1.0e6;
        w.step(&NONE);
        let snake = her(&w);
        assert_eq!(w.map.arena_of(snake.pos), Some(EnemyKind::Murasaki));
        let burrowed = snake.submerged || moving(&w) == BossMove::Burrow;
        let mut ahead = snake.pos;
        for coil in &snake.coils {
            let gap = (*coil - ahead).length();
            assert!(
                burrowed || gap < COIL_GAP * 1.9,
                "{gap} em {:?}",
                moving(&w)
            );
            ahead = *coil;
        }
    }
}

#[test]
fn the_head_takes_everything_and_the_body_half() {
    let blow = |coil: Option<usize>| {
        let mut w = facing_her(ClassId::Knight, 1);
        w.step(&NONE);
        let at = coil.map_or(her(&w).pos, |n| her(&w).coils[n]);
        // Longe do resto do corpo, para não haver dúvida de onde pegou.
        let snake = her_mut(&mut w);
        let far = vec2(2000.0, 0.0);
        snake.coils.iter_mut().for_each(|c| *c += far);
        match coil {
            Some(n) => {
                snake.pos += far * -1.0;
                snake.coils[n] = at;
            }
            None => snake.pos = at,
        }
        w.player.pos = at + vec2(-22.0, 0.0);
        w.player.facing = Dir8::Right;
        w.boss = None;
        w.player.action = laminas_core::player::Action::Free;
        hits(&tap(&mut w, LIGHT, 20))
    };
    let (head, body) = (blow(None), blow(Some(9)));
    assert_eq!(head.len(), 1);
    assert_eq!(body.len(), 1);
    assert!(
        (head[0] as f32 / body[0] as f32 - 2.0).abs() < 0.25,
        "{head:?} {body:?}"
    );
}

#[test]
fn the_body_bars_the_way_but_a_dodge_goes_over_it() {
    let cross = |dodge: bool| {
        let mut w = facing_her(ClassId::Ronin, 1);
        w.step(&NONE);
        let middle = center(&w);
        let mut start = middle + vec2(-60.0, 80.0);
        w.player.pos = start;
        for step in 0..60 {
            let snake = her_mut(&mut w);
            snake.pos = middle + vec2(0.0, -10.0);
            snake.state = EnemyState::Recover { left: 500 };
            for (n, coil) in snake.coils.iter_mut().enumerate() {
                *coil = middle + vec2(0.0, 3.0 + n as f32 * COIL_GAP);
            }
            let input = if dodge && w.player.pos.x > middle.x - 24.0 && step % 30 == 0 {
                DODGE_RIGHT
            } else {
                Input {
                    mv: vec2(1.0, 0.0),
                    ..NONE
                }
            };
            w.step(&input);
            start = w.player.pos;
        }
        start.x - middle.x
    };
    assert!(cross(false) < 0.0, "passou andando");
    assert!(cross(true) > 0.0, "não passou esquivando");
}

#[test]
fn the_bite_goes_where_it_was_aimed_and_leaves_the_head_stuck() {
    let mut w = facing_move(BossMove::Bite);
    until(&mut w, NONE, warning);
    let events = until(&mut w, NONE, |w| {
        matches!(her(w).state, EnemyState::Recover { .. })
    });
    assert_eq!(hurts(&events), 1, "parado na frente");
    assert!(w.player.venom > 0.2, "a mordida envenena");
    let left = match her(&w).state {
        EnemyState::Recover { left } => left,
        _ => 0,
    };
    assert!(left >= 55, "{left}");
    // Quem sai da linha no fim do aviso não é tocado.
    let mut w = facing_move(BossMove::Bite);
    until(
        &mut w,
        NONE,
        |w| matches!(her(w).state, EnemyState::Windup { left } if left <= 14),
    );
    let side = her(&w).dir.turned(std::f32::consts::FRAC_PI_2);
    let aside = Input { mv: side, ..NONE };
    let dodge = Input {
        dodge: true,
        ..aside
    };
    let mut events = w.step(&dodge);
    events.extend(until(&mut w, aside, |w| {
        matches!(her(w).state, EnemyState::Recover { .. })
    }));
    assert_eq!(hurts(&events), 0);
}

#[test]
fn her_spit_falls_later_and_leaves_green_puddles() {
    let mut w = facing_move(BossMove::Spit);
    until(&mut w, NONE, |w| !w.blood.thorns.is_empty());
    let count = w.blood.thorns.len();
    assert!((2..=3).contains(&count), "{count}");
    for _ in 0..50 {
        let input = leave_circles(&w).unwrap_or(NONE);
        assert_eq!(hurts(&w.step(&input)), 0);
    }
    assert_eq!(w.venom.puddles.len(), count);
    assert!(w.green_at(w.venom.puddles[0].pos));
}

#[test]
fn the_tail_sweeps_half_a_turn_and_can_be_parried() {
    let stand = |guard: bool| {
        let mut w = facing_move(BossMove::Tail);
        let snake = her(&w);
        let pivot = snake.coils[snake.coils.len() - w.data.murasaki.tail_coils];
        // Entre o rabo e o meio da sala, para o corpo não empurrar o jogador.
        let spot = pivot + (center(&w) + vec2(0.0, 60.0) - pivot).normalized() * 45.0;
        w.player.pos = spot;
        until(&mut w, NONE, warning);
        until(&mut w, NONE, |w| {
            matches!(her(w).state, EnemyState::Strike { .. })
        });
        let mut events = Vec::new();
        for step in 0..22 {
            let toward = (her(&w).pos - w.player.pos).normalized();
            let input = Input {
                guard: guard && step % 8 != 7,
                mv: toward * 0.01,
                ..NONE
            };
            events.extend(w.step(&input));
        }
        (hurts(&events), moving(&w), spot)
    };
    assert_eq!(stand(false).0, 1, "{:?}", stand(false));
}

#[test]
fn hitting_the_glowing_ring_opens_the_coil() {
    let caught = || {
        let mut w = facing_move(BossMove::Coil);
        w.player.pos = center(&w) + vec2(0.0, 60.0);
        let events = until(&mut w, NONE, |w| her(w).weak.is_some());
        assert!(events.iter().any(|e| matches!(e, Event::Ringed { .. })));
        w.player.hp = w.player.max_hp;
        w
    };
    // Sem bater, o cerco aperta, e nem esquivando dá para passar.
    let mut w = caught();
    let middle = her(&w).mark;
    let mut events = Vec::new();
    for step in 0..157 {
        let input = if step % 40 == 0 { DODGE_RIGHT } else { NONE };
        events.extend(w.step(&input));
        if her(&w).weak.is_some() {
            let out = (w.player.pos - middle).length();
            assert!(out < 46.0, "escapou: {out}");
        }
    }
    assert!(events.iter().any(|e| matches!(e, Event::Crushed { .. })));
    // Batendo no trecho que brilha, ele abre.
    let mut w = caught();
    let mut events = Vec::new();
    for _ in 0..150 {
        let boss = w.boss.clone().unwrap();
        let input = read_serpent(&w, her(&w), &boss);
        events.extend(w.step(&input));
        if her(&w).weak.is_none() {
            break;
        }
    }
    assert!(events.iter().any(|e| matches!(e, Event::RingBroken { .. })));
    assert_eq!(hurts(&events), 0);
    assert_eq!(moving(&w), BossMove::Rest);
}

#[test]
fn walking_out_before_it_closes_avoids_the_coil() {
    let mut w = facing_move(BossMove::Coil);
    let mut out = false;
    for _ in 0..240 {
        let away = w.player.pos - her(&w).mark;
        let mv = if away.length() < 1.0 {
            vec2(0.0, 1.0)
        } else {
            away.normalized()
        };
        let dodge = warning(&w) && !out;
        out |= dodge;
        w.step(&Input { mv, dodge, ..NONE });
        assert!(her(&w).weak.is_none());
        if moving(&w) != BossMove::Coil {
            return;
        }
    }
    panic!("o cerco não acabou");
}

#[test]
fn she_dives_and_comes_out_where_the_ground_cracked() {
    let mut w = facing_move(BossMove::Burrow);
    until(&mut w, NONE, |w| her(w).submerged);
    let hp = her(&w).hp;
    let events = until(&mut w, LIGHT, |w| w.boss.as_ref().unwrap().part == 2);
    assert_eq!(her(&w).hp, hp, "dentro da terra nada a alcança");
    assert!(events.iter().any(|e| matches!(e, Event::Cracked { .. })));
    let (crack, mut stay) = (her(&w).mark, w.clone());
    let done = |w: &World| moving(w) != BossMove::Burrow;
    assert_eq!(hurts(&until(&mut stay, NONE, done)), 1);
    let mut events = Vec::new();
    for _ in 0..80 {
        let mut away = (w.player.pos - crack).normalized();
        if away == Vec2::ZERO {
            away = vec2(1.0, 0.0);
        }
        let far = (w.player.pos - crack).length() > 60.0;
        let mv = if far { Vec2::ZERO } else { away };
        events.extend(w.step(&Input { mv, ..NONE }));
        if done(&w) {
            break;
        }
    }
    assert_eq!(hurts(&events), 0);
}

#[test]
fn she_sheds_once_and_the_old_skin_stays_as_a_wall() {
    let mut w = facing_her(ClassId::Ronin, 3);
    w.step(&NONE);
    assert!(w.boss.as_ref().unwrap().skin.is_empty());
    her_mut(&mut w).hp = 5500.0;
    let mut shed = 0;
    for _ in 0..60 * 40 {
        w.player.hp = 1.0e6;
        let events = w.step(&NONE);
        shed += events
            .iter()
            .filter(|e| matches!(e, Event::Shed { .. }))
            .count();
    }
    assert_eq!(shed, 1);
    assert_eq!(w.boss.as_ref().unwrap().phase, 2);
    assert_eq!(w.boss.as_ref().unwrap().skin.len(), 12);
}

#[test]
fn near_the_end_the_green_rises_from_the_walls() {
    let mut w = facing_her(ClassId::Ronin, 3);
    w.step(&NONE);
    let (corner, _) = w.map.room_of(EnemyKind::Murasaki).unwrap();
    let edge = corner + vec2(30.0, 160.0);
    assert!(!w.green_at(edge));
    her_mut(&mut w).hp = 600.0;
    for _ in 0..60 * 12 {
        w.player.hp = 1.0e6;
        w.step(&NONE);
    }
    assert!(w.green_at(edge) && w.venom.tide == 58.0);
    assert!(!w.green_at(center(&w) + vec2(0.0, 40.0)) || !w.venom.puddles.is_empty());
    // As flores ficam onde ainda dá para pisar.
    let here = w.lotus().filter(|(at, _)| w.map.in_arena(*at));
    for (at, _) in here {
        let near = (at - corner).x.min((at - corner).y);
        assert!(near > 58.0, "{near}");
    }
}

#[test]
fn every_phase_has_all_her_attacks_and_the_last_one_coils_after_the_bite() {
    for (hp, phase) in [(10500.0, 1), (5500.0, 2), (2600.0, 3)] {
        let mut seen = Vec::new();
        for seed in 1..=3 {
            let mut w = facing_her(ClassId::Ronin, seed);
            w.step(&NONE);
            her_mut(&mut w).hp = hp;
            for _ in 0..60 * 60 * 2 {
                w.player.hp = 1.0e6;
                w.step(&NONE);
                let now = moving(&w);
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
            }
            assert_eq!(w.boss.as_ref().unwrap().phase, phase);
        }
        for all in [
            BossMove::Bite,
            BossMove::Spit,
            BossMove::Coil,
            BossMove::Burrow,
        ] {
            assert!(seen.contains(&all), "fase {phase}: nunca usou {all:?}");
        }
        let chained = [BossMove::Bite, BossMove::Coil];
        assert_eq!(seen.windows(2).any(|w| w == chained), phase == 3);
    }
}

#[test]
fn venom_fills_on_the_green_acts_for_a_while_and_never_kills() {
    let mut w = facing_her(ClassId::Ronin, 1);
    w.player.pos = w.map.first(Marker::Exit(Place::Swamp)).unwrap() + vec2(0.0, -160.0);
    let here = w.player.pos;
    let spill = |w: &mut World| {
        w.venom.puddles.push(laminas_core::venom::Puddle {
            pos: here,
            radius: 30.0,
            left: 200,
        })
    };
    spill(&mut w);
    let events = run(&mut w, NONE, 200);
    assert_eq!(events.iter().filter(|e| **e == Event::Poisoned).count(), 1);
    let max = w.player.max_hp;
    let before = w.player.hp;
    run(&mut w, NONE, 470);
    let lost = (before - w.player.hp) / max;
    assert!((0.07..0.09).contains(&lost), "{lost}");
    run(&mut w, NONE, 30);
    assert!(!w.player.sick && w.player.venom == 0.0);
    // Fora do verde, o que ainda não encheu passa sozinho.
    w.player.venom = 0.5;
    run(&mut w, NONE, 130);
    assert_eq!(w.player.venom, 0.0);
    (w.player.venom, w.player.sick, w.player.hp) = (1.0, true, 1.5);
    run(&mut w, NONE, 400);
    assert!(w.player.alive() && w.player.hp == 1.0);
}

#[test]
fn cutting_a_lotus_cleans_the_venom_and_it_grows_back() {
    let mut w = facing_her(ClassId::Ronin, 1);
    let (flower, open) = w.lotus().next().unwrap();
    assert!(open);
    w.player.pos = flower + vec2(-18.0, 0.0);
    w.player.facing = Dir8::Right;
    w.enemies.clear();
    let cut = |e: &[Event]| e.iter().any(|e| matches!(e, Event::LotusCut { .. }));
    assert!(!cut(&tap(&mut w, LIGHT, 30)), "sem veneno, a flor fica");
    (w.player.venom, w.player.sick) = (1.0, true);
    assert!(cut(&tap(&mut w, LIGHT, 30)));
    assert!(!w.player.sick && w.player.venom == 0.0);
    assert!(w.lotus().any(|(at, open)| at == flower && !open));
    run(&mut w, NONE, 18 * 60);
    assert!(w.lotus().all(|(_, open)| open));
}

#[test]
fn beating_her_gives_a_weapon_a_legendary_charm_and_a_boon() {
    let mut w = facing_her(ClassId::Ronin, 1);
    w.step(&NONE);
    assert_eq!(w.nearby(), None);
    her_mut(&mut w).hp = 0.0;
    let events = w.step(&NONE);
    assert!(events.contains(&Event::MurasakiDefeated));
    let blades = prize(&events);
    assert_eq!(blades.len(), 1);
    let charm = events.iter().find_map(|e| match e {
        Event::Treasure(t) => match t.rewards[1].item {
            laminas_core::workshop::Item::Amulet(kind) => Some((t.rewards[1].rarity, kind)),
            _ => None,
        },
        _ => None,
    });
    let (rarity, kind) = charm.unwrap();
    assert_eq!(
        (rarity, kind.realm()),
        (Rarity::Legendary, Realm::Venom)
    );
    assert!(w.flags.murasaki && !w.arena_locked && w.venom.puddles.is_empty());
    w.player.boons = vec![Boon::IronSkin, Boon::RedVeil];
    assert_eq!(w.owed_boon(), Some(EnemyKind::Murasaki));
    assert!(!w.choose_boon(Boon::AnvilArm));
    assert!(w.choose_boon(Boon::NewSkin));
    // Descansar não a traz de volta, mas o trono a chama.
    use_marker(&mut w, Marker::Campfire(7));
    assert!(w.enemies.iter().all(|e| e.kind != EnemyKind::Murasaki));
    let mut w = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(w.flags.murasaki && w.player.owned.contains(&blades[0].id));
    w.player.pos = center(&w) + vec2(0.0, 12.0);
    assert!(w.step(&INTERACT).contains(&Event::Rematch));
    assert_eq!(her(&w).hp, 10500.0);
}

#[test]
fn if_the_player_falls_she_recovers_and_the_door_opens() {
    let mut w = facing_her(ClassId::Ronin, 1);
    w.step(&NONE);
    her_mut(&mut w).hp = 700.0;
    w.player.hp = 1.0;
    let events = run(&mut w, NONE, 2400);
    assert!(events.contains(&Event::AtTheDoor(EnemyKind::Murasaki)));
    assert!(w.boss.is_none() && !w.arena_locked && w.venom.tide == 0.0);
    assert_eq!(her(&w).hp, 10500.0);
}

#[test]
fn a_save_from_before_the_serpent_still_opens() {
    let text = to_text(&game(ClassId::Ronin, 1));
    let old: Vec<&str> = text.lines().filter(|l| !l.contains("murasaki")).collect();
    assert_ne!(old.len(), text.lines().count());
    assert!(
        !from_text(&old.join("\n"), data(), all_lands())
            .unwrap()
            .flags
            .murasaki
    );
}

/// Quem chega até ela já venceu Akane, com uma arma rara do Sangue e dois bônus.
fn ready(class: ClassId, level: u32, seed: u64) -> World {
    let mut w = facing_her(class, seed);
    w.player.boons = vec![Boon::IronSkin, Boon::ThickBlood];
    prepare(&mut w, level, SwordId::UltimaGota);
    w
}

/// Vence ou perde, e quanto demora. `None` se passar de seis minutos.
fn duel(mut w: World, mut think: impl FnMut(&World) -> Input) -> Option<(bool, u32)> {
    for step in 0..6 * 60 * 60 {
        let input = think(&w);
        let events = w.step(&input);
        if events.contains(&Event::MurasakiDefeated) {
            return Some((true, step / 60));
        }
        if events.contains(&Event::Died) {
            return Some((false, step / 60));
        }
    }
    None
}

fn careful(w: &World) -> Input {
    match &w.boss {
        Some(boss) => read_serpent(w, her(w), boss),
        None => NONE,
    }
}

/// Só anda até a cabeça e repete o ataque leve, batendo no que estiver na frente.
fn masher(w: &World) -> Input {
    let to = her(w).pos - w.player.pos;
    let near = to.length() < 30.0;
    Input {
        mv: to.normalized() * if near { 0.01 } else { 1.0 },
        light: near || w.steps % 40 < 20,
        ..NONE
    }
}

/// Lê os avisos, mas se distrai um terço do tempo.
fn distracted(w: &World) -> Input {
    if (w.steps / 90).is_multiple_of(3) {
        masher(w)
    } else {
        careful(w)
    }
}

/// Quantas de 20 lutas vence, e a duração média das que venceu.
fn wins(class: ClassId, level: u32, think: fn(&World) -> Input) -> (usize, u32) {
    let fights = (1..=20).filter_map(|seed| duel(ready(class, level, seed), think));
    let times: Vec<u32> = fights.filter(|(won, _)| *won).map(|(_, s)| s).collect();
    let mean = times.iter().sum::<u32>() / times.len().max(1) as u32;
    (times.len(), mean)
}

#[test]
fn she_rewards_reading_her_punishes_distraction_and_never_falls_to_mashing() {
    let fights: Vec<_> = ClassId::ALL
        .into_iter()
        .map(|class| {
            std::thread::spawn(move || {
                let early = wins(class, 23, careful);
                let grown = wins(class, 30, careful);
                let loose = [23, 30].map(|level| wins(class, level, distracted).0);
                (class, early, grown, loose, wins(class, 30, masher).0)
            })
        })
        .collect();
    for fight in fights {
        let (class, (early, slow), (grown, quick), loose, masher) = fight.join().unwrap();
        println!(
            "{class:?}: atento {early}/20 em {slow} s no nível 23 e {grown}/20 em {quick} s no 30, distraído {loose:?}/20, só ataque {masher}/20"
        );
        // Quem lê todos os golpes vence em qualquer nível, só que devagar. O nível é para os outros.
        assert!(early >= 14 && grown >= 14, "{class:?}: {early} e {grown}");
        assert!(slow > quick, "{class:?}: {slow} s e {quick} s");
        assert!(
            loose[0] <= 8 && loose[0] < loose[1],
            "{class:?}: distraído no nível 23 venceu {loose:?}"
        );
        assert!(
            (5..20).contains(&loose[1]),
            "{class:?}: distraído no 30 venceu {loose:?}"
        );
        assert!(masher <= 3, "{class:?}: só atacar venceu {masher}");
    }
}

#[test]
fn her_breath_sweeps_the_room_and_leaves_a_side_open() {
    let (mut read, mut still) = (0, 0);
    for seed in 1..=10 {
        for reads in [true, false] {
            let mut w = facing_her(ClassId::Ronin, seed);
            w.step(&NONE);
            run(&mut w, NONE, 70);
            w.player.hp = w.player.max_hp;
            w.player.venom = 0.0;
            order(&mut w, BossMove::Breath);
            let mut venom = false;
            for _ in 0..125 {
                if moving(&w) != BossMove::Breath {
                    break;
                }
                let input = match reads {
                    true => read_serpent(&w, her(&w), w.boss.as_ref().unwrap()),
                    false => NONE,
                };
                let hurt = hurts(&w.step(&input));
                venom |= w.player.venom > 0.0;
                match reads {
                    true => read += hurt,
                    false => still += hurt,
                }
            }
            assert!(reads || venom, "o sopro também envenena");
        }
    }
    println!("lendo levou {read} sopros, parado {still}");
    assert!(still >= 8, "parado na frente dela, levou só {still}");
    assert!(read <= 1, "quem leu o aviso levou {read}");
}
