use crate::math::{Vec2, ticks};
use crate::player::AttackState;
use crate::skill::CHUVA_RADIUS;
use crate::strike::Blow;
use crate::world::{Event, World};

const PULSES: u32 = 5;

#[derive(Clone, Debug)]
pub(crate) struct Rain {
    pos: Vec2,
    attack: AttackState,
    blow: Blow,
    next: u64,
    left: u32,
}

impl World {
    pub(crate) fn rain_mark(&self, dir: Vec2) -> Vec2 {
        self.aimed(130.0)
            .and_then(|id| self.enemies.iter().find(|e| e.id == id))
            .map_or(self.player.pos + dir * 90.0, |e| e.pos)
    }

    pub(crate) fn start_rain(
        &mut self,
        pos: Vec2,
        attack: AttackState,
        blow: Blow,
        events: &mut Vec<Event>,
    ) {
        events.push(Event::RainMarked {
            pos,
            radius: CHUVA_RADIUS * (1.0 + blow.ail.area),
        });
        self.rains.push(Rain {
            pos,
            attack,
            blow,
            next: self.steps + u64::from(ticks(0.35)),
            left: PULSES,
        });
    }

    pub(crate) fn tick_rain(&mut self, events: &mut Vec<Event>) {
        let mut rains = std::mem::take(&mut self.rains);
        for rain in &mut rains {
            if self.steps < rain.next {
                continue;
            }
            events.push(Event::RainPulse {
                pos: rain.pos,
                radius: CHUVA_RADIUS * (1.0 + rain.blow.ail.area),
            });
            let blow = rain.blow.sharpened(&self.player).braced(&self.player);
            self.melee(rain.attack.clone(), rain.pos, blow, events);
            rain.next += u64::from(ticks(1.0) / PULSES);
            rain.left -= 1;
        }
        rains.retain(|r| r.left > 0);
        self.rains = rains;
    }
}
