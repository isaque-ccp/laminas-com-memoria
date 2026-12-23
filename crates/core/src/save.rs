use std::fmt;

use serde::{Deserialize, Serialize};

use crate::blades::Tally;
use crate::boon::Boon;
use crate::data::{ClassId, EnemyKind, GameData, SwordId};
use crate::lands::{Lands, Place, Realm};
use crate::loot::{CharmKind, WORN};
use crate::progress::{MAX_LEVEL, MAX_SWORD_LEVEL, SwordProgress, sword_xp_for_next, xp_for_next};
use crate::technique::TechniqueId;
use crate::workshop::Workshop;
use crate::world::{Flags, World};

/// A partir da 3, cada bioma é um mundo com mapa próprio.
pub const SAVE_VERSION: u32 = 3;
const WORLDS_SPLIT: u32 = 3;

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
                write!(f, "é da versão {v}, e este jogo lê de 1 a {SAVE_VERSION}")
            }
            SaveError::UnknownContent(what) => write!(f, "cita algo que não existe: {what}"),
        }
    }
}

#[derive(Deserialize)]
struct Header {
    version: u32,
}

#[derive(Serialize, Deserialize)]
struct SavedSword {
    id: SwordId,
    level: u32,
    xp: u32,
    /// Quantas tem, por raridade. As de antes das raridades viram raras.
    #[serde(default = "one_rare")]
    #[serde(deserialize_with = "read_counts")]
    copies: [u32; 7],
}

// Os saves originais tinham apenas comum, raro e lendário.
fn read_counts<'de, D: serde::Deserializer<'de>>(de: D) -> Result<[u32; 7], D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Counts {
        Current([u32; 7]),
        Original([u32; 3]),
    }
    Ok(match Counts::deserialize(de)? {
        Counts::Current(counts) => counts,
        Counts::Original([common, rare, legendary]) => [common, 0, rare, 0, legendary, 0, 0],
    })
}

fn one_rare() -> [u32; 7] {
    [0, 0, 1, 0, 0, 0, 0]
}

/// Quantos amuletos de um tipo, por raridade.
#[derive(Serialize, Deserialize)]
struct SavedCharm {
    kind: CharmKind,
    #[serde(deserialize_with = "read_counts")]
    counts: [u32; 7],
}

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    class: ClassId,
    level: u32,
    xp: u32,
    points: u32,
    strength: u32,
    vigor: u32,
    endurance: u32,
    swords: Vec<SavedSword>,
    equipped: [Option<SwordId>; 2],
    pinned: Option<TechniqueId>,
    flags: Flags,
    last_campfire: u8,
    /// O castelo cuja porta do chefe é o checkpoint.
    #[serde(default)]
    doorstep: Option<Place>,
    steps: u64,
    deaths: u32,
    /// Não existem nos jogos salvos antes do loot.
    #[serde(default)]
    charms: Vec<SavedCharm>,
    #[serde(default)]
    worn: [Option<CharmKind>; WORN],
    /// Os bônus escolhidos dos chefes.
    #[serde(default)]
    boons: Vec<Boon>,
    /// As vitórias contra os chefes. Não existem nos jogos salvos de quando a espada deles vinha com
    /// certeza.
    #[serde(default)]
    tallies: Option<[Tally; Realm::ALL.len()]>,
    /// O que já foi visto do mapa. Não existe nos jogos salvos antes dele.
    #[serde(default)]
    seen: Vec<String>,
    /// O que já foi visto dos outros lugares.
    #[serde(default)]
    beyond: Vec<(Place, Vec<String>)>,
    #[serde(default)]
    workshop: Workshop,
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
        strength: p.strength,
        vigor: p.vigor,
        endurance: p.endurance,
        swords: p
            .owned
            .iter()
            .map(|&id| {
                let SwordProgress { level, xp } = p.memory(id);
                let copies = p.blades[id as usize];
                SavedSword {
                    id,
                    level,
                    xp,
                    copies,
                }
            })
            .collect(),
        equipped: p.equipped,
        pinned: p.pinned,
        flags: world.flags,
        last_campfire: world.last_campfire,
        doorstep: world.doorstep,
        steps: world.steps,
        deaths: world.deaths,
        charms: CharmKind::ALL
            .into_iter()
            .map(|kind| SavedCharm {
                kind,
                counts: p.bag.counts[kind as usize],
            })
            .filter(|saved| saved.counts != [0; 7])
            .collect(),
        worn: p.bag.worn,
        boons: p.boons.clone(),
        tallies: Some(world.tallies),
        seen: rows(Place::Village).unwrap_or_default(),
        workshop: p.workshop.clone(),
        beyond: Place::ALL[1..]
            .iter()
            .filter_map(|&place| rows(place).map(|rows| (place, rows)))
            .collect(),
    };
    ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .expect("os dados do jogo sempre viram texto")
}

/// Recria a partida, com o jogador na última fogueira.
pub fn from_text(text: &str, data: GameData, lands: impl Into<Lands>) -> Result<World, SaveError> {
    let Header { version } = read(text)?;
    if !(1..=SAVE_VERSION).contains(&version) {
        return Err(SaveError::Version(version));
    }
    let mut file: SaveFile = read(text)?;
    if version < WORLDS_SPLIT {
        // Os mapas de fora dos castelos são outros. Quem vem de antes deles acorda na vila.
        file.seen.clear();
        file.beyond.retain(|(place, _)| place.castle());
        file.last_campfire = 0;
        file.doorstep = None;
    }
    let lands = lands.into();
    check(&file, &lands).map_err(|why| SaveError::Unreadable(why.into()))?;

    let mut world = World::new_game(data, lands, file.class, file.steps);
    world.flags = file.flags;
    world.last_campfire = file.last_campfire;
    world.doorstep = file.doorstep;
    world.steps = file.steps;
    world.deaths = file.deaths;
    world.owed = file.tallies.is_none();
    let once = [file.flags.bragar, file.flags.akane, file.flags.murasaki].map(|beaten| Tally {
        wins: u32::from(beaten),
        dry: 0,
    });
    world.tallies = file.tallies.unwrap_or(once);

    let p = &mut world.player;
    p.workshop = file.workshop;
    p.level = file.level;
    p.xp = file.xp;
    p.points = file.points;
    p.strength = file.strength;
    p.vigor = file.vigor;
    p.endurance = file.endurance;
    p.apply_growth();
    for saved in &file.swords {
        p.owned.push(saved.id);
        p.memories[saved.id as usize] = SwordProgress {
            level: saved.level,
            xp: saved.xp,
        };
        p.blades[saved.id as usize] = saved.copies;
    }
    p.equipped = file.equipped;
    p.active = usize::from(p.equipped[0].is_none() && p.equipped[1].is_some());
    p.pinned = file.pinned;
    for saved in &file.charms {
        p.bag.counts[saved.kind as usize] = saved.counts;
    }
    p.bag.worn = file.worn;
    p.boons = file.boons;
    p.dress(&world.data);
    world.seen.restore(&file.seen);
    for (place, rows) in &file.beyond {
        if let Some(seen) = world.seen_of_mut(*place) {
            seen.restore(rows);
        }
    }
    // Só depois de lembrar os mapas, porque a fogueira pode ficar em outro lugar.
    let bed = world.wake();
    world.player.revive(bed);
    world.seen.look(bed);
    Ok(world)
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
    let spent = [file.points, file.strength, file.vigor, file.endurance];
    let total = spent.iter().try_fold(0_u32, |sum, n| sum.checked_add(*n));
    // Cada nível dá um ponto, e cada santuário também.
    let prayers = file.flags.shrines.iter().filter(|s| **s).count() as u32;
    rule(
        total == Some(file.level - 1 + prayers),
        "pontos impossíveis",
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
    rule(
        file.pinned.is_none_or(|t| {
            let mut mine = file.swords.iter();
            mine.any(|s| TechniqueId::of(s.id) == t && s.level == MAX_SWORD_LEVEL)
        }),
        "técnica fixada sem ter sido aprendida",
    )?;
    for (i, charm) in file.charms.iter().enumerate() {
        let again = file.charms[..i].iter().any(|c| c.kind == charm.kind);
        rule(!again, "amuleto repetido")?;
    }
    for (i, kind) in file.worn.iter().enumerate() {
        let Some(kind) = kind else { continue };
        let twice = file.worn[..i].contains(&Some(*kind));
        let mut charms = file.charms.iter();
        let owned = charms.any(|c| c.kind == *kind && c.counts != [0; 7]);
        rule(owned && !twice, "amuleto em uso que o jogador não tem")?;
    }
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
        lands.of_fire(file.last_campfire).is_some(),
        "fogueira que não existe",
    )
}
