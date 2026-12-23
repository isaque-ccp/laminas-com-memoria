use std::fmt;

use serde::{Deserialize, Serialize};

use crate::data::{ClassId, GameData, SwordId};
use crate::map::{Map, Marker};
use crate::progress::{MAX_LEVEL, MAX_SWORD_LEVEL, SwordProgress, sword_xp_for_next, xp_for_next};
use crate::technique::TechniqueId;
use crate::world::{Flags, World};

pub const SAVE_VERSION: u32 = 1;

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
            SaveError::Version(v) => write!(f, "é da versão {v}, e este jogo lê a {SAVE_VERSION}"),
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
    steps: u64,
    deaths: u32,
}

pub fn to_text(world: &World) -> String {
    let p = &world.player;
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
                SavedSword { id, level, xp }
            })
            .collect(),
        equipped: p.equipped,
        pinned: p.pinned,
        flags: world.flags,
        last_campfire: world.last_campfire,
        steps: world.steps,
        deaths: world.deaths,
    };
    ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .expect("os dados do jogo sempre viram texto")
}

/// Recria a partida, com o jogador na última fogueira.
pub fn from_text(text: &str, data: GameData, map: Map) -> Result<World, SaveError> {
    let Header { version } = read(text)?;
    if version != SAVE_VERSION {
        return Err(SaveError::Version(version));
    }
    let file: SaveFile = read(text)?;
    check(&file, &map).map_err(|why| SaveError::Unreadable(why.into()))?;

    let mut world = World::new_game(data, map, file.class, file.steps);
    world.flags = file.flags;
    world.last_campfire = file.last_campfire;
    world.steps = file.steps;
    world.deaths = file.deaths;
    world.populate();

    let bed = world.bed();
    let p = &mut world.player;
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
    }
    p.equipped = file.equipped;
    p.active = usize::from(p.equipped[0].is_none() && p.equipped[1].is_some());
    p.pinned = file.pinned;
    p.revive(bed);
    Ok(world)
}

fn read<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, SaveError> {
    ron::from_str(text).map_err(|e| match e.code {
        ron::Error::NoSuchEnumVariant { ref found, .. } => SaveError::UnknownContent(found.clone()),
        _ => SaveError::Unreadable(e.to_string()),
    })
}

/// Recusa valores que o jogo nunca gravaria.
fn check(file: &SaveFile, map: &Map) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    rule((1..=MAX_LEVEL).contains(&file.level), "nível impossível")?;
    rule(
        xp_for_next(file.level).map_or(file.xp == 0, |cost| file.xp < cost),
        "experiência impossível",
    )?;
    let spent = [file.points, file.strength, file.vigor, file.endurance];
    let total = spent.iter().try_fold(0_u32, |sum, n| sum.checked_add(*n));
    rule(total == Some(file.level - 1), "pontos impossíveis")?;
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
        file.pinned
            .is_none_or(|t| owned(t.sword()).is_some_and(|s| s.level == MAX_SWORD_LEVEL)),
        "técnica fixada sem ter sido aprendida",
    )?;
    rule(
        map.first(Marker::Campfire(file.last_campfire)).is_some(),
        "fogueira que não existe",
    )
}
