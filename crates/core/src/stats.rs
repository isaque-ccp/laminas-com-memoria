//! A soma dos status. O que se veste, os pares de conjunto, os bônus dos chefes e a arma na mão
//! entram na mesma `Sheet`, que a luta e as telas leem.

use crate::boon::Boon;
use crate::data::{GameData, SwordId};
use crate::gear::{AffixKind, GearId, Slot};
use crate::lands::Realm;
use crate::loot::{Bonus, PAIR_DAMAGE, PAIR_SHIELD, PAIR_STAMINA};
use crate::pillar;
use crate::player::{MAX_LIGHT, MAX_SHIELD, Player};

/// Os 30 status somados, na medida do combate: 0,13 é 13%. Mana e fôlego são pontos.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sheet([f32; 30]);

impl Sheet {
    /// A soma como está, sem o limite.
    pub fn raw(&self, kind: AffixKind) -> f32 {
        self.0[kind as usize]
    }

    /// A soma que vale, já no limite.
    pub fn get(&self, kind: AffixKind) -> f32 {
        cap(kind).map_or(self.raw(kind), |limit| self.raw(kind).min(limit))
    }

    pub fn add(&mut self, kind: AffixKind, amount: f32) {
        self.0[kind as usize] += amount;
    }
}

/// Só o Dano, para comparar armas sem olhar o resto.
impl From<f32> for Sheet {
    fn from(edge: f32) -> Sheet {
        let mut sheet = Sheet::default();
        sheet.add(AffixKind::Edge, edge);
        sheet
    }
}

/// O maior valor que vale de um status, para os que têm limite.
pub fn cap(kind: AffixKind) -> Option<f32> {
    match kind {
        AffixKind::Guard => Some(MAX_SHIELD),
        AffixKind::FireRes | AffixKind::BloodRes | AffixKind::VenomRes => Some(0.75),
        AffixKind::Keen | AffixKind::Area => Some(0.6),
        AffixKind::Haste => Some(0.5),
        AffixKind::LifeHit => Some(0.04),
        AffixKind::Light => Some(MAX_LIGHT),
        AffixKind::Stride => Some(0.25),
        _ => None,
    }
}

impl Bonus {
    /// O maior valor que vale deste status para quem tem estes pilares.
    pub fn cap(&self, kind: AffixKind) -> Option<f32> {
        pillar::cap_override(self, kind).or_else(|| cap(kind))
    }

    /// A soma bruta já com multiplicadores de pilar, sem parar no limite.
    pub fn raw(&self, kind: AffixKind) -> f32 {
        pillar::scale_stat(self, kind, self.sheet.raw(kind))
    }

    /// O valor que vale deste status neste `Bonus`, respeitando o limite do jogador.
    pub fn get(&self, kind: AffixKind) -> f32 {
        let raw = self.raw(kind);
        self.cap(kind).map_or(raw, |limit| raw.min(limit))
    }
}

/// De onde vem uma parcela de um status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Um status sorteado na peça.
    Affix(GearId),
    /// O poder fixo da peça.
    Power(GearId),
    /// Duas peças do mesmo reino.
    Pair(Realm),
    Boon(Boon),
    /// Todas as casas da árvore juntas.
    Tree,
    /// Os status das casas da ascendência juntos.
    Ascent,
}

impl Player {
    /// Cada parcela do que se veste, dos pares, dos bônus dos chefes, da árvore e da ascendência. A
    /// arma fica de fora, porque muda com a mão.
    pub(crate) fn dressed(&self, data: &GameData, mut add: impl FnMut(Source, AffixKind, f32)) {
        for gear in Slot::ALL.into_iter().filter_map(|s| self.worn(s)) {
            if let Some(kind) = gear.power_stat() {
                add(Source::Power(gear.id), kind, gear.power(&data.loot));
            }
            for a in &gear.affixes {
                if a.kind == AffixKind::Ward && !gear.ethereal {
                    continue;
                }
                add(Source::Affix(gear.id), a.kind, a.amount());
            }
        }
        for (realm, kind, amount) in [
            (Realm::Forge, AffixKind::Guard, PAIR_SHIELD),
            (Realm::Blood, AffixKind::Edge, PAIR_DAMAGE),
            (Realm::Venom, AffixKind::Breath, PAIR_STAMINA),
        ] {
            if self.set(realm) >= 2 {
                add(Source::Pair(realm), kind, amount);
            }
        }
        for &boon in &self.boons {
            if let Some((kind, amount)) = boon.stat() {
                add(Source::Boon(boon), kind, amount);
            }
        }
        let mut tree = Sheet::default();
        for &id in &self.tree {
            let node = data.tree.node(id);
            for &(kind, amount) in &node.stats {
                tree.add(kind, amount);
            }
            if let Some(p) = node.pillar {
                pillar::add_tree_stats(p, &mut tree);
            }
        }
        let mut ascent = Sheet::default();
        if let Some(mine) = self.ascent {
            for (branch, taken) in data.ascent(mine).branches.iter().zip(self.branches) {
                if taken > 0 {
                    // A pequena de um ramo vale duas pequenas da árvore.
                    ascent.add(branch.stat, 2.0 * data.tree.small(branch.stat));
                    branch.deed.add_stats_a(taken, &mut ascent);
                }
            }
        }
        for (source, sheet) in [(Source::Tree, tree), (Source::Ascent, ascent)] {
            for kind in AffixKind::ALL {
                if sheet.raw(kind) != 0.0 {
                    add(source, kind, sheet.raw(kind));
                }
            }
        }
    }

    /// Estes status vestidos mais os desta arma.
    pub(crate) fn with_weapon(&self, mut sheet: Sheet, sword: Option<SwordId>) -> Sheet {
        self.two_memories(sword, |_, kind, amount| sheet.add(kind, amount));
        let weapon = sword.and_then(|id| self.gear_of(id));
        for a in weapon.into_iter().flat_map(|gear| &gear.affixes) {
            sheet.add(a.kind, a.amount());
        }
        sheet
    }

    /// O limite deste status para este jogador (pilares como Muralha e Pacto Rubro o mudam).
    pub fn cap(&self, kind: AffixKind) -> Option<f32> {
        self.bonus.cap(kind)
    }

    /// Um status como está valendo: o vestido, a arma na mão e os bônus, já no limite.
    pub fn stat(&self, kind: AffixKind) -> f32 {
        let raw = self.stat_raw(kind);
        self.cap(kind).map_or(raw, |limit| raw.min(limit))
    }

    /// O mesmo, com outra arma na mão.
    pub fn stat_of(&self, sword: SwordId, kind: AffixKind) -> f32 {
        let raw = pillar::scale_stat(&self.bonus, kind, self.with_weapon(self.bonus.sheet, Some(sword)).raw(kind));
        self.cap(kind).map_or(raw, |limit| raw.min(limit))
    }

    /// A soma sem o limite.
    pub fn stat_raw(&self, kind: AffixKind) -> f32 {
        pillar::scale_stat(&self.bonus, kind, self.with_weapon(self.bonus.sheet, self.sword()).raw(kind))
    }

    /// De onde vem um status, parcela por parcela, somando o mesmo que `stat_raw`.
    pub fn sources(&self, kind: AffixKind, data: &GameData) -> Vec<(Source, f32)> {
        let mut found = Vec::new();
        let mut keep = |source, stat, amount| {
            if stat == kind && amount != 0.0 {
                found.push((source, amount));
            }
        };
        self.dressed(data, &mut keep);
        self.two_memories(self.sword(), &mut keep);
        let weapon = self.sword().and_then(|id| self.gear_of(id));
        if let Some(gear) = weapon {
            for a in &gear.affixes {
                keep(Source::Affix(gear.id), a.kind, a.amount());
            }
        }
        pillar::scale_sources(self, kind, &mut found);
        found
    }

    /// O que cada peça vestida e cada bônus soma fora dos status, como a vida em pontos: `of` escolhe
    /// qual parte do bônus. A ficha de status dá nome a cada parcela.
    pub fn point_sources(&self, data: &GameData, of: fn(&Bonus) -> f32) -> Vec<(Source, f32)> {
        let worn = Slot::ALL.into_iter().filter_map(|s| self.worn(s));
        let pieces = worn.map(|gear| {
            let mut bonus = Bonus::default();
            bonus.add_piece(gear, &data.loot);
            (Source::Power(gear.id), of(&bonus))
        });
        let boons = self.boons.iter().map(|&boon| {
            let mut bonus = Bonus::default();
            boon.add_to(&mut bonus);
            (Source::Boon(boon), of(&bonus))
        });
        pieces.chain(boons).filter(|p| p.1 != 0.0).collect()
    }
}
