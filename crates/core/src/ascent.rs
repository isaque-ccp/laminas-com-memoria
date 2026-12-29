//! As ascendências: duas por classe, com quatro ramos de uma casa pequena e uma notável. Cada chefe
//! vencido dá dois pontos. O que cada notável faz na luta mora nos arquivos `deeds_*.rs`.

use serde::{Deserialize, Serialize};

use crate::data::ClassId;
use crate::gear::AffixKind;
use crate::player::Player;
use crate::world::{Flags, World};

pub const POINTS_PER_BOSS: u32 = 2;
/// Fragmentos para trocar de ascendência.
pub const CHANGE_PRICE: u32 = 100;
pub const BRANCHES: usize = 4;
/// Casas de um ramo: a pequena e a notável.
pub const DEPTH: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ascent {
    Duelist,
    Wanderer,
    Bulwark,
    Paladin,
    Bloodletter,
    Colossus,
    Venomer,
    Shade,
    Sharpshooter,
    Hunter,
    Pyromancer,
    Arcanist,
    KiMaster,
    IronFist,
}

impl Ascent {
    pub const ALL: [Ascent; 14] = [
        Ascent::Duelist,
        Ascent::Wanderer,
        Ascent::Bulwark,
        Ascent::Paladin,
        Ascent::Bloodletter,
        Ascent::Colossus,
        Ascent::Venomer,
        Ascent::Shade,
        Ascent::Sharpshooter,
        Ascent::Hunter,
        Ascent::Pyromancer,
        Ascent::Arcanist,
        Ascent::KiMaster,
        Ascent::IronFist,
    ];

    /// As duas de uma classe.
    pub fn of(class: ClassId) -> [Ascent; 2] {
        use Ascent::*;
        match class {
            ClassId::Ronin => [Duelist, Wanderer],
            ClassId::Knight => [Bulwark, Paladin],
            ClassId::Berserker => [Bloodletter, Colossus],
            ClassId::Assassin => [Venomer, Shade],
            ClassId::Archer => [Sharpshooter, Hunter],
            ClassId::Mage => [Pyromancer, Arcanist],
            ClassId::Monk => [KiMaster, IronFist],
        }
    }

    pub fn class(self) -> ClassId {
        let mine = |class: &ClassId| Ascent::of(*class).contains(&self);
        let found = ClassId::ALL.into_iter().find(mine);
        found.expect("toda ascendência é de uma classe")
    }
}

/// As notáveis, na ordem do desenho: quatro de cada ascendência, na ordem dos ramos dela.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Deed {
    EndlessBlade,
    FirstCut,
    Riposte,
    Calm,
    LiveSwap,
    TwoMemories,
    PassingCut,
    FirmStep,
    ShutDoor,
    HeldWeight,
    SteelThorns,
    LivingStone,
    ReturningLight,
    Vigil,
    Judgment,
    Mantle,
    RedFury,
    Feast,
    OpenWound,
    NotToday,
    Earthquake,
    BoneBreaker,
    Unshakable,
    Giant,
    DoubleDose,
    DirtyBlade,
    Contagion,
    ColdHand,
    MercyBlow,
    Traceless,
    EmptyStep,
    EndOfTheLine,
    FarEye,
    StillTarget,
    HardTip,
    HuntersBreath,
    MarkedPrey,
    Trail,
    OldWound,
    Gather,
    Combustion,
    LivingFire,
    FertileEmber,
    AshSkin,
    ArcaneEcho,
    Spring,
    FourthWord,
    ArcaneVeil,
    LitKi,
    Center,
    GatheringWind,
    Breathe,
    ClosedBody,
    FullFist,
    Wave,
    BoneAndWill,
}

impl Deed {
    pub const ALL: [Deed; 56] = {
        use Deed::*;
        [
            EndlessBlade, FirstCut, Riposte, Calm, LiveSwap, TwoMemories, PassingCut, FirmStep,
            ShutDoor, HeldWeight, SteelThorns, LivingStone, ReturningLight, Vigil, Judgment,
            Mantle, RedFury, Feast, OpenWound, NotToday, Earthquake, BoneBreaker, Unshakable,
            Giant, DoubleDose, DirtyBlade, Contagion, ColdHand, MercyBlow, Traceless, EmptyStep,
            EndOfTheLine, FarEye, StillTarget, HardTip, HuntersBreath, MarkedPrey, Trail,
            OldWound, Gather, Combustion, LivingFire, FertileEmber, AshSkin, ArcaneEcho, Spring,
            FourthWord, ArcaneVeil, LitKi, Center, GatheringWind, Breathe, ClosedBody, FullFist,
            Wave, BoneAndWill,
        ]
    };
}

/// Um ramo: o status da casa pequena e a notável no fim dele.
#[derive(Clone, Debug, Deserialize)]
pub struct Branch {
    pub stat: AffixKind,
    pub deed: Deed,
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AscentDef {
    pub kind: Ascent,
    pub class: ClassId,
    pub name: String,
    pub text: String,
    pub branches: [Branch; BRANCHES],
}

/// Lê `ascents.ron` e devolve na ordem de `Ascent::ALL`.
pub(crate) fn parse(text: &str) -> Result<Vec<AscentDef>, String> {
    let file = "ascents.ron";
    let mut rows: Vec<AscentDef> = ron::from_str(text).map_err(|e| format!("{file}: {e}"))?;
    rows.sort_by_key(|def| def.kind as usize);
    let all = rows.iter().map(|def| def.kind).eq(Ascent::ALL);
    let deeds = rows.iter().flat_map(|def| def.branches.iter().map(|b| b.deed));
    let classes = rows.iter().all(|def| def.class == def.kind.class());
    if all && classes && deeds.eq(Deed::ALL) {
        Ok(rows)
    } else {
        Err(format!("{file}: ascendência, classe ou notável fora do lugar"))
    }
}

/// Os pontos que os chefes já vencidos deram.
pub(crate) fn earned(flags: &Flags) -> u32 {
    let beaten = [flags.bragar, flags.akane, flags.murasaki];
    POINTS_PER_BOSS * beaten.into_iter().filter(|b| *b).count() as u32
}

impl Player {
    /// Quantas casas do ramo são do jogador: 0, só a pequena (1) ou as duas (2).
    pub fn branch_depth(&self, branch: usize) -> u8 {
        self.branches.get(branch).copied().unwrap_or(0)
    }

    /// Se a notável está valendo.
    pub fn deed(&self, deed: Deed) -> bool {
        self.bonus.deed(deed)
    }

    /// As casas de ascendência pegas.
    pub(crate) fn deeds_spent(&self) -> u32 {
        self.branches.iter().map(|&n| u32::from(n)).sum()
    }
}

impl World {
    /// Fica com uma das duas ascendências da classe. Só com pontos na mão, e uma vez.
    pub fn choose_ascent(&mut self, ascent: Ascent) -> bool {
        let p = &mut self.player;
        let fits = p.ascent.is_none() && p.ascent_points > 0 && ascent.class() == p.class;
        if fits {
            p.ascent = Some(ascent);
        }
        fits
    }

    /// Pega a próxima casa do ramo: a pequena e depois a notável.
    pub fn take_deed(&mut self, branch: usize) -> bool {
        let p = &mut self.player;
        let room = branch < BRANCHES && p.branch_depth(branch) < DEPTH;
        if p.ascent.is_none() || p.ascent_points == 0 || !room {
            return false;
        }
        p.ascent_points -= 1;
        p.branches[branch] += 1;
        p.dress(&self.data);
        true
    }

    /// Desfaz a escolha: os pontos voltam, por `CHANGE_PRICE` fragmentos.
    pub fn change_ascent(&mut self) -> bool {
        let p = &mut self.player;
        if p.ascent.is_none() || p.workshop.fragments < CHANGE_PRICE {
            return false;
        }
        p.workshop.fragments -= CHANGE_PRICE;
        p.ascent_points += p.deeds_spent();
        p.branches = [0; BRANCHES];
        p.ascent = None;
        p.deeds_b = Default::default();
        p.dress(&self.data);
        true
    }

    /// Refaz os pontos a partir dos chefes vencidos e das casas pegas.
    pub(crate) fn settle_ascent(&mut self) {
        let spent = self.player.deeds_spent();
        self.player.ascent_points = earned(&self.flags).saturating_sub(spent);
    }
}
