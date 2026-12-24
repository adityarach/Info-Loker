//! Proyeksi koordinat WGS84 (lat/lon) ke bidang lokal meter (tangent equirectangular).
//! Akurat hingga skala sentimeter pada Region Pack ±2–4 km.

use crate::model::{GeoBbox, Vec2};

const EARTH_RADIUS_M: f64 = 6_378_137.0;

#[derive(Clone, Copy, Debug)]
pub struct LocalProjection {
    pub origin_lat: f64,
    pub origin_lon: f64,
    cos_lat: f64,
}

impl LocalProjection {
    pub fn from_bbox(bbox: GeoBbox) -> Self {
        let (origin_lat, origin_lon) = bbox.center();
        Self {
            origin_lat,
            origin_lon,
            cos_lat: origin_lat.to_radians().cos(),
        }
    }

    pub fn project(&self, lat: f64, lon: f64) -> Vec2 {
        let x = (lon - self.origin_lon).to_radians() * EARTH_RADIUS_M * self.cos_lat;
        let y = (lat - self.origin_lat).to_radians() * EARTH_RADIUS_M;
        Vec2 { x, y }
    }
}

/// Penyederhanaan polyline Douglas-Peucker (toleransi dalam meter).
pub fn simplify_polyline(points: &[Vec2], tolerance: f64) -> Vec<Vec2> {
    if points.len() <= 2 || tolerance <= 0.0 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    dp_step(
        points,
        0,
        points.len() - 1,
        tolerance * tolerance,
        &mut keep,
    );
    points
        .iter()
        .enumerate()
        .filter_map(|(i, &p)| keep[i].then_some(p))
        .collect()
}

fn dp_step(points: &[Vec2], first: usize, last: usize, tol_sq: f64, keep: &mut [bool]) {
    if last <= first + 1 {
        return;
    }
    let a = points[first];
    let b = points[last];
    let mut max_d_sq = -1.0;
    let mut max_idx = first;
    for (i, &p) in points.iter().enumerate().take(last).skip(first + 1) {
        let d_sq = dist_sq_to_segment(p, a, b);
        if d_sq > max_d_sq {
            max_d_sq = d_sq;
            max_idx = i;
        }
    }
    if max_d_sq > tol_sq {
        keep[max_idx] = true;
        dp_step(points, first, max_idx, tol_sq, keep);
        dp_step(points, max_idx, last, tol_sq, keep);
    }
}

fn dist_sq_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let len_sq = abx * abx + aby * aby;
    if len_sq < 1e-12 {
        let dx = p.x - a.x;
        let dy = p.y - a.y;
        return dx * dx + dy * dy;
    }
    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / len_sq).clamp(0.0, 1.0);
    let proj_x = a.x + t * abx;
    let proj_y = a.y + t * aby;
    let dx = p.x - proj_x;
    let dy = p.y - proj_y;
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_projects_to_zero() {
        let bbox = GeoBbox {
            min_lat: -6.2,
            min_lon: 106.8,
            max_lat: -6.18,
            max_lon: 106.82,
        };
        let proj = LocalProjection::from_bbox(bbox);
        let (lat, lon) = bbox.center();
        let p = proj.project(lat, lon);
        assert!(p.x.abs() < 1e-6 && p.y.abs() < 1e-6);
    }

    #[test]
    fn simplify_removes_collinear_points() {
        let pts = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 5.0, y: 0.1 },
            Vec2 { x: 10.0, y: 0.0 },
        ];
        let out = simplify_polyline(&pts, 0.5);
        assert_eq!(out.len(), 2);
    }
}
