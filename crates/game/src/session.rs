use std::collections::HashMap;

use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::enemy::EntityId;
use laminas_core::tree::Pillar;
use laminas_core::finish::WALL_RADIUS;
use laminas_core::flask::FlaskKind;
use laminas_core::gear::{Effect, Gear, GearId};
use laminas_core::lands::{Place, Realm};
use laminas_core::math::Vec2;
use laminas_core::relic::{CUT_REACH, RUIN_REACH};
use laminas_core::workshop::Item;
use laminas_core::loot::{Prize, Rarity};
use laminas_core::player::Move;
use laminas_core::modifier::ModId;
use laminas_core::skill::{SkillId, TREMOR_RADIUS};
use laminas_core::trial::Trial;
use laminas_core::world::{Echo, Event, SPARKS_REACH, World};
use macroquad::color::Color;

use crate::gauges::{Pulses, WardFx};
use crate::naming::{gear_name, piece_name};
use crate::audio::{Sfx, sound_for};
use crate::aura::{PINK, VENOM, VIOLET};
use crate::controls::Latch;
use crate::farewell::{self, Farewell};
use crate::hud::{self, LIFE, SKY};
use crate::class_fx::{self, Flash};
use crate::moves;
use crate::texts::Texts;

/// Passos em que tudo congela depois de um acerto, e depois de um golpe pesado.
const HIT_STOP: u32 = 3;
const HEAVY_STOP: u32 = 5;
/// Congelamento de um golpe final e de uma esquiva perfeita.
const FINISH_STOP: u32 = 11;
const PERFECT_STOP: u32 = 7;
const FLASH: u32 = 6;
const SHAKE: u32 = 10;
const TOAST: u32 = 170;
/// Duração do aviso curto na HUD ao tentar usar uma skill indisponível.
pub const SKILL_HINT_LIFE: u32 = 80;
/// O aviso de quando falta mana, que também acende a barra dela.
pub const NO_MANA: &str = "Sem mana";
pub const NO_LIFE: &str = "Sem vida";
/// Respiro entre o fim da queda de um chefe e a tela seguinte.
const VICTORY_WAIT: u32 = 100;

/// Um efeito que só existe na tela.
pub struct Fx {
    pub kind: FxKind,
    pub pos: Vec2,
    pub age: u32,
    /// A espada na mão quando aconteceu, que dá a cor.
    pub sword: Option<SwordId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxKind {
    Class(Flash),
    /// O escudo quebrando, voltando ou cheio, em volta do jogador.
    Ward(WardFx),
    Spark,
    Dust,
    Number {
        amount: i32,
        crit: bool,
    },
    Word(&'static str),
    /// Dano de sangue ou de fio.
    Echo {
        amount: i32,
        echo: Echo,
    },
    /// Os pontos da Agulha estourando.
    Burst {
        stitches: u8,
    },
    /// O que sobra do muro.
    Rubble,
    /// Uma skill de área que saiu do Pavio.
    Blast {
        skill: SkillId,
        dir: Vec2,
        effect: Option<ModId>,
        /// Quanto a Área aumenta o alcance.
        grow: f32,
    },
    Quake {
        radius: f32,
    },
    /// O anel de uma esquiva perfeita.
    Ring,
    /// Sangue ou veneno que espirra em volta.
    Splash {
        radius: f32,
        color: Color,
    },
    /// O buraco por onde Murasaki entra e sai.
    Hole,
    /// As brasas de quem usa o conjunto da Forja.
    Embers {
        radius: f32,
    },
    /// Vida que um inimigo recuperou.
    Heal {
        amount: i32,
    },
    /// O corte que atravessa a tela em um golpe final.
    Finish,
    /// A adaga atirada chegando à mão.
    Catch,
    /// O que as adagas, o bastão e os punhos acrescentam ao golpe final.
    Flourish {
        sword: SwordId,
    },
}

impl FxKind {
    pub fn life(self) -> u32 {
        match self {
            FxKind::Class(flash) => flash.life(),
            FxKind::Ward(ward) => ward.life(),
            FxKind::Spark => 10,
            FxKind::Dust => 18,
            FxKind::Number { .. } => 36,
            FxKind::Word(_) => 40,
            FxKind::Echo { .. } => 26,
            FxKind::Burst { .. } => 16,
            FxKind::Rubble => 50,
            FxKind::Quake { .. } => 18,
            FxKind::Blast { .. } => 20,
            FxKind::Ring | FxKind::Splash { .. } | FxKind::Embers { .. } => 22,
            FxKind::Heal { .. } => 40,
            FxKind::Hole => 170,
            FxKind::Finish => 24,
            FxKind::Catch => 10,
            FxKind::Flourish { .. } => 22,
        }
    }
}

/// Se este acontecimento é a queda de um chefe.
fn fallen(event: &Event) -> bool {
    matches!(
        event,
        Event::BossDefeated | Event::AkaneDefeated | Event::MurasakiDefeated
    )
}

/// Se a explosão é a da Bola de Fogo, que a Área aumenta. A do orbe e a da onda têm raio fixo.
fn fiery(radius: f32) -> bool {
    radius != laminas_core::ranged::BLAST_RADIUS && radius != laminas_core::branch::NOVA_RADIUS
}

fn splash(radius: f32, color: Color) -> FxKind {
    FxKind::Splash { radius, color }
}

/// Uma conversa ou acontecimento que muda de tela.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moment {
    /// O ferreiro oferece a primeira espada.
    Offer,
    Workshop,
    Chest(laminas_core::loot::Treasure),
    Say(String),
    Victory,
    /// Acordou na porta deste chefe.
    Door(EnemyKind),
    /// Descansou, e daqui dá para viajar para estas fogueiras.
    Fire(Vec<u8>),
}

/// Quantos passos a tela leva para clarear depois de uma porta.
pub const VEIL: u32 = 30;

pub fn place_name(place: Place) -> &'static str {
    match place {
        Place::Village => "Vila do ferreiro",
        Place::Crimson => "Jardim Carmesim",
        Place::Swamp => "Pântano de Murasaki",
        Place::Nest => "Ninho de Escamas",
        Place::Forge => "Fortaleza da Forja",
        Place::Palace => "Palácio Carmesim",
        Place::Edge => "Beira da Mata",
        Place::Thicket => "Mata Fechada",
        Place::Howling => "Campina dos Uivos",
        Place::Grove => "Bosque do Santuário",
        Place::Heart => "Coração da Floresta",
        Place::Outskirts => "Ruínas de Fora",
        Place::Graveyard => "Cemitério",
        Place::Road => "Estrada da Forja",
        Place::Foundry => "Fundição Velha",
    }
}

pub fn place_banner(place: Place) -> String {
    match place.area_level() {
        Some(level) => format!("{} – nível {level}", place_name(place)),
        None => place_name(place).into(),
    }
}

/// A área a que pertence uma fogueira, se for uma das nove áreas sorteadas.
pub fn fire_area(n: u8) -> Option<Place> {
    Place::AREAS
        .into_iter()
        .find(|p| p.fires().unwrap().contains(&n))
}

/// O nome da fogueira na lista de viagem, com o nível quando for área.
pub fn fire_trip_name(n: u8) -> String {
    match fire_area(n).and_then(|p| Some((p, p.area_level()?))) {
        Some((_, level)) => format!("{} – nível {level}", fire_name(n)),
        None => fire_name(n).into(),
    }
}

/// O nome de cada fogueira, pelo lugar onde ela fica.
pub fn fire_name(n: u8) -> &'static str {
    match n {
        0 => "Vila do ferreiro",
        1 => "Beira da Mata",
        12 => "Clareira da Beira",
        13 => "Mata Fechada",
        14 => "Clareira da Mata",
        15 => "Meio da Campina",
        16 => "Bosque do Santuário",
        17 => "Meio do Bosque",
        18 => "Coração da Floresta",
        19 => "Clareira do Coração",
        20 => "Meio das Ruínas",
        21 => "Cemitério",
        22 => "Meio do Cemitério",
        23 => "Meio da Estrada",
        24 => "Fundição Velha",
        25 => "Meio da Fundição",
        4 => "Campina dos Uivos",
        2 => "Ruínas de Fora",
        10 => "Estrada da Forja",
        8 => "Fortaleza da Forja",
        3 => "Entrada do Jardim",
        5 => "Bosque Rubro",
        9 => "Palácio Carmesim",
        6 => "Entrada do Pântano",
        11 => "Trilha do sul",
        7 => "Ninho de Escamas",
        _ => "Fogueira",
    }
}

pub struct Reveal {
    pub item:Item, pub rarity:Rarity, pub level:u32, pub age:u32,
    /// O reino em que a peça nasceu, para o nome e a cor dela.
    pub origin:Option<Realm>,
    /// Muda o nome da peça.
    pub ethereal:bool,
    /// Troca vida por escudo: o ícone brilha.
    pub trades:bool,
    pub collected:bool, pub new:bool,
}

/// Uma partida em andamento, com o que a tela precisa além das regras.
pub struct Session {
    pub world: World,
    pub fx: Vec<Fx>,
    /// Passos de clarão que faltam para cada inimigo.
    pub flash: HashMap<EntityId, u32>,
    /// Passos desde o começo, para animar.
    pub clock: u32,
    /// Passos de tremor que faltam.
    pub shake: u32,
    pub celestial: u32,
    /// Avisos no alto da tela, com a idade em passos.
    pub toasts: Vec<(String, u32)>,
    /// Aviso curto perto das skills ao apertar um espaço vazio, fechado ou sem mana.
    pub skill_hint: Option<(usize, String, u32)>,
    /// Quando o escudo e os frascos piscaram pela última vez na HUD.
    pub pulses: Pulses,
    pub reveals: Vec<Reveal>,
    /// A peça do chão cuja ficha foi virada, e a página em que ficou.
    turned: (u32, usize),
    /// O maior grau do que caiu neste passo: peças juntas tocam um som só.
    chime: Option<Rarity>,
    /// Para quem cuida de som, arquivos e telas. Quem lê esvazia.
    pub sounds: Vec<Sfx>,
    pub save_due: bool,
    pub moment: Option<Moment>,
    /// Passos que faltam para a tela clarear depois de uma porta.
    pub veil: u32,
    /// O último chefe vencido aqui, caindo ou já caído.
    pub farewell: Option<Farewell>,
    /// A espada e os recados de um chefe, que esperam a queda dele acabar.
    held: Vec<Event>,
    frozen: u32,
    talks: usize,
    victory_in: Option<u32>,
    /// Passos de respiro depois da queda de um chefe, antes de oferecer os bônus dele.
    boon_in: u32,
    /// Se a tela já ensinou como se limpa o veneno.
    taught: bool,
}

impl Session {
    pub fn new(world: World) -> Self {
        Session {
            world,
            fx: Vec::new(),
            flash: HashMap::new(),
            clock: 0,
            shake: 0,
            celestial: 0,
            toasts: Vec::new(),
            skill_hint: None,
            pulses: Pulses::default(),
            reveals:Vec::new(),chime:None,
            turned: (0, 0),
            sounds: Vec::new(),
            save_due: false,
            moment: None,
            veil: 0,
            farewell: None,
            held: Vec::new(),
            frozen: 0,
            talks: 0,
            victory_in: None,
            boon_in: 0,
            taught: false,
        }
    }

    /// Vira a página da ficha da peça do chão em foco.
    pub fn turn_sheet(&mut self) {
        if let Some(id) = crate::spoils::in_focus(&self.world) {
            self.turned = (id, self.sheet_page(id) + 1);
        }
    }

    /// Em que página está a ficha da peça `id`: outra peça começa da primeira.
    pub fn sheet_page(&self, id: u32) -> usize {
        match self.turned {
            (turned, page) if turned == id => page,
            _ => 0,
        }
    }

    /// Se dá para parar o jogo com uma escolha: sem queda de chefe nem vitória por vir.
    pub fn calm(&self) -> bool {
        self.victory_in.is_none()
            && self.boon_in == 0
            && self.world.player.alive()
            && !self.falling()
    }

    /// O chefe que tem um bônus a oferecer agora.
    pub fn offer(&self) -> Option<EnemyKind> {
        self.world.owed_boon().filter(|_| self.calm())
    }

    /// Continua uma partida salva.
    pub fn resume(world: World, texts: &Texts) -> Self {
        let mut session = Session::new(world);
        // Quem já tem espada e ainda não saiu da vila acorda sabendo por onde se sai.
        let world = &session.world;
        if !world.player.owned.is_empty() && !Place::WORLDS.into_iter().any(|to| world.visited(to))
        {
            session.toast(texts.portals_here.clone());
        }
        session
    }

    /// Se um chefe está caindo agora.
    fn falling(&self) -> bool {
        self.farewell.as_ref().is_some_and(|f| !f.over())
    }

    /// Avança a queda do chefe. No fim, entrega o que estava esperando.
    fn mourn(&mut self, texts: &Texts) {
        let Some(farewell) = self.farewell.as_mut().filter(|f| !f.over()) else {
            return;
        };
        farewell.age += 1;
        if let Some((sfx, shakes)) = farewell.cue() {
            self.sounds.push(sfx);
            if shakes {
                self.shake = SHAKE;
            }
        }
        if farewell.over() {
            self.release(texts);
        }
    }

    fn release(&mut self, texts: &Texts) {
        for event in std::mem::take(&mut self.held) {
            self.hear(event, texts);
        }
    }

    fn hear(&mut self, event: Event, texts: &Texts) {
        if matches!(event, Event::Swung(Move::Skill(SkillId::PrisaoDeGelo | SkillId::ChuvaDeFlechas)))
            && matches!(&self.world.player.action, laminas_core::player::Action::Attack(a) if a.cast.form() == Some(ModId::Pavio))
        {
            // A marca soa ao armar. O som e o desenho do golpe esperam o disparo.
            return;
        }
        let sword = self.world.player.sword();
        if let Event::Dropped{rarity,..} = event {
            self.chime = self.chime.max(Some(rarity));
        } else {
            self.sounds.extend(sound_for(&event, sword));
        }
        self.react(event, texts);
    }

    /// O nome da arma com o reino da peça em uso.
    fn sword_name(&self, id: SwordId) -> String {
        let origin = self.world.player.realm_of(id);
        piece_name(Item::Weapon(id), origin, &self.world.data)
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toasts.push((text.into(), 0));
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    /// Avança um passo. Enquanto a ação está congelada, os comandos ficam guardados.
    pub fn tick(&mut self, latch: &mut Latch, texts: &Texts) {
        self.clock += 1;
        self.celestial = self.celestial.saturating_sub(1);
        self.shake = self.shake.saturating_sub(1);
        self.veil = self.veil.saturating_sub(1);
        for (_, age) in &mut self.toasts {
            *age += 1;
        }
        self.toasts.retain(|(_, age)| *age < TOAST);
        if let Some((_, _, age)) = &mut self.skill_hint {
            *age += 1;
            if *age >= SKILL_HINT_LIFE {
                self.skill_hint = None;
            }
        }
        for r in &mut self.reveals {r.age+=1;}
        self.reveals.retain(|r|r.age<142);
        if self.frozen > 0 {
            self.frozen -= 1;
            return;
        }
        for fx in &mut self.fx {
            fx.age += 1;
        }
        self.fx.retain(|fx| fx.age < fx.kind.life());
        self.flash.retain(|_, left| {
            *left -= 1;
            *left > 0
        });

        self.mourn(texts);
        // O corpo do chefe some das regras no mesmo passo em que cai.
        let boss = self.world.boss.as_ref().and_then(|boss| {
            let body = self.world.enemies.iter().find(|e| e.kind == boss.kind)?;
            Some(Farewell::new(body.clone(), boss))
        });
        let place = self.world.place;
        let input = latch.take();
        let before = &self.world.player;
        // O recurso de antes do passo, para saber se foi ele que segurou a skill.
        let pressed = input.skills.iter().position(|&p| p);
        let short = pressed.is_some_and(|slot| {
            slot < before.open_slots()
                && before.loadout.slots[slot].is_some()
                && !before.can_cast(slot, &self.world.data)
        });
        let ready_to_try = self.world.player.alive() && self.world.player.sword().is_some();
        // A onda já desapareceu quando chega o evento da explosão.
        let orbs: Vec<_> = self.world.waves.iter().filter_map(class_fx::blast_source).collect();
        let events = self.world.step(&input);
        let cast = events
            .iter()
            .any(|e| matches!(e, Event::Skill(_) | Event::Swung(Move::Skill(_))));
        if ready_to_try {
            if cast {
                self.skill_hint = None;
            } else if let Some(slot) = input.skills.iter().position(|&p| p) {
                let player = &self.world.player;
                if slot >= player.open_slots() {
                    let level = hud::SLOT_LEVELS[slot];
                    self.skill_hint = Some((slot, format!("Abre no nível {level}"), 0));
                } else if player.loadout.slots[slot].is_none() {
                    self.skill_hint = Some((slot, "Espaço vazio".into(), 0));
                } else if short {
                    let msg = if player.pillar(Pillar::BloodMagic) {
                        NO_LIFE
                    } else {
                        NO_MANA
                    };
                    self.skill_hint = Some((slot, msg.into(), 0));
                }
            }
        }
        let fell = events.iter().any(fallen);
        if fell {
            self.farewell = boss;
            self.toasts.clear();
        }
        for event in events {
            let waits = fallen(&event)
                || matches!(
                    event,
                    Event::SwordFound(_)
                        | Event::Dropped { .. }
                        | Event::Taken { .. }
                        | Event::Treasure(_)
                        | Event::Promoted(_)
                        | Event::LevelUp(_)
                );
            if waits && self.falling() {
                self.held.push(event);
                // O prêmio já é de quem venceu, mesmo se o jogo fechar no meio da cena.
                self.save_due = true;
                continue;
            }
            if matches!(event, Event::Rematch) {
                self.release(texts);
                self.farewell = None;
            }
            self.hear(event, texts);
        }
        for fx in self.fx.iter_mut().filter(|f| f.age == 0) {
            if let FxKind::Class(Flash::Blast(radius, color)) = &mut fx.kind
                && *radius != laminas_core::branch::NOVA_RADIUS
                && let Some((_, _, tint)) = orbs.iter()
                    .filter(|(_, fire, _)| *fire == fiery(*radius))
                    .min_by(|a, b| (a.0 - fx.pos).length().total_cmp(&(b.0 - fx.pos).length()))
            {
                *color = *tint;
            }
        }
        if fell && self.falling() {
            // O golpe que derruba um chefe para tudo por um instante.
            self.frozen = farewell::STOP;
        }
        if self.world.place != place {
            self.fx.retain(|f| !matches!(f.kind, FxKind::Class(_)));
            self.release(texts);
            self.farewell = None;
        }
        if let Some(rarity) = self.chime.take() {
            self.sounds.push(crate::audio::prize_sound(rarity));
        }
        self.boon_in = self.boon_in.saturating_sub(1);
        if let Some(left) = &mut self.victory_in {
            *left -= 1;
            if *left == 0 {
                self.victory_in = None;
                self.moment = Some(Moment::Victory);
            }
        }
    }

    fn show(&mut self, kind: FxKind, mut pos: Vec2) {
        if matches!(kind, FxKind::Word(_)) {
            // Palavras que chegam juntas ficam uma em cima da outra.
            let fresh = |fx: &&Fx| {
                matches!(fx.kind, FxKind::Word(_)) && fx.age < 12 && (fx.pos - pos).length() < 60.0
            };
            if let Some(top) = self
                .fx
                .iter()
                .filter(fresh)
                .map(|fx| fx.pos.y)
                .reduce(f32::min)
            {
                pos.y = top - 12.0;
            }
        }
        self.fx.push(Fx {
            kind,
            pos,
            age: 0,
            sword: self.world.player.sword(),
        });
    }

    fn picked(&mut self,piece:GearId,item:Item,rarity:Rarity,new:bool) {
        self.save_due=true;
        let gear = self.world.player.gear_by(piece);
        let level = gear.map_or_else(|| item.realm().map_or(1, Realm::level), |g| g.level);
        let origin = gear.and_then(|g| g.origin);
        let ethereal = gear.is_some_and(|g| g.ethereal);
        let trades = gear.is_some_and(Gear::trades_life);
        let same = |r: &&mut Reveal| {
            (r.item, r.rarity, r.level, r.origin, r.ethereal)
                == (item, rarity, level, origin, ethereal)
        };
        if let Some(r)=self.reveals.iter_mut().rev().find(|r| same(r) && !r.collected) {
            r.collected=true;
            r.new=new;
            r.age=r.age.min(45);
        } else {
            self.reveals.push(Reveal{item,rarity,level,age:0,origin,ethereal,trades,collected:true,new});
        }
        self.tell_waiting(piece);
    }

    /// Uma peça que troca vida por escudo não se veste sozinha: com o espaço vazio, o aviso diz
    /// onde ela ficou.
    pub fn tell_waiting(&mut self, piece: GearId) {
        let player = &self.world.player;
        let Some(gear) = player.gear_by(piece).filter(|g| g.trades_life()) else {
            return;
        };
        if gear.item.slot().is_some_and(|slot| player.worn(slot).is_none()) {
            let name = gear_name(gear, &self.world.data);
            self.toast(format!("{name} espera na mochila"));
        }
    }

    pub fn smith_tip(&mut self, texts: &Texts) -> String {
        let tip = texts.speech(0, self.talks).into();
        self.talks += 1;
        tip
    }

    pub fn celebrate(&mut self, rarity: laminas_core::loot::Rarity) {
        use laminas_core::loot::Rarity;
        if rarity >= Rarity::Mythic {
            self.shake = self.shake.max(SHAKE);
        }
        if rarity == Rarity::Celestial {
            self.celestial = 95;
        }
    }

    /// Quanto a Área aumenta o alcance do ataque em curso.
    fn grow(&self) -> f32 {
        match &self.world.player.action {
            laminas_core::player::Action::Attack(a) => a.grow(),
            _ => 1.0,
        }
    }

    pub fn react(&mut self, event: Event, texts: &Texts) {
        let player = self.world.player.pos;
        self.pulses.hear(&event, self.clock);
        match event {
            Event::WardBroken => self.show(FxKind::Ward(WardFx::Broke), player),
            Event::WardRising => self.show(FxKind::Ward(WardFx::Rising), player),
            Event::WardFull => self.show(FxKind::Ward(WardFx::Full), player),
            // O gole que se perde espirra no chão.
            Event::DrinkBroken(kind) => {
                let color = match kind {
                    FlaskKind::Life => LIFE,
                    FlaskKind::Mana => SKY,
                };
                self.show(splash(11.0, color), player);
            }
            Event::Hit {
                id,
                pos,
                amount,
                heavy,
                crit,
            } => {
                self.show(FxKind::Spark, pos);
                self.show(FxKind::Number { amount, crit }, pos);
                self.flash.insert(id, FLASH);
                self.frozen = if heavy { HEAVY_STOP } else { HIT_STOP };
                if heavy {
                    self.shake = SHAKE;
                }
            }
            Event::Swung(Move::Skill(SkillId::Tremor)) => {
                let radius = TREMOR_RADIUS * self.grow();
                self.show(FxKind::Quake { radius }, player);
                self.shake = SHAKE;
            }
            Event::FuseArmed(mark) => self.show(FxKind::Dust, mark.pos),
            Event::FuseFired(mark) if mark.skill == SkillId::ChuvaDeFlechas => {
                let color = crate::aura::tinted(hud::GOLD, mark.effect);
                let radius = laminas_core::skill::CHUVA_RADIUS * mark.grow;
                self.show(FxKind::Class(Flash::Rain(radius, color)), mark.pos);
            }
            Event::FuseFired(mark) => {
                let (skill, dir, effect, grow) = (mark.skill, mark.dir, mark.effect, mark.grow);
                self.show(FxKind::Blast { skill, dir, effect, grow }, mark.pos);
            }
            Event::Quake { pos } => {
                let radius = self.world.data.boss.tremor_radius;
                self.show(FxKind::Quake { radius }, pos);
                self.shake = SHAKE;
            }
            Event::PerfectDodge { pos } => {
                self.show(FxKind::Ring, pos);
                self.show(FxKind::Word("Perfeita!"), pos);
                self.frozen = PERFECT_STOP;
            }
            Event::Finished { pos, sword } => {
                if matches!(sword, SwordId::FimDeTarde | SwordId::VelaDeOsso) {
                    let color = class_fx::realm_color(self.world.player.realm_of(sword), macroquad::color::WHITE);
                    self.show(FxKind::Class(Flash::Finish(sword, color)), pos);
                } else {
                    self.show(FxKind::Finish, pos);
                }
                if matches!(
                    sword,
                    SwordId::DuasIrmas | SwordId::CaminhoLongo | SwordId::MaosVazias
                ) {
                    self.show(FxKind::Flourish { sword }, pos);
                }
                self.show(FxKind::Word(moves::finisher(sword)), pos);
                if sword == SwordId::QuebraMuro {
                    let radius = WALL_RADIUS;
                    self.show(FxKind::Quake { radius }, pos);
                }
                self.frozen = FINISH_STOP;
                self.shake = SHAKE;
            }
            Event::Trick { pos, .. } | Event::Beast { pos, .. } => self.show(FxKind::Dust, pos),
            Event::Caught { pos } => self.show(FxKind::Catch, pos),
            Event::Landed { pos, radius } => {
                self.show(FxKind::Quake { radius }, pos);
                self.show(FxKind::Dust, pos);
                self.shake = SHAKE;
            }
            Event::Returned { pos } => {
                self.show(FxKind::Spark, pos);
                self.show(FxKind::Word("Devolvido!"), player);
                self.frozen = HEAVY_STOP;
            }
            Event::ShotBroken { pos } => self.show(FxKind::Spark, pos),
            Event::PoolBroken { pos } => self.show(splash(16.0, LIFE), pos),
            Event::Emerged { pos, radius } => {
                let hers = self.world.boss.as_ref();
                let hers = hers.is_some_and(|b| b.kind == EnemyKind::Murasaki);
                if hers {
                    self.show(FxKind::Hole, pos);
                    self.show(FxKind::Dust, pos);
                }
                self.show(splash(radius, if hers { VIOLET } else { LIFE }), pos);
                self.shake = SHAKE;
            }
            Event::Drank { pos, amount } if amount > 0 => {
                self.show(FxKind::Heal { amount }, pos);
            }
            Event::Healed { amount } => self.show(FxKind::Heal { amount }, player),
            Event::Echo {
                id,
                pos,
                amount,
                echo,
            } => {
                self.show(FxKind::Echo { amount, echo }, pos);
                self.flash.insert(id, 2);
            }
            Event::SoulReady(sword) => {
                let word = match sword {
                    SwordId::VentoRaso => "Vento!",
                    SwordId::LuaPartida => "Lua cheia!",
                    SwordId::EspinhoDaRainha => "Em flor!",
                    SwordId::Juramento => "Juramento!",
                    SwordId::UltimaGota => "Sangue!",
                    SwordId::Presa => "Veneno!",
                    SwordId::CaminhoLongo => "Ritmo!",
                    SwordId::MaosVazias => "Em brasa!",
                    _ => return,
                };
                self.show(FxKind::Word(word), player);
            }
            Event::Scorched { .. } => self.show(FxKind::Spark, player),
            Event::Crashed { pos } => {
                self.show(FxKind::Dust, pos);
                self.shake = SHAKE;
            }
            Event::Endured { .. } => {
                self.show(FxKind::Spark, player);
                self.show(FxKind::Word("Firme!"), player);
                self.frozen = HIT_STOP;
            }
            Event::Blast { pos, radius } => {
                let color = if fiery(radius) {
                    crate::aura::tinted(hud::ORANGE, class_fx::cast(&self.world.player))
                } else {
                    class_fx::realm_color(self.world.player.realm_of(SwordId::VelaDeOsso), VIOLET)
                };
                self.show(FxKind::Class(Flash::Blast(radius, color)), pos);
            }
            Event::Skill(SkillId::TiroRecuado) => self.show(FxKind::Dust, player),
            Event::ShadowVanished { pos } | Event::ShadowAppeared { pos } => {
                let color = crate::aura::tinted(VIOLET, class_fx::cast(&self.world.player));
                self.show(FxKind::Class(Flash::Smoke(color)), pos);
            }
            Event::RainMarked { pos, radius } => {
                if !self.fx.iter().any(|f| f.age == 0 && f.pos == pos && matches!(f.kind, FxKind::Class(Flash::Rain(..)))) {
                    let color = crate::aura::tinted(hud::GOLD, class_fx::cast(&self.world.player));
                    self.show(FxKind::Class(Flash::Rain(radius, color)), pos);
                }
            }
            Event::RainPulse { pos, radius } => {
                let color = self.fx.iter().rev().find_map(|f| match f.kind {
                    FxKind::Class(Flash::Rain(_, color)) if f.pos == pos => Some(color),
                    _ => None,
                }).unwrap_or(hud::GOLD);
                self.show(FxKind::Class(Flash::Arrows(radius, color)), pos);
            }
            Event::Swung(Move::Skill(skill @ SkillId::PrisaoDeGelo)) => {
                let p = &self.world.player;
                if let laminas_core::player::Action::Attack(a) = &p.action
                    && a.cast.form() != Some(ModId::Pavio)
                {
                    let (dir, effect, grow) = (p.facing.vec(), a.cast.effect(), a.grow());
                    self.show(FxKind::Blast { skill, dir, effect, grow }, player);
                }
            }
            Event::Shoved { pos } => self.show(FxKind::Dust, pos),
            Event::Burst { pos, stitches } => {
                self.show(FxKind::Burst { stitches }, pos);
                self.shake = SHAKE;
            }
            Event::RampartRaised { pos } => self.show(FxKind::Dust, pos),
            Event::RampartBroken { pos } => {
                self.show(FxKind::Rubble, pos);
                self.show(FxKind::Dust, pos);
                self.shake = SHAKE;
            }
            Event::Smashed { pos } => {
                self.show(FxKind::Quake { radius: 24.0 }, pos);
                self.show(FxKind::Word("Esmagou!"), pos);
                self.shake = SHAKE;
            }
            Event::EnemyDefeated { pos, .. } => self.show(FxKind::Dust, pos),
            Event::PostureBroken { pos } => self.show(FxKind::Word("Quebrou!"), pos),
            Event::EnemyBlocked { pos } => {
                self.show(FxKind::Spark, pos);
                self.show(FxKind::Word("Defendeu"), pos);
            }
            Event::Dodged => match self.world.player.sword() {
                Some(SwordId::UltimaGota) => self.show(splash(9.0, LIFE), player),
                // Estas não tocam o chão.
                Some(SwordId::LuaPartida | SwordId::EspinhoDaRainha | SwordId::Presa) => {}
                _ => self.show(FxKind::Dust, player),
            },
            Event::Blocked => {
                self.show(FxKind::Spark, player);
                self.frozen = HIT_STOP;
            }
            Event::Parried => {
                self.show(FxKind::Spark, player);
                self.show(FxKind::Word("Aparou!"), player);
                self.frozen = HEAVY_STOP;
            }
            Event::PlayerHurt { .. } => self.frozen = HIT_STOP,
            Event::LevelUp(level) => {
                self.toast(format!("Nível {level}! Gaste o ponto na aba Status"));
                self.save_due = true;
            }
            Event::SwordLevel { id, level } => {
                let name = self.sword_name(id);
                let text = if self.world.player.mastered(id) {
                    format!("{name} dominada! {} é sua", texts.sword(id).technique)
                } else {
                    format!("{name} subiu ao nível {level}")
                };
                self.toast(text);
            }
            Event::SwordFound(id) => {
                let name = self.sword_name(id);
                self.toast(format!("Você encontrou {name}"));
                self.save_due = true;
            }
            Event::Rested => {
                self.toast("Você descansou. Os monstros voltaram");
                self.save_due = true;
                let trips = self.world.fire_trips();
                if !trips.is_empty() {
                    self.moment = Some(Moment::Fire(trips));
                }
            }
            Event::FireLit(n) => {
                self.toast(format!("Fogueira acesa: {}", fire_name(n)));
                self.save_due = true;
            }
            Event::Rode(n) => {
                self.reveals.clear();
                self.chime = None;
                self.fx.clear();
                self.flash.clear();
                self.veil = VEIL;
                self.toast(fire_trip_name(n));
                self.save_due = true;
            }
            Event::Respawned => {
                self.fx.clear();
                self.flash.clear();
            }
            Event::Talk(0) if self.world.player.owned.is_empty() => {
                self.moment = Some(Moment::Offer);
            }
            Event::Talk(0) => self.moment = Some(Moment::Workshop),
            Event::Talk(who) => {
                self.moment = Some(Moment::Say(texts.speech(who, self.talks).into()));
                self.talks += 1;
            }
            Event::ChestClosed => self.moment = Some(Moment::Say(texts.chest_closed.clone())),
            Event::StoneRefused => self.moment = Some(Moment::Say(texts.stone_refused.clone())),
            Event::DenClosed => self.moment = Some(Moment::Say(texts.den_closed.clone())),
            Event::DenOpened => {
                self.toast("O campeão caiu. O baú do covil se abriu");
                self.save_due = true;
            }
            Event::DenLooted => {
                let area = self.world.place.area_level().is_some();
                let text = if area { &texts.lair_looted } else { &texts.den_looted };
                self.toast(text.clone());
                self.save_due = true;
            }
            Event::Entered(place) => {
                self.reveals.clear();self.chime=None;
                self.fx.clear();
                self.flash.clear();
                self.veil = VEIL;
                self.toast(place_banner(place));
                self.save_due = true;
            }
            Event::Checkpoint => {
                let boss = self.world.boss_ahead();
                let level = boss.map(|kind| self.world.fight_level(kind));
                self.toast(match level {
                    Some(level) => format!("Porta do chefe: nível recomendado {level}"),
                    None => "Checkpoint: a porta do chefe".into(),
                });
                self.save_due = true;
            }
            Event::AtTheDoor(boss) => self.moment = Some(Moment::Door(boss)),
            Event::SealTouched(n) => {
                let name = &self
                    .world
                    .data
                    .enemy(EnemyKind::VASSALS[usize::from(n)])
                    .name;
                let text = texts.seal_closed.replace("GUARDA", name);
                self.moment = Some(Moment::Say(text));
            }
            Event::SealBroken { kind } => {
                let name = &self.world.data.enemy(kind).name;
                self.toast(format!("{name} caiu. A grade se abriu"));
                self.save_due = true;
            }
            Event::TrialWave(n) => {
                let prize = self.world.trial.as_ref().map(|t| t.prize);
                let waves = prize.map_or(0, |prize| Trial::waves(prize).len());
                self.toast(format!("Provação da espada: onda {} de {waves}", n + 1));
            }
            Event::TrialLost => self.toast("Você se afastou. A espada continua lá"),
            Event::NotToday { pos } => {
                self.save_due = true;
                self.show(FxKind::Word("Hoje Não!"), pos);
            }
            Event::Relic { effect, pos } => {
                let kind = match effect {
                    Effect::GhostCut => splash(CUT_REACH, SKY),
                    Effect::Echo => FxKind::Spark,
                    Effect::Ruin => FxKind::Quake { radius: RUIN_REACH },
                    Effect::Harvest | Effect::LastThread | Effect::Bastion => FxKind::Ring,
                    Effect::RedDrop | Effect::LiveStep | Effect::SteelBreath => FxKind::Ring,
                    // Nunca avisa: age o tempo todo.
                    Effect::EtherealBody => FxKind::Ring,
                    Effect::SharpSwap | Effect::ThickHide => FxKind::Spark,
                    Effect::SecondChance => {
                        // Fechar o jogo depois não a devolve.
                        self.save_due = true;
                        FxKind::Word("Segunda Chance!")
                    }
                };
                self.show(kind, pos);
            }
            Event::Sparks { pos } => {
                let radius = SPARKS_REACH;
                self.show(FxKind::Embers { radius }, pos);
            }
            Event::WayOpened(to) => {
                self.toast(format!("Caminho aberto para {}", place_name(to)));
                self.save_due = true;
            }
            Event::PortalSealed(Place::Outskirts) => {
                let boss = &self.world.data.enemy(EnemyKind::Stag).name;
                let text = format!("Falta vencer {boss}, no {}.", place_name(Place::Heart));
                self.moment = Some(Moment::Say(text));
            }
            Event::PortalSealed(to) => {
                let boss = to.warden().map(|boss| self.world.data.enemy(boss));
                let text = texts.portal_sealed.replace("MUNDO", place_name(to));
                let text = text.replace("CHEFE", boss.map_or("", |b| &b.name));
                let from = to.levels().map_or(1, |(from, _)| from);
                self.moment = Some(Moment::Say(text.replace("NIVEL", &from.to_string())));
            }
            Event::Read(n) => {
                self.moment = Some(Moment::Say(texts.signs[usize::from(n)].clone()));
            }
            Event::Prayed(true) => {
                self.toast("Santuário: você ganhou 1 ponto");
                self.save_due = true;
            }
            Event::Prayed(false) => self.moment = Some(Moment::Say(texts.shrine_again.clone())),
            Event::ArenaLocked => {
                self.toast("A saída se fechou");
                // Quem fechar o jogo no meio da luta não perde o que fez até ela.
                self.save_due = true;
            }
            Event::BossPhase(phase) => {
                let who = self.world.boss.as_ref().map(|b| b.kind);
                self.toast(match (who, phase) {
                    (Some(EnemyKind::Akane), 3) => "Começa a chuva carmesim",
                    (Some(EnemyKind::Akane), _) => "O sangue de Akane vira lâmina",
                    (Some(EnemyKind::Murasaki), 3) => "O verde sobe das paredes",
                    (Some(EnemyKind::Murasaki), _) => "Murasaki troca de pele",
                    _ => "Bragar bate no chão com fúria",
                });
            }
            Event::Rematch => {
                let name = match self.world.place {
                    Place::Nest => EnemyKind::Murasaki,
                    Place::Forge => EnemyKind::Bragar,
                    _ => EnemyKind::Akane,
                };
                let name = &self.world.data.enemy(name).name;
                self.toast(format!("{name} atende ao chamado"));
            }
            Event::Treasure(t) => {
                self.save_due = true;
                self.moment = Some(Moment::Chest(t));
            }
            Event::Promoted(rarity) => {
                self.toast(format!(
                    "Fortuna ativada! Grau {}",
                    hud::rarity_name(rarity)
                ));
            }
            Event::Dropped{item,rarity,kept,pos}=>{
                // A peça que fica no save já vale, mesmo se o jogo fechar antes de ela ser pega.
                self.save_due |= kept;
                self.celebrate(rarity);
                // Duas peças podem cair no mesmo ponto: vale a última igual a esta.
                let gear = self.world.drops.iter().rev().find_map(|d| match &d.prize {
                    Prize::Gear(g) if d.pos == pos && (g.item, g.rarity) == (item, rarity) => Some(g),
                    _ => None,
                });
                let level = gear.map_or_else(|| item.realm().map_or(1, Realm::level), |g| g.level);
                let origin = gear.and_then(|g| g.origin);
                let ethereal = gear.is_some_and(|g| g.ethereal);
                let trades = gear.is_some_and(Gear::trades_life);
                self.reveals.push(Reveal{item,rarity,level,age:0,origin,ethereal,trades,collected:false,new:false});
            }
            Event::OrbGained { orb, .. } => {
                self.save_due = true;
                let count = self.world.player.orbs.count(orb);
                self.toast(format!("{} (x{count})", self.world.data.orb(orb).name));
            }
            Event::Scrapped { fragments, .. } => {
                self.save_due = true;
                self.toast(format!("Reciclada: +{fragments} fragmentos"));
            }
            Event::Taken {
                gear,
                item,
                rarity,
                new,
            } => self.picked(gear, item, rarity, new),
            Event::BossDefeated => {
                // A tela de vitória é só da primeira vez.
                if self.world.tallies[0].wins <= 1 {
                    self.victory_in = Some(VICTORY_WAIT);
                } else {
                    self.boon_in = VICTORY_WAIT;
                    self.toast("Bragar caiu mais uma vez");
                }
                self.save_due = true;
            }
            // Ela é só mais um chefe: a partida continua.
            Event::AkaneDefeated => {
                self.boon_in = VICTORY_WAIT;
                self.toast("Akane caiu. O Jardim se cala");
                self.toast(texts.swamp_opened.clone());
                self.save_due = true;
            }
            Event::MurasakiDefeated => {
                self.boon_in = VICTORY_WAIT;
                self.toast("Murasaki caiu. O verde começa a secar");
                self.save_due = true;
            }
            Event::Ringed { pos } => {
                // Acima das contas que mostram quantos acertos faltam.
                self.show(
                    FxKind::Word("Bata onde brilha!"),
                    pos - laminas_core::math::vec2(0.0, 24.0),
                );
                self.shake = SHAKE;
            }
            Event::RingBroken { pos } => {
                self.show(FxKind::Ring, pos);
                self.show(FxKind::Word("Soltou!"), pos);
                self.frozen = HEAVY_STOP;
                self.shake = SHAKE;
            }
            Event::Crushed { pos } => {
                self.show(splash(26.0, VIOLET), pos);
                self.shake = SHAKE;
            }
            Event::Spat { pos } | Event::Breathed { pos } => {
                self.show(splash(12.0, VENOM), pos);
            }
            Event::Burrowed { pos } => {
                self.show(FxKind::Hole, pos);
                self.show(FxKind::Dust, pos);
            }
            Event::Cracked { pos } | Event::Swelled { pos } => self.show(FxKind::Dust, pos),
            Event::Surfaced { pos } => self.show(splash(14.0, VENOM), pos),
            Event::Spores { pos } => {
                self.show(splash(38.0, VENOM), pos);
                self.shake = SHAKE;
            }
            Event::Shed { pos } => self.show(FxKind::Ring, pos),
            Event::Poisoned => {
                self.show(FxKind::Word("Envenenado!"), player);
                // Só na primeira vez de cada partida aberta.
                if !std::mem::replace(&mut self.taught, true) {
                    self.toast("Corte uma flor de lótus para limpar o veneno");
                }
            }
            Event::LotusCut { pos } => {
                self.show(splash(16.0, PINK), pos);
                self.show(FxKind::Word("Limpo!"), player);
            }
            Event::VenomBurst { pos, doses } => {
                let radius = 12.0 + f32::from(doses) * 4.0;
                self.show(splash(radius, VENOM), pos);
                if doses >= self.world.player.max_doses() {
                    self.shake = SHAKE;
                }
            }
            Event::Swung(_)
            | Event::Lance { .. }
            | Event::ThornsRose { .. }
            | Event::Drank { .. }
            | Event::Transition { .. }
            | Event::Skill(_)
            | Event::FuseVanished(_)
            | Event::Charged(_)
            | Event::Glint
            | Event::Rooted { .. }
            | Event::Pulled { .. }
            | Event::Thrown { .. }
            | Event::FlaskDrank(_)
            | Event::FlaskFilled(_)
            | Event::FlaskRefused(_)
            | Event::Died => {}
        }
    }
}

#[cfg(test)]
mod tests;
