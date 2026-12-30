use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::lands::Realm;
use laminas_core::loot::CharmKind;
use laminas_core::map::Marker;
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
    /// Ao tocar um portal fechado, com `MUNDO`, `NIVEL` e `CHEFE` no lugar do que ele pede.
    pub portal_sealed: String,
    /// Os avisos de que o portal do Jardim e o do Pântano se abriram.
    pub portal_opened: String,
    pub swamp_opened: String,
    /// Para quem acorda na vila sem ter passado por nenhum portal.
    pub portals_here: String,
    /// Ao tocar o baú de um covil com o campeão de pé, e ao esvaziá-lo.
    pub den_closed: String,
    pub den_looted: String,
    /// O covil de uma área sorteada, que não volta.
    pub lair_looted: String,
    /// O que diz cada placa, na ordem dos números do mapa.
    pub signs: Vec<String>,
    /// Ao voltar a um santuário onde já rezou.
    pub shrine_again: String,
    pub victory: String,
    classes: Vec<ClassText>,
    swords: Vec<SwordText>,
    charms: Vec<CharmText>,
    /// Os conjuntos, na ordem de `Realm::ALL`.
    sets: Vec<SetText>,
    boons: Vec<BoonText>,
    /// Ao tocar uma grade de castelo, com `GUARDA` no lugar do nome do guarda.
    pub seal_closed: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SetText {
    pub name: String,
    /// O que duas e quatro peças do mesmo reino fazem.
    pub two: String,
    pub four: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BoonText {
    kind: Boon,
    pub name: String,
    pub effect: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CharmText {
    kind: CharmKind,
    pub text: String,
    /// Quem costuma deixá-lo.
    pub from: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ClassText {
    id: ClassId,
    /// O nome da regra da classe.
    pub rule: String,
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
        for kind in CharmKind::ALL {
            if !texts.charms.iter().any(|c| c.kind == kind) {
                return Err(format!("texts.ron: falta {kind:?}"));
            }
        }
        for kind in Boon::ALL {
            if !texts.boons.iter().any(|b| b.kind == kind) {
                return Err(format!("texts.ron: falta {kind:?}"));
            }
        }
        if texts.sets.len() != Realm::ALL.len() {
            return Err(format!("texts.ron: são {} conjuntos", Realm::ALL.len()));
        }
        if texts.smith_later.is_empty()
            || texts.villagers.len() != 2
            || texts.villagers.iter().any(Vec::is_empty)
        {
            return Err("texts.ron: o ferreiro e os dois moradores precisam de falas".into());
        }
        if texts.signs.len() != Marker::SIGNS {
            return Err(format!("texts.ron: são {} placas", Marker::SIGNS));
        }
        Ok(texts)
    }

    pub fn sword(&self, id: SwordId) -> &SwordText {
        let found = self.swords.iter().find(|s| s.id == id);
        found.expect("conferido na leitura")
    }

    pub fn charm(&self, kind: CharmKind) -> &CharmText {
        let found = self.charms.iter().find(|c| c.kind == kind);
        found.expect("conferido na leitura")
    }

    pub fn set(&self, realm: Realm) -> &SetText {
        &self.sets[realm as usize]
    }

    pub fn boon(&self, kind: Boon) -> &BoonText {
        let found = self.boons.iter().find(|b| b.kind == kind);
        found.expect("conferido na leitura")
    }

    pub fn class(&self, id: ClassId) -> &ClassText {
        let found = self.classes.iter().find(|c| c.id == id);
        found.expect("conferido na leitura")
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
