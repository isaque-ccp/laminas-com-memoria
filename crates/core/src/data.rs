use std::fmt::Debug;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum SwordKind {
    Katana,
    Greatsword,
    Rapier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SwordId {
    VentoRaso,
    QuebraMuro,
    Agulha,
    LuaPartida,
    EspinhoDaRainha,
    Juramento,
}

impl SwordId {
    /// As que o ferreiro oferece.
    pub const STARTERS: [SwordId; 3] = [SwordId::VentoRaso, SwordId::QuebraMuro, SwordId::Agulha];

    pub const ALL: [SwordId; 6] = [
        SwordId::VentoRaso,
        SwordId::QuebraMuro,
        SwordId::Agulha,
        SwordId::LuaPartida,
        SwordId::EspinhoDaRainha,
        SwordId::Juramento,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ClassId {
    Ronin,
    Knight,
    Berserker,
}

impl ClassId {
    pub const ALL: [ClassId; 3] = [ClassId::Ronin, ClassId::Knight, ClassId::Berserker];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum EnemyKind {
    Slime,
    Wolf,
    Skeleton,
    Duelist,
    Bragar,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 5] = [
        EnemyKind::Slime,
        EnemyKind::Wolf,
        EnemyKind::Skeleton,
        EnemyKind::Duelist,
        EnemyKind::Bragar,
    ];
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
}

#[derive(Clone, Debug, Deserialize)]
pub struct EnemyDef {
    pub kind: EnemyKind,
    pub name: String,
    pub hp: f32,
    pub damage: f32,
    pub posture: f32,
    pub xp: u32,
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
    /// Se rodeia o jogador entre os botes, um por vez.
    #[serde(default)]
    pub circles: bool,
    /// O ataque especial. Os de Bragar ficam em `BossDef`.
    #[serde(default)]
    pub trick: Option<TrickDef>,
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
    pub rest_s: [f32; 2],
}

/// Os números do jogo, com exatamente uma entrada para cada espada, classe e inimigo.
#[derive(Clone, Debug)]
pub struct GameData {
    swords: Vec<SwordDef>,
    classes: Vec<ClassDef>,
    enemies: Vec<EnemyDef>,
    pub boss: BossDef,
}

impl GameData {
    pub fn parse(swords: &str, classes: &str, enemies: &str, boss: &str) -> Result<Self, String> {
        Ok(GameData {
            swords: read_table("swords.ron", swords, &SwordId::ALL, |s: &SwordDef| s.id)?,
            classes: read_table("classes.ron", classes, &ClassId::ALL, |c: &ClassDef| c.id)?,
            enemies: read_table("enemies.ron", enemies, &EnemyKind::ALL, |e: &EnemyDef| {
                e.kind
            })?,
            boss: ron::from_str(boss).map_err(|e| format!("boss.ron: {e}"))?,
        })
    }

    pub fn sword(&self, id: SwordId) -> &SwordDef {
        &self.swords[id as usize]
    }

    pub fn class(&self, id: ClassId) -> &ClassDef {
        &self.classes[id as usize]
    }

    pub fn enemy(&self, kind: EnemyKind) -> &EnemyDef {
        &self.enemies[kind as usize]
    }
}

/// Lê uma tabela e a devolve na ordem de `ids`, para que o identificador sirva de índice.
fn read_table<T, I>(file: &str, text: &str, ids: &[I], id_of: fn(&T) -> I) -> Result<Vec<T>, String>
where
    T: DeserializeOwned,
    I: PartialEq + Debug,
{
    let mut rows: Vec<T> = ron::from_str(text).map_err(|e| format!("{file}: {e}"))?;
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
