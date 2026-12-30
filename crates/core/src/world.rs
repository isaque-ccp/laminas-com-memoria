use serde::{Deserialize, Serialize};

use crate::ailment::Theme;
use crate::blades::{Blade, Tally};
use crate::blood::{Blaze, Blood, Burst, roomy};
use crate::boss::BossMove;
use crate::boss::{Boss, Stage};
use crate::branch::Branch;
use crate::data::{ClassId, EnemyKind, GameData, SwordId, SwordKind};
use crate::dens::Den;
use crate::enemy::{DRINK_HEAL, Enemy, EnemyState, EntityId, StagMove, Touch};
use crate::field::{Rampart, Thread, Wave};
use crate::finish::BLEED_POWER;
use crate::flask::{FlaskKind, quarters_for};
use crate::gear::{AffixKind, Effect};
use crate::ground::Picking;
use crate::input::Input;
use crate::lands::{Lands, Place, Realm, arrival, castle_fire};
use crate::loot::{Drop, Rarity};
use crate::map::{Map, Marker, TILE, Tile, tile_of};
use crate::math::{Rng, Vec2, ticks, vec2};
use crate::modifier::{Fuse, FuseMark, ModId};
use crate::player::{Action, AttackState, Move, PLAYER_HALF, Phase, Player};
use crate::progress::lesson;
use crate::seen::Seen;
use crate::strike::{blow_of, brand, land, pierce, receive, strike, wound};
use crate::skill::{LAMINA_RUBRA_COST, SkillId};
use crate::trial::Trial;
use crate::trick::{BONE_RANGE, Shot};
use crate::venom::{SPLASH, SPORES, VIPER_BITE, Venom};

const MAX_ATTACKERS: usize = 2;
/// Nível que a pedra das ruínas exige.
pub const STONE_LEVEL: u32 = 5;
/// Distância para falar, abrir e descansar.
pub(crate) const INTERACT_REACH: f32 = 24.0;
const RESPAWN_S: f32 = 2.0;
/// Passos entre uma olhada em volta e outra, para o mapa.
const LOOK_EVERY: u64 = 6;

/// Danos que não vêm direto da lâmina.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echo {
    /// As rosas da Espinho da Rainha.
    Blood,
    /// O fio dos Mil Pontos.
    Thread,
    /// As armas e o conjunto do Veneno.
    Venom,
    /// O fogo das armas da Forja.
    Ember,
    /// Os efeitos das míticas e celestiais.
    Relic,
}

/// O que aconteceu em um passo, para a tela e o som reagirem.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Um fogo no chão feriu o jogador.
    Scorched { amount: i32 },
    /// Uma investida acabou em uma árvore ou em um muro.
    Crashed { pos: Vec2 },
    OrbGained { orb: crate::orb::OrbKind, pos: Vec2 },
    Dodged,
    /// Escapou de um golpe no último instante.
    PerfectDodge {
        pos: Vec2,
    },
    /// Um golpe final acertou.
    Finished {
        pos: Vec2,
        sword: SwordId,
    },
    /// Um inimigo soltou o ataque especial.
    Trick {
        pos: Vec2,
        kind: EnemyKind,
    },
    ShadowVanished { pos: Vec2 },
    ShadowAppeared { pos: Vec2 },
    RainMarked { pos: Vec2, radius: f32 },
    RainPulse { pos: Vec2, radius: f32 },
    /// Um inimigo das áreas soltou o golpe comum dele: a investida, a flecha, o fogo ou o coice.
    Beast {
        pos: Vec2,
        kind: EnemyKind,
        kick: bool,
    },
    /// Um salto caiu no chão.
    Landed {
        pos: Vec2,
        radius: f32,
    },
    /// O Desafio puxou um inimigo de `from` para `to`.
    Pulled {
        from: Vec2,
        to: Vec2,
    },
    /// O crescente do duelista voltou para ele, ou se desfez em uma parede.
    Returned {
        pos: Vec2,
    },
    ShotBroken {
        pos: Vec2,
    },
    /// Um golpe do jogador começou a cortar.
    Swung(Move),
    Hit {
        id: EntityId,
        pos: Vec2,
        amount: i32,
        heavy: bool,
        crit: bool,
    },
    Echo {
        id: EntityId,
        pos: Vec2,
        amount: i32,
        echo: Echo,
    },
    /// O efeito de uma peça agiu aqui.
    Relic {
        effect: Effect,
        pos: Vec2,
    },
    /// O medidor da espada na mão acabou de encher.
    SoulReady(SwordId),
    /// A carga da Quebra-Muro chegou a este nível.
    Charged(u8),
    /// Um golpe que não interrompeu a Quebra-Muro.
    Endured {
        amount: i32,
    },
    /// Os pontos da Agulha estouraram.
    Burst {
        pos: Vec2,
        stitches: u8,
    },
    Rooted {
        pos: Vec2,
    },
    RampartRaised {
        pos: Vec2,
    },
    RampartBroken {
        pos: Vec2,
    },
    /// A Investida esmagou alguém contra a parede.
    Smashed {
        pos: Vec2,
    },
    PostureBroken {
        pos: Vec2,
    },
    EnemyDefeated {
        pos: Vec2,
        kind: EnemyKind,
    },
    /// O bloqueio do montante segurou um golpe.
    Blocked,
    Parried,
    Transition {
        kind: SwordKind,
    },
    Skill(SkillId),
    FuseArmed(FuseMark),
    FuseFired(FuseMark),
    FuseVanished(FuseMark),
    LevelUp(u32),
    SwordLevel {
        id: SwordId,
        level: u32,
    },
    PlayerHurt {
        amount: i32,
    },
    NotToday { pos: Vec2 },
    Died,
    /// Acordou na última fogueira.
    Respawned,
    Rested,
    /// Uma fogueira nova se acendeu.
    FireLit(u8),
    /// O jogador viajou para esta fogueira.
    Rode(u8),
    SwordFound(SwordId),
    /// Baú fechado, porque o ferreiro ainda não deu a primeira espada.
    ChestClosed,
    StoneRefused,
    /// O portal do Jardim ainda espera a queda de Bragar.
    PortalSealed(Place),
    WayOpened(Place),
    /// O baú de um covil ainda está trancado, destrancou ou foi esvaziado.
    DenClosed,
    DenOpened,
    DenLooted,
    /// Leu a placa deste número.
    Read(u8),
    /// Rezou em um santuário. `true` na primeira vez, quando ganha um ponto.
    Prayed(bool),
    /// 0 é o ferreiro; 1 e 2, os moradores.
    Talk(u8),
    /// Um inimigo defendeu um golpe leve.
    EnemyBlocked {
        pos: Vec2,
    },
    /// Uma lança de sangue saiu voando.
    Lance {
        pos: Vec2,
    },
    /// Um golpe desfez uma poça.
    PoolBroken {
        pos: Vec2,
    },
    /// Os espinhos subiram do chão.
    ThornsRose {
        pos: Vec2,
    },
    /// Akane saiu de uma poça cortando em volta.
    Emerged {
        pos: Vec2,
        radius: f32,
    },
    /// Um inimigo recuperou vida com sangue.
    Drank {
        pos: Vec2,
        amount: i32,
    },
    /// O jogador recuperou vida com um golpe.
    Healed {
        amount: i32,
    },
    ArenaLocked,
    BossPhase(u8),
    Quake {
        pos: Vec2,
    },
    /// Bragar caiu, e com ele a história principal.
    BossDefeated,
    AkaneDefeated,
    MurasakiDefeated,
    /// A Víbora saiu da água rasa para dar o bote.
    Surfaced {
        pos: Vec2,
    },
    /// O Sapo de Esporos começou a inchar.
    Swelled {
        pos: Vec2,
    },
    /// O Sapo de Esporos estourou.
    Spores {
        pos: Vec2,
    },
    /// Murasaki fechou o cerco em volta do jogador, ou ele abriu uma saída.
    Ringed {
        pos: Vec2,
    },
    RingBroken {
        pos: Vec2,
    },
    /// O cerco apertou.
    Crushed {
        pos: Vec2,
    },
    /// Murasaki cuspiu, entrou no chão, está para sair dele ou trocou de pele.
    Spat {
        pos: Vec2,
    },
    Burrowed {
        pos: Vec2,
    },
    Cracked {
        pos: Vec2,
    },
    Shed {
        pos: Vec2,
    },
    /// O medidor de veneno encheu.
    Poisoned,
    /// Uma flor de lótus limpou o veneno.
    LotusCut {
        pos: Vec2,
    },
    /// O pesado da Presa fez todas as doses agirem de uma vez.
    VenomBurst {
        pos: Vec2,
        doses: u8,
    },
    /// Murasaki começou a soprar.
    Breathed {
        pos: Vec2,
    },
    /// Um chefe voltou para mais uma luta.
    Rematch,
    /// A peça apareceu no mundo.
    Dropped { item:crate::workshop::Item, rarity:Rarity, pos:Vec2, kept:bool },
    /// Reciclou uma peça do chão.
    Scrapped {
        fragments: u32,
        pos: Vec2,
    },
    Promoted(crate::loot::Rarity),
    Treasure(crate::loot::Treasure),
    /// Primeira cópia de uma arma ou de um tipo de amuleto marca `new`.
    Taken {
        gear: crate::gear::GearId,
        item: crate::workshop::Item,
        rarity: Rarity,
        new: bool,
    },
    /// Passou por uma porta e está em outro lugar.
    Entered(Place),
    /// Chegou à porta de um chefe: é ali que acorda se cair.
    Checkpoint,
    /// Acordou na porta deste chefe, e pode tentar de novo ou sair do castelo.
    AtTheDoor(EnemyKind),
    /// Tocou uma grade fechada.
    SealTouched(u8),
    /// Um guarda de castelo caiu, e a grade dele se abriu.
    SealBroken {
        kind: EnemyKind,
    },
    /// Uma onda de uma provação está para chegar.
    TrialWave(usize),
    /// Saiu de perto no meio da provação.
    TrialLost,
    /// A corda do arco está no ponto de soltar.
    Glint,
    /// O orbe grande explodiu, ou a onda do cajado se abriu.
    Blast {
        pos: Vec2,
        radius: f32,
    },
    /// Uma pancada com o arco.
    Shoved {
        pos: Vec2,
    },
    /// Uma das adagas saiu da mão, e voltou.
    Thrown {
        pos: Vec2,
    },
    Caught {
        pos: Vec2,
    },
    /// Brasas de um aparo, com o conjunto da Forja completo.
    Sparks {
        pos: Vec2,
    },
    /// O jogador terminou um gole de frasco.
    FlaskDrank(FlaskKind),
    DrinkBroken(FlaskKind),
    FlaskFilled(FlaskKind),
    FlaskRefused(FlaskKind),
    /// Um golpe acabou com o escudo de energia.
    WardBroken,
    /// Ele começou a voltar.
    WardRising,
    WardFull,
}

/// Separa a semente dos sorteios das peças da semente dos outros.
const PIECE_DICE: u64 = 0x5EED_0F6E_A125;
/// Força de cada dose da Presa em um pulso, e quando o pesado a gasta.
pub(crate) const DOSE_POWER: f32 = 0.10;
const DOSE_BURST: f32 = 0.55;
/// O fogo da Forja tira a cada pulso este tanto do que a arma bate em um segundo.
pub(crate) const BURN_POWER: f32 = 0.06;
/// O golpe leve da Presa, em segundos. As outras armas do Veneno batem mais devagar e mais forte, e
/// sem descontar isso cada dose delas valeria demais.
pub(crate) const DOSE_PACE: f32 = 0.24;
/// A que distância do centro um chefe reaparece para uma nova luta.
const REMATCH_GAP: f32 = 56.0;
/// Até onde a Ama bebe, quanto cada poça cura e quantas crias ela mantém.
pub const MATRON_CUP: f32 = 70.0;
const MATRON_HEAL: f32 = 0.03;
const MOST_YOUNG: usize = 3;
/// As brasas do conjunto da Forja.
pub const SPARKS_REACH: f32 = 46.0;
const SPARKS_POWER: f32 = 0.6;

/// O que só acontece uma vez por partida.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flags {
    #[serde(default)]
    pub embers: [bool; 3],
    /// Se Galhada já caiu, e com ele a passagem para as Ruínas de Fora se abriu.
    #[serde(default)]
    pub midway: bool,
    #[serde(default)]
    pub lairs: [bool; Place::AREAS.len()],
    pub chests: [bool; 2],
    pub stone: bool,
    pub duelist: bool,
    pub bragar: bool,
    pub akane: bool,
    pub murasaki: bool,
    /// Os santuários onde já rezou.
    pub shrines: [bool; Marker::SHRINES],
    /// Os guardas de castelo que já caíram.
    pub vassals: [bool; EnemyKind::VASSALS.len()],
    /// Os moradores com quem já falou. Cada um conta de duas missões.
    pub told: [bool; 2],
}

impl Flags {
    /// Se este chefe já caiu.
    pub fn beaten(&self, boss: EnemyKind) -> bool {
        match boss {
            EnemyKind::Stag => self.midway,
            EnemyKind::Bragar => self.bragar,
            EnemyKind::Akane => self.akane,
            EnemyKind::Murasaki => self.murasaki,
            _ => false,
        }
    }
}

/// Todo o estado de uma partida.
#[derive(Clone, Debug)]
pub struct World {
    pub data: GameData,
    /// Onde o jogador está. `map`, `seen` e `drops` são sempre deste lugar.
    pub place: Place,
    pub map: Map,
    /// Os outros lugares. O espaço do lugar atual fica vago.
    pub(crate) lands: Lands,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    /// Crescentes e estilhaços em pleno voo.
    pub waves: Vec<Wave>,
    pub(crate) rains: Vec<crate::rain::Rain>,
    pub(crate) fuse: Option<Box<Fuse>>,
    /// O sangue no chão do Jardim.
    pub blood: Blood,
    /// O verde no chão do reino da serpente.
    pub venom: Venom,
    /// Os crescentes do duelista e as lanças de sangue.
    pub shots: Vec<Shot>,
    /// O que os inimigos deixaram no chão.
    pub drops: Vec<Drop>,
    pub(crate) next_drop: u32,
    /// A peça em que o botão E está apertado.
    pub picking: Option<Picking>,
    /// Passos de tempo lento que faltam.
    pub slow: u32,
    /// O muro do Tremor e o fio dos Mil Pontos. Só existe um de cada.
    pub rampart: Option<Rampart>,
    pub thread: Option<Thread>,
    /// O que o Eco ainda vai repetir neste passo: quem levou e quanto.
    pub(crate) echoes: Vec<(EntityId, i32)>,
    pub flags: Flags,
    /// O que já apareceu no mapa.
    pub seen: Seen,
    pub last_campfire: u8,
    /// As fogueiras em que o jogador já esteve, em ordem.
    pub(crate) fires: Vec<u8>,
    /// O castelo em que o checkpoint está na porta do chefe.
    pub doorstep: Option<Place>,
    /// Passos jogados e mortes, para a tela final.
    pub steps: u64,
    pub deaths: u32,
    /// As vitórias contra cada chefe, na ordem dos reinos.
    pub tallies: [Tally; Realm::ALL.len()],
    pub arena_locked: bool,
    /// Existe durante a luta contra um chefe.
    pub boss: Option<Boss>,
    /// A provação em andamento.
    pub trial: Option<Trial>,
    /// Os covis deste mundo.
    pub(crate) den_levels: [u32; Marker::DENS],
    pub(crate) dens: [Den; Marker::DENS],
    rng: Rng,
    /// Sorteios do que cai, separados dos golpes dos chefes.
    pub(crate) luck: Rng,
    pub(crate) orb_luck: Rng,
    pub(crate) horde_luck: Rng,
    pub(crate) charts: Rng,
    pub(crate) horde_wait: [Option<u32>; Marker::HORDES],
    small_kills: u8,
    /// Peças do último baú concluído, para não repetir a escolha.
    pub(crate) closed_rewards: Vec<crate::workshop::Piece>,
    /// Passos desde que o jogador caiu.
    fallen: u32,
    /// Onde o jogador saiu de uma porta. Ela só o leva de volta depois que ele solta a direção,
    /// senão quem chega ainda correndo passaria por ela de novo.
    passing: Option<Vec2>,
    /// Passos sem ninguém atrás do jogador.
    pub(crate) quiet: u32,
    next_id: EntityId,
}

impl World {
    /// Sala de treino de 20×11 blocos, do tamanho da tela.
    pub fn arena(data: GameData, class: ClassId, sword: SwordId, seed: u64) -> Self {
        let map = Map::room(20, 11);
        let player = Player::new(map.center(), class, data.class(class).base_hp, Some(sword));
        World::with(data, map.into(), player, seed)
    }

    /// Uma partida nova, ainda sem espada.
    pub fn new_game(data: GameData, lands: impl Into<Lands>, class: ClassId, seed: u64) -> Self {
        let player = Player::new(Vec2::ZERO, class, data.class(class).base_hp, None);
        let mut world = World::with(data, lands.into(), player, seed);
        let start = world.map.origin();
        world.player.pos = start;
        world.populate();
        world.seen.look(start);
        world
    }

    fn with(data: GameData, lands: Lands, mut player: Player, seed: u64) -> Self {
        player.dice = Rng::new(seed ^ PIECE_DICE);
        player.base_mana = data.class(player.class).mana;
        player.max_mana = player.base_mana;
        player.fill_mana();
        let empty = Map::room(1, 1);
        let mut world = World {
            seen: Seen::new(&empty),
            data,
            place: Place::Village,
            map: empty,
            lands,
            player,
            enemies: Vec::new(),
            waves: Vec::new(),
            rains: Vec::new(),
            fuse: None,
            blood: Blood::default(),
            venom: Venom::default(),
            shots: Vec::new(),
            drops: Vec::new(),
            next_drop: 0,
            picking: None,
            slow: 0,
            rampart: None,
            thread: None,
            echoes: Vec::new(),
            flags: Flags::default(),
            last_campfire: 0,
            fires: vec![0],
            doorstep: None,
            steps: 0,
            deaths: 0,
            tallies: Default::default(),
            arena_locked: false,
            boss: None,
            trial: None,
            den_levels: [1; Marker::DENS],
            dens: Default::default(),
            rng: Rng::new(seed),
            luck: Rng::new(!seed),
            orb_luck: Rng::new(!seed).aside(),
            horde_luck: Rng::new(seed).aside(),
            charts: Rng::new(seed ^ 0xA4EA_5EED),
            horde_wait: [None; Marker::HORDES],
            small_kills: 0,
            closed_rewards: Vec::new(),
            fallen: 0,
            passing: None,
            quiet: 0,
            next_id: 0,
        };
        world.trade(Place::Village);
        world
    }

    /// Troca o lugar atual com o que está guardado neste espaço.
    fn trade(&mut self, place: Place) {
        if let Some(land) = self.lands.get_mut(place) {
            std::mem::swap(&mut self.map, &mut land.map);
            std::mem::swap(&mut self.seen, &mut land.seen);
            std::mem::swap(&mut self.drops, &mut self.lands.drops[place as usize]);
        }
    }

    /// Muda de lugar, sem mexer no jogador. Devolve se o lugar existe.
    fn move_to(&mut self, place: Place) -> bool {
        self.lands.prepare(place, &mut self.charts);
        if place != self.place && self.lands.get(place).is_some() {
            self.gather_orbs();
            self.trade(self.place);
            self.trade(place);
            self.place = place;
            if place == Place::Village {
                self.lands.redraw();
            }
        }
        self.place == place
    }

    /// O que já foi visto de um lugar.
    pub(crate) fn seen_of(&self, place: Place) -> Option<&Seen> {
        if place == self.place {
            return Some(&self.seen);
        }
        self.lands.get(place).map(|land| &land.seen)
    }

    /// Se o jogador já pisou neste lugar.
    pub fn visited(&self, place: Place) -> bool {
        if let Some([entry, _]) = place.fires() {
            return self.fire_lit(entry);
        }
        self.seen_of(place).is_some_and(|seen| seen.share() > 0.0)
    }

    pub(crate) fn seen_of_mut(&mut self, place: Place) -> Option<&mut Seen> {
        if place == self.place {
            return Some(&mut self.seen);
        }
        let land = self.lands.get_mut(place);
        land.map(|land| &mut land.seen)
    }

    /// Abre no mapa os caminhos que os chefes vencidos já não fecham.
    pub(crate) fn open_ways(&mut self) {
        for (open, world) in self.map.unveiled.iter_mut().zip(Place::WORLDS) {
            *open = world.warden().is_none_or(|boss| self.flags.beaten(boss));
        }
        // Em um jogo salvo de antes dos castelos, o chefe já caiu e as grades dele também.
        for (n, open) in self.map.broken.iter_mut().enumerate() {
            *open = match n {
                0 | 1 => self.flags.bragar || self.flags.vassals[n],
                2 | 3 => self.flags.akane || self.flags.vassals[n],
                _ => self.flags.vassals[n],
            };
        }
    }

    /// Em que lugar fica esta fogueira.
    pub(crate) fn fire_place(&self, n: u8) -> Option<Place> {
        if self.map.first(Marker::Campfire(n)).is_some() {
            return Some(self.place);
        }
        self.lands.of_fire(n)
    }

    /// Leva o jogador a outro lugar, pela porta que liga os dois.
    pub fn travel(&mut self, to: Place, events: &mut Vec<Event>) {
        let from = self.place;
        if from == to || !self.move_to(to) {
            return;
        }
        self.leave_place(events);
        // Quem sai a pé do castelo deixa o checkpoint para trás.
        self.doorstep = self.doorstep.filter(|place| *place == to);
        self.populate();
        let (at, way) = arrival(&self.map, from).unwrap_or((self.map.origin(), Vec2::ZERO));
        self.player.arrive(at, way);
        self.passing = Some(at);
        let entry = to.fires().filter(|_| {
            to.doors().first() == Some(&from) || (to == Place::Outskirts && from == Place::Heart)
        });
        if let Some([fire, _]) = entry {
            self.last_campfire = fire;
            if self.light(fire) {
                events.push(Event::FireLit(fire));
            }
        } else if to.castle() && let Some(fire) = castle_fire(&self.map) {
            self.last_campfire = fire;
            self.light(fire);
        }
        self.seen.look(at);
        events.push(Event::Entered(to));
    }

    /// O que não acompanha o jogador para outro lugar.
    pub(crate) fn leave_place(&mut self, events: &mut Vec<Event>) {
        self.picking = None;
        self.passing = None;
        self.player.break_drink(events);
        self.clear_fuse(events);
    }

    /// Volta ao lugar da última fogueira, com todos em seus lugares. Devolve onde o jogador acorda.
    pub(crate) fn wake(&mut self) -> Vec2 {
        let door = self
            .doorstep
            .filter(|place| self.lands.get(*place).is_some());
        if let Some(place) = door.or_else(|| self.fire_place(self.last_campfire)) {
            self.move_to(place);
        }
        self.populate();
        self.bed()
    }

    /// Põe todos os inimigos em seus lugares, menos os que só aparecem uma vez e já caíram, e
    /// abre os portais dos chefes que já caíram.
    pub(crate) fn populate(&mut self) {
        self.trial = None;
        self.enemies.clear();
        self.rains.clear();
        self.waves.clear();
        self.shots.clear();
        self.blood.clear();
        self.venom.clear();
        self.slow = 0;
        self.rampart = None;
        self.thread = None;
        self.open_ways();
        self.fill_dens();
        self.horde_wait.fill(None);
        for (marker, at) in self.map.markers().to_vec() {
            match marker {
                Marker::Spawn(EnemyKind::Duelist) if self.flags.duelist => {}
                Marker::Spawn(kind) if self.gone_for_good(kind) => {}
                Marker::Arena if self.flags.bragar => {}
                Marker::Spawn(kind) => {
                    self.spawn(kind, at);
                }
                Marker::Clearing if self.flags.akane => {}
                Marker::Throne if self.flags.murasaki => {}
                _ => {
                    if let Some(boss) = marker.boss() {
                        self.spawn(boss, at);
                    }
                }
            }
        }
        // Por último, para os outros nascerem na mesma ordem de sempre.
        for n in 0..Marker::HORDES as u8 {
            self.call_horde(n, None);
        }
    }

    /// Se este guarda de castelo já caiu e o chefe dele ainda não. Depois do chefe, os guardas voltam
    /// a cada descanso, com as grades abertas, para quem quiser o que eles deixam.
    fn gone_for_good(&self, kind: EnemyKind) -> bool {
        let Some(n) = kind.vassal() else { return false };
        let beaten = [self.flags.bragar, self.flags.akane, self.flags.murasaki];
        self.flags.vassals[n] && !beaten[n / 2]
    }

    /// Onde o jogador acorda: na porta do chefe ou logo abaixo da última fogueira.
    pub(crate) fn bed(&self) -> Vec2 {
        if let Some(door) = self.boss_ahead().and_then(|_| self.map.doorstep()) {
            return door;
        }
        self.map
            .first(Marker::Campfire(self.last_campfire))
            .map_or(self.player.pos, |fire| fire + vec2(0.0, TILE))
    }

    /// Recebe do ferreiro uma das espadas iniciais. Só vale uma vez.
    pub fn choose_starter(&mut self, id: SwordId) -> bool {
        let allowed = self.player.owned.is_empty() && self.player.class.starters().contains(&id);
        if allowed {
            let rarity = Rarity::Common;
            self.receive_blade(Blade { id, rarity });
        }
        allowed
    }

    /// O que dá para usar perto do jogador.
    pub fn nearby(&self) -> Option<Marker> {
        self.nearest_marker().map(|(marker, _)| marker)
    }

    /// O mesmo, com a distância até ele.
    pub(crate) fn nearest_marker(&self) -> Option<(Marker, f32)> {
        let from = self.player.pos;
        self.map
            .markers()
            .iter()
            .filter(|(marker, at)| {
                let usable = match marker {
                    Marker::Smith
                    | Marker::Villager(_)
                    | Marker::Campfire(_)
                    | Marker::Sign(_)
                    | Marker::Shrine(_) => true,
                    Marker::Chest(n) => self.trial.is_none() && !self.flags.chests[usize::from(*n)],
                    Marker::Stone => self.trial.is_none() && !self.flags.stone,
                    Marker::Den(n) => self.den(*n) != Den::Looted,
                    Marker::Exit(_) => self.map.veiled(*at),
                    // Depois da primeira vitória, dá para chamar o chefe de novo.
                    Marker::Arena | Marker::Clearing | Marker::Throne => self.rematch_ready(),
                    Marker::Start
                    | Marker::Lotus
                    | Marker::Spawn(_)
                    | Marker::Champion(_)
                    | Marker::Horde(_) => false,
                };
                usable && (*at - from).length() <= INTERACT_REACH
            })
            .map(|(marker, at)| (*marker, (*at - from).length()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// O chefe daqui já foi vencido e pode ser chamado de novo no meio da arena.
    pub fn rematch_ready(&self) -> bool {
        self.returning().is_some()
    }

    /// O nível em que este chefe luta agora: o dele e, se já foi vencido, o do mais alto já vencido.
    pub fn fight_level(&self, boss: EnemyKind) -> u32 {
        let beaten = [
            (EnemyKind::Bragar, self.flags.bragar),
            (EnemyKind::Akane, self.flags.akane),
            (EnemyKind::Murasaki, self.flags.murasaki),
        ];
        let own = self.data.enemy(boss).level;
        if !beaten.contains(&(boss, true)) {
            return own;
        }
        let won = beaten.into_iter().filter(|(_, down)| *down);
        won.map(|(kind, _)| self.data.enemy(kind).level).fold(own, u32::max)
    }

    fn returning(&self) -> Option<(EnemyKind, Vec2)> {
        let beaten = [
            (Marker::Arena, EnemyKind::Bragar, self.flags.bragar),
            (Marker::Clearing, EnemyKind::Akane, self.flags.akane),
            (Marker::Throne, EnemyKind::Murasaki, self.flags.murasaki),
        ];
        let mut beaten = beaten.into_iter().filter(|(.., down)| *down);
        beaten.find_map(|(marker, boss, _)| {
            let gone = !self.enemies.iter().any(|e| e.kind == boss);
            let center = self.map.first(marker)?;
            (gone && !self.arena_locked).then_some((boss, center))
        })
    }

    pub(crate) fn interact(&mut self, marker: Option<Marker>, events: &mut Vec<Event>) {
        match marker {
            Some(Marker::Smith) => events.push(Event::Talk(0)),
            Some(Marker::Villager(n)) => {
                self.flags.told[usize::from(n)] = true;
                events.push(Event::Talk(n + 1));
            }
            Some(Marker::Campfire(n)) => {
                self.last_campfire = n;
                self.light(n);
                self.doorstep = None;
                self.clear_fuse(events);
                self.player.rest();
                if self.trial.is_some() {
                    events.push(Event::TrialLost);
                }
                self.populate();
                events.push(Event::Rested);
            }
            Some(Marker::Chest(n)) => {
                // A primeira espada é sempre a do ferreiro; os baús guardam as outras duas.
                let Some(&starter) = self.player.owned.first() else {
                    events.push(Event::ChestClosed);
                    return;
                };
                let three = self.player.class.starters().into_iter();
                let mut others = three.filter(|id| *id != starter);
                if let Some(id) = others.nth(usize::from(n)) {
                    self.begin_trial(Marker::Chest(n), id, events);
                }
            }
            Some(Marker::Arena | Marker::Clearing | Marker::Throne) => {
                if let Some((boss, center)) = self.returning() {
                    let level = self.fight_level(boss);
                    self.spawn(boss, center + vec2(0.0, -REMATCH_GAP));
                    let foe = self.enemies.last_mut().expect("chefe recém-chamado");
                    foe.rematch = Some(level);
                    foe.hp = self.data.foe(foe).hp;
                    events.push(Event::Rematch);
                }
            }
            Some(Marker::Exit(to)) => events.push(Event::PortalSealed(to)),
            Some(Marker::Den(n)) => self.open_den(n, events),
            Some(Marker::Sign(n)) => events.push(Event::Read(n)),
            Some(Marker::Shrine(n)) => {
                let prayed = &mut self.flags.shrines[usize::from(n)];
                let first = !std::mem::replace(prayed, true);
                self.player.points += u32::from(first);
                events.push(Event::Prayed(first));
            }
            Some(Marker::Stone) if self.player.level < STONE_LEVEL => {
                events.push(Event::StoneRefused);
            }
            Some(Marker::Stone) => {
                self.begin_trial(Marker::Stone, SwordId::EspinhoDaRainha, events);
            }
            _ => {
                if let Some(n) = self.seal_ahead() {
                    events.push(Event::SealTouched(n));
                }
            }
        }
    }

    /// A grade fechada logo à frente do jogador.
    pub fn seal_ahead(&self) -> Option<u8> {
        let ahead = self.player.pos + self.player.facing.vec() * (TILE * 1.2);
        let (x, y) = tile_of(ahead);
        match self.map.tile(x, y) {
            Tile::Seal(n) if !self.map.seal_open(n) => Some(n),
            _ => None,
        }
    }

    /// Uma espada ganha do jeito difícil, que já vem rara.
    pub(crate) fn find_sword(&mut self, id: SwordId, level: u32, events: &mut Vec<Event>) {
        let gear = self.roll_at(crate::workshop::Item::Weapon(id), Rarity::Rare, None, level);
        self.player.receive_gear(gear, true);
        events.push(Event::SwordFound(id));
    }

    pub fn spawn(&mut self, kind: EnemyKind, pos: Vec2) -> EntityId {
        let id = self.next_id;
        self.next_id += 1;
        let level = self.place.area_level();
        let def = &self.data.ranks(kind, level).common;
        self.enemies.push(Enemy::new(id, def, pos, level));
        id
    }

    /// Avança 1/60 de segundo.
    pub fn step(&mut self, input: &Input) -> Vec<Event> {
        let mut events = Vec::new();
        self.steps += 1;
        for enemy in &mut self.enemies {
            enemy.ice = enemy.ice.saturating_sub(1);
        }
        if self.steps.is_multiple_of(LOOK_EVERY) {
            self.seen.look(self.player.pos);
            if self.player.alive() {
                self.warm_up(&mut events);
                if self.place.castle() {
                    self.reach_doorstep(&mut events);
                }
            }
        }
        if !self.player.alive() {
            self.fallen += 1;
            if self.fallen > ticks(RESPAWN_S) {
                self.respawn(&mut events);
                return events;
            }
        }
        self.rest_mana();
        let sword = self.player.sword();
        let filled = sword.map_or(0.0, |id| self.player.soul.filled(id));
        let around = self.around();
        let before = self.player.pos;
        self.passing = self
            .passing
            .filter(|at| input.mv != Vec2::ZERO && (before - *at).length() < TILE * 2.0);
        self.deeds_b_sense();
        self.player
            .step(input, &self.data, &self.map, around, &mut events);
        if self.passing.is_some() && self.map.exit_at(self.player.pos).is_some() {
            self.player.pos = before;
        }
        if let (Some(to), true, false) = (
            self.map.exit_at(self.player.pos).filter(|_| !self.map.veiled(self.player.pos)),
            self.player.alive(),
            self.arena_locked,
        ) {
            self.travel(to, &mut events);
            return events;
        }
        self.hold_target();
        self.drag(&mut events);
        if let Action::Attack(attack) = &self.player.action
            && attack.just_opened()
        {
            events.push(Event::Swung(attack.mv));
        }
        self.use_hands(input, &mut events);
        self.guard_arena(&mut events);
        self.player_hits(&mut events);
        self.bow_shove(&mut events);
        self.tick_fuse(&mut events);
        self.tick_rain(&mut events);
        self.waves_fly(&mut events);
        self.quakes(&mut events);
        self.wash_under_waves(&mut events);
        self.deeds_b_sense();
        if !self.slowed() {
            self.enemies_act(&mut events);
            self.shots_fly(&mut events);
            self.steel_thorns(&mut events);
            self.blood_flows(&mut events);
            self.venom_flows(&mut events);
        }
        self.press_coils();
        self.throw_sparks(&mut events);
        self.hold_rampart(&mut events);
        self.spread_out();
        self.bleed(&mut events);
        self.charms_react(&mut events);
        self.relics_react(&mut events);
        self.pillars_react();
        self.deeds_b_react(&mut events);
        self.reward(&mut events);
        self.watch_hordes();
        self.watch_trial(&mut events);
        self.gather(&mut events);
        self.enemies.retain(|e| e.hp > 0.0);
        self.wear_thread();
        let after = self.player.sword();
        if sword == after
            && filled < 1.0
            && after.is_some_and(|id| self.player.soul.filled(id) >= 1.0)
        {
            events.extend(after.map(Event::SoulReady));
        }
        // Apanhar solta a peça.
        if events
            .iter()
            .any(|e| matches!(e, Event::PlayerHurt { .. } | Event::Died))
        {
            self.picking = None;
        }
        if events.contains(&Event::Died) {
            self.clear_fuse(&mut events);
            self.drop_shafts();
            self.deaths += 1;
            self.fallen = 0;
        }
        events
    }

    fn respawn(&mut self, events: &mut Vec<Event>) {
        self.set_lock(false);
        let bed = self.wake();
        self.player.revive(bed);
        events.push(Event::Respawned);
        events.extend(self.boss_ahead().map(Event::AtTheDoor));
    }

    fn set_lock(&mut self, locked: bool) {
        self.arena_locked = locked;
        self.map.locked = locked;
        if !locked {
            self.boss = None;
        }
    }

    /// Fecha a arena quando o corpo todo do jogador está dentro dela.
    fn guard_arena(&mut self, events: &mut Vec<Event>) {
        if self.arena_locked || !self.player.alive() {
            return;
        }
        let corner = |x: f32, y: f32| {
            let at = self.player.pos + vec2(PLAYER_HALF.x * x, PLAYER_HALF.y * y);
            self.map.arena_of(at)
        };
        let owner = corner(-1.0, -1.0);
        let whole = [(1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .iter()
            .all(|&(x, y)| corner(x, y) == owner);
        let (Some(kind), true) = (owner, whole) else {
            return;
        };
        let Some(body) = self.enemies.iter_mut().find(|e| e.kind == kind) else {
            return;
        };
        let boss = Boss::new(body);
        self.set_lock(true);
        self.boss = Some(boss);
        if self.place.castle() {
            self.doorstep = Some(self.place);
        }
        events.push(Event::ArenaLocked);
    }

    fn player_hits(&mut self, events: &mut Vec<Event>) {
        let Action::Attack(attack) = self.player.action.clone() else {
            return;
        };
        if attack.phase() != Phase::Active {
            return;
        }
        if attack.mv == Move::Skill(SkillId::PassoSombrio) && attack.just_opened() {
            self.shadow_step(attack.aim, events);
        }
        let dir = if attack.mv == Move::Skill(SkillId::CemPunhos) {
            self.follow_fists(attack.aim)
        } else {
            self.heading(&attack)
        };
        let sword = self.data.sword(attack.sword);
        let blow = blow_of(&attack, &self.player, sword, dir);
        if attack.just_opened() && attack.link == 1 {
            blow.mods.pay(&mut self.player, events);
            if attack.mv == Move::Skill(SkillId::LaminaRubra) {
                self.player.spend_life(LAMINA_RUBRA_COST, events);
            }
        }
        if let Move::Skill(skill) = attack.mv
            && blow.mods.form() == Some(ModId::Pavio)
        {
            if attack.just_opened() {
                self.arm_fuse(skill, attack, blow, events);
            }
            return;
        }
        if attack.mv == Move::Skill(SkillId::ChuvaDeFlechas) {
            if attack.just_opened() {
                self.start_rain(self.rain_mark(attack.aim), attack, blow, events);
            }
            return;
        }
        if attack.just_opened() {
            self.unleash(attack.mv, &blow, events);
            if let Move::Skill(skill) = attack.mv {
                let grow = 1.0 + blow.ail.area;
                self.open_area(skill, (self.player.pos, dir), grow, events);
            }
        }
        let blow = blow.sharpened(&self.player).braced(&self.player);
        let blow = self.keep_edge(&attack, blow);
        self.melee(attack, self.player.pos, blow, events);
    }

    pub(crate) fn melee(
        &mut self,
        attack: AttackState,
        from: Vec2,
        blow: crate::strike::Blow,
        events: &mut Vec<Event>,
    ) {
        let sword = self.data.sword(attack.sword).clone();
        let realm = blow.ail.realm;
        let dir = blow.dir;
        let Some(shape) = attack.shape(&sword) else {
            return;
        };
        self.wash_pools(from, shape, dir, events);
        self.cut_lotus(from, shape, dir, events);
        let roses = match sword.id {
            SwordId::EspinhoDaRainha if attack.mv != Move::Finisher => self.player.soul.roses,
            _ => 0,
        };
        let (mut reached, mut landed) = (Vec::new(), Vec::new());
        for enemy in &mut self.enemies {
            let def = self.data.foe(enemy);
            let touch = match attack.target {
                Some(id) => (id == enemy.id).then_some(Touch {
                    at: enemy.pos,
                    coil: None,
                }),
                None => enemy.touched(def.size, from, |at, size| {
                    // A chuva cai sobre quem está dentro da marca no chão.
                    let size = if attack.mv == Move::Skill(SkillId::ChuvaDeFlechas) {
                        0.0
                    } else {
                        size
                    };
                    shape.reaches(from, dir, at, size)
                }),
            };
            let free = !enemy.airborne() && !attack.hit.contains(&enemy.id);
            let visible = |t: &Touch| match attack.mv {
                Move::Branch(Branch::Nova) | Move::Skill(SkillId::PassoSombrio) => {
                    self.map.clear(from, enemy.pos)
                }
                Move::Skill(SkillId::PrisaoDeGelo | SkillId::CemPunhos) => {
                    self.map.clear(from, t.at)
                }
                _ => true,
            };
            let Some(touch) = touch.filter(|t| free && visible(t)) else {
                continue;
            };
            reached.push(enemy.id);
            let mut local;
            let around = matches!(
                attack.mv,
                Move::Skill(SkillId::Roda | SkillId::Machadada)
                    | Move::Branch(
                        Branch::Nova | Branch::Whirl | Branch::PoleVault | Branch::Windmill
                    )
            ) || attack.mv == Move::Transition && sword.kind == SwordKind::Pole;
            let blow = if around {
                local = blow.clone();
                local.dir = (touch.at - from).normalized();
                &local
            } else if attack.mv == Move::Skill(SkillId::PrisaoDeGelo) && !enemy.elite() {
                local = blow.clone();
                local.posture = crate::combat::PostureHit::Points(0.0);
                &local
            } else {
                &blow
            };
            let Some(amount) = land(&mut self.player, enemy, def, (touch, blow), events) else {
                continue;
            };
            if attack.mv == Move::Skill(SkillId::PrisaoDeGelo) {
                enemy.freeze();
            }
            landed.push((enemy.id, amount));
            // O giro do bastão segura quem não é de elite.
            if attack.mv == Move::Branch(Branch::Windmill) && !enemy.elite() {
                enemy.stagger(def);
            }
            if !attack.again() {
                brand(enemy, blow);
            }
            if sword.id == SwordId::Presa {
                let dm = crate::deeds_b::dose_mult(blow);
                let burst = blow.pulse(DOSE_BURST * dm, Theme::Venom).damage;
                match enemy.doses {
                    0 if blow.heavy && !enemy.suffers(ModId::Peconha) => {}
                    _ if blow.heavy => {
                        // O veneno da Peçonha age junto.
                        let rest = enemy.marks.burst_venom();
                        let doses = enemy.drain_doses();
                        let shown = doses.max(u8::from(rest > 0));
                        if shown > 0 {
                            let pos = touch.at;
                            events.push(Event::VenomBurst { pos, doses: shown });
                            let all = (burst * i32::from(doses) + rest, sword.id);
                            wound(enemy, all, Echo::Venom, events);
                        }
                    }
                    _ if !blow.pillars.forbids_ailment(Theme::Venom) => {
                        enemy.dose(
                            1,
                            blow.pulse(DOSE_POWER * dm, Theme::Venom),
                            blow.pillars.max_doses(),
                        );
                    }
                    _ => {}
                }
            }
            if roses > 0 && !blow.pillars.forbids_ailment(Theme::Blood) {
                enemy.cut_open(roses, blow.pulse(BLEED_POWER, Theme::Blood));
            }
            if blow.ail.venom_set
                && blow.heavy
                && !enemy.bleeding()
                && !blow.pillars.forbids_ailment(Theme::Venom)
            {
                enemy.poison(blow.pulse(BLEED_POWER * 0.8, Theme::Venom));
            }
            if sword.id == SwordId::Agulha && (blow.light || blow.skill) {
                enemy.stitch();
            }
            if attack.mv == Move::Branch(Branch::Shoulder) && !enemy.elite() {
                enemy.stagger(def);
            }
        }
        if let Some(&(first, _)) = landed.first() {
            if roses > 0 {
                self.player.soul.roses = 0;
            }
            if attack.mv == Move::Skill(SkillId::MilPontos) {
                self.sew(first);
            }
            if attack.mv == Move::Finisher {
                self.finish(first, &blow, events);
            }
        }
        let first_hit = !landed.is_empty() && attack.hit.is_empty();
        if first_hit && attack.mv == Move::Skill(SkillId::Desafio) {
            self.player.gain_impact();
        }
        if sword.id == SwordId::UltimaGota && blow.light && first_hit {
            let life = self.player.soul.take_drop();
            self.player.heal(life, events);
        }
        let drinks = realm == Some(Realm::Blood) && !sword.id.exclusive();
        if drinks && !landed.is_empty() {
            let life = self.player.soul.sip() * self.player.max_hp;
            self.player.heal(life, events);
        }
        let had_edge = self.player.focus > 0;
        // O segundo corte das adagas não conta de novo.
        let counted = if attack.again() { 0 } else { landed.len() };
        for n in 0..counted {
            // A mana e a vida por acerto vêm uma vez por ataque, acerte quantos alvos acertar.
            let feeds = n == 0 && !attack.landed && !blow.skill;
            self.player
                .landed_hit(feeds.then_some(blow.feed()), events);
            self.player
                .remember(sword.id, attack.mv, n == 0 && attack.hit.is_empty());
        }
        self.pull_thread(&landed, sword.id, events);
        self.break_rampart(&attack, from, shape, &blow, events);
        // O Eco conta o ataque no primeiro alvo, e repete todos os que ele acertar.
        let mut echoing = attack.echoing;
        if !landed.is_empty() {
            self.player.relic.take_bastion(blow.stamp);
            if blow.light && echoing.is_none() {
                echoing = Some(self.count_light());
            }
        }
        if echoing == Some(true) {
            self.echoes.extend(landed);
        }
        if attack.mv != Move::Skill(SkillId::ChuvaDeFlechas)
            && blow.mods.form() != Some(ModId::Pavio)
            && let Action::Attack(attack) = &mut self.player.action
        {
            attack.sharp |= had_edge && counted > 0;
            attack.landed |= counted > 0;
            attack.hit.extend(reached);
            attack.echoing = echoing;
        }
    }

    /// Dá a experiência dos inimigos caídos ao jogador e a cada espada que os acertou.
    fn reward(&mut self, events: &mut Vec<Event>) {
        let (mut found, mut bosses) = (Vec::new(), Vec::new());
        for enemy in self.enemies.iter().filter(|e| e.hp <= 0.0) {
            match enemy.kind {
                EnemyKind::Duelist if !self.flags.duelist && enemy.den.is_none() => {
                    self.flags.duelist = true;
                    found.push((SwordId::LuaPartida, self.data.foe(enemy).level));
                }
                EnemyKind::Bragar => self.flags.bragar = true,
                EnemyKind::Akane => self.flags.akane = true,
                EnemyKind::Murasaki => self.flags.murasaki = true,
                _ => {}
            }
            if enemy.kind.boss() {
                self.doorstep = None;
                bosses.push(enemy.kind);
            }
            if let Some(mark) = enemy.last_mark() {
                let damage = self.data.foe(enemy).damage * mark.power;
                self.blood
                    .mark(mark.kind, (mark.pos, mark.radius), mark.wait, damage);
            }
            if !enemy.small() && !enemy.kind.boss() && self.map.bloody() {
                self.blood.spill(enemy.pos);
            }
            if let Some(n) = enemy.kind.vassal() {
                self.flags.vassals[n] = true;
                self.map.broken[n] = true;
                events.push(Event::SealBroken { kind: enemy.kind });
            }
            if enemy.brood {
                continue;
            }
            if self.player.alive() {
                let fighting = self.boss.is_some() || self.arena_locked;
                let q = quarters_for(enemy, fighting, &mut self.small_kills);
                self.player.charge_flasks(q, events);
            }
            let def = self.data.foe(enemy);
            let xp = def.xp;
            if self
                .player
                .gain_xp(lesson(xp, def.level, self.player.level))
                > 0
            {
                events.push(Event::LevelUp(self.player.level));
            }
            for &id in &enemy.hit_by {
                if self.player.gain_sword_xp(id, xp) > 0 {
                    events.push(Event::SwordLevel {
                        id,
                        level: self.player.memory(id).level,
                    });
                }
            }
        }
        let fallen = self.enemies.iter().filter(|e| e.hp <= 0.0 && !e.brood);
        let fallen: Vec<_> = fallen.cloned().collect();
        for enemy in fallen {
            let level = self.data.foe(&enemy).level;
            let at = self.ashore(&enemy);
            // O prêmio de um campeão está no baú dele.
            if enemy.den.is_some() {
                self.unlock_den(&enemy, events);
            } else if enemy.leads() {
                self.leader_prizes(at, enemy.kind, level, events);
            } else {
                let share = if enemy.small() { crate::horde::SMALL_LOOT } else { 1.0 };
                self.leave_loot(enemy.kind, level, at, share, events);
            }
            self.player.heal_on_kill(&enemy, events);
        }
        for (id, level) in found {
            self.find_sword(id, level, events);
        }
        if !bosses.is_empty() {
            self.settle_ascent();
        }
        if bosses.contains(&EnemyKind::Bragar) {
            self.set_lock(false);
            events.push(Event::BossDefeated);
        }
        if bosses.contains(&EnemyKind::Akane) {
            self.set_lock(false);
            self.blood.clear();
            self.shots.clear();
            events.push(Event::AkaneDefeated);
        }
        if bosses.contains(&EnemyKind::Murasaki) {
            self.set_lock(false);
            self.blood.clear();
            self.venom.clear();
            self.player.clean_venom();
            events.push(Event::MurasakiDefeated);
        }
    }

    /// Onde fica o que cai de quem estava sobre a água: o chão mais perto que o jogador alcança.
    fn ashore(&self, enemy: &Enemy) -> Vec2 {
        let pos = enemy.pos;
        if enemy.kind != EnemyKind::Lantern || !self.map.solid_at(pos) {
            return pos;
        }
        let ground = self.map.flood(self.player.pos);
        let spots = ground.iter().enumerate().filter(|(_, free)| **free);
        let spots = spots.map(|(i, _)| {
            vec2((i % self.map.w) as f32 + 0.5, (i / self.map.w) as f32 + 0.5) * TILE
        });
        // Com folga em volta: cada peça cai um pouco ao lado.
        let spots = spots.filter(|at| !self.map.blocked(*at, vec2(12.0, 12.0)));
        let near = spots.min_by(|a, b| (*a - pos).length().total_cmp(&(*b - pos).length()));
        near.unwrap_or(self.player.pos)
    }

    /// De onde até onde vai a linha que o arqueiro mira, e se ela já travou.
    pub fn aim_line(&self, enemy: &Enemy) -> Option<(Vec2, Vec2, bool)> {
        let (dir, locked) = enemy.aim(self.data.foe(enemy))?;
        let reach = (1..=(BONE_RANGE / 4.0) as u32)
            .map(|n| enemy.pos + dir * (n as f32 * 4.0))
            .take_while(|at| !self.map.solid_at(*at))
            .last();
        Some((enemy.pos, reach.unwrap_or(enemy.pos), locked))
    }

    fn enemies_act(&mut self, events: &mut Vec<Event>) {
        let target = (
            self.player.alive().then_some(self.player.pos),
            self.margin(),
        );
        // Em uma sala de treino, um chefe luta como um inimigo comum.
        let arenas = Marker::ARENAS.into_iter();
        let arenas: Vec<EnemyKind> = arenas
            .filter(|(marker, _)| self.map.first(*marker).is_some())
            .map(|(_, kind)| kind)
            .collect();
        let alerted = self.alerted_bands();
        let mut escaped = false;
        let mut crushed = 0.0;
        let mut bites = false;
        let mut brood = Vec::new();
        let (mut young, mut attackers, mut pouncing) = (0, 0, 0);
        for enemy in &self.enemies {
            young += usize::from(enemy.brood);
            if !enemy.frozen() && enemy.attacking() {
                attackers += 1;
                pouncing += usize::from(self.data.foe(enemy).circles);
            }
        }
        for enemy in &mut self.enemies {
            if enemy.hp <= 0.0 || enemy.frozen() {
                continue;
            }
            let def = self.data.foe(enemy);
            let warned = matches!(enemy.state, EnemyState::Windup { .. });
            let flying = enemy.height().is_some();
            let (touching, resist) = if arenas.contains(&enemy.kind) {
                // Fora da luta, o chefe só espera.
                let Some(boss) = self.boss.as_mut().filter(|b| b.kind == enemy.kind) else {
                    continue;
                };
                let stage = Stage {
                    map: &self.map,
                    blood: &mut self.blood,
                    shots: &mut self.shots,
                    rng: &mut self.rng,
                    events,
                };
                let did = boss.step(enemy, &self.data, target, stage);
                if did.new_phase {
                    events.push(Event::BossPhase(boss.phase));
                }
                if did.crushed {
                    crushed = def.damage * self.data.murasaki.crush_power;
                }
                bites = matches!(boss.move_, BossMove::Bite | BossMove::Breath);
                if did.quake {
                    events.push(Event::Quake { pos: enemy.pos });
                }
                let resist = match boss.move_ {
                    BossMove::Dive => Some(AffixKind::BloodRes),
                    BossMove::Breath => Some(AffixKind::VenomRes),
                    _ => None,
                };
                (did.touching, resist)
            } else {
                let (before, hidden) = (enemy.attacking(), enemy.submerged);
                let limit = if enemy.horde.is_some() { 4 } else { MAX_ATTACKERS };
                let mut may_attack = attackers < limit && !(def.circles && pouncing > 0);
                // Cada Lanterna só mantém alguns fogos acesos.
                may_attack &= def.blaze.is_none_or(|b| self.blood.blazes_of(enemy.id) < b.limit);
                if enemy.kind == EnemyKind::Leech && !enemy.small() {
                    let reach = def.trick.map_or(0.0, |t| t.range);
                    if enemy.tricking() && warned && !self.blood.has(enemy.mark) {
                        enemy.stagger(def);
                    } else if may_attack
                        && enemy.thirsty(def)
                        && let Some(&pool) = self.blood.near(enemy.pos, reach).first()
                    {
                        enemy.drink(def, pool);
                    }
                }
                let called = enemy.horde.is_some_and(|m| alerted[m.spot as usize]);
                let crashed = enemy.crashed();
                let touching = enemy.step(def, target, &self.map, may_attack, called);
                if !crashed && enemy.crashed() {
                    events.push(Event::Crashed { pos: enemy.pos });
                }
                if hidden && !enemy.submerged {
                    events.push(Event::Surfaced { pos: enemy.pos });
                }
                match (before, enemy.attacking()) {
                    (false, true) => {
                        attackers += 1;
                        pouncing += usize::from(def.circles);
                        if enemy.kind == EnemyKind::Toad && enemy.special {
                            events.push(Event::Swelled { pos: enemy.pos });
                        }
                    }
                    (true, false) => {
                        attackers -= 1;
                        pouncing -= usize::from(def.circles);
                    }
                    _ => {}
                }
                let resist = (enemy.kind == EnemyKind::Toad && enemy.special)
                    .then_some(AffixKind::VenomRes);
                (touching, resist)
            };
            if warned && matches!(enemy.state, EnemyState::Strike { .. }) {
                let (pos, kind) = (enemy.pos, enemy.kind);
                if enemy.special {
                    events.push(Event::Trick { pos, kind });
                } else if matches!(
                    kind,
                    EnemyKind::Boar | EnemyKind::BoneArcher | EnemyKind::Lantern | EnemyKind::Stag
                ) {
                    let kick = enemy.stag_move() == Some(StagMove::Kick);
                    events.push(Event::Beast { pos, kind, kick });
                }
                if kind == EnemyKind::Acolyte || (kind == EnemyKind::HighAcolyte && !enemy.special)
                {
                    events.push(Event::Lance { pos });
                }
                self.shots.extend(enemy.volley(def));
                for mark in enemy.marks(target.0) {
                    // As raízes correm pelo chão: um obstáculo entre Galhada e o ponto as segura.
                    let reaches = mark.kind != Burst::Root || self.map.open_line(pos, mark.pos);
                    if reaches && roomy(&self.map, mark.pos) {
                        let spot = (mark.pos, mark.radius);
                        self.blood
                            .mark(mark.kind, spot, mark.wait, def.damage * mark.power);
                    }
                }
                if let Some(blaze) = def.blaze
                    && let Some(at) = target.0.filter(|at| self.map.open_line(pos, *at))
                {
                    self.blood
                        .blazes
                        .push(Blaze::new(enemy.id, at, blaze, def.damage));
                }
                if kind == EnemyKind::Toad && enemy.special {
                    self.venom.spill(pos, SPORES);
                    events.push(Event::Spores { pos });
                }
                if kind == EnemyKind::Matron && enemy.special {
                    // Bebe o que as crias deixaram e chama outras.
                    let mut amount = 0;
                    for pool in self.blood.near(pos, MATRON_CUP) {
                        self.blood.take(pool);
                        amount += enemy.heal(def, def.hp * MATRON_HEAL);
                    }
                    events.push(Event::Drank { pos, amount });
                    let side = vec2(-enemy.dir.y, enemy.dir.x) * 26.0;
                    let free = MOST_YOUNG.saturating_sub(young);
                    let spots = [pos + side, pos - side].into_iter();
                    brood.extend(spots.filter(|p| roomy(&self.map, *p)).take(free));
                }
                if kind == EnemyKind::Leech && enemy.special && self.blood.take(enemy.mark) {
                    let amount = enemy.heal(def, def.hp * DRINK_HEAL);
                    events.push(Event::Drank { pos, amount });
                }
            }
            if flying && enemy.height().is_none() {
                events.push(Event::Landed {
                    pos: enemy.pos,
                    radius: def.trick.map_or(self.data.boss.leap_radius, |t| t.reach),
                });
            }
            if touching && self.player.fresh_dodge() {
                enemy.landed = true;
                escaped = true;
            } else if touching && !self.player.invulnerable() {
                enemy.landed = true;
                // Com o escudo: o golpe que ele segura também envenena e é bebido.
                let before = self.player.pool();
                receive(&mut self.player, enemy, def, resist, &self.data, events);
                let taken = before - self.player.pool();
                if enemy.kind == EnemyKind::Murasaki && bites && taken > 0.0 {
                    let bite = self.data.murasaki.bite_venom;
                    self.player.take_venom(bite, events);
                }
                let venom = match (enemy.kind, enemy.special) {
                    (EnemyKind::Viper, _) if enemy.small() => VIPER_BITE * 0.4,
                    (EnemyKind::Viper, _) => VIPER_BITE,
                    (EnemyKind::Toad, true) => SPLASH,
                    _ => 0.0,
                };
                if venom > 0.0 && taken > 0.0 {
                    self.player.take_venom(venom, events);
                }
                let drinks = matches!(enemy.kind, EnemyKind::Leech | EnemyKind::Matron);
                if drinks && taken > 0.0 && enemy.hp > 0.0 {
                    let amount = enemy.heal(def, taken / 2.0);
                    let pos = enemy.pos;
                    events.push(Event::Drank { pos, amount });
                }
            }
        }
        if crushed > 0.0 {
            let pos = self.player.pos;
            events.push(Event::Crushed { pos });
            if self.player.fresh_dodge() {
                escaped = true;
            } else if !self.player.invulnerable() {
                pierce(&mut self.player, crushed, Vec2::ZERO, None, events);
            }
        }
        for at in brood {
            self.spawn(EnemyKind::Leech, at);
            if let Some(young) = self.enemies.last_mut() {
                young.brood = true;
                young.state = EnemyState::Chase;
            }
        }
        if escaped {
            self.dodged(events);
        }
    }

    /// Com o conjunto da Forja, aparar solta brasas que queimam quem está em volta.
    fn throw_sparks(&mut self, events: &mut Vec<Event>) {
        let parried = std::mem::take(&mut self.player.sparked);
        let (true, true, Some(id)) = (parried, self.player.bonus.sparks, self.player.sword())
        else {
            return;
        };
        let sword = self.data.sword(id);
        // Um golpe leve serve de medida: as brasas não são skill.
        let attack = AttackState::light(sword);
        let pos = self.player.pos;
        events.push(Event::Sparks { pos });
        for enemy in &mut self.enemies {
            let gap = enemy.pos - pos;
            if gap.length() > SPARKS_REACH {
                continue;
            }
            let dir = gap.normalized();
            let blow = blow_of(&attack, &self.player, sword, dir);
            let mut blow = blow.offshoot(SPARKS_POWER, 10.0, 4.0, dir);
            blow.tinge = 1.0 + blow.ail.power_of(Theme::Fire);
            strike(enemy, self.data.foe(enemy), &blow, events);
        }
    }

    fn bleed(&mut self, events: &mut Vec<Event>) {
        let mut died = Vec::new();
        for enemy in &mut self.enemies {
            if enemy.hp <= 0.0 || !enemy.has_effects() {
                continue;
            }
            let fever = self.player.fever_on(enemy);
            let was_burning = crate::deeds_b::is_burning(enemy);
            let was_bleeding = crate::deeds_b::is_bleeding(enemy);
            if let Some(pulse) = enemy.wear() {
                let echo = if enemy.poisoned {
                    Echo::Venom
                } else {
                    Echo::Blood
                };
                wound(enemy, crate::pillar::fever_scale(fever, pulse), echo, events);
            }
            if let Some(pulse) = enemy.simmer() {
                wound(enemy, crate::pillar::fever_scale(fever, pulse), Echo::Venom, events);
            }
            if let Some(pulse) = enemy.smoulder() {
                wound(enemy, crate::pillar::fever_scale(fever, pulse), Echo::Ember, events);
            }
            for (pulse, echo) in enemy.marks.pulse() {
                wound(enemy, crate::pillar::fever_scale(fever, pulse), echo, events);
            }
            if enemy.hp <= 0.0 {
                died.push((enemy.id, was_burning, was_bleeding));
            }
        }
        for (id, burned, bled) in died {
            self.deeds_b_note_bleed_death(id, burned, bled);
        }
    }

    /// Afasta aos poucos inimigos que estão um em cima do outro.
    fn spread_out(&mut self) {
        const NUDGE: f32 = 0.5;
        let awake: Vec<usize> = (0..self.enemies.len())
            .filter(|&i| self.enemies[i].state != EnemyState::Idle && !self.enemies[i].airborne())
            .collect();
        for (n, &a) in awake.iter().enumerate() {
            for &b in &awake[..n] {
                let (da, db) = (
                    self.data.foe(&self.enemies[a]),
                    self.data.foe(&self.enemies[b]),
                );
                let gap = self.enemies[a].pos - self.enemies[b].pos;
                if gap.length() >= (da.size + db.size) * 0.9 {
                    continue;
                }
                let way = if gap == Vec2::ZERO {
                    vec2(1.0, 0.0)
                } else {
                    gap.normalized()
                };
                self.enemies[a].shift(da, &self.map, way * NUDGE);
                self.enemies[b].shift(db, &self.map, way * -NUDGE);
            }
        }
    }
}
