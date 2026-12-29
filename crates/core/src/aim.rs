use crate::enemy::EntityId;
use crate::player::Action;
use crate::world::World;

impl World {
    pub(crate) fn aimed(&self, range: f32) -> Option<EntityId> {
        let from = self.player.pos;
        let dir = match &self.player.action {
            Action::Attack(attack) => attack.aim,
            _ => self.player.facing.vec(),
        };
        self.enemies
            .iter()
            .filter(|e| e.hp > 0.0 && !e.airborne())
            .filter_map(|e| {
                let to = e.pos - from;
                let far = to.length();
                (far <= range
                    && to.dot(dir) >= far * std::f32::consts::FRAC_1_SQRT_2
                    && self.map.clear(from, e.pos))
                .then_some((far, e.id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }
}
