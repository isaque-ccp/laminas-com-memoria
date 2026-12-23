use laminas_core::data::{ClassId, SwordId};
use serde::Deserialize;

/// Os textos longos do jogo, de `data/texts.ron`.
#[derive(Clone, Debug, Deserialize)]
pub struct Texts {
    pub intro: String,
    pub smith_offer: String,
    pub smith_chosen: String,
    pub smith_later: Vec<String>,
    pub villagers: Vec<Vec<String>>,
    pub chest_closed: String,
    pub stone_refused: String,
    pub victory: String,
    classes: Vec<ClassText>,
    swords: Vec<SwordText>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ClassText {
    id: ClassId,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SwordText {
    id: SwordId,
    pub owner: String,
    pub technique: String,
    pub effect: String,
    pub style: String,
    /// O que a espada guarda durante a luta.
    pub soul: String,
    pub memory: String,
    /// Segunda parte da memória, para quem domina a espada.
    pub secret: String,
}

impl Texts {
    pub fn parse(text: &str) -> Result<Self, String> {
        let texts: Texts = ron::from_str(text).map_err(|e| format!("texts.ron: {e}"))?;
        for id in SwordId::ALL {
            if !texts.swords.iter().any(|s| s.id == id) {
                return Err(format!("texts.ron: falta {id:?}"));
            }
        }
        for id in ClassId::ALL {
            if !texts.classes.iter().any(|c| c.id == id) {
                return Err(format!("texts.ron: falta {id:?}"));
            }
        }
        if texts.smith_later.is_empty()
            || texts.villagers.len() != 2
            || texts.villagers.iter().any(Vec::is_empty)
        {
            return Err("texts.ron: o ferreiro e os dois moradores precisam de falas".into());
        }
        Ok(texts)
    }

    pub fn sword(&self, id: SwordId) -> &SwordText {
        let found = self.swords.iter().find(|s| s.id == id);
        found.expect("conferido na leitura")
    }

    pub fn class(&self, id: ClassId) -> &str {
        let found = self.classes.iter().find(|c| c.id == id);
        &found.expect("conferido na leitura").text
    }

    /// A fala de quem o jogador procurou: 0 é o ferreiro. `turn` faz as falas se revezarem.
    pub fn speech(&self, who: u8, turn: usize) -> &str {
        let lines = match who {
            0 => &self.smith_later,
            n => &self.villagers[usize::from(n - 1) % self.villagers.len()],
        };
        &lines[turn % lines.len()]
    }
}
