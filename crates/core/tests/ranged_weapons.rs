//! Como o arco (Fim de Tarde) e o cajado (Vela de Osso) lutam, casa por casa da tabela "As armas".
//! As espadas são as redondas dos testes: o arco bate 8 e o cajado, 10.

mod common;

use common::*;
use laminas_core::branch::Branch;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::field::WaveKind;
use laminas_core::input::Input;
use laminas_core::lands::Lands;
use laminas_core::map::{Map, Marker};
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::player::{Action, Move, Phase};
use laminas_core::ranged::Flight;
use laminas_core::soul::{MAX_CANDLES, MAX_STRING};
use laminas_core::world::{Echo, Event, World};

const BOW: SwordId = SwordId::FimDeTarde;
const STAFF: SwordId = SwordId::VelaDeOsso;
const FULL: f32 = 100_000.0;
const HOLD: Input = HEAVY;

fn bow() -> World {
    arena(BOW)
}

fn staff() -> World {
    arena(STAFF)
}

/// Uma sala grande, com o jogador no meio, para medir alcances.
fn hall(sword: SwordId) -> World {
    let row = |fill: char| format!("#{}#", fill.to_string().repeat(38));
    let mut rows = vec!["#".repeat(40)];
    rows.extend((0..18).map(|_| row('.')));
    rows.push("#".repeat(40));
    in_map(sword, &rows.join("\n"), vec2(100.0, 160.0))
}

/// Uma partida em um mapa desenhado aqui, com a arma na mão.
fn in_map(sword: SwordId, map: &str, at: Vec2) -> World {
    let lands = Lands::from(Map::parse(map).unwrap());
    let mut w = World::new_game(data(), lands, ClassId::Ronin, 1);
    assert!(w.choose_starter(SwordId::VentoRaso));
    wield(&mut w, sword, laminas_core::loot::Rarity::Common);
    w.data = arena(sword).data;
    w.player.facing = Dir8::Right;
    w.player.pos = at;
    w.enemies.clear();
    w
}

fn taken(w: &World, n: usize) -> f32 {
    FULL - w.enemies[n].hp
}

fn crits(events: &[Event]) -> usize {
    let crit = |e: &&Event| matches!(e, Event::Hit { crit: true, .. });
    events.iter().filter(crit).count()
}

fn count(events: &[Event], wanted: &Event) -> usize {
    events.iter().filter(|e| *e == wanted).count()
}

/// Segura o pesado por `steps` passos, solta e espera.
fn draw_for(w: &mut World, steps: u32) -> Vec<Event> {
    let mut events = run(w, HOLD, steps);
    events.extend(run(w, NONE, 60));
    events
}

/// Quantos passos segurando até o brilho do arco abrir.
fn glint_after(w: &mut World) -> u32 {
    let mut probe = w.clone();
    (1..60)
        .find(|_| {
            probe.step(&HOLD);
            probe.player.glinting()
        })
        .expect("o arco não brilhou")
}

fn attack_of(w: &World) -> Option<(Move, Phase)> {
    match &w.player.action {
        Action::Attack(a) => Some((a.mv, a.phase())),
        _ => None,
    }
}

/// Anda o mundo até o leve `n` passar da preparação.
fn past_windup(w: &mut World, n: u8, events: &mut Vec<Event>) {
    for _ in 0..90 {
        if matches!(attack_of(w), Some((Move::Light(m), p)) if m == n && p != Phase::Windup) {
            return;
        }
        events.extend(w.step(&NONE));
    }
    panic!("o leve {n} não saiu: {:?}", w.player.action);
}

/// `lights` golpes leves e um toque no pesado.
fn combo(w: &mut World, lights: u8) -> Vec<Event> {
    let mut events = w.step(&LIGHT);
    for n in 1..lights {
        past_windup(w, n, &mut events);
        events.extend(w.step(&LIGHT));
    }
    past_windup(w, lights, &mut events);
    events.extend(w.step(&HEAVY));
    events.extend(run(w, NONE, 60));
    events
}

/// Um leve e a espera para ele voar até o fim.
fn shoot(w: &mut World) -> Vec<Event> {
    tap(w, LIGHT, 80)
}

fn swung(events: &[Event], mv: Move) -> bool {
    events.contains(&Event::Swung(mv))
}

// O arco.

#[test]
fn the_bow_light_is_a_short_quick_arrow_that_stops_at_the_first_target() {
    for (far, hit) in [(128.0, true), (150.0, false)] {
        let mut w = hall(BOW);
        let n = dummy(&mut w, vec2(far, 0.0));
        shoot(&mut w);
        assert_eq!(taken(&w, n) > 0.0, hit, "a {far} px");
        assert!(w.waves.is_empty());
    }
    let mut w = bow();
    let near = dummy(&mut w, vec2(40.0, 0.0));
    let far = dummy(&mut w, vec2(70.0, 0.0));
    let events = shoot(&mut w);
    assert_eq!((taken(&w, near), taken(&w, far)), (8.0, 0.0));
    assert_eq!(hits(&events), [8]);
    // Voa mais depressa que o orbe do cajado.
    let speed = |sword| {
        let mut w = hall(sword);
        run(&mut w, LIGHT, 1);
        run(&mut w, NONE, 12);
        let before = w.waves[0].pos;
        w.step(&NONE);
        (w.waves[0].pos - before).length()
    };
    assert!(speed(BOW) > 2.0 * speed(STAFF));
}

#[test]
fn the_third_light_of_the_bow_hits_harder() {
    // O Cavaleiro, que não ganha dano por acertar seguido como o Ronin.
    let mut w = arena_with(ClassId::Knight, BOW);
    dummy(&mut w, vec2(40.0, 0.0));
    let mut events = w.step(&LIGHT);
    for n in 1..3 {
        past_windup(&mut w, n, &mut events);
        events.extend(w.step(&LIGHT));
    }
    events.extend(run(&mut w, NONE, 80));
    assert_eq!(hits(&events), [8, 8, 12]);
}

#[test]
fn drawing_lets_the_archer_walk_but_slowly() {
    let mut w = hall(BOW);
    let start = w.player.pos;
    let walk = Input {
        mv: vec2(0.0, 1.0),
        ..NONE
    };
    run(&mut w, walk, 20);
    let free = w.player.pos.y - start.y;
    let start = w.player.pos;
    run(
        &mut w,
        Input {
            heavy: true,
            ..walk
        },
        20,
    );
    let drawing = w.player.pos.y - start.y;
    assert!(matches!(w.player.action, Action::Charge { .. }));
    assert!(
        drawing > free * 0.2 && drawing < free * 0.7,
        "{drawing} de {free}"
    );
    assert!(w.player.walking);
    assert!(w.player.draw().is_some_and(|d| d > 0.0 && d < 1.0));
    // O cajado carrega parado.
    let mut w = hall(STAFF);
    let start = w.player.pos;
    run(
        &mut w,
        Input {
            heavy: true,
            ..walk
        },
        20,
    );
    assert_eq!(w.player.pos, start);
}

#[test]
fn releasing_on_the_glint_is_a_critical_that_pierces() {
    let mut w = bow();
    let near = dummy(&mut w, vec2(40.0, 0.0));
    let far = dummy(&mut w, vec2(70.0, 0.0));
    let at = glint_after(&mut w);
    let events = draw_for(&mut w, at);
    assert_eq!(count(&events, &Event::Glint), 1);
    assert_eq!(crits(&events), 2, "{events:?}");
    // 8 × 1,8, dobrado pelo crítico.
    assert_eq!((taken(&w, near), taken(&w, far)), (29.0, 29.0));
}

#[test]
fn releasing_early_is_weaker_and_stops_at_the_first_target() {
    let mut w = bow();
    let near = dummy(&mut w, vec2(40.0, 0.0));
    let far = dummy(&mut w, vec2(70.0, 0.0));
    let events = draw_for(&mut w, 8);
    assert_eq!(crits(&events), 0);
    assert!(
        taken(&w, near) > 0.0 && taken(&w, near) < 14.0,
        "{}",
        taken(&w, near)
    );
    assert_eq!(taken(&w, far), 0.0);
    // Quanto mais puxada, mais forte.
    let mut longer = bow();
    let n = dummy(&mut longer, vec2(40.0, 0.0));
    draw_for(&mut longer, 20);
    assert!(taken(&longer, n) > taken(&w, near));
}

#[test]
fn holding_too_long_loses_the_glint() {
    let mut w = bow();
    let near = dummy(&mut w, vec2(40.0, 0.0));
    let far = dummy(&mut w, vec2(70.0, 0.0));
    let at = glint_after(&mut w);
    let events = draw_for(&mut w, at + 15);
    assert_eq!(crits(&events), 0, "{events:?}");
    assert_eq!((taken(&w, near), taken(&w, far)), (14.0, 0.0));
    // E segurando sempre, a flecha sai sozinha, sem brilho.
    let mut w = bow();
    let n = dummy(&mut w, vec2(40.0, 0.0));
    let events = run(&mut w, HOLD, 120);
    assert_eq!((crits(&events), taken(&w, n)), (0, 14.0));
}

#[test]
fn light_then_heavy_is_a_kick_that_pushes_away() {
    let mut w = bow();
    let n = dummy(&mut w, vec2(16.0, 0.0));
    let events = combo(&mut w, 1);
    assert!(swung(&events, Move::Branch(Branch::Kick)), "{events:?}");
    // O leve e o chute: nenhuma flecha a mais.
    assert_eq!(hits(&events).len(), 2);
    assert!(w.waves.is_empty());
    assert!(
        w.enemies[n].pos.x - w.player.pos.x > 40.0,
        "{:?}",
        w.enemies[n].pos
    );
}

#[test]
fn two_lights_then_heavy_shoot_three_arrows_in_a_fan() {
    let mut w = bow();
    let events = combo(&mut w, 2);
    assert!(swung(&events, Move::Branch(Branch::Fan)), "{events:?}");

    // Três alvos abertos em leque: cada um leva uma.
    let mut w = bow();
    let turn = |angle: f32| vec2(1.0, 0.0).turned(angle) * 90.0;
    let three = [-0.22, 0.0, 0.22].map(|a| dummy(&mut w, turn(a)));
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&LIGHT));
    past_windup(&mut w, 2, &mut events);
    for n in three {
        w.enemies[n].hp = FULL;
    }
    events.extend(w.step(&HEAVY));
    events.extend(run(&mut w, NONE, 80));
    let middle = three.map(|n| taken(&w, n));
    assert!(middle.iter().all(|&d| d > 0.0), "{middle:?}");
}

#[test]
fn the_fan_hits_each_target_only_once() {
    // Encostado, as três flechas tocam o mesmo alvo.
    let mut w = bow();
    let n = dummy(&mut w, vec2(12.0, 0.0));
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&LIGHT));
    past_windup(&mut w, 2, &mut events);
    run(&mut w, NONE, 2);
    w.enemies[n].hp = FULL;
    let mut events = w.step(&HEAVY);
    events.extend(run(&mut w, NONE, 80));
    assert_eq!(hits(&events).len(), 1, "{events:?}");
}

#[test]
fn the_bow_guard_hits_with_the_bow_and_pushes() {
    let mut w = bow();
    let n = dummy(&mut w, vec2(18.0, 0.0));
    let since = drain(&mut w);
    let before = w.player.stamina;
    let events = tap(&mut w, GUARD, 30);
    assert!(
        events.iter().any(|e| matches!(e, Event::Shoved { .. })),
        "{events:?}"
    );
    assert_eq!(hits(&events).len(), 1);
    assert!(
        w.enemies[n].pos.x - w.player.pos.x > 30.0,
        "{:?}",
        w.enemies[n].pos
    );
    assert!(
        w.player.stamina < before,
        "custa fôlego, para não virar muro"
    );
    assert_eq!(paid(&w, since), 0.0, "a defesa não devolve mana");

    // Sem fôlego, não sai.
    let mut w = bow();
    dummy(&mut w, vec2(18.0, 0.0));
    w.player.stamina = 5.0;
    assert!(hits(&tap(&mut w, GUARD, 3)).is_empty());
    assert_eq!(w.player.action, Action::Free);
}

#[test]
fn the_bow_guard_does_not_reduce_damage() {
    let hurt = |guard: bool| {
        let mut w = bow();
        striking_skeleton(&mut w, 1.0, 2);
        let input = if guard { GUARD } else { NONE };
        let events = run(&mut w, input, 3);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::Parried | Event::Blocked))
        );
        w.player.max_hp - w.player.hp
    };
    assert!(hurt(false) > 0.0);
    assert_eq!(hurt(true), hurt(false));
}

#[test]
fn arrows_in_a_row_speed_the_string_up_to_five_and_a_miss_resets_it() {
    let mut w = bow();
    let n = dummy(&mut w, vec2(40.0, 0.0));
    let light_total = |w: &World| {
        let mut probe = w.clone();
        probe.step(&LIGHT);
        match &probe.player.action {
            Action::Attack(a) => a.total,
            other => panic!("{other:?}"),
        }
    };
    let slow = light_total(&w);
    let slow_glint = glint_after(&mut w);
    for expected in 1..=7u8 {
        shoot(&mut w);
        assert_eq!(w.player.soul.string, expected.min(MAX_STRING));
    }
    assert_eq!(w.player.soul.filled(BOW), 1.0);
    assert!(light_total(&w) < slow);
    assert!(
        glint_after(&mut w) < slow_glint,
        "a corda também puxa mais rápido"
    );

    w.enemies[n].pos = w.player.pos + vec2(0.0, 60.0);
    shoot(&mut w);
    assert_eq!(w.player.soul.string, 0);
}

#[test]
fn the_fan_counts_as_one_arrow_for_the_string() {
    let mut w = bow();
    w.player.soul.string = 2;
    dummy(&mut w, vec2(60.0, 0.0));
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&LIGHT));
    past_windup(&mut w, 2, &mut events);
    run(&mut w, NONE, 12);
    assert_eq!(w.player.soul.string, 4);
    // Uma das três acerta: as outras duas erram sem zerar.
    tap(&mut w, HEAVY, 80);
    assert_eq!(w.player.soul.string, 5);
}

#[test]
fn the_bow_finisher_fills_the_string() {
    let mut w = bow();
    let n = dummy_of(&mut w, EnemyKind::Skeleton, vec2(30.0, 0.0));
    w.enemies[n].state = EnemyState::Stunned { left: 500 };
    let events = tap(&mut w, HEAVY, 60);
    assert!(events.iter().any(|e| matches!(e, Event::Finished { .. })));
    assert_eq!(w.player.soul.string, MAX_STRING);
}

/// Um leve da Vento Raso no alvo perto, e a troca para `sword`.
fn swap_into(sword: SwordId) -> (World, usize, usize) {
    let mut w = arena(SwordId::VentoRaso);
    w.player.owned.push(sword);
    w.player.equipped[1] = Some(sword);
    let near = dummy(&mut w, vec2(18.0, 0.0));
    run(&mut w, LIGHT, 1);
    run(&mut w, NONE, 12);
    let far = dummy(&mut w, vec2(60.0, 0.0));
    w.enemies[near].hp = FULL;
    tap(&mut w, SWAP, 60);
    (w, near, far)
}

#[test]
fn the_bow_enters_a_swap_with_a_piercing_arrow() {
    let (w, near, far) = swap_into(BOW);
    assert!(taken(&w, near) > 0.0 && taken(&w, far) > 0.0);
}

// A mira.

#[test]
fn the_arrow_goes_where_the_player_points_or_where_they_face() {
    let dir_of = |stick: Vec2| {
        let mut w = hall(BOW);
        w.step(&Input {
            mv: stick,
            light: true,
            ..NONE
        });
        run(&mut w, NONE, 7);
        w.waves[0].dir
    };
    // O analógico não precisa cair em uma das oito direções.
    let pointed = vec2(1.0, 0.35).normalized();
    assert!((dir_of(pointed) - pointed).length() < 0.01);
    assert!((dir_of(Vec2::ZERO) - vec2(1.0, 0.0)).length() < 0.01);
}

#[test]
fn the_aim_helps_at_most_twelve_degrees_and_never_bends_in_flight() {
    let shot = |degrees: f32| {
        let mut w = hall(BOW);
        let at = vec2(1.0, 0.0).turned(degrees.to_radians()) * 100.0;
        let n = dummy(&mut w, at);
        run(&mut w, LIGHT, 1);
        run(&mut w, NONE, 7);
        let dir = w.waves[0].dir;
        run(&mut w, NONE, 5);
        assert!(
            (w.waves[0].dir - dir).length() < 0.001,
            "a flecha não curva"
        );
        run(&mut w, NONE, 60);
        (dir.y.atan2(dir.x).to_degrees(), taken(&w, n) > 0.0)
    };
    let (turn, hit) = shot(10.0);
    assert!(hit && (turn - 10.0).abs() < 0.5, "{turn}");
    let (turn, _) = shot(-14.0);
    assert!((-12.05..=-11.0).contains(&turn), "{turn}");
    let (turn, hit) = shot(30.0);
    assert!(!hit && turn.abs() < 0.01, "{turn}");
}

#[test]
fn the_aim_does_not_help_toward_a_foe_behind_a_wall() {
    let map = "\
####################
#..................#
#..................#
#.......#..........#
#.......#..........#
#..................#
#..................#
####################";
    let mut w = in_map(BOW, map, vec2(40.0, 56.0));
    dummy(&mut w, vec2(120.0, 18.0));
    run(&mut w, LIGHT, 1);
    run(&mut w, NONE, 7);
    assert!((w.waves[0].dir - vec2(1.0, 0.0)).length() < 0.001);
}

// O cajado.

#[test]
fn the_staff_light_is_a_slow_orb_that_turns_a_little() {
    for (far, hit) in [(145.0, true), (170.0, false)] {
        let mut w = hall(STAFF);
        let n = dummy(&mut w, vec2(far, 0.0));
        tap(&mut w, LIGHT, 100);
        assert_eq!(taken(&w, n) > 0.0, hit, "a {far} px");
    }
    // Fora do alcance da ajuda de mira, o orbe vai se chegando.
    let mut w = hall(STAFF);
    let n = dummy(&mut w, vec2(1.0, 0.0).turned(0.45) * 100.0);
    run(&mut w, LIGHT, 1);
    run(&mut w, NONE, 10);
    let first = w.waves[0].dir;
    w.step(&NONE);
    let turned = w.waves[0].dir.dot(first).min(1.0).acos();
    assert!(turned > 0.0 && turned < 0.05, "{turned}");
    run(&mut w, NONE, 90);
    assert!(taken(&w, n) > 0.0);
    // Mas não dá meia volta para quem ficou atrás.
    let mut w = hall(STAFF);
    dummy(&mut w, vec2(-60.0, 0.0));
    run(&mut w, LIGHT, 1);
    run(&mut w, NONE, 40);
    assert!((w.waves[0].dir - vec2(1.0, 0.0)).length() < 0.001);
}

#[test]
fn holding_the_heavy_charges_a_big_orb_that_explodes_on_the_first_target() {
    let mut w = hall(STAFF);
    let first = dummy(&mut w, vec2(60.0, 0.0));
    let beside = dummy(&mut w, vec2(66.0, 22.0));
    let away = dummy(&mut w, vec2(130.0, 0.0));
    let mut events = run(&mut w, HOLD, 45);
    assert_eq!(
        count(&events, &Event::Charged(3)),
        1,
        "avisa quando a carga enche"
    );
    assert!(w.waves.is_empty(), "nada sai enquanto carrega");
    w.step(&NONE);
    w.step(&NONE);
    assert_eq!(w.waves[0].flight(), Some(Flight::Blast));
    assert!(w.waves[0].radius() > 6.0);
    events.extend(run(&mut w, NONE, 80));
    let blasts = events
        .iter()
        .filter(|e| matches!(e, Event::Blast { .. }))
        .count();
    assert_eq!(blasts, 1);
    // 10 × 4.
    assert_eq!(
        [first, beside, away].map(|n| taken(&w, n)),
        [40.0, 40.0, 0.0]
    );

    // Solto cedo, sai mais fraco.
    let mut w = hall(STAFF);
    let n = dummy(&mut w, vec2(60.0, 0.0));
    draw_for(&mut w, 1);
    run(&mut w, NONE, 60);
    assert!(
        taken(&w, n) >= 10.0 && taken(&w, n) < 40.0,
        "{}",
        taken(&w, n)
    );
}

#[test]
fn the_big_orb_explodes_at_the_end_of_its_way() {
    let mut w = hall(STAFF);
    run(&mut w, HOLD, 45);
    run(&mut w, NONE, 10);
    assert!(!w.waves.is_empty());
    // Fora do caminho, mas ao lado de onde o orbe acaba. Surge depois, para não puxar a mira.
    let n = dummy(&mut w, vec2(150.0, 33.0));
    let events = run(&mut w, NONE, 90);
    let blast = events.iter().find_map(|e| match e {
        Event::Blast { pos, .. } => Some(*pos),
        _ => None,
    });
    assert!((blast.expect("não explodiu") - w.player.pos).x > 140.0);
    assert!(taken(&w, n) > 0.0);
}

#[test]
fn light_then_heavy_leaves_an_orb_circling_for_two_seconds() {
    let mut w = hall(STAFF);
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&HEAVY));
    for _ in 0..60 {
        events.extend(w.step(&NONE));
        if w.waves
            .iter()
            .any(|wave| matches!(wave.flight(), Some(Flight::Orbit { .. })))
        {
            break;
        }
    }
    let orbit = |w: &World| {
        let mut all = w.waves.iter();
        all.find(|wave| matches!(wave.flight(), Some(Flight::Orbit { .. })))
            .map(|wave| wave.pos)
    };
    assert!(orbit(&w).is_some(), "o orbe parado não saiu");
    let Some(Flight::Orbit { center, .. }) = w.waves.last().unwrap().flight() else {
        panic!("sem centro");
    };
    let at = center - w.player.pos;
    let since = drain(&mut w);
    let n = dummy(&mut w, at);
    let mut lived = 1;
    let mut events = Vec::new();
    while orbit(&w).is_some() {
        events.extend(w.step(&NONE));
        lived += 1;
        assert!(lived < 200);
        if let Some(at) = orbit(&w) {
            assert!((at - center).length() < 20.0, "fica parado, girando");
        }
    }
    assert!((115..=125).contains(&lived), "{lived}");
    // Acerta de meio em meio segundo quem fica ali, e devolve mana uma vez só.
    assert!((3..=4).contains(&hits(&events).len()), "{events:?}");
    assert_eq!(taken(&w, n), 5.0 * hits(&events).len() as f32);
    assert_eq!(paid(&w, since), 1.0);
    assert_eq!(w.player.soul.candles, 1);
}

#[test]
fn two_lights_then_heavy_is_a_wave_around() {
    let mut w = hall(STAFF);
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&LIGHT));
    past_windup(&mut w, 2, &mut events);
    run(&mut w, NONE, 2);
    // Em volta, inclusive atrás.
    w.waves.clear();
    let around = [
        vec2(34.0, 0.0),
        vec2(-34.0, 0.0),
        vec2(0.0, 34.0),
        vec2(0.0, -34.0),
    ]
    .map(|at| dummy(&mut w, at));
    let far = dummy(&mut w, vec2(0.0, 90.0));
    let mut events = w.step(&HEAVY);
    events.extend(run(&mut w, NONE, 60));
    assert!(swung(&events, Move::Branch(Branch::Nova)), "{events:?}");
    assert!(events.iter().any(|e| matches!(e, Event::Blast { .. })));
    assert!(
        around.iter().all(|&n| taken(&w, n) > 0.0),
        "{:?}",
        around.map(|n| taken(&w, n))
    );
    assert_eq!(taken(&w, far), 0.0);
}

#[test]
fn the_staff_guard_is_a_barrier_that_drains_stamina() {
    let mut w = staff();
    assert!(!w.player.barrier());
    run(&mut w, GUARD, 30);
    assert!(w.player.barrier());
    assert!(w.player.stamina < 90.0, "{}", w.player.stamina);
    // Segura um golpe, deixando passar o que o cajado não segura.
    striking_skeleton(&mut w, 1.0, 2);
    let events = run(&mut w, GUARD, 4);
    assert!(events.contains(&Event::Blocked), "{events:?}");
    let taken = w.player.max_hp - w.player.hp;
    assert!(taken > 0.0 && taken < 12.0, "{taken}");
    w.enemies.clear();
    // É curta: o fôlego acaba e ela cai, mesmo segurando.
    let mut down = false;
    for _ in 0..240 {
        w.step(&GUARD);
        down |= !w.player.barrier();
    }
    assert!(down);
    // Soltar desfaz na hora.
    let mut w = staff();
    run(&mut w, GUARD, 10);
    w.step(&NONE);
    assert_eq!(w.player.action, Action::Free);
}

#[test]
fn orbs_that_hit_light_candles_and_three_free_the_heavy() {
    let mut w = staff();
    let n = dummy(&mut w, vec2(40.0, 0.0));
    for candles in 1..=MAX_CANDLES {
        assert_eq!(w.player.soul.candles, candles - 1);
        tap(&mut w, LIGHT, 90);
    }
    assert_eq!(w.player.soul.candles, MAX_CANDLES);
    assert_eq!(w.player.soul.filled(STAFF), 1.0);
    w.enemies[n].hp = FULL;
    w.player.streak = 0;
    w.step(&HEAVY);
    assert!(
        matches!(w.player.action, Action::Attack(_)),
        "{:?}",
        w.player.action
    );
    assert_eq!(w.player.soul.candles, 0);
    run(&mut w, NONE, 90);
    assert_eq!(taken(&w, n), 40.0, "com a força da carga cheia");
    assert_eq!(
        w.player.soul.candles, 0,
        "quem gasta as velas não acende outra"
    );

    // Com as três, até o toque no meio do combo solta o orbe grande.
    let mut w = staff();
    dummy(&mut w, vec2(40.0, 0.0));
    w.player.soul.candles = MAX_CANDLES;
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&HEAVY));
    events.extend(run(&mut w, NONE, 90));
    assert!(swung(&events, Move::Heavy), "{events:?}");

    // Errar não acende nada.
    let mut w = staff();
    tap(&mut w, LIGHT, 100);
    assert_eq!(w.player.soul.candles, 0);
}

#[test]
fn the_staff_finisher_lights_the_candles() {
    let mut w = staff();
    let n = dummy_of(&mut w, EnemyKind::Skeleton, vec2(30.0, 0.0));
    w.enemies[n].state = EnemyState::Stunned { left: 500 };
    let events = tap(&mut w, HEAVY, 60);
    assert!(events.iter().any(|e| matches!(e, Event::Finished { .. })));
    assert_eq!(w.player.soul.candles, MAX_CANDLES);
}

#[test]
fn the_staff_enters_a_swap_with_an_orb_that_explodes() {
    let (w, near, _) = swap_into(STAFF);
    assert!(taken(&w, near) > 0.0);
}

// Os dois.

const WALL: &str = "\
####################
#..................#
#..................#
#.........#........#
#.........#........#
#.........#........#
#.........#........#
#.........#........#
#..................#
#..................#
#..................#
####################";

/// Um leve, um pesado carregado e um leve, cada um até o fim.
fn volley(w: &mut World) -> Vec<Event> {
    let mut events = shoot(w);
    events.extend(draw_for(w, 33));
    events.extend(run(w, NONE, 60));
    events
}

#[test]
fn arrows_stop_at_walls_and_raised_shields() {
    for sword in [BOW, STAFF] {
        let mut w = in_map(sword, WALL, vec2(120.0, 88.0));
        let behind = dummy(&mut w, vec2(90.0, 0.0));
        let events = volley(&mut w);
        assert_eq!(taken(&w, behind), 0.0, "{sword:?} atravessou a parede");
        let broken = |e: &&Event| matches!(e, Event::ShotBroken { .. });
        assert!(events.iter().any(|e| broken(&e)), "{sword:?}");

        // Um escudo erguido segura o leve e o pesado, mesmo o que não é de ferro, e quem vem atrás.
        for kind in [EnemyKind::Skeleton, EnemyKind::Warden] {
            let mut w = arena(sword);
            let guard = dummy_of(&mut w, kind, vec2(50.0, 0.0));
            let back = dummy(&mut w, vec2(90.0, 0.0));
            let mut events = Vec::new();
            for (input, held) in [(LIGHT, 1), (HOLD, 33)] {
                for step in 0..120 {
                    let e = &mut w.enemies[guard];
                    (e.guarding, e.dir) = (true, vec2(-1.0, 0.0));
                    events.extend(w.step(if step < held { &input } else { &NONE }));
                }
            }
            let blocked = |e: &Event| matches!(e, Event::EnemyBlocked { .. });
            assert!(events.iter().any(blocked), "{sword:?} {kind:?}");
            assert_eq!(taken(&w, guard), 0.0, "{sword:?} {kind:?}");
            if sword == BOW {
                assert_eq!(taken(&w, back), 0.0, "{sword:?} passou do escudo");
            }
        }
        // Pelas costas, o escudo não serve.
        let mut w = arena(sword);
        let n = dummy_of(&mut w, EnemyKind::Skeleton, vec2(50.0, 0.0));
        (w.enemies[n].guarding, w.enemies[n].dir) = (true, vec2(1.0, 0.0));
        w.step(&LIGHT);
        run(&mut w, NONE, 90);
        assert!(taken(&w, n) > 0.0, "{sword:?}");
    }
}

#[test]
fn shots_stop_at_a_boss_that_cannot_be_hurt() {
    for sword in [BOW, STAFF] {
        let mut w = arena(sword);
        let boss = dummy_of(&mut w, EnemyKind::Bragar, vec2(60.0, 0.0));
        let back = dummy(&mut w, vec2(100.0, 0.0));
        w.enemies[boss].submerged = true;
        shoot(&mut w);
        assert_eq!((taken(&w, boss), taken(&w, back)), (0.0, 0.0), "{sword:?}");
        // Um inimigo comum no ar, a flecha passa por baixo.
        let mut w = arena(sword);
        let slime = dummy(&mut w, vec2(50.0, 0.0));
        let back = dummy(&mut w, vec2(90.0, 0.0));
        w.enemies[slime].submerged = true;
        shoot(&mut w);
        assert_eq!(taken(&w, slime), 0.0);
        assert!(taken(&w, back) > 0.0, "{sword:?}");
    }
}

#[test]
fn arrows_work_at_any_distance() {
    for sword in [BOW, STAFF] {
        // Em cima, encostado, e até um pouco atrás de onde se mira.
        for at in [
            vec2(0.0, 0.0),
            vec2(6.0, 0.0),
            vec2(11.0, 0.0),
            vec2(-9.0, 0.0),
            vec2(0.0, 10.0),
        ] {
            let mut w = arena(sword);
            let n = dummy(&mut w, at);
            w.step(&LIGHT);
            run(&mut w, NONE, 90);
            assert!(taken(&w, n) > 0.0, "{sword:?} em {at:?}");
        }
        // Colado na parede, virado para ela, com o alvo entre os dois.
        let mut w = in_map(sword, WALL, vec2(154.0, 88.0));
        let n = dummy(&mut w, vec2(2.0, 0.0));
        w.step(&LIGHT);
        run(&mut w, NONE, 90);
        assert!(taken(&w, n) > 0.0, "{sword:?} colado na parede");
        // E o mais perto no caminho é o que leva, esteja em que ordem estiver.
        let mut w = arena(sword);
        let far = dummy(&mut w, vec2(17.0, 0.0));
        let near = dummy(&mut w, vec2(13.0, 0.0));
        w.step(&LIGHT);
        run(&mut w, NONE, 90);
        assert!(taken(&w, near) > 0.0 && taken(&w, far) == 0.0, "{sword:?}");
    }
}

/// Um disparo já no ar.
fn in_flight(sword: SwordId) -> (World, usize) {
    let mut w = hall(sword);
    let n = dummy(&mut w, vec2(110.0, 0.0));
    w.step(&LIGHT);
    for _ in 0..30 {
        if !w.waves.is_empty() {
            return (w, n);
        }
        w.step(&NONE);
    }
    panic!("nada saiu");
}

#[test]
fn shots_survive_a_swap_and_vanish_on_travel() {
    for (sword, hit) in [(BOW, 8.0), (STAFF, 10.0)] {
        let (mut w, n) = in_flight(sword);
        assert!(w.player.equip(0, SwordId::VentoRaso));
        run(&mut w, NONE, 90);
        assert_eq!(taken(&w, n), hit, "{sword:?}: com a força com que saiu");

        let mut w = inside(laminas_core::lands::Place::Forest, ClassId::Ronin, 1);
        wield(&mut w, sword, laminas_core::loot::Rarity::Common);
        w.step(&LIGHT);
        run(&mut w, NONE, 10);
        assert!(!w.waves.is_empty(), "{sword:?}");
        w.travel(laminas_core::lands::Place::Village, &mut Vec::new());
        assert!(w.waves.is_empty(), "{sword:?} não viaja");

        let (mut w, n) = in_flight(sword);
        w.player.hp = 1.0;
        striking_skeleton(&mut w, -1.0, 1);
        let events = run(&mut w, NONE, 2);
        assert!(events.contains(&Event::Died), "{events:?}");
        assert!(w.waves.is_empty(), "{sword:?}: cai junto com quem atirou");
        run(&mut w, NONE, 60);
        assert_eq!(taken(&w, n), 0.0);
    }
}

#[test]
fn ranged_hits_give_mana_once_per_attack() {
    // Uma vez por ataque, acerte quantos acertar.
    let mut w = bow();
    let three = [40.0, 60.0, 80.0].map(|x| dummy(&mut w, vec2(x, 0.0)));
    let at = glint_after(&mut w);
    let since = drain(&mut w);
    draw_for(&mut w, at);
    assert!(three.iter().all(|&n| taken(&w, n) > 0.0));
    assert_eq!(paid(&w, since), 1.0);
    shoot(&mut w);
    assert_eq!(paid(&w, since), 2.0);

    let mut w = staff();
    let two = [vec2(40.0, 0.0), vec2(46.0, 14.0)].map(|at| dummy(&mut w, at));
    let since = drain(&mut w);
    draw_for(&mut w, 45);
    run(&mut w, NONE, 60);
    assert!(two.iter().all(|&n| taken(&w, n) > 0.0));
    assert_eq!(paid(&w, since), 1.0);

    // Cada leve devolve o seu.
    for sword in [BOW, STAFF] {
        let mut w = arena(sword);
        dummy(&mut w, vec2(40.0, 0.0));
        let since = drain(&mut w);
        for _ in 0..6 {
            tap(&mut w, LIGHT, 90);
        }
        assert_eq!(paid(&w, since), 6.0, "{sword:?}");
    }
    // O chute e a onda também contam uma vez.
    let mut w = staff();
    let around = [vec2(34.0, 0.0), vec2(-34.0, 0.0), vec2(0.0, 34.0)];
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&LIGHT));
    past_windup(&mut w, 2, &mut events);
    run(&mut w, NONE, 2);
    w.waves.clear();
    for at in around {
        dummy(&mut w, at);
    }
    let since = drain(&mut w);
    tap(&mut w, HEAVY, 60);
    assert_eq!(paid(&w, since), 1.0);
}

#[test]
fn arrows_fly_over_water() {
    let map = "\
####################
#..................#
#..................#
#....~~~...........#
#....~~~...........#
#....~~~...........#
#..................#
####################";
    for sword in [BOW, STAFF] {
        let mut w = in_map(sword, map, vec2(40.0, 72.0));
        let n = dummy(&mut w, vec2(120.0, 0.0));
        shoot(&mut w);
        assert!(taken(&w, n) > 0.0, "{sword:?} passa por cima da água");
    }
}

#[test]
fn arrows_cut_the_lotus_of_the_nest() {
    for sword in [BOW, STAFF] {
        let mut w = inside(laminas_core::lands::Place::Nest, ClassId::Ronin, 1);
        wield(&mut w, sword, laminas_core::loot::Rarity::Common);
        w.enemies.clear();
        let flower = w.map.find(Marker::Lotus)[0];
        let from = [
            vec2(1.0, 0.0),
            vec2(-1.0, 0.0),
            vec2(0.0, 1.0),
            vec2(0.0, -1.0),
        ]
        .into_iter()
        .find(|d| w.map.clear(flower + *d * 60.0, flower) && !w.map.solid_at(flower + *d * 60.0))
        .expect("nenhum lado livre");
        w.player.pos = flower + from * 60.0;
        w.player.facing = Dir8::from_vec(from * -1.0).unwrap();
        w.player.venom = 0.5;
        let events = tap(&mut w, LIGHT, 60);
        assert!(
            events.iter().any(|e| matches!(e, Event::LotusCut { .. })),
            "{sword:?}"
        );
        assert_eq!(w.player.venom, 0.0);
    }
}

#[test]
fn the_shots_of_a_realm_piece_leave_the_mark_of_the_realm() {
    use laminas_core::lands::Realm;
    use laminas_core::loot::Rarity;
    use laminas_core::workshop::Item;
    for sword in [BOW, STAFF] {
        let mut w = arena(SwordId::VentoRaso);
        let mut gear = w.roll_gear(Item::Weapon(sword), Rarity::Common);
        (gear.affixes, gear.effect, gear.origin) = (Vec::new(), None, Some(Realm::Forge));
        gear.level = Realm::Forge.level();
        let piece = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.player.equip_gear(0, piece));
        dummy(&mut w, vec2(40.0, 0.0));
        let mut events = draw_for(&mut w, 30);
        events.extend(run(&mut w, NONE, 90));
        let ember = |e: &Event| {
            matches!(
                e,
                Event::Echo {
                    echo: Echo::Ember,
                    ..
                }
            )
        };
        assert!(events.iter().any(ember), "{sword:?}");
    }
}

#[test]
fn shooting_from_a_point_of_the_stick_never_moves_the_archer() {
    for sword in [BOW, STAFF] {
        let mut w = arena(sword);
        let start = w.player.pos;
        w.step(&Input {
            mv: vec2(0.0, 1.0),
            light: true,
            ..NONE
        });
        run(&mut w, NONE, 40);
        assert_eq!(w.player.pos, start, "{sword:?}");
        assert_eq!(w.player.facing, Dir8::Down);
    }
}

#[test]
fn an_arrow_never_hits_the_same_target_twice() {
    let mut w = bow();
    let n = dummy(&mut w, vec2(30.0, 0.0));
    let at = glint_after(&mut w);
    let events = draw_for(&mut w, at);
    assert_eq!(hits(&events).len(), 1, "{events:?}");
    assert!(taken(&w, n) > 0.0);
    assert!(w.waves.iter().all(|wave| wave.kind != WaveKind::Arrow));
}

#[test]
fn a_shot_spends_the_edge_of_a_perfect_dodge_on_every_hit() {
    // O orbe parado acerta várias vezes: um fio ganho no meio vale em um acerto só.
    let mut w = arena_with(ClassId::Knight, STAFF);
    let mut events = w.step(&LIGHT);
    past_windup(&mut w, 1, &mut events);
    events.extend(w.step(&HEAVY));
    for _ in 0..60 {
        w.step(&NONE);
        if w.waves
            .iter()
            .any(|wave| matches!(wave.flight(), Some(Flight::Orbit { .. })))
        {
            break;
        }
    }
    let Some(Flight::Orbit { center, .. }) = w.waves.last().and_then(|wave| wave.flight()) else {
        panic!("sem orbe parado");
    };
    let at = center - w.player.pos;
    dummy(&mut w, at);
    let mut first = Vec::new();
    while hits(&first).is_empty() {
        first.extend(w.step(&NONE));
    }
    assert_eq!(hits(&first), [5]);
    w.player.focus = 120;
    let dealt = hits(&run(&mut w, NONE, 90));
    assert!(
        dealt.len() >= 2 && dealt[0] == 8 && dealt[1..].iter().all(|&d| d == 5),
        "{dealt:?}"
    );
}

#[test]
fn the_big_orb_explodes_on_a_wall_without_reaching_behind_it() {
    let mut w = in_map(STAFF, WALL, vec2(100.0, 88.0));
    let before = dummy(&mut w, vec2(52.0, 26.0));
    let behind = dummy(&mut w, vec2(84.0, 0.0));
    run(&mut w, HOLD, 45);
    let events = run(&mut w, NONE, 90);
    assert!(
        events.iter().any(|e| matches!(e, Event::Blast { .. })),
        "{events:?}"
    );
    assert!(taken(&w, before) > 0.0);
    assert_eq!(taken(&w, behind), 0.0);
}

#[test]
fn a_drawn_heavy_still_lights_the_fuse() {
    use laminas_core::modifier::ModId;
    use laminas_core::skill::SkillId;
    for sword in [BOW, STAFF] {
        let mut w = arena(sword);
        equip_skill(&mut w, SkillId::Roda);
        mana_for(&mut w, 1);
        w.player.loadout.mods.push(ModId::Pavio);
        assert!(w.fit(0, ModId::Pavio));
        tap(&mut w, SKILL, 60);
        assert!(w.fuse_mark().is_some(), "{sword:?}");
        let events = draw_for(&mut w, 8);
        assert!(
            events.iter().any(|e| matches!(e, Event::FuseFired(_))),
            "{sword:?}"
        );
    }
}

#[test]
fn the_barrier_holds_until_the_last_breath_and_never_stands_empty() {
    let mut w = staff();
    w.step(&GUARD);
    w.player.stamina = 10.0;
    w.step(&GUARD);
    striking_skeleton(&mut w, 1.0, 1);
    let events = run(&mut w, GUARD, 3);
    assert!(events.contains(&Event::Blocked), "{events:?}");
    for _ in 0..240 {
        w.step(&GUARD);
        let up = matches!(w.player.action, Action::Guard { .. });
        assert_eq!(up, w.player.barrier());
    }
}
