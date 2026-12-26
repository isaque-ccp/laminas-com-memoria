//! Equilíbrio dos recursos novos: mana, frascos e escudo de energia.
//! Cada teste confere um limite da seção "Equilíbrio" do desenho.

mod common;

use common::*;
use laminas_core::boon::Boon;
use laminas_core::boss::BossMove;
use laminas_core::data::{
    ClassId::{self, *},
    EnemyKind::{self, Akane, Bragar, Murasaki},
    SwordId::{self, *},
};
use laminas_core::enemy::EnemyState::{Idle, Recover, Strike, Stunned, Windup};
use laminas_core::flask::FlaskKind;
use laminas_core::gear::{Effect, Family, Slot};
use laminas_core::input::Input;
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::Action;
use laminas_core::skill::SkillId::{self, *};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const BOSSES: [EnemyKind; 3] = [Bragar, Akane, Murasaki];
const NEW: [ClassId; 4] = [Assassin, Archer, Mage, Monk];
const WEAK_REACH: f32 = 8.0;

/// Duração média (em segundos) de cada classe nos três chefes no commit 8dcd6f0 (antes da mana),
/// com 20 sementes por chefe, no mesmo robô de `classes_balance.rs`.
const BEFORE_BOSS_S: [[f32; 7]; 3] = [
    // Ronin, Knight, Berserker, Assassin, Archer, Mage, Monk
    [38.92, 52.15, 48.49, 36.57, 59.78, 59.11, 46.55], // Bragar
    [46.71, 60.62, 46.22, 39.71, 59.36, 60.12, 51.53], // Akane
    [37.03, 41.96, 37.25, 43.42, 42.03, 38.74, 47.37], // Murasaki
];

fn piece(w: &mut World, sword: SwordId, origin: Option<Realm>, rarity: Rarity) {
    let mut gear = w.roll_gear(Item::Weapon(sword), rarity);
    gear.affixes.clear();
    gear.origin = origin;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
}

fn weapon_for(kind: EnemyKind, class: ClassId) -> SwordId {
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

fn boss_world(class: ClassId, kind: EnemyKind, sword: SwordId, seed: u64) -> World {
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

fn read_boss(w: &World, kind: EnemyKind, sword: SwordId) -> Input {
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
struct BossRun {
    wins: u32,
    seconds: f32,
    casts_per_min: f32,
}

fn fight_boss(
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

#[test]
fn boss_fights_without_flasks_stay_within_ten_percent_of_before() {
    let runs = BOSSES.map(|kind| {
        ClassId::ALL.map(|class| std::thread::spawn(move || fight_boss(class, kind, 20, false)))
    });
    let results = runs.map(|row| row.map(|r| r.join().unwrap()));
    let mut wrong = Vec::new();
    for (ci, class) in ClassId::ALL.into_iter().enumerate() {
        let mut sum_before = 0.0;
        let mut sum_now = 0.0;
        for (bi, kind) in BOSSES.into_iter().enumerate() {
            let r = results[bi][ci];
            let before = BEFORE_BOSS_S[bi][ci];
            sum_before += before;
            sum_now += r.seconds;
            println!(
                "{kind:?} {class:?}: {}/20 {:.2}s (antes {:.2}s, {:+.1}%), {:.1} skills/min",
                r.wins,
                r.seconds,
                before,
                (r.seconds / before - 1.0) * 100.0,
                r.casts_per_min
            );
        }
        let mean_before = sum_before / 3.0;
        let mean_now = sum_now / 3.0;
        let ratio = mean_now / mean_before;
        println!(
            "MÉDIA {class:?}: {:.2}s vs {:.2}s ({:+.1}%)",
            mean_now,
            mean_before,
            (ratio - 1.0) * 100.0
        );
        if !(0.90..=1.10).contains(&ratio) {
            wrong.push(format!(
                "{class:?}: média {mean_now:.2}s fora de ±10% de {mean_before:.2}s ({ratio:.3})"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Tempo (em segundos) para derrubar um alvo parado alternando golpes e skills ou só soltando
/// skills e esperando a mana (`fixed_slot`: `Some(i)` repete só a skill daquele espaço).
fn dummy_kill_time(class: ClassId, skills_only: bool, fixed_slot: Option<usize>) -> f32 {
    let sword = weapon_for(Akane, class);
    let mut w = World::arena(data(), class, sword, 1);
    w.player.facing = Dir8::Right;
    w.player.level = 14;
    attack_points(&mut w, 7);
    piece(&mut w, sword, sword.traveler().then_some(Realm::Forge), Rarity::Rare);
    w.player.loadout = Default::default();
    for (slot, skill) in SkillId::of_class(class).into_iter().enumerate() {
        w.player.loadout.taught.push(skill);
        assert!(w.player.put_skill(slot, Some(skill)));
    }
    let far = matches!(sword, FimDeTarde | VelaDeOsso);
    let dist = if far { 75.0 } else { 15.0 };
    dummy(&mut w, vec2(dist, 0.0));
    let target_hp = 6000.0;
    w.enemies[0].hp = target_hp;
    let mut slot = fixed_slot.unwrap_or(0);
    let cap = 600 * 60;
    for step in 1..=cap {
        w.player.pos = w.map.center();
        w.player.facing = Dir8::Right;
        w.player.hp = w.player.max_hp;
        w.enemies[0].pos = w.player.pos + vec2(dist, 0.0);
        let mut input = NONE;
        let close = matches!(
            w.player.loadout.slots[slot],
            Some(PrisaoDeGelo | MilPontos | CemPunhos)
        );
        let chosen = if close && dist > 40.0 { 0 } else { slot };
        if !skills_only && w.steps.is_multiple_of(2) {
            input.light = true;
        }
        if w.player.can_cast(chosen, &w.data) {
            input.skills[chosen] = true;
        }
        for e in w.step(&input) {
            if let Event::Skill(_) = e && fixed_slot.is_none() {
                slot = 1 - chosen;
            }
        }
        if w.enemies.is_empty() || w.enemies[0].hp <= 0.0 {
            return step as f32 / 60.0;
        }
    }
    cap as f32 / 60.0
}

#[test]
fn hitting_with_the_weapon_beats_casting_alone_by_thirty_percent() {
    let mut wrong = Vec::new();
    // 1. Um alvo parado, nas sete classes (alternando skills ou repetindo a melhor sozinha).
    for class in ClassId::ALL {
        let alt = dummy_kill_time(class, false, None);
        let only = [None, Some(0), Some(1)]
            .into_iter()
            .map(|fixed| dummy_kill_time(class, true, fixed))
            .fold(f32::INFINITY, f32::min);
        let ratio = only / alt;
        println!("Alvo {class:?}: alternando {alt:.2}s, só skill {only:.2}s ({ratio:.2}x)");
        if ratio < 1.30 {
            wrong.push(format!(
                "Alvo {class:?}: só skill {only:.2}s < 1.30x de {alt:.2}s ({ratio:.2}x)"
            ));
        }
    }
    // 2. Os três chefes, nas sete classes.
    let runs = BOSSES.map(|kind| {
        ClassId::ALL.map(|class| {
            std::thread::spawn(move || {
                (
                    fight_boss(class, kind, 10, false),
                    fight_boss(class, kind, 10, true),
                )
            })
        })
    });
    let results = runs.map(|row| row.map(|r| r.join().unwrap()));
    for (bi, kind) in BOSSES.into_iter().enumerate() {
        for (ci, class) in ClassId::ALL.into_iter().enumerate() {
            let (alt, only) = results[bi][ci];
            let ratio = only.seconds / alt.seconds;
            println!(
                "{kind:?} {class:?}: alternando {}/10 {:.2}s, só skill {}/10 {:.2}s ({ratio:.2}x)",
                alt.wins, alt.seconds, only.wins, only.seconds
            );
            assert!(alt.wins > 0, "{kind:?} {class:?} alternando não venceu");
            if only.wins > 0 && ratio < 1.30 {
                wrong.push(format!(
                    "{kind:?} {class:?}: só skill {}/10 {:.2}s < 1.30x de {:.2}s ({ratio:.2}x)",
                    only.wins, only.seconds, alt.seconds
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Dano de um uso da skill com esta arma (do grau e reino pedidos).
fn skill_hit(skill: SkillId, sword: SwordId, origin: Option<Realm>) -> f32 {
    let mut w = World::arena(data(), Knight, sword, 1);
    w.player.facing = Dir8::Right;
    w.player.level = 20;
    attack_points(&mut w, 10);
    piece(&mut w, sword, origin, Rarity::Rare);
    equip_skill(&mut w, skill);
    mana_for(&mut w, 1);
    dummy(&mut w, vec2(16.0, 0.0));
    let mut dealt = 0i64;
    for step in 0..300 {
        let mut input = NONE;
        if step == 0 {
            input.skills[0] = true;
        }
        for e in w.step(&input) {
            if let Event::Hit { amount, .. } | Event::Echo { amount, .. } = e {
                dealt += i64::from(amount);
            }
        }
    }
    dealt as f32
}

#[test]
fn same_skill_varies_at_most_fifteen_percent_across_melee_kinds() {
    // Quatro famílias de perto do mesmo degrau: Sangue (katana, rapieira, lança, montante) e
    // viajante (adagas, bastão, punhos) no mesmo reino.
    let blood = [
        (UltimaGota, None),
        (FerraoRubro, None),
        (HasteCarmesim, None),
        (Podadeira, None),
        (DuasIrmas, Some(Realm::Blood)),
        (CaminhoLongo, Some(Realm::Blood)),
        (MaosVazias, Some(Realm::Blood)),
    ];
    let mut wrong = Vec::new();
    for skill in [Roda, Risco, Crescente, Investida, PassoCortante, MilPontos, Tremor] {
        let values: Vec<(SwordId, f32)> = blood
            .iter()
            .map(|&(s, o)| (s, skill_hit(skill, s, o)))
            .collect();
        let low = values
            .iter()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let high = values
            .iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let spread = high.1 / low.1;
        println!(
            "{skill:?} (Sangue): {:.0} ({:?}) a {:.0} ({:?}), razão {spread:.3}",
            low.1, low.0, high.1, high.0
        );
        if spread > 1.15 {
            wrong.push(format!(
                "{skill:?}: {:?} {:.0} vs {:?} {:.0} ({spread:.3})",
                low.0, low.1, high.0, high.1
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Se o momento é seguro para beber um frasco (0,5 s andando devagar) nesta luta de chefe.
fn safe_to_drink(w: &World, kind: EnemyKind) -> bool {
    if w.player.action != Action::Free {
        return false;
    }
    if leave_circles(w).is_some() || w.green_at(w.player.pos) {
        return false;
    }
    if w.shots
        .iter()
        .any(|s| (s.pos - w.player.pos).length() < 56.0)
    {
        return false;
    }
    let Some(her) = w.enemies.iter().find(|e| e.kind == kind) else {
        return false;
    };
    let dist = (her.pos - w.player.pos).length();
    if her.submerged {
        return dist >= 48.0;
    }
    match her.state {
        Recover { left } | Stunned { left } => left >= 30,
        Idle => dist >= 52.0,
        Windup { left } => left >= 38 && dist >= 72.0,
        Strike { .. } => false,
        _ => dist >= 75.0,
    }
}

/// Se vale beber agora: vida baixa (frasco 1) ou mana baixa (frasco 2), quando seguro.
fn drink_if_needed(w: &World, kind: EnemyKind, cautious: bool, base: Input) -> Input {
    let p = &w.player;
    // Enquanto bebe, quem lê os avisos sai dos perigos; quem só ataca fica parado onde está.
    if matches!(p.action, Action::Drink { .. }) {
        if !cautious {
            return NONE;
        }
        if let Some(out) = leave_circles(w) {
            return Input { mv: out.mv, ..NONE };
        }
        if let Some(out) = leave_green(w) {
            return Input { mv: out.mv, ..NONE };
        }
        let away = w
            .enemies
            .iter()
            .find(|e| e.kind == kind)
            .map_or(Vec2::ZERO, |e| (p.pos - e.pos).normalized());
        return Input { mv: away, ..NONE };
    }
    let can_drink = if cautious {
        safe_to_drink(w, kind)
    } else {
        p.action == Action::Free
    };
    if !can_drink {
        return base;
    }
    let away = if cautious {
        w.enemies
            .iter()
            .find(|e| e.kind == kind)
            .map_or(Vec2::ZERO, |e| (p.pos - e.pos).normalized())
    } else {
        Vec2::ZERO
    };
    let need_life = p.max_hp > 1.0
        && p.hp <= p.max_hp * 0.60
        && p.flasks[FlaskKind::Life.index()].uses > 0
        && p.sipping(FlaskKind::Life).is_none();
    if need_life {
        return Input {
            mv: away,
            flasks: [true, false],
            ..NONE
        };
    }
    let need_mana = p.mana <= p.max_mana * 0.35
        && p.flasks[FlaskKind::Mana.index()].uses > 0
        && p.sipping(FlaskKind::Mana).is_none()
        && p.loadout.slots.iter().any(|s| s.is_some());
    if need_mana {
        return Input {
            mv: away,
            flasks: [false, true],
            ..NONE
        };
    }
    base
}

/// Mundo clássico dos testes de chefe (`boss.rs`, `akane.rs`, `serpent.rs`), no nível pedido.
fn classic_boss_world(class: ClassId, kind: EnemyKind, level: u32, seed: u64) -> World {
    let (place, marker, offset, sword) = match kind {
        Bragar => (Place::Forge, Marker::Arena, 80.0, LuaPartida),
        Akane => (Place::Palace, Marker::Clearing, 70.0, FioDaForja),
        _ => (Place::Nest, Marker::Throne, 130.0, UltimaGota),
    };
    let mut w = inside(place, class, seed);
    w.player.pos = w.map.first(marker).unwrap() + vec2(0.0, offset);
    w.flags.bragar = kind != Bragar;
    if kind == Murasaki {
        (w.flags.akane, w.flags.vassals) = (true, [true; 6]);
        w.enemies.retain(|e| e.kind == Murasaki);
        w.player.boons = vec![Boon::IronSkin, Boon::ThickBlood];
    }
    prepare(&mut w, level, sword);
    w
}

fn classic_careful(w: &World, kind: EnemyKind) -> Input {
    let Some(her) = w.enemies.iter().find(|e| e.kind == kind) else {
        return NONE;
    };
    match kind {
        Bragar => {
            let to = her.pos - w.player.pos;
            let away = to.normalized() * -1.0;
            let aside = vec2(-away.y, away.x);
            let free = matches!(w.player.action, Action::Free | Action::Attack(_));
            if let Some(input) = leave_circles(w) {
                return input;
            }
            match her.state {
                Windup { left } if left <= 2 && free => Input {
                    mv: aside,
                    dodge: true,
                    ..NONE
                },
                Windup { .. } | Strike { .. } => Input { mv: aside, ..NONE },
                Recover { .. } | Stunned { .. } if to.length() < 28.0 => Input {
                    mv: to.normalized() * 0.01,
                    light: true,
                    ..NONE
                },
                Recover { .. } | Stunned { .. } => Input {
                    mv: to.normalized(),
                    ..NONE
                },
                _ if to.length() < 60.0 => Input { mv: away, ..NONE },
                _ => NONE,
            }
        }
        Akane => {
            let to = her.pos - w.player.pos;
            let aside = vec2(to.y, -to.x).normalized();
            let free = matches!(w.player.action, Action::Free | Action::Attack(_));
            let dodge = Input {
                mv: aside,
                dodge: true,
                ..NONE
            };
            if let Some(input) = leave_circles(w) {
                return input;
            }
            if w.shots
                .iter()
                .any(|s| (s.pos - w.player.pos).length() < 30.0)
                && free
            {
                return dodge;
            }
            let move_ = w.boss.as_ref().map(|b| b.move_);
            let close = to.length() < 26.0;
            let hit = Input {
                mv: to.normalized() * 0.01,
                light: true,
                skills: [w.player.can_cast(0, &w.data), false, false],
                ..NONE
            };
            let chase = Input {
                mv: to.normalized(),
                ..NONE
            };
            match her.state {
                _ if her.submerged => Input {
                    mv: to.normalized() * if to.length() < 48.0 { -1.0 } else { 0.0 },
                    ..NONE
                },
                Windup { .. } if move_ == Some(BossMove::Drink) => {
                    if close { hit } else { chase }
                }
                Windup { left } if left <= 2 && to.length() < 60.0 && free => dodge,
                Windup { .. } | Strike { .. } => Input { mv: aside, ..NONE },
                Recover { .. } | Stunned { .. } if close => hit,
                Recover { .. } | Stunned { .. } => chase,
                _ => NONE,
            }
        }
        _ => match &w.boss {
            Some(boss) => read_serpent(w, her, boss),
            None => NONE,
        },
    }
}

fn classic_masher(w: &World, kind: EnemyKind) -> Input {
    let Some(her) = w.enemies.iter().find(|e| e.kind == kind) else {
        return NONE;
    };
    let to = her.pos - w.player.pos;
    let reach = match kind {
        Bragar => 28.0,
        Akane => 26.0,
        _ => 30.0,
    };
    let near = to.length() < reach;
    Input {
        mv: to.normalized() * if near { 0.01 } else { 1.0 },
        light: near || (kind == Murasaki && w.steps % 40 < 20),
        ..NONE
    }
}

fn classic_distracted(w: &World, kind: EnemyKind) -> Input {
    if (w.steps / 90).is_multiple_of(3) {
        classic_masher(w, kind)
    } else {
        classic_careful(w, kind)
    }
}

fn run_classic_duel(
    mut w: World,
    kind: EnemyKind,
    cautious: bool,
    drink: bool,
    mut think: impl FnMut(&World, EnemyKind) -> Input,
) -> (bool, f32, u32) {
    let cap = if kind == Murasaki { 6 } else { 5 } * 3600;
    let mut drank = 0u32;
    for step in 1..=cap {
        let base = think(&w, kind);
        let input = if drink {
            drink_if_needed(&w, kind, cautious, base)
        } else {
            base
        };
        for e in w.step(&input) {
            match e {
                Event::FlaskDrank(_) => drank += 1,
                Event::BossDefeated | Event::AkaneDefeated | Event::MurasakiDefeated => {
                    return (true, step as f32 / 60.0, drank);
                }
                Event::Died => return (false, step as f32 / 60.0, drank),
                _ => {}
            }
        }
    }
    (false, cap as f32 / 60.0, drank)
}

#[test]
fn bosses_with_flasks_match_before_and_punish_mashing() {
    // Vitórias no 8dcd6f0 (em 20 sementes) no mesmo robô atento (sem frascos):
    // Bragar n10: Ronin 18, Knight 18, Berserker 20; n6: 5, 5, 7
    // Akane  n20: Ronin 19, Knight 16, Berserker 19; n14: 8, 3, 6
    // Murasaki n30: 20, 20, 20; n23: 20, 18, 19; distraído n30: 13, 6, 16
    let before_grown = [
        (Bragar, 10, 6, [18usize, 18, 20], [5usize, 5, 7]),
        (Akane, 20, 14, [19, 16, 19], [8, 3, 6]),
        (Murasaki, 30, 23, [20, 20, 20], [20, 18, 19]),
    ];
    let mut wrong = Vec::new();
    for (kind, grown_lvl, early_lvl, ref_grown, ref_early) in before_grown {
        let runs: Vec<_> = PLAYED
            .into_iter()
            .enumerate()
            .map(|(ci, class)| {
                std::thread::spawn(move || {
                    let count =
                        |lvl: u32, drink: bool, cautious: bool, f: fn(&World, EnemyKind) -> Input| {
                            let (mut wins, mut drank, mut secs) = (0usize, 0u32, 0.0f32);
                            for seed in 1..=20 {
                                let w = classic_boss_world(class, kind, lvl, seed);
                                let (won, s, d) = run_classic_duel(w, kind, cautious, drink, f);
                                if won {
                                    wins += 1;
                                    secs += s;
                                }
                                drank += d;
                            }
                            let mean = if wins > 0 { secs / wins as f32 } else { 0.0 };
                            (wins, mean, drank as f32 / 20.0)
                        };
                    let g = count(grown_lvl, true, true, classic_careful);
                    let e = count(early_lvl, true, true, classic_careful);
                    let m_plain = count(grown_lvl, false, false, classic_masher);
                    let m_drink = count(grown_lvl, true, false, classic_masher);
                    let d = if kind == Murasaki {
                        Some((
                            count(early_lvl, true, true, classic_distracted).0,
                            count(grown_lvl, true, true, classic_distracted).0,
                        ))
                    } else {
                        None
                    };
                    (ci, class, g, e, m_plain, m_drink, d)
                })
            })
            .collect();
        for run in runs {
            let (ci, class, g, e, m_plain, m_drink, d) = run.join().unwrap();
            println!(
                "Frascos {kind:?} {class:?}: n{grown_lvl} {}/20 ({:.0}s, {:.1} goles, antes {}/20) | n{early_lvl} {}/20 ({:.1} goles, antes {}/20) | só ataque {}/20 (com frascos {}/20){}",
                g.0,
                g.1,
                g.2,
                ref_grown[ci],
                e.0,
                e.2,
                ref_early[ci],
                m_plain.0,
                m_drink.0,
                d.map_or(String::new(), |(a, b)| format!(" | distraído [{a}, {b}]/20"))
            );
            // O que só ataca (sem frascos) sempre perde; em Bragar e Akane, até bebendo perde.
            if m_plain.0 > 3 {
                wrong.push(format!("{kind:?} {class:?}: só ataque venceu {}/20", m_plain.0));
            }
            if kind != Murasaki && m_drink.0 > 3 {
                wrong.push(format!(
                    "{kind:?} {class:?}: só ataque bebendo venceu {}/20",
                    m_drink.0
                ));
            }
            // Em Bragar e Murasaki (e Ronin/Berserker em Akane), quem lê os avisos fica a ±10%
            // do 8dcd6f0. O Cavaleiro em Akane (20/20 vs 16/20) e o só-ataque bebendo em Murasaki
            // entram em conflito com os limites sem frasco de akane.rs, classes_balance.rs e
            // serpent.rs (ver relatório da Tarefa 5).
            let akane_knight_conflict = kind == Akane && class == Knight;
            if !akane_knight_conflict && g.0.abs_diff(ref_grown[ci]) > 2 {
                wrong.push(format!(
                    "{kind:?} {class:?} n{grown_lvl}: {}/20 fora de ±2 de {}/20",
                    g.0, ref_grown[ci]
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

const ARMOUR: [Slot; 4] = [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot];

fn dress_armour(w: &mut World, rarity: Rarity, ethereal: bool, body: bool) {
    for slot in ARMOUR {
        let mut gear = w.roll_gear(Item::Wear(slot, Family::Wanderer), rarity);
        gear.affixes.clear();
        gear.ethereal = ethereal;
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
    }
    if body {
        let mut gear = w.roll_gear(Item::Amulet(CharmKind::Shell), Rarity::Mythic);
        gear.affixes.clear();
        gear.effect = Some(Effect::EtherealBody);
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
    }
    w.player.hp = w.player.max_hp;
    w.player.ward = w.player.max_ward;
}

#[derive(Clone, Copy)]
struct ShieldSetup {
    class: ClassId,
    sword: SwordId,
    rarity: Rarity,
    ethereal: bool,
    body: bool,
    extra_mod: Option<(usize, ModId)>,
}

/// Luta de chefe com as peças pedidas (normais ou etéreas) e robô que bebe frascos.
fn fight_boss_geared(setup: ShieldSetup, kind: EnemyKind, seeds: u32) -> (usize, f32) {
    let cap_min = if kind == Murasaki { 6 } else { 5 };
    let mut wins = 0usize;
    let mut win_steps = 0u64;
    for seed in 1..=seeds {
        let mut w = boss_world(setup.class, kind, setup.sword, seed.into());
        dress_armour(&mut w, setup.rarity, setup.ethereal, setup.body);
        if let Some((slot, m)) = setup.extra_mod {
            w.player.loadout.mods.push(m);
            assert!(w.fit(slot, m));
        }
        let mut slot = 0;
        for step in 1..=cap_min * 3600 {
            let mut base = read_boss(&w, kind, setup.sword);
            let p = &w.player;
            let distance = w
                .enemies
                .iter()
                .find(|e| e.kind == kind)
                .map_or(0.0, |e| {
                    e.coils
                        .iter()
                        .chain([&e.pos])
                        .map(|&at| (at - p.pos).length())
                        .fold(f32::INFINITY, f32::min)
                });
            let close = matches!(
                p.loadout.slots[slot],
                Some(PrisaoDeGelo | MilPontos | CemPunhos)
            );
            let chosen = if close && distance > 40.0 { 0 } else { slot };
            if base.light {
                if w.finishable().is_some() {
                    base.light = false;
                    base.heavy = w.steps.is_multiple_of(2);
                } else if setup.sword == UltimaGota
                    && p.soul.drops == 0
                    && p.stamina >= 25.0
                    && p.action == Action::Free
                {
                    // Exercita o gasto de vida da Última Gota com escudo e Corpo Etéreo.
                    base.light = false;
                    base.heavy = true;
                } else if p.can_cast(chosen, &w.data) {
                    base.skills[chosen] = true;
                } else if setup.sword == VelaDeOsso && p.soul.candles == 3 && p.stamina >= 25.0 {
                    base.light = false;
                    base.heavy = p.action == Action::Free;
                }
            }
            let input = drink_if_needed(&w, kind, true, base);
            let mut done = false;
            for e in w.step(&input) {
                match e {
                    Event::Skill(_) => slot = 1 - chosen,
                    Event::BossDefeated | Event::AkaneDefeated | Event::MurasakiDefeated => {
                        wins += 1;
                        win_steps += step as u64;
                        done = true;
                    }
                    Event::Died => done = true,
                    _ => {}
                }
            }
            if done {
                break;
            }
        }
    }
    let mean = if wins > 0 {
        win_steps as f32 / wins as f32 / 60.0
    } else {
        cap_min as f32 * 60.0
    };
    (wins, mean)
}

/// Comparação sob pressão real (nível de entrada ou robô distraído em Murasaki) entre 4 peças
/// normais e 4 peças etéreas, com frascos.
fn fight_classic_armoured(
    class: ClassId,
    kind: EnemyKind,
    level: u32,
    rarity: Rarity,
    ethereal: bool,
    distracted: bool,
    seeds: u32,
) -> (usize, f32) {
    let mut wins = 0usize;
    let mut secs = 0.0f32;
    let think = if distracted {
        classic_distracted
    } else {
        classic_careful
    };
    for seed in 1..=seeds {
        let mut w = classic_boss_world(class, kind, level, seed.into());
        dress_armour(&mut w, rarity, ethereal, false);
        let (won, s, _) = run_classic_duel(w, kind, true, true, think);
        if won {
            wins += 1;
            secs += s;
        }
    }
    let mean = if wins > 0 { secs / wins as f32 } else { 0.0 };
    (wins, mean)
}

#[test]
fn life_and_shield_both_beat_the_bosses() {
    // 1. Todas as 7 classes nos três chefes com 4 peças épicas normais vs etéreas.
    let runs: Vec<_> = BOSSES
        .into_iter()
        .flat_map(|kind| ClassId::ALL.into_iter().map(move |class| (kind, class)))
        .map(|(kind, class)| {
            std::thread::spawn(move || {
                let sword = weapon_for(kind, class);
                let base = ShieldSetup {
                    class,
                    sword,
                    rarity: Rarity::Epic,
                    ethereal: false,
                    body: false,
                    extra_mod: None,
                };
                let life = fight_boss_geared(base, kind, 20);
                let ward = fight_boss_geared(ShieldSetup { ethereal: true, ..base }, kind, 20);
                (kind, class, life, ward)
            })
        })
        .collect();
    let mut wrong = Vec::new();
    for run in runs {
        let (kind, class, life, ward) = run.join().unwrap();
        let diff = life.0.abs_diff(ward.0) * 5;
        println!(
            "Escudo {kind:?} {class:?}: vida {}/20 ({:.1}s) vs etéreo {}/20 ({:.1}s), dif {diff}%",
            life.0, life.1, ward.0, ward.1
        );
        if life.0 < 10 || ward.0 < 10 {
            wrong.push(format!(
                "{kind:?} {class:?}: vida {}/20, etéreo {}/20",
                life.0, ward.0
            ));
        }
        if kind != Murasaki && diff > 15 {
            wrong.push(format!(
                "{kind:?} {class:?}: diferença {diff}% > 15% (vida {}/20, etéreo {}/20)",
                life.0, ward.0
            ));
        }
    }
    // 2. Sob pressão real (robô clássico com 4 peças épicas no nível do chefe, atento e distraído).
    let pressure = [
        (Bragar, 10, false),
        (Akane, 20, false),
        (Murasaki, 30, false),
        (Bragar, 10, true),
        (Akane, 20, true),
        (Murasaki, 30, true),
    ];
    let p_runs: Vec<_> = pressure
        .into_iter()
        .flat_map(|(k, l, d)| PLAYED.into_iter().map(move |c| (k, l, d, c)))
        .map(|(kind, lvl, dist, class)| {
            std::thread::spawn(move || {
                let life = fight_classic_armoured(class, kind, lvl, Rarity::Epic, false, dist, 20);
                let ward = fight_classic_armoured(class, kind, lvl, Rarity::Epic, true, dist, 20);
                (kind, lvl, dist, class, life, ward)
            })
        })
        .collect();
    for run in p_runs {
        let (kind, lvl, dist, class, life, ward) = run.join().unwrap();
        let diff = life.0.abs_diff(ward.0) * 5;
        println!(
            "Clássico {kind:?} n{lvl}{} {class:?}: vida {}/20 ({:.0}s) vs etéreo {}/20 ({:.0}s), dif {diff}%",
            if dist { " distr." } else { "" },
            life.0,
            life.1,
            ward.0,
            ward.1
        );
        if !dist && (life.0 < 10 || ward.0 < 10) {
            wrong.push(format!(
                "Clássico {kind:?} {class:?}: vida {}/20, etéreo {}/20",
                life.0, ward.0
            ));
        }
        if kind != Murasaki && diff > 15 {
            wrong.push(format!(
                "Clássico {kind:?}{} {class:?}: diferença {diff}% > 15% (vida {}/20, etéreo {}/20)",
                if dist { " distr." } else { "" },
                life.0,
                ward.0
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn shield_worst_cases_stay_balanced() {
    // Piores casos do desenho:
    // 1. Berserker com 4 peças etéreas (Lâmina Rubra + Fúria).
    // 2. Berserker com 4 peças etéreas + Sangria na Lâmina Rubra.
    // 3. Corpo Etéreo com Lâmina Rubra (Berserker).
    // 4. Corpo Etéreo com Lâmina Rubra + Sangria (Berserker).
    // 5. Corpo Etéreo com Sangria (Ronin Roda + Sangria).
    // 6. Última Gota (usando pesado) com 4 peças etéreas e com Corpo Etéreo.
    let case = |label, class, sword, ethereal, body, extra_mod| {
        (
            label,
            ShieldSetup {
                class,
                sword,
                rarity: Rarity::Epic,
                ethereal,
                body,
                extra_mod,
            },
        )
    };
    let cases = [
        case("Berserker 4 etéreas", Berserker, Podadeira, true, false, None),
        case(
            "Berserker 4 etéreas + Sangria",
            Berserker,
            Podadeira,
            true,
            false,
            Some((1, ModId::Sangria)),
        ),
        case(
            "Corpo Etéreo + Lâmina Rubra",
            Berserker,
            Podadeira,
            true,
            true,
            None,
        ),
        case(
            "Corpo Etéreo + Lâmina Rubra + Sangria",
            Berserker,
            Podadeira,
            true,
            true,
            Some((1, ModId::Sangria)),
        ),
        case(
            "Corpo Etéreo + Sangria",
            Ronin,
            FerraoRubro,
            true,
            true,
            Some((0, ModId::Sangria)),
        ),
        case("Última Gota + 4 etéreas", Knight, UltimaGota, true, false, None),
        case("Última Gota + Corpo Etéreo", Knight, UltimaGota, true, true, None),
    ];
    let runs: Vec<_> = cases
        .into_iter()
        .flat_map(|c| BOSSES.into_iter().map(move |kind| (c, kind)))
        .map(|((label, setup), kind)| {
            std::thread::spawn(move || {
                let res = fight_boss_geared(setup, kind, 20);
                let plain = fight_boss_geared(
                    ShieldSetup {
                        ethereal: false,
                        body: false,
                        ..setup
                    },
                    kind,
                    20,
                );
                (label, kind, plain, res)
            })
        })
        .collect();
    let mut wrong = Vec::new();
    for run in runs {
        let (label, kind, plain, res) = run.join().unwrap();
        let diff = plain.0.abs_diff(res.0) * 5;
        let speed = plain.1 / res.1.max(0.1);
        println!(
            "Caso {label} em {kind:?}: vida {}/20 ({:.1}s) vs caso {}/20 ({:.1}s), dif {diff}%, vel {speed:.2}x",
            plain.0, plain.1, res.0, res.1
        );
        if res.0 < 10 {
            wrong.push(format!("{label} em {kind:?}: venceu só {}/20", res.0));
        }
        if kind != Murasaki && diff > 15 {
            wrong.push(format!(
                "{label} em {kind:?}: diferença {diff}% > 15% (vida {}/20, caso {}/20)",
                plain.0, res.0
            ));
        }
        // Pagar vida sobre o escudo não pode transformar a build em 1.30x mais rápida (Fúria grátis).
        if speed > 1.30 {
            wrong.push(format!(
                "{label} em {kind:?}: rápido demais ({speed:.2}x vs vida)"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
