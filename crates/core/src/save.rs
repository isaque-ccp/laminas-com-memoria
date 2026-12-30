use std::collections::HashSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::ascent::{Ascent, BRANCHES, DEPTH, POINTS_PER_BOSS, earned};
use crate::blades::Tally;
use crate::boon::Boon;
use crate::data::{ClassId, EnemyKind, GameData, SwordId};
use crate::flask::Flask;
use crate::gear::{Effect, Gear, GearId, MAX_AFFIX_VALUE, Side, Slot, Spot};
use crate::lands::{Lands, Place, Realm};
use crate::loot::{LootDef, Prize, Rarity};
use crate::map::TILE;
use crate::math::{Rng, vec2};
use crate::orb::Pouch;
use crate::progress::{MAX_LEVEL, MAX_SWORD_LEVEL, SwordProgress, sword_xp_for_next, xp_for_next};
use crate::tree::{NODES, NodeId, Tree};
use crate::loadout::Loadout;
use crate::workshop::{Item, Workshop};
use crate::world::{Flags, World};

pub const SAVE_VERSION: u32 = 10;

/// Se este jogo abre um save desta versão. Os da 8 ganham o nível das peças ao abrir.
pub fn readable(version: u32) -> bool {
    matches!(version, 8..=SAVE_VERSION)
}

/// Longe de qualquer número que uma partida alcance, para o próximo nunca estourar.
const LAST_GEAR: GearId = u32::MAX / 2;

/// Por que um jogo salvo não pôde ser aberto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    Unreadable(String),
    /// Feito por outra versão do jogo.
    Version(u32),
    /// Cita uma espada, classe ou técnica que não existe.
    UnknownContent(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Unreadable(why) => write!(f, "não consegui ler: {why}"),
            SaveError::Version(v) => {
                write!(f, "é da versão {v}, e este jogo lê a versão {SAVE_VERSION}")
            }
            SaveError::UnknownContent(what) => write!(f, "cita algo que não existe: {what}"),
        }
    }
}

#[derive(Deserialize)]
struct Header {
    version: u32,
}

/// A versão de um jogo salvo, sem abrir o resto.
pub fn version_of(text: &str) -> Option<u32> {
    ron::from_str::<Header>(text).ok().map(|h| h.version)
}

#[derive(Serialize, Deserialize)]
struct SavedSword {
    id: SwordId,
    level: u32,
    xp: u32,
}

/// Uma peça que ficou no chão de um lugar.
#[derive(Serialize, Deserialize)]
struct SavedDrop {
    place: Place,
    pos: (f32, f32),
    prize: Gear,
}

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    class: ClassId,
    level: u32,
    xp: u32,
    points: u32,
    tree: Vec<NodeId>,
    ascent: Option<Ascent>,
    /// Quantas casas há em cada ramo da ascendência. Os pontos que sobram saem dos chefes vencidos.
    branches: [u8; BRANCHES],
    swords: Vec<SavedSword>,
    equipped: [Option<SwordId>; 2],
    loadout: Loadout,
    flags: Flags,
    last_campfire: u8,
    /// Falta nos jogos salvos antes de as fogueiras guardarem onde o jogador já esteve.
    #[serde(default)]
    fires: Option<Vec<u8>>,
    /// O castelo cuja porta do chefe é o checkpoint.
    doorstep: Option<Place>,
    steps: u64,
    deaths: u32,
    worn: [Option<GearId>; 6],
    boons: Vec<Boon>,
    tallies: [Tally; Realm::ALL.len()],
    seen: Vec<String>,
    /// O que já foi visto dos outros lugares.
    beyond: Vec<(Place, Vec<String>)>,
    workshop: Workshop,
    #[serde(default)]
    orbs: Pouch,
    dice: Option<std::num::NonZeroU64>,
    orb_luck: Option<std::num::NonZeroU64>,
    #[serde(default)]
    charts: Option<std::num::NonZeroU64>,
    gear: Vec<Gear>,
    in_use: Vec<(SwordId, GearId)>,
    next_gear: GearId,
    ground: Vec<SavedDrop>,
    /// A Segunda Chance já foi usada desde o último descanso.
    #[serde(default)]
    second_chance_used: bool,
    #[serde(default)]
    not_today_used: bool,
    /// Falta nos jogos salvos de antes dos frascos, ou quando os dois estão cheios.
    #[serde(default = "full_flasks", skip_serializing_if = "flasks_full")]
    flasks: [Flask; 2],
}

fn full_flasks() -> [Flask; 2] {
    [Flask::full(); 2]
}

fn flasks_full(flasks: &[Flask; 2]) -> bool {
    *flasks == full_flasks()
}

pub fn to_text(world: &World) -> String {
    let p = &world.player;
    let rows = |place| world.seen_of(place).map(|seen| seen.rows());
    let file = SaveFile {
        version: SAVE_VERSION,
        class: p.class,
        level: p.level,
        xp: p.xp,
        points: p.points,
        tree: p.tree.clone(),
        ascent: p.ascent,
        branches: p.branches,
        swords: p
            .owned
            .iter()
            .map(|&id| {
                let SwordProgress { level, xp } = p.memory(id);
                SavedSword { id, level, xp }
            })
            .collect(),
        equipped: p.equipped,
        loadout: p.loadout.clone(),
        flags: world.flags,
        last_campfire: world.last_campfire,
        fires: Some(world.fires.clone()),
        doorstep: world.doorstep,
        steps: world.steps,
        deaths: world.deaths,
        worn: p.worn,
        boons: p.boons.clone(),
        tallies: world.tallies,
        seen: rows(Place::Village).unwrap_or_default(),
        workshop: p.workshop.clone(),
        orbs: world.orbs_on_exit(),
        dice: Some(p.dice.state()),
        orb_luck: Some(world.orb_luck.state()),
        charts: Some(world.charts.state()),
        beyond: Place::FIXED[1..]
            .iter()
            .filter_map(|&place| rows(place).map(|rows| (place, rows)))
            .collect(),
        gear: p.gear.clone(),
        in_use: SwordId::ALL
            .into_iter()
            .filter_map(|id| p.in_use[id as usize].map(|gear| (id, gear)))
            .collect(),
        next_gear: p.next_gear,
        ground: world
            .kept_drops()
            .filter_map(|(place, drop)| {
                let prize = match &drop.prize {
                    Prize::Orb | Prize::Craft(_) => return None,
                    Prize::Gear(gear) => gear.clone(),
                };
                Some(SavedDrop {
                    place,
                    pos: (drop.pos.x, drop.pos.y),
                    prize,
                })
            })
            .collect(),
        // Quem fecha o jogo caído acorda ao abrir, e acordar a devolve.
        second_chance_used: p.charmed.spent && p.alive(),
        not_today_used: p.deeds_a.spent && p.alive(),
        // Quem fecha o jogo caído acorda ao abrir, e acordar enche os frascos.
        flasks: if p.alive() { p.flasks } else { full_flasks() },
    };
    ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .expect("os dados do jogo sempre viram texto")
}

/// Recria a partida, com o jogador na última fogueira.
pub fn from_text(text: &str, data: GameData, lands: impl Into<Lands>) -> Result<World, SaveError> {
    open(text, data, lands, true)
}

/// Uma partida de treino, em que um chefe já vencido volta a estar de pé. A build do jogador fica como
/// está, mesmo que dependa daquela vitória.
pub fn training_from_text(
    text: &str,
    data: GameData,
    lands: impl Into<Lands>,
) -> Result<World, SaveError> {
    open(text, data, lands, false)
}

fn open(
    text: &str,
    data: GameData,
    lands: impl Into<Lands>,
    strict: bool,
) -> Result<World, SaveError> {
    let Header { version } = read(text)?;
    if !readable(version) {
        return Err(SaveError::Version(version));
    }
    let mut file: SaveFile = read(text)?;
    if version == 8 {
        let ground = file.ground.iter_mut().map(|drop| &mut drop.prize);
        for gear in file.gear.iter_mut().chain(ground) {
            gear.level = gear.realm().map_or(1, Realm::level);
            gear.ancient = matches!(gear.sword(), Some(SwordId::LuaPartida | SwordId::EspinhoDaRainha));
        }
    }
    if version < 10 {
        let flags = &file.flags;
        let visited = file.beyond.iter().any(|(place, rows)| {
            *place == Place::Outskirts && rows.iter().any(|row| {
                row.chars().any(|c| c.to_digit(16).is_some_and(|v| v > 0))
            })
        });
        let past = |n: &u8| matches!(n, 2 | 8 | 10);
        file.flags.midway = past(&file.last_campfire)
            || file.fires.as_ref().is_some_and(|lit| lit.iter().any(past))
            || visited || flags.stone || flags.duelist || flags.shrines[1]
            || flags.vassals[0] || flags.vassals[1] || flags.bragar || flags.akane || flags.murasaki;
    }
    let lands = lands.into();
    check(&file, &lands)
        .and_then(|()| check_growth(&file, &data.tree, strict))
        .and_then(|()| check_gear(&file, &data.loot))
        .and_then(|()| check_ground(&file, &lands))
        .map_err(|why| SaveError::Unreadable(why.into()))?;

    let mut world = World::new_game(data, lands, file.class, file.steps);
    if let Some(charts) = file.charts {
        world.charts = Rng::resume(charts);
    }
    world.flags = file.flags;
    world.last_campfire = file.last_campfire;
    world.doorstep = file.doorstep;
    world.steps = file.steps;
    world.deaths = file.deaths;
    world.tallies = file.tallies;

    let p = &mut world.player;
    p.workshop = file.workshop;
    p.orbs = file.orbs;
    if let Some(state) = file.dice {
        p.dice = Rng::resume(state);
    }
    if let Some(state) = file.orb_luck {
        world.orb_luck = Rng::resume(state);
    }
    p.level = file.level;
    p.xp = file.xp;
    p.points = file.points;
    p.tree = file.tree;
    p.tree.sort_unstable();
    p.ascent = file.ascent;
    p.branches = file.branches;
    p.apply_growth();
    for saved in &file.swords {
        p.owned.push(saved.id);
        p.memories[saved.id as usize] = SwordProgress {
            level: saved.level,
            xp: saved.xp,
        };
    }
    p.gear = file.gear;
    for (sword, gear) in file.in_use {
        p.in_use[sword as usize] = Some(gear);
    }
    p.next_gear = file.next_gear;
    p.equipped = file.equipped;
    p.active = usize::from(p.equipped[0].is_none() && p.equipped[1].is_some());
    p.loadout = file.loadout;
    if strict && !p.valid_loadout(&world.flags) {
        return Err(SaveError::Unreadable("skill ou encaixe impossível".into()));
    }
    p.worn = file.worn;
    p.boons = file.boons;
    p.dress(&world.data);
    world.settle_ascent();
    world.seen.restore(&file.seen);
    for (place, rows) in &file.beyond {
        if place.area_level().is_none() && let Some(seen) = world.seen_of_mut(*place) {
            seen.restore(rows);
        }
    }
    for saved in file.ground {
        let prize = Prize::Gear(saved.prize);
        // As Ruínas antigas eram mais altas. Mesmo salvando antes de entrar de novo,
        // a peça já não pode carregar uma posição que só cabia no mapa antigo.
        let pos = if version < 10 && saved.place.area_level().is_some() {
            vec2(0., 0.)
        } else {
            vec2(saved.pos.0, saved.pos.1)
        };
        world.lay_back(saved.place, pos, prize);
    }
    world.recall_fires(file.fires);
    // Só depois de lembrar os mapas, porque a fogueira pode ficar em outro lugar.
    let bed = world.wake();
    world.player.revive(bed);
    // Abrir o jogo não é descansar. O treino é: cada luta começa do zero.
    if strict {
        world.player.charmed.spent = file.second_chance_used;
        world.player.deeds_a.spent = file.not_today_used;
        world.player.flasks = file.flasks;
    }
    world.seen.look(bed);
    Ok(world)
}

/// Recusa uma árvore ou uma ascendência que o jogo nunca gravaria. No treino um chefe vencido volta a
/// estar de pé, e por isso só a partida confere os pontos de ascendência contra os chefes.
fn check_growth(file: &SaveFile, tree: &Tree, strict: bool) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    let gate = tree.gate_of(file.class);
    for (i, &id) in file.tree.iter().enumerate() {
        rule(usize::from(id.0) < NODES, "casa que não existe")?;
        rule(id != gate, "o portão da classe não custa ponto")?;
        rule(!file.tree[..i].contains(&id), "casa repetida")?;
    }
    rule(tree.joined(file.class, &file.tree), "casa solta na árvore")?;
    // Cada nível dá um ponto, e cada santuário também.
    let prayers = file.flags.shrines.iter().filter(|s| **s).count() as u32;
    rule(
        file.points.checked_add(file.tree.len() as u32) == Some(file.level - 1 + prayers),
        "pontos impossíveis",
    )?;
    rule(
        file.ascent.is_none_or(|a| a.class() == file.class),
        "ascendência de outra classe",
    )?;
    rule(
        file.branches.iter().all(|&n| n <= DEPTH),
        "ramo de ascendência impossível",
    )?;
    let spent: u32 = file.branches.iter().map(|&n| u32::from(n)).sum();
    rule(
        file.ascent.is_some() || spent == 0,
        "casas de ascendência sem ascendência",
    )?;
    let most = if strict {
        earned(&file.flags)
    } else {
        3 * POINTS_PER_BOSS
    };
    rule(spent <= most, "casas de ascendência demais")
}

/// Recusa peças que o jogo nunca gravaria. Os limites são os do grau, e não os da tabela atual, para
/// mudar as faixas depois não invalidar peças antigas. A exceção são os lugares de cada status: tirar
/// um de `spots` em loot.ron torna ilegíveis os saves que já têm uma peça assim.
fn check_gear(file: &SaveFile, loot: &LootDef) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    rule(file.next_gear <= LAST_GEAR, "próximo número impossível")?;
    // Os números não se repetem nem entre a mochila e o chão.
    let mut numbers = HashSet::new();
    let dropped = file.ground.iter().map(|drop| &drop.prize);
    for gear in file.gear.iter().chain(dropped) {
        rule(numbers.insert(gear.id), "número de peça repetido")?;
        rule(gear.id < file.next_gear, "próximo número já usado")?;
        check_piece(gear, loot)?;
    }
    for gear in &file.gear {
        let known = gear
            .sword()
            .is_none_or(|id| file.swords.iter().any(|s| s.id == id));
        rule(known, "peça de arma que o jogador não tem")?;
    }
    for (slot, id) in Slot::ALL.into_iter().zip(file.worn) {
        if let Some(id) = id {
            rule(
                file.gear
                    .iter()
                    .any(|g| g.id == id && g.item.slot() == Some(slot)),
                "peça vestida ausente ou no espaço errado",
            )?;
        }
    }
    let mut used = HashSet::new();
    for &(sword, id) in &file.in_use {
        rule(used.insert(sword), "duas peças em uso na mesma arma")?;
        let mut pieces = file.gear.iter();
        rule(
            pieces.any(|g| g.id == id && g.sword() == Some(sword)),
            "peça em uso que não existe",
        )?;
    }
    Ok(())
}

/// O que vale para qualquer peça, na mochila ou no chão.
fn check_piece(gear: &Gear, loot: &LootDef) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    rule((1..=MAX_LEVEL).contains(&gear.level), "nível da peça inválido")?;
    rule(!gear.ancient || matches!(gear.sword(), Some(SwordId::LuaPartida | SwordId::EspinhoDaRainha)),
        "só armas de missão conservam a força antiga")?;
    let spaces = gear.rarity.spaces();
    rule(gear.affixes.len() <= spaces, "status demais para o grau")?;
    for side in [Side::Force, Side::Way] {
        let count = gear.affixes.iter().filter(|a| a.kind.side() == side);
        rule(
            count.count() <= spaces.div_ceil(2),
            "status demais de um lado",
        )?;
    }
    rule(
        !matches!(gear.item, Item::Wear(Slot::Amulet, _)),
        "amuleto sem tipo",
    )?;
    rule(
        gear.effect
            .is_none_or(|effect| Effect::of(gear.item).contains(&effect)),
        "efeito de outra peça",
    )?;
    rule(
        !gear.ethereal || gear.may_be_ethereal(),
        "peça etérea em espaço que não pode",
    )?;
    rule(
        gear.origin.is_none() || gear.sword().is_some_and(SwordId::traveler),
        "reino de nascença em peça que não tem",
    )?;
    for (i, affix) in gear.affixes.iter().enumerate() {
        // O escudo máximo não exige que a peça ainda seja etérea: ela pode deixar de ser.
        let spots = &loot.affixes[affix.kind as usize].spots;
        let fits = spots.contains(&Spot::of(gear.item));
        rule(fits, "status de outro espaço")?;
        let again = gear.affixes[..i].iter().any(|a| a.kind == affix.kind);
        rule(!again, "status repetido")?;
        // O tier VI só existe em peça amaldiçoada.
        let cursed = gear.cursed && (1..=6).contains(&affix.tier);
        rule(
            cursed || (1..=gear.rarity.top_tier()).contains(&affix.tier),
            "tier acima do grau",
        )?;
        rule(
            (1..=MAX_AFFIX_VALUE).contains(&affix.value),
            "valor de status impossível",
        )?;
    }
    rule(
        gear.sealed
            .is_none_or(|kind| gear.affixes.iter().any(|a| a.kind == kind)),
        "selo em status que a peça não tem",
    )?;
    // A maldição dá o segundo efeito em qualquer grau.
    rule(
        gear.extra.is_none_or(|extra| {
            gear.cursed && Effect::of(gear.item).contains(&extra) && gear.effect != Some(extra)
        }),
        "efeito extra impossível",
    )?;
    rule(
        gear.effect.is_none() || gear.rarity >= Rarity::Mythic,
        "efeito abaixo da mítica",
    )
}

/// Recusa peças no chão fora do mapa.
fn check_ground(file: &SaveFile, lands: &Lands) -> Result<(), &'static str> {
    for drop in &file.ground {
        // Confere as coordenadas mesmo nos mapas que ainda não foram sorteados.
        let size = match lands.map(drop.place) {
            Some(map) => Some((map.w, map.h)),
            None if drop.place.fires().is_some_and(|[n, _]| lands.of_fire(n) == Some(drop.place)) => {
                match (file.version, drop.place) {
                    (8 | 9, Place::Outskirts) => Some((170, 80)),
                    (8 | 9, Place::Edge) => Some((208, 78)),
                    (SAVE_VERSION, _) => Some((crate::areas::W, crate::areas::H)),
                    _ => None,
                }
            }
            None => None,
        };
        let inside = size.is_some_and(|(w, h)| {
            let (x, y) = drop.pos;
            let fits = |v: f32, blocks: usize| v >= 0.0 && v < blocks as f32 * TILE;
            fits(x, w) && fits(y, h)
        });
        if !inside {
            return Err("peça no chão fora do mapa");
        }
    }
    Ok(())
}

fn read<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, SaveError> {
    ron::from_str(text).map_err(|e| match e.code {
        ron::Error::NoSuchEnumVariant { ref found, .. } => SaveError::UnknownContent(found.clone()),
        _ => SaveError::Unreadable(e.to_string()),
    })
}

/// Recusa valores que o jogo nunca gravaria.
fn check(file: &SaveFile, lands: &Lands) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    rule((1..=MAX_LEVEL).contains(&file.level), "nível impossível")?;
    rule(
        xp_for_next(file.level).map_or(file.xp == 0, |cost| file.xp < cost),
        "experiência impossível",
    )?;
    for (i, sword) in file.swords.iter().enumerate() {
        let again = file.swords[..i].iter().any(|s| s.id == sword.id);
        rule(!again, "espada repetida")?;
        rule(
            (1..=MAX_SWORD_LEVEL).contains(&sword.level)
                && sword_xp_for_next(sword.level).map_or(sword.xp == 0, |cost| sword.xp < cost),
            "nível de espada impossível",
        )?;
    }
    let owned = |id: SwordId| file.swords.iter().find(|s| s.id == id);
    let equipped = file.equipped;
    rule(
        equipped.iter().flatten().all(|&id| owned(id).is_some()),
        "espada equipada que o jogador não tem",
    )?;
    rule(
        equipped[0].is_none() || equipped[0] != equipped[1],
        "a mesma espada nos dois espaços",
    )?;
    rule(
        file.swords.is_empty() || equipped.iter().any(Option::is_some),
        "nenhuma espada na mão",
    )?;
    for boss in [
        (EnemyKind::Bragar, file.flags.bragar),
        (EnemyKind::Akane, file.flags.akane),
        (EnemyKind::Murasaki, file.flags.murasaki),
    ] {
        let mine = |b: &&Boon| Boon::offered(boss.0).contains(b);
        let taken = file.boons.iter().filter(mine).count();
        rule(
            taken <= usize::from(boss.1),
            "bônus que o jogador não ganhou",
        )?;
    }
    let door = |place| lands.map(place).and_then(|map| map.doorstep());
    rule(
        file.doorstep.is_none_or(|place| door(place).is_some()),
        "checkpoint sem porta de chefe",
    )?;
    rule(
        file.flasks.iter().all(|f| f.valid()),
        "frasco impossível",
    )?;
    rule(
        (file.version >= 10 || file.last_campfire < 12) && lands.of_fire(file.last_campfire).is_some(),
        "fogueira que não existe",
    )
}
