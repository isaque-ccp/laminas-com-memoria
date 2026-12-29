//! O equilíbrio e a variedade das builds, medidos no jogo de verdade.
//!
//! `BUILDS_TABELA=1 cargo test --release -p laminas-core --test builds -- --nocapture` mostra as
//! tabelas inteiras.

mod common;

use common::plans::{PLANS, Plan};
use common::*;
use laminas_core::boon::Boon;
use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loadout::Fit;
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::modifier::{ModId, ModKind};
use laminas_core::player::{Action, Move};
use laminas_core::skill::{
    BADALADA_RADIUS, DESAFIO_PULL_RADIUS, LAMINA_RUBRA_RANGE, MACHADADA_LEAP, MACHADADA_RADIUS,
    RISCO_RANGE, RODA_RADIUS, SkillId,
};
use laminas_core::world::{Echo, Event, World};

/// O melhor de antes das skills: qualquer arma, com a melhor técnica fixada. Medido no código
/// anterior (commit b86e42d) com o robô de `dps`: alvo parado, 120 s, armas comuns no nível 1,
/// jogador no nível 14 com Força 1000, para o arredondamento sumir. Nas três classes o melhor era
/// Mandíbula com Passo Cortante.
const TODAY: [(ClassId, f32); 3] = [
    (ClassId::Ronin, 12_939.98),
    (ClassId::Knight, 9_285.35),
    (ClassId::Berserker, 9_285.35),
];

/// Dá o mesmo dano do nível 14 com Força 1000, que saiu do jogo: 1 + 8% × 1033 = 2,04 × 41.
const LEVEL: u32 = 1034;
const SECONDS: u32 = 120;

fn table() -> bool {
    std::env::var_os("BUILDS_TABELA").is_some()
}

/// Uma arena com um jogador pronto para medir, com estas skills nos primeiros espaços.
fn lab(data: &GameData, class: ClassId, sword: SwordId, build: &[(SkillId, Fit)]) -> World {
    let mut w = World::arena(data.clone(), class, sword, 1);
    w.player.facing = Dir8::Right;
    w.player.level = LEVEL;
    // Depois de Bragar a principal leva dois modificadores.
    w.flags.bragar = true;
    for (slot, &(skill, fit)) in build.iter().enumerate() {
        w.player.loadout.taught.push(skill);
        assert!(w.player.put_skill(slot, Some(skill)));
        w.player.loadout.fits[slot] = fit;
    }
    w
}

/// Os encaixes permitidos para uma skill no espaço principal: nada, um ou dois modificadores.
fn fits(skill: SkillId) -> Vec<Fit> {
    let of = |kind| {
        let mods = ModId::ALL.into_iter();
        let mods = mods.filter(move |m| m.kind() == kind && m.fits(skill));
        std::iter::once(None).chain(mods.map(Some))
    };
    of(ModKind::Form)
        .flat_map(|form| of(ModKind::Effect).map(move |effect| Fit { form, effect }))
        .collect()
}

fn name(skill: SkillId, fit: Fit) -> String {
    let mods = [fit.form, fit.effect].into_iter().flatten();
    mods.fold(format!("{skill:?}"), |name, m| format!("{name}+{m:?}"))
}

fn linking(w: &World) -> bool {
    matches!(&w.player.action, Action::Attack(a) if a.mv == Move::Skill(SkillId::PassoCortante))
}

// O robô do alvo parado é o de `balance.rs`, para "bem jogada" querer dizer a mesma coisa.

fn play(w: &World, sword: SwordId) -> Input {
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
        SwordId::UltimaGota => soul.drops == 0,
        SwordId::Presa => foe.doses == 5,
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

fn repeat(w: &World, lights: u8) -> Input {
    match &w.player.action {
        Action::Charge { .. } => NONE,
        Action::Attack(a) if a.mv == Move::Light(lights) && w.player.stamina >= 25.0 => {
            if a.cut() > 0.8 { HEAVY } else { NONE }
        }
        _ if w.steps.is_multiple_of(2) => LIGHT,
        _ => NONE,
    }
}

/// Jeitos de usar a arma: o que ela pede, combos repetidos de um, dois ou três, e só leves.
const STYLES: [u8; 5] = [0, 1, 2, 3, 4];

/// O que fazer com a mana.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Policy {
    /// A skill do primeiro espaço assim que há mana.
    Ready,
    /// Com Pavio, só arma outra depois que a marca sai.
    Patient,
    /// Com Pavio, solta a marca com um pesado.
    Detonate,
    /// Uma carga para cada uma das duas skills, em turnos.
    Alternate,
    /// A primeira skill enquanto não há impacto; com impacto, a segunda e um pesado.
    Impact,
}

/// Aperta o pesado e solta logo.
fn jab(w: &World) -> Input {
    match w.player.action {
        Action::Charge { .. } => NONE,
        _ if w.steps.is_multiple_of(2) => HEAVY,
        _ => NONE,
    }
}

/// Dano por segundo em um alvo parado, jogando bem e soltando skill sempre que há mana.
fn dps(
    data: &GameData,
    class: ClassId,
    sword: SwordId,
    build: &[(SkillId, Fit)],
    (policy, style): (Policy, u8),
) -> f32 {
    let mut w = lab(data, class, sword, build);
    dummy(&mut w, vec2(15.0, 0.0));
    let (mut dealt, mut casts) = (0i64, 0);
    for step in 0..SECONDS * 60 {
        w.player.pos = w.map.center();
        w.player.hp = w.player.max_hp;
        w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
        w.enemies[0].hp = 1.0e9;
        let guards = matches!(sword, SwordId::EspinhoDaRainha | SwordId::Juramento);
        if guards && step % 180 == 0 {
            w.player.action = Action::Free;
            striking_skeleton(&mut w, 1.0, 3);
        }
        let armed = w.fuse_mark().is_some();
        let mut input = if guards && step % 180 < 6 {
            GUARD
        } else if (policy == Policy::Detonate && armed)
            || (policy == Policy::Impact && w.player.impacts > 0)
        {
            jab(&w)
        } else {
            match style {
                0 => play(&w, sword),
                4 if w.steps.is_multiple_of(2) => LIGHT,
                4 => NONE,
                lights => repeat(&w, lights),
            }
        };
        let waits = matches!(policy, Policy::Patient | Policy::Detonate) && armed;
        if linking(&w) {
            // Emendar é de graça, no botão da própria skill.
            input.skills = [true; 3];
            w.player.facing = Dir8::Right;
        } else if !build.is_empty() && !waits {
            let slot = match policy {
                Policy::Alternate => casts % build.len(),
                Policy::Impact => usize::from(w.player.impacts > 0),
                _ => 0,
            };
            if w.player.can_cast(slot, &w.data) {
                input.skills[slot] = true;
                w.player.facing = Dir8::Right;
            }
        }
        let linked = linking(&w);
        for event in w.step(&input) {
            match event {
                Event::Hit { id: 0, amount, .. } | Event::Echo { id: 0, amount, .. } => {
                    dealt += i64::from(amount);
                }
                Event::Skill(_) if !linked => casts += 1,
                _ => {}
            }
        }
        w.enemies.truncate(1);
    }
    dealt as f32 / SECONDS as f32
}

#[derive(Clone, Debug)]
struct Measure {
    dps: f32,
    build: Vec<(SkillId, Fit)>,
    way: (Policy, u8),
}

impl Measure {
    fn label(&self) -> String {
        let skills: Vec<String> = self.build.iter().map(|&(s, f)| name(s, f)).collect();
        format!("{} {:?}", skills.join(" / "), self.way)
    }
}

/// A melhor maneira de jogar uma build com uma arma.
fn best(
    data: &GameData,
    class: ClassId,
    sword: SwordId,
    build: &[(SkillId, Fit)],
    policies: &[Policy],
    styles: &[u8],
) -> Measure {
    let ways = policies.iter();
    let ways = ways.flat_map(|&p| styles.iter().map(move |&s| (p, s)));
    let found = ways.map(|way| Measure {
        dps: dps(data, class, sword, build, way),
        build: build.to_vec(),
        way,
    });
    found.max_by(|a, b| a.dps.total_cmp(&b.dps)).unwrap()
}

fn single_policies(fit: Fit) -> &'static [Policy] {
    match fit.form {
        Some(ModId::Pavio) => &[Policy::Ready, Policy::Patient, Policy::Detonate],
        _ => &[Policy::Ready],
    }
}

/// Todas as builds de uma skill com esta arma e, das melhores delas, as duplas que dividem as cargas.
fn every_build(data: &GameData, class: ClassId, sword: SwordId) -> Vec<Measure> {
    let mut found: Vec<Measure> = SkillId::ALL
        .into_iter()
        .flat_map(|skill| fits(skill).into_iter().map(move |fit| (skill, fit)))
        .map(|(skill, fit)| {
            let policies = single_policies(fit);
            best(data, class, sword, &[(skill, fit)], policies, &STYLES)
        })
        .collect();
    // A melhor de cada skill, da mais forte para a mais fraca.
    let mut leaders = found.clone();
    leaders.sort_by(|a, b| b.dps.total_cmp(&a.dps));
    let mut seen = Vec::new();
    leaders.retain(|m| {
        let new = !seen.contains(&m.build[0].0);
        seen.push(m.build[0].0);
        new
    });
    // Entram as cinco mais fortes e as que preparam outra: o impacto do Desafio e o muro do Tremor.
    let pairs: Vec<&Measure> = leaders
        .iter()
        .enumerate()
        .filter(|(n, m)| *n < 5 || matches!(m.build[0].0, SkillId::Desafio | SkillId::Tremor))
        .map(|(_, m)| m)
        .collect();
    for first in &pairs {
        for second in &pairs {
            let (a, mut b) = (first.build[0], second.build[0]);
            if a.0 == b.0 {
                continue;
            }
            // Um modificador não vai em duas, e fora do primeiro espaço cabe um só.
            let taken =
                |m: Option<ModId>| m.is_some_and(|m| [a.1.form, a.1.effect].contains(&Some(m)));
            b.1.form = b.1.form.filter(|&m| !taken(Some(m)));
            b.1.effect =
                b.1.effect
                    .filter(|&m| !taken(Some(m)) && b.1.form.is_none());
            let styles = [first.way.1, second.way.1];
            let policies = [Policy::Alternate, Policy::Impact];
            found.push(best(data, class, sword, &[a, b], &policies, &styles));
        }
    }
    found
}

#[test]
fn no_build_beats_todays_best_by_more_than_ten_percent() {
    let runs = SwordId::ALL.map(|sword| {
        std::thread::spawn(move || {
            let data = data();
            TODAY.map(|(class, _)| every_build(&data, class, sword))
        })
    });
    let mut all: [Vec<(SwordId, Measure)>; 3] = Default::default();
    for (sword, run) in SwordId::ALL.into_iter().zip(runs) {
        for (class, found) in run.join().unwrap().into_iter().enumerate() {
            all[class].extend(found.into_iter().map(|m| (sword, m)));
        }
    }
    for ((class, today), mut found) in TODAY.into_iter().zip(all) {
        found.sort_by(|a, b| b.1.dps.total_cmp(&a.1.dps));
        println!("{class:?}: antes {today:.0}");
        for (sword, m) in found.iter().take(if table() { 40 } else { 8 }) {
            println!("  {:.3} {sword:?} {}", m.dps / today, m.label());
        }
        let (sword, top) = &found[0];
        assert!(
            top.dps <= today * 1.10,
            "{class:?}: {sword:?} {} rende {:.3} do melhor de antes",
            top.label(),
            top.dps / today
        );
    }
}

/// Um uso só, com mana para um, até acabar tudo o que ele deixou. As emendas vão para o inimigo mais
/// longe, para o Passo Cortante voltar por cima de todos.
fn one_use(w: &mut World, skill: SkillId) -> f32 {
    mana_for(w, 1);
    if skill == SkillId::Roseira {
        // A Roseira só fere quem bate nela.
        let side = (w.enemies[0].pos - w.player.pos).x.signum();
        w.enemies.clear();
        striking_skeleton(w, side, 20);
        w.enemies[0].hp = 1.0e9;
    }
    let mut dealt = 0i64;
    for step in 0..600 {
        let mut input = NONE;
        if step == 0 || linking(w) {
            input.skills = [true, false, false];
        }
        if linking(w) {
            let ways = w.enemies.iter().map(|e| e.pos - w.player.pos);
            let far = ways.max_by(|a, b| a.length().total_cmp(&b.length()));
            input.mv = far.unwrap().normalized() * 0.01;
        }
        for event in w.step(&input) {
            if let Event::Hit { amount, .. } | Event::Echo { amount, .. } = event {
                dealt += i64::from(amount);
            }
        }
    }
    dealt as f32
}

/// Um jogador à esquerda da arena, com espaço para a direita.
fn alone(data: &GameData, sword: SwordId, skill: SkillId, fit: Fit) -> World {
    let mut w = lab(data, ClassId::Knight, sword, &[(skill, fit)]);
    w.player.pos = vec2(60.0, w.map.center().y);
    w
}

/// O dano de um uso em alvos nestes pontos, contados a partir do jogador.
fn damage_on(data: &GameData, sword: SwordId, (skill, fit): (SkillId, Fit), spots: &[Vec2]) -> f32 {
    let mut w = alone(data, sword, skill, fit);
    for &spot in spots {
        dummy(&mut w, spot);
        w.enemies.last_mut().unwrap().hp = 1.0e9;
    }
    one_use(&mut w, skill)
}

#[test]
fn one_modifier_gives_at_most_1_35_and_two_1_6() {
    let data = data();
    let spot = [vec2(15.0, 0.0)];
    let mut over = Vec::new();
    for skill in SkillId::ALL {
        let plain = SwordId::ALL.map(|s| damage_on(&data, s, (skill, Fit::default()), &spot));
        for fit in fits(skill).into_iter().filter(|&f| f != Fit::default()) {
            let mods = fit.form.iter().count() + fit.effect.iter().count();
            let most = if mods == 1 { 1.35 } else { 1.6 };
            let ratios = SwordId::ALL.into_iter().zip(plain).map(|(sword, plain)| {
                assert!(plain > 0.0, "{skill:?} não acertou com {sword:?}");
                (damage_on(&data, sword, (skill, fit), &spot) / plain, sword)
            });
            let ratios: Vec<(f32, SwordId)> = ratios.collect();
            let order = |a: &&(f32, SwordId), b: &&(f32, SwordId)| a.0.total_cmp(&b.0);
            let low = ratios.iter().min_by(order).unwrap();
            let high = ratios.iter().max_by(order).unwrap();
            let mean = ratios.iter().map(|r| r.0).sum::<f32>() / ratios.len() as f32;
            if table() {
                println!(
                    "{}: {:.2} ({:?}) a {:.2} ({:?}), média {mean:.2}",
                    name(skill, fit),
                    low.0,
                    low.1,
                    high.0,
                    high.1
                );
            }
            if high.0 > most {
                over.push(format!(
                    "{} {:.2} com {:?}",
                    name(skill, fit),
                    high.0,
                    high.1
                ));
            }
        }
    }
    assert!(over.is_empty(), "acima do limite: {over:#?}");
}

/// Três em fila, à frente.
const LINE: [Vec2; 3] = [vec2(20.0, 0.0), vec2(45.0, 0.0), vec2(70.0, 0.0)];
/// Quatro em volta.
const AROUND: [Vec2; 4] = [
    vec2(22.0, 0.0),
    vec2(-22.0, 0.0),
    vec2(0.0, 22.0),
    vec2(0.0, -22.0),
];
const CASTLE_GUARDS: [EnemyKind; 6] = [
    EnemyKind::Warden,
    EnemyKind::Bellows,
    EnemyKind::Matron,
    EnemyKind::HighAcolyte,
    EnemyKind::Apothecary,
    EnemyKind::Captain,
];

/// Passos até quebrar a postura de um guarda, soltando a skill sem parar.
fn steps_to_break(data: &GameData, sword: SwordId, skill: SkillId, kind: EnemyKind) -> u32 {
    let mut w = alone(data, sword, skill, Fit::default());
    let home = w.player.pos;
    // Quem salta cai em cima dele.
    let ahead = if skill == SkillId::Machadada {
        MACHADADA_LEAP
    } else {
        15.0
    };
    let at = home + vec2(ahead, 0.0);
    dummy_of(&mut w, kind, at - home);
    w.enemies[0].posture = data.enemy(kind).posture;
    w.enemies[0].hp = 1.0e9;
    for step in 0..60 * 60 {
        w.player.mana = w.player.max_mana;
        let free = w.player.action == Action::Free;
        if free {
            (w.player.pos, w.player.facing) = (home, Dir8::Right);
            w.enemies[0].pos = at;
        }
        let mut input = NONE;
        input.skills[0] = free || linking(&w);
        if linking(&w) {
            input.mv = (w.enemies[0].pos - w.player.pos).normalized() * 0.01;
        }
        let broke = |e: &Event| matches!(e, Event::PostureBroken { .. });
        if w.step(&input).iter().any(broke) {
            return step;
        }
    }
    // Não quebra: a Roseira, que só responde.
    60 * 60
}

/// Quanto cada skill faz em uma função, com esta arma. Mais é melhor.
fn job(data: &GameData, sword: SwordId, spots: Option<&[Vec2]>, skill: SkillId) -> f32 {
    let Some(spots) = spots else {
        let steps = CASTLE_GUARDS.map(|kind| steps_to_break(data, sword, skill, kind));
        return 1000.0 / steps.iter().sum::<u32>() as f32;
    };
    // Quem salta, salta para o meio do grupo.
    let lead = match skill {
        SkillId::Machadada if spots.len() == AROUND.len() => vec2(MACHADADA_LEAP, 0.0),
        _ => Vec2::ZERO,
    };
    let spots: Vec<Vec2> = spots.iter().map(|&at| at + lead).collect();
    damage_on(data, sword, (skill, Fit::default()), &spots)
}

/// Uma função: onde ficam os alvos (nenhum lugar, na de postura) e as skills novas que a cumprem.
type Job = (&'static str, Option<&'static [Vec2]>, [SkillId; 2]);

#[test]
fn each_new_skill_does_its_job() {
    let data = data();
    let jobs: [Job; 3] = [
        ("fila", Some(&LINE), [SkillId::Risco, SkillId::LaminaRubra]),
        ("grupo", Some(&AROUND), [SkillId::Roda, SkillId::Machadada]),
        ("postura", None, [SkillId::Badalada, SkillId::Desafio]),
    ];
    let mut short = Vec::new();
    for (title, spots, mine) in jobs {
        // Na fila, o fogo e o veneno das armas dos reinos vão nos golpes de perto e não nos disparos.
        // Cobrar os 70% com elas pediria um Risco que passa do teto de 10%, então ali a fila só é
        // cobrada com as armas sem efeito próprio. A tabela mostra todas.
        for sword in SwordId::ALL {
            let all = SkillId::ALL.map(|s| (s, job(&data, sword, spots, s)));
            let (first, most) = all.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            if table() {
                let row = all.map(|(s, v)| format!("{s:?} {:.2}", v / most));
                println!("{title} {sword:?}: {}", row.join(", "));
            }
            let judged = title != "fila" || sword.realm().is_none();
            for (skill, value) in all {
                if judged && mine.contains(&skill) && value < most * 0.7 {
                    let part = value / most;
                    short.push(format!(
                        "{title} {sword:?}: {skill:?} {part:.2} de {first:?}"
                    ));
                }
            }
        }
    }
    assert!(short.is_empty(), "abaixo de 70%: {short:#?}");
}

/// Equipa a montagem como um jogador teria naquele ponto: `owned` modificadores já escolhidos.
fn equip_plan(w: &mut World, plan: &Plan, owned: usize) {
    w.player.loadout = Default::default();
    for (slot, skill) in plan
        .skills
        .into_iter()
        .enumerate()
        .take(w.player.open_slots())
    {
        if !w.player.knows(skill) {
            w.player.loadout.taught.push(skill);
        }
        assert!(w.player.put_skill(slot, Some(skill)), "{}", plan.name);
    }
    for (id, slot) in plan.mods.into_iter().take(owned) {
        w.player.loadout.mods.push(id);
        let fit = w.player.loadout.fits[slot.min(2)];
        let busy = fit != Fit::default() && !(slot == 0 && w.flags.bragar);
        if !busy {
            w.fit(slot, id);
        }
    }
}

/// Manda cada carga para o espaço da vez e não arma um Pavio por cima do outro.
fn spend(w: &World, mut input: Input, turns: bool, cast: usize) -> Input {
    if !input.skills[0] {
        return input;
    }
    let filled = (0..w.player.open_slots()).filter(|&i| w.player.loadout.slots[i].is_some());
    let filled = filled.count().clamp(1, 2);
    let slot = if turns { cast % filled } else { 0 };
    let armed = w.fuse_mark().is_some() && w.player.loadout.fits[slot].form == Some(ModId::Pavio);
    input.skills = [false; 3];
    input.skills[slot] = !armed;
    input
}

/// Uma luta contra um chefe: o mapa de verdade, o mesmo robô, nível, equipamento e semente.
#[derive(Clone, Copy)]
struct Fight {
    name: &'static str,
    kind: EnemyKind,
    early: u32,
    grown: u32,
    /// Modificadores que um jogador já teria ali.
    mods: usize,
    sword: SwordId,
    minutes: u32,
}

const FIGHTS: [Fight; 3] = [
    Fight {
        name: "Bragar",
        kind: EnemyKind::Bragar,
        early: 6,
        grown: 10,
        mods: 2,
        sword: SwordId::LuaPartida,
        minutes: 5,
    },
    Fight {
        name: "Akane",
        kind: EnemyKind::Akane,
        early: 14,
        grown: 20,
        mods: 4,
        sword: SwordId::FioDaForja,
        minutes: 5,
    },
    Fight {
        name: "Murasaki",
        kind: EnemyKind::Murasaki,
        early: 23,
        grown: 30,
        mods: 6,
        sword: SwordId::UltimaGota,
        minutes: 6,
    },
];

fn ready(fight: Fight, class: ClassId, level: u32, seed: u64) -> World {
    let place = match fight.kind {
        EnemyKind::Bragar => Place::Forge,
        EnemyKind::Akane => Place::Palace,
        _ => Place::Nest,
    };
    let mut w = inside(place, class, seed);
    match fight.kind {
        EnemyKind::Bragar => w.player.pos = w.map.find(Marker::Arena)[0] + vec2(0.0, 80.0),
        EnemyKind::Akane => {
            w.flags.bragar = true;
            w.player.pos = w.map.first(Marker::Clearing).unwrap() + vec2(0.0, 70.0);
        }
        _ => {
            (w.flags.bragar, w.flags.akane, w.flags.vassals) = (true, true, [true; 6]);
            w.enemies.retain(|e| e.kind == EnemyKind::Murasaki);
            w.player.pos = w.map.first(Marker::Throne).unwrap() + vec2(0.0, 130.0);
            w.player.boons = vec![Boon::IronSkin, Boon::ThickBlood];
        }
    }
    prepare(&mut w, level, fight.sword);
    w
}

fn foe(w: &World, kind: EnemyKind) -> Option<&Enemy> {
    w.enemies.iter().find(|e| e.kind == kind)
}

/// O robô de `boss.rs`, que aqui também gasta a mana quando bate.
fn against_bragar(w: &World) -> Input {
    let Some(her) = foe(w, EnemyKind::Bragar) else {
        return NONE;
    };
    let to = her.pos - w.player.pos;
    let away = to.normalized() * -1.0;
    let aside = vec2(-away.y, away.x);
    let free = matches!(w.player.action, Action::Free | Action::Attack(_));
    if let Some(input) = leave_circles(w) {
        return input;
    }
    let go = |mv: Vec2| Input { mv, ..NONE };
    // A Badalada já alcança o chefe antes de a espada encostar.
    let bell = w.player.loadout.slots[0] == Some(SkillId::Badalada)
        && w.player.can_cast(0, &w.data) && w.fuse_mark().is_none();
    let reach = if bell { BADALADA_RADIUS } else { 28.0 };
    match her.state {
        EnemyState::Windup { left } if left <= 2 && free => Input {
            mv: aside,
            dodge: true,
            ..NONE
        },
        EnemyState::Windup { .. } | EnemyState::Strike { .. } => go(aside),
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } if to.length() < reach => Input {
            mv: to.normalized() * 0.01,
            light: true,
            skills: [w.player.can_cast(0, &w.data), false, false],
            ..NONE
        },
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } => go(to.normalized()),
        _ if to.length() < 60.0 => go(away),
        _ => NONE,
    }
}

/// O robô de `akane.rs`.
fn against_akane(w: &World) -> Input {
    let Some(her) = foe(w, EnemyKind::Akane) else {
        return NONE;
    };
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
        EnemyState::Windup { .. } if move_ == Some(BossMove::Drink) => {
            if close {
                hit
            } else {
                chase
            }
        }
        EnemyState::Windup { left } if left <= 2 && to.length() < 60.0 && free => dodge,
        EnemyState::Windup { .. } | EnemyState::Strike { .. } => Input { mv: aside, ..NONE },
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } if close => hit,
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } => chase,
        _ => NONE,
    }
}

fn against_murasaki(w: &World) -> Input {
    match (&w.boss, foe(w, EnemyKind::Murasaki)) {
        (Some(boss), Some(her)) => read_serpent(w, her, boss),
        _ => NONE,
    }
}

/// Vence ou perde, e em quantos passos. Sem `think`, joga o robô atento daquele chefe.
fn duel(
    mut w: World,
    fight: Fight,
    turns: bool,
    think: Option<fn(&World) -> Input>,
) -> (bool, u32) {
    let mut cast = 0;
    let steps = fight.minutes * 60 * 60;
    for step in 0..steps {
        let careful = match fight.kind {
            EnemyKind::Bragar => against_bragar,
            EnemyKind::Akane => against_akane,
            _ => against_murasaki,
        };
        let input = think.unwrap_or(careful)(&w);
        let input = spend(&w, input, turns, cast);
        for event in w.step(&input) {
            match event {
                Event::Skill(_) => cast += 1,
                Event::BossDefeated | Event::AkaneDefeated | Event::MurasakiDefeated => {
                    return (true, step);
                }
                Event::Died => return (false, step),
                _ => {}
            }
        }
    }
    (false, steps)
}

const SEEDS: u64 = 80;

/// As lutas de antes das skills, medidas no código anterior (commit b86e42d) com os mesmos robôs,
/// mapas, níveis, equipamento e as sementes 1 a 80, fixando cada técnica que já dava para ter
/// naquela altura: as cinco dos mundos, mais a Maré Rubra na Akane e a Serpente Viva na Murasaki.
/// A Roseira fica de fora, por só responder. Para cada classe: a luta mais curta e a mais longa em
/// segundos, no nível crescido, o máximo de vitórias em 80 no nível cedo e o máximo de quem só
/// ataca no nível crescido.
const BEFORE: [[(f32, f32, u32, u32); 3]; 3] = [
    // Ronin, Cavaleiro, Berserker.
    [
        (76.1, 97.6, 46, 1),
        (94.3, 118.4, 41, 0),
        (84.5, 106.9, 52, 3),
    ],
    [
        (92.8, 124.5, 48, 11),
        (124.9, 151.8, 35, 5),
        (109.5, 133.4, 53, 24),
    ],
    [
        (54.7, 98.6, 80, 3),
        (73.7, 133.6, 79, 2),
        (69.7, 123.4, 80, 15),
    ],
];

/// Vitórias em 80 e duração média, em segundos, das que venceu.
fn record(fight: Fight, level: u32, plan: &Plan, think: Option<fn(&World) -> Input>) -> (u32, f32) {
    let results = (1..=SEEDS).map(|seed| {
        let mut w = ready(fight, plan.class, level, seed);
        equip_plan(&mut w, plan, fight.mods);
        duel(w, fight, plan.turns, think)
    });
    let times: Vec<u32> = results.filter(|r| r.0).map(|r| r.1).collect();
    let mean = times.iter().sum::<u32>() as f32 / times.len().max(1) as f32 / 60.0;
    (times.len() as u32, mean)
}

/// Só anda até o chefe e repete o ataque leve, soltando skill quando há mana.
fn masher(w: &World) -> Input {
    let boss = w.boss.as_ref().and_then(|b| foe(w, b.kind));
    let Some(her) = boss else { return NONE };
    let to = her.pos - w.player.pos;
    let near = to.length() < 28.0;
    Input {
        mv: to.normalized() * if near { 0.01 } else { 1.0 },
        light: near,
        skills: [near && w.player.can_cast(0, &w.data), false, false],
        ..NONE
    }
}

#[test]
fn bosses_last_as_long_as_before() {
    let runs: Vec<_> = FIGHTS
        .into_iter()
        .zip(BEFORE)
        .flat_map(|(fight, before)| {
            ClassId::ALL
                .into_iter()
                .zip(before)
                .map(move |b| (fight, b))
        })
        .map(|(fight, (class, before))| {
            std::thread::spawn(move || {
                let mine = PLANS.iter().filter(|p| p.class == class);
                let rows = mine.map(|plan| {
                    let grown = record(fight, fight.grown, plan, None);
                    let early = record(fight, fight.early, plan, None);
                    let mashing = record(fight, fight.grown, plan, Some(masher));
                    (plan.name, grown, early, mashing.0)
                });
                (fight, class, before, rows.collect::<Vec<_>>())
            })
        })
        .collect();
    let mut wrong = Vec::new();
    for run in runs {
        let (fight, class, (fast, slow, most, mashed), rows) = run.join().unwrap();
        for (name, grown, early, mashing) in rows {
            let row = format!(
                "{} {class:?} {name}: nível {} {}/80 em {:.0} s ({:.2} da mais curta de antes, {:.2} da mais longa), nível {} {}/80, só ataque {mashing}/80",
                fight.name,
                fight.grown,
                grown.0,
                grown.1,
                grown.1 / fast,
                grown.1 / slow,
                fight.early,
                early.0,
            );
            println!("{row}");
            // Os limites de vitória cedo dos testes dos chefes, ou o que o de antes já fazia, se
            // era mais. A folga de 4 em 80 é o erro de medir com 80 sementes.
            let limit = match fight.kind {
                EnemyKind::Bragar => most.max(52),
                EnemyKind::Akane => most.max(48),
                _ => SEEDS as u32,
            };
            let long = grown.1 >= fast * 0.85 && grown.1 <= slow * 1.15;
            // Só atacar não passa a vencer: três em vinte, como nos testes dos chefes, ou o de antes.
            if !long || early.0 > limit + 4 || mashing > mashed.max(12) + 4 {
                wrong.push(row);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Como uma build se joga: onde fica, quantas vezes solta e de onde vem o dano.
#[derive(Debug)]
struct Style {
    /// Distância média até o alvo, em pixels.
    distance: f32,
    casts_per_minute: f32,
    /// Partes do dano: direto, queimadura, veneno e sangue.
    shares: [f32; 4],
    /// Vida média, em parte da máxima.
    life: f32,
}

/// De onde o robô solta cada skill: perto do fim do alcance dela, com o que o modificador encurta.
fn cast_from(skill: SkillId, fit: Fit) -> f32 {
    let shot = |range: f32| match fit.form {
        Some(ModId::Leque) => range * 2.0 / 3.0,
        Some(ModId::Retorno) => range * 0.7,
        _ => range,
    };
    0.8 * match skill {
        SkillId::Risco => shot(RISCO_RANGE),
        SkillId::LaminaRubra => shot(LAMINA_RUBRA_RANGE),
        SkillId::Roda => RODA_RADIUS,
        SkillId::Badalada => BADALADA_RADIUS,
        SkillId::Desafio => DESAFIO_PULL_RADIUS,
        SkillId::Machadada => MACHADADA_LEAP + MACHADADA_RADIUS / 2.0,
        other => panic!("{other:?} não está nas seis montagens"),
    }
}

/// O robô que joga cada montagem pelo que ela pede: junta mana de perto, afasta-se ou chega até
/// o alcance da skill para soltar e, com um Pavio armado, recua e solta um pesado.
fn style_of(data: &GameData, plan: &Plan, sword: SwordId, mods: usize) -> Style {
    const MINUTES: u32 = 2;
    /// Para onde recua quem vai detonar um Pavio.
    const LURE: f32 = 60.0;
    let mut w = World::arena(data.clone(), plan.class, sword, 1);
    w.player.level = LEVEL;
    w.flags.bragar = true;
    equip_plan(&mut w, plan, mods);
    let reach = data.sword(sword).reach;
    // Três em um leque curto, à direita.
    let home = vec2(200.0, w.map.center().y);
    let spots = [vec2(0.0, 0.0), vec2(14.0, -22.0), vec2(14.0, 22.0)];
    w.player.pos = home - vec2(40.0, 0.0);
    for at in spots {
        let from = w.player.pos;
        dummy(&mut w, home + at - from);
        w.enemies.last_mut().unwrap().hp = 1.0e9;
    }
    let (mut far, mut alive, mut casts) = (0.0, 0.0, 0usize);
    let mut damage = [0.0f32; 4];
    for _ in 0..MINUTES * 60 * 60 {
        for (foe, at) in w.enemies.iter_mut().zip(spots) {
            (foe.pos, foe.hp) = (home + at, 1.0e9);
        }
        let to = home - w.player.pos;
        let near = to.length();
        far += near;
        alive += w.player.hp / w.player.max_hp;
        let filled: Vec<usize> = (0..2)
            .filter(|&i| w.player.loadout.slots[i].is_some())
            .filter(|&i| i < if plan.turns { 2 } else { 1 })
            .collect();
        let slot = filled[casts % filled.len()];
        let fit = w.player.loadout.fits[slot];
        let walk = |want: f32, act: Input| {
            let way = to.normalized();
            if near > want + 3.0 {
                Input { mv: way, ..NONE }
            } else if near < want - 6.0 {
                Input {
                    mv: way * -1.0,
                    ..NONE
                }
            } else {
                Input {
                    mv: way * 0.01,
                    ..act
                }
            }
        };
        let armed = w.fuse_mark().is_some();
        let input = if armed {
            walk(LURE, jab(&w))
        } else if w.player.can_cast(slot, &w.data) {
            let skill = w.player.loadout.slots[slot].unwrap();
            let mut act = NONE;
            act.skills[slot] = true;
            walk(cast_from(skill, fit), act)
        } else {
            walk(
                reach * 0.8,
                if w.steps.is_multiple_of(2) {
                    LIGHT
                } else {
                    NONE
                },
            )
        };
        for event in w.step(&input) {
            match event {
                Event::Skill(_) => casts += 1,
                Event::Hit { amount, .. } => damage[0] += amount as f32,
                Event::Echo { amount, echo, .. } => {
                    let kind = match echo {
                        Echo::Ember => 1,
                        Echo::Venom => 2,
                        Echo::Blood => 3,
                        _ => 0,
                    };
                    damage[kind] += amount as f32;
                }
                _ => {}
            }
        }
    }
    let steps = (MINUTES * 60 * 60) as f32;
    let total: f32 = damage.iter().sum();
    Style {
        distance: far / steps,
        casts_per_minute: casts as f32 / MINUTES as f32,
        shares: damage.map(|d| d / total),
        life: alive / steps,
    }
}

/// Se algo que se vê jogando separa as duas.
fn differ(a: &Style, b: &Style) -> bool {
    let casts =
        a.casts_per_minute.max(b.casts_per_minute) / a.casts_per_minute.min(b.casts_per_minute);
    (a.distance - b.distance).abs() >= 12.0
        || casts >= 1.25
        // Lutar sempre à beira da morte é outro jeito de jogar, e o desenho pede isso de uma delas.
        || (a.life - b.life).abs() >= 0.40
        || a.shares
            .iter()
            .zip(b.shares)
            .any(|(x, y)| (x - y).abs() >= 0.08)
}

#[test]
fn the_six_builds_of_the_design_play_differently() {
    let data = data();
    // Cada uma com a arma do desenho e só os modificadores que ele cita (e, nas do Ronin, um que
    // fica na skill que ela não usa).
    let six = [
        ("Risco + Leque + Brasa", SwordId::VentoRaso, 3),
        ("Risco + Retorno + Peçonha", SwordId::LuaPartida, 3),
        ("Roda + Pavio + Sangria", SwordId::Agulha, 3),
        ("Desafio + Pavio, Badalada + Brasa", SwordId::Juramento, 2),
        ("Lâmina Rubra + Sangria", SwordId::UltimaGota, 1),
        ("Machadada + Pavio, Risco", SwordId::QuebraMuro, 1),
    ];
    let styles = six.map(|(name, sword, mods)| {
        let plan = PLANS.iter().find(|p| p.name == name).unwrap();
        let style = style_of(&data, plan, sword, mods);
        println!("{name} ({sword:?}): {style:.2?}");
        style
    });
    for (i, a) in styles.iter().enumerate() {
        for (j, b) in styles.iter().enumerate().skip(i + 1) {
            assert!(differ(a, b), "{} e {} jogam igual", six[i].0, six[j].0);
        }
    }
    let [fan, back, trap, pull, edge, leap] = &styles;
    let [direct, burn, venom, blood] = [0, 1, 2, 3];
    // Fogo de perto, veneno de longe, e a armadilha mais colada que os dois.
    assert!(fan.shares[burn] >= 0.15 && fan.shares[venom] + fan.shares[blood] == 0.0);
    assert!(back.shares[venom] >= 0.10 && back.shares[burn] == 0.0);
    assert!(back.distance > fan.distance + 4.0 && fan.distance > trap.distance + 8.0);
    assert!(trap.shares[blood] > 0.0 && trap.casts_per_minute > fan.casts_per_minute);
    // O Cavaleiro queima de perto.
    assert!(pull.shares[burn] >= 0.10 && pull.distance < fan.distance - 5.0);
    // O Berserker do sangue vive na borda; o do salto não paga vida e não deixa nada queimando.
    assert!(edge.shares[blood] > 0.0 && edge.life < 0.4);
    assert!(leap.shares[direct] == 1.0 && leap.life > 0.99);
    assert!(leap.casts_per_minute < edge.casts_per_minute);
}
