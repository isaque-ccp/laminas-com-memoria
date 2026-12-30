//! Limites de equilíbrio da árvore e das ascendências.

mod common;
#[path = "common/boss_runs.rs"]
mod boss_runs;
#[path = "common/campaign.rs"]
mod campaign;

use common::*;
use laminas_core::data::{ClassId, EnemyKind::{Bragar, Akane, Murasaki}, SwordId::*};
use laminas_core::gear::AffixKind::*;
use laminas_core::input::Input;
use laminas_core::ascent::Ascent::{self, *};
use laminas_core::data::{SwordId, EnemyKind};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Affix, AffixKind};
use laminas_core::loot::Rarity;
use laminas_core::math::{Dir8, vec2};
use laminas_core::skill::SkillId::*;
use laminas_core::tree::Pillar::{self, *};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// A mesma skill sem elemento, fora de combo, sem equipamento nem bônus de chefe.
fn skill_hit(mut w: World) -> f32 {
    w.player.hp = w.player.max_hp;
    equip_skill(&mut w, Roda);
    dummy(&mut w, vec2(16.0, 0.0));
    let damage = hits(&tap(&mut w, SKILL, 60));
    assert_eq!(damage.len(), 1);
    damage[0] as f32
}

#[test]
fn level_thirty_matches_strength_and_vigor() {
    for class in ClassId::ALL {
        let base = fighter(class, VentoRaso);
        let base_hp = base.player.max_hp;
        let mut attack = base.clone();
        let mut life = base.clone();
        while attack.grow_towards(&[Edge, Skill]) {}
        while life.grow_towards(&[Life]) {}
        assert_eq!((attack.player.points, life.player.points), (0, 0));
        assert_eq!(attack.player.stat(Keen), 0.0);
        // Só o ganho dos 29 pontos, descontando a vida e o dano gratuitos do nível.
        let hp = life.player.max_hp - base_hp;
        let base_damage = skill_hit(base);
        let damage = skill_hit(attack);
        let strength = (damage - base_damage) / (base_damage * 29.0 * 0.04);
        let vigor = hp / (29.0 * 8.0);
        println!("{class:?}: {base_damage} -> {damage} ({strength:.4}), +{hp:.2} PV ({vigor:.4})");
        assert!((0.90..=1.20).contains(&strength), "{class:?}: {strength}");
        assert!((0.90..=1.20).contains(&vigor), "{class:?}: {vigor}");
    }
}

#[test]
fn attentive_boss_times_match_previous_release() {
    // 4c7a65d, resources_balance, sementes 1 a 20. Cada média só inclui vitórias.
    let before = [
        [40.45, 50.49, 47.54, 38.74, 56.76, 56.29, 40.77],
        [43.97, 54.07, 47.34, 37.72, 58.85, 59.89, 46.73],
        [37.41, 42.53, 39.17, 41.35, 43.77, 42.49, 45.56],
    ];
    let mut ok = true;
    for (kind, row) in [Bragar, Akane, Murasaki].into_iter().zip(before) {
        for (class, previous) in ClassId::ALL.into_iter().zip(row) {
            let run = boss_runs::fight_boss(class, kind, 20, false);
            let ratio = run.seconds / previous;
            println!("{kind:?} {class:?}: {}/20 {:.2} {ratio:.3}", run.wins, run.seconds);
            ok &= run.wins > 0 && run.casts_per_min > 0.0 && (0.90..=1.10).contains(&ratio);
        }
    }
    assert!(ok);
}

#[test]
fn mashing_loses_to_murasaki() {
    for class in ClassId::ALL {
        let mut wins = 0;
        for seed in 1..=20 {
            let mut w = boss_runs::boss_world(class, Murasaki, UltimaGota, seed);
            for _ in 0..6 * 3600 {
                let head = w.enemies.iter().find(|e| e.kind == Murasaki).unwrap();
                let to = head.pos - w.player.pos;
                let near = to.length() < 30.0;
                let events = w.step(&Input {
                    mv: to.normalized() * if near { 0.01 } else { 1.0 },
                    light: near || w.steps % 40 < 20,
                    ..NONE
                });
                if events.contains(&Event::MurasakiDefeated) {
                    wins += 1;
                    break;
                }
                if events.contains(&Event::Died) {
                    break;
                }
            }
        }
        println!("{class:?}: {wins}/20");
        assert!(wins <= 2, "{class:?}: {wins}/20");
    }
}

#[test]
fn every_class_finishes_with_and_without_the_tree() {
    let mut ok = true;
    for class in ClassId::ALL {
        for spend in [true, false] {
            let trip = campaign::play(class, class.starters()[0], 3, false, None, None, spend);
            println!("{class:?} {spend}: {:.2} min, {} mortes, nível {} {:?}", trip.minutes, trip.deaths, trip.level, trip.log.last());
            if spend {
                for entry in ["entrou em Outskirts", "entrou em Forge", "venceu Bragar", "entrou em Crimson",
                              "venceu Akane", "entrou em Swamp", "venceu Murasaki"] {
                    if let Some(line) = trip.log.iter().find(|line| line.ends_with(entry)) {
                        println!("{class:?} {line}");
                    }
                }
            }
            ok &= trip.minutes > 0.0;
        }
    }
    assert!(ok);
}

fn fighter(class: ClassId, sword: SwordId) -> World {
    let mut w = World::arena(data(), class, sword, 1);
    while w.player.level < 30 {
        w.player.gain_xp(50);
    }
    w.player.facing = Dir8::Right;
    w
}

fn weapon(w: &mut World, slot: usize, sword: SwordId, kind: AffixKind, value: u32) {
    let mut g = w.roll_at(Item::Weapon(sword), Rarity::Mythic, None, 30);
    g.effect = None;
    g.affixes = vec![Affix { kind, tier: 5, value }];
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.player.equip_gear(slot, id));
}

/// Mantém a distância do boneco. Soma o dano dos acertos e de todos os pulsos.
fn damage(w: &mut World, input: Input, steps: u32) -> f32 {
    let pos = w.player.pos;
    let target = w.enemies[0].pos;
    let mut total = 0;
    for tick in 0..steps {
        w.player.pos = pos;
        w.enemies[0].pos = target;
        for e in w.step(if tick == 0 { &input } else { &NONE }) {
            if let Event::Hit { amount, .. } | Event::Echo { amount, .. } = e {
                total += amount;
            }
        }
    }
    total as f32
}

fn ascend(w: &mut World, ascent: Ascent, branches: &[usize], deeds: bool) {
    w.player.ascent_points = 6;
    assert!(w.choose_ascent(ascent));
    for &branch in branches {
        assert!(w.take_deed(branch));
        if deeds {
            assert!(w.take_deed(branch));
        }
    }
}

/// Quantos golpes inteiros de esqueleto são necessários para derrubar o jogador.
fn endurance(w: &mut World) -> f32 {
    for n in 1..=100 {
        striking_skeleton(w, 1.0, 1);
        let events = run(w, NONE, 45);
        if events.contains(&Event::Died) || !w.player.alive() {
            return n as f32;
        }
        w.enemies.clear();
        w.player.pos = w.map.center();
    }
    panic!("o esqueleto não derrubou o jogador")
}

fn pillar_score(pillar: Pillar, enabled: bool) -> f32 {
    use ClassId::*;
    let (class, sword) = match pillar {
        AllOrNothing => (Ronin, VentoRaso),
        WindStep | PhantomBlade => (Assassin, VentoRaso),
        Plague | Fever => (Mage, Presa),
        BurningHeart => (Mage, FioDaForja),
        BloodMagic | MindOverFlesh => (Monk, VentoRaso),
        Rampart => (Knight, VentoRaso),
        SureBlow => (Berserker, VentoRaso),
        RedPact | PainIsPower => (Archer, VentoRaso),
    };
    let mut w = fighter(class, sword);
    let node = w.data.tree.pillar_node(pillar);
    let path = w.path_to(node).unwrap();
    w.take_node(path[path.len() - 2]).unwrap();
    if enabled {
        assert_eq!(w.take_node(node), Ok(1));
    } else {
        let alternative = match pillar {
            Rampart | RedPact | MindOverFlesh => Life,
            WindStep => Light,
            _ => Edge,
        };
        assert!(w.grow_towards(&[alternative]));
    }
    assert_eq!(w.player.tree_nodes().len(), path.len());
    assert_eq!(w.player.pillar(pillar), enabled);
    w.player.hp = w.player.max_hp;
    w.player.mana = w.player.max_mana;
    match pillar {
        Rampart | MindOverFlesh => return endurance(&mut w),
        WindStep => {
            // Um ciclo de esquiva e pesado, medido em ciclos por barra de fôlego.
            w.player.stamina = w.player.max_stamina;
            let mut heavy = w.clone();
            assert!(w.step(&DODGE_RIGHT).contains(&Event::Dodged));
            tap(&mut heavy, HEAVY, 1);
            let spent = w.player.max_stamina - w.player.stamina
                + heavy.player.max_stamina - heavy.player.stamina;
            return w.player.max_stamina / spent;
        }
        PhantomBlade => {
            striking_skeleton(&mut w, 1.0, 1);
            let ev = tap(&mut w, DODGE_RIGHT, 55);
            assert!(ev.iter().any(|e| matches!(e, Event::PerfectDodge { .. })));
            w.enemies.clear();
        }
        AllOrNothing => ascend(&mut w, Duelist, &[1], true),
        PainIsPower => w.player.hp *= 0.5,
        RedPact => weapon(&mut w, 0, sword, LifeHit, 20),
        Fever => {
            weapon(&mut w, 0, sword, Venom, 560);
            weapon(&mut w, 1, FioDaForja, Fire, 560);
        }
        _ => {}
    }
    dummy(&mut w, vec2(16.0, 0.0));
    match pillar {
        BloodMagic => {
            equip_skill(&mut w, Roda);
            damage(&mut w, SKILL, 60)
        }
        BurningHeart => damage(&mut w, LIGHT, 300),
        Plague => {
            let direct: f32 = (0..12).map(|_| damage(&mut w, LIGHT, 26)).sum();
            direct + damage(&mut w, NONE, 240)
        }
        Fever => {
            let mut total = 0.0;
            for _ in 0..5 {
                total += damage(&mut w, LIGHT, 26);
            }
            w.player.active = 1;
            total + damage(&mut w, LIGHT, 240)
        }
        RedPact => {
            // Vida disponível numa luta de 15 s, contando a cura sem desperdiçar o excedente.
            w.player.hp = 1.0;
            for _ in 0..30 {
                damage(&mut w, LIGHT, 30);
            }
            w.player.max_hp + w.player.hp - 1.0
        }
        PhantomBlade => (0..4).map(|_| damage(&mut w, LIGHT, 36)).sum(),
        _ => damage(&mut w, LIGHT, 40),
    }
}

#[test]
fn each_pillar_earns_its_point_in_a_matching_build() {
    let mut wrong = Vec::new();
    for pillar in Pillar::ALL {
        let [plain, built] = [false, true].map(|on| pillar_score(pillar, on));
        let ratio = built / plain;
        println!("{pillar:?}: {plain:.3} -> {built:.3} ({ratio:.4})");
        if !(1.10..=1.35).contains(&ratio) {
            wrong.push((pillar, ratio));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Compara o mesmo personagem com as três pequenas e depois com as três notáveis.
fn specialty(ascent: Ascent, deeds: bool) -> f32 {
    let (sword, branches) = match ascent {
        Duelist => (VentoRaso, [0, 1, 3]),
        Wanderer => (Agulha, [0, 1, 3]),
        Bulwark => (QuebraMuro, [0, 1, 2]),
        Paladin => (VentoRaso, [0, 2, 3]),
        Bloodletter => (VentoRaso, [0, 1, 3]),
        Colossus => (QuebraMuro, [0, 1, 3]),
        Venomer => (Presa, [0, 1, 3]),
        Shade => (VentoRaso, [0, 1, 3]),
        Sharpshooter => (FimDeTarde, [0, 1, 3]),
        Hunter => (VentoRaso, [0, 1, 2]),
        Pyromancer => (FioDaForja, [0, 1, 3]),
        Arcanist => (VentoRaso, [0, 1, 2]),
        KiMaster => (MaosVazias, [0, 1, 3]),
        IronFist => (MaosVazias, [0, 1, 3]),
    };
    let mut w = fighter(ascent.class(), sword);
    ascend(&mut w, ascent, &branches, deeds);
    assert_eq!(w.player.ascent_points, if deeds { 0 } else { 3 });
    w.player.hp = w.player.max_hp;
    w.player.ward = w.player.max_ward;
    w.player.mana = w.player.max_mana;
    if ascent == Bulwark {
        for _ in 0..5 {
            striking_skeleton(&mut w, 1.0, 1);
            assert!(w.step(&GUARD).contains(&Event::Blocked));
            w.enemies.clear();
        }
        run(&mut w, NONE, 80);
    }
    let distance = if ascent == Sharpshooter { 120.0 } else { 16.0 };
    dummy(&mut w, vec2(distance, 0.0));
    match ascent {
        Duelist => (0..32).map(|_| damage(&mut w, LIGHT, 30)).sum(),
        Wanderer => {
            weapon(&mut w, 1, VentoRaso, Edge, 300);
            w.step(&SWAP);
            damage(&mut w, LIGHT, 45)
        }
        Bulwark => damage(&mut w, HEAVY, 90),
        Paladin => {
            equip_skill(&mut w, Roda);
            damage(&mut w, SKILL, 60)
        }
        Bloodletter => {
            w.player.hp *= 0.5;
            damage(&mut w, LIGHT, 40)
        }
        Colossus => {
            w.enemies[0].state = EnemyState::Stunned { left: 120 };
            damage(&mut w, HEAVY, 90)
        }
        Venomer => (0..6).map(|_| damage(&mut w, LIGHT, 26)).sum(),
        Shade => {
            w.enemies[0].hp = w.data.enemy(EnemyKind::Slime).hp * 0.25;
            hits(&tap(&mut w, LIGHT, 35))[0] as f32
        }
        Sharpshooter => {
            run(&mut w, NONE, 65);
            (0..30).map(|_| damage(&mut w, LIGHT, 55)).sum()
        }
        Hunter => {
            weapon(&mut w, 0, sword, Bleed, 300);
            (0..30).map(|_| damage(&mut w, LIGHT, 180)).sum()
        }
        Pyromancer => {
            equip_skill(&mut w, BolaDeFogo);
            damage(&mut w, LIGHT, 32);
            assert!(w.enemies[0].burning > 0);
            hits(&tap(&mut w, SKILL, 60)).iter().sum::<i32>() as f32
        }
        Arcanist => {
            // Rendimento por ponto de mana em um ciclo de quatro skills.
            equip_skill(&mut w, Roda);
            let mut mana = 0.0;
            let mut dealt = 0.0;
            for _ in 0..4 {
                mana += w.player.mana_cost(0, &w.data).unwrap();
                dealt += damage(&mut w, SKILL, 60);
            }
            dealt / mana
        }
        KiMaster => {
            w.player.rule.ki = laminas_core::rules::MAX_KI;
            equip_skill(&mut w, CemPunhos);
            damage(&mut w, SKILL, 100)
        }
        IronFist => {
            // Vida efetiva contra o primeiro golpe, com o Ki cheio.
            w.player.rule.ki = laminas_core::rules::MAX_KI;
            striking_skeleton(&mut w, 1.0, 1);
            run(&mut w, NONE, 5);
            w.player.max_hp / (w.player.max_hp - w.player.hp)
        }
    }
}

#[test]
fn three_deeds_and_paired_ascents_stay_in_range() {
    let mut wrong = Vec::new();
    for class in ClassId::ALL {
        let [a, b] = Ascent::of(class).map(|ascent| {
            let [small, full] = [false, true].map(|deeds| specialty(ascent, deeds));
            let ratio = full / small;
            println!("{ascent:?}: {small:.3} -> {full:.3} ({ratio:.4})");
            if !(1.15..=1.45).contains(&ratio) {
                wrong.push((class, ratio));
            }
            ratio
        });
        let spread = a.max(b) / a.min(b);
        if spread > 1.20 {
            wrong.push((class, spread));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
