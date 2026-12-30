//! Compara as espadas jogadas do jeito que cada uma pede.

mod common;

use common::*;
use laminas_core::blades::EDGE;
use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Affix, AffixKind, Effect, Family, Slot, Spot};
use laminas_core::input::Input;
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, Move};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const SECONDS: u32 = 30;

/// A arena com as espadas de verdade, e não as redondas dos outros testes.
fn real_arena(sword: SwordId) -> World {
    let mut w = arena_with(ClassId::Knight, sword);
    w.data = data();
    w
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

/// Dano por segundo em um alvo parado. Quem precisa defender recebe um golpe a cada 3 segundos.
fn damage_per_second(sword: SwordId, lights: Option<u8>) -> f32 {
    let mut w = real_arena(sword);
    dummy(&mut w, vec2(15.0, 0.0));
    let mut dealt = 0;
    for step in 0..SECONDS * 60 {
        w.player.pos = w.map.center();
        w.player.impacts = 0;
        w.player.hp = 100.0;
        w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
        let guards = matches!(sword, SwordId::EspinhoDaRainha | SwordId::Juramento);
        if guards && step % 180 == 0 {
            w.player.action = Action::Free;
            striking_skeleton(&mut w, 1.0, 3);
        }
        let input = if guards && step % 180 < 6 {
            GUARD
        } else if let Some(lights) = lights {
            repeat(&w, lights)
        } else {
            play(&w, sword)
        };
        for event in w.step(&input) {
            if let Event::Hit { id: 0, amount, .. } | Event::Echo { id: 0, amount, .. } = event {
                dealt += amount;
            }
        }
        w.enemies.truncate(1);
    }
    dealt as f32 / SECONDS as f32
}

#[test]
fn swords_get_stronger_from_realm_to_realm() {
    let all = SwordId::ALL.map(|id| (id, damage_per_second(id, None)));
    println!("{all:?}");
    let range = |mine: &[SwordId]| {
        let of = all
            .iter()
            .filter(|(id, _)| mine.contains(id))
            .map(|(_, d)| *d);
        (
            of.clone().fold(f32::INFINITY, f32::min),
            of.fold(0.0, f32::max),
        )
    };
    let of = |realm| SwordId::of(realm).collect::<Vec<_>>();
    // As do ferreiro, as das missões e as de cada reino.
    let steps = [
        range(&SwordId::STARTERS),
        range(&[SwordId::LuaPartida, SwordId::EspinhoDaRainha]),
        range(&of(Realm::Forge)),
        range(&of(Realm::Blood)),
        range(&of(Realm::Venom)),
    ];
    for (least, most) in steps {
        assert!(most < least * 1.20, "no mesmo degrau: de {least} a {most}");
    }
    for pair in steps.windows(2) {
        let ((_, below), (above, _)) = (pair[0], pair[1]);
        assert!(above > below * 1.05, "{above} contra {below}");
    }
    // A exclusiva do chefe nunca é a pior do reino dela, e a raridade não pula mais que um reino.
    for realm in Realm::ALL {
        let mine = all.iter().filter(|(id, _)| id.realm() == Some(realm));
        let (hers, others): (Vec<_>, Vec<_>) = mine.partition(|(id, _)| id.exclusive());
        let mean = others.iter().map(|(_, d)| d).sum::<f32>() / others.len() as f32;
        assert!(hers[0].1 > mean, "{:?} contra {mean}", hers[0]);
    }
    for pair in steps.windows(3) {
        let ((least, _), (_, best)) = (pair[0], pair[2]);
        assert!(least * EDGE[4] < best, "{least} lendária contra {best}");
    }
}

#[test]
fn the_last_drop_only_shines_with_life_at_risk() {
    let fight = |hp: f32| {
        let mut w = real_arena(SwordId::UltimaGota);
        dummy(&mut w, vec2(15.0, 0.0));
        let mut dealt = 0;
        for _ in 0..SECONDS * 60 {
            w.player.pos = w.map.center();
            w.player.impacts = 0;
            w.player.hp = hp;
            w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
            let input = play(&w, SwordId::UltimaGota);
            dealt += hits(&w.step(&input)).iter().sum::<i32>();
        }
        dealt as f32 / SECONDS as f32
    };
    let (healthy, dying) = (fight(100.0), fight(5.0));
    println!("Última Gota: {healthy} com vida, {dying} sem");
    assert!(healthy > dying * 1.05);
    // Sem vida para gastar, ela não passa das outras.
    let rivals = [
        SwordId::Podadeira,
        SwordId::FerraoRubro,
        SwordId::HasteCarmesim,
    ];
    let mean = rivals
        .map(|id| damage_per_second(id, None))
        .iter()
        .sum::<f32>()
        / 3.0;
    assert!(dying <= mean, "{dying} contra {mean}");
}

#[test]
fn repeating_one_combo_never_beats_playing_the_sword_well() {
    for id in SwordId::ALL {
        let well = damage_per_second(id, None);
        for lights in [1, 2] {
            let same = damage_per_second(id, Some(lights));
            println!("{id:?}: {well} bem jogada, {same} repetindo {lights}");
            assert!(same < well * 1.15, "{id:?} com {lights}");
            assert!(same > well * 0.5, "{id:?} com {lights} não vale nada");
        }
    }
}

/// Máximos de Fio e Precisão na entrega do equipamento (antes de 90fce7a).
/// A tabela dos orbes mudou tanto os valores quanto os espaços que os aceitam.
fn old_top(_: &World, kind: AffixKind, item: Item) -> Option<Affix> {
    use AffixKind::{Edge, Keen};
    let percent = match (kind, item.slot()) {
        (Edge, None) => 15,
        (Keen, None) => 9,
        (Edge, Some(Slot::Glove | Slot::Ring)) => 3,
        (Keen, Some(Slot::Ring | Slot::Amulet)) => 2,
        _ => return None,
    };
    Some(Affix { kind, tier: 5, value: percent * 10 })
}

type Maximum = fn(&World, AffixKind, Item) -> Option<Affix>;

/// O maior valor que um status alcança nesta peça, ou `None` se ele não sai nela.
fn top(w: &World, kind: AffixKind, item: Item) -> Option<Affix> {
    let def = &w.data.loot.affixes[kind as usize];
    let worth = if item.slot().is_none() { 2.0 } else { 1.0 };
    let value = (def.tiers[4].1 * worth * 10.0) as u32;
    def.spots.contains(&Spot::of(item)).then_some(Affix {
        kind,
        tier: 5,
        value,
    })
}

/// Guarda e veste uma celestial só com o que dá dano.
fn don_best(w: &mut World, item: Item, effect: Option<Effect>, maximum: Maximum) {
    let mut gear = w.roll_at(item, Rarity::Celestial, None, 30);
    let kinds = [AffixKind::Edge, AffixKind::Keen].into_iter();
    gear.affixes = kinds.filter_map(|kind| maximum(w, kind, item)).collect();
    gear.effect = effect;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    if item.slot().is_some() {
        assert!(w.wear(id));
    } else {
        assert!(w.player.equip_gear(0, id));
    }
}

/// O dano médio de um golpe leve de verdade: o sem crítico, mais a parte que o crítico soma.
fn mean_blow(w: &mut World, ready: fn(&mut World)) -> f32 {
    dummy(w, vec2(14.0, 0.0));
    let found = (0..40).map(|_| {
        ready(w);
        w.enemies[0].hp = 100_000_000.0;
        w.enemies[0].state = EnemyState::Recover { left: 100_000 };
        w.player.pos = w.map.center();
        w.player.facing = Dir8::Right;
        w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
        hits(&tap(w, LIGHT, 40))[0]
    });
    let plain = found.min().unwrap() as f32;
    plain * (1.0 + w.player.stat(AffixKind::Keen))
}

/// Deixa o efeito aceso antes de cada golpe.
type Ready = fn(&mut World);

#[test]
fn the_best_gear_stays_under_the_ceiling() {
    let sword = SwordId::VentoRaso;
    let start = || {
        let mut w = real_arena(sword);
        // Com muita força, os arredondamentos somem.
        w.player.level = 5001;
        w
    };
    // O teto da etapa 1: a espada celestial, os bônus de dano e a Precisão.
    let before = 1.25 * 1.48 * 1.09;
    // O teto mede só os bônus. A arma de referência também precisa estar no nível 30.
    let mut base = start();
    let mut plain = base.roll_at(Item::Weapon(sword), Rarity::Common, None, 30);
    plain.affixes.clear();
    let id = plain.id;
    base.collect_gear(plain, &mut Vec::new());
    assert!(base.player.equip_gear(0, id));
    let bare = mean_blow(&mut base, |_| {});

    let best = |kind, effect, maximum| {
        let mut w = start();
        don_best(&mut w, Item::Weapon(sword), effect, maximum);
        for slot in Slot::ALL {
            if slot != Slot::Amulet {
                don_best(&mut w, Item::Wear(slot, Family::Blood), None, maximum);
            }
        }
        don_best(&mut w, Item::Amulet(kind), None, maximum);
        w.flags.bragar = true;
        assert!(w.choose_boon(Boon::AnvilArm));
        w
    };
    let steady: [(Option<Effect>, Ready, f32); 3] = [
        (None, |_| {}, 1.16),
        (
            Some(Effect::Harvest),
            |w| w.player.relic.harvest = 240,
            1.28,
        ),
        (
            Some(Effect::LastThread),
            |w| {
                w.player.hp = w.player.max_hp * 0.2;
                w.player.ward = 0.0;
            },
            1.28,
        ),
    ];
    for (effect, ready, most) in steady {
        let measure = |maximum| CharmKind::ALL
            .map(|kind| mean_blow(&mut best(kind, effect, maximum), ready) / bare)
            .into_iter()
            .fold(0.0, f32::max);
        let found = measure(old_top);
        println!("{effect:?}: {} do teto da etapa 1", found / before);
        assert!(found > before, "o melhor equipamento não valeu: {found}");
        assert!(found <= before * most, "{effect:?}: {}", found / before);

        // Sem árvore, as mesmas peças da versão 4c7a65d continuam dando exatamente
        // o teto daquela entrega: +99% de dano, 28% de crítico e o efeito ativo.
        let current = measure(top);
        let expected = 1.25 * 1.99 * 1.28 * if effect.is_some() { 1.10 } else { 1.0 };
        println!("{effect:?}: {current} vezes o dano sem peças");
        assert!((current - expected).abs() < 0.001, "{effect:?}: {current} / {expected}");
    }
}
