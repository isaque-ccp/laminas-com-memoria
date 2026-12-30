//! O que os inimigos deixam ao cair: gotas de vida e equipamentos.

use serde::{Deserialize, Serialize};

use crate::ascent::{DEPTH, Deed};
use crate::blades::{themed_blade, rarity_of};
use crate::data::{EnemyKind, GameData};
use crate::gear::{AffixDef, AffixKind, EffectDef, Family, Gear, GearId, Slot};
use crate::lands::Realm;
use crate::math::{Rng, Vec2};
use crate::orb::OrbKind;
use crate::player::Player;
use crate::stats::Sheet;
use crate::tree::Pillar;
use crate::wardrobe::draw_wear;
use crate::workshop::{Item, Piece, Salvage, promotion_chance};
use crate::world::{Event, World};

/// Uma gota de vida some depois disto. Amuletos ficam até serem pegos.
pub const ORB_STEPS: u32 = 1500;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CharmKind {
    /// Mais dano.
    Fang,
    /// Menos dano recebido.
    Shell,
    /// Mais vida.
    Heart,
    /// Mais fôlego.
    Wind,
    /// Vida por inimigo derrotado.
    Thirst,
    /// Mais chance de amuletos.
    Luck,
    /// Mais dano na postura.
    Ember,
    /// Mais vida em toda cura.
    Tear,
    /// Esquiva mais leve.
    Scale,
}

impl CharmKind {
    pub(crate) fn draw(rng: &mut Rng) -> Self {
        Self::ALL[rng.below(Self::ALL.len())]
    }

    pub const ALL: [CharmKind; 9] = [
        CharmKind::Fang,
        CharmKind::Shell,
        CharmKind::Heart,
        CharmKind::Wind,
        CharmKind::Thirst,
        CharmKind::Luck,
        CharmKind::Ember,
        CharmKind::Tear,
        CharmKind::Scale,
    ];

    /// O reino a que o amuleto pertence. Cada um tem três.
    pub fn realm(self) -> Realm {
        match self {
            CharmKind::Shell | CharmKind::Wind | CharmKind::Ember => Realm::Forge,
            CharmKind::Fang | CharmKind::Thirst | CharmKind::Tear => Realm::Blood,
            CharmKind::Heart | CharmKind::Luck | CharmKind::Scale => Realm::Venom,
        }
    }

    pub fn of(realm: Realm) -> impl Iterator<Item = CharmKind> {
        let all = CharmKind::ALL.into_iter();
        all.filter(move |kind| kind.realm() == realm)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythic,
    Celestial,
}

impl Rarity {
    pub const ALL: [Rarity; 7] = [
        Self::Common,
        Self::Uncommon,
        Self::Rare,
        Self::Epic,
        Self::Legendary,
        Self::Mythic,
        Self::Celestial,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charm {
    pub kind: CharmKind,
    pub rarity: Rarity,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CharmDef {
    pub kind: CharmKind,
    pub name: String,
    pub powers: [f32; 7],
}

#[derive(Clone, Debug, Deserialize)]
pub struct DropDef {
    pub kind: EnemyKind,
    pub likes: CharmKind,
    pub charm: f32,
    pub wear: f32,
    pub rare: f32,
    pub legendary: f32,
    pub orb: f32,
    /// Chance de arma e pesos das faixas rara/épica e lendária ou superior.
    #[serde(default)]
    pub blade: (f32, f32, f32),
}

#[derive(Clone, Debug, Deserialize)]
pub struct WearDef {
    pub powers: [[f32; 7]; 5],
    pub names: [[String; 4]; 5],
}

/// As tabelas de `loot.ron`, na ordem dos tipos.
#[derive(Clone, Debug, Deserialize)]
pub struct LootDef {
    pub orb_heal: f32,
    /// A chance de um chefe deixar a arma exclusiva, e em qual vitória sem ela ela vem com certeza.
    pub exclusive: f32,
    pub patience: u32,
    pub charms: Vec<CharmDef>,
    pub drops: Vec<DropDef>,
    pub affixes: Vec<AffixDef>,
    pub wear: WearDef,
    /// Por grau, a chance em % de cada tier, do I ao V.
    pub odds: [[u32; 5]; 7],
    pub effects: Vec<EffectDef>,
}

impl LootDef {
    pub fn charm(&self, kind: CharmKind) -> &CharmDef {
        &self.charms[kind as usize]
    }

    pub(crate) fn drop(&self, kind: EnemyKind) -> &DropDef {
        &self.drops[kind as usize]
    }
}

/// O que as peças vestidas e os bônus dos chefes somam.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bonus {
    /// Vida fixa: o poder das peças e um bônus. O status de vida a multiplica.
    pub hp: f32,
    /// Vida em pontos por inimigo derrotado: o amuleto e um bônus.
    pub thirst: f32,
    /// Vida por esquiva perfeita.
    pub veil: f32,
    /// Os conjuntos completos.
    pub sparks: bool,
    pub feast: bool,
    pub venom: bool,
    /// Os status do que se veste. A arma na mão entra em `Player::stat`.
    pub sheet: Sheet,
    /// Os pilares e as notáveis que valem. Um golpe em curso leva os do momento em que começou.
    pillars: u16,
    deeds: u64,
    /// Dano extra da árvore por categoria de skill (`Tag`).
    pub tag_damage: [f32; crate::skill::Tag::ALL.len()],
}

/// O que duas peças do mesmo reino somam.
pub const PAIR_SHIELD: f32 = 0.04;
pub const PAIR_DAMAGE: f32 = 0.03;
pub const PAIR_STAMINA: f32 = 8.0;
/// Com quatro peças do sangue, a chance a mais de uma gota de vida.
const FEAST: f32 = 0.35;

impl Gear {
    /// Quanto a peça soma à vida máxima, com o poder e os status.
    pub(crate) fn life(&self, loot: &LootDef) -> f32 {
        let mut bonus = Bonus::default();
        bonus.add_piece(self, loot);
        bonus.hp
    }
}

impl Gear {
    /// O status que o poder fixo da peça soma. A vida e os pontos da Sede não são status.
    pub(crate) fn power_stat(&self) -> Option<AffixKind> {
        Some(match self.item {
            Item::Wear(Slot::Glove, _) | Item::Amulet(CharmKind::Fang) => AffixKind::Edge,
            Item::Wear(Slot::Ring, _) => AffixKind::Keen,
            Item::Wear(Slot::Belt, _) | Item::Amulet(CharmKind::Wind) => AffixKind::Breath,
            Item::Wear(Slot::Boot, _) | Item::Amulet(CharmKind::Scale) => AffixKind::Light,
            Item::Amulet(CharmKind::Shell) => AffixKind::Guard,
            Item::Amulet(CharmKind::Luck) => AffixKind::Luck,
            Item::Amulet(CharmKind::Ember) => AffixKind::Weight,
            Item::Amulet(CharmKind::Tear) => AffixKind::Mend,
            Item::Weapon(_)
            | Item::Wear(Slot::Helm | Slot::Amulet, _)
            | Item::Amulet(CharmKind::Heart | CharmKind::Thirst) => return None,
        })
    }
}

impl Bonus {
    pub fn pillar(&self, pillar: Pillar) -> bool {
        self.pillars & (1 << pillar as u32) != 0
    }

    pub(crate) fn pillars(&self) -> crate::pillar::Pillars {
        crate::pillar::Pillars(self.pillars)
    }

    pub fn deed(&self, deed: Deed) -> bool {
        self.deeds & (1 << deed as u32) != 0
    }

    pub(crate) fn deeds_bits(&self) -> u64 {
        self.deeds
    }

    /// Soma os bônus de categoria da árvore para uma máscara de `Tag`.
    pub fn tag_damage_for(&self, mask: u16) -> f32 {
        crate::skill::Tag::ALL
            .iter()
            .enumerate()
            .filter(|&(i, _)| mask & (1 << i) != 0)
            .map(|(i, _)| self.tag_damage[i])
            .sum()
    }

    /// Soma os bônus de categoria da árvore para a lista de tags de uma skill.
    pub fn skill_tag_bonus(&self, tags: &[crate::skill::Tag]) -> f32 {
        self.tag_damage_for(crate::skill::Tag::mask(tags))
    }

    /// Marca os pilares das casas pegas, bônus de categoria e as notáveis dos ramos completos.
    fn awaken(&mut self, player: &Player, data: &GameData) {
        for &id in player.tree_nodes() {
            let node = data.tree.node(id);
            if let Some(pillar) = node.pillar {
                self.pillars |= 1 << pillar as u32;
            }
            for &(tag, amount) in &node.tags {
                self.tag_damage[tag as usize] += amount;
            }
        }
        if let Some(ascent) = player.ascent {
            let branches = data.ascent(ascent).branches.iter().enumerate();
            for (_, branch) in branches.filter(|(i, _)| player.branch_depth(*i) == DEPTH) {
                self.deeds |= 1 << branch.deed as u32;
            }
        }
    }

    /// O que a peça dá e não é status.
    pub(crate) fn add_piece(&mut self, gear: &Gear, loot: &LootDef) {
        match gear.item {
            Item::Wear(Slot::Helm, _) | Item::Amulet(CharmKind::Heart) => {
                self.hp += gear.power(loot);
            }
            Item::Amulet(CharmKind::Thirst) => self.thirst += gear.power(loot),
            _ => {}
        }
    }
}

impl Player {
    pub fn worn(&self, slot: Slot) -> Option<&Gear> {
        self.gear_by(self.worn[slot as usize]?)
    }

    pub fn wears(&self, id: GearId) -> bool {
        self.worn.contains(&Some(id))
    }

    pub fn set(&self, realm: Realm) -> usize {
        Slot::ALL
            .into_iter()
            .filter_map(|s| self.worn(s))
            .filter(|g| g.item.realm() == Some(realm))
            .count()
    }

    pub(crate) fn dress(&mut self, data: &GameData) {
        let mut bonus = Bonus::default();
        for gear in Slot::ALL.into_iter().filter_map(|s| self.worn(s)) {
            bonus.add_piece(gear, &data.loot);
        }
        self.dressed(data, |_, kind, amount| bonus.sheet.add(kind, amount));
        let [forge, blood, venom] = [Realm::Forge, Realm::Blood, Realm::Venom].map(|r| self.set(r));
        bonus.sparks = forge >= 4;
        bonus.feast = blood >= 4;
        bonus.venom = venom >= 4;
        for boon in &self.boons {
            boon.add_to(&mut bonus);
        }
        bonus.awaken(self, data);
        self.charms_follow();
        let before = std::mem::replace(&mut self.bonus, bonus);
        self.pillars_follow();
        self.deeds_a_changed();
        self.regrow(self.bonus.hp - before.hp);
        if self.alive() {
            self.hp = self.hp.min(self.max_hp);
        }
        let breath = |bonus: &Bonus| bonus.sheet.get(AffixKind::Breath);
        self.max_stamina += breath(&self.bonus) - breath(&before);
        self.stamina = self.stamina.min(self.max_stamina);
        self.remana();
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Prize {
    Orb,
    Craft(OrbKind),
    Gear(Gear),
}

impl Prize {
    pub fn equipment(&self) -> Option<(Item, Rarity)> {
        match self {
            Self::Gear(g) => Some((g.item, g.rarity)),
            Self::Orb | Self::Craft(_) => None,
        }
    }
}

/// Uma peça do baú de um chefe. Ela já é do jogador; o baú só deixa trocá-la por fragmentos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reward {
    pub piece: Piece,
    pub item: Item,
    pub rarity: Rarity,
    /// A Fortuna subiu o grau.
    pub lucky: bool,
    /// O jogador não tinha essa arma ou esse tipo de amuleto: não dá para reciclar.
    pub first: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Treasure {
    pub boss: EnemyKind,
    /// A arma e o amuleto garantidos, as peças do baú e os bônus, nesta ordem.
    pub rewards: Vec<Reward>,
    pub orbs: Vec<OrbKind>,
    /// Os fragmentos do próprio baú, já creditados.
    pub fragments: u32,
}

/// Algo caído no chão, à espera do jogador.
#[derive(Clone, Debug, PartialEq)]
pub struct Drop {
    /// Só vale enquanto o jogo está aberto.
    pub id: u32,
    pub pos: Vec2,
    pub prize: Prize,
    pub age: u32,
    /// A peça vai para o jogo salvo.
    pub kept: bool,
}

pub(crate) fn roll(luck: &mut Rng) -> f32 {
    luck.below(10_000) as f32 / 10_000.0
}

/// Metade é o preferido do inimigo, e a outra metade, qualquer um dos nove.
fn draw(def: &DropDef, luck: &mut Rng) -> Charm {
    let kind = if luck.below(2) == 0 {
        def.likes
    } else {
        CharmKind::draw(luck)
    };
    let rarity = rarity_of(def.rare, def.legendary, luck);
    Charm { kind, rarity }
}

/// Sorteia uma vez por peça, antes da coleta, inclusive nos baús.
pub(crate) fn promote(rarity: Rarity, fortune: u32, rng: &mut Rng) -> Rarity {
    let chance = promotion_chance(fortune);
    if chance > 0
        && let Some(next) = rarity.next()
        && rng.below(10000) < chance as usize
    {
        return next;
    }
    rarity
}

impl World {
    pub(crate) fn lucky_grade(
        &mut self,
        base: Rarity,
        fortune: u32,
        events: &mut Vec<Event>,
    ) -> Rarity {
        let grade = promote(base, fortune, &mut self.luck);
        if grade != base {
            events.push(Event::Promoted(grade));
        }
        grade
    }

    /// Dá ao jogador uma peça do baú, sem anunciar: quem a mostra é a tela do baú.
    pub fn grant(&mut self, item: Item, rarity: Rarity, lucky: bool) -> Reward {
        self.grant_at(item, rarity, lucky, None, item.realm().map_or(1, Realm::level))
    }

    pub(crate) fn grant_at(&mut self, item: Item, rarity: Rarity, lucky: bool,
        origin: Option<Realm>, level: u32) -> Reward {
        let gear = self.roll_at(item, rarity, origin, level);
        let piece = gear.id;
        let first = self.player.receive_gear(gear, false);
        Reward {
            piece,
            item,
            rarity,
            lucky,
            first,
        }
    }

    // O baú é creditado na vitória, antes da animação. Nunca sorteia outra exclusiva.
    fn treasure(
        &mut self,
        boss: EnemyKind,
        level: u32,
        fortune: u32,
        mut rewards: Vec<Reward>,
        events: &mut Vec<Event>,
    ) {
        let def = self.data.loot.drop(boss);
        let base = rarity_of(def.rare, def.legendary, &mut self.luck).max(Rarity::Rare);
        let rarity = promote(base, fortune, &mut self.luck);
        let item = draw_wear(&mut self.luck);
        rewards.push(self.grant_at(item, rarity, rarity != base, None, level));
        // O bônus usa um sorteio próprio para não deslocar o próximo drop do mundo.
        let seed = self.luck.below(u32::MAX as usize) as u32;
        let mut bonus_rng = Rng::new(seed as u64);
        let fragments = 12 + seed % 14;
        self.player.workshop.fragments = self.player.workshop.fragments.saturating_add(fragments);
        let count = 1 + self.luck.below(3);
        let bonus = bonus_rng.below(2);
        for i in 0..count + bonus {
            let rng = if i < count {
                &mut self.luck
            } else {
                &mut bonus_rng
            };
            let base = rarity_of(0.55, 0.12, rng);
            let rarity = promote(base, fortune, rng);
            let (item, origin) = match rng.below(100) {
                0..35 => {
                    let (id, origin) = themed_blade(&self.data, &self.player, self.flags.chests, rng);
                    (Item::Weapon(id), origin)
                }
                35..80 => (draw_wear(rng), None),
                _ => (Item::Amulet(CharmKind::draw(rng)), None),
            };
            rewards.push(self.grant_at(item, rarity, rarity != base, origin, level));
        }
        let rng = &mut self.orb_luck;
        let mut orbs = vec![
            OrbKind::strong(rng),
            OrbKind::strong(rng),
            OrbKind::Essence(Family::draw(rng)),
        ];
        for rare in [OrbKind::Soul, OrbKind::Curse] {
            if rng.below(5) == 0 {
                orbs.push(rare);
            }
        }
        for &orb in &orbs {
            self.player.orbs.add(orb, 1);
        }
        self.closed_rewards.clear();
        events.push(Event::Treasure(Treasure {
            boss,
            orbs,
            rewards,
            fragments,
        }));
    }

    /// Quais das recusadas podem virar fragmentos agora, e as peças que sairiam. Valem as regras
    /// e a soma da mochila.
    fn refusable(&self, treasure: &Treasure, refused: &[usize]) -> (Vec<usize>, Vec<Piece>) {
        let (mut taken, mut pieces) = (Vec::new(), Vec::<Piece>::new());
        for &i in refused {
            let Some(reward) = treasure.rewards.get(i) else {
                continue;
            };
            if reward.first || taken.contains(&i) || self.closed_rewards.contains(&reward.piece) {
                continue;
            }
            pieces.push(reward.piece);
            if self.player.preview_pieces(&pieces).is_some() {
                taken.push(i);
            } else {
                pieces.pop();
            }
        }
        (taken, pieces)
    }

    /// O que `refuse` faria: os índices que valem e quanto rendem.
    pub fn refusal(&self, treasure: &Treasure, refused: &[usize]) -> (Vec<usize>, Salvage) {
        let (taken, pieces) = self.refusable(treasure, refused);
        let result = self.player.preview_pieces(&pieces).unwrap_or_default();
        (taken, result)
    }

    /// Troca por fragmentos as peças recusadas do baú. Chamar de novo não rende nada.
    pub fn refuse(&mut self, treasure: &Treasure, refused: &[usize]) -> Salvage {
        self.gather_orbs();
        let (_, pieces) = self.refusable(treasure, refused);
        let result = self.player.recycle_pieces(&pieces).unwrap_or_default();
        let mut rewards = treasure.rewards.clone();
        // O ritmo compara armas diferentes; nas peças de vestir ele é zero e decide o grau.
        let rank = |r: &Reward| self.player.gear_by(r.piece)
            .map(|g| (g.pace(&self.data, 0.0), g.rarity, g.level));
        rewards.sort_by(|a, b| rank(b).partial_cmp(&rank(a)).unwrap_or(std::cmp::Ordering::Equal));
        for reward in rewards {
            let id = reward.piece;
            if self.closed_rewards.contains(&id) {
                continue;
            }
            self.closed_rewards.push(id);
            let Some(gear) = self.player.gear_by(id) else {
                continue;
            };
            if let Some(slot) = gear.item.slot() {
                if self.player.worn(slot).is_none() && !gear.trades_life() {
                    self.wear(id);
                }
            } else if let Some(sword) = gear.sword()
                && !self.player.equipped.contains(&Some(sword))
                && let Some(hand) = self.player.equipped.iter().position(Option::is_none)
            {
                self.player.equip_gear(hand, id);
            }
        }
        result
    }

    /// Sorteia o que um inimigo deixa. O prêmio de um chefe vai direto para a mochila.
    pub(crate) fn leave_loot(&mut self, kind: EnemyKind, level: u32, pos: Vec2, share: f32, events: &mut Vec<Event>) {
        let fortune = self.fortune();
        let def = self.data.loot.drop(kind).clone();
        let mut amulet = None;
        if roll(&mut self.luck) < def.charm * share * (1.0 + self.player.stat(AffixKind::Luck)) {
            let mut charm = draw(&def, &mut self.luck);
            if kind.boss() {
                let rarity = promote(charm.rarity, fortune, &mut self.luck);
                let item = Item::Amulet(charm.kind);
                amulet = Some(self.grant_at(item, rarity, rarity != charm.rarity, None, level));
            } else {
                charm.rarity = self.lucky_grade(charm.rarity, fortune, events);
                let gear = self.roll_at(Item::Amulet(charm.kind), charm.rarity, None, level);
                self.leave(Prize::Gear(gear), pos, kind.elite());
            }
        }
        if kind.boss() {
            let weapon = self.boss_spoils(kind, fortune, level);
            let rewards = weapon.into_iter().chain(amulet).collect();
            self.treasure(kind, level, fortune, rewards, events);
        } else if let Some((mut blade, origin)) = self.draw_blade(kind, share) {
            blade.rarity = self.lucky_grade(blade.rarity, fortune, events);
            let aside = Vec2 { x: 0.0, y: -7.0 };
            let gear = self.roll_at(Item::Weapon(blade.id), blade.rarity, origin, level);
            self.leave(Prize::Gear(gear), pos + aside, kind.elite());
        }
        let feast = if self.player.bonus.feast { FEAST } else { 0.0 };
        if roll(&mut self.luck) < (def.orb + feast) * share {
            let aside = self.luck.below(17) as f32 - 8.0;
            self.let_fall(Prize::Orb, pos + Vec2 { x: aside, y: 5.0 });
        }
        if !kind.boss() && roll(&mut self.luck) < def.wear * share * (1.0 + self.player.stat(AffixKind::Luck)) {
            let item = draw_wear(&mut self.luck);
            let mut base = rarity_of(def.rare, def.legendary, &mut self.luck);
            if kind.elite() {
                base = base.max(Rarity::Rare);
            }
            let rarity = self.lucky_grade(base, fortune, events);
            let gear = self.roll_at(item, rarity, None, level);
            let aside = Vec2 { x: 10.0, y: -5.0 };
            self.leave(Prize::Gear(gear), pos + aside, kind.elite());
        }
        if !kind.boss() {
            let chance = 0.06 * (1.0 + self.player.stat(AffixKind::Luck));
            if kind.elite() || roll(&mut self.orb_luck) < chance {
                let orb = OrbKind::simple(&mut self.orb_luck);
                self.let_fall(Prize::Craft(orb), pos + Vec2 { x: -9.0, y: 0.0 });
            }
            if kind.elite() && self.orb_luck.below(5) < 2 {
                let orb = OrbKind::strong(&mut self.orb_luck);
                self.let_fall(Prize::Craft(orb), pos + Vec2 { x: 9.0, y: 6.0 });
            }
        }
    }

    /// Guarda um amuleto.
    pub fn collect(&mut self, charm: Charm, events: &mut Vec<Event>) {
        let gear = self.roll_gear(Item::Amulet(charm.kind), charm.rarity);
        self.collect_gear(gear, events);
    }

    pub fn wear(&mut self, id: GearId) -> bool {
        let Some(slot) = self.player.gear_by(id).and_then(|g| g.item.slot()) else {
            return false;
        };
        self.player.worn[slot as usize] = Some(id);
        self.player.dress(&self.data);
        true
    }

    pub fn take_off(&mut self, slot: Slot) -> bool {
        if self.player.worn[slot as usize].take().is_none() {
            return false;
        }
        self.player.dress(&self.data);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fortune_roll_is_single_and_cannot_pass_celestial() {
        let mut rng = Rng::new(1);
        for r in Rarity::ALL {
            let mut promoted = 0;
            for _ in 0..10_000 {
                assert_eq!(promote(r, 0, &mut rng), r);
                let result = promote(r, 1000, &mut rng);
                if result != r {
                    promoted += 1;
                    assert_eq!(Some(result), r.next());
                }
            }
            if r == Rarity::Celestial {
                assert_eq!(promoted, 0);
            } else {
                assert!((3800..4200).contains(&promoted));
            }
        }
    }
}
