//! As faixas já chegam com volume igualado e a emenda do loop pronta.
use crate::{app::App, render::Canvas, scenery::Region, screens::Screen};
use laminas_core::data::EnemyKind;
use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Theme {
    Vila,
    Floresta,
    Ruinas,
    Forja,
    Carmesim,
    Pantano,
    Bragar,
    Akane,
    Murasaki,
}

impl Theme {
    const ALL: [Self; 9] = [
        Self::Vila,
        Self::Floresta,
        Self::Ruinas,
        Self::Forja,
        Self::Carmesim,
        Self::Pantano,
        Self::Bragar,
        Self::Akane,
        Self::Murasaki,
    ];

    fn battle(self) -> bool {
        matches!(self, Self::Bragar | Self::Akane | Self::Murasaki)
    }

    fn area(region: Region) -> Self {
        match region {
            Region::Village => Self::Vila,
            Region::Edge
            | Region::Thicket
            | Region::Meadow
            | Region::Grove
            | Region::Heart => Self::Floresta,
            Region::Cemetery | Region::Ruins => Self::Ruinas,
            Region::Arena | Region::Foundry | Region::Forge => Self::Forja,
            Region::Garden | Region::Palace => Self::Carmesim,
            Region::Swamp | Region::Nest => Self::Pantano,
        }
    }
}

// O corpo do chefe já existe no castelo antes da luta. Só o bloqueio ativa world.boss.
// Ao morrer, o jogador ainda passa dois segundos na sala até o retorno à porta.
fn wanted(app: &App, region: impl FnOnce() -> Region) -> Option<Theme> {
    if matches!(
        app.screen,
        Screen::Title | Screen::ClassSelect | Screen::Saves | Screen::ConfirmErase | Screen::Quit
    ) {
        return None;
    }
    let session = app.session.as_ref()?;
    let world = &session.world;
    if !world.player.alive() || session.farewell.as_ref().is_some_and(|f| !f.over()) {
        return None;
    }
    Some(match world.boss.as_ref().map(|boss| boss.kind) {
        Some(EnemyKind::Bragar) => Theme::Bragar,
        Some(EnemyKind::Akane) => Theme::Akane,
        Some(EnemyKind::Murasaki) => Theme::Murasaki,
        _ => Theme::area(region()),
    })
}

#[derive(Default)]
struct Selection {
    active: Option<Theme>,
    candidate: Option<Theme>,
    elapsed: f32,
}

impl Selection {
    fn update(&mut self, next: Option<Theme>, dt: f32) -> Option<Theme> {
        if self.candidate != next {
            self.candidate = next;
            self.elapsed = 0.0;
        }
        self.elapsed += dt;
        // Filtra pequenas ilhas de terreno e idas e voltas na fronteira.
        if self.active.is_none_or(Theme::battle)
            || next.is_none_or(Theme::battle)
            || self.elapsed >= 0.30
        {
            self.active = next;
        }
        self.active
    }
}

struct Track {
    theme: Theme,
    sound: Sound,
    level: f32,
}

pub struct Music {
    tracks: Vec<Track>,
    selection: Selection,
    trace: bool,
}

impl Music {
    pub async fn load(dir: &Path) -> Self {
        let mut tracks = Vec::new();
        for theme in Theme::ALL {
            let path = dir.join(format!("{theme:?}.wav"));
            let Ok(bytes) = std::fs::read(&path) else {
                eprintln!("Música indisponível: {}", path.display());
                continue;
            };
            match load_sound_from_bytes(&bytes).await {
                Ok(sound) => tracks.push(Track {
                    theme,
                    sound,
                    level: 0.0,
                }),
                Err(e) => eprintln!("{}: {e}", path.display()),
            }
        }
        Self {
            tracks,
            selection: Selection::default(),
            trace: std::env::args().any(|s| s == "--log-trilhas"),
        }
    }

    pub fn update(&mut self, app: &App, canvas: &Canvas, seconds: f32) {
        let dt = seconds.clamp(0.0, 0.1);
        let next = wanted(app, || {
            canvas.player_region(&app.session.as_ref().unwrap().world)
        });
        let active = self.selection.update(next, dt);
        let master = (f32::from(app.settings.volume) / 10.0).powi(2);
        let menu = if matches!(app.screen, Screen::Playing | Screen::Door(_) | Screen::Fire(_)) {
            1.0
        } else {
            0.55
        };
        let celestial = app.session.as_ref().map_or(0, |s| s.celestial);
        let duck = 1.0 - 0.7 * (celestial as f32 / 35.0).min(1.0);
        for track in &mut self.tracks {
            let target = active == Some(track.theme);
            let attack = if track.theme.battle() { 0.24 } else { 0.72 };
            let release =
                if active.is_none() || active.is_some_and(Theme::battle) || track.theme.battle() {
                    0.22
                } else {
                    0.72
                };
            let before = track.level;
            track.level = if target {
                (before + dt / attack).min(1.0)
            } else {
                (before - dt / release).max(0.0)
            };
            if track.level == 0.0 {
                if before > 0.0 {
                    stop_sound(&track.sound);
                    if self.trace {
                        println!("Trilha - {:?}", track.theme);
                    }
                }
                continue;
            }
            let gain = if track.theme.battle() { 0.46 } else { 0.36 };
            let volume =
                master * duck * menu * gain * (track.level * std::f32::consts::FRAC_PI_2).sin();
            if before == 0.0 {
                play_sound(
                    &track.sound,
                    PlaySoundParams {
                        looped: true,
                        volume,
                    },
                );
                if self.trace {
                    println!("Trilha + {:?}", track.theme);
                }
            } else {
                set_sound_volume(&track.sound, volume);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{controls::Latch, session::Session};
    use laminas_core::{
        data::ClassId, input::Input, lands::Place, map::Marker, player::Action, world::World,
    };
    #[test]
    fn areas_and_borders() {
        use Region::*;
        for (a, b) in [
            (Edge, Thicket),
            (Grove, Heart),
            (Cemetery, Ruins),
            (Arena, Forge),
            (Foundry, Forge),
            (Garden, Palace),
            (Swamp, Nest),
        ] {
            assert_eq!(Theme::area(a), Theme::area(b));
        }
        let mut s = Selection::default();
        assert_eq!(s.update(Some(Theme::Vila), 0.01), Some(Theme::Vila));
        assert_eq!(s.update(Some(Theme::Floresta), 0.15), Some(Theme::Vila));
        assert_eq!(s.update(Some(Theme::Floresta), 0.16), Some(Theme::Floresta));
        assert_eq!(s.update(Some(Theme::Akane), 0.01), Some(Theme::Akane));
        assert_eq!(s.update(None, 0.01), None);
    }

    #[test]
    fn door_battle_death_victory_and_rematch() {
        let root = crate::root();
        let mut app = App::new(
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
            std::env::temp_dir().join(format!("teste-trilhas-{}", std::process::id())),
        );
        assert_eq!(wanted(&app, || Region::Village), None);
        app.screen = Screen::Playing;
        for (castle, marker, region, theme) in [
            (Place::Forge, Marker::Arena, Region::Forge, Theme::Bragar),
            (
                Place::Palace,
                Marker::Clearing,
                Region::Palace,
                Theme::Akane,
            ),
            (Place::Nest, Marker::Throne, Region::Nest, Theme::Murasaki),
        ] {
            let mut world = World::new_game(
                app.data.clone(),
                crate::load_lands(&root).unwrap(),
                ClassId::Ronin,
                1,
            );
            world.flags.vassals = [true; EnemyKind::VASSALS.len()];
            world.travel(castle, &mut Vec::new());
            let center = world.map.first(marker).unwrap();
            world.player.pos = world.map.doorstep().unwrap();
            app.session = Some(Session::new(world));
            let check = |a: &App| wanted(a, || region);
            let tick = |a: &mut App| {
                a.session
                    .as_mut()
                    .unwrap()
                    .tick(&mut Latch::default(), &a.texts)
            };
            tick(&mut app);
            assert_eq!(check(&app), Some(Theme::area(region)));
            app.session.as_mut().unwrap().world.player.pos = center;
            tick(&mut app);
            assert_eq!(check(&app), Some(theme));
            let p = &mut app.session.as_mut().unwrap().world.player;
            p.hp = 0.0;
            p.action = Action::Dead;
            assert_eq!(check(&app), None);
            for _ in 0..150 {
                tick(&mut app);
            }
            assert_eq!(check(&app), Some(Theme::area(region)));
            app.session.as_mut().unwrap().world.player.pos = center;
            tick(&mut app);
            assert_eq!(check(&app), Some(theme));
            let w = &mut app.session.as_mut().unwrap().world;
            w.enemies.iter_mut().find(|e| e.kind.boss()).unwrap().hp = 0.0;
            tick(&mut app);
            assert_eq!(check(&app), None);
            for _ in 0..300 {
                tick(&mut app);
            }
            assert_eq!(check(&app), Some(Theme::area(region)));
            let mut latch = Latch::default();
            latch.read(Input {
                interact: true,
                ..Input::default()
            });
            let session = app.session.as_mut().unwrap();
            session.world.player.pos = center;
            session.tick(&mut latch, &app.texts);
            assert_eq!(check(&app), Some(theme), "a revanche");
        }
    }
}
