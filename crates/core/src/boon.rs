//! Os bônus dos chefes: cada um que cai oferece três, e o jogador fica com um.

use serde::{Deserialize, Serialize};

use crate::data::EnemyKind;
use crate::gear::AffixKind;
use crate::loot::Bonus;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Boon {
    /// De Bragar: menos dano recebido, mais dano ou mais fôlego.
    IronSkin,
    AnvilArm,
    BellowsBreath,
    /// De Akane: mais vida, vida por inimigo derrotado ou por esquiva perfeita.
    ThickBlood,
    QuietThirst,
    RedVeil,
    /// De Murasaki: esquiva mais barata, mais dano na postura ou mais sorte.
    NewSkin,
    PatientFang,
    GoldenScale,
}

impl Boon {
    pub const ALL: [Boon; 9] = [
        Boon::IronSkin,
        Boon::AnvilArm,
        Boon::BellowsBreath,
        Boon::ThickBlood,
        Boon::QuietThirst,
        Boon::RedVeil,
        Boon::NewSkin,
        Boon::PatientFang,
        Boon::GoldenScale,
    ];

    /// Os três que um chefe oferece.
    pub fn offered(boss: EnemyKind) -> &'static [Boon] {
        match boss {
            EnemyKind::Bragar => &Boon::ALL[..3],
            EnemyKind::Akane => &Boon::ALL[3..6],
            EnemyKind::Murasaki => &Boon::ALL[6..],
            _ => &[],
        }
    }

    /// Todos são pequenos de propósito: valem menos que um amuleto raro. Aqui fica o que não é
    /// status.
    pub(crate) fn add_to(self, bonus: &mut Bonus) {
        match self {
            Boon::ThickBlood => bonus.hp += 15.0,
            Boon::QuietThirst => bonus.thirst += 2.0,
            Boon::RedVeil => bonus.veil += 4.0,
            Boon::IronSkin
            | Boon::AnvilArm
            | Boon::BellowsBreath
            | Boon::NewSkin
            | Boon::PatientFang
            | Boon::GoldenScale => {}
        }
    }

    /// O status que o bônus soma, para os que são status.
    pub(crate) fn stat(self) -> Option<(AffixKind, f32)> {
        Some(match self {
            Boon::IronSkin => (AffixKind::Guard, 0.05),
            Boon::AnvilArm => (AffixKind::Edge, 0.04),
            Boon::BellowsBreath => (AffixKind::Breath, 10.0),
            Boon::NewSkin => (AffixKind::Light, 0.08),
            Boon::PatientFang => (AffixKind::Weight, 0.12),
            Boon::GoldenScale => (AffixKind::Luck, 0.25),
            Boon::ThickBlood | Boon::QuietThirst | Boon::RedVeil => return None,
        })
    }
}

impl World {
    /// O chefe vencido cujo bônus o jogador ainda não escolheu.
    pub fn owed_boon(&self) -> Option<EnemyKind> {
        let beaten = [
            (self.flags.bragar, EnemyKind::Bragar),
            (self.flags.akane, EnemyKind::Akane),
            (self.flags.murasaki, EnemyKind::Murasaki),
        ];
        let taken = |boss| {
            let mut offer = Boon::offered(boss).iter();
            offer.any(|b| self.player.boons.contains(b))
        };
        let mut owed = beaten.into_iter().filter(|(down, _)| *down);
        owed.find(|(_, boss)| !taken(*boss)).map(|(_, boss)| boss)
    }

    /// Fica com um bônus. Só vale um dos que estão sendo oferecidos agora.
    pub fn choose_boon(&mut self, boon: Boon) -> bool {
        let owed = self.owed_boon();
        let fits = owed.is_some_and(|boss| Boon::offered(boss).contains(&boon));
        if fits {
            self.player.boons.push(boon);
            self.player.dress(&self.data);
        }
        fits
    }
}
