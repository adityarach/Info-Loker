//! Short local pedestrian routes. Re-plan only when a corridor is blocked.
use crate::motion::{Body, Contacts};
use bevy::prelude::*;
use il_world::ColliderBox;
use std::{cmp::Reverse, collections::BinaryHeap};

const STEP: f32 = 0.32;
const WIDTH: i32 = 33;
const CELLS: usize = (WIDTH * WIDTH) as usize;
const START: usize = CELLS / 2;

#[derive(Default)]
pub struct Detour {
    route: Vec<Vec2>,
    refresh: f32,
    intent: Vec2,
}

impl Detour {
    #[allow(clippy::too_many_arguments)]
    pub fn heading(
        &mut self,
        id: Entity,
        p: Vec2,
        goal: Vec2,
        dt: f32,
        sidewalk: bool,
        contacts: &Contacts,
        boxes: &[ColliderBox],
    ) -> Vec2 {
        let aim = (goal - p).normalize_or_zero();
        let open = |q: Vec2| {
            (!sidewalk || (5.43..=7.88).contains(&q.y.abs()))
                && contacts.clear(id, Body::Person, q, 0., boxes)
        };
        let line = |q: Vec2| {
            let n = (p.distance(q) / 0.19).ceil().max(1.) as usize;
            (1..=n).all(|i| open(p.lerp(q, i as f32 / n as f32)))
        };
        self.refresh -= dt;
        if aim.dot(self.intent) < 0.25 {
            self.route.clear();
            self.refresh = 0.;
        }
        self.intent = aim;
        while self.route.last().is_some_and(|q| q.distance(p) < 0.19) {
            self.route.pop();
        }
        let clear = line(p + (goal - p).clamp_length_max(1.65));
        if clear && (self.route.is_empty() || self.refresh <= 0.) {
            self.route.clear();
            return aim;
        }
        if self.refresh <= 0. {
            self.route = search(p, goal, open);
            self.refresh = if self.route.is_empty() { 0.18 } else { 0.55 };
        }
        // Smooth corners by skipping intermediate cells only when the full
        // segment is free. Keep the first part of a bypass while passing.
        if let Some((i, &target)) = self
            .route
            .iter()
            .enumerate()
            .find(|(_, q)| p.distance(**q) <= 1.42 && line(**q))
        {
            let d = (target - p).normalize_or_zero();
            self.route.truncate(i + 1);
            return d;
        }
        if line(p + (goal - p).clamp_length_max(0.34)) {
            return aim;
        }
        Vec2::ZERO
    }
}

fn search(p: Vec2, goal: Vec2, open: impl Fn(Vec2) -> bool) -> Vec<Vec2> {
    let delta = (goal - p).clamp_length_max(3.84);
    let target = p + delta;
    let point = |i: usize| {
        p + Vec2::new(
            (i as i32 % WIDTH - WIDTH / 2) as f32,
            (i as i32 / WIDTH - WIDTH / 2) as f32,
        ) * STEP
    };
    let heuristic = |i| (point(i).distance(target) * 10. / STEP) as i32;
    let mut queue = BinaryHeap::new();
    let mut cost = [i32::MAX; CELLS];
    let mut prev = [START; CELLS];
    let mut free = [None; CELLS];
    let mut pass = |i: usize| *free[i].get_or_insert_with(|| open(point(i)));
    cost[START] = 0;
    queue.push(Reverse((heuristic(START), 0, START)));
    let mut best = START;
    while let Some(Reverse((_, g, i))) = queue.pop() {
        if cost[i] != g {
            continue;
        }
        if heuristic(i) < heuristic(best) {
            best = i;
        }
        if heuristic(i) <= 6 || g > 185 {
            break;
        }
        let (x, y) = (i as i32 % WIDTH, i as i32 / WIDTH);
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            if !(0..WIDTH).contains(&(x + dx)) || !(0..WIDTH).contains(&(y + dy)) {
                continue;
            }
            let next = (i as i32 + dy * WIDTH + dx) as usize;
            let diagonal = dx != 0 && dy != 0;
            let lane = delta.normalize_or_zero().perp_dot(point(next) - p);
            // Prefer passing on the left, so approaching walkers choose opposite sides.
            let score = g + if diagonal { 14 } else { 10 } + if lane > 0.10 { 2 } else { 0 };
            if score >= cost[next] || !pass(next) {
                continue;
            }
            if diagonal
                && (!pass((i as i32 + dx) as usize) || !pass((i as i32 + dy * WIDTH) as usize))
            {
                continue;
            }
            cost[next] = score;
            prev[next] = i;
            queue.push(Reverse((score + heuristic(next), score, next)));
        }
    }
    let mut path = Vec::new();
    while best != START {
        path.push(point(best));
        best = prev[best];
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pedestrians_pass_each_other_and_a_blocked_shopfront() {
        let mut people = [
            (
                Entity::from_bits(1),
                Vec2::new(-4., 6.5),
                1.,
                Detour::default(),
            ),
            (
                Entity::from_bits(2),
                Vec2::new(4., 6.5),
                -1.,
                Detour::default(),
            ),
        ];
        let mut map = Contacts::default();
        let boxes = [ColliderBox::from_center(1.95, 6.1, 0.48, 0.59, 2.)];
        for (id, p, _, _) in &people {
            map.place(*id, Body::Person, *p, 0.);
        }
        for _ in 0..225 {
            for (id, p, sign, nav) in &mut people {
                let dir = nav.heading(
                    *id,
                    *p,
                    *p + Vec2::new(*sign * 3., 6.5 - p.y),
                    0.04,
                    true,
                    &map,
                    &boxes,
                );
                *p = map.walk(*id, *p, dir * 0.052, &boxes);
                assert!(map.clear(*id, Body::Person, *p, 0., &boxes));
                map.place(*id, Body::Person, *p, 0.);
            }
        }
        for (_, p, sign, _) in people {
            assert!(p.x * sign > 4., "blocked at {p:?}");
        }
    }
}
