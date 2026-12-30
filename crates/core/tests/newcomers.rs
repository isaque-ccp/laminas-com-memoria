//! O Javali de Musgo, o Arqueiro de Ossos, a Lanterna Assombrada e Galhada.
mod common;

use common::*;
use laminas_core::blood::Burst;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::dens::Den;
use laminas_core::enemy::{CRASH_S, Enemy, EnemyState, StagMove};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, TILE};
use laminas_core::math::{Dir8, Vec2, ticks, vec2};
use laminas_core::player::Action;
use laminas_core::skill::SkillId;
use laminas_core::trick::ShotKind;
use laminas_core::world::{Event, World};

/// Uma sala de 40 por 30 blocos, com estes blocos por cima do chão. O jogador fica em (20, 15).
fn room(blocks: &[(usize, usize, char)]) -> World {
    let mut rows = vec![vec!['.'; 40]; 30];
    for row in &mut rows {
        (row[0], row[39]) = ('T', 'T');
    }
    rows[0].fill('T');
    rows[29].fill('T');
    rows[1][1] = '@';
    for &(x, y, c) in blocks {
        rows[y][x] = c;
    }
    let text: Vec<String> = rows.iter().map(|row| row.iter().collect()).collect();
    let mut w = arena(SwordId::VentoRaso);
    w.data = data();
    w.map = Map::parse(&text.join("\n")).unwrap();
    w.player.pos = at(20, 15);
    w.player.facing = Dir8::Left;
    w.player.max_hp = 5000.0;
    w.player.hp = 5000.0;
    w
}

fn at(x: usize, y: usize) -> Vec2 {
    vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE
}

fn column(x: usize, c: char) -> Vec<(usize, usize, char)> {
    (1..29).map(|y| (x, y, c)).collect()
}

fn put(w: &mut World, kind: EnemyKind, pos: Vec2) {
    w.spawn(kind, pos);
}

fn foe(w: &World) -> &Enemy {
    &w.enemies[0]
}

/// Anda até a condição valer e devolve o que aconteceu.
fn wait_for(w: &mut World, what: impl Fn(&World) -> bool) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..1200 {
        if what(w) {
            return events;
        }
        events.extend(w.step(&NONE));
    }
    panic!("não aconteceu: {:?}", w.enemies);
}

fn warned(w: &World) -> bool {
    matches!(foe(w).state, EnemyState::Windup { .. })
}

#[test]
fn a_boar_that_hits_a_tree_is_dazed_and_takes_more_damage() {
    // Uma árvore logo atrás de onde o jogador estava.
    let mut w = room(&column(23, 'T'));
    put(&mut w, EnemyKind::Boar, at(14, 15));
    wait_for(&mut w, warned);
    let dir = foe(&w).charge_dir().expect("a direção já está travada no aviso");
    assert!((dir - vec2(1.0, 0.0)).length() < 0.01);
    w.player.pos = at(20, 20);
    let events = wait_for(&mut w, |w| foe(w).stunned() || matches!(foe(w).state, EnemyState::Recover { .. }));
    assert_eq!(foe(&w).dir, dir, "a corrida segue reta");
    assert!(foe(&w).crashed() && events.iter().any(|e| matches!(e, Event::Crashed { .. })));
    assert_eq!(hurts(&events), 0);
    let EnemyState::Stunned { left } = foe(&w).state else { panic!() };
    assert!(left >= ticks(CRASH_S) - 2);
    // Tonto não age, e o mesmo golpe fere metade a mais.
    let strike = |w: &mut World| {
        w.player.pos = foe(w).pos - vec2(14.0, 0.0);
        w.player.facing = Dir8::Right;
        w.player.action = Action::Free;
        w.player.stamina = w.player.max_stamina;
        hits(&tap(w, LIGHT, 20))[0]
    };
    let mut calm = w.clone();
    calm.enemies[0].state = EnemyState::Recover { left: 600 };
    // Sem o golpe final, que vale para quem está tonto.
    w.player.pos = foe(&w).pos - vec2(14.0, 0.0);
    let dazed = w.step(&LIGHT);
    let dazed: Vec<_> = dazed.into_iter().chain(run(&mut w, NONE, 90)).collect();
    assert!(dazed.iter().any(|e| matches!(e, Event::Finished { .. })) || strike(&mut w) > strike(&mut calm));
}

#[test]
fn a_boar_that_misses_in_the_open_just_stops() {
    for blocks in [vec![], column(23, '~')] {
        let mut w = room(&blocks);
        put(&mut w, EnemyKind::Boar, at(14, 15));
        wait_for(&mut w, warned);
        let from = foe(&w).pos;
        w.player.pos = at(20, 24);
        let events = wait_for(&mut w, |w| matches!(foe(w).state, EnemyState::Recover { .. } | EnemyState::Stunned { .. }));
        assert!(!foe(&w).stunned() && !foe(&w).crashed(), "{blocks:?}");
        assert_eq!(hurts(&events), 0);
        assert!((foe(&w).pos - from).length() > 70.0);
    }
}

#[test]
fn a_boar_outruns_the_player_and_hits_once() {
    let mut w = room(&[]);
    put(&mut w, EnemyKind::Boar, at(14, 15));
    wait_for(&mut w, warned);
    let (def, from) = (w.data.enemy(EnemyKind::Boar), foe(&w).pos);
    assert!(def.lunge / def.lunge_s > 2.0 * 80.0 && def.windup_s >= 0.6 && def.lunge > 150.0);
    let events = wait_for(&mut w, |w| matches!(foe(w).state, EnemyState::Recover { .. }));
    assert_eq!(hurts(&events), 1);
    assert!(foe(&w).pos.x > from.x + 120.0, "a corrida é longa");
}

/// Um arqueiro a 100 pixels à esquerda do jogador, já mirando.
fn archer(blocks: &[(usize, usize, char)]) -> World {
    let mut w = room(blocks);
    put(&mut w, EnemyKind::BoneArcher, at(20, 15) - vec2(100.0, 0.0));
    wait_for(&mut w, warned);
    w
}

#[test]
fn the_archer_line_follows_and_then_locks() {
    let mut w = archer(&[]);
    let lock = ticks(w.data.enemy(EnemyKind::BoneArcher).lock_s);
    w.player.pos = at(20, 18);
    w.step(&NONE);
    let (from, to, locked) = w.aim_line(foe(&w)).unwrap();
    assert!(!locked && to.y > from.y + 20.0, "a linha ainda acompanha");
    assert!((to - from).length() > 150.0);
    wait_for(&mut w, |w| matches!(foe(w).state, EnemyState::Windup { left } if left <= lock));
    let dir = foe(&w).dir;
    assert!(w.aim_line(foe(&w)).unwrap().2);
    w.player.pos = at(20, 10);
    let events = wait_for(&mut w, |w| !w.shots.is_empty());
    assert_eq!(foe(&w).dir, dir);
    assert_eq!((w.shots[0].kind, w.shots[0].dir), (ShotKind::Bone, dir));
    assert!(w.aim_line(foe(&w)).is_none());
    let events: Vec<_> = events.into_iter().chain(run(&mut w, NONE, 70)).collect();
    assert_eq!(hurts(&events), 0, "saiu da linha travada");
}

#[test]
fn the_arrow_stops_at_walls_and_can_be_dodged_and_parried() {
    let mut w = archer(&[]);
    wait_for(&mut w, |w| !w.shots.is_empty());
    let shot = w.clone();
    assert_eq!(hurts(&run(&mut w, NONE, 70)), 1);

    let mut w = shot.clone();
    wait_for(&mut w, |w| (w.shots[0].pos - w.player.pos).length() < 16.0);
    let events = w.step(&Input { mv: vec2(0.0, 1.0), dodge: true, ..NONE });
    let events: Vec<_> = events.into_iter().chain(run(&mut w, NONE, 40)).collect();
    assert!(events.iter().any(|e| matches!(e, Event::PerfectDodge { .. })));
    assert_eq!(hurts(&events), 0);

    let mut w = shot.clone();
    wait_for(&mut w, |w| (w.shots[0].pos - w.player.pos).length() < 24.0);
    let events = run(&mut w, GUARD, 30);
    let turned = |e: &Event| matches!(e, Event::Parried | Event::Returned { .. });
    assert!(events.iter().any(turned), "{events:?}");
    assert_eq!(hurts(&events), 0);

    let mut w = shot;
    let x = (foe(&w).pos.x / TILE) as i32 + 3;
    let wall = room(&column(x as usize, '#'));
    w.map = wall.map;
    let events = run(&mut w, NONE, 70);
    assert!(events.iter().any(|e| matches!(e, Event::ShotBroken { .. })));
    assert_eq!(hurts(&events), 0);
}

/// Encosta o jogador no arqueiro antes de ele mirar.
fn cornered(blocks: &[(usize, usize, char)]) -> World {
    let mut w = room(blocks);
    put(&mut w, EnemyKind::BoneArcher, at(20, 15) - vec2(30.0, 0.0));
    w.enemies[0].state = EnemyState::Chase;
    w
}

#[test]
fn a_cornered_archer_hops_back_and_waits_to_hop_again() {
    let mut w = cornered(&[]);
    let hop = w.data.enemy(EnemyKind::BoneArcher).hop.unwrap();
    let from = foe(&w).pos;
    w.step(&NONE);
    assert!(foe(&w).hopping());
    run(&mut w, NONE, ticks(hop.hop_s) + 1);
    let landed = foe(&w).pos;
    assert!(!foe(&w).hopping() && (landed - from).length() > hop.far - 8.0);
    // Perto de novo logo em seguida, ele não salta: dá para pegá-lo.
    w.enemies[0].state = EnemyState::Chase;
    w.player.pos = landed + vec2(20.0, 0.0);
    let soon = ticks(hop.every_s) - ticks(hop.hop_s) - 20;
    for _ in 0..soon {
        w.player.pos = foe(&w).pos + vec2(20.0, 0.0);
        w.enemies[0].state = EnemyState::Chase;
        w.step(&NONE);
        assert!(!foe(&w).hopping());
    }
}

#[test]
fn the_hop_never_ends_in_a_wall_or_in_water() {
    for block in ['#', 'T', '~'] {
        // Três colunas logo atrás dele: o salto vai de lado.
        let mut blocks = column(16, block);
        blocks.extend(column(15, block));
        let mut w = cornered(&blocks);
        w.enemies[0].pos = at(18, 15);
        w.enemies[0].home = w.enemies[0].pos;
        w.player.pos = at(18, 15) + vec2(30.0, 0.0);
        for _ in 0..20 {
            w.step(&NONE);
            let p = foe(&w).pos;
            assert!(p.x - 5.0 >= 17.0 * TILE - 0.01, "{block}: {p:?}");
        }
    }
    // Encurralado por todos os lados, fica onde está.
    let mut blocks = Vec::new();
    for x in 17..=19 {
        blocks.extend([(x, 14, '#'), (x, 16, '#')]);
    }
    blocks.extend([(17, 15, '#'), (16, 15, '#')]);
    let mut w = cornered(&blocks);
    w.enemies[0].pos = at(18, 15);
    w.player.pos = at(20, 15);
    w.step(&NONE);
    assert!(!foe(&w).hopping());
}

#[test]
fn the_lantern_floats_over_water_but_not_through_walls() {
    for (block, crosses) in [('~', true), ('#', false), ('T', false)] {
        let mut blocks = column(16, block);
        blocks.extend(column(17, block));
        let mut w = room(&blocks);
        put(&mut w, EnemyKind::Lantern, at(12, 15));
        w.enemies[0].state = EnemyState::Chase;
        w.player.pos = at(20, 15);
        run(&mut w, NONE, 900);
        assert_eq!(foe(&w).pos.x > at(17, 15).x, crosses, "{block}: {:?}", foe(&w).pos);
    }
}

/// Uma Lanterna a 70 pixels que acabou de marcar o chão onde o jogador está.
fn lantern() -> World {
    let mut w = room(&[]);
    put(&mut w, EnemyKind::Lantern, at(20, 15) - vec2(70.0, 0.0));
    wait_for(&mut w, |w| !w.blood.blazes.is_empty());
    w
}

fn scorches(events: &[Event]) -> usize {
    events.iter().filter(|e| matches!(e, Event::Scorched { .. })).count()
}

/// Passos com o jogador parado em `pos`, sem a Lanterna acender outros.
fn stand(w: &mut World, pos: Vec2, steps: u32) -> Vec<Event> {
    w.enemies.clear();
    (0..steps)
        .flat_map(|_| {
            w.player.pos = pos;
            w.step(&NONE)
        })
        .collect()
}

#[test]
fn the_fire_warns_burns_those_who_stay_and_goes_out() {
    let w = lantern();
    let def = w.data.enemy(EnemyKind::Lantern).blaze.unwrap();
    let blaze = w.blood.blazes[0];
    assert_eq!(blaze.pos, w.player.pos);
    assert!(blaze.wait > 0 && blaze.radius == def.radius && blaze.left == ticks(def.burn_s));
    // Durante o aviso não dói.
    let mut stay = w.clone();
    assert_eq!(scorches(&stand(&mut stay, blaze.pos, blaze.wait)), 0);
    // Parado dentro, dói de tempos em tempos.
    let hp = stay.player.hp;
    let burnt = scorches(&stand(&mut stay, blaze.pos, ticks(def.burn_s)));
    let most = (ticks(def.burn_s) / ticks(def.every_s)) as usize;
    assert!((most - 1..=most).contains(&burnt), "{burnt}");
    assert!(stay.player.hp < hp);
    assert!(stay.blood.blazes.is_empty(), "o fogo apaga");
    // Quem só atravessa não se queima.
    let mut pass = w.clone();
    stand(&mut pass, blaze.pos, blaze.wait);
    let mut events = Vec::new();
    for _ in 0..6 {
        events.extend(stand(&mut pass, blaze.pos, ticks(def.every_s) - 2));
        events.extend(stand(&mut pass, blaze.pos + vec2(60.0, 0.0), 1));
    }
    assert_eq!(scorches(&events), 0);
}

#[test]
fn a_wall_shields_from_the_fire() {
    let mut w = lantern();
    let blaze = w.blood.blazes[0];
    // Um fogo largo, que alcançaria o outro lado.
    w.blood.blazes[0].radius = 48.0;
    let behind = vec2(at(22, 15).x - 2.0, blaze.pos.y);
    let mut open = w.clone();
    assert!(scorches(&stand(&mut open, behind, 200)) > 0);
    w.map = room(&column(21, '#')).map;
    assert_eq!(scorches(&stand(&mut w, behind, 200)), 0);
}

#[test]
fn each_lantern_keeps_only_a_few_fires() {
    let mut w = room(&[]);
    put(&mut w, EnemyKind::Lantern, at(20, 15) - vec2(70.0, 0.0));
    let limit = w.data.enemy(EnemyKind::Lantern).blaze.unwrap().limit;
    let (mut most, mut lit) = (0, 0);
    for _ in 0..1800 {
        let before = w.blood.blazes.len();
        w.step(&NONE);
        w.player.hp = w.player.max_hp;
        lit += w.blood.blazes.len().saturating_sub(before);
        most = most.max(w.blood.blazes.len());
    }
    assert!((1..=limit).contains(&most) && lit >= 4, "{most} {lit}");
}

/// Galhada a `gap` pixels à esquerda do jogador.
fn stag(blocks: &[(usize, usize, char)], gap: f32) -> World {
    let mut w = room(blocks);
    put(&mut w, EnemyKind::Stag, at(20, 15) - vec2(gap, 0.0));
    w
}

#[test]
fn the_stag_charges_and_is_dazed_by_trees() {
    let mut w = stag(&column(23, 'T'), 100.0);
    wait_for(&mut w, warned);
    assert_eq!(foe(&w).stag_move(), Some(StagMove::Charge));
    assert!(foe(&w).charge_dir().is_some());
    w.player.pos = at(20, 23);
    wait_for(&mut w, |w| foe(w).stunned() || matches!(foe(w).state, EnemyState::Recover { .. }));
    assert!(foe(&w).crashed());
    let mut w = stag(&[], 100.0);
    assert_eq!(hurts(&wait_for(&mut w, |w| matches!(foe(w).state, EnemyState::Recover { .. }))), 1);
    assert!(!foe(&w).stunned());
}

#[test]
fn every_third_attack_is_roots_around_the_player() {
    let mut w = stag(&[], 90.0);
    let mut moves = Vec::new();
    for _ in 0..3 {
        wait_for(&mut w, warned);
        moves.push(foe(&w).stag_move().unwrap());
        if moves.len() < 3 {
            wait_for(&mut w, |w| matches!(foe(w).state, EnemyState::Recover { .. }));
            wait_for(&mut w, |w| foe(w).state == EnemyState::Chase);
            w.enemies[0].pos = at(20, 15) - vec2(90.0, 0.0);
            w.player.pos = at(20, 15);
            w.player.action = Action::Free;
            w.player.hp = w.player.max_hp;
        }
    }
    assert_eq!(moves, [StagMove::Charge, StagMove::Charge, StagMove::Roots]);
    assert!(foe(&w).tricking() && foe(&w).charge_dir().is_none());
    run(&mut w, NONE, 40);
    wait_for(&mut w, |w| w.blood.thorns.iter().any(|t| t.kind == Burst::Root));
    let roots: Vec<_> = w.blood.thorns.iter().filter(|t| t.kind == Burst::Root).copied().collect();
    assert_eq!(roots.len(), 5);
    assert!(roots.iter().all(|t| t.wait > 30 && t.up == 0), "o chão avisa antes");
    assert_eq!(roots.iter().filter(|t| t.pos == w.player.pos).count(), 1);
    w.player.action = Action::Free;
    let stay = w.clone();
    assert_eq!(hurts(&run(&mut w, NONE, 60)), 1, "parado embaixo, dói");
    let mut out = stay;
    let mut events = Vec::new();
    for _ in 0..90 {
        let input = leave_circles(&out).unwrap_or(NONE);
        events.extend(out.step(&input));
    }
    assert_eq!(hurts(&events), 0, "quem sai dos círculos não se fere");
}

#[test]
fn the_stag_kicks_whoever_stays_behind_it() {
    let rest = |w: &mut World| {
        w.enemies[0].dir = vec2(1.0, 0.0);
        w.enemies[0].state = EnemyState::Recover { left: 300 };
    };
    let mut w = stag(&[], 24.0);
    rest(&mut w);
    let front = w.clone();
    w.player.pos = foe(&w).pos - vec2(24.0, 0.0);
    wait_for(&mut w, |w| foe(w).stag_move() == Some(StagMove::Kick));
    assert_eq!(foe(&w).dir, vec2(1.0, 0.0));
    assert!(foe(&w).charge_dir().is_none());
    let events = run(&mut w, NONE, 60);
    assert_eq!(hurts(&events), 1);
    // Na frente ele não dá coice.
    let mut w = front;
    run(&mut w, NONE, 120);
    assert_eq!(foe(&w).stag_move(), None);
}

#[test]
fn nothing_holds_or_drags_the_stag() {
    let mut w = stag(&[], 90.0);
    w.step(&NONE);
    assert!(foe(&w).elite() && foe(&w).scale() == 1.0);
    assert!(EnemyKind::Stag.elite() && !EnemyKind::Stag.boss());
    assert!(!EnemyKind::Boar.elite() && !EnemyKind::BoneArcher.elite() && !EnemyKind::Lantern.elite());
}

/// Galhada na clareira dele, com o jogador no nível 5 logo abaixo.
fn clearing(class: ClassId, seed: u64) -> World {
    let mut w = World::new_game(data(), all_lands(), class, seed);
    assert!(w.choose_starter(class.starters()[0]));
    cross(&mut w, Place::Heart);
    prepare(&mut w, 5, class.starters()[0]);
    if w.player.open_slots() >= 2 {
        assert!(w.player.put_skill(1, Some(SkillId::of_class(class)[1])));
    }
    w.enemies.retain(|e| e.kind == EnemyKind::Stag);
    let stag = foe(&w).pos;
    w.player.pos = stag + vec2(0.0, 80.0);
    assert!(!w.map.solid_at(w.player.pos));
    w
}

/// Vence? `None` se passar de cinco minutos.
fn duel(mut w: World, think: fn(&World) -> Input) -> Option<bool> {
    for _ in 0..5 * 60 * 60 {
        let input = think(&w);
        let events = w.step(&input);
        if events.contains(&Event::Died) {
            return Some(false);
        }
        if events.contains(&Event::DenOpened) {
            return Some(true);
        }
    }
    None
}

fn skills(w: &World) -> [bool; 3] {
    [w.player.can_cast(0, &w.data), w.player.can_cast(1, &w.data), false]
}

fn ranged(w: &World) -> bool {
    matches!(w.player.sword(), Some(SwordId::FimDeTarde | SwordId::VelaDeOsso))
}

/// Sai da linha da investida, das raízes e das costas, e bate nas pausas.
fn careful(w: &World) -> Input {
    let Some(stag) = w.enemies.iter().find(|e| e.kind == EnemyKind::Stag) else {
        return NONE;
    };
    let to = stag.pos - w.player.pos;
    let free = matches!(w.player.action, Action::Free | Action::Attack(_));
    let go = |mv: Vec2| Input { mv: mv.normalized(), ..NONE };
    if let Some(input) = leave_circles(w) {
        return input;
    }
    let reach = if ranged(w) { 110.0 } else { 30.0 };
    let off = w.player.pos - stag.pos;
    let side = off - stag.dir * off.dot(stag.dir);
    let side = if side.length() < 1.0 { vec2(-stag.dir.y, stag.dir.x) } else { side };
    match (stag.stag_move(), stag.state) {
        (Some(StagMove::Charge), EnemyState::Windup { left }) => {
            if left <= 4 && side.length() < 24.0 && free {
                Input { dodge: true, ..go(side) }
            } else if side.length() < 36.0 {
                go(side)
            } else {
                NONE
            }
        }
        (Some(StagMove::Charge), _) if side.length() < 24.0 && off.dot(stag.dir) > 0.0 => go(side),
        (Some(StagMove::Kick), _) => go(off),
        (Some(StagMove::Roots), EnemyState::Windup { .. }) if to.length() > reach => go(to),
        // De costas para ele, contorna em vez de ficar.
        _ if to.length() < 40.0 && off.normalized().dot(stag.dir) < -0.3 => go(side),
        _ if to.length() < reach => Input {
            mv: to.normalized() * 0.01,
            light: true,
            skills: skills(w),
            ..NONE
        },
        _ => go(to),
    }
}

/// Só chega até o alcance e repete o ataque leve, como o robô afobado das lutas contra os chefes.
fn masher(w: &World) -> Input {
    let Some(stag) = w.enemies.iter().find(|e| e.kind == EnemyKind::Stag) else {
        return NONE;
    };
    let to = stag.pos - w.player.pos;
    let reach = if ranged(w) { 110.0 } else { 28.0 };
    let near = to.length() < reach;
    Input {
        mv: to.normalized() * if near { 0.01 } else { 1.0 },
        light: near,
        ..NONE
    }
}

#[test]
fn the_stag_falls_to_every_class_that_reads_it_and_not_to_mashing() {
    let fights: Vec<_> = ClassId::ALL
        .into_iter()
        .map(|class| {
            std::thread::spawn(move || {
                let wins = |think: fn(&World) -> Input| {
                    (1..=20).filter(|&s| duel(clearing(class, s), think) == Some(true)).count()
                };
                (class, wins(careful), wins(masher))
            })
        })
        .collect();
    let results: Vec<_> = fights.into_iter().map(|f| f.join().unwrap()).collect();
    for (class, careful, masher) in &results {
        println!("{class:?}: atento {careful}/20, só ataque {masher}/20");
    }
    for (class, careful, masher) in results {
        assert!(careful >= 14, "{class:?}: atento venceu só {careful}");
        assert!(masher <= 3, "{class:?}: só atacar venceu {masher}");
    }
}

#[test]
fn the_way_opens_with_the_stag_and_the_captain_holds_a_lair_in_the_ruins() {
    let mut w = inside(Place::Heart, ClassId::Ronin, 4);
    let lair = |w: &World| w.enemies.iter().filter(|e| e.den.is_some()).map(|e| e.kind).collect::<Vec<_>>();
    assert_eq!(lair(&w), [EnemyKind::Stag]);
    let stag = w.enemies.iter().find(|e| e.den.is_some()).unwrap();
    assert_eq!(w.data.foe(stag).level, 5);
    assert_eq!(w.data.foe(stag).name, "Galhada, o Cervo Antigo");
    w.enemies.iter_mut().find(|e| e.den.is_some()).unwrap().hp = 0.0;
    let events = w.step(&NONE);
    assert!(events.contains(&Event::WayOpened(Place::Outskirts)));
    assert!(w.flags.midway && w.flags.beaten(EnemyKind::Stag));
    assert_eq!(w.den(0), Den::Open);
    cross(&mut w, Place::Outskirts);
    assert_eq!(lair(&w), [EnemyKind::Skeleton]);
    let captain = w.enemies.iter().find(|e| e.den.is_some()).unwrap();
    assert_eq!((w.data.foe(captain).name.as_str(), w.data.foe(captain).level), ("Capitão dos Ossos", 6));
    assert!(w.map.first(Marker::Den(0)).is_some());
    assert_eq!(w.den(0), Den::Guarded);
    w.enemies.iter_mut().find(|e| e.den.is_some()).unwrap().hp = 0.0;
    w.step(&NONE);
    assert_eq!(w.den(0), Den::Open);
    assert!(use_marker(&mut w, Marker::Den(0)).contains(&Event::DenLooted));
    assert!(w.flags.lairs[5]);
    assert!(w.drops.iter().any(|d| matches!(&d.prize, laminas_core::loot::Prize::Gear(g) if g.level == 6)));
    cross(&mut w, Place::Village);
    cross(&mut w, Place::Outskirts);
    assert_eq!((lair(&w), w.den(0)), (vec![], Den::Looted));
}

/// Quem já tinha passado pelo Capitão no Coração da Floresta continua com a passagem e o ainda
/// encontra nas Ruínas de Fora.
#[test]
fn an_old_passage_stays_open_and_the_captain_waits_in_the_ruins() {
    let mut w = game(ClassId::Knight, 9);
    w.flags.midway = true;
    w.flags.lairs[4] = true;
    cross(&mut w, Place::Heart);
    assert!(!w.enemies.iter().any(|e| e.den.is_some()));
    assert_eq!(w.den(0), Den::Looted);
    cross(&mut w, Place::Outskirts);
    assert!(w.enemies.iter().any(|e| e.den.is_some() && e.kind == EnemyKind::Skeleton));
}

#[test]
fn a_lantern_over_water_leaves_its_loot_on_the_shore() {
    let mut blocks = column(16, '~');
    blocks.extend(column(17, '~'));
    for seed in 0..30 {
        let mut w = room(&blocks);
        for _ in 0..seed {
            w.roll_gear(laminas_core::workshop::Item::Weapon(SwordId::VentoRaso), laminas_core::loot::Rarity::Rare);
        }
        for _ in 0..20 {
            put(&mut w, EnemyKind::Lantern, at(16, 15));
        }
        for e in &mut w.enemies {
            e.hp = 0.0;
        }
        w.step(&NONE);
        assert!(!w.drops.is_empty());
        for d in &w.drops {
            assert!(w.map.reachable(w.player.pos, d.pos) && !w.map.solid_at(d.pos), "{:?}", d.pos);
        }
    }
}

#[test]
fn a_boar_never_leaves_the_warned_lane() {
    // Um muro que a investida em diagonal vai raspando.
    let mut w = room(&(5..35).map(|x| (x, 17, 'T')).collect::<Vec<_>>());
    w.player.pos = at(20, 16);
    put(&mut w, EnemyKind::Boar, at(15, 14));
    wait_for(&mut w, warned);
    let (from, dir) = (foe(&w).pos, foe(&w).charge_dir().unwrap());
    assert!(dir.y > 0.1, "a corrida vai de encontro ao muro");
    w.player.pos = at(20, 5);
    wait_for(&mut w, |w| {
        let gone = foe(w).pos - from;
        let aside = gone - dir * gone.dot(dir);
        assert!(!foe(w).attacking() || aside.length() < 6.0, "saiu {} da faixa", aside.length());
        !foe(w).attacking()
    });
    assert!(foe(&w).crashed(), "quem bate de lado também fica tonto");
}

/// Galhada olhando para a direita, já preparando o coice, com o jogador a `gap` pixels das costas.
fn kicking(gap: f32) -> World {
    let mut w = room(&[]);
    put(&mut w, EnemyKind::Stag, vec2(315.0, at(20, 15).y));
    w.enemies[0].dir = vec2(1.0, 0.0);
    w.enemies[0].state = EnemyState::Recover { left: 300 };
    w.player.pos = foe(&w).pos - vec2(gap, 0.0);
    wait_for(&mut w, |w| foe(w).stag_move() == Some(StagMove::Kick));
    w
}

#[test]
fn the_kick_pushes_away_and_stops_at_a_tree() {
    let mut w = kicking(29.0);
    let before = w.player.pos.x;
    assert_eq!(hurts(&run(&mut w, NONE, 45)), 1);
    assert!(w.player.pos.x < before - 4.0, "{} não se afastou de {before}", w.player.pos.x);

    // O jogador passa para trás de uma árvore depois do aviso.
    let mut w = kicking(29.0);
    w.map = room(&[(18, 15, 'T')]).map;
    assert_eq!(hurts(&run(&mut w, NONE, 45)), 0, "a árvore protege do coice");
}

#[test]
fn a_tree_shields_from_the_roots() {
    for (blocks, sprout) in [(vec![], true), (column(17, 'T'), false)] {
        let mut w = stag(&blocks, 90.0);
        w.enemies[0].dir = vec2(1.0, 0.0);
        let def = w.data.enemy(EnemyKind::Stag).clone();
        w.enemies[0].show_trick(&def);
        run(&mut w, NONE, ticks(0.95));
        let under = w.blood.thorns.iter().any(|t| (t.pos - w.player.pos).length() < 1.0);
        assert_eq!(under, sprout, "{blocks:?}");
    }
}
