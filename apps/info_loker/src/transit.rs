//! Lajur kiri koridor kerja. Jarak s bertambah ke timur di sisi utara,
//! lalu mengikuti kedua putaran. Peta dan bantuan setir memakai kurva yang sama.
use crate::{
    district::{AMB_BAY_POS, ANGKOT_STOPS, HOME_INTERACT_POS},
    motion::direction,
    state::GameSession,
};
use bevy::prelude::*;
use std::f32::consts::PI;

pub const TURN_X: f32 = 96.;
pub const LANE: f32 = -AMB_BAY_POS.y;
const HALF: f32 = TURN_X * 2. + PI * LANE;

fn station(p: Vec2) -> f32 {
    if p.x.abs() > TURN_X {
        let side = p.x.signum();
        let angle = (p.x.abs() - TURN_X).atan2(-p.y * side);
        return if side > 0. { 0. } else { HALF } + 2. * TURN_X + angle * LANE;
    }
    if p.y > 0. {
        HALF + TURN_X - p.x
    } else {
        TURN_X + p.x
    }
}

fn centerline(s: f32) -> Vec2 {
    let s = s.rem_euclid(2. * HALF);
    let (a, side) = if s >= HALF { (s - HALF, -1.) } else { (s, 1.) };
    if a <= TURN_X * 2. {
        Vec2::new(a - TURN_X, -LANE) * side
    } else {
        let angle = (a - TURN_X * 2.) / LANE;
        Vec2::new(TURN_X + LANE * angle.sin(), -LANE * angle.cos()) * side
    }
}

pub fn berth(p: Vec2) -> Vec2 {
    Vec2::new(p.x, LANE * p.y.signum())
}

pub fn remaining(from: Vec2, goal: Vec2) -> f32 {
    let delta = (station(goal) - station(from)).rem_euclid(2. * HALF);
    // Keep a small overshoot within the same bay instead of sending the driver round again.
    if delta > 2. * HALF - 2.4 {
        from.distance(goal)
    } else {
        from.distance(centerline(station(from))) + delta
    }
}

pub fn route(path: &mut Vec<Vec2>, from: Vec2, goal: Vec2) {
    let s = station(from);
    let distance = (station(goal) - s).rem_euclid(2. * HALF);
    path.clear();
    path.push(from);
    if distance <= 2. * HALF - 2.4 {
        for i in (1..distance.ceil() as usize).rev() {
            path.push(centerline(s + distance - i as f32));
        }
    }
    path.push(goal);
}

pub fn aligned(pos: Vec2, yaw: f32, goal: Vec2) -> bool {
    (pos.x - goal.x).abs() <= 2.35
        && (pos.y - goal.y).abs() <= 0.95
        && direction(yaw).x * -goal.y.signum() > 0.92
}

pub fn curvature(speed: f32) -> f32 {
    // Tight low-speed lock for the signed U-turns, progressively less lock at speed.
    0.352 / (1. + speed.abs() * 0.095)
}

pub fn assist(p: Vec2, yaw: f32, speed: f32, goal: Vec2, dt: f32) -> (f32, f32) {
    let s = station(p);
    let aim = centerline(s + 2.1) - p;
    let turn = -direction(yaw).perp_dot(aim) * 2. / aim.length_squared().max(0.1);
    let slow = (TURN_X - p.x.abs()).min(remaining(p, goal));
    let limit = (2.4 + (slow - 3.).max(0.) * 0.78).min(13.8);
    let v = speed.min(limit.max(speed - 20. * dt));
    ((turn / curvature(v)).clamp(-1., 1.), v)
}

impl GameSession {
    pub fn transport_goal(&self) -> Vec2 {
        if self.shift_work_fraction() >= 1. && !self.angkot_overtime() {
            berth(HOME_INTERACT_POS)
        } else if self.driving_ambulans {
            if self.amb_has_patient {
                AMB_BAY_POS
            } else {
                berth(self.amb_call_pos)
            }
        } else {
            berth(ANGKOT_STOPS[self.angkot_target_stop].0)
        }
    }

    pub fn transferring(&self) -> bool {
        (self.driving_ambulans && matches!(self.amb_patient_phase, 1 | 3))
            || (self.driving_angkot && self.boarding_time > 0.)
    }

    pub fn can_enter_ambulance(&self) -> bool {
        self.run.job_id == "supir_ambulans" && self.player_pos.distance(self.amb_pos) <= 4.8
    }

    pub fn can_enter_angkot(&self) -> bool {
        self.is_angkot_job() && self.player_pos.distance(self.angkot_pos) <= 4.8
    }

    pub fn driving_hint(&self) -> String {
        let (p, yaw) = if self.driving_ambulans {
            (self.amb_pos, self.amb_yaw)
        } else {
            (self.angkot_pos, self.angkot_yaw)
        };
        let goal = self.transport_goal();
        if self.police_pullover_timer > 0. {
            return "Dihentikan Polantas! Terobos lampu merah — Denda Rp 50.000.".into();
        }
        if self.transferring() {
            return "Tunggu sampai pintu bebas. Rem terkunci otomatis.".into();
        }
        if self.driving_angkot && self.angkot_fuel <= 0.1 {
            return "BBM habis. [F] turun, isi BBM di pangkalan angkot.".into();
        }
        if aligned(p, yaw, goal) {
            return if self.shift_work_fraction() >= 1. && !self.angkot_overtime() {
                "[Spasi] rem, [F] turun, lalu [E] di kos untuk gajian (atau [Y] narik lembur!)."
                    .into()
            } else {
                "Tahan [Spasi] sampai berhenti. Tunggu penumpang turun & naik.".into()
            };
        }
        if self.shift_work_fraction() >= 1. && !self.angkot_overtime() && remaining(p, goal) > 10. {
            return "Target 3 halte tercapai! Pulang lewat rute kuning [W]+[R], atau tekan [Y] lanjut narik 6 halte.".into();
        }
        if self.wrong_way {
            return "Kembali ke lajur kiri mengikuti panah kuning.".into();
        }
        if remaining(p, goal) < 10. {
            return "Menepi ke kotak kuning. Tahan [Spasi] sampai berhenti.".into();
        }
        if p.x.abs() >= TURN_X - 10. && (p.x * direction(yaw).x > 0. || p.x.abs() > TURN_X) {
            return "Putar balik ke kanan. Tahan [W] + [R] untuk bantuan setir.".into();
        }
        "[W] gas · [A/D] setir · Tahan [R] bantu setir · [Spasi] rem".into()
    }
}

pub fn controls(game: &GameSession, keys: &ButtonInput<KeyCode>, dt: f32) -> (f32, f32) {
    if game.transferring() || game.police_pullover_timer > 0. {
        return (0., 0.);
    }
    let (p, yaw, v, gas, reverse, limit) = if game.driving_ambulans {
        (game.amb_pos, game.amb_yaw, game.amb_speed, 16., 12., 19.)
    } else {
        (
            game.angkot_pos,
            game.angkot_yaw,
            game.angkot_speed,
            12.,
            10.,
            14.5,
        )
    };
    let down = |a, b| keys.pressed(a) || keys.pressed(b);
    let steer = if down(KeyCode::KeyA, KeyCode::ArrowLeft) {
        1.
    } else if down(KeyCode::KeyD, KeyCode::ArrowRight) {
        -1.
    } else {
        0.
    };
    let has_fuel = game.driving_ambulans || game.angkot_fuel > 0.1;
    let speed = if keys.pressed(KeyCode::Space) {
        (v.abs() - dt * 24.).max(0.) * v.signum()
    } else if has_fuel && down(KeyCode::KeyW, KeyCode::ArrowUp) {
        (v + gas * dt).min(limit)
    } else if has_fuel && down(KeyCode::KeyS, KeyCode::ArrowDown) {
        (v - reverse * dt).max(-6.)
    } else {
        if v.abs() < 0.1 {
            0.
        } else {
            v * (-3.5 * dt).exp()
        }
    };
    if keys.pressed(KeyCode::KeyR) && speed > 0. && steer == 0. {
        let (turn, limited) = assist(p, yaw, speed, game.transport_goal(), dt);
        (turn, limited.max(0.))
    } else {
        (steer, speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{district::*, motion::Contacts};
    #[test]
    fn service_loop_is_driveable_at_different_frame_rates() {
        let boxes = build_district_colliders();
        let contacts = Contacts::default();
        for dt in [1. / 120., 1. / 60., 1. / 30., 0.08] {
            let mut pos = ANGKOT_BAY_POS;
            let mut yaw = AMB_BAY_YAW;
            let mut speed = 0.;
            for (target, _) in ANGKOT_STOPS[1..]
                .iter()
                .chain(AMB_CALLS.iter())
                .chain([(AMB_BAY_POS, ""), (HOME_INTERACT_POS, "")].iter())
            {
                let goal = berth(*target);
                for _ in 0..(45. / dt) as usize {
                    if aligned(pos, yaw, goal) {
                        break;
                    }
                    let (steer, v) = assist(pos, yaw, speed + 16. * dt, goal, dt);
                    (pos, yaw, speed) =
                        contacts.drive(Entity::from_bits(7), pos, yaw, v, steer, dt, &boxes);
                    assert!(
                        speed > 0. && pos.y.abs() < 4.1,
                        "blocked at {pos:?} on way to {goal:?} dt={dt}"
                    );
                }
                assert!(aligned(pos, yaw, goal), "missed {goal:?} at {pos:?}");
                speed = 0.;
            }
        }
    }

    #[test]
    fn opposite_stop_goes_around_the_end_of_the_corridor() {
        let mut path = Vec::new();
        let first = berth(ANGKOT_STOPS[1].0);
        let second = berth(ANGKOT_STOPS[2].0);
        route(&mut path, first, second);
        assert!(path.iter().any(|p| p.x > TURN_X + 3.));
        assert!(path.windows(2).all(|p| p[0].distance(p[1]) < 1.01));
        assert!(remaining(first, second) > 35.);
        assert!(!aligned(first, AMB_BAY_YAW, second));
        assert!(!aligned(second, AMB_BAY_YAW, second));
    }
}
