//! A régua das classes novas é o que as antigas fazem nas mesmas condições.

mod common;

use common::*;
use laminas_core::data::{ClassId::{self, *}, GameData, SwordId::{self, *}};
use laminas_core::gear::{Family, Slot};
use laminas_core::input::Input;
use laminas_core::lands::Realm;
use laminas_core::loot::Rarity;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, Move};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const NEW: [ClassId; 4] = [Assassin, Archer, Mage, Monk];
const WEAPONS: [SwordId; 5] = [DuasIrmas, CaminhoLongo, MaosVazias, FimDeTarde, VelaDeOsso];

fn piece(w: &mut World, sword: SwordId, origin: Option<Realm>, rarity: Rarity, level: u32) {
    let mut gear = w.roll_at(Item::Weapon(sword), rarity, origin, level);
    // A mesma peça, sem sorte no sorteio dos atributos.
    gear.affixes.clear();
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
}

/// O que um bom jogador aperta agora com esta espada.
fn play(w: &World, sword: SwordId) -> Input {
    // O Caminho Longo pede leve e pesado alternados, que é o que o ritmo dele premia.
    if sword == SwordId::CaminhoLongo {
        return repeat(w, 1);
    }
    let soul = &w.player.soul;
    let foe = &w.enemies[0];
    if let Action::Charge { t, .. } = w.player.action {
        let held = match sword {
            SwordId::QuebraMuro => 60,
            _ if soul.filled(sword) >= 1.0 && sword == SwordId::LuaPartida => 0,
            _ => 32,
        };
        return if t < held { HEAVY } else { NONE };
    }
    let strong = match sword {
        SwordId::Agulha => foe.stitches == 6,
        SwordId::LuaPartida => soul.moon == 3,
        SwordId::Juramento => soul.oath >= 45.0,
        SwordId::QuebraMuro => w.player.stamina > 60.0,
        // Só gasta mais vida depois de recuperar a que já gastou.
        SwordId::UltimaGota => soul.drops == 0,
        SwordId::Presa => foe.doses == 5,
        // Com as três velas, o orbe grande sai sem carregar.
        SwordId::VelaDeOsso => soul.candles == 3,
        _ => false,
    };
    if strong && w.player.stamina >= 25.0 && w.player.action == Action::Free {
        HEAVY
    } else if strong {
        NONE
    } else {
        LIGHT
    }
}

/// Repete `lights` golpes leves e um toque no pesado, enquanto houver fôlego.
fn repeat(w: &World, lights: u8) -> Input {
    match &w.player.action {
        Action::Charge { .. } => NONE,
        // O pesado só entra na fila se o toque começa depois da preparação.
        Action::Attack(a) if a.mv == Move::Light(lights) && w.player.stamina >= 25.0 => {
            if a.cut() > 0.8 { HEAVY } else { NONE }
        }
        _ if w.steps.is_multiple_of(2) => LIGHT,
        _ => NONE,
    }
}

fn weapon_dps(data: &GameData, sword: SwordId, origin: Option<Realm>, level: u32, lights: bool) -> f32 {
    measure_weapon(data, sword, origin, level, lights, None).0
}

fn measure_weapon(data: &GameData, sword: SwordId, origin: Option<Realm>, level: u32,
                  lights: bool, roll: Option<u64>) -> (f32, [i32; 3]) {
    let mut w = World::arena(data.clone(), Knight, sword, roll.unwrap_or(1));
    w.player.facing = Dir8::Right;
    let rarity = if level == 1 { Rarity::Common } else { Rarity::Rare };
    if roll.is_some() {
        let gear = w.roll_at(Item::Weapon(sword), rarity, origin, level);
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.player.equip_gear(0, id));
    } else {
        piece(&mut w, sword, origin, rarity, level);
    }
    let mut pulses = [0; 3];
    w.player.level = level;
    attack_points(&mut w, level / 2);
    if level > 1 {
        w.player.gain_sword_xp(sword, 1000);
    }
    dummy(&mut w, vec2(15.0, 0.0));
    let mut dealt = 0;
    for step in 0..30 * 60 {
        w.player.pos = w.map.center();
        w.player.impacts = 0;
        w.player.hp = w.player.max_hp;
        w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
        let guards = matches!(sword, EspinhoDaRainha | Juramento);
        if guards && step % 180 == 0 {
            w.player.action = Action::Free;
            striking_skeleton(&mut w, 1.0, 3);
        }
        let input = if guards && step % 180 < 6 {
            GUARD
        } else if lights {
            LIGHT
        } else {
            play(&w, sword)
        };
        for event in w.step(&input) {
            if let Event::Echo { id: 0, amount, echo, .. } = event {
                use laminas_core::world::Echo::*;
                match echo {
                    Ember => pulses[0] += amount,
                    Blood => pulses[1] += amount,
                    Venom => pulses[2] += amount,
                    _ => {}
                }
            }
            if let Event::Hit { id: 0, amount, .. } | Event::Echo { id: 0, amount, .. } = event {
                dealt += amount;
            }
        }
        w.enemies.truncate(1);
    }
    (dealt as f32 / 30.0, pulses)
}

#[test]
fn themes_deal_similar_damage_including_pulses() {
    let data = data();
    for level in [10, 20, 30] {
        for traveler in [true, false] {
            let means = Realm::ALL.map(|realm| {
                let mut effects = [0; 3];
                let swords = if traveler { WEAPONS.to_vec() } else {
                    SwordId::of(realm).filter(|s| !s.exclusive()).collect()
                };
                let mut total = 0.;
                for &s in &swords {
                    for seed in 1..=SEEDS {
                        let (dps, pulses) = measure_weapon(&data, s, traveler.then_some(realm),
                            level, false, Some(seed.into()));
                        total += dps;
                        for i in 0..3 { effects[i] += pulses[i]; }
                    }
                }
                // O Sangue cura por natureza. O sangramento vem dos atributos sorteados.
                let index = match realm { Realm::Forge => 0, Realm::Blood => 1, Realm::Venom => 2 };
                assert!(effects[index] > 0, "{realm:?} N{level} sem pulsos");
                total / (swords.len() as u32 * SEEDS) as f32
            });
            println!("N{level} viajante {traveler}, fogo, sangue e veneno: {means:.2?}");
            // No combate, cada tema fica a até 10% da média dos três.
            let average = means.iter().sum::<f32>() / means.len() as f32;
            assert!(means.iter().all(|&dps| (dps - average).abs() <= 0.10 * average),
                "N{level} viajante {traveler}: {means:?}");
        }
    }
}

#[test]
fn first_theme_drop_beats_the_smith_in_combat() {
    let data = data();
    for sword in WEAPONS {
        let smith = weapon_dps(&data, sword, None, 1, false);
        let themed = Realm::ALL.map(|r| weapon_dps(&data, sword, Some(r), 1, false));
        println!("{sword:?}: ferreiro {smith:.2}, temas {themed:.2?}");
        assert!(themed.iter().all(|&dps| dps > smith));
    }
}

fn tiers(ranged: bool) {
    let data = data();
    let mut wrong = Vec::new();
    for (level, realm) in [(1, None), (10, Some(Realm::Forge)), (20, Some(Realm::Blood)),
                           (30, Some(Realm::Venom)), (40, Some(Realm::Venom))] {
        let rivals: Vec<_> = match realm {
            None => SwordId::STARTERS.to_vec(),
            Some(r) => SwordId::of(r).collect(),
        };
        let rival = rivals.into_iter().chain(WEAPONS)
            .map(|s| (s, weapon_dps(&data, s, realm.filter(|_| s.traveler()), level, false)))
            .max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        for sword in WEAPONS {
            if matches!(sword, FimDeTarde | VelaDeOsso) != ranged {
                continue;
            }
            let dps = weapon_dps(&data, sword, realm, level, false);
            let ratio = dps / rival.1;
            let light = weapon_dps(&data, sword, realm, level, true);
            let row = format!("N{level} {sword:?} {dps:.2} / {rival:?} = {ratio:.3}, leves {:.3}", light / rival.1);
            println!("{row}");
            if if ranged { !(0.65..=0.75).contains(&ratio) } else { ratio < 0.85 } {
                wrong.push(row);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn melee_reaches_85_percent_of_its_tier() {
    tiers(false);
}

#[test]
fn ranged_is_near_70_percent_of_its_tier() {
    tiers(true);
}

use laminas_core::boon::Boon;
use laminas_core::boss::BossMove;
use laminas_core::data::EnemyKind::{self, Bragar, Akane, Murasaki};
use laminas_core::enemy::EnemyState::{Recover, Stunned, Windup, Strike};
use laminas_core::lands::Place;
use laminas_core::map::Marker;
use laminas_core::math::Vec2;
use laminas_core::skill::SkillId::{self, *};
use std::sync::OnceLock;

const SEEDS: u32 = 20;
/// Quanto o tamanho do trecho que brilha soma ao alcance.
const WEAK_REACH: f32 = 8.0;
const BOSSES: [EnemyKind; 3] = [Bragar, Akane, Murasaki];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Own,
    Equipped(u32),
    Equal,
    Weapon,
    Retreat,
}

fn ready(class: ClassId, kind: EnemyKind, sword: SwordId, mode: Mode, seed: u64) -> World {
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
    let origin = place.realm().filter(|_| sword.traveler());
    if let Mode::Equipped(target) = mode {
        if target > level {
            w.flags.bragar = true;
            w.flags.akane = true;
            w.flags.murasaki = target == 30;
            w.enemies.clear();
            assert!(use_marker(&mut w, marker).contains(&Event::Rematch));
            w.player.pos = w.map.first(marker).unwrap() + vec2(0.0, offset);
        }
        prepare(&mut w, target, sword);
        // Mesma arma e mesma família nas duas lutas. Só o nível e os sorteios mudam.
        let weapon = Item::Weapon(sword);
        let items = [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring]
            .map(|slot| Item::Wear(slot, Family::Wanderer));
        for item in std::iter::once(weapon).chain(items) {
            let gear = w.roll_at(item, Rarity::Rare, if item == weapon { origin } else { None }, target);
            assert!(gear.affixes.iter().all(|a| a.tier <= gear.top_tier()));
            let id = gear.id;
            w.collect_gear(gear, &mut Vec::new());
            if item == weapon {
                assert!(w.player.equip_gear(0, id));
            } else {
                assert!(w.wear(id));
            }
        }
        w.player.hp = w.player.max_hp;
        w.player.ward = w.player.max_ward;
    } else {
        prepare(&mut w, level, sword);
        piece(&mut w, sword, origin, Rarity::Rare, level);
    }
    w.player.loadout = Default::default();
    let skills = match mode {
        Mode::Own | Mode::Equipped(_) => SkillId::of_class(class),
        Mode::Equal => [Crescente, MilPontos],
        _ => return w,
    };
    for (slot, skill) in skills.into_iter().enumerate() {
        if !w.player.knows(skill) {
            w.player.loadout.taught.push(skill);
        }
        assert!(w.player.put_skill(slot, Some(skill)));
    }
    w
}

/// A leitura dos avisos de builds.rs, com o alcance de cada arma e a mira no corpo da serpente.
fn think(w: &World, kind: EnemyKind, sword: SwordId, mode: Mode) -> Input {
    let Some(her) = w.enemies.iter().find(|e| e.kind == kind) else { return NONE };
    let to = her.pos - w.player.pos;
    let dist = to.length();
    let dir = to.normalized();
    let ranged = matches!(sword, FimDeTarde | VelaDeOsso);
    if mode == Mode::Retreat {
        return if dist < 80.0 {
            Input { mv: dir * -1.0, ..NONE }
        } else {
            Input { mv: dir * 0.01, ..LIGHT }
        };
    }
    let hit = Input { mv: dir * 0.01, ..LIGHT };
    let reach = if ranged { 120.0 } else { w.data.sword(sword).reach + w.data.enemy(kind).size - 1.0 };
    let exposed = matches!(her.state, Recover { .. } | Stunned { .. });
    if kind == Murasaki {
        let Some(boss) = &w.boss else { return NONE };
        if let Some(n) = her.weak {
            // O trecho que brilha: cada arma bate dele à distância que alcança.
            let way = her.coils[n] - w.player.pos;
            let near = if ranged { 110.0 } else { w.data.sword(sword).reach + WEAK_REACH };
            return if way.length() < near {
                Input { mv: way.normalized() * 0.01, ..LIGHT }
            } else {
                Input { mv: way.normalized(), ..NONE }
            };
        }
        let mut input = read_serpent(w, her, boss);
        input.skills = [false; 3];
        if !ranged && !her.submerged && her.weak.is_none() && !input.dodge
            && (input == NONE || input.light || exposed) && !w.green_at(w.player.pos)
            && leave_circles(w).is_none()
        {
            if dist < reach { return hit; }
            if !input.light { return Input { mv: dir, ..NONE }; }
        }
        if ranged && !input.dodge && (input == NONE || input.light || exposed) && dist < reach && !her.submerged && her.weak.is_none()
            && !w.green_at(w.player.pos) && leave_circles(w).is_none()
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
    // A esquiva em direção ao chefe acaba perto dele. De longe, sai pela lateral.
    let dodge = Input { mv: if ranged && (dist > 60.0 || mode == Mode::Weapon) { aside } else { dir }, dodge: true, ..NONE };
    let go = |mv: Vec2| Input { mv, ..NONE };
    if kind == Akane && free && w.shots.iter().any(|s| (s.pos - w.player.pos).length() < 30.0) {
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
        Windup { .. } | Strike { .. } if dist > reach.min(if mode == Mode::Weapon { 100.0 } else { 55.0 }) => go(dir),
        Windup { .. } | Strike { .. } => go(aside),
        _ if kind == Bragar && dist < 40.0 && ranged => go(dir * -1.0),
        _ => NONE,
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Score {
    wins: u32,
    seconds: f32,
    dealt: u32,
    attacking: u32,
    bonuses: u32,
    casts: u32,
}

fn record(class: ClassId, kind: EnemyKind, sword: SwordId, mode: Mode) -> Score {
    let mut score = Score::default();
    for seed in 1..=SEEDS {
        let mut w = ready(class, kind, sword, mode, seed.into());
        let mut slot = 0;
        let cap = if kind == Murasaki { 6 } else { 5 };
        for step in 1..=cap * 3600 {
            let mut input = think(&w, kind, sword, mode);
            let p = &w.player;
            let distance = w.enemies.iter().find(|e| e.kind == kind)
                .map_or(0.0, |e| {
                    // Na serpente, conta o trecho do corpo mais próximo.
                    let parts = e.coils.iter().chain([&e.pos]);
                    parts.map(|&at| (at - p.pos).length()).fold(f32::INFINITY, f32::min)
                });
            let close = matches!(p.loadout.slots[slot], Some(PrisaoDeGelo | MilPontos | CemPunhos));
            let chosen = if close && distance > 40.0 { 0 } else { slot };
            let skill = p.loadout.slots[chosen];
            if input.light && mode != Mode::Retreat {
                if w.finishable().is_some() {
                    input.light = false;
                    input.heavy = w.steps.is_multiple_of(2);
                } else if p.can_cast(chosen, &w.data) {
                    input.skills[chosen] = true;
                } else if sword == VelaDeOsso && p.soul.candles == 3 && p.stamina >= 25.0 {
                    input.light = false;
                    input.heavy = p.action == Action::Free;
                }
            }
            let ready = p.rule_ready() || skill.is_some_and(|s| p.resonates(s));
            let opening = p.opening_left();
            score.attacking += u32::from(matches!(p.action, Action::Attack(_) | Action::Charge { .. }));
            let mut done = false;
            for e in w.step(&input) {
                match e {
                    Event::Skill(_) => {
                        score.bonuses += u32::from(ready);
                        score.casts += 1;
                        slot = 1 - chosen;
                    }
                    Event::Hit { amount, pos, .. } => {
                        score.dealt += amount as u32;
                        score.bonuses += u32::from(w.player.hawk_eye((pos - w.player.pos).length()) > 1.0);
                    }
                    Event::Echo { amount, .. } => score.dealt += amount as u32,
                    Event::BossDefeated | Event::AkaneDefeated | Event::MurasakiDefeated => {
                        score.wins += 1;
                        score.seconds += step as f32 / 60.0;
                        done = true;
                    }
                    Event::Died => done = true,
                    _ => {}
                }
            }
            score.bonuses += u32::from(opening > 1 && w.player.opening_left() == 0);
            if done { break; }
        }
    }
    score.seconds /= score.wins.max(1) as f32;
    println!("{kind:?} {mode:?} {class:?} {sword:?} {} {:.2}s {} bônus {} skills {}/{}",
        score.wins, score.seconds, score.bonuses, score.casts, score.dealt, score.attacking);
    score
}

fn melee(kind: EnemyKind, class: ClassId) -> SwordId {
    match class {
        Assassin => DuasIrmas,
        Monk => MaosVazias,
        Knight => match kind { Bragar => LancaDoPortao, Akane => HasteCarmesim, _ => CaudaLonga },
        Berserker => match kind { Bragar => Aticador, Akane => Podadeira, _ => Mandibula },
        _ => match kind { Bragar => FioDaForja, Akane => FerraoRubro, _ => LinguaBifida },
    }
}

#[test]
fn every_class_wins_with_levelled_drops_and_rematches_last_about_as_long() {
    let mut wrong = Vec::new();
    for class in ClassId::ALL {
        for kind in BOSSES {
            let sword = if NEW.contains(&class) { class.starters()[0] } else { melee(kind, class) };
            let mut first = None;
            for level in (data().enemy(kind).level..=30).step_by(10) {
                let score = record(class, kind, sword, Mode::Equipped(level));
                let ratio = score.seconds / *first.get_or_insert(score.seconds);
                if score.wins == 0 || !(0.75..=1.5).contains(&ratio) {
                    wrong.push(format!("{class:?} {kind:?} N{level}: {} vitórias, {ratio:.2} da primeira", score.wins));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn own() -> &'static [[Score; 7]; 3] {
    static SCORES: OnceLock<[[Score; 7]; 3]> = OnceLock::new();
    SCORES.get_or_init(|| {
        let runs = BOSSES.map(|kind| ClassId::ALL.map(|class| std::thread::spawn(move || {
            let sword = if NEW.contains(&class) { class.starters()[0] } else { melee(kind, class) };
            record(class, kind, sword, Mode::Own)
        })));
        runs.map(|row| row.map(|r| r.join().unwrap()))
    })
}

fn band(measure: fn(&Score) -> f32) {
    let mut wrong = Vec::new();
    for (kind, row) in BOSSES.into_iter().zip(own()) {
        let old = row[..3].iter().map(measure);
        let min = old.clone().fold(f32::INFINITY, f32::min) * 0.85;
        let max = old.fold(0.0, f32::max) * 1.15;
        assert!(min > 0.0);
        for (class, score) in NEW.into_iter().zip(&row[3..]) {
            let v = measure(score);
            if !(min..=max).contains(&v) {
                wrong.push(format!("{kind:?} {class:?} {v:.2} fora de {min:.2}..{max:.2}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn boss_times_are_within_fifteen_percent() {
    band(|s| s.seconds);
}

#[test]
fn boss_wins_are_within_fifteen_percent() {
    band(|s| s.wins as f32);
}

#[test]
fn archer_never_beats_the_melee_average() {
    for (kind, row) in BOSSES.into_iter().zip(own()) {
        let mean = row[..3].iter().map(|s| s.seconds).sum::<f32>() / 3.0;
        let archer = row[Archer as usize].seconds;
        assert!(archer >= mean, "{kind:?}: {archer} < {mean}");
    }
}

#[test]
fn backing_away_and_shooting_blindly_almost_always_loses() {
    let mut wrong = Vec::new();
    for kind in BOSSES {
        for sword in [FimDeTarde, VelaDeOsso] {
            let wins = record(Archer, kind, sword, Mode::Retreat).wins;
            if wins > 3 {
                wrong.push((kind, sword, wins));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Arco e cajado sozinhos, contra a arma própria, somando os três chefes. A Murasaki é tão grande que
/// quem atira quase não para de acertar, então nela a vantagem pode existir, mas tem um piso.
#[test]
fn ranged_weapons_alone_take_fifteen_percent_longer_for_non_archers() {
    let classes = ClassId::ALL.into_iter().filter(|&c| c != Archer);
    let runs: Vec<_> = classes.map(|class| std::thread::spawn(move || {
        let near = BOSSES.map(|kind| record(class, kind, melee(kind, class), Mode::Weapon));
        let mut wrong = Vec::new();
        for sword in [FimDeTarde, VelaDeOsso] {
            // O cajado é a arma do próprio Mago.
            if class == Mage && sword == VelaDeOsso { continue; }
            let far = BOSSES.map(|kind| record(class, kind, sword, Mode::Weapon));
            let sum = |row: &[Score; 3]| row.iter().map(|s| s.seconds).sum::<f32>();
            let part = sum(&far) / sum(&near);
            println!("Longe {class:?} {sword:?} {part:.2}");
            if part < 1.15 {
                wrong.push(format!("{class:?} {sword:?} {part:.2} no total"));
            }
            for ((kind, far), near) in BOSSES.into_iter().zip(&far).zip(&near) {
                assert!(near.wins > 0 && far.wins > 0, "{kind:?} {class:?} {sword:?}");
                if far.seconds < near.seconds * 0.85 {
                    wrong.push(format!("{kind:?} {class:?} {sword:?} {:.2}/{:.2}", far.seconds, near.seconds));
                }
            }
        }
        wrong
    })).collect();
    let wrong: Vec<_> = runs.into_iter().flat_map(|r| r.join().unwrap()).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn sustained_damage_with_the_same_gear_stays_between_the_old_classes() {
    // Mesmo arco e mesmas skills. Contamos o tempo dos ataques, sem as pausas entre avisos.
    let runs = ClassId::ALL.map(|class| std::thread::spawn(move || {
        let rows = BOSSES.map(|kind| record(class, kind, FimDeTarde, Mode::Equal));
        let total = rows.iter().map(|s| s.dealt).sum::<u32>();
        let time = rows.iter().map(|s| s.attacking).sum::<u32>();
        let bonuses = rows.iter().map(|s| s.bonuses).sum::<u32>();
        let dps = total as f32 * 60.0 / time as f32;
        println!("{class:?} DPS {dps:.2} bônus {bonuses}");
        if NEW.contains(&class) { assert!(bonuses > 0, "{class:?}"); }
        dps
    }));
    let scores = runs.map(|r| r.join().unwrap());
    let min = scores[..3].iter().copied().fold(f32::INFINITY, f32::min);
    let max = scores[..3].iter().copied().fold(0.0, f32::max);
    assert!(scores[3..].iter().all(|&d| (min..=max).contains(&d)), "{scores:?}");
}

use common::plans::{BUILDS, Build};
use laminas_core::modifier::ModId::{self, *};
use laminas_core::world::Echo;

#[derive(Debug)]
struct Style {
    distance: f32,
    casts_per_minute: f32,
    shares: [f32; 4],
}

fn style_of(data: &GameData, b: Build) -> Style {
    let mut w = World::arena(data.clone(), b.class, b.sword, 1);
    w.player.level = 14;
    w.flags.bragar = true;
    for (slot, &skill) in b.skills.iter().enumerate() {
        w.player.loadout.taught.push(skill);
        assert!(w.player.put_skill(slot, Some(skill)));
    }
    for &id in b.mods {
        w.player.loadout.mods.push(id);
        assert!(w.fit(0, id));
    }
    let home = vec2(200.0, w.map.center().y);
    let spots = [vec2(0.0, 0.0), vec2(14.0, -22.0), vec2(14.0, 22.0)];
    for spot in spots {
        let from = w.player.pos;
        dummy(&mut w, home + spot - from);
    }
    let mut far = 0.0;
    let mut damage = [0.0; 4];
    let mut casts = [0; 3];
    let mut next = 0;
    let mut dodged = false;
    let mut dodges = 0;
    for _ in 0..7200 {
        for (foe, spot) in w.enemies.iter_mut().zip(spots) {
            (foe.pos, foe.hp) = (home + spot, 1.0e9);
        }
        let to = home - w.player.pos;
        let near = to.length();
        far += near;
        let walk = |want: f32, act: Input| {
            let way = to.normalized();
            if near > want + 3.0 {
                Input { mv: way, ..NONE }
            } else if near < want - 6.0 {
                Input { mv: way * -1.0, ..NONE }
            } else {
                Input { mv: way * 0.01, ..act }
            }
        };
        let slot = next % b.skills.len();
        let skill = b.skills[slot];
        let input = if w.fuse_mark().is_some() {
            let jab = if w.steps.is_multiple_of(2) { HEAVY } else { NONE };
            walk(60.0, jab)
        } else if w.player.can_cast(slot, &w.data) {
            let mut act = NONE;
            act.skills[slot] = true;
            // A esquiva põe o Assassino ao alcance da marca. O Arqueiro espera na emboscada.
            if skill == ChuvaDeFlechas && b.class == Assassin && !dodged {
                Input { mv: to.normalized() * -1.0, dodge: true, ..NONE }
            } else {
                let want = match skill {
                    Kunai => 18.0,
                    PassoSombrio => 72.0,
                    ChuvaDeFlechas if b.class == Assassin => 100.0,
                    ChuvaDeFlechas => 120.0,
                    TiroRecuado => 60.0,
                    Risco => 80.0,
                    SerpenteViva => 136.0,
                    BolaDeFogo if b.mods.contains(&Leque) => 72.0,
                    BolaDeFogo | Crescente => 96.0,
                    MareRubra | LaminaRubra => 88.0,
                    PalmaDeVento => 44.0,
                    Machadada | Desafio => 60.0,
                    MilPontos | CemPunhos => 17.0,
                    _ => 28.0,
                };
                walk(want, act)
            }
        } else {
            let reach = match b.sword {
                FimDeTarde if b.class == Assassin => 42.0,
                FimDeTarde => 116.0,
                VelaDeOsso if b.class == Archer => 132.0,
                VelaDeOsso => 88.0,
                _ => data.sword(b.sword).reach * 0.8,
            };
            let act = if w.steps.is_multiple_of(2) { LIGHT } else { NONE };
            walk(reach, act)
        };
        for event in w.step(&input) {
            match event {
                Event::Dodged => {
                    dodged = true;
                    dodges += 1;
                }
                Event::Skill(id) => {
                    assert_eq!(id, skill);
                    casts[slot] += 1;
                    next += 1;
                    dodged = false;
                }
                Event::Hit { amount, .. } => damage[0] += amount as f32,
                Event::Echo { amount, echo, .. } => {
                    let index = match echo {
                        Echo::Ember => 1,
                        Echo::Venom => 2,
                        Echo::Blood => 3,
                        _ => 0,
                    };
                    damage[index] += amount as f32;
                }
                _ => {}
            }
        }
    }
    let total: f32 = damage.iter().sum();
    let style = Style {
        distance: far / 7200.0,
        casts_per_minute: next as f32 / 2.0,
        shares: damage.map(|d| d / total),
    };
    println!("{b:?} {style:.3?} {casts:?} esquivas {dodges}");
    assert!(total > 0.0 && casts[..b.skills.len()].iter().all(|&n| n > 0), "{b:?}");
    if b.class == Assassin && b.skills == [ChuvaDeFlechas] {
        assert!(dodges > 0);
    }
    for (id, share) in [Brasa, Peconha, Sangria].into_iter().zip(&style.shares[1..]) {
        if b.mods.contains(&id) {
            assert!(*share > 0.0, "{b:?}");
        }
    }
    style
}

/// Se algo que se vê jogando separa as duas.
fn differ(a: &Style, b: &Style) -> bool {
    let casts =
        a.casts_per_minute.max(b.casts_per_minute) / a.casts_per_minute.min(b.casts_per_minute);
    (a.distance - b.distance).abs() >= 12.0
        || casts >= 1.25
        || a.shares
            .iter()
            .zip(b.shares)
            .any(|(x, y)| (x - y).abs() >= 0.08)
}

#[test]
fn four_distinct_styles_per_new_class() {
    let data = data();
    let styles = BUILDS.map(|b| style_of(&data, b));
    let mut same = Vec::new();
    for class in NEW {
        let mine: Vec<_> = BUILDS.iter().zip(&styles).filter(|(b, _)| b.class == class).collect();
        assert_eq!(mine.len(), 4);
        assert!(mine.iter().any(|(b, _)| !class.kinds().contains(&data.sword(b.sword).kind)));
        for (i, &(a, first)) in mine.iter().enumerate() {
            for &(b, second) in &mine[i + 1..] {
                if !differ(first, second) {
                    same.push((a, b));
                }
            }
        }
    }
    assert!(same.is_empty(), "{same:?}");
}

use laminas_core::loadout::Fit;
use laminas_core::modifier::ModKind;
use laminas_core::gear::Effect;

type Cast = (SkillId, Fit);

#[derive(Debug, Clone)]
struct Candidate {
    class: ClassId,
    sword: SwordId,
    main: Cast,
    other: Option<Cast>,
    style: u8,
    dps: f32,
}

fn fits(skill: SkillId) -> Vec<Fit> {
    let of = |kind| {
        let mods = ModId::ALL.into_iter().filter(move |m| m.kind() == kind && m.fits(skill));
        std::iter::once(None).chain(mods.map(Some))
    };
    of(ModKind::Form)
        .flat_map(|form| of(ModKind::Effect).map(move |effect| Fit { form, effect }))
        .collect()
}

impl Candidate {
    fn measure(&mut self, data: &GameData, group: bool, seconds: u32) {
        let mut w = World::arena(data.clone(), self.class, self.sword, 1);
        // O mesmo dano do nível 14 com Força 1000, que saiu do jogo.
        w.player.level = 1034;
        w.flags.bragar = true;
        if self.sword.traveler() {
            piece(&mut w, self.sword, Some(Realm::Venom), Rarity::Common, 30);
        }
        let casts = std::iter::once(self.main).chain(self.other);
        for (slot, (skill, fit)) in casts.enumerate() {
            w.player.loadout.taught.push(skill);
            assert!(w.player.put_skill(slot, Some(skill)));
            w.player.loadout.fits[slot] = fit;
        }
        let far = self.class == Archer && matches!(self.sword, FimDeTarde | VelaDeOsso);
        let x = if far { 120.0 } else { 15.0 };
        let fan = [vec2(x, 0.0), vec2(x + 5.0, 12.0), vec2(x + 5.0, -12.0)];
        let spots = &fan[..if group { 3 } else { 1 }];
        for &spot in spots {
            dummy(&mut w, spot);
        }
        let mut dealt = 0i64;
        let mut slot = 0;
        for step in 0..seconds * 60 {
            w.player.pos = w.map.center();
            w.player.facing = Dir8::Right;
            w.player.hp = w.player.max_hp;
            for (foe, &spot) in w.enemies.iter_mut().zip(spots) {
                foe.pos = w.player.pos + spot;
                foe.hp = 1.0e9;
                // Na busca pelo pior caso, o Assassino consegue ficar atrás do alvo.
                foe.dir = vec2(1.0, 0.0);
            }
            let guards = matches!(self.sword, EspinhoDaRainha | Juramento);
            if guards && step % 180 == 0 {
                w.player.action = Action::Free;
                striking_skeleton(&mut w, 1.0, 3);
            }
            let mut input = if guards && step % 180 < 6 {
                GUARD
            } else if self.style == 0 {
                play(&w, self.sword)
            } else if self.style == 4 {
                LIGHT
            } else {
                repeat(&w, self.style)
            };
            let linked = matches!(&w.player.action, Action::Attack(a) if a.mv == Move::Skill(PassoCortante));
            if linked {
                input.skills = [true; 3];
            } else if w.player.can_cast(slot, &w.data) {
                input.skills[slot] = true;
            }
            for e in w.step(&input) {
                match e {
                    Event::Hit { id, amount, .. } | Event::Echo { id, amount, .. }
                        if (id as usize) < spots.len() => dealt += i64::from(amount),
                    Event::Skill(_) if !linked && self.other.is_some() => slot ^= 1,
                    _ => {}
                }
            }
            w.enemies.truncate(spots.len());
        }
        self.dps = dealt as f32 / seconds as f32;
    }
}

fn rank(rows: &mut [Candidate]) {
    rows.sort_by(|a, b| b.dps.total_cmp(&a.dps));
}

/// Primeiro todas as skills e encaixes. As melhores de cada arma disputam com os rodízios,
/// inclusive um combo curto para encher o Ki, e as finalistas repetem os 120 s de builds.rs.
fn search(data: &GameData, class: ClassId, sword: SwordId, group: bool) -> Vec<Candidate> {
    let mut all = Vec::new();
    let mut leaders = Vec::new();
    for skill in SkillId::ALL {
        if PLAYED.contains(&class) && skill.class().is_some_and(|c| NEW.contains(&c)) {
            continue;
        }
        let mut found = Vec::new();
        for fit in fits(skill) {
            let mut candidate = Candidate { class, sword, main: (skill, fit), other: None, style: 0, dps: 0.0 };
            candidate.measure(data, group, 10);
            found.push(candidate);
        }
        rank(&mut found);
        leaders.push(found[0].clone());
        all.extend(found);
    }
    rank(&mut leaders);
    for first in &leaders[..5] {
        for second in &leaders[..5] {
            if first.main.0 == second.main.0 { continue; }
            let (skill, mut fit) = second.main;
            if first.main.1.form == fit.form { fit.form = None; }
            if fit.form.is_some() || first.main.1.effect == fit.effect { fit.effect = None; }
            let mut pair = first.clone();
            pair.other = Some((skill, fit));
            pair.measure(data, group, 12);
            all.push(pair);
        }
    }
    rank(&mut all);
    let first: Vec<_> = all[..5].to_vec();
    for mut c in first {
        for style in 1..=4 {
            c.style = style;
            c.measure(data, group, 12);
            all.push(c.clone());
        }
    }
    rank(&mut all);
    let mut seen = Vec::new();
    all.retain(|c| {
        let key = (c.main, c.other);
        if seen.contains(&key) { return false; }
        seen.push(key);
        true
    });
    all.truncate(5);
    for c in &mut all {
        c.measure(data, group, 120);
    }
    all
}

#[test]
fn new_builds_stay_within_ten_percent_of_the_best() {
    for group in [false, true] {
        let runs = SwordId::ALL.map(|sword| std::thread::spawn(move || {
            let data = data();
            let mut found = Vec::new();
            for class in ClassId::ALL {
                if NEW.contains(&class) || (group && !sword.traveler()) {
                    found.extend(search(&data, class, sword, group));
                }
            }
            found
        }));
        let mut rows: Vec<_> = runs.into_iter().flat_map(|r| r.join().unwrap()).collect();
        rank(&mut rows);
        // O recorde de builds.rs vale para um alvo. Para três, medimos também todas as
        // combinações antigas na mesma formação, pois acertar mais de um muda quem ganha.
        let best = if group {
            let best = rows.iter().find(|c| PLAYED.contains(&c.class)).unwrap();
            println!("Melhor antiga no grupo {best:?}");
            best.dps
        } else {
            12_939.98
        };
        rows.retain(|c| NEW.contains(&c.class));
        println!("Grupo {group} referência {best:.2}");
        for c in &rows[..5] { println!("{c:?} {:.3}", c.dps / best); }
        for class in NEW {
            let top = rows.iter().find(|c| c.class == class).unwrap();
            println!("{class:?} {top:?}");
        }
        assert!(rows[0].dps <= best * 1.10, "{:?} / {best}", rows[0]);
    }
}

#[test]
fn many_small_hits_cost_once_give_nothing_and_do_not_trigger_echo() {
    for class in ClassId::ALL {
        for (skill, count) in [(ChuvaDeFlechas, 5), (CemPunhos, 10)] {
            for fit in fits(skill) {
                let mut w = World::arena(data(), class, MaosVazias, 1);
                let mut gear = w.roll_gear(Item::Weapon(MaosVazias), Rarity::Mythic);
                gear.effect = Some(Effect::Echo);
                gear.affixes.clear();
                let id = gear.id;
                w.collect_gear(gear, &mut Vec::new());
                assert!(w.player.equip_gear(0, id));
                w.player.facing = Dir8::Right;
                w.player.level = 14;
                w.flags.bragar = true;
                equip_skill(&mut w, skill);
                w.player.loadout.fits[0] = fit;
                let pool = w.player.max_mana;
                let cost = w.data.skill(skill).cost;
                w.player.relic.lights = 4;
                dummy(&mut w, vec2(15.0, 0.0));
                let events = tap(&mut w, SKILL, 600);
                // Um custo só, e nada de volta além do tempo.
                mana_is(&w, pool - cost + regen(w.steps - 1));
                assert_eq!(w.player.relic.lights, 4);
                assert_eq!(hits(&events).len(), count, "{class:?} {skill:?} {fit:?}");
                assert!(!events.iter().any(|e| matches!(e, Event::Echo { echo: Echo::Relic, .. })));
                if class == Ronin {
                    println!("{class:?} {skill:?} {fit:?} {:?} sequência {}", hits(&events), w.player.streak);
                }
            }
        }
    }
}
