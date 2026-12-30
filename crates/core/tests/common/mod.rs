#![allow(dead_code)]

pub mod plans;

use laminas_core::areas::Pieces;
use laminas_core::blades::Blade;
use laminas_core::boss::{Boss, BossMove};
use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::ground::Focus;
use laminas_core::input::Input;
use laminas_core::lands::{Lands, Place};
use laminas_core::loot::{Prize, Rarity};
use laminas_core::map::{Map, Marker};
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::Action;
use laminas_core::skill::SkillId;
use laminas_core::tree::ATTACK_FIRST;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// As classes que os robôs já sabem jogar. As quatro novas entram na tarefa de equilíbrio.
pub const PLAYED: [ClassId; 3] = [ClassId::Ronin, ClassId::Knight, ClassId::Berserker];

pub const NONE: Input = Input {
    mv: Vec2::ZERO,
    light: false,
    heavy: false,
    skills: [false; 3],
    flasks: [false; 2],
    dodge: false,
    guard: false,
    swap: false,
    interact: false,
    interact_held: false,
};
pub const LIGHT: Input = Input {
    light: true,
    ..NONE
};
pub const HEAVY: Input = Input {
    heavy: true,
    ..NONE
};
pub const GUARD: Input = Input {
    guard: true,
    ..NONE
};
pub const SWAP: Input = Input { swap: true, ..NONE };
pub const SKILL: Input = Input {
    skills: [true, false, false],
    ..NONE
};
pub const INTERACT: Input = Input {
    interact: true,
    ..NONE
};
pub const DODGE_RIGHT: Input = Input {
    mv: vec2(1.0, 0.0),
    dodge: true,
    ..NONE
};

/// Os números do jogo.
pub fn data() -> GameData {
    with_swords(include_str!("../../../../data/swords.ron"))
}

/// Os números do jogo, com as espadas redondas dos testes de regras.
fn round() -> GameData {
    with_swords(include_str!("swords.ron"))
}

/// Os números do jogo com esta tabela de armas.
pub fn with_swords(swords: &str) -> GameData {
    GameData::parse(
        swords,
        include_str!("../../../../data/classes.ron"),
        include_str!("../../../../data/enemies.ron"),
        include_str!("../../../../data/boss.ron"),
        include_str!("../../../../data/akane.ron"),
        include_str!("../../../../data/murasaki.ron"),
        include_str!("../../../../data/loot.ron"),
        include_str!("../../../../data/skills.ron"),
    )
    .unwrap()
}

/// Arena vazia, com o jogador olhando para a direita.
pub fn arena_with(class: ClassId, sword: SwordId) -> World {
    let mut w = World::arena(round(), class, sword, 1);
    w.player.facing = Dir8::Right;
    w
}

pub fn arena(sword: SwordId) -> World {
    arena_with(ClassId::Ronin, sword)
}

pub fn equip_skill(w: &mut World, skill: SkillId) {
    if !w.player.knows(skill) {
        w.player.loadout.taught.push(skill);
    }
    assert!(w.player.put_skill(0, Some(skill)));
}

pub fn equip_sword_skill(w: &mut World) {
    let skill = SkillId::taught_by(w.player.sword().unwrap());
    equip_skill(w, skill);
}

/// Mana para exatamente `casts` usos da skill do primeiro espaço.
pub fn mana_for(w: &mut World, casts: u32) {
    let skill = w.player.loadout.slots[0].expect("falta a skill do primeiro espaço");
    w.player.mana = w.data.skill(skill).cost * casts as f32;
}

/// Confere a mana, com a folga das frações de cada passo.
pub fn mana_is(w: &World, want: f32) {
    let mana = w.player.mana;
    assert!((mana - want).abs() < 0.01, "mana {mana}, e não {want}");
}

/// O que volta sozinho em tantos passos. É o que sobra quando a mana acabou no começo do mundo.
pub fn regen(steps: u64) -> f32 {
    steps as f32 * laminas_core::mana::MANA_PER_S / 60.0
}

/// Esvazia a reserva para contar o que os golpes dão a partir daqui.
pub fn drain(w: &mut World) -> u64 {
    w.player.mana = 0.0;
    w.steps
}

/// Quantos ataques da arma na mão devolveram mana desde `drain`.
pub fn paid(w: &World, since: u64) -> f32 {
    let light = w.data.sword(w.player.sword().unwrap()).light_s;
    let gain = w.player.mana - regen(w.steps - since);
    (gain / (laminas_core::mana::MANA_PER_LIGHT_S * light) * 100.0).round() / 100.0
}

pub fn with_skill(skill: SkillId) -> World {
    let mut w = arena(SwordId::VentoRaso);
    equip_skill(&mut w, skill);
    mana_for(&mut w, 1);
    w
}

pub fn with_modifier(skill: SkillId, id: ModId) -> World {
    let mut w = with_skill(skill);
    w.player.loadout.mods.push(id);
    assert!(w.fit(0, id));
    w
}

/// Um alvo que não reage nem cai, a `offset` do jogador. Devolve o índice dele.
pub fn dummy(w: &mut World, offset: Vec2) -> usize {
    dummy_of(w, EnemyKind::Slime, offset)
}

pub fn dummy_of(w: &mut World, kind: EnemyKind, offset: Vec2) -> usize {
    w.spawn(kind, w.player.pos + offset);
    let e = w.enemies.last_mut().unwrap();
    e.hp = 100_000.0;
    e.posture = 100_000.0;
    e.state = EnemyState::Recover { left: 100_000 };
    w.enemies.len() - 1
}

/// Um esqueleto (24 de dano) cujo golpe encosta no jogador daqui a `delay` passos.
pub fn striking_skeleton(w: &mut World, side: f32, delay: u32) {
    w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(9.0 * side, 0.0));
    let e = w.enemies.last_mut().unwrap();
    e.dir = vec2(-side, 0.0);
    e.state = match delay {
        0 | 1 => EnemyState::Strike { left: 3 },
        _ => EnemyState::Windup { left: delay - 1 },
    };
}

pub fn run(w: &mut World, input: Input, steps: u32) -> Vec<Event> {
    (0..steps).flat_map(|_| w.step(&input)).collect()
}

/// As armas que caíram nestes acontecimentos.
pub fn armed(events: &[Event]) -> Vec<Blade> {
    let blades = events.iter().filter_map(|e| match e {
        Event::Taken {
            item: Item::Weapon(id),
            rarity,
            ..
        } => Some(Blade {
            id: *id,
            rarity: *rarity,
        }),
        _ => None,
    });
    blades.collect()
}

/// A arma garantida do chefe, que vem no baú dele.
pub fn prize(events: &[Event]) -> Vec<Blade> {
    let weapons = events.iter().filter_map(|e| match e {
        Event::Treasure(t) => match t.rewards[0].item {
            Item::Weapon(id) => Some(Blade {
                id,
                rarity: t.rewards[0].rarity,
            }),
            Item::Amulet(_) | Item::Wear(..) => None,
        },
        _ => None,
    });
    weapons.collect()
}

/// Nível em que cada arma tem o dano da tabela original.
pub fn reference_level(id: SwordId) -> u32 {
    match id {
        SwordId::LuaPartida => 8,
        SwordId::EspinhoDaRainha => 18,
        _ => id.realm().map_or(1, |r| r.level()),
    }
}

/// Guarda uma peça e a deixa em uso no primeiro espaço.
pub fn wield(w: &mut World, id: SwordId, rarity: Rarity) {
    let mut events = Vec::new();
    let piece = w.roll_at(Item::Weapon(id), rarity, None, reference_level(id));
    w.collect_gear(piece, &mut events);
    let gear = events.iter().find_map(|e| match e {
        Event::Taken { gear, .. } => Some(*gear),
        _ => None,
    });
    assert!(w.player.equip_gear(0, gear.unwrap()));
}

/// Deixa o jogador no nível, com esta arma rara e dominada, e os pontos da árvore entre ataque e vida.
pub fn prepare(w: &mut World, level: u32, id: SwordId) {
    w.data = data();
    wield(w, id, Rarity::Rare);
    while w.player.level < level {
        w.player.gain_xp(20);
    }
    use laminas_core::gear::AffixKind::*;
    // O robô experimenta a árvore conforme a classe. O Cavaleiro ganha postura
    // contra Akane e prefere proteção contra a serpente. O Berserker troca
    // velocidade por recuperação de fôlego depois do primeiro castelo.
    for i in 0..w.player.points {
        let cycle: &[&[_]] = match w.player.class {
            ClassId::Ronin if i >= 19 => &[&[Life], &[Breath]],
            ClassId::Knight if level > 20 => &[&[Edge], &[Life], &[Guard], &[Life]],
            ClassId::Knight if i < 9 => &[&[Guard], &[Edge], &[Life]],
            ClassId::Knight if i < 19 => &[&[Edge], &[Area, Weight], &[Edge], &[Life], &[Area, Weight]],
            ClassId::Berserker if i < 9 => &[&[Life], &[Edge], &[Haste]],
            ClassId::Berserker if i < 19 => &[&[Haste], &[Rhythm], &[Weight], &[Edge]],
            ClassId::Berserker => &[&[Edge], &[Edge], &[Life], &[Rhythm]],
            ClassId::Assassin => &[&[Edge], &[Life, Guard]],
            ClassId::Archer if i < 9 => &[&[Edge, Weight], &[Life]],
            ClassId::Archer if i < 19 => &[&[Edge], &[Edge], &[Life]],
            ClassId::Archer => &[&[Life], &[Stride]],
            ClassId::Mage if i < 9 => &[&[Edge]],
            ClassId::Mage if (9..19).contains(&i) => &[&[Edge], &[Life], &[Skill]],
            ClassId::Mage => &[&[Life], &[Mana]],
            ClassId::Monk => &[&[Edge, Weight], &[Life, Guard]],
            _ => &[&[Edge], &[Life]],
        };
        assert!(w.grow_towards(cycle[i as usize % cycle.len()]));
    }
    w.player.gain_sword_xp(id, 1000);
    assert!(w.player.put_skill(0, Some(SkillId::taught_by(id))));
    w.player.hp = w.player.max_hp;
}

/// Gasta `points` pontos em ataque na árvore, como se gastava em Força.
pub fn attack_points(w: &mut World, points: u32) {
    let spare = w.player.points;
    w.player.points = points;
    while w.grow_towards(&ATTACK_FIRST) {}
    w.player.points = spare;
}

/// Um toque no comando e depois mãos soltas.
pub fn tap(w: &mut World, input: Input, rest: u32) -> Vec<Event> {
    let mut events = w.step(&input);
    events.extend(run(w, NONE, rest));
    events
}

pub fn hits(events: &[Event]) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Hit { amount, .. } => Some(*amount),
            _ => None,
        })
        .collect()
}

pub fn hurts(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::PlayerHurt { .. }))
        .count()
}

pub fn village() -> Map {
    Map::parse(include_str!("../../../../data/village.txt")).unwrap()
}

fn pieces() -> Pieces {
    Pieces::parse(include_str!("../../../../data/pieces.txt")).unwrap()
}

pub fn map_of(place: Place) -> Map {
    if place.area_level().is_some() {
        pieces().draw(place, 1)
    } else {
        all_lands().map(place).unwrap().clone()
    }
}

/// Todos os lugares do jogo.
pub fn all_lands() -> Lands {
    Lands::new(vec![
        (Place::Village, village()),
        (Place::Crimson, Map::parse(include_str!("../../../../data/crimson.txt")).unwrap()),
        (Place::Swamp, Map::parse(include_str!("../../../../data/swamp.txt")).unwrap()),
        (Place::Forge, Map::parse(include_str!("../../../../data/forge.txt")).unwrap()),
        (Place::Palace, Map::parse(include_str!("../../../../data/palace.txt")).unwrap()),
        (Place::Nest, Map::parse(include_str!("../../../../data/nest.txt")).unwrap()),
    ], pieces())
}

/// Os lugares do jogo, com este no lugar de um deles.
pub fn lands_with(place: Place, map: Map) -> Lands {
    let pick = |to: Place| if to == place { map.clone() } else { map_of(to) };
    Lands::from(Place::ALL.map(pick))
}

pub fn den_places() -> impl Iterator<Item = Place> {
    use Place::*;
    [Edge, Howling, Heart, Graveyard, Foundry, Crimson, Swamp].into_iter()
}

pub fn band_places() -> impl Iterator<Item = Place> {
    Place::AREAS.into_iter().chain([Place::Crimson, Place::Swamp])
}

pub fn bands(place: Place) -> std::ops::Range<u8> {
    0..if place.area_level().is_some() && place != Place::Foundry { 3 } else { 4 }
}

/// Uma partida nova na vila, já com a katana.
pub fn game(class: ClassId, seed: u64) -> World {
    let mut w = World::new_game(round(), all_lands(), class, seed);
    assert!(w.choose_starter(SwordId::VentoRaso));
    w
}

/// Uma partida nova em que o jogador já está em um mundo ou castelo, na porta de entrada.
pub fn inside(place: Place, class: ClassId, seed: u64) -> World {
    let mut w = World::new_game(round(), all_lands(), class, seed);
    assert!(w.choose_starter(SwordId::VentoRaso));
    cross(&mut w, place);
    w
}

/// Próxima porta da trilha. Entre duas áreas, evita o atalho pela vila para manter o mapa.
pub fn next_stop(from: Place, to: Place) -> Place {
    use Place::*;
    if from.castle() { return from.outside() }
    if from == Village { return to.world() }
    if from == to.outside() { return to }
    if from.area_level().is_none() { return Village }
    let goal = if to.castle() { to.outside() } else { to };
    if goal.area_level().is_none() { return from.doors()[0] }
    if from.doors().contains(&goal) { return goal }
    match from {
        Edge => Thicket,
        Thicket if goal != Edge => Grove,
        Grove if matches!(goal, Edge | Thicket | Howling) => Thicket,
        Grove => Heart,
        Heart if goal.world() == Outskirts => Outskirts,
        Outskirts if goal.world() == Edge => Heart,
        Outskirts => Road,
        _ => from.doors()[0],
    }
}

/// Passa pelas portas até chegar a um lugar, sem andar. As que a história fecha não seguram.
pub fn cross(w: &mut World, to: Place) {
    for _ in 0..Place::ALL.len() {
        if w.place == to { return }
        let next = next_stop(w.place, to);
        w.map.open_all();
        w.player.pos = w.map.first(Marker::Exit(next)).unwrap();
        w.step(&NONE);
    }
    panic!("não chegou a {to:?} a partir de {:?}", w.place);
}

/// Derruba uma onda atrás da outra até a provação acabar.
pub fn beat_trial(w: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..1200 {
        if w.trial.is_none() {
            return events;
        }
        for foe in &mut w.enemies {
            if foe.state != EnemyState::Idle {
                foe.hp = 0.0;
            }
        }
        events.extend(w.step(&NONE));
    }
    panic!("a provação não acabou: {:?}", w.trial);
}

/// Leva o jogador ao mundo onde este marcador está, se ele não estiver no de agora.
pub fn go_to(w: &mut World, marker: Marker) {
    if w.map.first(marker).is_none() {
        let lands = all_lands();
        let has = |place: &Place| {
            lands.map(*place).is_some_and(|map| map.first(marker).is_some()) || place.must().contains(&marker)
        };
        let place = Place::ALL.into_iter().find(has);
        cross(
            w,
            place.unwrap_or_else(|| panic!("nenhum mapa tem {marker:?}")),
        );
    }
}

/// Põe o jogador logo abaixo de um marcador, no mundo dele, e aperta interagir.
pub fn use_marker(w: &mut World, marker: Marker) -> Vec<Event> {
    go_to(w, marker);
    w.player.pos = w.map.find(marker)[0] + vec2(0.0, 16.0);
    w.step(&INTERACT)
}

pub fn walk_left() -> Input {
    Input {
        mv: vec2(-1.0, 0.0),
        ..NONE
    }
}

/// Anda para fora dos círculos de espinhos, se estiver em um.
pub fn leave_circles(w: &World) -> Option<Input> {
    let danger = |at: Vec2| {
        let circles = w.blood.thorns.iter().filter(|t| t.wait > 0);
        circles
            .map(|t| t.radius + 7.0 - (t.pos - at).length())
            .fold(0.0, f32::max)
    };
    let here = w.player.pos;
    if danger(here) <= 0.0 {
        return None;
    }
    let ways = (0..16).map(|n| vec2(1.0, 0.0).turned(n as f32 * std::f32::consts::TAU / 16.0));
    // O caminho livre mais curto, medido em passos de 4 pixels.
    let cost = |way: &Vec2| {
        (1..14)
            .find(|n| danger(here + *way * (*n as f32 * 4.0)) <= 0.0)
            .filter(|n| !w.map.solid_at(here + *way * (*n as f32 * 4.0 + 6.0)))
            .unwrap_or(99)
    };
    ways.min_by_key(cost).map(|mv| Input { mv, ..NONE })
}

/// O caminho mais curto para fora do verde, se estiver nele.
pub fn leave_green(w: &World) -> Option<Input> {
    let here = w.player.pos;
    if !w.green_at(here) {
        return None;
    }
    let ways = (0..16).map(|n| vec2(1.0, 0.0).turned(n as f32 * std::f32::consts::TAU / 16.0));
    let cost = |way: &Vec2| {
        let mut steps = 1..24;
        let out = steps.find(|n| !w.green_at(here + *way * (*n as f32 * 5.0)));
        out.filter(|n| !w.map.solid_at(here + *way * (*n as f32 * 5.0)))
            .unwrap_or(99)
    };
    ways.min_by_key(cost).map(|mv| Input { mv, ..NONE })
}

/// O que faz contra Murasaki quem lê os avisos dela.
pub fn read_serpent(w: &World, her: &Enemy, boss: &Boss) -> Input {
    let here = w.player.pos;
    let free = matches!(w.player.action, Action::Free | Action::Attack(_));
    let go = |to: Vec2| Input {
        mv: to.normalized(),
        ..NONE
    };
    let dodge = |to: Vec2| Input {
        mv: to.normalized(),
        dodge: true,
        ..NONE
    };
    let hit = |to: Vec2| Input {
        mv: to.normalized() * 0.01,
        light: true,
        skills: [w.player.can_cast(0, &w.data), false, false],
        ..NONE
    };
    let to = her.pos - here;
    let warned = match her.state {
        EnemyState::Windup { left } => Some(left),
        EnemyState::Strike { .. } => Some(0),
        _ => None,
    };
    if let Some(n) = her.weak {
        let way = her.coils[n] - here;
        return if way.length() < 28.0 {
            hit(way)
        } else {
            go(way)
        };
    }
    if let Some(input) = leave_circles(w) {
        return input;
    }
    match (boss.move_, warned) {
        (BossMove::Bite, Some(left)) => {
            let off = here - her.pos;
            let side = off - her.dir * off.dot(her.dir);
            let away = if side.length() < 1.0 {
                vec2(-her.dir.y, her.dir.x)
            } else {
                side
            };
            return if left <= 2 && side.length() < 24.0 && free {
                dodge(away)
            } else {
                go(away)
            };
        }
        (BossMove::Tail, Some(left)) => {
            let pivot = her.coils[her.coils.len() - w.data.murasaki.tail_coils];
            let off = here - pivot;
            if off.length() < Boss::tail_reach(&w.data) + 14.0 {
                // Longe, sai andando. Dentro, esquiva por cima quando o rabo chega.
                let tip = *her.coils.last().unwrap() - pivot;
                let ahead = off.dot(tip) / tip.length().max(1.0);
                let gap = (off - tip.normalized() * ahead).length();
                return if left == 0 && free && ahead > 0.0 && gap < 34.0 {
                    dodge(pivot + tip.normalized() * ahead - here)
                } else {
                    go(off)
                };
            }
        }
        (BossMove::Burrow, Some(_)) if boss.part == 2 => {
            let off = here - her.mark;
            if off.length() < w.data.murasaki.burrow_radius + 10.0 {
                return go(if off == Vec2::ZERO {
                    vec2(1.0, 0.0)
                } else {
                    off
                });
            }
            return NONE;
        }
        (BossMove::Coil, Some(_)) => return go(her.mark - here),
        (BossMove::Breath, Some(left)) => {
            let off = here - her.pos;
            let def = &w.data.murasaki;
            if off.length() < def.breath_reach + 12.0 {
                // Esquiva por dentro do sopro quando ele chega. Antes, vai para o lado em que ele começa.
                let first = boss.breath_at(def, 0.0);
                let gap = off.normalized().dot(her.dir).clamp(-1.0, 1.0).acos();
                let side = vec2(-off.y, off.x).normalized();
                let toward = if side.dot(first) > 0.0 {
                    side
                } else {
                    side * -1.0
                };
                return match left {
                    0 if gap < def.breath_half + 0.30 && free => dodge(toward),
                    _ => go(toward),
                };
            }
        }
        _ => {}
    }
    if let Some(input) = leave_green(w) {
        return input;
    }
    if her.submerged {
        return NONE;
    }
    let near = to.length() < 30.0;
    match her.state {
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } if near => hit(to),
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } => go(to),
        // Enquanto ela passa, bate no corpo que estiver perto.
        _ => {
            let ways = her.coils.iter().map(|at| *at - here);
            let close = ways.min_by(|a, b| a.length().total_cmp(&b.length()));
            match close {
                Some(way) if way.length() < 30.0 => hit(way),
                _ => NONE,
            }
        }
    }
}

/// Vai até cada peça no chão daqui e a pega com um toque, como quem joga. Devolve o que aconteceu e
/// deixa o jogador onde estava.
pub fn pick_up(w: &mut World) -> Vec<Event> {
    let from = w.player.pos;
    let mut events = Vec::new();
    for _ in 0..40 {
        let mut pieces = w.drops.iter().filter(|d| matches!(d.prize, Prize::Gear(_)));
        let Some((id, at)) = pieces.next().map(|d| (d.id, d.pos)) else {
            w.player.pos = from;
            return events;
        };
        w.player.pos = at;
        for _ in 0..600 {
            if w.focus() == Some(Focus::Drop(id)) && w.player.action == Action::Free {
                break;
            }
            events.extend(w.step(&NONE));
            w.player.pos = at;
        }
        events.extend(w.step(&INTERACT));
    }
    panic!("não deu para pegar tudo: {:?}", w.drops);
}
