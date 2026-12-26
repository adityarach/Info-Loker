//! A single route shared by the street markers, minimap and full map.
//! Bake the walkable grid once. Recompute costs only when the destination changes.
use crate::{
    district::{WORLD_MAX, ground_height},
    state::{GamePhase, GameSession},
    world_view::WorldColliders,
};
use bevy::prelude::*;
use il_world::ColliderBox;
use std::{cmp::Reverse, collections::BinaryHeap};

const HALF: i32 = WORLD_MAX as i32 - 1;
const W: i32 = HALF * 2 + 1;
const COUNT: usize = (W * W) as usize;
const OFFSETS: [i32; 8] = [1, -1, W, -W, 1 + W, 1 - W, -1 + W, -1 - W];

fn point(i: usize) -> Vec2 {
    Vec2::new((i as i32 % W - HALF) as f32, (i as i32 / W - HALF) as f32)
}
fn index(p: Vec2) -> usize {
    let q = p
        .round()
        .clamp(Vec2::splat(-HALF as f32), Vec2::splat(HALF as f32))
        .as_ivec2();
    ((q.y + HALF) * W + q.x + HALF) as usize
}
#[derive(Resource, Default)]
pub struct Route {
    open: Vec<bool>,
    costs: Vec<i32>,
    next: Vec<usize>,
    key: Option<usize>,
    paved: Vec<bool>,
    pub path: Vec<Vec2>,
}

impl Route {
    fn bake(&mut self, boxes: &[ColliderBox]) {
        self.open = (0..COUNT)
            .map(|i| {
                let p = point(i);
                !boxes.iter().any(|b| b.contains_point_xz(p.x, p.y, 0.48))
            })
            .collect();
        self.costs = vec![i32::MAX; COUNT];
        self.next = (0..COUNT).collect();
    }
    fn bake_district(&mut self, boxes: &[ColliderBox], district: crate::state::DistrictId) {
        self.key = None;
        self.bake(boxes);
        let stop = crate::local::stop(district);
        self.paved = (0..COUNT)
            .map(|i| {
                let p = point(i);
                stop.paved(p) || ground_height(p.x, p.y) > 0.
            })
            .collect();
    }

    fn refresh(&mut self, from: Vec2, to: Vec2, driving: bool) {
        if driving {
            crate::transit::route(&mut self.path, from, to);
            return;
        }
        let goal = index(to);
        if self.key != Some(goal) {
            self.key = Some(goal);
            self.costs.fill(i32::MAX);
            let mut queue = BinaryHeap::new();
            // A destination may be a sign, wall or vehicle; approach its nearest free pavement.
            let end = (0..COUNT)
                .filter(|&i| self.open[i])
                .min_by_key(|&i| (point(i).distance_squared(to) * 100.) as i32)
                .unwrap_or(goal);
            self.costs[end] = 0;
            self.next[end] = end;
            queue.push(Reverse((0, end)));
            while let Some(Reverse((cost, i))) = queue.pop() {
                if cost != self.costs[i] {
                    continue;
                }
                let p = point(i).abs();
                let across = p.min_element();
                let zebra = (p.max_element() - 6.5).abs() <= 1.;
                let weight = if across <= 5. && !zebra {
                    8
                } else if across > 7.5 && !self.paved.get(i).copied().unwrap_or(false) {
                    3
                } else {
                    1
                };
                for offset in OFFSETS {
                    let j = (i as i32 + offset) as usize;
                    if j >= COUNT || !self.open[j] || (j % W as usize).abs_diff(i % W as usize) > 1
                    {
                        continue;
                    }
                    let diag = offset.abs() != W && offset.abs() != 1;
                    if diag
                        && (!self.open[i / W as usize * W as usize + j % W as usize]
                            || !self.open[j / W as usize * W as usize + i % W as usize])
                    {
                        continue;
                    }
                    let value = cost + weight * if diag { 14 } else { 10 };
                    if value >= self.costs[j] {
                        continue;
                    }
                    self.costs[j] = value;
                    self.next[j] = i;
                    queue.push(Reverse((value, j)));
                }
            }
        }
        let mut i = index(from);
        if self.costs[i] == i32::MAX {
            i = (0..COUNT)
                .filter(|&k| self.costs[k] != i32::MAX)
                .min_by_key(|&k| (point(k).distance_squared(from) * 100.) as i32)
                .unwrap_or(i);
        }
        self.path.clear();
        self.path.push(from);
        while self.costs[i] != i32::MAX && self.next[i] != i {
            i = self.next[i];
            self.path.push(point(i));
        }
        self.path.push(to);
    }
}

#[derive(Component)]
pub struct BoardingBay;

#[derive(Component)]
pub struct Waypoint(usize);

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgba(1., 0.78, 0.08, 0.98),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let bar = meshes.add(Cuboid::new(0.40, 0.014, 0.115));
    let edge = meshes.add(Cuboid::new(0.455, 0.010, 0.176));
    let outline = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.12, 0.035),
        unlit: true,
        ..default()
    });
    // A bumper-length outline shows where to brake without obscuring lane markings.
    let long = meshes.add(Cuboid::new(6., 0.012, 0.115));
    let short = meshes.add(Cuboid::new(0.115, 0.012, 2.3));
    commands
        .spawn((BoardingBay, Transform::default(), Visibility::Hidden))
        .with_children(|bay| {
            for side in [-1., 1.] {
                for (mesh, x, z) in [(&long, 0., side * 1.15), (&short, side * 3., 0.)] {
                    bay.spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(gold.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(x, 0., z),
                    ));
                }
            }
        });
    for i in 0..10 {
        commands
            .spawn((Waypoint(i), Transform::default(), Visibility::Hidden))
            .with_children(|parent| {
                for side in [-1., 1.] {
                    parent.spawn((
                        Mesh3d(edge.clone()),
                        MeshMaterial3d(outline.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(side * 0.148, -0.008, 0.)
                            .with_rotation(Quat::from_rotation_y(-side * 0.59)),
                    ));
                    parent.spawn((
                        Mesh3d(bar.clone()),
                        MeshMaterial3d(gold.clone()),
                        bevy::light::NotShadowCaster,
                        Transform::from_xyz(side * 0.148, 0., 0.)
                            .with_rotation(Quat::from_rotation_y(-side * 0.59)),
                    ));
                }
            });
    }
}
type BayFilter = (With<BoardingBay>, Without<Waypoint>);
pub fn update(
    session: Res<GameSession>,
    world: Res<WorldColliders>,
    mut route: ResMut<Route>,
    mut markers: Query<(&Waypoint, &mut Transform, &mut Visibility)>,
    mut bay: Single<(&mut Transform, &mut Visibility), BayFilter>,
) {
    let driving = session.driving_angkot || session.driving_ambulans;
    *bay.1 = if driving && session.phase == GamePhase::Playing {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if !matches!(session.phase, GamePhase::Playing | GamePhase::Map) {
        for (_, _, mut v) in &mut markers {
            *v = Visibility::Hidden;
        }
        return;
    }
    if route.open.is_empty() || world.is_changed() {
        route.bake_district(&world.boxes, session.active_district);
    }
    let target = session
        .current_objective()
        .target_pos
        .unwrap_or(session.player_pos);
    if driving {
        bay.0.translation = Vec3::new(target.x, crate::district::ROAD_Y + 0.028, target.y);
    }
    route.refresh(session.player_pos, target, driving);
    let path = &route.path;
    // Anchor the chevrons to the destination, so walking does not move the paint.
    for (marker, mut tf, mut vis) in &mut markers {
        let k = 3 + path.len() % 3 + marker.0 * 3;
        if (!driving && marker.0 >= 6)
            || k + 2 >= path.len()
            || session.player_pos.distance(target) < 5.
            || session.phase != GamePhase::Playing
        {
            *vis = Visibility::Hidden;
            continue;
        }
        let p = path[k];
        let d = path[k + 1] - path[k - 1];
        *vis = Visibility::Inherited;
        let mut h = ground_height(p.x, p.y);
        if crate::local::stop(session.active_district).paved(p) {
            h = h.max(0.03);
        }
        tf.translation = Vec3::new(p.x, h + 0.041, p.y);
        tf.rotation = Quat::from_rotation_y(crate::motion::angle(d));
        tf.scale = Vec3::splat(if driving { 1.75 } else { 1. });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::district::*;
    #[test]
    fn district_detours_reach_the_counter_and_return_home() {
        use crate::motion::{Body, Contacts};
        let walker = Entity::from_bits(9);
        let contacts = Contacts::default();
        let mut route = Route::default();
        for id in crate::state::ALL_DISTRICTS {
            let boxes = crate::district_theme::district_boxes(id);
            route.bake_district(&boxes, id);
            let stop = crate::local::stop(id);
            let target = stop.counter();
            assert!(stop.paved(target));
            assert!(contacts.clear(walker, Body::Person, target, 0., &boxes));
            assert!(!contacts.clear(walker, Body::Person, stop.center, 0., &boxes));
            for (start, end) in [(PARKING_DUTY_POS, target), (target, HOME_INTERACT_POS)] {
                route.refresh(start, end, false);
                assert!(
                    route.path.iter().filter(|p| stop.paved(**p)).count() >= 3,
                    "{id:?}"
                );
                for pair in route.path.windows(2) {
                    assert!(pair[0].distance(pair[1]) < 2., "{id:?} gap {pair:?}");
                    for i in 0..=8 {
                        let p = pair[0].lerp(pair[1], i as f32 / 8.);
                        assert!(
                            contacts.clear(walker, Body::Person, p, 0., &boxes),
                            "{id:?} blocked at {p:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn shift_walk_both_ways_uses_crossings() {
        let mut route = Route::default();
        route.bake(&build_district_colliders());
        for (start, end) in [
            (PLAYER_SPAWN_POS, PARKING_DUTY_POS),
            (PARKING_DUTY_POS, HOME_INTERACT_POS),
        ] {
            route.refresh(start, end, false);
            assert!(route.path.len() > 25);
            assert!(route.path.windows(2).all(|s| s[0].distance(s[1]) < 2.));
            for p in &route.path {
                let q = p.abs();
                if q.min_element() < 4.9 {
                    assert!((q.max_element() - 6.5).abs() <= 1., "{p:?}");
                }
            }
        }
    }
}
