use crate::math::{Dir8, Vec2};
use crate::player::{PLAYER_HALF, PLAYER_RADIUS};
use crate::world::{Event, World};

impl World {
    pub(crate) fn shadow_step(&mut self, dir: Vec2, events: &mut Vec<Event>) {
        let from = self.player.pos;
        let target = self
            .aimed(90.0)
            .and_then(|id| self.enemies.iter().find(|e| e.id == id));
        if let Some(enemy) = target {
            let gap = self.data.foe(enemy).size + PLAYER_RADIUS + 1.0;
            let behind = if enemy.dir == Vec2::ZERO {
                dir
            } else {
                enemy.dir.normalized() * -1.0
            };
            // Da retaguarda para os lados, até achar espaço para o corpo inteiro.
            for n in 0..32 {
                let angle = ((n + 1) / 2) as f32 * std::f32::consts::PI / 16.0;
                let side = behind.turned(if n % 2 == 0 { angle } else { -angle });
                let at = enemy.pos + side * gap;
                if self.map.passable(from, at)
                    && !self.map.blocked(at, PLAYER_HALF)
                    && self.map.clear(at, enemy.pos)
                {
                    self.player.pos = at;
                    break;
                }
            }
            if let Some(facing) = Dir8::from_vec(enemy.pos - self.player.pos) {
                self.player.facing = facing;
            }
        } else {
            self.player.pos = self.map.slide(from, PLAYER_HALF, dir * 50.0);
        }
        events.push(Event::ShadowAppeared {
            pos: self.player.pos,
        });
    }
}
