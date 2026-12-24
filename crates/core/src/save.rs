use std::collections::HashSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::blades::Tally;
use crate::boon::Boon;
use crate::data::{ClassId, EnemyKind, GameData, SwordId};
use crate::gear::{Gear, GearId, MAX_AFFIX_VALUE};
use crate::lands::{Lands, Place, Realm};
use crate::loot::{Charm, CharmKind, LootDef, Prize, Rarity, WORN};
use crate::map::TILE;
use crate::math::{Rng, vec2};
use crate::progress::{MAX_LEVEL, MAX_SWORD_LEVEL, SwordProgress, sword_xp_for_next, xp_for_next};
use crate::technique::TechniqueId;
use crate::workshop::{Item, Workshop};
use crate::world::{Flags, World};

/// A partir da 3, cada bioma é um mundo com mapa próprio. A partir da 4, cada arma guardada é uma
/// peça com status.
pub const SAVE_VERSION: u32 = 4;
const WORLDS_SPLIT: u32 = 3;
const PIECES: u32 = 4;
/// De um save antigo, quantas cópias de cada arma viram peças.
const KEPT_COPIES: u32 = 20;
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

/// A versão de um jogo salvo, sem abrir o resto.
pub fn version_of(text: &str) -> Option<u32> {
    ron::from_str::<Header>(text).ok().map(|h| h.version)
}

#[derive(Serialize, Deserialize)]
struct SavedSword {
    id: SwordId,
    level: u32,
    xp: u32,
    /// Só nos saves de antes das peças: quantas tinha, por raridade. Quem vem de antes das
    /// raridades não tem a lista, e a arma vale uma rara.
    #[serde(default, skip_serializing)]
    #[serde(deserialize_with = "read_old_copies")]
    copies: Option<[u32; 7]>,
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

fn read_old_copies<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Option<[u32; 7]>, D::Error> {
    read_counts(de).map(Some)
}

const ONE_RARE: [u32; 7] = [0, 0, 1, 0, 0, 0, 0];

/// Quantos amuletos de um tipo, por raridade.
#[derive(Serialize, Deserialize)]
struct SavedCharm {
    kind: CharmKind,
    #[serde(deserialize_with = "read_counts")]
    counts: [u32; 7],
}

/// Uma peça que ficou no chão de um lugar.
#[derive(Serialize, Deserialize)]
struct SavedDrop {
    place: Place,
    pos: (f32, f32),
    prize: SavedPrize,
}

#[derive(Serialize, Deserialize)]
enum SavedPrize {
    Charm { kind: CharmKind, rarity: Rarity },
    Blade(Gear),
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
    #[serde(default)]
    gear: Vec<Gear>,
    #[serde(default)]
    in_use: Vec<(SwordId, GearId)>,
    #[serde(default)]
    next_gear: GearId,
    #[serde(default)]
    ground: Vec<SavedDrop>,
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
                SavedSword {
                    id,
                    level,
                    xp,
                    copies: None,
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
                    Prize::Orb => return None,
                    Prize::Charm(Charm { kind, rarity }) => SavedPrize::Charm {
                        kind: *kind,
                        rarity: *rarity,
                    },
                    Prize::Blade(gear) => SavedPrize::Blade(gear.clone()),
                };
                Some(SavedDrop {
                    place,
                    pos: (drop.pos.x, drop.pos.y),
                    prize,
                })
            })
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
    let mut melted = 0;
    if version < PIECES {
        melted = forge_pieces(&mut file, &data.loot);
        file.ground.clear();
    } else {
        check_gear(&file)
            .and_then(|()| check_ground(&file, &lands))
            .map_err(|why| SaveError::Unreadable(why.into()))?;
    }

    let mut world = World::new_game(data, lands, file.class, file.steps);
    world.flags = file.flags;
    world.last_campfire = file.last_campfire;
    world.doorstep = file.doorstep;
    world.melted = melted;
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
    }
    p.gear = file.gear;
    for (sword, gear) in file.in_use {
        p.in_use[sword as usize] = Some(gear);
    }
    p.next_gear = file.next_gear;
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
    for saved in file.ground {
        let prize = match saved.prize {
            SavedPrize::Charm { kind, rarity } => Prize::Charm(Charm { kind, rarity }),
            SavedPrize::Blade(gear) => Prize::Blade(gear),
        };
        world.lay_back(saved.place, vec2(saved.pos.0, saved.pos.1), prize);
    }
    // Só depois de lembrar os mapas, porque a fogueira pode ficar em outro lugar.
    let bed = world.wake();
    world.player.revive(bed);
    world.seen.look(bed);
    Ok(world)
}

/// Transforma os contadores de um save antigo em peças, sempre as mesmas para o mesmo arquivo.
/// Devolve quantas cópias passaram do limite e viraram fragmentos.
fn forge_pieces(file: &mut SaveFile, loot: &LootDef) -> u32 {
    file.gear.clear();
    file.in_use.clear();
    let mut next = 0;
    let (mut melted, mut fragments) = (0u32, 0u32);
    for sword in &file.swords {
        let item = Item::Weapon(sword.id);
        let mut counts = sword.copies.unwrap_or(ONE_RARE);
        if counts == [0; 7] {
            counts[Rarity::Common as usize] = 1;
        }
        let seed = file
            .steps
            .wrapping_mul(31)
            .wrapping_add(file.class as u64)
            .wrapping_mul(31)
            .wrapping_add(sword.id as u64);
        let mut rng = Rng::new(seed);
        let favorite = file.workshop.favorites.contains(&item);
        let mut room = KEPT_COPIES;
        let first = next;
        for rarity in Rarity::ALL.into_iter().rev() {
            let count = counts[rarity as usize];
            let kept = count.min(room);
            room -= kept;
            for _ in 0..kept {
                let mut gear = Gear::roll(next, item, rarity, loot, &mut rng);
                gear.favorite = favorite;
                file.gear.push(gear);
                next += 1;
            }
            let rest = count - kept;
            melted = melted.saturating_add(rest);
            fragments = fragments.saturating_add(rest.saturating_mul(rarity.value()));
        }
        // A primeira é a de maior grau.
        file.in_use.push((sword.id, first));
    }
    file.next_gear = next;
    file.workshop.fragments = file.workshop.fragments.saturating_add(fragments);
    let amulet = |item: &Item| matches!(item, Item::Amulet(_));
    file.workshop.favorites.retain(amulet);
    melted
}

/// Recusa peças que o jogo nunca gravaria. Os limites são os do grau, e não os da tabela atual, para
/// mudar as faixas depois não invalidar peças antigas.
fn check_gear(file: &SaveFile) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    rule(file.next_gear <= LAST_GEAR, "próximo número impossível")?;
    // Os números não se repetem nem entre a mochila e o chão.
    let mut numbers = HashSet::new();
    let dropped = file.ground.iter().filter_map(|drop| match &drop.prize {
        SavedPrize::Blade(gear) => Some(gear),
        SavedPrize::Charm { .. } => None,
    });
    for gear in file.gear.iter().chain(dropped) {
        rule(numbers.insert(gear.id), "número de peça repetido")?;
        rule(gear.id < file.next_gear, "próximo número já usado")?;
        check_piece(gear)?;
    }
    for gear in &file.gear {
        let known = gear
            .sword()
            .is_some_and(|id| file.swords.iter().any(|s| s.id == id));
        rule(known, "peça de arma que o jogador não tem")?;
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
fn check_piece(gear: &Gear) -> Result<(), &'static str> {
    let rule = |ok: bool, why: &'static str| if ok { Ok(()) } else { Err(why) };
    rule(
        gear.affixes.len() <= gear.rarity.affixes(),
        "status demais para o grau",
    )?;
    for (i, affix) in gear.affixes.iter().enumerate() {
        let again = gear.affixes[..i].iter().any(|a| a.kind == affix.kind);
        rule(!again, "status repetido")?;
        rule(
            (1..=gear.rarity.top_tier()).contains(&affix.tier),
            "tier acima do grau",
        )?;
        rule(
            (1..=MAX_AFFIX_VALUE).contains(&affix.value),
            "valor de status impossível",
        )?;
    }
    rule(
        gear.effect.is_none() || gear.rarity >= Rarity::Mythic,
        "efeito abaixo da mítica",
    )
}

/// Recusa peças no chão fora do mapa, ou que não são armas nem amuletos.
fn check_ground(file: &SaveFile, lands: &Lands) -> Result<(), &'static str> {
    for drop in &file.ground {
        let inside = lands.map(drop.place).is_some_and(|map| {
            let (x, y) = drop.pos;
            let fits = |v: f32, blocks: usize| v >= 0.0 && v < blocks as f32 * TILE;
            fits(x, map.w) && fits(y, map.h)
        });
        if !inside {
            return Err("peça no chão fora do mapa");
        }
        if matches!(&drop.prize, SavedPrize::Blade(gear) if gear.sword().is_none()) {
            return Err("peça de arma que não é arma");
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
