use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId, SwordKind};
use laminas_core::math::ticks;

const SWORDS: &str = include_str!("../../../data/swords.ron");
const CLASSES: &str = include_str!("../../../data/classes.ron");
const ENEMIES: &str = include_str!("../../../data/enemies.ron");
const BOSS: &str = include_str!("../../../data/boss.ron");

fn real() -> GameData {
    GameData::parse(SWORDS, CLASSES, ENEMIES, BOSS).expect("os dados do jogo devem ser válidos")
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
        (SwordId::VentoRaso, SwordKind::Katana, 10.0, 0.30, 8.0),
        (SwordId::LuaPartida, SwordKind::Katana, 11.0, 0.36, 8.0),
        (SwordId::QuebraMuro, SwordKind::Greatsword, 20.0, 0.60, 20.0),
        (SwordId::Juramento, SwordKind::Greatsword, 20.0, 0.60, 14.0),
        (SwordId::Agulha, SwordKind::Rapier, 8.0, 0.24, 6.0),
        (SwordId::EspinhoDaRainha, SwordKind::Rapier, 8.0, 0.24, 6.0),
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
        (EnemyKind::Skeleton, 110.0, 24.0, 80.0, 55),
        (EnemyKind::Duelist, 220.0, 22.0, 120.0, 150),
    ];
    for (kind, hp, damage, posture, xp) in expected {
        let e = data.enemy(kind);
        assert_eq!(
            (e.hp, e.damage, e.posture, e.xp),
            (hp, damage, posture, xp),
            "{kind:?}"
        );
    }
    let boss = data.enemy(EnemyKind::Bragar);
    assert_eq!((boss.hp, boss.damage, boss.posture), (700.0, 30.0, 250.0));
}

#[test]
fn a_missing_sword_is_reported_by_name() {
    let without = SWORDS.replace("id: Agulha", "id: VentoRaso");
    let err = GameData::parse(&without, CLASSES, ENEMIES, BOSS).expect_err("deveria falhar");
    assert!(err.contains("VentoRaso"), "deve citar a repetida: {err}");

    let start = SWORDS.find("(id: Agulha").expect("Agulha nos dados");
    let end = start + SWORDS[start..].find("),").expect("fim da entrada") + 2;
    let removed = format!("{}{}", &SWORDS[..start], &SWORDS[end..]);
    let err = GameData::parse(&removed, CLASSES, ENEMIES, BOSS).expect_err("deveria falhar");
    assert!(err.contains("Agulha"), "deve citar a que falta: {err}");
}

#[test]
fn a_broken_file_is_reported_by_file_name() {
    let err = GameData::parse(SWORDS, "[(id: Ronin", ENEMIES, BOSS).expect_err("deveria falhar");
    assert!(err.contains("classes.ron"), "{err}");
}
