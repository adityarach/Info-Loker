//! Metres in XZ. Resolve each actor against the latest poses, never the previous frame.
use crate::district::{WORLD_MAX, WORLD_MIN, ground_height};
use crate::state::GameSession;
use crate::world_view::{ParkableMotor, Player, WorldColliders};
use bevy::prelude::*;
use il_world::ColliderBox;

#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub enum Body {
    Person,
    Bike,
    Van,
    Angkot,
    Ambulance,
}

#[derive(Clone, Copy)]
struct Disc {
    owner: Entity,
    p: Vec2,
    r: f32,
}

#[derive(Resource, Default)]
pub struct Contacts {
    discs: Vec<Disc>,
}

pub fn direction(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}
pub fn angle(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}
pub fn follow(yaw: f32, target: f32, rate: f32, dt: f32) -> f32 {
    let delta = target - yaw;
    yaw + delta.sin().atan2(delta.cos()) * (1. - (-rate * dt).exp())
}

impl Body {
    fn footprint(self) -> (f32, f32, i32) {
        match self {
            Self::Person => (0.398, 0., 0),
            Self::Bike => (0.425, 0.398, 2),
            _ => (1.065, 0.63, 2),
        }
    }

    // Four smaller circles protect the corners of each bumper through tight turns.
    fn discs(self, p: Vec2, yaw: f32) -> impl Iterator<Item = (Vec2, f32)> {
        let (r, gap, n) = self.footprint();
        let f = direction(yaw);
        let side = Vec2::new(-f.y, f.x);
        let corners = if n > 0 && self != Self::Bike { 4 } else { 0 };
        (-n..=n)
            .map(move |i| (p + f * (gap * i as f32), r))
            .chain((0..corners).map(move |i| {
                let front = if i < 2 { 1. } else { -1. };
                let right = if i % 2 == 0 { 1. } else { -1. };
                (p + f * (1.879 * front) + side * (0.584 * right), 0.463)
            }))
    }

    pub fn pose(self, p: Vec2, yaw: f32) -> Transform {
        let f = direction(yaw);
        let side = Vec2::new(-f.y, f.x);
        let (wb, track) = if self == Self::Bike {
            (0.645, 0.0)
        } else {
            (1.32, 0.78)
        };
        let height = |v: Vec2| ground_height(v.x, v.y);
        let patch = |a: f32, b: f32| height(p + f * wb * a + side * track * b);
        let (l, r, bl, br) = (
            patch(1., -1.),
            patch(1., 1.),
            patch(-1., -1.),
            patch(-1., 1.),
        );
        let pitch = ((l + r - bl - br) / (4. * wb)).atan();
        let roll = ((r + br - l - bl) / (4. * track.max(0.01))).atan();
        Transform::from_xyz(p.x, (l + r + bl + br) * 0.25, p.y).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            yaw,
            pitch,
            roll,
        ))
    }
}

pub fn camera_limit(focus: Vec3, offset: Vec3, radius: f32, boxes: &[ColliderBox]) -> f32 {
    let mut limit = 1_f32;
    for b in boxes {
        let mut enter = 0_f32;
        let mut leave = limit;
        for (origin, delta, lo, hi) in [
            (focus.x, offset.x, b.min_x - radius, b.max_x + radius),
            (focus.z, offset.z, b.min_z - radius, b.max_z + radius),
            (focus.y, offset.y, -1., b.max_y + 0.30),
        ] {
            if delta.abs() < 1e-5 {
                if origin < lo || origin > hi {
                    leave = -1.;
                    break;
                }
            } else {
                let a = (lo - origin) / delta;
                let c = (hi - origin) / delta;
                enter = enter.max(a.min(c));
                leave = leave.min(a.max(c));
            }
        }
        if enter <= leave && enter > 0. {
            limit = enter;
        }
    }
    limit.max(0.22 / offset.length().max(0.22))
}

impl Contacts {
    pub fn remove(&mut self, id: Entity) {
        self.discs.retain(|d| d.owner != id);
    }
    pub fn place(&mut self, id: Entity, kind: Body, pos: Vec2, yaw: f32) {
        self.discs.retain(|b| b.owner != id);
        self.discs
            .extend(kind.discs(pos, yaw).map(|(p, r)| Disc { owner: id, p, r }));
    }

    fn project(&self, id: Entity, mut p: Vec2, r: f32, boxes: &[ColliderBox]) -> Vec2 {
        for b in boxes {
            if b.contains_point_xz(p.x, p.y, r) {
                b.push_circle_out(&mut p.x, &mut p.y, r);
            }
        }
        for d in &self.discs {
            if id == d.owner {
                continue;
            }
            let offset = p - d.p;
            if offset.length_squared() < (r + d.r).powi(2) {
                p = d.p + offset.try_normalize().unwrap_or(Vec2::X) * (r + d.r + 0.001);
            }
        }
        p
    }

    pub fn clear(&self, id: Entity, kind: Body, p: Vec2, yaw: f32, boxes: &[ColliderBox]) -> bool {
        kind.discs(p, yaw).all(|(q, r)| {
            !boxes.iter().any(|b| {
                let nearest = Vec2::new(q.x.clamp(b.min_x, b.max_x), q.y.clamp(b.min_z, b.max_z));
                q.distance_squared(nearest) < (r - 0.0001).powi(2)
            }) && !self
                .discs
                .iter()
                .any(|d| id != d.owner && q.distance_squared(d.p) < (r + d.r - 0.0001).powi(2))
        })
    }

    // Only for a restored pose or a reset queue. A previous save can put
    // a vehicle inside newly added scenery or the initial traffic.
    fn recover(&self, id: Entity, kind: Body, p: Vec2, yaw: f32, boxes: &[ColliderBox]) -> Vec2 {
        let bound = if kind == Body::Person {
            WORLD_MAX - 1.
        } else {
            WORLD_MAX - 3.
        };
        let p = p.clamp(Vec2::splat(-bound), Vec2::splat(bound));
        if self.clear(id, kind, p, yaw, boxes) {
            return p;
        }
        for i in 1..=64 {
            for j in 0..24 {
                let q = p + Vec2::from_angle(j as f32 * std::f32::consts::TAU / 24.)
                    * (i as f32 * 0.25);
                if q.abs().max_element() <= bound && self.clear(id, kind, q, yaw, boxes) {
                    return q;
                }
            }
        }
        p
    }

    pub fn walking_room(&self, id: Entity, p: Vec2, heading: Vec2, boxes: &[ColliderBox]) -> f32 {
        if heading == Vec2::ZERO {
            return 0.;
        }
        for (distance, ratio) in [(0.24, 0.33), (0.52, 0.65), (0.85, 0.86)] {
            if !self.clear(id, Body::Person, p + heading * distance, 0., boxes) {
                return ratio;
            }
        }
        1.
    }

    pub fn walk(&self, id: Entity, mut p: Vec2, delta: Vec2, boxes: &[ColliderBox]) -> Vec2 {
        let steps = (delta.length() / 0.13).ceil().max(1.) as u32;
        for _ in 0..steps {
            let mut next = p + delta / steps as f32;
            for _ in 0..6 {
                let q = self
                    .project(id, next, Body::Person.footprint().0, boxes)
                    .clamp(Vec2::splat(WORLD_MIN + 1.), Vec2::splat(WORLD_MAX - 1.));
                if next.distance_squared(q) < 1e-8 {
                    break;
                }
                next = q;
            }
            if self.clear(id, Body::Person, next, 0., boxes) {
                p = next
            }
        }
        p
    }

    pub fn exit(&self, id: Entity, p: Vec2, yaw: f32, boxes: &[ColliderBox]) -> Option<Vec2> {
        let f = direction(yaw);
        let side = Vec2::new(-f.y, f.x);
        // On Indonesia's left-hand lanes the pavement is on the left.
        for sign in [-1., 1.] {
            for along in [0.68, 0., -0.75, -1.48] {
                let q = p + f * along + side * sign * 1.68;
                if q.abs().max_element() < WORLD_MAX - 1.
                    && self.clear(id, Body::Person, q, 0., boxes)
                {
                    return Some(q);
                }
            }
        }
        [p - f * 3., p + f * 3.].into_iter().find(|q| {
            q.abs().max_element() < WORLD_MAX - 1. && self.clear(id, Body::Person, *q, 0., boxes)
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn drive(
        &self,
        id: Entity,
        mut p: Vec2,
        mut yaw: f32,
        mut speed: f32,
        steer: f32,
        dt: f32,
        boxes: &[ColliderBox],
    ) -> (Vec2, f32, f32) {
        // Bicycle model. Sample both steering and travel so a long frame cannot skip a pedestrian.
        let steps = (speed.abs() * dt / 0.12).ceil().max(1.) as u32;
        let distance = speed * dt / steps as f32;
        for _ in 0..steps {
            let heading = yaw + steer * distance * crate::transit::curvature(speed);
            let next = p + direction((yaw + heading) * 0.5) * distance;
            if next.abs().max_element() > WORLD_MAX - 3.
                || !self.clear(id, Body::Van, next, heading, boxes)
            {
                speed = 0.;
                break;
            }
            p = next;
            yaw = heading;
        }
        (p, yaw, speed)
    }
}

#[allow(clippy::type_complexity)]
pub fn collect_contacts(
    mut session: ResMut<GameSession>,
    mut contacts: ResMut<Contacts>,
    colliders: Res<WorldColliders>,
    mut actors: Query<
        (
            Entity,
            &Body,
            &mut Transform,
            Option<&mut Visibility>,
            Option<&mut ParkableMotor>,
            Option<&mut crate::parking::Customer>,
            Option<&crate::world_view::DistrictHidden>,
        ),
        (Without<Player>, Without<crate::jakarta::Flow>),
    >,
    player: Single<Entity, With<Player>>,
) {
    contacts.discs.clear();
    // The other service vehicle is at its depot on transport shifts.
    let hide_angkot =
        session.run.job_id == "supir_ambulans" && session.phase != crate::state::GamePhase::Jakarta;
    let hide_ambulance = session.is_angkot_job();
    let parked_offsite = |kind: Body| {
        (kind == Body::Angkot && hide_angkot) || (kind == Body::Ambulance && hide_ambulance)
    };
    for (id, body, mut tf, mut vis, motor, customer, hidden) in &mut actors {
        if hidden.is_some_and(|h| h.0) {
            continue;
        }
        if matches!(body, Body::Angkot | Body::Ambulance) {
            let absent = parked_offsite(*body);
            if let Some(v) = vis.as_deref_mut() {
                *v = if absent {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
            if absent {
                continue;
            }
        }
        if *body == Body::Person
            && vis.as_deref() == Some(&Visibility::Hidden)
            && customer.is_none()
        {
            continue;
        }
        let doorstep = if let Some(mut c) = customer {
            if session.reset_parking {
                c.on_foot = false;
                c.doorstep = None;
                c.velocity = Vec2::ZERO;
                if let Some(v) = vis.as_deref_mut() {
                    *v = Visibility::Hidden;
                }
                continue;
            }
            if !c.on_foot {
                continue;
            }
            c.doorstep
        } else {
            None
        };
        if let Some(mut m) = motor {
            if session.reset_parking {
                *tf = m.reset();
            }
            if m.pending() {
                if let Some(v) = vis.as_deref_mut() {
                    *v = Visibility::Hidden;
                }
                continue;
            }
            if let Some(v) = vis.as_deref_mut() {
                *v = Visibility::Inherited;
            }
        }
        let (p, yaw) = match body {
            Body::Angkot => (session.angkot_pos, session.angkot_yaw),
            Body::Ambulance => (session.amb_pos, session.amb_yaw),
            _ => (
                doorstep.unwrap_or_else(|| tf.translation.xz()),
                tf.rotation.to_euler(EulerRot::YXZ).0,
            ),
        };
        contacts.place(id, *body, p, yaw);
    }
    if session.reset_parking {
        for (id, kind, _, _, _, _, hidden) in &mut actors {
            if parked_offsite(*kind) || hidden.is_some_and(|h| h.0) {
                continue;
            }
            let (pos, yaw) = match kind {
                Body::Ambulance => (session.amb_pos, session.amb_yaw),
                Body::Angkot => (session.angkot_pos, session.angkot_yaw),
                _ => continue,
            };
            let q = contacts.recover(id, *kind, pos, yaw, &colliders.boxes);
            if *kind == Body::Ambulance {
                session.amb_pos = q;
            } else {
                session.angkot_pos = q;
            }
            contacts.place(id, *kind, q, yaw);
        }
    }
    session.reset_parking = false;
    if !session.driving_angkot && !session.driving_ambulans {
        session.player_pos = contacts.recover(
            *player,
            Body::Person,
            session.player_pos,
            0.,
            &colliders.boxes,
        );
        contacts.place(*player, Body::Person, session.player_pos, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_frame_cannot_cross_fence_or_person() {
        let mut map = Contacts::default();
        let agent = Entity::from_bits(11);
        let npc = Entity::from_bits(12);
        let fence = [ColliderBox::from_center(0., 0., 0.06, 4., 1.)];
        assert!(map.walk(agent, Vec2::NEG_X * 4., Vec2::X * 8., &fence).x < -0.45);
        map.place(npc, Body::Person, Vec2::ZERO, 0.);
        assert!(map.walk(agent, Vec2::NEG_X * 4., Vec2::X * 8., &[]).x < -0.79);
        let (p, _, v) = map.drive(agent, Vec2::Y * 5., 0., 19., 0., 0.5, &[]);
        assert!(p.y > 2.6);
        assert_eq!(v, 0.);
    }
    #[test]
    fn all_bays_and_stops_have_room() {
        use crate::district::*;
        let boxes = build_district_colliders();
        let mut map = Contacts::default();
        let van = Entity::from_bits(91);
        let walker = Entity::from_bits(80);
        for (i, &(p, yaw, car)) in PARKING_BAYS.iter().enumerate() {
            let id = Entity::from_bits(20 + i as u64);
            let kind = if car { Body::Van } else { Body::Bike };
            for z in [crate::world_view::entry_z(car), 11.4, p.y] {
                let center = Vec2::new(p.x, z);
                assert!(
                    map.clear(id, kind, center, yaw, &boxes),
                    "bay {i} at {center}"
                );
                map.place(id, kind, center, yaw);
            }
        }
        for p in [PLAYER_SPAWN_POS, HOME_INTERACT_POS, PARKING_DUTY_POS] {
            assert!(map.clear(walker, Body::Person, p, 0., &boxes), "{p}");
        }
        for (stop, _) in ANGKOT_STOPS {
            let bay = Vec2::new(stop.x, stop.y.signum() * 3.76);
            let yaw = std::f32::consts::FRAC_PI_2;
            assert!(map.clear(van, Body::Van, bay, yaw, &boxes));
            map.place(van, Body::Van, bay, yaw);
            assert!(map.exit(walker, bay, yaw, &boxes).is_some());
        }
    }

    #[test]
    fn turn_reverse_and_reload_respect_bumper_edges() {
        let mut map = Contacts::default();
        let van = Entity::from_bits(17);
        let other = Entity::from_bits(18);
        let post = [ColliderBox::from_center(0.84, 2.17, 0.05, 0.05, 1.)];
        assert!(!map.clear(van, Body::Van, Vec2::ZERO, 0., &post));
        let q = map.recover(van, Body::Van, Vec2::ZERO, 0., &post);
        assert!(map.clear(van, Body::Van, q, 0., &post));
        map.place(other, Body::Bike, Vec2::new(0., 4.), 0.);
        let (p, yaw, speed) = map.drive(van, Vec2::ZERO, 0., -6., 1., 0.6, &[]);
        assert_eq!(speed, 0.);
        assert!(map.clear(van, Body::Van, p, yaw, &[]));
        assert!(follow(3.12, -3.12, 7., 0.1) > 3.12);
    }

    #[test]
    fn blocked_door_uses_other_side() {
        let mut map = Contacts::default();
        map.place(Entity::from_bits(5), Body::Van, Vec2::ZERO, 0.);
        let wall = [ColliderBox::from_center(1.68, 0., 0.3, 4., 2.)];
        let p = map
            .exit(Entity::from_bits(6), Vec2::ZERO, 0., &wall)
            .unwrap();
        assert!(p.x < -1.45);
    }
}
