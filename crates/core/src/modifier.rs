use serde::{Deserialize, Serialize};

use crate::skill::SkillId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModId {
    Leque,
    Retorno,
    Pavio,
    Brasa,
    Peconha,
    Sangria,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKind {
    Form,
    Effect,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ModDef {
    pub id: ModId,
    pub name: String,
    pub gain: String,
    pub price: String,
}

impl ModId {
    pub const ALL: [Self; 6] = [
        Self::Leque,
        Self::Retorno,
        Self::Pavio,
        Self::Brasa,
        Self::Peconha,
        Self::Sangria,
    ];

    pub fn kind(self) -> ModKind {
        match self {
            Self::Leque | Self::Retorno | Self::Pavio => ModKind::Form,
            Self::Brasa | Self::Peconha | Self::Sangria => ModKind::Effect,
        }
    }

    pub fn fits(self, skill: SkillId) -> bool {
        use SkillId::*;
        match self {
            Self::Leque => matches!(skill, Risco | LaminaRubra | Crescente),
            Self::Retorno => matches!(skill, Risco | LaminaRubra | MareRubra),
            Self::Pavio => matches!(skill, Roda | Badalada | Desafio | Machadada),
            Self::Brasa | Self::Peconha | Self::Sangria => true,
        }
    }
}
