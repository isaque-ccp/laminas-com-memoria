use std::fmt::Debug;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::ascent::{Ascent, AscentDef};
use crate::enemy::Enemy;
use crate::gear::{
    AffixKind, CURSE_REACH, Effect, MAX_AFFIX_VALUE, Side, Slot, Spot, WEAPON_WORTH,
};
use crate::lands::Realm;
use crate::loot::{CharmKind, LootDef, Rarity};
use crate::modifier::{ModDef, ModId};
use crate::orb::{OrbDef, OrbKind};
pub use crate::skill::SkillBook;
use crate::skill::{SkillDef, SkillId};
use crate::tree::Tree;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum SwordKind {
    Katana,
    Greatsword,
    Rapier,
    Lance,
    Daggers,
    Bow,
    Staff,
    /// O bastão do Monge.
    Pole,
    Fists,
}

impl SwordKind {
    /// Se o bloqueio vale enquanto o botão está apertado. As outras aparam no instante certo.
    pub fn holds_guard(self) -> bool {
        use SwordKind::*;
        matches!(self, Greatsword | Lance | Pole | Staff)
    }

    /// Se os golpes dela são disparos, e não cortes.
    pub fn shoots(self) -> bool {
        matches!(self, SwordKind::Bow | SwordKind::Staff)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SwordId {
    VentoRaso,
    QuebraMuro,
    Agulha,
    LuaPartida,
    EspinhoDaRainha,
    Juramento,
    UltimaGota,
    Presa,
    /// As outras armas da Forja, do Sangue e do Veneno, que podem cair em todo lugar.
    FioDaForja,
    Aticador,
    LancaDoPortao,
    Podadeira,
    FerraoRubro,
    HasteCarmesim,
    LinguaBifida,
    Mandibula,
    CaudaLonga,
    /// As armas do viajante. Cada peça guarda o tema sorteado.
    DuasIrmas,
    FimDeTarde,
    VelaDeOsso,
    CaminhoLongo,
    MaosVazias,
}

impl SwordId {
    /// As que o ferreiro oferece.
    pub const STARTERS: [SwordId; 3] = [SwordId::VentoRaso, SwordId::QuebraMuro, SwordId::Agulha];

    pub const ALL: [SwordId; 22] = [
        SwordId::VentoRaso,
        SwordId::QuebraMuro,
        SwordId::Agulha,
        SwordId::LuaPartida,
        SwordId::EspinhoDaRainha,
        SwordId::Juramento,
        SwordId::UltimaGota,
        SwordId::Presa,
        SwordId::FioDaForja,
        SwordId::Aticador,
        SwordId::LancaDoPortao,
        SwordId::Podadeira,
        SwordId::FerraoRubro,
        SwordId::HasteCarmesim,
        SwordId::LinguaBifida,
        SwordId::Mandibula,
        SwordId::CaudaLonga,
        SwordId::DuasIrmas,
        SwordId::FimDeTarde,
        SwordId::VelaDeOsso,
        SwordId::CaminhoLongo,
        SwordId::MaosVazias,
    ];

    /// Se é uma das armas do viajante, que podem ter qualquer tema.
    pub fn traveler(self) -> bool {
        use SwordId::*;
        matches!(
            self,
            DuasIrmas | FimDeTarde | VelaDeOsso | CaminhoLongo | MaosVazias
        )
    }

    /// O reino fixo da arma. As do viajante guardam o tema na peça.
    pub fn realm(self) -> Option<Realm> {
        use SwordId::*;
        match self {
            VentoRaso | QuebraMuro | Agulha | LuaPartida | EspinhoDaRainha => None,
            DuasIrmas | FimDeTarde | VelaDeOsso | CaminhoLongo | MaosVazias => None,
            Juramento | FioDaForja | Aticador | LancaDoPortao => Some(Realm::Forge),
            UltimaGota | Podadeira | FerraoRubro | HasteCarmesim => Some(Realm::Blood),
            Presa | LinguaBifida | Mandibula | CaudaLonga => Some(Realm::Venom),
        }
    }

    /// Se só o chefe do reino a deixa.
    pub fn exclusive(self) -> bool {
        use SwordId::*;
        matches!(self, Juramento | UltimaGota | Presa)
    }

    pub fn of(realm: Realm) -> impl Iterator<Item = SwordId> {
        let all = SwordId::ALL.into_iter();
        all.filter(move |id| id.realm() == Some(realm))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClassId {
    Ronin,
    Knight,
    Berserker,
    Assassin,
    Archer,
    Mage,
    Monk,
}

impl ClassId {
    pub const ALL: [ClassId; 7] = [
        ClassId::Ronin,
        ClassId::Knight,
        ClassId::Berserker,
        ClassId::Assassin,
        ClassId::Archer,
        ClassId::Mage,
        ClassId::Monk,
    ];

    /// As três armas que o ferreiro oferece. A primeira das classes novas é a da classe.
    pub fn starters(self) -> [SwordId; 3] {
        use SwordId::*;
        match self {
            ClassId::Ronin | ClassId::Knight | ClassId::Berserker => SwordId::STARTERS,
            ClassId::Assassin => [DuasIrmas, Agulha, VentoRaso],
            ClassId::Archer => [FimDeTarde, Agulha, VentoRaso],
            ClassId::Mage => [VelaDeOsso, VentoRaso, QuebraMuro],
            ClassId::Monk => [MaosVazias, CaminhoLongo, QuebraMuro],
        }
    }

    /// As famílias dessas três, na mesma ordem. Metade das armas que caem é de uma delas.
    pub fn kinds(self) -> [SwordKind; 3] {
        use SwordKind::*;
        match self {
            ClassId::Ronin | ClassId::Knight | ClassId::Berserker => [Katana, Greatsword, Rapier],
            ClassId::Assassin => [Daggers, Rapier, Katana],
            ClassId::Archer => [Bow, Rapier, Katana],
            ClassId::Mage => [Staff, Katana, Greatsword],
            ClassId::Monk => [Fists, Pole, Greatsword],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum EnemyKind {
    Slime,
    Wolf,
    Skeleton,
    Duelist,
    Bragar,
    /// A Sanguessuga e o Acólito do Jardim Carmesim, e a chefe de lá.
    Leech,
    Acolyte,
    Akane,
    /// Capangas da Fortaleza da Forja e do Ninho de Escamas.
    Guard,
    Scaled,
    /// Os guardas dos castelos, dois para cada chefe, na ordem em que aparecem.
    Warden,
    Bellows,
    Matron,
    HighAcolyte,
    Apothecary,
    Captain,
    /// A Jardineira de Espinhos, que guarda a espada na pedra.
    Gardener,
    /// A Víbora, que espera na água rasa do pântano, e o Sapo de Esporos, que estoura em verde.
    Viper,
    Toad,
    /// A serpente do Ninho de Escamas.
    Murasaki,
    /// O Javali de Musgo, que investe em linha reta, e o Arqueiro de Ossos.
    Boar,
    BoneArcher,
    /// A Lanterna Assombrada flutua e deixa fogo no chão.
    Lantern,
    /// Galhada, o Cervo Antigo, o mini chefe do Coração da Floresta.
    Stag,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 24] = [
        EnemyKind::Slime,
        EnemyKind::Wolf,
        EnemyKind::Skeleton,
        EnemyKind::Duelist,
        EnemyKind::Bragar,
        EnemyKind::Leech,
        EnemyKind::Acolyte,
        EnemyKind::Akane,
        EnemyKind::Guard,
        EnemyKind::Scaled,
        EnemyKind::Warden,
        EnemyKind::Bellows,
        EnemyKind::Matron,
        EnemyKind::HighAcolyte,
        EnemyKind::Apothecary,
        EnemyKind::Captain,
        EnemyKind::Gardener,
        EnemyKind::Viper,
        EnemyKind::Toad,
        EnemyKind::Murasaki,
        EnemyKind::Boar,
        EnemyKind::BoneArcher,
        EnemyKind::Lantern,
        EnemyKind::Stag,
    ];

    /// Os guardas dos castelos. A grade de cada um tem o mesmo número.
    pub const VASSALS: [EnemyKind; 6] = [
        EnemyKind::Warden,
        EnemyKind::Bellows,
        EnemyKind::Matron,
        EnemyKind::HighAcolyte,
        EnemyKind::Apothecary,
        EnemyKind::Captain,
    ];

    /// Chefes esperam na arena deles, e nada os arrasta nem prende.
    pub fn boss(self) -> bool {
        matches!(
            self,
            EnemyKind::Bragar | EnemyKind::Akane | EnemyKind::Murasaki
        )
    }

    /// O número deste guarda de castelo.
    pub fn vassal(self) -> Option<usize> {
        EnemyKind::VASSALS.iter().position(|k| *k == self)
    }

    /// Chefes, guardas de castelo, guardiões de espada e o mini chefe: nada os prende, e o que eles
    /// deixam não se perde.
    pub fn elite(self) -> bool {
        self.boss()
            || self.vassal().is_some()
            || matches!(self, EnemyKind::Duelist | EnemyKind::Gardener | EnemyKind::Stag)
    }

    /// Quem avança em linha reta no especial, com uma lança ou com as presas.
    pub fn thrusts(self) -> bool {
        matches!(
            self,
            EnemyKind::Guard | EnemyKind::Scaled | EnemyKind::Captain | EnemyKind::Viper
        )
    }

    /// Quem ataca de longe e não fere ao encostar.
    pub fn casts(self) -> bool {
        matches!(
            self,
            EnemyKind::Acolyte
                | EnemyKind::HighAcolyte
                | EnemyKind::Apothecary
                | EnemyKind::BoneArcher
                | EnemyKind::Lantern
        )
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct SwordDef {
    pub id: SwordId,
    pub kind: SwordKind,
    pub name: String,
    pub base: f32,
    /// Duração do golpe leve, em segundos.
    pub light_s: f32,
    pub posture: f32,
    /// Alcance em pixels, a partir do centro do personagem.
    pub reach: f32,
    pub guard_s: f32,
    /// Parte do dano que o bloqueio segura, de 0 a 1.
    pub block: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ClassDef {
    pub id: ClassId,
    pub name: String,
    pub base_hp: f32,
    pub mana: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EnemyDef {
    pub kind: EnemyKind,
    pub name: String,
    pub hp: f32,
    pub damage: f32,
    pub posture: f32,
    pub xp: u32,
    /// O nível de quem luta de igual para igual com ele. Muito acima, ele ensina menos.
    pub level: u32,
    /// Raio do corpo, em pixels.
    pub size: f32,
    /// Pixels por segundo.
    pub speed: f32,
    /// Distância em que percebe o jogador.
    pub sight: f32,
    /// Distância em que prepara o ataque.
    pub range: f32,
    pub windup_s: f32,
    pub lunge_s: f32,
    /// Quanto avança durante o ataque.
    pub lunge: f32,
    /// Pausa depois do ataque.
    pub rest_s: f32,
    /// Quantos golpes dá antes da pausa.
    #[serde(default = "one")]
    pub strikes: u32,
    /// Se defende golpes leves enquanto se aproxima.
    #[serde(default)]
    pub blocks_light: bool,
    /// Se o escudo também segura os pesados, e continua erguido durante o aviso.
    #[serde(default)]
    pub shielded: bool,
    /// Se rodeia o jogador entre os botes, um por vez.
    #[serde(default)]
    pub circles: bool,
    /// Distância que tenta manter do jogador, para quem ataca de longe.
    #[serde(default)]
    pub keeps: f32,
    /// Quantos anéis tem o corpo que segue a cabeça.
    #[serde(default)]
    pub coils: usize,
    /// O ataque especial. Os golpes dos chefes ficam em `BossDef`, `AkaneDef` e `MurasakiDef`.
    #[serde(default)]
    pub trick: Option<TrickDef>,
    /// O campeão deste tipo, se algum covil tem um.
    #[serde(default)]
    pub champion: Option<ChampionDef>,
    /// A vida e o dano da versão pequena, que anda em bandos.
    #[serde(default)]
    pub small: Option<(f32, f32)>,
    /// A mira de quem atira trava tanto tempo antes do tiro.
    #[serde(default)]
    pub lock_s: f32,
    /// O salto para trás de quem atira.
    #[serde(default)]
    pub hop: Option<HopDef>,
    /// O fogo que fica no chão.
    #[serde(default)]
    pub blaze: Option<BlazeDef>,
    /// O coice em quem fica nas costas. `range` é a distância em que o prepara.
    #[serde(default)]
    pub kick: Option<TrickDef>,
}

/// O salto para trás: com o jogador a menos de `near`, pula até `far`, e só de novo `every_s` depois.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct HopDef {
    pub near: f32,
    pub far: f32,
    pub hop_s: f32,
    pub every_s: f32,
}

/// Uma área que queima: o aviso, quanto dura, de quanto em quanto fere quem fica, quantas cada um
/// mantém acesas e a parte do dano dele que cada ferida leva.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct BlazeDef {
    pub radius: f32,
    pub warn_s: f32,
    pub burn_s: f32,
    pub every_s: f32,
    pub limit: usize,
    pub power: f32,
}

/// O que muda em um inimigo quando ele é o campeão de um covil. O resto é igual ao dos outros.
#[derive(Clone, Debug, Deserialize)]
pub struct ChampionDef {
    pub name: String,
    pub hp: f32,
    pub damage: f32,
    pub xp: u32,
    pub level: u32,
}

/// Quanto o campeão é maior que os outros, e quanta postura a mais ele tem.
pub const CHAMPION_SIZE: f32 = 1.35;
const CHAMPION_POSTURE: f32 = 2.0;
/// O tamanho dos fracos de um bando, e a parte da postura e da experiência que eles têm.
pub const SMALL_SIZE: f32 = 0.8;
const SMALL_POSTURE: f32 = 0.5;
const SMALL_XP: f32 = 0.25;
/// O líder de um bando é o campeão com esta parte da vida e do dano, e ensina como tantos comuns.
const LEADER_HP: f32 = 0.6;
const LEADER_DAMAGE: f32 = 0.8;
const LEADER_XP: u32 = 2;

impl EnemyDef {
    /// Este inimigo como campeão.
    fn crowned(&self) -> Self {
        let mut def = self.clone();
        if let Some(champion) = &self.champion {
            def.name = champion.name.clone();
            def.hp = champion.hp;
            def.damage = champion.damage;
            def.xp = champion.xp;
            def.level = champion.level;
            def.posture *= CHAMPION_POSTURE;
            def.size *= CHAMPION_SIZE;
        }
        def
    }

    /// Este inimigo como líder de um bando.
    fn leading(&self) -> Self {
        let mut def = self.crowned();
        def.hp = (def.hp * LEADER_HP).round();
        def.damage = (def.damage * LEADER_DAMAGE).round();
        def.xp = self.xp * LEADER_XP;
        def
    }

    /// Este inimigo como um dos fracos de um bando: sem defesa, sem especial e com um golpe só.
    fn shrunk(&self) -> Self {
        let mut def = self.clone();
        if let Some((hp, damage)) = self.small {
            def.hp = hp;
            def.damage = damage;
            def.xp = (self.xp as f32 * SMALL_XP).round() as u32;
            def.posture *= SMALL_POSTURE;
            def.size *= SMALL_SIZE;
            def.strikes = 1;
            def.blocks_light = false;
            def.circles = false;
            def.trick = None;
        }
        def
    }
}

/// O ataque especial de um inimigo comum.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct TrickDef {
    /// Distância em que o prepara.
    pub range: f32,
    pub windup_s: f32,
    pub strike_s: f32,
    /// Até onde alcança, a partir do centro dele, se não for o próprio corpo.
    #[serde(default)]
    pub reach: f32,
}

fn one() -> u32 {
    1
}

/// Os números dos golpes do Mestre Bragar.
#[derive(Clone, Debug, Deserialize)]
pub struct BossDef {
    pub phase_two_at: f32,
    pub slash_windups: [f32; 3],
    pub slash_s: f32,
    pub slash_lunge: f32,
    pub slash_reach: f32,
    pub guard_s: f32,
    pub charge_windup_s: f32,
    pub charge_s: f32,
    pub charge_lunge: f32,
    pub tremor_windup_s: f32,
    pub tremor_radius: f32,
    pub leap_windup_s: f32,
    pub leap_s: f32,
    pub leap_radius: f32,
    pub ember_windup_s: f32,
    pub rest_s: [f32; 2],
}

/// Os números dos golpes de Akane. Cada um está explicado em `akane.ron`.
#[derive(Clone, Debug, Deserialize)]
pub struct AkaneDef {
    pub phase_two_at: f32,
    pub phase_three_at: f32,
    pub back_from: f32,
    pub back_s: f32,
    pub back_speed: f32,
    pub lance_windups: [f32; 3],
    pub lance_s: f32,
    pub lance_power: f32,
    pub lance_fan: f32,
    pub thorns: [u32; 3],
    pub rain_windups: [f32; 3],
    pub rain_circles: u32,
    pub moon_windups: [f32; 3],
    pub moon_lances: u32,
    pub moon_power: f32,
    pub thorns_windup_s: f32,
    pub thorn_delay_s: f32,
    pub thorn_radius: f32,
    pub thorn_spread: f32,
    pub thorn_power: f32,
    pub dive_approach_s: f32,
    pub dive_sink_s: f32,
    pub dive_rise_s: f32,
    pub dive_s: f32,
    pub dive_radius: f32,
    pub drink_s: f32,
    pub drink_reach: f32,
    pub drink_heal: f32,
    pub drink_pools: usize,
    pub drinks: u32,
    pub drink_below: f32,
    pub blade_windups: [f32; 3],
    pub blade_s: f32,
    pub blade_lunge: f32,
    pub blade_reach: f32,
    pub rest_s: [f32; 3],
}

/// Os números dos golpes de Murasaki. Cada um está explicado em `murasaki.ron`.
#[derive(Clone, Debug, Deserialize)]
pub struct MurasakiDef {
    pub phase_two_at: f32,
    pub phase_three_at: f32,
    pub haste: [f32; 3],
    pub glide_s: f32,
    pub glide_at: f32,
    pub bite_range: f32,
    pub bite_windup_s: [f32; 3],
    pub bite_lock_s: f32,
    pub bite_back: f32,
    pub bite_s: f32,
    pub bite_lunge: f32,
    pub bite_stuck_s: [f32; 3],
    pub bite_venom: f32,
    pub spit_windup_s: f32,
    pub spit_delay_s: f32,
    pub spit_globs: [u32; 3],
    pub spit_radius: f32,
    pub spit_spread: f32,
    pub spit_power: f32,
    pub breath_windup_s: f32,
    pub breath_s: f32,
    pub breath_reach: f32,
    pub breath_half: f32,
    pub breath_turn: f32,
    pub tail_windup_s: f32,
    pub tail_s: f32,
    pub tail_coils: usize,
    pub ring_radius: f32,
    pub ring_speed: f32,
    pub ring_s: f32,
    pub hold_s: f32,
    pub ring_hits: u8,
    pub crush_power: f32,
    pub loose_s: f32,
    pub burrow_windup_s: f32,
    pub burrow_in_s: f32,
    pub burrow_rise_s: f32,
    pub burrow_s: f32,
    pub burrow_radius: f32,
    pub shed_s: f32,
    pub skin_coils: usize,
    pub tide: f32,
    pub tide_s: f32,
    pub rest_s: [f32; 3],
}

#[derive(Clone, Debug)]
pub(crate) struct Ranks {
    pub common: EnemyDef,
    pub champion: EnemyDef,
    pub small: EnemyDef,
    pub leader: EnemyDef,
}

#[derive(Deserialize)]
struct Weights {
    hp: f32,
    damage: f32,
    xp: f32,
}

impl Ranks {
    fn at_level(&self, level: u32, curve: &[Weights]) -> Self {
        let adjust = |original: &EnemyDef| {
            let mut def = original.clone();
            let base = &curve[(def.level.clamp(1, 10) - 1) as usize];
            let area = &curve[(level - 1) as usize];
            def.level = level;
            def.hp *= area.hp / base.hp;
            def.damage *= area.damage / base.damage;
            def.xp = (def.xp as f32 * (area.xp / base.xp)).round().max(1.0) as u32;
            def
        };
        Self {
            common: adjust(&self.common),
            champion: adjust(&self.champion),
            small: adjust(&self.small),
            leader: adjust(&self.leader),
        }
    }
}

/// Os números do jogo, com exatamente uma entrada para cada espada, classe e inimigo.
#[derive(Clone, Debug)]
pub struct GameData {
    swords: Vec<SwordDef>,
    classes: Vec<ClassDef>,
    enemies: Vec<Ranks>,
    areas: std::sync::Arc<Vec<Vec<Ranks>>>,
    rematches: Vec<EnemyDef>,
    pub boss: BossDef,
    pub akane: AkaneDef,
    pub murasaki: MurasakiDef,
    pub loot: LootDef,
    pub orbs: Vec<OrbDef>,
    pub skills: SkillBook,
    /// A árvore de passivas.
    pub tree: Tree,
    pub ascents: Vec<AscentDef>,
}

impl GameData {
    #[allow(clippy::too_many_arguments)]
    pub fn parse(
        swords: &str,
        classes: &str,
        enemies: &str,
        boss: &str,
        akane: &str,
        murasaki: &str,
        loot: &str,
        skills: &str,
    ) -> Result<Self, String> {
        let file = "skills.ron";
        let mut skills: SkillBook = ron::from_str(skills).map_err(|e| format!("{file}: {e}"))?;
        skills.skills = in_order(file, skills.skills, &SkillId::ALL, |s| s.id)?;
        skills.mods = in_order(file, skills.mods, &ModId::ALL, |m| m.id)?;
        if skills
            .skills
            .iter()
            .any(|s| !s.power.is_finite() || s.power <= 0.0)
        {
            return Err(format!("{file}: dano inválido"));
        }
        if skills.skills.iter().any(|s| !s.cost.is_finite() || s.cost <= 0.0) {
            return Err(format!("{file}: custo inválido"));
        }
        let file = "loot.ron";
        let mut loot: LootDef = ron::from_str(loot).map_err(|e| format!("{file}: {e}"))?;
        loot.charms = in_order(file, loot.charms, &CharmKind::ALL, |c| c.kind)?;
        loot.drops = in_order(file, loot.drops, &EnemyKind::ALL, |d| d.kind)?;
        loot.affixes = in_order(file, loot.affixes, &AffixKind::ALL, |a| a.kind)?;
        loot.effects = in_order(file, loot.effects, &Effect::ALL, |e| e.kind)?;
        check_rolls(file, &loot)?;
        let orbs = read_table(
            "orbs.ron",
            include_str!("../../../data/orbs.ron"),
            &OrbKind::ALL,
            |o: &OrbDef| o.kind,
        )?;
        for orb in &orbs {
            if orb.name.trim().is_empty() || orb.text.trim().is_empty()
                || orb.price == Some(0) || orb.price.is_none() != (orb.kind == OrbKind::Curse)
            {
                return Err(format!("orbs.ron: nome, texto ou preço inválido em {:?}", orb.kind));
            }
        }
        let enemies = read_table("enemies.ron", enemies, &EnemyKind::ALL, |e: &EnemyDef| {
            e.kind
        })?;
        let tree = crate::tree::parse(include_str!("../../../data/tree.ron"), &loot)?;
        let ascents = crate::ascent::parse(include_str!("../../../data/ascents.ron"))?;
        let fights: Vec<(EnemyKind, u32, f32, f32, u32)> =
            ron::from_str(include_str!("../../../data/rematches.ron"))
                .map_err(|e| format!("rematches.ron: {e}"))?;
        let rematches = fights.into_iter().map(|(kind, level, hp, damage, xp)| EnemyDef {
            level, hp, damage, xp, ..enemies[kind as usize].clone()
        }).collect();
        let enemies: Vec<_> = enemies.into_iter().map(|common| Ranks {
            champion: common.crowned(),
            small: common.shrunk(),
            leader: common.leading(),
            common,
        }).collect();
        let curve: Vec<Weights> = ron::from_str(include_str!("../../../data/areas.ron"))
            .map_err(|e| format!("areas.ron: {e}"))?;
        if curve.len() != 10 || curve.iter().any(|w| {
            [w.hp, w.damage, w.xp].iter().any(|n| !n.is_finite() || *n <= 0.0)
        }) {
            return Err("areas.ron: são dez níveis com pesos positivos".into());
        }
        let areas = (1..=10).map(|level| {
            enemies.iter().map(|ranks| ranks.at_level(level, &curve)).collect()
        }).collect();
        Ok(GameData {
            rematches,
            areas: std::sync::Arc::new(areas),
            enemies,
            swords: read_table("swords.ron", swords, &SwordId::ALL, |s: &SwordDef| s.id)?,
            classes: read_table("classes.ron", classes, &ClassId::ALL, |c: &ClassDef| c.id)?,
            boss: ron::from_str(boss).map_err(|e| format!("boss.ron: {e}"))?,
            akane: ron::from_str(akane).map_err(|e| format!("akane.ron: {e}"))?,
            murasaki: ron::from_str(murasaki).map_err(|e| format!("murasaki.ron: {e}"))?,
            loot,
            orbs,
            skills,
            tree,
            ascents,
        })
    }

    pub fn orb(&self, kind: OrbKind) -> &OrbDef {
        &self.orbs[kind.index()]
    }

    pub fn ascent(&self, ascent: Ascent) -> &AscentDef {
        &self.ascents[ascent as usize]
    }

    pub fn skill(&self, id: SkillId) -> &SkillDef {
        &self.skills.skills[id as usize]
    }

    pub fn modifier(&self, id: ModId) -> &ModDef {
        &self.skills.mods[id as usize]
    }

    pub fn sword(&self, id: SwordId) -> &SwordDef {
        &self.swords[id as usize]
    }

    pub fn class(&self, id: ClassId) -> &ClassDef {
        &self.classes[id as usize]
    }

    pub(crate) fn ranks(&self, kind: EnemyKind, level: Option<u32>) -> &Ranks {
        let table = level.map_or(&self.enemies, |n| &self.areas[(n - 1) as usize]);
        &table[kind as usize]
    }

    pub fn enemy(&self, kind: EnemyKind) -> &EnemyDef {
        &self.enemies[kind as usize].common
    }

    pub fn champion(&self, kind: EnemyKind) -> &EnemyDef {
        &self.enemies[kind as usize].champion
    }

    pub fn small(&self, kind: EnemyKind) -> &EnemyDef {
        &self.enemies[kind as usize].small
    }

    pub fn leader(&self, kind: EnemyKind) -> &EnemyDef {
        &self.enemies[kind as usize].leader
    }

    /// Os números deste inimigo, que são outros se ele for um campeão ou andar em um bando.
    pub fn foe(&self, enemy: &Enemy) -> &EnemyDef {
        if let Some(level) = enemy.rematch
            && let Some(def) = self.rematches.iter().find(|d| d.kind == enemy.kind && d.level == level)
        {
            return def;
        }
        let ranks = self.ranks(enemy.kind, enemy.level);
        match (enemy.den, enemy.horde) {
            (Some(_), _) => &ranks.champion,
            (None, Some(member)) if member.leader => &ranks.leader,
            (None, Some(_)) => &ranks.small,
            (None, None) => &ranks.common,
        }
    }
}

/// Recusa tabelas de status com que o sorteio falharia ou passaria do teto de um grau.
fn check_rolls(file: &str, loot: &LootDef) -> Result<(), String> {
    let blank = |text: &String| text.trim().is_empty();
    if loot.wear.names.iter().flatten().any(blank)
        || loot
            .effects
            .iter()
            .any(|e| blank(&e.name) || blank(&e.text))
        || loot
            .affixes
            .iter()
            .any(|a| blank(&a.name) || blank(&a.text))
        || loot.charms.iter().any(|c| blank(&c.name))
    {
        return Err(format!("{file}: nome ou descrição vazia"));
    }
    // Uma celestial enche metade dos espaços de cada lado; o escudo máximo não conta, porque só a
    // peça etérea o tira.
    let half = Rarity::Celestial.spaces().div_ceil(2);
    let spots = Slot::ALL.into_iter().map(Spot::Slot);
    for spot in spots.chain([Spot::Weapon]) {
        for side in [Side::Force, Side::Way] {
            let fits = loot
                .affixes
                .iter()
                .filter(|a| a.kind != AffixKind::Ward && a.kind.side() == side)
                .filter(|a| a.spots.contains(&spot));
            if fits.count() < half {
                return Err(format!(
                    "{file}: {spot:?} tem menos de {half} status de {side:?}"
                ));
            }
        }
    }
    // O maior valor que uma faixa alcança: o tier VI em uma arma, em décimos.
    let reach = 10.0 * WEAPON_WORTH * CURSE_REACH;
    for def in &loot.affixes {
        let kind = def.kind;
        // Também recusa o que não é número.
        let sound = |&(low, high): &(f32, f32)| low >= 0.1 && low <= high;
        if !def.tiers.iter().all(sound) {
            return Err(format!("{file}: {kind:?} tem faixa vazia ou invertida"));
        }
        if def
            .tiers
            .iter()
            .any(|&(_, high)| high * reach > MAX_AFFIX_VALUE as f32)
        {
            return Err(format!("{file}: {kind:?} tem faixa acima do limite"));
        }
    }
    for (rarity, odds) in Rarity::ALL.into_iter().zip(&loot.odds) {
        if odds.iter().map(|&chance| u64::from(chance)).sum::<u64>() != 100 {
            return Err(format!("{file}: as chances de {rarity:?} não somam 100"));
        }
        let above = &odds[usize::from(rarity.top_tier())..];
        if above.iter().any(|&chance| chance > 0) {
            return Err(format!("{file}: {rarity:?} tem chance acima do teto"));
        }
    }
    Ok(())
}

/// Lê uma tabela e a devolve na ordem de `ids`, para que o identificador sirva de índice.
fn read_table<T, I>(file: &str, text: &str, ids: &[I], id_of: fn(&T) -> I) -> Result<Vec<T>, String>
where
    T: DeserializeOwned,
    I: PartialEq + Debug,
{
    let rows: Vec<T> = ron::from_str(text).map_err(|e| format!("{file}: {e}"))?;
    in_order(file, rows, ids, id_of)
}

fn in_order<T, I>(
    file: &str,
    mut rows: Vec<T>,
    ids: &[I],
    id_of: fn(&T) -> I,
) -> Result<Vec<T>, String>
where
    I: PartialEq + Debug,
{
    let mut ordered = Vec::with_capacity(ids.len());
    for id in ids {
        let at = rows
            .iter()
            .position(|row| id_of(row) == *id)
            .ok_or_else(|| format!("{file}: falta {id:?}"))?;
        ordered.push(rows.swap_remove(at));
        if rows.iter().any(|row| id_of(row) == *id) {
            return Err(format!("{file}: {id:?} aparece mais de uma vez"));
        }
    }
    Ok(ordered)
}
