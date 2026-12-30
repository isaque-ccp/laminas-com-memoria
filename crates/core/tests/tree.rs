//! A árvore de passivas: constelação de 7 regiões estilo PoE, clusters variados, categorias de
//! skills, pilares, pegar, devolver, fuzz e save.

mod common;

use std::collections::{HashSet, VecDeque};

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Family, Slot};
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::{Dir8, Rng, vec2};
use laminas_core::player::Action;
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::skill::{SkillId, Tag};
use laminas_core::stats::Source;
use laminas_core::tree::{NODES, NodeId, NodeKind, PILLAR_SECTORS, Pillar, STYLES, Tree, TreeRefusal};
use laminas_core::workshop::Item;
use laminas_core::world::World;

use AffixKind::*;

fn all() -> impl Iterator<Item = NodeId> {
    (0..NODES as u8).map(NodeId)
}

fn reached(tree: &Tree, from: NodeId, open: impl Fn(NodeId) -> bool) -> HashSet<NodeId> {
    let mut seen = HashSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        for &next in tree.next_to(at) {
            if open(next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

fn fresh(class: ClassId) -> World {
    World::new_game(data(), all_lands(), class, 3)
}

fn at_level(class: ClassId, level: u32) -> World {
    let mut w = fresh(class);
    while w.player.level < level {
        w.player.gain_xp(50);
    }
    w
}

#[test]
fn the_constellation_has_215_houses_of_four_kinds() {
    let tree = data().tree;
    assert_eq!(tree.nodes.len(), NODES);
    assert_eq!(NODES, 215);
    let count = |kind| tree.nodes.iter().filter(|n| n.kind == kind).count();
    assert_eq!(count(NodeKind::Gate), 7);
    assert_eq!(count(NodeKind::Pillar), 12);
    assert_eq!(count(NodeKind::Notable), 59);
    assert_eq!(count(NodeKind::Small), 137);
    for (i, node) in tree.nodes.iter().enumerate() {
        assert_eq!(node.id, NodeId(i as u8));
        assert!(node.style < STYLES);
    }
}

#[test]
fn the_links_are_symmetric_unique_and_never_cross() {
    let tree = data().tree;
    let linked = |a: NodeId, b: NodeId| tree.next_to(a).contains(&b);
    for id in all() {
        let near = tree.next_to(id);
        assert!(!near.contains(&id), "{id:?}");
        assert_eq!(near.iter().collect::<HashSet<_>>().len(), near.len(), "{id:?}");
        for &other in near {
            assert!(linked(other, id), "{id:?} {other:?}");
            let both = |&&(a, b): &&(NodeId, NodeId)| (a, b) == (id, other) || (a, b) == (other, id);
            assert_eq!(tree.links.iter().filter(both).count(), 1);
        }
    }
    // Sem arestas que se cruzam (constelação planar).
    let ccw = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
        (c.1 - a.1) * (b.0 - a.0) > (b.1 - a.1) * (c.0 - a.0)
    };
    for (i, &(a, b)) in tree.links.iter().enumerate() {
        for &(c, d) in &tree.links[i + 1..] {
            if a == c || a == d || b == c || b == d {
                continue;
            }
            let (pa, pb, pc, pd) = (
                tree.node(a).pos,
                tree.node(b).pos,
                tree.node(c).pos,
                tree.node(d).pos,
            );
            let crosses =
                ccw(pa, pc, pd) != ccw(pb, pc, pd) && ccw(pa, pb, pc) != ccw(pa, pb, pd);
            assert!(!crosses, "cruzamento entre ({a:?},{b:?}) e ({c:?},{d:?})");
        }
    }
}

#[test]
fn every_house_is_reachable_from_every_gate() {
    let tree = data().tree;
    for gate in 0..STYLES {
        assert_eq!(reached(&tree, NodeId(gate), |_| true).len(), NODES, "portão {gate}");
    }
}

#[test]
fn no_two_houses_sit_on_top_of_each_other() {
    let tree = data().tree;
    for (i, a) in tree.nodes.iter().enumerate() {
        for b in &tree.nodes[i + 1..] {
            let gap = (a.pos.0 - b.pos.0).hypot(a.pos.1 - b.pos.1);
            assert!(gap >= 18.0, "{:?} e {:?} a {gap}", a.id, b.id);
        }
    }
    // O Crítico (Ronin) fica no alto, e a constelação gira no sentido do relógio.
    let gate = |s| tree.node(NodeId::gate(s)).pos;
    assert!(gate(0).1 < 0.0 && gate(0).0.abs() < 0.01);
    assert!(gate(1).0 > 0.0 && gate(1).1 < 0.0);
    assert!(gate(6).0 < 0.0 && gate(6).1 < 0.0);
}

#[test]
fn the_seven_gates_belong_to_the_seven_classes() {
    let tree = data().tree;
    let table = [
        (ClassId::Ronin, 0),
        (ClassId::Assassin, 1),
        (ClassId::Mage, 2),
        (ClassId::Monk, 3),
        (ClassId::Knight, 4),
        (ClassId::Berserker, 5),
        (ClassId::Archer, 6),
    ];
    let mut seen = HashSet::new();
    for (class, style) in table {
        let gate = tree.gate_of(class);
        assert_eq!(gate, NodeId(style), "{class:?}");
        assert!(seen.insert(gate));
        let w = fresh(class);
        assert!(w.player.taken(gate), "o portão da classe é de graça");
        assert!(w.player.tree_nodes().is_empty());
        assert!(all().filter(|&id| w.player.taken(id)).eq([gate]));
    }
    assert_eq!(seen.len(), ClassId::ALL.len());
}

#[test]
fn each_pillar_sits_once_and_costs_at_least_six_points() {
    use Pillar::*;
    let tree = data().tree;
    let border_pillars = [
        PhantomBlade,
        Fever,
        MindOverFlesh,
        Rampart,
        SureBlow,
        RedPact,
        AllOrNothing,
    ];
    for (s, pillar) in border_pillars.into_iter().enumerate() {
        let id = NodeId::border_pillar(s as u8);
        assert_eq!(tree.node(id).pillar, Some(pillar));
        assert_eq!(tree.pillar_node(pillar), id);
    }
    let sector_pillars = [WindStep, BurningHeart, BloodMagic, PainIsPower];
    for (slot, pillar) in sector_pillars.into_iter().enumerate() {
        let id = NodeId::sector_pillar(slot as u8);
        assert_eq!(tree.node(id).pillar, Some(pillar));
        assert_eq!(tree.pillar_node(pillar), id);
        assert_eq!(tree.node(id).style, PILLAR_SECTORS[slot]);
    }
    assert_eq!(tree.pillar_node(Plague), NodeId::plague_pillar());
    for node in &tree.nodes {
        assert_eq!(node.pillar.is_some(), node.kind == NodeKind::Pillar);
    }
    for class in ClassId::ALL {
        let w = fresh(class);
        for pillar in Pillar::ALL {
            let path = w.path_to(tree.pillar_node(pillar)).unwrap();
            assert!(path.len() >= 6, "{class:?} {pillar:?} {}", path.len());
        }
    }
}

#[test]
fn every_house_gives_what_its_kind_should_and_covers_all_stats_and_tags() {
    let data = data();
    let tree = &data.tree;
    let mut seen_stats = HashSet::new();
    let mut seen_tags = HashSet::new();
    for node in &tree.nodes {
        let id = node.id;
        assert!(!node.name.trim().is_empty() && !node.text.trim().is_empty(), "{id:?}");
        for line in node.name.lines().chain(node.text.lines()) {
            assert!(line.chars().count() <= 45, "{id:?}: {line}");
        }
        let stat_worth: f32 = node.stats.iter().map(|&(k, v)| v / tree.small(k)).sum();
        let tag_worth: f32 = node.tags.iter().map(|&(_, v)| v / tree.tag_small()).sum();
        let worth = stat_worth + tag_worth;
        match node.kind {
            NodeKind::Small => {
                assert_eq!(node.stats.len() + node.tags.len(), 1, "{id:?}");
                assert!((worth - 1.0).abs() < 0.001, "{id:?} {worth}");
            }
            NodeKind::Notable => {
                assert!((1..=3).contains(&(node.stats.len() + node.tags.len())), "{id:?}");
                assert!((2.5..=3.5).contains(&worth), "{id:?} {worth}");
            }
            NodeKind::Gate | NodeKind::Pillar => {
                assert!(node.stats.is_empty() && node.tags.is_empty(), "{id:?}");
            }
        }
        for &(k, _) in &node.stats {
            seen_stats.insert(k);
        }
        for &(t, _) in &node.tags {
            seen_tags.insert(t);
        }
    }
    assert_eq!(seen_stats.len(), AffixKind::ALL.len(), "faltou algum dos 30 status");
    assert_eq!(seen_tags.len(), Tag::ALL.len(), "faltou alguma das 9 categorias de skill");
    assert_eq!(tree.says(Life, 0.03), "+3% de vida máxima");
    assert_eq!(tree.says(Keen, 0.015), "+1,5% de chance de crítico");
    assert_eq!(tree.says(Mana, 10.0), "+10 de mana máxima");
    assert_eq!(tree.tag_says(Tag::Ambush, 0.16), "+16% de dano de skills de Emboscada");
    assert_eq!(tree.tag_says(Tag::Elemental, 0.08), "+8% de dano de skills Elementais");
}

#[test]
fn skill_category_nodes_buff_only_matching_skills_and_stack_across_tags() {
    // 1) Emboscada (Assassino): aumenta Passo Sombrio e Kunai, mas não aumenta Roda.
    let measure = |class: ClassId, skill: SkillId, take: &[NodeId]| -> i32 {
        let mut w = arena_with(class, SwordId::VentoRaso);
        w.player.level = 500;
        w.player.points = 30;
        w.player.facing = Dir8::Right;
        for &id in take {
            w.take_node(id).unwrap();
        }
        w.player.mana = w.player.max_mana;
        equip_skill(&mut w, skill);
        dummy(&mut w, vec2(24.0, 0.0));
        let evs = tap(&mut w, SKILL, 60);
        hits(&evs).into_iter().sum()
    };

    // Caminho até o nó de Emboscada (main_cluster(1, 0)): gate 1 -> arm_off -> hub -> main(1,0).
    let before_ambush = NodeId::hub(1);
    let ambush_small = NodeId::main_cluster(1, 0);
    let ambush_notable = NodeId::main_cluster(1, 3); // Golpe Oculto (+16% Emboscada, +8% Crítico)

    let shadow_base = measure(ClassId::Assassin, SkillId::PassoSombrio, &[before_ambush]);
    let shadow_buffed = measure(ClassId::Assassin, SkillId::PassoSombrio, &[ambush_small]);
    let roda_base = measure(ClassId::Assassin, SkillId::Roda, &[before_ambush]);
    let roda_with_ambush = measure(ClassId::Assassin, SkillId::Roda, &[ambush_small]);
    assert!(
        (shadow_buffed as f32 / shadow_base as f32 - 1.08).abs() < 0.02,
        "PassoSombrio com +8% Emboscada: {shadow_base} -> {shadow_buffed}"
    );
    assert_eq!(roda_with_ambush, roda_base, "Roda não tem tag Emboscada");

    // Empilhando mais Emboscada (main(1,0) +8%, main(1,1) +8%, main(1,3) +16% = +32%).
    let shadow_stacked = measure(ClassId::Assassin, SkillId::PassoSombrio, &[ambush_notable]);
    assert!(
        (shadow_stacked as f32 / shadow_base as f32 - 1.32).abs() < 0.02,
        "PassoSombrio com +32% Emboscada: {shadow_base} -> {shadow_stacked}"
    );

    // 2) Elemental (Mago): aumenta Bola de Fogo, não aumenta Risco.
    let before_elem = NodeId::hub(2);
    let elem_small = NodeId::main_cluster(2, 0);
    let fire_base = measure(ClassId::Mage, SkillId::BolaDeFogo, &[before_elem]);
    let fire_buffed = measure(ClassId::Mage, SkillId::BolaDeFogo, &[elem_small]);
    let risco_base = measure(ClassId::Mage, SkillId::Risco, &[before_elem]);
    let risco_with_elem = measure(ClassId::Mage, SkillId::Risco, &[elem_small]);
    assert!(
        fire_buffed > fire_base,
        "BolaDeFogo deve subir com Elemental: {fire_base} -> {fire_buffed}"
    );
    assert_eq!(risco_with_elem, risco_base, "Risco não é Elemental");
}

#[test]
fn a_distant_house_shows_the_shortest_way_and_takes_all_of_it() {
    let mut w = at_level(ClassId::Ronin, 5);
    let goal = NodeId::main_cluster(0, 2);
    let way = w.path_to(goal).unwrap();
    assert_eq!(way.len(), 4);
    assert_eq!(w.player.points, 4);
    assert_eq!(w.take_node(goal), Ok(4));
    assert_eq!(w.player.points, 0);
    assert_eq!(w.player.tree_nodes().len(), 4);
    assert!(way.iter().all(|&id| w.player.taken(id)));
    assert_eq!(w.path_to(goal), None);
    assert_eq!(w.take_node(goal), Err(TreeRefusal::Taken));
    assert_eq!(w.take_node(NodeId::gate(0)), Err(TreeRefusal::Taken));
    w.player.points = 1;
    let far = NodeId::main_cluster(0, 6);
    assert_eq!(w.take_node(far), Err(TreeRefusal::Points(2)));
    assert_eq!((w.player.points, w.player.tree_nodes().len()), (1, 4));
    assert_eq!(w.path_to(NodeId(NODES as u8)), None);
    assert_eq!(w.take_node(NodeId(255)), Err(TreeRefusal::Unknown));
    assert!(!w.player.taken(NodeId(240)));
}

#[test]
fn the_other_gates_are_passage_that_costs_a_point() {
    let mut w = at_level(ClassId::Ronin, 4);
    let gate = NodeId::gate(1);
    let way = w.path_to(gate).unwrap();
    assert_eq!(way, [NodeId::ring(0, 0), NodeId::ring(0, 1), gate]);
    let before = w.player.stat_raw(Stride);
    assert_eq!(w.take_node(gate), Ok(3));
    assert_eq!(w.player.stat_raw(Stride), before);
    assert!(w.data.tree.node(gate).stats.is_empty());
}

#[test]
fn the_houses_add_to_the_same_sheet_as_the_pieces() {
    let mut w = at_level(ClassId::Ronin, 10);
    let goal = NodeId::starter_notable(0); // arm_off (+4% Edge) + Fio da Lâmina (+4% Edge, +2% Haste, +8% Cruel)
    let edge_before = w.player.stat(Edge);
    assert_eq!(w.take_node(goal), Ok(2));
    let data = w.data.clone();
    let from_tree = |w: &World, kind| -> Vec<f32> {
        let sources = w.player.sources(kind, &data).into_iter();
        sources.filter(|s| s.0 == Source::Tree).map(|s| s.1).collect()
    };
    let edge = from_tree(&w, Edge);
    assert_eq!(edge.len(), 1);
    assert!((edge[0] - 0.08).abs() < 1e-6);
    assert!((w.player.stat(Edge) - edge_before - 0.08).abs() < 1e-6);
    let mut gear = w.roll_gear(Item::Wear(Slot::Helm, Family::Wanderer), Rarity::Rare);
    gear.affixes = vec![Affix { kind: Edge, tier: 1, value: 100 }];
    (gear.ethereal, gear.effect) = (false, None);
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.wear(id));
    assert!((w.player.stat(Edge) - edge_before - 0.18).abs() < 1e-6);
    let total: f32 = w.player.sources(Edge, &data).iter().map(|s| s.1).sum();
    assert!((total - w.player.stat_raw(Edge)).abs() < 1e-6);
    assert_eq!(w.return_node(goal), Ok(0));
    assert!((w.player.stat(Edge) - edge_before - 0.14).abs() < 1e-6);
}

#[test]
fn a_blow_keeps_the_houses_it_started_with() {
    let far = NodeId::starter_notable(0);
    let hit = |when: u8| {
        let mut w = arena(SwordId::VentoRaso);
        w.player.level = 20;
        w.player.points = 30;
        dummy(&mut w, vec2(16.0, 0.0));
        if when == 1 {
            assert!(w.take_node(far).is_ok());
        }
        let mut events = w.step(&LIGHT);
        assert!(matches!(w.player.action, Action::Attack(_)));
        if when == 2 {
            assert!(w.take_node(far).is_ok());
        }
        events.extend(run(&mut w, NONE, 30));
        hits(&events)[0]
    };
    assert!(hit(1) > hit(0));
    assert_eq!(hit(2), hit(0));
}

#[test]
fn a_life_house_raises_the_maximum_without_healing() {
    let mut w = at_level(ClassId::Knight, 20);
    let goal = NodeId::arm_vit(4);
    w.player.hp = 7.0;
    w.player.stamina = 3.0;
    w.player.mana = 2.0;
    let max = w.player.max_hp;
    assert_eq!(w.take_node(goal), Ok(1));
    assert!((w.player.max_hp - max * 1.03).abs() < 0.01);
    assert_eq!((w.player.hp, w.player.stamina, w.player.mana), (7.0, 3.0, 2.0));
    w.player.hp = w.player.max_hp;
    w.player.workshop.fragments = 5;
    assert!(w.return_node(goal).is_ok());
    assert_eq!(w.player.max_hp, max);
    assert_eq!(w.player.hp, max, "o que passa do máximo some");
}

#[test]
fn breath_and_mana_houses_do_not_fill_what_they_add() {
    let mut w = at_level(ClassId::Ronin, 30);
    let (stamina, mana) = (w.player.max_stamina, w.player.max_mana);
    let breath = NodeId::highway(3, 0);
    let well = NodeId::main_cluster(3, 0);
    assert!(w.take_node(breath).is_ok());
    assert!(w.take_node(well).is_ok());
    assert!(w.player.max_stamina >= stamina + 5.0);
    assert!(w.player.max_mana >= mana + 5.0);
    assert_eq!((w.player.stamina, w.player.mana), (stamina, mana));
    w.player.workshop.fragments = 1000;
    assert!(w.return_all().is_ok());
    assert_eq!((w.player.max_stamina, w.player.max_mana), (stamina, mana));
}

#[test]
fn a_house_cannot_be_returned_if_another_would_be_left_loose() {
    let mut w = at_level(ClassId::Ronin, 8);
    let goal = NodeId::starter_notable(0);
    assert_eq!(w.take_node(goal), Ok(2));
    let first = NodeId::arm_off(0);
    assert_eq!(w.can_return(first), Err(TreeRefusal::Strands));
    assert_eq!(w.return_node(first), Err(TreeRefusal::Strands));
    assert_eq!(w.return_node(NodeId::gate(0)), Err(TreeRefusal::Gate));
    assert_eq!(w.return_node(NodeId::arm_vit(0)), Err(TreeRefusal::NotTaken));
    assert_eq!(w.return_node(NodeId(250)), Err(TreeRefusal::Unknown));
    assert_eq!(w.player.tree_nodes().len(), 2);
    assert_eq!(w.return_node(goal), Ok(0));
    assert_eq!((w.player.tree_nodes().len(), w.player.points), (1, 6));
}

#[test]
fn a_house_with_two_ways_back_can_be_returned() {
    let mut w = at_level(ClassId::Ronin, 20);
    assert_eq!(w.take_node(NodeId::starter_notable(0)), Ok(2));
    assert_eq!(w.can_return(NodeId::arm_off(0)), Err(TreeRefusal::Strands));
    assert_eq!(w.take_node(NodeId::arm_vit(0)), Ok(1));
    w.player.workshop.fragments = 10;
    assert_eq!(w.can_return(NodeId::arm_off(0)), Ok(5));
    assert_eq!(w.can_return(NodeId::starter_notable(0)), Ok(5));
}

#[test]
fn returning_is_free_up_to_level_ten_and_then_costs_fragments() {
    let mut w = at_level(ClassId::Ronin, 10);
    let goal = NodeId::starter_notable(0);
    assert_eq!(w.take_node(goal), Ok(2));
    assert_eq!(w.can_return(goal), Ok(0));
    assert_eq!(w.return_all_price(), 0);
    while w.player.level < 11 {
        w.player.gain_xp(50);
    }
    assert_eq!(w.can_return(goal), Err(TreeRefusal::Fragments(5)));
    assert_eq!(w.return_all_price(), 10);
    assert_eq!(w.return_all(), Err(TreeRefusal::Fragments(10)));
    w.player.workshop.fragments = 12;
    assert_eq!(w.can_return(goal), Ok(5));
    assert_eq!(w.return_node(goal), Ok(5));
    assert_eq!(w.player.workshop.fragments, 7);
    assert_eq!(w.return_all(), Ok(5));
    assert_eq!(w.player.workshop.fragments, 2);
    assert_eq!((w.player.points, w.player.tree_nodes().len()), (10, 0));
    assert_eq!(w.return_all(), Ok(0));
}

fn dressed_up(class: ClassId, seed: u64) -> World {
    let mut w = at_level(class, 40);
    for (slot, ethereal) in [(Slot::Glove, true), (Slot::Helm, true), (Slot::Boot, false)] {
        let mut gear = w.roll_gear(Item::Wear(slot, Family::Wanderer), Rarity::Celestial);
        gear.ethereal = ethereal;
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
    }
    if seed.is_multiple_of(5) {
        let item = Item::Amulet(CharmKind::Shell);
        let mut gear = w.roll_gear(item, Rarity::Mythic);
        gear.effect = Some(laminas_core::gear::Effect::EtherealBody);
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
    }
    w.player.workshop.fragments = 100_000;
    w
}

#[test]
fn taking_and_returning_at_random_never_loses_points_nor_heals() {
    for seed in 0..60_u64 {
        let class = ClassId::ALL[seed as usize % 7];
        let mut w = dressed_up(class, seed);
        let mut rng = Rng::new(seed + 1);
        let total = w.player.points;
        let base = w.player.bonus.sheet;
        let gate = w.data.tree.gate_of(class);
        for turn in 0..300 {
            let p = &mut w.player;
            p.hp = p.max_hp * (rng.below(101).max(1) as f32 / 100.0);
            p.ward = p.max_ward * (rng.below(101).max(1) as f32 / 100.0);
            p.mana = p.max_mana * (rng.below(101).max(1) as f32 / 100.0);
            p.stamina = p.max_stamina * (rng.below(101).max(1) as f32 / 100.0);
            let before = (p.hp, p.ward, p.mana, p.stamina);
            let points = p.points;
            let held = p.tree_nodes().to_vec();
            let fragments = p.workshop.fragments;
            let what = rng.below(20);
            if what == 0 {
                let price = w.return_all_price();
                assert_eq!(w.return_all(), Ok(price), "{seed} {turn}");
                assert_eq!(price, 5 * held.len() as u32);
                assert_eq!(w.player.bonus.sheet, base);
            } else if what < 8 && !held.is_empty() {
                let id = held[rng.below(held.len())];
                match w.return_node(id) {
                    Ok(price) => assert_eq!(price, 5),
                    Err(why) => assert_eq!(why, TreeRefusal::Strands, "{seed} {turn}"),
                }
            } else {
                let id = NodeId(rng.below(NODES) as u8);
                let way = w.path_to(id);
                match w.take_node(id) {
                    Ok(cost) => assert_eq!(Some(cost), way.map(|w| w.len())),
                    Err(TreeRefusal::Points(need)) => assert!(need > points),
                    Err(why) => assert_eq!(why, TreeRefusal::Taken, "{seed} {turn}"),
                }
            }
            let p = &w.player;
            let taken = p.tree_nodes();
            assert_eq!(p.points + taken.len() as u32, total, "{seed} {turn}");
            assert!(p.workshop.fragments <= fragments);
            assert!(taken.windows(2).all(|w| w[0] < w[1]), "{seed} {turn}");
            assert!(!taken.contains(&gate));
            let joined = reached(&w.data.tree, gate, |id| p.taken(id));
            assert_eq!(joined.len(), taken.len() + 1, "{seed} {turn}");
            assert!(p.hp > 0.0 && p.hp <= before.0, "{seed} {turn}");
            assert!(p.ward <= before.1, "{seed} {turn}");
            assert!(p.mana <= before.2, "{seed} {turn}");
            assert!(p.stamina <= before.3, "{seed} {turn}");
            assert!(p.hp <= p.max_hp && p.ward <= p.max_ward);
            assert!(p.mana <= p.max_mana && p.stamina <= p.max_stamina);
        }
        w.return_all().unwrap();
        assert_eq!(w.player.points, total);
        assert_eq!(w.player.bonus.sheet, base);
    }
}

#[test]
fn a_pillar_is_answered_while_its_house_is_taken() {
    let mut w = at_level(ClassId::Ronin, 40);
    let id = w.data.tree.pillar_node(Pillar::AllOrNothing);
    assert!(!w.player.pillar(Pillar::AllOrNothing));
    assert!(w.take_node(id).is_ok());
    assert!(w.player.pillar(Pillar::AllOrNothing));
    assert!(Pillar::ALL.iter().skip(1).all(|&p| !w.player.pillar(p)));
    w.player.workshop.fragments = 5;
    assert_eq!(w.return_node(id), Ok(5));
    assert!(!w.player.pillar(Pillar::AllOrNothing));
}

#[test]
fn a_robot_with_a_list_of_stats_spends_every_point_on_them() {
    let mut w = at_level(ClassId::Ronin, 30);
    while w.grow_towards(&[Edge, Cruel]) {}
    assert_eq!(w.player.points, 0);
    assert_eq!(w.player.tree_nodes().len(), 29);
    assert!(w.player.stat(Edge) >= 0.25, "{}", w.player.stat(Edge));
    assert!(!w.grow_towards(&[Edge]));
    let mut w = at_level(ClassId::Archer, 30);
    let life = w.player.max_hp;
    while w.grow_towards(&[Life]) {}
    assert!(w.player.max_hp > life * 1.25, "{} {life}", w.player.max_hp);
}

fn load(text: &str) -> Result<World, SaveError> {
    from_text(text, data(), all_lands())
}

fn grown() -> World {
    let mut w = at_level(ClassId::Knight, 12);
    assert!(w.take_node(NodeId::main_cluster(4, 2)).is_ok());
    assert!(w.take_node(NodeId::gate(3)).is_ok());
    w.player.hp = w.player.max_hp;
    w
}

#[test]
fn the_tree_survives_closing_the_game() {
    let w = grown();
    let text = to_text(&w);
    assert!(text.contains("version: 10"), "{text}");
    let again = load(&text).unwrap();
    assert_eq!(again.player.tree_nodes(), w.player.tree_nodes());
    assert_eq!(again.player.points, w.player.points);
    assert_eq!(again.player.bonus.sheet, w.player.bonus.sheet);
    assert_eq!(again.player.bonus.tag_damage, w.player.bonus.tag_damage);
    assert_eq!(again.player.max_hp, w.player.max_hp);
    assert_eq!(again.player.max_stamina, w.player.max_stamina);
}

fn with_houses(houses: &[u8], points: u32) -> String {
    let w = grown();
    let text = to_text(&w);
    let start = text.find("    tree: [").expect("a lista de casas");
    let end = start + text[start..].find("],\n").expect("o fim da lista") + 3;
    let list: Vec<String> = houses.iter().map(u8::to_string).collect();
    let list = format!("    tree: [{}],\n", list.join(", "));
    let text = format!("{}{list}{}", &text[..start], &text[end..]);
    text.replacen(&format!("points: {}", w.player.points), &format!("points: {points}"), 1)
}

#[test]
fn a_save_with_impossible_houses_is_refused() {
    let w = grown();
    let houses: Vec<u8> = w.player.tree_nodes().iter().map(|id| id.0).collect();
    let spent = houses.len() as u32;
    let total = w.player.points + spent;
    assert!(load(&with_houses(&houses, w.player.points)).is_ok());
    let refused = |houses: &[u8], points| {
        let why = load(&with_houses(houses, points)).err();
        assert!(matches!(why, Some(SaveError::Unreadable(_))), "{houses:?} {points}: {why:?}");
    };
    refused(&[NodeId::border_pillar(0).0], total - 1);
    let mut twice = houses.clone();
    twice.push(houses[0]);
    refused(&twice, total - spent - 1);
    let mut own = houses.clone();
    own.push(4);
    refused(&own, total - spent - 1);
    let mut unknown = houses.clone();
    unknown.push(240);
    refused(&unknown, total - spent - 1);
    refused(&houses, total - spent + 1);
    refused(&houses, u32::MAX);
    refused(&[], 0);
}

#[test]
fn saves_of_version_seven_are_refused() {
    let seven = to_text(&grown()).replacen("version: 10", "version: 7", 1);
    assert_eq!(load(&seven).err(), Some(SaveError::Version(7)));
}
