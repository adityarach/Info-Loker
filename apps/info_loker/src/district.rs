//! Distrik terkurasi Kota Gemah Ripah (100% tata letak nyata ala kota Indonesia, fiktif).
//! Menyediakan fungsi tunggal `ground_height(x, z)` agar SELURUH karakter, NPC, ban kendaraan,
//! dan properti menapak tepat di atas aspal, trotoar, paving, atau tanah (nol nembus/melayang!).

use bevy::prelude::*;
use il_world::ColliderBox;

pub const ROAD_HALF_W: f32 = 5.0;
pub const SIDEWALK_OUTER: f32 = 7.6;
pub const ROAD_Y: f32 = 0.06;
pub const SIDEWALK_Y: f32 = 0.16;
pub const PARKING_Y: f32 = 0.10;
pub const GROUND_Y: f32 = 0.0;

pub const WORLD_MIN: f32 = -62.0;
pub const WORLD_MAX: f32 = 62.0;

/// Area Lahan Parkir Pasar (Southeast block)
pub const PARKING_MIN: Vec2 = Vec2::new(10.0, 9.0);
pub const PARKING_MAX: Vec2 = Vec2::new(34.0, 27.0);

/// Posisi landmark penting di distrik.
pub const KOS_POS: Vec2 = Vec2::new(-18.0, -14.2);
pub const HOME_INTERACT_POS: Vec2 = Vec2::new(-18.0, -9.2);
pub const PLAYER_SPAWN_POS: Vec2 = Vec2::new(-14.6, -6.4);
pub const BOARD_POS: Vec2 = Vec2::new(-9.6, -7.2);
pub const BOARD_YAW: f32 = -1.05;
pub const WARUNG_POS: Vec2 = Vec2::new(-11.2, -11.4);
pub const PARKING_DUTY_POS: Vec2 = Vec2::new(18.0, 14.0);
pub const ANGKOT_BAY_POS: Vec2 = Vec2::new(16.0, -3.1);
pub const KLINIK_POS: Vec2 = Vec2::new(38.0, -14.0);
pub const TAMBANG_POS: Vec2 = Vec2::new(-38.0, 14.0);

/// 6 slot parkir motor/mobil di Lahan Parkir Pasar.
pub const PARKING_BAYS: [(Vec2, f32); 6] = [
    (Vec2::new(13.5, 13.5), 0.0),
    (Vec2::new(17.0, 13.5), 0.0),
    (Vec2::new(20.5, 13.5), 0.0),
    (Vec2::new(24.0, 13.5), 0.0),
    (Vec2::new(27.5, 13.5), 0.0),
    (Vec2::new(31.0, 13.5), 0.0),
];

/// Halte / titik jemput penumpang angkot sepanjang koridor utama.
pub const ANGKOT_STOPS: [(Vec2, &str); 4] = [
    (Vec2::new(16.0, -6.3), "Pangkalan Angkot Timur"),
    (Vec2::new(-12.0, -6.3), "Depan Papan Info Loker"),
    (Vec2::new(-36.0, -6.3), "Pertigaan Barat"),
    (Vec2::new(38.0, 6.3), "Seberang Klinik Harapan"),
];

/// Ketinggian permukaan tepat di `(x, z)` dalam meter.
/// Dipakai oleh pemain, NPC, kendaraan, dan properti.
pub fn ground_height(x: f32, z: f32) -> f32 {
    if z.abs() <= ROAD_HALF_W || x.abs() <= ROAD_HALF_W {
        return ROAD_Y;
    }
    if (PARKING_MIN.x..=PARKING_MAX.x).contains(&x) && (PARKING_MIN.y..=PARKING_MAX.y).contains(&z)
    {
        return PARKING_Y;
    }
    if z.abs() <= SIDEWALK_OUTER || x.abs() <= SIDEWALK_OUTER {
        return SIDEWALK_Y;
    }
    GROUND_Y
}

pub fn build_district_colliders() -> Vec<ColliderBox> {
    vec![
        // Kos Mawar (NW)
        ColliderBox::from_center(KOS_POS.x, KOS_POS.y, 3.6, 3.2, 5.2),
        // Warung Bu Sari (NW, tepat sebelah Kos Putra!)
        ColliderBox::from_center(WARUNG_POS.x, WARUNG_POS.y, 2.2, 1.5, 3.0),
        // Papan Info Loker
        ColliderBox::from_center(BOARD_POS.x, BOARD_POS.y, 1.35, 0.35, 3.0),
        // Deretan ruko NE (facing South +Z)
        ColliderBox::from_center(14.0, -14.0, 3.0, 4.0, 7.2),
        ColliderBox::from_center(21.0, -14.0, 3.0, 4.0, 7.2),
        ColliderBox::from_center(28.0, -14.0, 3.0, 4.0, 7.2),
        // Klinik Harapan (NE)
        ColliderBox::from_center(38.0, -14.0, 3.0, 4.0, 7.2),
        // Ruko SW (facing North -Z)
        ColliderBox::from_center(-15.0, 14.0, 3.0, 4.0, 7.2),
        ColliderBox::from_center(-22.0, 14.0, 3.0, 4.0, 7.2),
        ColliderBox::from_center(-29.0, 14.0, 3.0, 4.0, 7.2),
        // Kantor Tambang / Ruko Barat Daya
        ColliderBox::from_center(TAMBANG_POS.x, TAMBANG_POS.y, 3.0, 4.0, 7.2),
        // Ruko belakang Lahan Parkir (SE)
        ColliderBox::from_center(18.0, 32.5, 3.0, 4.0, 7.2),
        ColliderBox::from_center(26.0, 32.5, 3.0, 4.0, 7.2),
        // Pos Parkir (SE)
        ColliderBox::from_center(11.6, 29.0, 2.2, 1.5, 3.0),
        // Rumah/ruko tambahan NW & SW
        ColliderBox::from_center(-41.0, -14.0, 3.6, 3.2, 5.2),
        ColliderBox::from_center(46.0, 14.0, 3.0, 4.0, 7.2),
    ]
}
