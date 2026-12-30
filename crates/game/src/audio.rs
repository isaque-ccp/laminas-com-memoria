use std::path::Path;

use laminas_core::branch::Branch;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::flask::FlaskKind;
use laminas_core::gear::Effect;
use laminas_core::loot::Rarity;
use laminas_core::player::Move;
use laminas_core::skill::SkillId;
use laminas_core::world::Event;
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Swing,
    Hit,
    Block,
    Dodge,
    Hurt,
    LevelUp,
    SwordFound,
    /// O golpe de cada espada; o da Vento Raso é o `Swing`.
    SwingStone,
    SwingNeedle,
    SwingMoon,
    SwingThorn,
    SwingOath,
    Charge,
    Ready,
    Burst,
    Rise,
    Shatter,
    Roots,
    /// Esquiva perfeita, golpe final, ataque especial e crescente devolvido.
    Perfect,
    Finish,
    Trick,
    Return,
    SwingBlood,
    SwingFang,
    /// O silvo de Murasaki, o veneno agindo e as escamas no chão.
    Hiss,
    Venom,
    Slither,
    /// O sapo que incha.
    Croak,
    /// O golpe das armas de cada reino.
    SwingEdge,
    SwingPoker,
    SwingGate,
    SwingShears,
    SwingSting,
    SwingShaft,
    SwingTongue,
    SwingJaw,
    SwingTail,
    DropCommon,
    DropUncommon,
    DropRare,
    DropEpic,
    DropLegendary,
    DropMythic,
    DropCelestial,
    /// Vozes das armas de perto do viajante, feitas de dois sons que já existem.
    SwingTwin,
    SwingPole,
    SwingFist,
    /// O escudo quebrando, voltando e cheio, e o gole de cada frasco: também feitos de dois sons.
    WardBreak,
    WardRise,
    WardFull,
    SipLife,
    SipMana,
    /// Os inimigos das áreas: cascos, batida na árvore, corda do arco, sopro de fogo e bramido.
    Hooves,
    TreeThud,
    Bowstring,
    FireBreath,
    Bellow,
}

impl Sfx {
    /// Os arquivos, na ordem de `Sfx`.
    const FILES: [&str; 57] = [
        "swing.wav",
        "hit.wav",
        "block.wav",
        "dodge.wav",
        "hurt.wav",
        "level_up.wav",
        "sword_found.wav",
        "swing_stone.wav",
        "swing_needle.wav",
        "swing_moon.wav",
        "swing_thorn.wav",
        "swing_oath.wav",
        "charge.wav",
        "ready.wav",
        "burst.wav",
        "rise.wav",
        "shatter.wav",
        "roots.wav",
        "perfect.wav",
        "finish.wav",
        "trick.wav",
        "return.wav",
        "swing_blood.wav",
        "swing_fang.wav",
        "hiss.wav",
        "venom.wav",
        "slither.wav",
        "croak.wav",
        "swing_edge.wav",
        "swing_poker.wav",
        "swing_gate.wav",
        "swing_shears.wav",
        "swing_sting.wav",
        "swing_shaft.wav",
        "swing_tongue.wav",
        "swing_jaw.wav",
        "swing_tail.wav",
        "drop_common.wav",
        "drop_uncommon.wav",
        "drop_rare.wav",
        "drop_epic.wav",
        "drop_legendary.wav",
        "drop_mythic.wav",
        "drop_celestial.wav",
        "swing_needle.wav",
        "swing_shaft.wav",
        "dodge.wav",
        "shatter.wav",
        "charge.wav",
        "ready.wav",
        "venom.wav",
        "venom.wav",
        "hooves.wav",
        "tree_thud.wav",
        "bowstring.wav",
        "fire_breath.wav",
        "bellow.wav",
    ];

    /// Os sons que tocam juntos, cada um com a sua parte do volume.
    fn layers(self) -> Vec<(Sfx, f32)> {
        match self {
            Sfx::SwingTwin => vec![(Sfx::SwingNeedle, 1.0), (Sfx::SwingSting, 0.7)],
            Sfx::SwingPole => vec![(Sfx::SwingShaft, 1.0), (Sfx::Swing, 0.8)],
            Sfx::SwingFist => vec![(Sfx::Dodge, 0.8), (Sfx::SwingPoker, 0.5)],
            // Pedra partindo com um sino que fica; um degrau subindo; dois sinos; e as bolhas do
            // gole com o que ele devolve.
            Sfx::WardBreak => vec![(Sfx::Shatter, 1.0), (Sfx::SwingMoon, 1.0)],
            Sfx::WardRise => vec![(Sfx::Charge, 0.45), (Sfx::SwingMoon, 0.5)],
            Sfx::WardFull => vec![(Sfx::Ready, 0.55), (Sfx::Perfect, 0.45)],
            Sfx::SipLife => vec![(Sfx::Venom, 0.55), (Sfx::Rise, 0.4)],
            Sfx::SipMana => vec![(Sfx::Venom, 0.55), (Sfx::SwingMoon, 0.75)],
            one => vec![(one, 1.0)],
        }
    }

    fn swing(sword: SwordId) -> Sfx {
        match sword {
            SwordId::VentoRaso => Sfx::Swing,
            SwordId::QuebraMuro => Sfx::SwingStone,
            SwordId::Agulha => Sfx::SwingNeedle,
            SwordId::LuaPartida => Sfx::SwingMoon,
            SwordId::EspinhoDaRainha => Sfx::SwingThorn,
            SwordId::Juramento => Sfx::SwingOath,
            SwordId::UltimaGota => Sfx::SwingBlood,
            SwordId::Presa => Sfx::SwingFang,
            SwordId::FioDaForja => Sfx::SwingEdge,
            SwordId::Aticador => Sfx::SwingPoker,
            SwordId::LancaDoPortao => Sfx::SwingGate,
            SwordId::Podadeira => Sfx::SwingShears,
            SwordId::FerraoRubro => Sfx::SwingSting,
            SwordId::HasteCarmesim => Sfx::SwingShaft,
            SwordId::LinguaBifida => Sfx::SwingTongue,
            SwordId::Mandibula => Sfx::SwingJaw,
            SwordId::CaudaLonga => Sfx::SwingTail,
            // As armas do viajante.
            SwordId::DuasIrmas => Sfx::SwingTwin,
            SwordId::FimDeTarde => Sfx::Return,
            SwordId::VelaDeOsso => Sfx::Rise,
            SwordId::CaminhoLongo => Sfx::SwingPole,
            SwordId::MaosVazias => Sfx::SwingFist,
        }
    }
}

/// Os golpes destas três armas que não soam como o leve delas.
fn melee_voice(mv: Move, sword: Option<SwordId>) -> Option<Sfx> {
    Some(match (sword?, mv) {
        (SwordId::DuasIrmas, Move::Heavy) => Sfx::SwingFang,
        (SwordId::DuasIrmas, Move::Branch(Branch::Vault)) => Sfx::Dodge,
        (SwordId::DuasIrmas, Move::Branch(Branch::Whirl)) => Sfx::SwingShears,
        (SwordId::CaminhoLongo, Move::Heavy) => Sfx::SwingGate,
        (SwordId::CaminhoLongo, Move::Branch(Branch::PoleVault)) => Sfx::SwingOath,
        (SwordId::CaminhoLongo, Move::Branch(Branch::Windmill)) => Sfx::SwingTail,
        (SwordId::MaosVazias, Move::Heavy) => Sfx::SwingStone,
        (SwordId::MaosVazias, Move::Branch(Branch::Knee)) => Sfx::Dodge,
        (SwordId::MaosVazias, Move::Branch(Branch::Flurry)) => Sfx::SwingSting,
        _ => return None,
    })
}

/// Um sinal sonoro para cada grau.
pub fn prize_sound(rarity: Rarity) -> Sfx {
    match rarity {
        Rarity::Common => Sfx::DropCommon,
        Rarity::Uncommon => Sfx::DropUncommon,
        Rarity::Rare => Sfx::DropRare,
        Rarity::Epic => Sfx::DropEpic,
        Rarity::Legendary => Sfx::DropLegendary,
        Rarity::Mythic => Sfx::DropMythic,
        Rarity::Celestial => Sfx::DropCelestial,
    }
}

/// O som de um acontecimento, com `sword` na mão.
pub fn sound_for(event: &Event, sword: Option<SwordId>) -> Option<Sfx> {
    Some(match event {
        // O golpe armado soa quando a marca sai.
        Event::FuseArmed(_) => Sfx::Ready,
        Event::FuseFired(mark) => return sound_for(&Event::Swung(Move::Skill(mark.skill)), sword),
        // O Tremor soa pelo muro que ergue; as novas de classe têm som próprio e as universais usam a espada.
        Event::Swung(Move::Skill(SkillId::Tremor)) => return None,
        Event::Swung(Move::Skill(SkillId::Roda)) => Sfx::SwingEdge,
        Event::Swung(Move::Skill(SkillId::Risco)) => Sfx::Return,
        Event::Swung(Move::Skill(SkillId::Badalada)) => Sfx::Perfect,
        Event::Swung(Move::Skill(SkillId::Desafio)) => Sfx::Charge,
        Event::Swung(Move::Skill(SkillId::Machadada)) => Sfx::SwingStone,
        Event::Swung(Move::Skill(SkillId::LaminaRubra)) => Sfx::SwingBlood,
        Event::Swung(Move::Skill(SkillId::Kunai)) => Sfx::SwingNeedle,
        Event::Swung(Move::Skill(SkillId::PassoSombrio)) => Sfx::SwingFang,
        Event::Swung(Move::Skill(SkillId::ChuvaDeFlechas)) => Sfx::SwingShaft,
        Event::Swung(Move::Skill(SkillId::TiroRecuado)) => Sfx::Return,
        Event::Swung(Move::Skill(SkillId::BolaDeFogo)) => Sfx::SwingPoker,
        Event::Swung(Move::Skill(SkillId::PrisaoDeGelo)) => Sfx::Shatter,
        Event::Swung(Move::Skill(SkillId::PalmaDeVento)) => Sfx::SwingMoon,
        Event::Swung(Move::Skill(SkillId::CemPunhos)) => Sfx::SwingJaw,
        Event::ShadowVanished { .. } | Event::Skill(SkillId::TiroRecuado) => Sfx::Dodge,
        Event::ShadowAppeared { .. } => Sfx::Hiss,
        Event::RainMarked { .. } => Sfx::Ready,
        Event::RainPulse { .. } => Sfx::SwingSting,
        Event::Shoved { .. } => Sfx::Block,
        Event::Swung(Move::Skill(id)) => Sfx::swing(id.sword().or(sword)?),
        Event::Swung(Move::Branch(laminas_core::branch::Branch::Kick)) => Sfx::Hit,
        Event::Swung(Move::Branch(laminas_core::branch::Branch::Fan)) => Sfx::SwingShaft,
        Event::Swung(Move::Branch(laminas_core::branch::Branch::Orbit)) => Sfx::SwingMoon,
        Event::Swung(mv) if melee_voice(*mv, sword).is_some() => melee_voice(*mv, sword)?,
        Event::Swung(_) => Sfx::swing(sword?),
        Event::PerfectDodge { .. } => Sfx::Perfect,
        Event::Finished { .. } => Sfx::Finish,
        Event::Trick { kind: EnemyKind::Stag, .. } => Sfx::Bellow,
        Event::Beast { kick: true, .. } => Sfx::SwingStone,
        Event::Beast { kind: EnemyKind::BoneArcher, .. } => Sfx::Bowstring,
        Event::Beast { kind: EnemyKind::Lantern, .. } => Sfx::FireBreath,
        Event::Beast { .. } => Sfx::Hooves,
        Event::Crashed { .. } => Sfx::TreeThud,
        Event::Scorched { .. } => Sfx::Hurt,
        Event::Trick { .. } | Event::Lance { .. } => Sfx::Trick,
        Event::ThornsRose { .. } => Sfx::Roots,
        Event::Emerged { .. } | Event::PoolBroken { .. } => Sfx::Burst,
        Event::Drank { .. } => Sfx::Rise,
        Event::Returned { .. } | Event::Thrown { .. } => Sfx::Return,
        Event::Landed { .. } | Event::ShotBroken { .. } => Sfx::Hit,
        Event::Charged(_) => Sfx::Charge,
        Event::Caught { .. } => Sfx::SwingNeedle,
        // As adagas se afiam a cada esquiva: o sino a toda hora cansaria.
        Event::SoulReady(SwordId::DuasIrmas) => return None,
        Event::SoulReady(_) | Event::Glint => Sfx::Ready,
        Event::Burst { .. } | Event::Blast { .. } => Sfx::Burst,
        Event::RampartRaised { .. } => Sfx::Rise,
        Event::RampartBroken { .. } | Event::Smashed { .. } => Sfx::Shatter,
        Event::Rooted { .. } | Event::Skill(SkillId::Roseira) => Sfx::Roots,
        Event::Endured { .. } => Sfx::Hurt,
        Event::Hit { .. } | Event::Quake { .. } => Sfx::Hit,
        Event::Blocked | Event::Parried | Event::EnemyBlocked { .. } | Event::ArenaLocked => {
            Sfx::Block
        }
        Event::Dodged => Sfx::Dodge,
        Event::PlayerHurt { .. } => Sfx::Hurt,
        Event::LevelUp(_) | Event::SwordLevel { .. } | Event::Rested | Event::Prayed(true) => {
            Sfx::LevelUp
        }
        Event::SwordFound(_) => Sfx::SwordFound,
        // O toque é do instante da queda. A coleta não o repete.
        Event::Dropped { rarity, .. } => prize_sound(*rarity),
        Event::OrbGained { orb, .. } => prize_sound(crate::craft::orb_grade(*orb)),
        Event::Scrapped { .. } => Sfx::Shatter,
        Event::Promoted(_) => Sfx::Return,
        Event::Treasure(_) => Sfx::Block,
        Event::Rematch | Event::TrialWave(_) => Sfx::Rise,
        Event::SealBroken { .. } => Sfx::Shatter,
        Event::SealTouched(_) => Sfx::Block,
        Event::Checkpoint | Event::FireLit(_) => Sfx::Ready,
        Event::Rode(_) | Event::WayOpened(_) => Sfx::Rise,
        Event::Sparks { .. } => Sfx::Burst,
        Event::Relic { effect, .. } => match effect {
            Effect::GhostCut => Sfx::Return,
            Effect::Echo => Sfx::Burst,
            Effect::Ruin => Sfx::Shatter,
            Effect::Harvest | Effect::LastThread | Effect::Bastion => Sfx::Ready,
            Effect::RedDrop | Effect::LiveStep | Effect::SteelBreath => Sfx::Ready,
            Effect::SharpSwap => Sfx::Burst,
            Effect::ThickHide => Sfx::Block,
            Effect::SecondChance => Sfx::Rise,
            Effect::EtherealBody => Sfx::Ready,
        },
        Event::Spat { .. }
        | Event::Breathed { .. }
        | Event::Shed { .. }
        | Event::Surfaced { .. } => Sfx::Hiss,
        Event::Burrowed { .. } | Event::Ringed { .. } => Sfx::Slither,
        Event::Cracked { .. } => Sfx::Rise,
        Event::Swelled { .. } => Sfx::Croak,
        Event::RingBroken { .. } => Sfx::Shatter,
        Event::Crushed { .. } => Sfx::Finish,
        Event::Poisoned | Event::VenomBurst { .. } | Event::Spores { .. } => Sfx::Venom,
        Event::LotusCut { .. } => Sfx::Ready,
        Event::FlaskDrank(FlaskKind::Life) => Sfx::SipLife,
        Event::FlaskDrank(FlaskKind::Mana) => Sfx::SipMana,
        Event::DrinkBroken(_) => Sfx::Shatter,
        Event::FlaskFilled(_) => Sfx::Ready,
        Event::FlaskRefused(_) => Sfx::Block,
        Event::WardBroken => Sfx::WardBreak,
        Event::WardRising => Sfx::WardRise,
        Event::WardFull => Sfx::WardFull,
        _ => return None,
    })
}

/// Os sons carregados. Um que falhe fica mudo, e o jogo segue.
pub struct Audio {
    sounds: Vec<Option<Sound>>,
}

impl Audio {
    pub async fn load(dir: &Path) -> (Self, Vec<String>) {
        let (mut sounds, mut warnings) = (Vec::new(), Vec::new());
        for file in Sfx::FILES {
            let sound = match std::fs::read(dir.join(file)) {
                Ok(bytes) => load_sound_from_bytes(&bytes)
                    .await
                    .map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            sounds.push(
                sound
                    .map_err(|e| warnings.push(format!("{file}: {e}")))
                    .ok(),
            );
        }
        (Audio { sounds }, warnings)
    }

    /// `volume` vai de 0 a 10.
    pub fn play(&self, sfx: Sfx, volume: u8) {
        for (layer, gain) in sfx.layers() {
            if let (Some(sound), 1..) = (&self.sounds[layer as usize], volume) {
                let params = PlaySoundParams {
                    looped: false,
                    volume: (f32::from(volume) / 10.0).powi(2) * gain,
                };
                play_sound(sound, params);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::math::Vec2;

    use super::*;

    #[test]
    fn every_moment_has_its_sound_and_file() {
        let pos = Vec2::ZERO;
        let hit = Event::Hit {
            id: 0,
            pos,
            amount: 1,
            heavy: false,
            crit: false,
        };
        let moments = [
            (Event::Swung(Move::Light(1)), Sfx::Swing),
            (hit, Sfx::Hit),
            (Event::Blocked, Sfx::Block),
            (Event::Dodged, Sfx::Dodge),
            (Event::PlayerHurt { amount: 1 }, Sfx::Hurt),
            (Event::LevelUp(2), Sfx::LevelUp),
            (Event::SwordFound(SwordId::Agulha), Sfx::SwordFound),
            (Event::Charged(2), Sfx::Charge),
            (Event::RampartRaised { pos }, Sfx::Rise),
            (Event::Smashed { pos }, Sfx::Shatter),
            (Event::PerfectDodge { pos }, Sfx::Perfect),
            (Event::Returned { pos }, Sfx::Return),
            (Event::Lance { pos }, Sfx::Trick),
            (Event::ThornsRose { pos }, Sfx::Roots),
            (Event::PoolBroken { pos }, Sfx::Burst),
            (Event::Spat { pos }, Sfx::Hiss),
            (Event::Poisoned, Sfx::Venom),
            (Event::Surfaced { pos }, Sfx::Hiss),
            (Event::Swelled { pos }, Sfx::Croak),
            (Event::Burrowed { pos }, Sfx::Slither),
        ];
        for (event, sfx) in moments {
            let sword = Some(SwordId::VentoRaso);
            assert_eq!(sound_for(&event, sword), Some(sfx), "{event:?}");
        }
        for file in Sfx::FILES {
            assert!(
                crate::root().join("assets/sounds").join(file).exists(),
                "{file}"
            );
        }
    }

    #[test]
    fn flask_events_use_existing_sounds() {
        for kind in FlaskKind::ALL {
            assert!(sound_for(&Event::FlaskDrank(kind), None).is_some());
            assert!(sound_for(&Event::DrinkBroken(kind), None).is_some());
            assert!(sound_for(&Event::FlaskFilled(kind), None).is_some());
            assert!(sound_for(&Event::FlaskRefused(kind), None).is_some());
        }
    }

    #[test]
    fn the_shield_breaking_rising_and_filling_sound_apart() {
        let ward = [Event::WardBroken, Event::WardRising, Event::WardFull];
        let sounds = ward.map(|event| sound_for(&event, None).expect("o escudo tem som"));
        assert_eq!(sounds, [Sfx::WardBreak, Sfx::WardRise, Sfx::WardFull]);
        for voice in sounds.into_iter().chain([Sfx::SipLife, Sfx::SipMana]) {
            let layers = voice.layers();
            assert_eq!(layers.len(), 2, "{voice:?}");
            assert!(layers.iter().all(|(sfx, gain)| sfx.layers().len() == 1 && *gain > 0.0));
        }
    }

    #[test]
    fn each_sword_swings_with_its_own_sound() {
        let swing = Event::Swung(Move::Light(1));
        let sounds = SwordId::ALL.map(|id| sound_for(&swing, Some(id)).unwrap());
        for (i, sound) in sounds.iter().enumerate() {
            assert!(!sounds[..i].contains(sound), "{sound:?} se repete");
        }
    }

    #[test]
    fn new_skills_each_have_a_fitting_sound() {
        let skills = [
            SkillId::Roda,
            SkillId::Risco,
            SkillId::Badalada,
            SkillId::Desafio,
            SkillId::Machadada,
            SkillId::LaminaRubra,
        ];
        let sounds = skills.map(|id| {
            sound_for(&Event::Swung(Move::Skill(id)), None)
                .unwrap_or_else(|| panic!("{id:?} sem som"))
        });
        for (i, sound) in sounds.iter().enumerate() {
            assert!(!sounds[..i].contains(sound), "{sound:?} se repete");
        }
    }

    #[test]
    fn class_fx_cues_do_not_depend_on_the_equipped_weapon() {
        let pos = laminas_core::math::vec2(1.0, 2.0);
        for event in [
            Event::ShadowVanished { pos }, Event::ShadowAppeared { pos },
            Event::RainMarked { pos, radius: 30.0 }, Event::RainPulse { pos, radius: 30.0 },
            Event::Shoved { pos },
        ] {
            assert!(sound_for(&event, None).is_some(), "{event:?}");
        }
        for skill in SkillId::ALL.into_iter().skip(14) {
            let event = Event::Swung(Move::Skill(skill));
            assert!(sound_for(&event, None).is_some(), "{skill:?}");
            assert_eq!(sound_for(&event, None), sound_for(&event, Some(SwordId::Agulha)));
        }
    }
}

#[cfg(test)]
mod melee_sounds {
    use laminas_core::math::Vec2;

    use super::*;

    #[test]
    fn honing_on_every_dodge_does_not_ring_the_ready_bell() {
        let ready = Event::SoulReady(SwordId::DuasIrmas);
        assert_eq!(sound_for(&ready, Some(SwordId::DuasIrmas)), None);
        let full = Event::SoulReady(SwordId::CaminhoLongo);
        assert_eq!(sound_for(&full, Some(SwordId::CaminhoLongo)), Some(Sfx::Ready));
    }

    #[test]
    fn the_three_weapons_sound_apart_in_each_move() {
        let swing = |sword, mv| sound_for(&Event::Swung(mv), Some(sword)).unwrap();
        for sword in [SwordId::DuasIrmas, SwordId::CaminhoLongo, SwordId::MaosVazias] {
            let light = swing(sword, Move::Light(1));
            assert_ne!(swing(sword, Move::Heavy), light, "{sword:?}");
        }
        let knee = swing(SwordId::MaosVazias, Move::Branch(Branch::Knee));
        assert_ne!(knee, swing(SwordId::MaosVazias, Move::Branch(Branch::Flurry)));
        let pos = Vec2::ZERO;
        assert!(sound_for(&Event::Caught { pos }, Some(SwordId::DuasIrmas)).is_some());
    }

    #[test]
    fn every_mixed_voice_is_made_of_sounds_that_exist() {
        for voice in [Sfx::SwingTwin, Sfx::SwingPole, Sfx::SwingFist] {
            let layers = voice.layers();
            assert_eq!(layers.len(), 2, "{voice:?}");
            assert!(layers.iter().all(|(sfx, gain)| sfx.layers().len() == 1 && *gain > 0.0));
        }
        assert_eq!(Sfx::Hit.layers(), [(Sfx::Hit, 1.0)]);
    }
}
