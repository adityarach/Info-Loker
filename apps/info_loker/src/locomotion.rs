//! Integrate acceleration analytically, including the distance covered between frames.
use crate::motion::{angle, direction, follow};
use bevy::prelude::*;

#[derive(Default)]
pub(crate) struct Footwork {
    velocity: Vec2,
    bank: f32,
}

impl Footwork {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn advance(&mut self, yaw: &mut f32, intent: Vec2, speed: f32, dt: f32) -> Vec2 {
        let before = *yaw;
        let forward = direction(before);
        let facing = forward.dot(intent);
        let moving = intent != Vec2::ZERO;
        if moving {
            // Turn on the planted foot before pushing off in reverse.
            let turn = follow(before, angle(intent), 12., dt) - before;
            *yaw += turn.clamp(-10.5 * dt, 10.5 * dt);
        }
        let mid = direction((before + *yaw) * 0.5);
        let alignment = ((mid.dot(intent) + 0.6) / 1.6).clamp(0., 1.);
        let goal = intent * speed * alignment;
        let response = if !moving || facing < -0.35 {
            16.
        } else if speed > 3. {
            7.5
        } else {
            12.
        };
        let decay = (-response * dt).exp();
        let step = goal * dt + (self.velocity - goal) * ((1. - decay) / response);
        self.velocity = goal + (self.velocity - goal) * decay;
        if !moving && self.velocity.length_squared() < 0.0004 {
            self.velocity = Vec2::ZERO;
        }
        let rate = (*yaw - before) / dt.max(0.0001);
        let tilt = (rate * self.velocity.length() * 0.009).clamp(-0.105, 0.105);
        self.bank += (tilt - self.bank) * (1. - (-10. * dt).exp());
        step
    }

    pub fn resolve(&mut self, requested: Vec2, moved: Vec2, yaw: f32) -> Quat {
        // Discard momentum into the wall, retaining the sliding component.
        let normal = (requested - moved).normalize_or_zero();
        if requested.distance_squared(moved) > 1e-8 {
            self.velocity -= normal * self.velocity.dot(normal).max(0.);
        }
        Quat::from_rotation_y(yaw) * Quat::from_rotation_z(self.bank)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(hz: usize) -> Vec2 {
        let mut motor = Footwork::default();
        let mut yaw = 0.;
        let mut p = Vec2::ZERO;
        for dir in [Vec2::NEG_Y, Vec2::X, Vec2::NEG_X, Vec2::ZERO] {
            for _ in 0..hz {
                let d = motor.advance(&mut yaw, dir, 5.65, 1. / hz as f32);
                p += d;
                assert!(motor.resolve(d, d, yaw).is_finite());
            }
        }
        p
    }
    #[test]
    fn sprint_turn_stop_has_consistent_travel() {
        let reference = path(144);
        for fps in [30, 60, 90] {
            assert!(path(fps).distance(reference) < 0.085);
        }
    }
    #[test]
    fn wall_cancels_push_but_preserves_slide() {
        let mut motor = Footwork {
            velocity: Vec2::new(2., 3.),
            bank: 0.,
        };
        motor.resolve(Vec2::new(0.02, 0.03), Vec2::new(0., 0.03), 0.);
        assert_eq!(motor.velocity, Vec2::new(0., 3.));
    }
}
