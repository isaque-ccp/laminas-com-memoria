use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId, SwordKind};
use laminas_core::math::ticks;

const SWORDS: &str = include_str!("../../../data/swords.ron");
const CLASSES: &str = include_str!("../../../data/classes.ron");
const ENEMIES: &str = include_str!("../../../data/enemies.ron");
const BOSS: &str = include_str!("../../../data/boss.ron");
const AKANE: &str = include_str!("../../../data/akane.ron");
const MURASAKI: &str = include_str!("../../../data/murasaki.ron");
const LOOT: &str = include_str!("../../../data/loot.ron");
const SKILLS: &str = include_str!("../../../data/skills.ron");

fn real() -> GameData {
    GameData::parse(SWORDS, CLASSES, ENEMIES, BOSS, AKANE, MURASAKI, LOOT, SKILLS)
        .expect("os dados do jogo devem ser válidos")
}

#[test]
fn seconds_round_to_the_nearest_tick() {
    assert_eq!(ticks(0.30), 18);
    assert_eq!(ticks(0.35), 21);
    assert_eq!(ticks(0.24), 14);
}

#[test]
fn swords_keep_the_identity_of_their_kind() {
    let data = real();
    let expected = [
        (SwordId::VentoRaso, SwordKind::Katana, 6.5, 0.30, 8.0),
        (SwordId::LuaPartida, SwordKind::Katana, 11.5, 0.36, 8.0),
        (SwordId::QuebraMuro, SwordKind::Greatsword, 17.0, 0.60, 20.0),
        (SwordId::Juramento, SwordKind::Greatsword, 26.0, 0.60, 14.0),
        (SwordId::Agulha, SwordKind::Rapier, 5.5, 0.24, 6.0),
        (SwordId::EspinhoDaRainha, SwordKind::Rapier, 9.5, 0.24, 6.0),
        (SwordId::UltimaGota, SwordKind::Katana, 15.2, 0.32, 8.0),
        (SwordId::Presa, SwordKind::Rapier, 12.2, 0.24, 7.0),
    ];
    for (id, kind, base, light_s, posture) in expected {
        let s = data.sword(id);
        assert_eq!(
            (s.kind, s.base, s.light_s, s.posture),
            (kind, base, light_s, posture),
            "{id:?}"
        );
    }
}

#[test]
fn classes_have_the_designed_health() {
    let data = real();
    assert_eq!(data.class(ClassId::Ronin).base_hp, 100.0);
    assert_eq!(data.class(ClassId::Knight).base_hp, 125.0);
    assert_eq!(data.class(ClassId::Berserker).base_hp, 110.0);
}

#[test]
fn enemies_have_the_designed_numbers() {
    let data = real();
    let expected = [
        (EnemyKind::Slime, 30.0, 8.0, 20.0, 12),
        (EnemyKind::Wolf, 45.0, 14.0, 35.0, 22),
        (EnemyKind::Skeleton, 125.0, 24.0, 80.0, 70),
        (EnemyKind::Duelist, 340.0, 26.0, 120.0, 260),
        (EnemyKind::Leech, 155.0, 27.0, 50.0, 165),
        (EnemyKind::Acolyte, 215.0, 33.0, 70.0, 205),
        (EnemyKind::Guard, 200.0, 30.0, 90.0, 95),
        (EnemyKind::Scaled, 520.0, 56.0, 110.0, 440),
        (EnemyKind::Warden, 560.0, 34.0, 190.0, 600),
        (EnemyKind::Bellows, 780.0, 37.0, 200.0, 750),
        (EnemyKind::Matron, 1250.0, 46.0, 190.0, 1700),
        (EnemyKind::HighAcolyte, 1550.0, 49.0, 190.0, 1900),
        (EnemyKind::Apothecary, 2100.0, 62.0, 200.0, 3400),
        (EnemyKind::Captain, 2600.0, 68.0, 230.0, 3700),
        (EnemyKind::Gardener, 380.0, 28.0, 140.0, 380),
        (EnemyKind::Viper, 330.0, 58.0, 55.0, 340),
        (EnemyKind::Toad, 390.0, 46.0, 90.0, 370),
        (EnemyKind::Akane, 3500.0, 68.0, 300.0, 4500),
    ];
    for (kind, hp, damage, posture, xp) in expected {
        let e = data.enemy(kind);
        assert_eq!(
            (e.hp, e.damage, e.posture, e.xp),
            (hp, damage, posture, xp),
            "{kind:?}"
        );
    }
    // Cada chefe pede bem mais nível que o anterior.
    let bosses = [EnemyKind::Bragar, EnemyKind::Akane, EnemyKind::Murasaki];
    assert_eq!(bosses.map(|b| data.enemy(b).level), [10, 20, 30]);
    let boss = data.enemy(EnemyKind::Bragar);
    assert_eq!((boss.hp, boss.damage, boss.posture), (1900.0, 48.0, 270.0));
}

#[test]
fn a_missing_sword_is_reported_by_name() {
    let without = SWORDS.replace("id: Agulha", "id: VentoRaso");
    let err = GameData::parse(
        &without, CLASSES, ENEMIES, BOSS, AKANE, MURASAKI, LOOT, SKILLS,
    )
    .expect_err("deveria falhar");
    assert!(err.contains("VentoRaso"), "deve citar a repetida: {err}");

    let start = SWORDS.find("(id: Agulha").expect("Agulha nos dados");
    let end = start + SWORDS[start..].find("),").expect("fim da entrada") + 2;
    let removed = format!("{}{}", &SWORDS[..start], &SWORDS[end..]);
    let err = GameData::parse(
        &removed, CLASSES, ENEMIES, BOSS, AKANE, MURASAKI, LOOT, SKILLS,
    )
    .expect_err("deveria falhar");
    assert!(err.contains("Agulha"), "deve citar a que falta: {err}");
}

#[test]
fn a_broken_file_is_reported_by_file_name() {
    let err = GameData::parse(
        SWORDS,
        "[(id: Ronin",
        ENEMIES,
        BOSS,
        AKANE,
        MURASAKI,
        LOOT,
        SKILLS,
    )
    .expect_err("deveria falhar");
    assert!(err.contains("classes.ron"), "{err}");
}

#[test]
fn loot_tables_that_break_the_ceiling_are_refused() {
    let parse = |loot: &str| {
        GameData::parse(
            SWORDS, CLASSES, ENEMIES, BOSS, AKANE, MURASAKI, loot, SKILLS,
        )
    };
    assert!(parse(LOOT).is_ok());
    // Comum com chance de tier II passa do teto, mesmo somando 100.
    let ceiling = LOOT.replace("(100, 0, 0, 0, 0)", "(90, 10, 0, 0, 0)");
    assert!(parse(&ceiling).is_err(), "chance acima do teto do grau");
    let short = LOOT.replace("(60, 40, 0, 0, 0)", "(60, 30, 0, 0, 0)");
    assert!(parse(&short).is_err(), "linha que não soma 100");
    let inverted = LOOT.replace("(2, 3), (4, 5), (6, 8)", "(3, 2), (4, 5), (6, 8)");
    assert!(parse(&inverted).is_err(), "faixa invertida");
    let empty = LOOT.replace("(2, 3), (4, 5), (6, 8)", "(0, 0), (4, 5), (6, 8)");
    assert!(parse(&empty).is_err(), "faixa vazia");
    // O teto é em décimos e conta o tier VI em uma arma: o dobro e mais 30%.
    let huge = LOOT.replace("(2, 3), (4, 5), (6, 8)", "(2, 39), (4, 5), (6, 8)");
    assert_ne!(huge, LOOT);
    assert!(parse(&huge).is_err(), "faixa acima do que o save aceita");
    let edge = LOOT.replace("(2, 3), (4, 5), (6, 8)", "(2, 38), (4, 5), (6, 8)");
    assert!(parse(&edge).is_ok());
    let twice = LOOT.replace("kind: Echo,", "kind: GhostCut,");
    assert_ne!(twice, LOOT);
    assert!(parse(&twice).is_err(), "efeito repetido");
    let missing = LOOT.replace("kind: Light,", "kind: Edge,");
    assert!(parse(&missing).is_err(), "tipo faltando ou repetido");
}

#[test]
fn broken_wear_tables_are_refused() {
    let parse = |loot: &str| {
        GameData::parse(
            SWORDS, CLASSES, ENEMIES, BOSS, AKANE, MURASAKI, loot, SKILLS,
        )
    };
    assert!(parse(LOOT).is_ok());
    for (from, to) in [
        ("Chapéu de Palha", "  "),
        ("(23, 30)", "(31, 30)"),
        ("(23, 30)", "(0, 30)"),
        ("(23, 30)", "(23, 101)"),
        ("(8, 12, 17, 23, 30, 38, 46)", "(8, 12, 17, 23, 30, 38)"),
        ("Gota Rubra", ""),
        ("name: \"Sorte\"", "name: \"  \""),
        ("Você anda mais rápido", ""),
        ("kind: Luck, name", "kind: Edge, name"),
    ] {
        let broken = LOOT.replace(from, to);
        assert_ne!(broken, LOOT, "{from}");
        assert!(parse(&broken).is_err(), "{to}");
    }
    // Sem o fôlego, a bota não teria três status de Força para encher uma celestial.
    let sparse = LOOT.replace(
        "[Slot(Belt), Slot(Boot), Slot(Amulet)]",
        "[Slot(Belt), Slot(Amulet)]",
    );
    assert_ne!(sparse, LOOT);
    assert!(parse(&sparse).is_err());
}
