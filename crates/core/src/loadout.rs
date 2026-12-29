use serde::{Deserialize, Serialize};

use crate::data::{ClassId, SwordId};
use crate::lands::Place;
use crate::map::Marker;
use crate::modifier::{ModId, ModKind};
use crate::player::Player;
use crate::skill::SkillId;
use crate::world::{Flags, INTERACT_REACH, World};

pub const LESSON_COST: u32 = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fit {
    pub form: Option<ModId>,
    pub effect: Option<ModId>,
}

impl Fit {
    fn socket(&mut self, kind: ModKind) -> &mut Option<ModId> {
        match kind {
            ModKind::Form => &mut self.form,
            ModKind::Effect => &mut self.effect,
        }
    }

    fn retain_for(&mut self, skill: Option<SkillId>) {
        let accepts = |id: &ModId| skill.is_some_and(|s| id.fits(s));
        self.form = self.form.filter(accepts);
        self.effect = self.effect.filter(accepts);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loadout {
    pub slots: [Option<SkillId>; 3],
    pub fits: [Fit; 3],
    pub taught: Vec<SkillId>,
    pub mods: Vec<ModId>,
}

impl Player {
    pub fn knows(&self, skill: SkillId) -> bool {
        self.loadout.taught.contains(&skill)
            || ((self.level >= 4 || self.class == ClassId::Mage) && skill.class() == Some(self.class))
            || SwordId::ALL
                .into_iter()
                .any(|id| self.mastered(id) && SkillId::taught_by(id) == skill)
    }

    pub(crate) fn valid_loadout(&self, flags: &Flags) -> bool {
        let build = &self.loadout;
        if build.mods.len() > flags.earned_mods()
            || build
                .mods
                .iter()
                .enumerate()
                .any(|(i, id)| build.mods[..i].contains(id))
        {
            return false;
        }
        // Só a escolha inicial, as aulas da Forja e as armas da migração ficam gravadas.
        let mut initial = 0;
        let mut inherited = 0;
        for (i, &id) in build.taught.iter().enumerate() {
            let possible = match id.class() {
                Some(class) if class == self.class => {
                    initial += 1;
                    initial == 1
                }
                Some(_) => flags.bragar,
                None => {
                    inherited += 1;
                    inherited <= 2
                        && self
                            .owned
                            .iter()
                            .any(|&sword| SkillId::taught_by(sword) == id)
                }
            };
            if !possible || build.taught[..i].contains(&id) {
                return false;
            }
        }
        if self.level < 4 && initial == 0 && !build.mods.is_empty() {
            return false;
        }
        let mut fitted = Vec::new();
        for (index, &skill) in build.slots.iter().enumerate() {
            if let Some(id) = skill
                && (index >= self.open_slots()
                    || !self.knows(id)
                    || build.slots[..index].contains(&skill))
            {
                return false;
            }
            let fit = build.fits[index];
            if fit.form.is_some() && fit.effect.is_some() && !(index == 0 && flags.bragar) {
                return false;
            }
            for (id, kind) in [(fit.form, ModKind::Form), (fit.effect, ModKind::Effect)] {
                let Some(id) = id else { continue };
                if id.kind() != kind
                    || !build.mods.contains(&id)
                    || fitted.contains(&id)
                    || !skill.is_some_and(|s| id.fits(s))
                {
                    return false;
                }
                fitted.push(id);
            }
        }
        true
    }

    pub fn open_slots(&self) -> usize {
        match self.level {
            // A Ressonância pede duas skills desde o começo.
            0..=5 if self.class == ClassId::Mage => 2,
            0..=5 => 1,
            6..=13 => 2,
            _ => 3,
        }
    }

    pub fn put_skill(&mut self, slot: usize, skill: Option<SkillId>) -> bool {
        if slot >= self.open_slots() || skill.is_some_and(|s| !self.knows(s)) {
            return false;
        }
        let build = &mut self.loadout;
        if let Some(other) = skill.and_then(|s| build.slots.iter().position(|&it| it == Some(s))) {
            // Os modificadores vão junto com a skill. Só o espaço principal leva dois: fora dele fica a forma.
            build.slots.swap(slot, other);
            build.fits.swap(slot, other);
            for fit in &mut build.fits[1..] {
                if fit.form.is_some() {
                    fit.effect = None;
                }
            }
        } else {
            build.slots[slot] = skill;
            build.fits[slot].retain_for(skill);
        }
        true
    }
}

impl Flags {
    fn earned_mods(&self) -> usize {
        let dens = self.embers.iter().filter(|&&lit| lit).count();
        1 + dens + usize::from(self.bragar) + usize::from(self.akane)
    }
}

impl World {
    pub fn may_train(&self) -> bool {
        if self.place == Place::Village {
            return true;
        }
        let near = |at| (self.player.pos - at).length() <= INTERACT_REACH + 8.0;
        self.map
            .markers()
            .iter()
            .any(|(m, at)| matches!(m, Marker::Campfire(n) if self.fire_lit(*n)) && near(*at))
            || (!self.arena_locked
                && self.boss_ahead().is_some()
                && self.map.doorstep().is_some_and(near))
    }

    pub fn fit(&mut self, slot: usize, id: ModId) -> bool {
        if slot >= self.player.open_slots()
            || !self.player.loadout.mods.contains(&id)
            || !self.player.loadout.slots[slot].is_some_and(|s| id.fits(s))
        {
            return false;
        }
        self.unfit(id);
        let fit = &mut self.player.loadout.fits[slot];
        if slot != 0 || !self.flags.bragar {
            *fit = Fit::default();
        }
        *fit.socket(id.kind()) = Some(id);
        true
    }

    pub fn unfit(&mut self, id: ModId) -> bool {
        for fit in &mut self.player.loadout.fits {
            let socket = fit.socket(id.kind());
            if *socket == Some(id) {
                *socket = None;
                return true;
            }
        }
        false
    }

    pub fn owes_build(&self) -> bool {
        let p = &self.player;
        !SkillId::of_class(p.class).into_iter().any(|s| {
            // O Mago conhece as duas desde o começo: o que ainda falta é escolher.
            if p.class == ClassId::Mage {
                p.loadout.taught.contains(&s)
            } else {
                p.knows(s)
            }
        })
    }

    pub fn start_build(&mut self, skill: SkillId, id: ModId) -> bool {
        if !self.owes_build()
            || skill.class() != Some(self.player.class)
            || !id.fits(skill)
            || self.owed_mods() == 0
            || self.player.loadout.mods.contains(&id)
        {
            return false;
        }
        self.player.loadout.taught.push(skill);
        self.player.loadout.mods.push(id);
        // Um personagem antigo pode já ter a técnica que usava no primeiro espaço.
        if self.player.loadout.slots[0].is_none() {
            self.player.put_skill(0, Some(skill));
            self.fit(0, id);
            if self.player.class == ClassId::Mage {
                let other = SkillId::of_class(ClassId::Mage)
                    .into_iter()
                    .find(|&s| s != skill);
                self.player.put_skill(1, other);
            }
        }
        true
    }

    pub fn owed_mods(&self) -> usize {
        self.flags
            .earned_mods()
            .saturating_sub(self.player.loadout.mods.len())
    }

    pub fn choose_mod(&mut self, id: ModId) -> bool {
        if self.owes_build() || self.owed_mods() == 0 || self.player.loadout.mods.contains(&id) {
            return false;
        }
        self.player.loadout.mods.push(id);
        true
    }

    pub fn learn(&mut self, skill: SkillId) -> bool {
        if !self.flags.bragar
            || self.player.workshop.fragments < LESSON_COST
            || skill.class().is_none_or(|class| class == self.player.class)
            || self.player.knows(skill)
        {
            return false;
        }
        self.player.workshop.fragments -= LESSON_COST;
        self.player.loadout.taught.push(skill);
        true
    }
}
