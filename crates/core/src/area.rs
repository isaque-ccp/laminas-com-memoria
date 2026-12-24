//! O que as skills de área fazem antes de cortar. Vale a partir de qualquer ponto, para o Pavio usar
//! da marca no chão.

use crate::math::Vec2;
use crate::player::PLAYER_HALF;
use crate::skill::{DESAFIO_PULL_RADIUS, DESAFIO_SPOT, MACHADADA_RADIUS, SkillId};
use crate::world::{Event, World};

impl World {
    /// O começo do corte de `skill` em `from`, mirando `dir`.
    pub(crate) fn open_area(
        &mut self,
        skill: SkillId,
        from: Vec2,
        dir: Vec2,
        events: &mut Vec<Event>,
    ) {
        match skill {
            SkillId::Desafio => self.pull(from, dir, events),
            SkillId::Machadada => events.push(Event::Landed {
                pos: from,
                radius: MACHADADA_RADIUS,
            }),
            _ => {}
        }
    }

    /// Puxa inimigos comuns a até `DESAFIO_PULL_RADIUS` para a frente de `from`, sem cruzar paredes.
    fn pull(&mut self, from: Vec2, dir: Vec2, events: &mut Vec<Event>) {
        let spot = self.map.slide(from, PLAYER_HALF, dir * DESAFIO_SPOT);
        for enemy in &mut self.enemies {
            if enemy.hp <= 0.0 || enemy.airborne() || enemy.elite() {
                continue;
            }
            if (enemy.pos - from).length() > DESAFIO_PULL_RADIUS {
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
}
