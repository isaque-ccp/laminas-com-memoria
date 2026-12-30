//! Joga um roteiro gravado e salva fotos da tela, para conferir o jogo sem jogar.

use std::collections::VecDeque;
use std::path::PathBuf;

use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind};
use laminas_core::flask::FlaskKind;
use laminas_core::gear::{Family, Slot, Spot};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, TILE, tile_of};
use laminas_core::math::{Vec2, vec2};
use laminas_core::modifier::ModId;
use laminas_core::orb::OrbKind;
use laminas_core::skill::SkillId;
use laminas_core::world::{Event, World};

use crate::screens::MenuAction;

/// O que os roteiros procuram em um mapa sorteado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landmark {
    Den,
    Champion,
    Duelist,
    Chest,
    Shrine,
    Stone,
    /// A fogueira do meio da área.
    Fire,
    Horde,
    Door(Place),
}

impl Landmark {
    fn is(self, marker: Marker) -> bool {
        match self {
            Landmark::Den => matches!(marker, Marker::Den(_)),
            Landmark::Champion => matches!(marker, Marker::Champion(_)),
            Landmark::Duelist => marker == Marker::Spawn(EnemyKind::Duelist),
            Landmark::Chest => matches!(marker, Marker::Chest(_)),
            Landmark::Shrine => matches!(marker, Marker::Shrine(_)),
            Landmark::Stone => marker == Marker::Stone,
            Landmark::Fire => Place::AREAS
                .into_iter()
                .filter_map(Place::fires)
                .any(|[_, middle]| marker == Marker::Campfire(middle)),
            Landmark::Horde => matches!(marker, Marker::Horde(_)),
            Landmark::Door(to) => marker == Marker::Exit(to),
        }
    }

    /// Onde parar: ao lado do que se usa, e a alguns passos de inimigos e portas.
    pub fn spot(self, map: &Map) -> Option<Vec2> {
        let steps = match self {
            Landmark::Champion | Landmark::Duelist | Landmark::Horde | Landmark::Door(_) => 5,
            _ => 1,
        };
        let from = map.markers().iter().find(|(m, _)| self.is(*m))?.1;
        let mut seen = vec![tile_of(from)];
        let mut line = VecDeque::from([(tile_of(from), 0)]);
        while let Some(((x, y), gone)) = line.pop_front() {
            if gone >= steps {
                return Some(vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE);
            }
            for next in [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)] {
                if !map.solid(next.0, next.1) && !seen.contains(&next) {
                    seen.push(next);
                    line.push_back((next, gone + 1));
                }
            }
        }
        None
    }
}

/// Uma linha do roteiro.
#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    /// Repete os comandos por alguns passos. Toques valem só no primeiro.
    Steps(u32, Input),
    Photo(String),
    Menu(MenuAction),
    /// Leva o jogador a um bloco do mapa.
    Place(i32, i32),
    /// Leva o jogador para perto de algo do mapa, que muda de lugar a cada sorteio.
    Near(Landmark),
    /// Fixa a semente da partida, para os mapas sorteados saírem iguais.
    Seed(u64),
    /// Passa pela porta que leva a este lugar.
    Travel(Place),
    /// Dá todas as espadas dominadas e alguns níveis, para fotografar o fim do jogo.
    Everything,
    /// Põe na mão a espada de número 1 a 8 e enche o que ela guarda.
    Sword(usize),
    /// Deixa no chão uma arma do grau de índice 0 a 6, cada grau num ponto para caberem lado a lado.
    Piece(usize),
    /// Deixa no chão, ao lado do jogador, uma peça deste grau e deste espaço.
    PieceAt(usize, Spot),
    /// Abre a aba Status.
    Status,
    /// Abre a aba Árvore.
    Tree,
    /// Abre o painel/escolha de ascendência.
    Ascent,
    /// Dá `n` pontos para gastar na árvore.
    Points(u32),
    /// Põe orbes na bolsa, ou um no chão, ao lado do jogador.
    Orb(OrbKind, u32, bool),
    /// Abre a tela de criar, na peça de agora ou em uma nova deste grau e deste espaço.
    Craft(Option<(usize, Spot)>),
    /// Veste a pior peça antiga e põe a pior nova no chão, na mochila ou no baú.
    Worst(Where),
    /// Cria um esqueleto a tantos pixels do jogador: parado, ou no meio de um golpe.
    Foe {
        x: i32,
        y: i32,
        strikes: bool,
    },
    /// Cria um inimigo avisando o ataque especial. Bragar usa o corpo que já está na arena.
    Special {
        kind: EnemyKind,
        x: i32,
        y: i32,
    },
    /// Cria um esqueleto com a postura quebrada.
    Broken {
        x: i32,
        y: i32,
    },
    /// Faz o chefe da luta começar um golpe agora.
    Order(BossMove),
    /// Derrama tantas poças em volta do jogador.
    Pools(i32),
    /// Deixa o chefe da luta com esta porcentagem da vida.
    Wound(i32),
    /// Murasaki já caiu.
    Slain,
    /// Enche o medidor de veneno até esta porcentagem.
    Sick(i32),
    /// Abre o portal do Jardim, como se Bragar já tivesse caído.
    /// Akane já caiu uma vez, e pode ser chamada de novo.
    Beaten,
    /// Enche a bolsa de amuletos, ou deixa alguns no chão em volta.
    Charms,
    Loot,
    /// Enche a mochila de peças de todos os espaços e veste o conjunto da Forja e um anel.
    Outfit,
    /// Ensina várias skills, dá quatro modificadores e encaixa alguns.
    Skills,
    /// Deixa o personagem devendo um modificador, como um baú de covil.
    Owed,
    /// Deixa o personagem como um antigo: sem skill e sem modificador.
    Forget,
    /// Enche a mochila de espadas de todos os graus, com fragmentos para a Forja.
    Bag,
    Portal,
    /// Mostra a tela final.
    Finish,
    /// Abre um baú de chefe com sete peças.
    Chest,
    /// Joga em tempo real por alguns segundos e mede os quadros.
    Measure(u32),
    /// Vence os guardas de todos os castelos.
    Vassals,
    /// Derruba o campeão deste covil.
    Den(u8),
    /// Leva o jogador para perto deste ponto de horda e chama o bando com líder.
    Horde(u8),
    /// O jogador cai.
    Fall,
    /// Equipa uma skill (ou esvazia) no espaço 0..3, ensinando se preciso.
    Skill(usize, Option<SkillId>),
    /// Encaixa um modificador no espaço 0..3.
    Fit(usize, ModId),
    /// Deixa a mana nesta porcentagem da reserva.
    Mana(u32),
    /// Aperta o botão de um frasco. Com a barra cheia, ela cai antes para o gole valer.
    Flask(FlaskKind),
    /// Deixa o escudo nesta porcentagem. Sem escudo nenhum, veste antes um conjunto etéreo.
    Ward(u32),
    /// Deixa no chão uma peça etérea do grau de índice 0 a 6.
    Ethereal(usize),
    /// Ajusta o nível do jogador.
    Level(u32),
    /// Leva o jogador ao lado do ferreiro.
    Smith,
    /// Começa um jogo novo com esta classe.
    Class(ClassId),
    /// Deixa no chão, ao lado do jogador, a arma do viajante de índice 0 a 4 nascida no lugar de
    /// índice 0 a 3: ferreiro, Forja, Sangue e Veneno.
    Born(usize, usize),
    /// Dá as cinco armas do viajante, cada uma nascida no ferreiro e nos três reinos.
    Travelers,
    /// Acende a marca da regra de classe nesta porcentagem, para as fotos.
    Rule(u32),
}

/// Onde a pior ficha aparece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    Floor,
    Kept,
    Chest,
    Craft,
}

/// Pasta das fotos e roteiro, vindos da linha de comando.
pub struct Capture {
    pub dir: PathBuf,
    pub cues: Vec<Cue>,
}

impl Capture {
    /// Lê `--captura <pasta> --roteiro <arquivo>`. Sem `--captura`, o jogo abre normalmente.
    pub fn from_args(args: &[String]) -> Result<Option<Capture>, String> {
        let value = |flag: &str| {
            let at = args.iter().position(|a| a == flag)?;
            args.get(at + 1).cloned()
        };
        let Some(dir) = value("--captura") else {
            return Ok(None);
        };
        let script = value("--roteiro").ok_or("--captura precisa de --roteiro <arquivo>")?;
        let text = std::fs::read_to_string(&script).map_err(|e| format!("{script}: {e}"))?;
        std::fs::create_dir_all(&dir).map_err(|e| format!("{dir}: {e}"))?;
        Ok(Some(Capture {
            dir: dir.into(),
            cues: parse(&text)?,
        }))
    }
}

fn spot_of(name: &str) -> Result<Spot, String> {
    Ok(match name {
        "arma" => Spot::Weapon,
        "capacete" => Spot::Slot(Slot::Helm),
        "luva" => Spot::Slot(Slot::Glove),
        "cinto" => Spot::Slot(Slot::Belt),
        "bota" => Spot::Slot(Slot::Boot),
        "anel" => Spot::Slot(Slot::Ring),
        "amuleto" => Spot::Slot(Slot::Amulet),
        other => return Err(format!("não conheço o espaço \"{other}\"")),
    })
}

fn orb_of(name: &str) -> Result<OrbKind, String> {
    Ok(match name {
        "acaso" => OrbKind::Chance,
        "acrescimo" => OrbKind::Growth,
        "medida" => OrbKind::Measure,
        "vazio" => OrbKind::Void,
        "eter" => OrbKind::Ether,
        "tempera" => OrbKind::Temper,
        "selo" => OrbKind::Seal,
        "alma" => OrbKind::Soul,
        "maldito" => OrbKind::Curse,
        "andarilho" => OrbKind::Essence(Family::Wanderer),
        "forja" => OrbKind::Essence(Family::Forge),
        "sangue" => OrbKind::Essence(Family::Blood),
        "veneno" => OrbKind::Essence(Family::Venom),
        other => return Err(format!("não conheço o orbe \"{other}\"")),
    })
}

/// Leva o roteiro a um lugar pela porta principal dele, mesmo que daqui não haja caminho.
pub fn go(world: &mut World, to: Place) -> Vec<Event> {
    if let Some(&door) = to.doors().first()
        && !to.doors().contains(&world.place)
    {
        world.travel(door, &mut Vec::new());
    }
    let mut events = Vec::new();
    world.travel(to, &mut events);
    events
}

/// O lugar com este nome curto.
fn place(name: &str) -> Result<Place, String> {
    Ok(match name {
        "vila" => Place::Village,
        "floresta" | "beira" => Place::Edge,
        "mata" => Place::Thicket,
        "campina" => Place::Howling,
        "bosque" => Place::Grove,
        "coracao" => Place::Heart,
        "ruinas" | "fora" => Place::Outskirts,
        "cemiterio" => Place::Graveyard,
        "estrada" => Place::Road,
        "fundicao" => Place::Foundry,
        "carmesim" => Place::Crimson,
        "pantano" => Place::Swamp,
        "ninho" => Place::Nest,
        "fortaleza" => Place::Forge,
        "palacio" => Place::Palace,
        other => return Err(format!("não conheço o lugar \"{other}\"")),
    })
}

pub fn parse(text: &str) -> Result<Vec<Cue>, String> {
    let mut cues = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let mut words = line.split('#').next().unwrap_or("").split_whitespace();
        let Some(first) = words.next() else { continue };
        let fail = |what: &str| format!("roteiro, linha {}: {what}", i + 1);
        let mut word = |what: &str| words.next().ok_or_else(|| fail(&format!("falta {what}")));
        let number = |text: &str| {
            text.parse::<i32>()
                .map_err(|_| fail(&format!("\"{text}\" não é um número")))
        };
        let special = match first {
            "foto" => Some(Cue::Photo(word("o nome da foto")?.into())),
            "tudo" => Some(Cue::Everything),
            "espada" => match number(word("o número da espada")?)? {
                n @ 1..=22 => Some(Cue::Sword(n as usize - 1)),
                _ => return Err(fail("as armas vão de 1 a 22")),
            },
            "classe" => Some(Cue::Class(match word("a classe")? {
                "ronin" => ClassId::Ronin,
                "cavaleiro" => ClassId::Knight,
                "berserker" => ClassId::Berserker,
                "assassino" => ClassId::Assassin,
                "arqueiro" => ClassId::Archer,
                "mago" => ClassId::Mage,
                "monge" => ClassId::Monk,
                other => return Err(fail(&format!("não conheço a classe \"{other}\""))),
            })),
            "viajante" => Some(Cue::Travelers),
            "ferreiro" => Some(Cue::Smith),
            "solta" => {
                let weapon = match number(word("a arma")?)? {
                    n @ 1..=5 => n as usize - 1,
                    _ => return Err(fail("as armas do viajante vão de 1 a 5")),
                };
                let birth = match number(word("o lugar")?)? {
                    n @ 0..=3 => n as usize,
                    _ => return Err(fail("os lugares vão de 0 a 3")),
                };
                Some(Cue::Born(weapon, birth))
            }
            "regra" => Some(Cue::Rule(
                number(word("a porcentagem")?)?.clamp(0, 100) as u32
            )),
            "peca" => {
                let grade = match number(word("o grau")?)? {
                    n @ 1..=7 => n as usize - 1,
                    _ => return Err(fail("os graus vão de 1 a 7")),
                };
                Some(match words.next() {
                    None => Cue::Piece(grade),
                    Some(spot) => Cue::PieceAt(grade, spot_of(spot).map_err(|e| fail(&e))?),
                })
            }
            "orbe" => {
                let kind = orb_of(word("o nome do orbe")?).map_err(|e| fail(&e))?;
                let count = number(word("a quantidade")?)?.max(0) as u32;
                let floor = match words.next() {
                    None => false,
                    Some("chao") => true,
                    Some(other) => return Err(fail(&format!("não conheço \"{other}\""))),
                };
                Some(Cue::Orb(kind, count, floor))
            }
            "criar" => Some(Cue::Craft(match words.next() {
                None => None,
                Some(grade) => {
                    let grade = match number(grade)? {
                        n @ 1..=7 => n as usize - 1,
                        _ => return Err(fail("os graus vão de 1 a 7")),
                    };
                    let spot = words.next().ok_or_else(|| fail("falta o espaço"))?;
                    Some((grade, spot_of(spot).map_err(|e| fail(&e))?))
                }
            })),
            "status" => Some(Cue::Status),
            "arvore" => Some(Cue::Tree),
            "ascendencia" => Some(Cue::Ascent),
            "pontos" => Some(Cue::Points(number(word("quantos pontos")?)?.max(0) as u32)),
            "pior" => Some(Cue::Worst(match words.next() {
                None => Where::Floor,
                Some("guardada") => Where::Kept,
                Some("bau") => Where::Chest,
                Some("criar") => Where::Craft,
                Some(other) => return Err(fail(&format!("não conheço \"{other}\""))),
            })),
            "alvo" | "ataque" => Some(Cue::Foe {
                x: number(word("a distância para o lado")?)?,
                y: number(word("a distância para baixo")?)?,
                strikes: first == "ataque",
            }),
            "especial" => Some(Cue::Special {
                kind: match word("o inimigo")? {
                    "slime" => EnemyKind::Slime,
                    "lobo" => EnemyKind::Wolf,
                    "esqueleto" => EnemyKind::Skeleton,
                    "duelista" => EnemyKind::Duelist,
                    "bragar" => EnemyKind::Bragar,
                    "sanguessuga" => EnemyKind::Leech,
                    "acolito" => EnemyKind::Acolyte,
                    "guarda" => EnemyKind::Guard,
                    "escamado" => EnemyKind::Scaled,
                    "vibora" => EnemyKind::Viper,
                    "sapo" => EnemyKind::Toad,
                    "vigia" => EnemyKind::Warden,
                    "fole" => EnemyKind::Bellows,
                    "ama" => EnemyKind::Matron,
                    "sumo" => EnemyKind::HighAcolyte,
                    "boticaria" => EnemyKind::Apothecary,
                    "capita" => EnemyKind::Captain,
                    "jardineira" => EnemyKind::Gardener,
                    "javali" => EnemyKind::Boar,
                    "arqueiro" => EnemyKind::BoneArcher,
                    "lanterna" => EnemyKind::Lantern,
                    "galhada" => EnemyKind::Stag,
                    other => return Err(fail(&format!("não conheço o inimigo \"{other}\""))),
                },
                x: number(word("a distância para o lado")?)?,
                y: number(word("a distância para baixo")?)?,
            }),
            "quebrado" => Some(Cue::Broken {
                x: number(word("a distância para o lado")?)?,
                y: number(word("a distância para baixo")?)?,
            }),
            "golpe" => Some(Cue::Order(match word("o golpe")? {
                "lancas" => BossMove::Lances,
                "espinhos" => BossMove::Thorns,
                "mergulho" => BossMove::Dive,
                "bebe" => BossMove::Drink,
                "lamina" => BossMove::Blade,
                "chuva" => BossMove::Rain,
                "bote" => BossMove::Bite,
                "cuspe" => BossMove::Spit,
                "rabada" => BossMove::Tail,
                "cerco" => BossMove::Coil,
                "buraco" => BossMove::Burrow,
                "pele" => BossMove::Shed,
                "brasas" => BossMove::Embers,
                "lua" => BossMove::Moon,
                "sopro" => BossMove::Breath,
                "descansa" => BossMove::Rest,
                other => return Err(fail(&format!("não conheço o golpe \"{other}\""))),
            })),
            "pocas" => Some(Cue::Pools(number(word("quantas poças")?)?)),
            "ferido" => Some(Cue::Wound(number(word("a porcentagem")?)?)),
            "portal" => Some(Cue::Portal),
            "guardas" => Some(Cue::Vassals),
            "covil" => Some(Cue::Den(number(word("o número do covil")?)? as u8)),
            "horda" => match number(word("o número da horda")?)? {
                n @ 0..=3 => Some(Cue::Horde(n as u8)),
                _ => return Err(fail("as hordas vão de 0 a 3")),
            },
            "morre" => Some(Cue::Fall),
            "mana" => Some(Cue::Mana(
                number(word("a porcentagem")?)?.clamp(0, 100) as u32
            )),
            "frasco" => Some(Cue::Flask(match word("qual frasco")? {
                "vida" => FlaskKind::Life,
                "mana" => FlaskKind::Mana,
                other => return Err(fail(&format!("não conheço o frasco \"{other}\""))),
            })),
            "escudo" => Some(Cue::Ward(
                number(word("a porcentagem")?)?.clamp(0, 100) as u32
            )),
            "eterea" => match number(word("o grau")?)? {
                n @ 1..=7 => Some(Cue::Ethereal(n as usize - 1)),
                _ => return Err(fail("os graus vão de 1 a 7")),
            },
            "nivel" => Some(Cue::Level(number(word("o nível")?)?.clamp(1, 40) as u32)),
            "skill" => {
                let slot = match number(word("o espaço")?)? {
                    n @ 1..=3 => n as usize - 1,
                    _ => return Err(fail("os espaços vão de 1 a 3")),
                };
                let skill = match word("a skill")? {
                    "vazio" => None,
                    "passo" => Some(SkillId::PassoCortante),
                    "tremor" => Some(SkillId::Tremor),
                    "pontos" => Some(SkillId::MilPontos),
                    "crescente" => Some(SkillId::Crescente),
                    "roseira" => Some(SkillId::Roseira),
                    "investida" => Some(SkillId::Investida),
                    "mare" => Some(SkillId::MareRubra),
                    "serpente" => Some(SkillId::SerpenteViva),
                    "roda" => Some(SkillId::Roda),
                    "risco" => Some(SkillId::Risco),
                    "badalada" => Some(SkillId::Badalada),
                    "desafio" => Some(SkillId::Desafio),
                    "machadada" => Some(SkillId::Machadada),
                    "lamina" => Some(SkillId::LaminaRubra),
                    "kunai" => Some(SkillId::Kunai),
                    "sombrio" => Some(SkillId::PassoSombrio),
                    "flechas" => Some(SkillId::ChuvaDeFlechas),
                    "recuado" => Some(SkillId::TiroRecuado),
                    "bola" => Some(SkillId::BolaDeFogo),
                    "gelo" => Some(SkillId::PrisaoDeGelo),
                    "palma" => Some(SkillId::PalmaDeVento),
                    "punhos" => Some(SkillId::CemPunhos),
                    other => return Err(fail(&format!("não conheço a skill \"{other}\""))),
                };
                Some(Cue::Skill(slot, skill))
            }
            "mod" => {
                let slot = match number(word("o espaço")?)? {
                    n @ 1..=3 => n as usize - 1,
                    _ => return Err(fail("os espaços vão de 1 a 3")),
                };
                let id = match word("o modificador")? {
                    "leque" => ModId::Leque,
                    "retorno" => ModId::Retorno,
                    "pavio" => ModId::Pavio,
                    "brasa" => ModId::Brasa,
                    "peconha" => ModId::Peconha,
                    "sangria" => ModId::Sangria,
                    other => return Err(fail(&format!("não conheço o modificador \"{other}\""))),
                };
                Some(Cue::Fit(slot, id))
            }
            "vencida" => Some(Cue::Beaten),
            "serpente" => Some(Cue::Slain),
            "veneno" => Some(Cue::Sick(number(word("a porcentagem")?)?)),
            "amuletos" => Some(Cue::Charms),
            "cai" => Some(Cue::Loot),
            "equipa" => Some(Cue::Outfit),
            "skills" => Some(Cue::Skills),
            "deve" => Some(Cue::Owed),
            "esquece" => Some(Cue::Forget),
            "mochila" => Some(Cue::Bag),
            "vitoria" => Some(Cue::Finish),
            "bau" => Some(Cue::Chest),
            "lugar" => Some(Cue::Place(
                number(word("a coluna")?)?,
                number(word("a linha")?)?,
            )),
            "semente" => Some(Cue::Seed(
                number(word("a semente")?)?.max(1) as u64
            )),
            "perto" => Some(Cue::Near(match word("o que procurar")? {
                "covil" => Landmark::Den,
                "campeao" => Landmark::Champion,
                "duelista" => Landmark::Duelist,
                "bau" => Landmark::Chest,
                "santuario" => Landmark::Shrine,
                "pedra" => Landmark::Stone,
                "fogueira" => Landmark::Fire,
                "bando" => Landmark::Horde,
                "porta" => Landmark::Door(place(word("o lugar da porta")?).map_err(|e| fail(&e))?),
                other => return Err(fail(&format!("não sei procurar \"{other}\""))),
            })),
            "vai" => {
                let to = place(word("o lugar")?).map_err(|e| fail(&e))?;
                if let Some(seed) = words.next() {
                    cues.push(Cue::Seed(number(seed)?.max(1) as u64));
                }
                Some(Cue::Travel(to))
            }
            "medir" => Some(Cue::Measure(number(word("a duração")?)?.unsigned_abs())),
            "menu" => Some(Cue::Menu(match word("o comando")? {
                "cima" => MenuAction::Up,
                "baixo" => MenuAction::Down,
                "esquerda" => MenuAction::Left,
                "direita" => MenuAction::Right,
                "confirma" => MenuAction::Confirm,
                "volta" => MenuAction::Back,
                "inventario" => MenuAction::Inventory,
                "pausa" => MenuAction::Pause,
                "mapa" => MenuAction::Map,
                "apaga" => MenuAction::Erase,
                "compra" => MenuAction::Buy,
                "armas" => MenuAction::Gear,
                "filtro"=>MenuAction::Filter,
                "anterior"=>MenuAction::Previous,
                "proxima"=>MenuAction::Next,
                "mais" => MenuAction::More,
                other => return Err(fail(&format!("não conheço \"{other}\""))),
            })),
            _ => None,
        };
        if let Some(cue) = special {
            cues.push(cue);
            continue;
        }
        let steps = first
            .parse()
            .map_err(|_| fail(&format!("\"{first}\" não é um número")))?;
        let mut input = Input::default();
        for word in words {
            match word {
                "direita" => input.mv.x = 1.0,
                "esquerda" => input.mv.x = -1.0,
                "baixo" => input.mv.y = 1.0,
                "cima" => input.mv.y = -1.0,
                "leve" => input.light = true,
                "pesado" => input.heavy = true,
                "esquiva" => input.dodge = true,
                "defesa" => input.guard = true,
                "tecnica" => input.skills[0] = true,
                "tecnica2" => input.skills[1] = true,
                "tecnica3" => input.skills[2] = true,
                "troca" => input.swap = true,
                "usa" => input.interact = true,
                "segura" => {
                    input.interact = true;
                    input.interact_held = true;
                }
                _ => return Err(fail(&format!("não conheço \"{word}\""))),
            }
        }
        cues.push(Cue::Steps(steps, input));
    }
    Ok(cues)
}

#[cfg(test)]
mod tests {
    use laminas_core::math::vec2;

    use super::*;

    #[test]
    fn a_script_becomes_steps_and_photos() {
        let script = "# comentário\n2 direita baixo\n1 leve\nfoto golpe\n3\n";
        let actions = parse(script).unwrap();
        assert_eq!(actions.len(), 4);
        let Cue::Steps(2, walk) = &actions[0] else {
            panic!("{:?}", actions[0])
        };
        assert_eq!(walk.mv, vec2(1.0, 1.0));
        assert!(matches!(&actions[1], Cue::Steps(1, i) if i.light));
        assert_eq!(actions[2], Cue::Photo("golpe".into()));
        assert_eq!(actions[3], Cue::Steps(3, Default::default()));
    }

    #[test]
    fn a_script_can_use_menus_and_move_around() {
        let cues = parse("menu confirma\nlugar 12 40\ntudo\nmedir 5").unwrap();
        let expected = [
            Cue::Menu(MenuAction::Confirm),
            Cue::Place(12, 40),
            Cue::Everything,
            Cue::Measure(5),
        ];
        assert_eq!(cues, expected);
        let foe = Cue::Foe {
            x: -20,
            y: 4,
            strikes: true,
        };
        let cues = parse("espada 6\nataque -20 4").unwrap();
        assert_eq!(cues, [Cue::Sword(5), foe]);
        assert!(parse("espada 23").is_err());
        assert!(parse("especial gato 1 1").is_err());
        assert_eq!(
            parse("quebrado 20 0").unwrap(),
            [Cue::Broken { x: 20, y: 0 }]
        );
        assert!(parse("lugar 12").unwrap_err().contains("falta a linha"));
    }

    #[test]
    fn a_script_can_drop_a_piece_of_a_chosen_grade() {
        assert_eq!(
            parse("peca 1\npeca 7").unwrap(),
            [Cue::Piece(0), Cue::Piece(6)]
        );
        assert!(parse("peca 0").is_err());
        assert!(parse("peca 8").is_err());
        assert!(parse("peca").unwrap_err().contains("falta o grau"));
    }

    #[test]
    fn a_script_can_set_the_mana() {
        assert_eq!(
            parse("mana 40\nmana 250").unwrap(),
            [Cue::Mana(40), Cue::Mana(100)]
        );
        assert!(parse("mana").unwrap_err().contains("falta a porcentagem"));
        assert!(parse("cargas 3").is_err());
    }

    #[test]
    fn a_script_can_drink_from_a_flask() {
        assert_eq!(
            parse("frasco vida\nfrasco mana").unwrap(),
            [Cue::Flask(FlaskKind::Life), Cue::Flask(FlaskKind::Mana)]
        );
        assert!(parse("frasco").unwrap_err().contains("falta qual frasco"));
        assert!(parse("frasco suco").unwrap_err().contains("suco"));
    }

    #[test]
    fn a_script_can_set_the_shield() {
        assert_eq!(
            parse("escudo 40\nescudo 250").unwrap(),
            [Cue::Ward(40), Cue::Ward(100)]
        );
        assert!(parse("escudo").unwrap_err().contains("falta a porcentagem"));
    }

    #[test]
    fn a_script_can_drop_an_ethereal_piece() {
        assert_eq!(
            parse("eterea 1\neterea 7").unwrap(),
            [Cue::Ethereal(0), Cue::Ethereal(6)]
        );
        assert!(parse("eterea 0").is_err());
        assert!(parse("eterea 8").is_err());
        assert!(parse("eterea").unwrap_err().contains("falta o grau"));
    }

    #[test]
    fn a_script_can_open_the_status_tab_and_turn_a_page() {
        let cues = parse("status\nmenu mais").unwrap();
        assert_eq!(cues, [Cue::Status, Cue::Menu(MenuAction::More)]);
    }

    #[test]
    fn a_script_can_drop_a_piece_of_a_chosen_slot() {
        let cues = parse("peca 1 arma\npeca 7 luva\npeca 3 amuleto\npeca 2").unwrap();
        let glove = Spot::Slot(Slot::Glove);
        let amulet = Spot::Slot(Slot::Amulet);
        let expected = [
            Cue::PieceAt(0, Spot::Weapon),
            Cue::PieceAt(6, glove),
            Cue::PieceAt(2, amulet),
            Cue::Piece(1),
        ];
        assert_eq!(cues, expected);
        assert!(parse("peca 4 chapeu").unwrap_err().contains("espaço"));
        assert!(parse("peca 8 luva").is_err());
    }

    #[test]
    fn a_script_can_show_the_worst_sheet() {
        let cues = parse("pior\npior guardada\npior bau").unwrap();
        let expected = [Where::Floor, Where::Kept, Where::Chest].map(Cue::Worst);
        assert_eq!(cues, expected);
        assert!(parse("pior longe").is_err());
    }

    #[test]
    fn a_script_can_give_orbs_and_open_the_craft_screen() {
        let cues = parse("orbe acaso 3\norbe maldito 1 chao\norbe veneno 2\ncriar\ncriar 7 luva\npior criar\nmenu compra")
            .unwrap();
        let expected = [
            Cue::Orb(OrbKind::Chance, 3, false),
            Cue::Orb(OrbKind::Curse, 1, true),
            Cue::Orb(OrbKind::Essence(Family::Venom), 2, false),
            Cue::Craft(None),
            Cue::Craft(Some((6, Spot::Slot(Slot::Glove)))),
            Cue::Worst(Where::Craft),
            Cue::Menu(MenuAction::Buy),
        ];
        assert_eq!(cues, expected);
        assert!(parse("orbe ouro 1").unwrap_err().contains("orbe"));
        assert!(parse("orbe acaso").unwrap_err().contains("falta a quantidade"));
        assert!(parse("orbe acaso 1 longe").is_err());
        assert!(parse("criar 3").unwrap_err().contains("falta o espaço"));
        // Os treze orbes têm nome no roteiro.
        let names = "acaso acrescimo medida vazio eter tempera selo alma maldito andarilho forja sangue veneno";
        let all: Vec<OrbKind> = names.split(' ').map(|n| orb_of(n).unwrap()).collect();
        assert_eq!(all, OrbKind::ALL);
    }

    #[test]
    fn a_script_can_open_a_boss_chest() {
        assert_eq!(parse("bau").unwrap(), [Cue::Chest]);
    }

    #[test]
    fn a_script_can_fill_the_bag_with_varied_pieces() {
        assert_eq!(parse("mochila").unwrap(), [Cue::Bag]);
    }

    #[test]
    fn a_script_can_fill_the_bag_for_the_equipment_menu() {
        assert_eq!(parse("equipa").unwrap(), [Cue::Outfit]);
    }

    #[test]
    fn a_script_can_set_up_skills_and_owed_choices() {
        let cues = parse("skills\ndeve\nesquece").unwrap();
        assert_eq!(cues, [Cue::Skills, Cue::Owed, Cue::Forget]);
    }

    #[test]
    fn a_script_can_hold_the_use_button() {
        let cues = parse("30 segura").unwrap();
        assert!(matches!(&cues[..], [Cue::Steps(30, i)] if i.interact && i.interact_held));
    }

    #[test]
    fn a_script_can_call_a_horde() {
        assert_eq!(
            parse("horda 0\nhorda 3").unwrap(),
            [Cue::Horde(0), Cue::Horde(3)]
        );
        assert!(parse("horda -1").is_err());
        assert!(parse("horda 4").is_err());
        assert!(parse("horda").unwrap_err().contains("falta"));
        let script = std::fs::read_to_string(crate::root().join("roteiros/hordas.txt")).unwrap();
        assert!(parse(&script).unwrap().iter().any(|c| matches!(c, Cue::Horde(_))));
    }

    #[test]
    fn an_unknown_word_is_reported_with_its_line() {
        let err = parse("1 leve\n4 pular\n").unwrap_err();
        assert!(err.contains("linha 2") && err.contains("pular"), "{err}");
    }
}

#[cfg(test)]
mod class_cues {
    use super::*;

    #[test]
    fn a_script_can_start_a_class_and_hand_out_the_traveler_weapons() {
        let cues = parse("classe monge\nviajante\nregra 50\nsolta 2 3").unwrap();
        let expected = [Cue::Class(ClassId::Monk), Cue::Travelers, Cue::Rule(50), Cue::Born(1, 3)];
        assert_eq!(cues, expected);
        assert!(parse("solta 6 0").is_err() && parse("solta 1 4").is_err());
        assert!(parse("classe bardo").unwrap_err().contains("bardo"));
        assert_eq!(
            parse("arvore\nascendencia\npontos 15").unwrap(),
            vec![Cue::Tree, Cue::Ascent, Cue::Points(15)]
        );
    }

    #[test]
    fn every_area_has_a_short_name_and_fixed_seed_in_scripts() {
        let script = "semente 7\nvai beira\nvai mata\nvai campina\nvai bosque\nvai coracao\n\
                      vai fora\nvai cemiterio\nvai estrada\nvai fundicao\nvai floresta 3\nvai ruinas";
        let cues = parse(script).unwrap();
        assert_eq!(
            cues,
            vec![
                Cue::Seed(7),
                Cue::Travel(Place::Edge),
                Cue::Travel(Place::Thicket),
                Cue::Travel(Place::Howling),
                Cue::Travel(Place::Grove),
                Cue::Travel(Place::Heart),
                Cue::Travel(Place::Outskirts),
                Cue::Travel(Place::Graveyard),
                Cue::Travel(Place::Road),
                Cue::Travel(Place::Foundry),
                Cue::Seed(3),
                Cue::Travel(Place::Edge),
                Cue::Travel(Place::Outskirts),
            ]
        );
        // Todos os roteiros da pasta `roteiros/` são válidos e usam blocos caminháveis nas áreas.
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        let lands = crate::load_lands(&root).unwrap();
        let mut count = 0;
        for entry in std::fs::read_dir(root.join("roteiros")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("txt") {
                continue;
            }
            count += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            let cues = parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut seed = 1u64;
            let mut world = laminas_core::world::World::new_game(
                data.clone(),
                lands.clone(),
                ClassId::Ronin,
                seed,
            );
            for cue in &cues {
                match *cue {
                    Cue::Seed(s) => {
                        seed = s;
                        let prev = world.place;
                        world = laminas_core::world::World::new_game(
                            data.clone(),
                            lands.clone(),
                            ClassId::Ronin,
                            seed,
                        );
                        if prev != Place::Village {
                            world.travel(prev, &mut Vec::new());
                        }
                    }
                    Cue::Class(c) => {
                        world = laminas_core::world::World::new_game(
                            data.clone(),
                            lands.clone(),
                            c,
                            seed,
                        );
                    }
                    Cue::Travel(to) => drop(go(&mut world, to)),
                    Cue::Steps(n, input) if world.place == Place::Village => {
                        for _ in 0..n {
                            world.step(&input);
                        }
                    }
                    Cue::Near(what) => {
                        world.player.pos = what.spot(&world.map).unwrap_or_else(|| {
                            panic!("{}: não há {what:?} em {:?}", path.display(), world.place)
                        });
                    }
                    Cue::Place(x, y) if world.place.area_level().is_some() => {
                        assert!(
                            !world.map.solid(x, y),
                            "{}: lugar ({x}, {y}) é sólido em {:?}",
                            path.display(),
                            world.place
                        );
                        world.player.pos =
                            laminas_core::math::vec2(x as f32 + 0.5, y as f32 + 0.5)
                                * laminas_core::map::TILE;
                    }
                    Cue::Place(x, y) => {
                        world.player.pos =
                            laminas_core::math::vec2(x as f32 + 0.5, y as f32 + 0.5)
                                * laminas_core::map::TILE;
                    }
                    _ => {}
                }
            }
        }
        assert!(count >= 30, "roteiros conferidos: {count}");
        let areas_script = std::fs::read_to_string(root.join("roteiros/areas.txt")).unwrap();
        let photos = parse(&areas_script)
            .unwrap()
            .into_iter()
            .filter(|c| matches!(c, Cue::Photo(_)))
            .count();
        assert_eq!(photos, 19);
    }
}
