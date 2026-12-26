//! O que as skills de área fazem antes de cortar. Vale a partir de qualquer ponto, para o Pavio usar
//! da marca no chão.

use crate::math::Vec2;
use crate::player::{PLAYER_HALF, PLAYER_RADIUS};
use crate::skill::{DESAFIO_PULL_RADIUS, DESAFIO_SPOT, FIST_REACH, MACHADADA_RADIUS, SkillId};
use crate::world::{Event, World};

impl World {
    /// O começo do corte de `skill` em `from`, mirando `dir`, com a área `grow` vezes maior.
    pub(crate) fn open_area(
        &mut self,
        skill: SkillId,
        (from, dir): (Vec2, Vec2),
        grow: f32,
        events: &mut Vec<Event>,
    ) {
        match skill {
            SkillId::Desafio => self.pull((from, dir), DESAFIO_PULL_RADIUS * grow, events),
            SkillId::Machadada => events.push(Event::Landed {
                pos: from,
                radius: MACHADADA_RADIUS * grow,
            }),
            _ => {}
        }
    }

    /// Puxa inimigos comuns a até `radius` para a frente de `from`, sem cruzar paredes.
    fn pull(&mut self, (from, dir): (Vec2, Vec2), radius: f32, events: &mut Vec<Event>) {
        let spot = self.map.slide(from, PLAYER_HALF, dir * DESAFIO_SPOT);
        for enemy in &mut self.enemies {
            if enemy.hp <= 0.0 || enemy.airborne() || enemy.elite() {
                continue;
            }
            if (enemy.pos - from).length() > radius {
                continue;
            }
            if !self.map.clear(from, enemy.pos) {
                continue;
            }
            let def = self.data.foe(enemy);
            let before = enemy.pos;
            enemy.rooted = 0;
            enemy.alert();
            enemy.shift(def, &self.map, spot - enemy.pos);
            if (enemy.pos - before).length() > 0.5 {
                events.push(Event::Pulled {
                    from: before,
                    to: enemy.pos,
                });
            }
        }
    }

    pub(crate) fn follow_fists(&mut self, aim: Vec2) -> Vec2 {
        let Some(id) = self.aimed(FIST_REACH + 12.0) else {
            return aim;
        };
        let from = self.player.pos;
        let target = self.enemies.iter().find(|e| e.id == id).unwrap();
        let dir = (target.pos - from).normalized();
        let next = self.map.slide(from, PLAYER_HALF, dir);
        let blocked = self.enemies.iter().any(|e| {
            let gap = (e.pos - next).length();
            e.hp > 0.0
                && !e.airborne()
                && gap < self.data.foe(e).size + PLAYER_RADIUS
                && gap < (e.pos - from).length()
        });
        if !blocked {
            self.player.pos = next;
        }
        dir
    }
}
