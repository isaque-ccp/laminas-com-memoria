use crate::data::{ClassId, SwordId};
use crate::player::Player;
use crate::technique::TechniqueId;

pub const MAX_LEVEL: u32 = 40;
pub const MAX_SWORD_LEVEL: u32 = 5;
/// Custo de cada nível da espada, a partir do primeiro.
const SWORD_COSTS: [u32; 4] = [60, 120, 200, 300];
const HP_PER_LEVEL: f32 = 10.0;
const HP_PER_VIGOR: f32 = 8.0;
const STAMINA_PER_POINT: f32 = 6.0;
/// Limite de acertos seguidos do Ronin e de impactos do Cavaleiro.
pub const MAX_STREAK: u8 = 10;
pub const MAX_IMPACTS: u8 = 3;

/// Experiência para sair do nível, ou `None` no último.
pub fn xp_for_next(level: u32) -> Option<u32> {
    (level < MAX_LEVEL).then(|| (50.0 * (level as f32).powf(1.5)).round() as u32)
}

/// Quantos níveis acima de um inimigo o jogador ainda aprende tudo, e quanto perde em cada um depois.
const LESSON_GAP: u32 = 5;
const LESSON_LOSS: f32 = 0.12;
const LEAST_LESSON: f32 = 0.10;

/// Quanto um inimigo do nível `foe` ensina a quem está no nível `mine`.
pub fn lesson(xp: u32, foe: u32, mine: u32) -> u32 {
    let above = mine.saturating_sub(foe + LESSON_GAP);
    let part = (1.0 - LESSON_LOSS * above as f32).max(LEAST_LESSON);
    (xp as f32 * part).round() as u32
}

/// Experiência para a espada sair do nível, ou `None` se já está dominada.
pub fn sword_xp_for_next(level: u32) -> Option<u32> {
    SWORD_COSTS.get(level as usize - 1).copied()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Strength,
    Vigor,
    Stamina,
}

/// O quanto o jogador já conhece uma espada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwordProgress {
    pub level: u32,
    pub xp: u32,
}

impl Default for SwordProgress {
    fn default() -> Self {
        SwordProgress { level: 1, xp: 0 }
    }
}

/// Soma experiência e gasta o que for preciso em níveis. Devolve quantos subiram.
fn climb(level: &mut u32, xp: &mut u32, gained: u32, cost: fn(u32) -> Option<u32>) -> u32 {
    let before = *level;
    *xp += gained;
    while let Some(needed) = cost(*level) {
        if *xp < needed {
            return *level - before;
        }
        *xp -= needed;
        *level += 1;
    }
    *xp = 0;
    *level - before
}

impl Player {
    /// Devolve quantos níveis subiram. Subir recupera toda a vida.
    pub fn gain_xp(&mut self, xp: u32) -> u32 {
        let gained = climb(&mut self.level, &mut self.xp, xp, xp_for_next);
        if gained > 0 {
            self.points += gained;
            self.max_hp += HP_PER_LEVEL * gained as f32;
            self.hp = self.max_hp;
        }
        gained
    }

    /// Refaz vida e fôlego a partir do nível e dos pontos, ao abrir um jogo salvo.
    pub(crate) fn apply_growth(&mut self) {
        self.max_hp += HP_PER_LEVEL * (self.level - 1) as f32 + HP_PER_VIGOR * self.vigor as f32;
        self.max_stamina += STAMINA_PER_POINT * self.endurance as f32;
    }

    /// Gasta um ponto. Devolve `false` se não houver nenhum.
    pub fn spend_point(&mut self, stat: Stat) -> bool {
        if self.points == 0 {
            return false;
        }
        self.points -= 1;
        match stat {
            Stat::Strength => self.strength += 1,
            Stat::Vigor => {
                self.vigor += 1;
                self.max_hp += HP_PER_VIGOR;
                self.hp += HP_PER_VIGOR;
            }
            Stat::Stamina => {
                self.endurance += 1;
                self.max_stamina += STAMINA_PER_POINT;
            }
        }
        true
    }

    /// Quanto a classe multiplica o dano do próximo golpe.
    pub fn class_mult(&self, heavy: bool) -> f32 {
        match self.class {
            ClassId::Ronin => 1.0 + 0.04 * f32::from(self.streak),
            ClassId::Knight if heavy => 1.0 + 0.35 * f32::from(self.impacts),
            ClassId::Knight => 1.0,
            // Cresce até o máximo, com 20% de vida.
            ClassId::Berserker => 1.0 + 0.6 * ((1.0 - self.hp / self.max_hp) / 0.8).clamp(0.0, 1.0),
        }
    }

    pub fn memory(&self, id: SwordId) -> SwordProgress {
        self.memories[id as usize]
    }

    /// Devolve quantos níveis a espada subiu.
    pub fn gain_sword_xp(&mut self, id: SwordId, xp: u32) -> u32 {
        let memory = &mut self.memories[id as usize];
        climb(&mut memory.level, &mut memory.xp, xp, sword_xp_for_next)
    }

    pub fn mastered(&self, id: SwordId) -> bool {
        self.memory(id).level == MAX_SWORD_LEVEL
    }

    /// Se domina alguma das espadas que têm esta técnica.
    pub fn learned(&self, technique: TechniqueId) -> bool {
        let mut swords = SwordId::ALL.into_iter();
        swords.any(|id| TechniqueId::of(id) == technique && self.mastered(id))
    }

    /// Fixa uma técnica já aprendida, ou volta a usar a da espada na mão com `None`.
    pub fn pin_technique(&mut self, technique: Option<TechniqueId>) -> bool {
        if technique.is_some_and(|t| !self.learned(t)) {
            return false;
        }
        self.pinned = technique;
        true
    }

    pub fn current_technique(&self) -> Option<TechniqueId> {
        self.pinned.or_else(|| self.sword().map(TechniqueId::of))
    }
}
