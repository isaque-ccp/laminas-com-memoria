//! A árvore de passivas: a forma da roda, o que as casas dão, pegar, devolver e salvar.

mod common;

use std::collections::{HashSet, VecDeque};

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Family, Slot};
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::{Rng, vec2};
use laminas_core::player::Action;
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::stats::Source;
use laminas_core::tree::{Lane, NODES, NodeId, NodeKind, Pillar, Tree, TreeRefusal};
use laminas_core::workshop::Item;
use laminas_core::world::World;

use AffixKind::*;

fn all() -> impl Iterator<Item = NodeId> {
    (0..NODES as u8).map(NodeId)
}

/// Quem está ligado a `from`, passando só por quem `open` deixa.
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

/// Uma partida recém-criada, de qualquer classe.
fn fresh(class: ClassId) -> World {
    World::new_game(data(), all_lands(), class, 3)
}

/// Um jogador no nível, sem pontos gastos.
fn at_level(class: ClassId, level: u32) -> World {
    let mut w = fresh(class);
    while w.player.level < level {
        w.player.gain_xp(50);
    }
    w
}

#[test]
fn the_wheel_has_188_houses_of_four_kinds() {
    let tree = data().tree;
    assert_eq!(tree.nodes.len(), NODES);
    assert_eq!(NODES, 188);
    let count = |kind| tree.nodes.iter().filter(|n| n.kind == kind).count();
    assert_eq!(count(NodeKind::Gate), 8);
    assert_eq!(count(NodeKind::Pillar), 12);
    assert_eq!(count(NodeKind::Small) + count(NodeKind::Notable), 168);
    // Seis notáveis nos caminhos de cada estilo e uma em cada fronteira.
    assert_eq!(count(NodeKind::Notable), 8 * 6 + 8);
    for (i, node) in tree.nodes.iter().enumerate() {
        assert_eq!(node.id, NodeId(i as u8));
        assert!(node.style < 8);
    }
}

#[test]
fn the_numbers_come_from_the_shape() {
    let tree = data().tree;
    for style in 0..8 {
        assert_eq!(NodeId::gate(style), NodeId(style));
        assert_eq!(tree.node(NodeId::gate(style)).kind, NodeKind::Gate);
        assert_eq!(NodeId::ring(style, 0), NodeId(8 + 2 * style));
        for (lane, len, start) in [(Lane::Left, 5, 0), (Lane::Middle, 7, 5), (Lane::Right, 5, 12)] {
            assert_eq!(lane.len(), len);
            for i in 0..len {
                let id = NodeId::lane(style, lane, i);
                assert_eq!(id, NodeId(24 + 17 * style + start + i));
                assert_eq!(tree.node(id).style, style);
                let want = match (lane, i) {
                    (Lane::Middle, 6) => NodeKind::Pillar,
                    (Lane::Middle, 2 | 5) => NodeKind::Notable,
                    (Lane::Left | Lane::Right, 2 | 4) => NodeKind::Notable,
                    _ => NodeKind::Small,
                };
                assert_eq!(tree.node(id).kind, want, "{id:?}");
            }
        }
        for i in 0..3 {
            let id = NodeId::border(style, i);
            assert_eq!(id, NodeId(160 + 3 * style + i));
            let want = if i == 1 { NodeKind::Notable } else { NodeKind::Small };
            assert_eq!(tree.node(id).kind, want);
        }
    }
    for n in 184..188 {
        assert_eq!(tree.node(NodeId(n)).kind, NodeKind::Pillar);
    }
}

#[test]
fn the_links_follow_the_design() {
    let tree = data().tree;
    let linked = |a: NodeId, b: NodeId| tree.next_to(a).contains(&b);
    let mut expected = Vec::new();
    for style in 0..8_u8 {
        let next = (style + 1) % 8;
        let (a, b) = (NodeId::ring(style, 0), NodeId::ring(style, 1));
        expected.extend([(NodeId::gate(style), a), (a, b), (b, NodeId::gate(next))]);
        for lane in [Lane::Left, Lane::Middle, Lane::Right] {
            expected.push((NodeId::gate(style), NodeId::lane(style, lane, 0)));
            for i in 1..lane.len() {
                expected.push((NodeId::lane(style, lane, i - 1), NodeId::lane(style, lane, i)));
            }
        }
        // O fim dos caminhos dos lados se liga à quinta casa do meio.
        let fifth = NodeId::lane(style, Lane::Middle, 4);
        expected.push((NodeId::lane(style, Lane::Left, 4), fifth));
        expected.push((NodeId::lane(style, Lane::Right, 4), fifth));
        // A fronteira liga a segunda casa dos dois caminhos vizinhos.
        let [one, two, three] = [0, 1, 2].map(|i| NodeId::border(style, i));
        expected.push((NodeId::lane(style, Lane::Right, 1), one));
        expected.extend([(one, two), (two, three)]);
        expected.push((three, NodeId::lane(next, Lane::Left, 1)));
        if style % 2 == 0 {
            expected.push((two, NodeId(184 + style / 2)));
        }
    }
    assert_eq!(tree.links.len(), expected.len());
    for (a, b) in expected {
        assert!(linked(a, b) && linked(b, a), "{a:?} {b:?}");
    }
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
}

#[test]
fn every_house_is_reachable_from_every_gate() {
    let tree = data().tree;
    for gate in 0..8 {
        assert_eq!(reached(&tree, NodeId(gate), |_| true).len(), NODES, "portão {gate}");
    }
}

#[test]
fn no_two_houses_sit_on_top_of_each_other() {
    let tree = data().tree;
    for (i, a) in tree.nodes.iter().enumerate() {
        for b in &tree.nodes[i + 1..] {
            let gap = (a.pos.0 - b.pos.0).hypot(a.pos.1 - b.pos.1);
            assert!(gap >= 14.0, "{:?} e {:?} a {gap}", a.id, b.id);
        }
    }
    // O Crítico fica no alto, e a roda gira no sentido do relógio.
    let gate = |s| tree.node(NodeId::gate(s)).pos;
    assert!(gate(0).1 < 0.0 && gate(0).0.abs() < 0.01);
    assert!(gate(2).0 > 0.0 && gate(2).1.abs() < 0.01);
}

#[test]
fn the_gates_belong_to_the_seven_classes() {
    let tree = data().tree;
    let table = [
        (ClassId::Ronin, 0),
        (ClassId::Assassin, 1),
        (ClassId::Mage, 3),
        (ClassId::Monk, 4),
        (ClassId::Knight, 5),
        (ClassId::Berserker, 6),
        (ClassId::Archer, 7),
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
fn each_pillar_sits_once_at_the_end_of_its_way() {
    use Pillar::*;
    let tree = data().tree;
    let middle = [
        AllOrNothing, WindStep, Plague, BurningHeart, BloodMagic, Rampart, SureBlow, RedPact,
    ];
    for (style, pillar) in middle.into_iter().enumerate() {
        let id = NodeId::lane(style as u8, Lane::Middle, 6);
        assert_eq!(tree.node(id).pillar, Some(pillar));
        assert_eq!(tree.pillar_node(pillar), id);
    }
    for (n, pillar) in [PhantomBlade, Fever, MindOverFlesh, PainIsPower].into_iter().enumerate() {
        assert_eq!(tree.pillar_node(pillar), NodeId(184 + n as u8));
        assert_eq!(tree.node(NodeId(184 + n as u8)).pillar, Some(pillar));
    }
    for node in &tree.nodes {
        assert_eq!(node.pillar.is_some(), node.kind == NodeKind::Pillar);
    }
    assert_eq!(Pillar::ALL.len(), 12);
}

#[test]
fn a_pillar_costs_seven_points_along_a_style_and_five_across_a_border() {
    let tree = data().tree;
    for class in ClassId::ALL {
        let w = fresh(class);
        let mine = tree.gate_of(class).0;
        for pillar in Pillar::ALL {
            let path = w.path_to(tree.pillar_node(pillar)).unwrap();
            assert!(path.len() >= 5, "{class:?} {pillar:?} {}", path.len());
        }
        let own = w.path_to(NodeId::lane(mine, Lane::Middle, 6)).unwrap();
        assert_eq!(own.len(), 7, "{class:?}");
    }
    // Os dois estilos de um pilar de fronteira chegam a ele com cinco.
    let ronin = fresh(ClassId::Ronin);
    assert_eq!(ronin.path_to(NodeId(184)).unwrap().len(), 5);
    let assassin = fresh(ClassId::Assassin);
    assert_eq!(assassin.path_to(NodeId(184)).unwrap().len(), 5);
}

#[test]
fn every_house_gives_what_its_kind_should() {
    let data = data();
    let tree = &data.tree;
    for node in &tree.nodes {
        let id = node.id;
        assert!(!node.name.trim().is_empty() && !node.text.trim().is_empty(), "{id:?}");
        for line in node.name.lines().chain(node.text.lines()) {
            assert!(line.chars().count() <= 45, "{id:?}: {line}");
        }
        let worth: f32 = node.stats.iter().map(|&(k, v)| v / tree.small(k)).sum();
        match node.kind {
            NodeKind::Small => {
                assert_eq!(node.stats.len(), 1, "{id:?}");
                assert!((worth - 1.0).abs() < 0.001, "{id:?} {worth}");
            }
            NodeKind::Notable => {
                assert!((1..=3).contains(&node.stats.len()), "{id:?}");
                assert!((1.999..=3.001).contains(&worth), "{id:?} {worth}");
            }
            NodeKind::Gate | NodeKind::Pillar => assert!(node.stats.is_empty(), "{id:?}"),
        }
        for (i, stat) in node.stats.iter().enumerate() {
            assert!(node.stats[..i].iter().all(|s| s.0 != stat.0), "{id:?}");
        }
    }
    // A medida de cada casa pequena, como na tabela do desenho.
    let table = [
        (Edge, 0.04), (Fire, 0.06), (Venom, 0.06), (Blood, 0.06), (Skill, 0.05), (Weight, 0.08),
        (Life, 0.03), (Ward, 0.05), (Mana, 5.0), (Breath, 5.0), (Guard, 0.01), (Keen, 0.015),
        (Cruel, 0.08), (Haste, 0.02), (Burn, 0.04), (Poison, 0.04), (Bleed, 0.04), (Linger, 0.08),
        (Area, 0.04), (ManaHit, 0.06), (LifeHit, 0.002), (Thirst, 0.01), (Mend, 0.05),
        (FireRes, 0.06), (BloodRes, 0.06), (VenomRes, 0.06), (Rhythm, 0.05), (Light, 0.03),
        (Stride, 0.02), (Luck, 0.05),
    ];
    assert_eq!(table.len(), AffixKind::ALL.len());
    for (kind, size) in table {
        assert!((tree.small(kind) - size).abs() < 1e-6, "{kind:?}");
    }
    assert_eq!(tree.says(Life, 0.03), "+3% de vida máxima");
    assert_eq!(tree.says(Keen, 0.015), "+1,5% de chance de crítico");
    assert_eq!(tree.says(Mana, 10.0), "+10 de mana máxima");
    assert_eq!(tree.says(Light, 0.06), "Esquiva 6% mais barata");
    let crit = tree.node(NodeId::lane(0, Lane::Left, 0));
    assert_eq!((crit.name.as_str(), crit.text.as_str()), ("Chance de crítico", "+1,5% de chance de crítico"));
}

#[test]
fn the_three_ways_of_each_style_keep_their_theme() {
    let tree = data().tree;
    let res = [FireRes, BloodRes, VenomRes];
    let themes: [[&[AffixKind]; 3]; 8] = [
        [&[Keen], &[Edge, Cruel], &[Haste]],
        [&[Light, Stride], &[Breath, Rhythm, Haste], &[Luck, Thirst, res[0], res[1], res[2]]],
        [&[Poison, Linger], &[Venom], &[VenomRes, Life]],
        [&[Burn, Linger], &[Fire, Skill], &[FireRes, Area]],
        [&[Mana, ManaHit], &[Skill], &[Area, Ward]],
        [&[Ward, Mend], &[Life, Guard], &[res[0], res[1], res[2], Breath]],
        [&[Weight], &[Edge, Weight], &[Life, Haste]],
        [&[Bleed, Linger], &[Blood], &[LifeHit, Thirst, Mend]],
    ];
    for (style, ways) in themes.into_iter().enumerate() {
        for (lane, theme) in [Lane::Left, Lane::Middle, Lane::Right].into_iter().zip(ways) {
            for i in 0..lane.len() {
                let node = tree.node(NodeId::lane(style as u8, lane, i));
                if node.kind == NodeKind::Small {
                    assert!(theme.contains(&node.stats[0].0), "{:?} {:?}", node.id, node.stats);
                }
            }
        }
    }
}

#[test]
fn a_distant_house_shows_the_shortest_way_and_takes_all_of_it() {
    let mut w = at_level(ClassId::Ronin, 5);
    let goal = NodeId::lane(0, Lane::Middle, 3);
    let way = w.path_to(goal).unwrap();
    let expected: Vec<NodeId> = (0..4).map(|i| NodeId::lane(0, Lane::Middle, i)).collect();
    assert_eq!(way, expected);
    assert_eq!(w.player.points, 4);
    assert_eq!(w.take_node(goal), Ok(4));
    assert_eq!(w.player.points, 0);
    assert_eq!(w.player.tree_nodes(), expected);
    assert!(expected.iter().all(|&id| w.player.taken(id)));
    assert_eq!(w.path_to(goal), None);
    assert_eq!(w.take_node(goal), Err(TreeRefusal::Taken));
    assert_eq!(w.take_node(NodeId::gate(0)), Err(TreeRefusal::Taken));
    // Sem pontos para o caminho todo, nada é pego.
    w.player.points = 1;
    let far = NodeId::lane(0, Lane::Middle, 5);
    assert_eq!(w.take_node(far), Err(TreeRefusal::Points(2)));
    assert_eq!((w.player.points, w.player.tree_nodes().len()), (1, 4));
    // E a casa que não existe é recusada.
    assert_eq!(w.path_to(NodeId(188)), None);
    assert_eq!(w.take_node(NodeId(255)), Err(TreeRefusal::Unknown));
    assert!(!w.player.taken(NodeId(200)));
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
    let goal = NodeId::lane(0, Lane::Middle, 2);
    let (edge_before, cruel_before) = (w.player.stat(Edge), w.player.stat(Cruel));
    assert_eq!(w.take_node(goal), Ok(3));
    let data = w.data.clone();
    let from_tree = |w: &World, kind| -> Vec<f32> {
        let sources = w.player.sources(kind, &data).into_iter();
        sources.filter(|s| s.0 == Source::Tree).map(|s| s.1).collect()
    };
    // 4% da pequena e 4% da notável, em uma parcela só.
    let edge = from_tree(&w, Edge);
    assert_eq!(edge.len(), 1);
    assert!((edge[0] - 0.08).abs() < 1e-6);
    assert!((w.player.stat(Edge) - edge_before - 0.08).abs() < 1e-6);
    assert!((w.player.stat(Cruel) - cruel_before - 0.24).abs() < 1e-6);
    let mut gear = w.roll_gear(Item::Wear(Slot::Helm, Family::Wanderer), Rarity::Rare);
    gear.affixes = vec![Affix { kind: Edge, tier: 1, value: 100 }];
    (gear.ethereal, gear.effect) = (false, None);
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.wear(id));
    assert!((w.player.stat(Edge) - edge_before - 0.18).abs() < 1e-6);
    let total: f32 = w.player.sources(Edge, &data).iter().map(|s| s.1).sum();
    assert!((total - w.player.stat_raw(Edge)).abs() < 1e-6);
    // Devolvendo, a soma volta ao que era.
    assert_eq!(w.return_node(goal), Ok(0));
    assert!((w.player.stat(Cruel) - cruel_before - 0.08).abs() < 1e-6);
}

#[test]
fn a_blow_keeps_the_houses_it_started_with() {
    let far = NodeId::lane(0, Lane::Middle, 5);
    // 0: sem casas; 1: pegas antes do golpe; 2: pegas com o golpe no ar.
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
    let goal = NodeId::lane(5, Lane::Middle, 0);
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
    let breath = NodeId::lane(1, Lane::Middle, 0);
    let well = NodeId::lane(4, Lane::Left, 0);
    assert!(w.take_node(breath).is_ok());
    assert!(w.take_node(well).is_ok());
    // O caminho até lá pode passar por outras casas de fôlego e de mana.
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
    let goal = NodeId::lane(0, Lane::Left, 2);
    assert_eq!(w.take_node(goal), Ok(3));
    let first = NodeId::lane(0, Lane::Left, 0);
    assert_eq!(w.can_return(first), Err(TreeRefusal::Strands));
    assert_eq!(w.return_node(first), Err(TreeRefusal::Strands));
    assert_eq!(w.return_node(NodeId::gate(0)), Err(TreeRefusal::Gate));
    assert_eq!(w.return_node(NodeId::lane(0, Lane::Right, 0)), Err(TreeRefusal::NotTaken));
    assert_eq!(w.return_node(NodeId(250)), Err(TreeRefusal::Unknown));
    assert_eq!(w.player.tree_nodes().len(), 3);
    assert_eq!(w.return_node(goal), Ok(0));
    assert_eq!((w.player.tree_nodes().len(), w.player.points), (2, 5));
}

#[test]
fn a_house_with_two_ways_back_can_be_returned() {
    let mut w = at_level(ClassId::Ronin, 20);
    // O caminho do meio e o da esquerda se encontram na quinta casa do meio: os dois fecham uma volta.
    assert_eq!(w.take_node(NodeId::lane(0, Lane::Middle, 4)), Ok(5));
    let second = NodeId::lane(0, Lane::Middle, 1);
    assert_eq!(w.can_return(second), Err(TreeRefusal::Strands));
    for i in (0..5).rev() {
        assert_eq!(w.take_node(NodeId::lane(0, Lane::Left, i)), Ok(1));
    }
    w.player.workshop.fragments = 10;
    assert_eq!(w.can_return(second), Ok(5));
    assert_eq!(w.can_return(NodeId::lane(0, Lane::Middle, 4)), Ok(5));
}

#[test]
fn returning_is_free_up_to_level_ten_and_then_costs_fragments() {
    let mut w = at_level(ClassId::Ronin, 10);
    let goal = NodeId::lane(0, Lane::Left, 1);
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

/// Uma partida com peças etéreas, para a vida, o escudo, a mana e o fôlego terem o que perder.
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
            p.ward = p.max_ward * (rng.below(101) as f32 / 100.0);
            p.mana = p.max_mana * (rng.below(101) as f32 / 100.0);
            p.stamina = p.max_stamina * (rng.below(101) as f32 / 100.0);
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
    assert_eq!(w.take_node(id), Ok(7));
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
    assert!(w.take_node(NodeId::lane(5, Lane::Middle, 3)).is_ok());
    assert!(w.take_node(NodeId::gate(4)).is_ok());
    w.player.hp = w.player.max_hp;
    w
}

#[test]
fn the_tree_survives_closing_the_game() {
    let w = grown();
    let text = to_text(&w);
    assert!(text.contains("version: 8"), "{text}");
    let again = load(&text).unwrap();
    assert_eq!(again.player.tree_nodes(), w.player.tree_nodes());
    assert_eq!(again.player.points, w.player.points);
    assert_eq!(again.player.bonus.sheet, w.player.bonus.sheet);
    assert_eq!(again.player.max_hp, w.player.max_hp);
    assert_eq!(again.player.max_stamina, w.player.max_stamina);
}

/// O save de `grown`, com a lista de casas trocada.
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
    // Solta: o fim de um caminho sem o começo.
    refused(&[NodeId::lane(0, Lane::Middle, 6).0], total - 1);
    // Repetida, o portão de graça e uma casa que não existe.
    let mut twice = houses.clone();
    twice.push(houses[0]);
    refused(&twice, total - spent - 1);
    let mut own = houses.clone();
    own.push(5);
    refused(&own, total - spent - 1);
    let mut unknown = houses.clone();
    unknown.push(200);
    refused(&unknown, total - spent - 1);
    // Pontos de mais e de menos.
    refused(&houses, total - spent + 1);
    refused(&houses, u32::MAX);
    refused(&[], 0);
}

#[test]
fn saves_of_version_seven_are_refused() {
    let seven = to_text(&grown()).replacen("version: 8", "version: 7", 1);
    assert_eq!(load(&seven).err(), Some(SaveError::Version(7)));
}
