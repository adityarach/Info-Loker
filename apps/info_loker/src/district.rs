//! Koordinat dunia, permukaan dan tapak bangunan Kota Gemah Ripah.
use bevy::prelude::*;
use il_world::ColliderBox;

pub const ROAD_HALF_W: f32 = 5.0;
pub const SIDEWALK_OUTER: f32 = 7.6;
pub const ROAD_Y: f32 = 0.06;
pub const SIDEWALK_Y: f32 = 0.12;
pub const PARKING_Y: f32 = SIDEWALK_Y;
pub const GROUND_Y: f32 = 0.0;

/// Polisi tidur aspal parabolis tunggal di mulut kawasan Kos Putra / Gang Barat
/// (Permenhub-style: lebar 0.86m, tinggi puncak 8.5cm, celah drainase tepi kanstin).
pub const SPEED_BUMP_X: f32 = -26.0;
pub const SPEED_BUMP_HALF_W: f32 = 0.43;
pub const SPEED_BUMP_HEIGHT: f32 = 0.085;

/// Ketinggian angkatan parabolis polisi tidur pada `(x, z)` dalam meter.
pub fn speed_bump_lift(x: f32, z: f32) -> f32 {
    if z.abs() > ROAD_HALF_W - 0.24 {
        return 0.0;
    }
    let dx = (x - SPEED_BUMP_X).abs();
    if dx >= SPEED_BUMP_HALF_W {
        return 0.0;
    }
    let c = (dx / SPEED_BUMP_HALF_W * std::f32::consts::FRAC_PI_2).cos();
    SPEED_BUMP_HEIGHT * c * c
}

pub const WORLD_MIN: f32 = -136.0;
pub const WORLD_MAX: f32 = 136.0;
/// Jarak 4 Gerbang Batas Kota Gemah Ripah (Timur/Barat/Utara/Selatan).
pub const GATEWAY_EDGE: f32 = 126.5;

/// Koridor Jalan Layang Kemakmuran (z = 46 m, lebar gelagar 11,6 m).
/// Pilar diletakkan di luar aspal & trotoar NS (±9,8 m sebagai bentang jembatan utama 19,6 m)
/// serta diverifikasi bebas seluruh gang (`lanes`) dan bangunan (`plots`).
pub const VIADUCT_Z: f32 = 46.0;
pub const VIADUCT_PIER_XS: &[f32] = &[
    -116.0, -86.0, -64.0, -47.0, -28.0, -9.8, 9.8, 28.0, 56.0, 82.0, 110.0,
];

/// Mengembalikan `true` bila titik `(x, z)` aman (berjarak minimal `r + pad`) dari semua gang/jalur lokal.
pub fn lane_clearance(x: f32, z: f32, pad: f32) -> bool {
    let p = Vec2::new(x, z);
    for &[ax, az, bx, bz, r] in lanes() {
        let a = Vec2::new(ax, az);
        let d = Vec2::new(bx - ax, bz - az);
        let l2 = d.length_squared();
        let t = if l2 > 1e-6 {
            ((p - a).dot(d) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if p.distance(a + d * t) < r + pad {
            return false;
        }
    }
    true
}

/// Area Lahan Parkir Pasar (Southeast block)
pub const PARKING_MIN: Vec2 = Vec2::new(10.0, 7.6);
pub const PARKING_MAX: Vec2 = Vec2::new(34.0, 27.0);

/// Posisi landmark penting di distrik.
pub const KOS_POS: Vec2 = Vec2::new(-18.0, -14.2);
pub const HOME_INTERACT_POS: Vec2 = Vec2::new(-18.0, -9.2);
pub const PLAYER_SPAWN_POS: Vec2 = Vec2::new(-14.8, -6.3);
/// Papan di sisi warung menyisakan ruang untuk bangku dan pejalan kaki.
pub const BOARD_POS: Vec2 = Vec2::new(-8.32, -8.52);
pub const BOARD_YAW: f32 = -0.58;
pub const WARUNG_POS: Vec2 = Vec2::new(-11.91, -11.4);
pub const PARKING_DUTY_POS: Vec2 = Vec2::new(18.0, 15.6);
pub const KIOSK_POS: Vec2 = Vec2::new(10.76, 29.);
pub const KOPDUS_POS: Vec2 = Vec2::new(22.0, 31.4);
pub const ANGKOT_BAY_POS: Vec2 = Vec2::new(16.0, -3.55);
pub const REFUEL_POS: Vec2 = Vec2::new(13., -6.75);
pub const KLINIK_POS: Vec2 = Vec2::new(38.0, -14.0);
/// Bay ambulans berada di sisi KIRI jalan jalur Timur (LHT), tidak lagi di atas trotoar/lawan arah.
pub const AMB_BAY_POS: Vec2 = Vec2::new(38.0, -3.55);
pub const AMB_BAY_YAW: f32 = -std::f32::consts::FRAC_PI_2;
pub const TAMBANG_POS: Vec2 = Vec2::new(-38.0, 14.0);
/// 5 Landmark fungsional khas kota koridor Indonesia di sepanjang jalur utama Kota Gemah Ripah.
pub const SPBU_POS: Vec2 = Vec2::new(59.0, -14.2);
pub const MASJID_POS: Vec2 = Vec2::new(82.0, -16.2);
pub const SMK_POS: Vec2 = Vec2::new(72.0, 16.5);
pub const TERMINAL_POS: Vec2 = Vec2::new(-48.5, 14.0);
pub const KELURAHAN_POS: Vec2 = Vec2::new(-81.5, 15.2);

/// Titik jemput pasien ambulans (berotasi tiap pengantaran, 100% di bahu jalur LHT).
pub const AMB_CALLS: [(Vec2, &str); 4] = [
    (Vec2::new(-28.5, 6.2), "Seberang Kos Putra (Jalur Barat)"),
    (Vec2::new(18.0, -6.2), "Seberang KOPDUS (Jalur Timur)"),
    (Vec2::new(-14.0, -6.2), "Depan Warung Bu Sari (Jalur Timur)"),
    (Vec2::new(22.0, 6.2), "Depan Parkiran KOPDUS (Jalur Barat)"),
];

/// 6 slot parkir KOPDUS (4 motor lebih banyak + 2 mobil lebih lebar).
/// Tuple: (posisi, yaw, is_car)
pub const PARKING_BAYS: [(Vec2, f32, bool); 6] = [
    (Vec2::new(13.0, 13.8), std::f32::consts::PI, false),
    (Vec2::new(15.7, 13.8), std::f32::consts::PI, false),
    (Vec2::new(18.4, 13.8), std::f32::consts::PI, false),
    (Vec2::new(21.1, 13.8), std::f32::consts::PI, false),
    (Vec2::new(25.8, 14.5), std::f32::consts::PI, true),
    (Vec2::new(30.2, 14.5), std::f32::consts::PI, true),
];

pub const POLES: [f32; 12] = [
    -110., -90., -68., -42., -24., -8.2, 11.5, 29.5, 47.5, 71.0, 93.0, 112.0,
];
pub const CARTS: &[(f32, f32, &str)] = &[
    (32.16, 22.05, "bakso"),
    (11.48, 21.6, "gorengan"),
    (-21.60, 8.85, "bakso"),
    (27.32, -8.86, "gorengan"),
];
pub const FLAGS: &[(f32, f32)] = &[(30.85, 25.75), (13.28, 25.75), (42.2, -8.9)];
pub const POTS: &[(f32, f32)] = &[
    (-16.2_f32, -10.06_f32),
    (-19.8, -10.06),
    (-29., -10.0),
    (-32.2, -10.0),
    (11.4, -9.4),
    (16.6, -9.4),
    (15.12, 26.3),
    (20.1, 26.4),
    (23.9, 26.4),
    (28.88, 26.3),
];
pub const PLANTS: &[(f32, f32, u8, f32)] = &[
    // Hindari mulut gang dan akses ke halte.
    (-23.40_f32, -9.45_f32, 0_u8, 1.18_f32),
    (-35.5, -9.6, 1, 1.32),
    (-9.2, 9.45, 2, 1.10),
    (9.2, -9.6, 0, 1.24),
    (32.94, -9.44, 1, 1.26),
    (32.30, 18.8, 0, 1.07),
    (10.49, 23.78, 1, 1.15),
    (32.46, 25.45, 2, 0.93),
    (51.2, 11.4, 2, 1.05),
    (42.6, 20.1, 0, 1.18),
    (-42.7, 9.46, 1, 1.14),
    (-47.2, 9.6, 0, 1.30),
    (48.0, -9.6, 2, 1.15),
];
pub const APRONS: &[(f32, f32, f32, f32)] = &[
    (-29.8, -8.95, 44.4, 2.7),
    (29.8, -8.95, 44.4, 2.7),
    (-29.8, 8.95, 44.4, 2.7),
    (43., 8.95, 18., 2.7),
    (8.8, 8.95, 2.4, 2.7),
];

// Local links join clipped OSM segments to the playable streets. All three
// consumers (terrain, camera/map and geometry) use these same metre extents.
pub fn lanes() -> impl Iterator<Item = &'static [f32; 5]> {
    crate::neighbourhood::LANES.iter().chain(&[
        [-25.08, -21.37, -26.02, -9.95, 1.63],
        [-33.95, 22.05, -33.48, 9.95, 1.50],
        [37.14, 24.55, 37.8, 9.95, 1.85],
        [7.45, -20.25, 58.5, -20.25, 1.64],
        [15.98, -50.76, 15.8, -20.25, 1.32],
        [-25.08, -21.37, -7.45, -21.37, 1.47],
        [-33.95, 22.05, -7.45, 22.05, 1.65],
        [-54.45, -9.37, -54.65, -5., 2.29],
    ])
}

/// Tapak cadangan untuk 5 landmark fungsional baru (cx, cz, half_w, half_d) agar rumah/ruko & skyline tidak menumpukinya.
pub const LANDMARK_FOOTPRINTS: &[(f32, f32, f32, f32)] = &[
    (SPBU_POS.x, SPBU_POS.y, 9.0, 5.4),
    (MASJID_POS.x, MASJID_POS.y, 9.5, 7.2),
    (SMK_POS.x, SMK_POS.y, 11.5, 6.8),
    (TERMINAL_POS.x, TERMINAL_POS.y, 7.2, 4.6),
    (KELURAHAN_POS.x, KELURAHAN_POS.y, 7.6, 5.2),
];

pub fn overlaps_landmark(x: f32, z: f32, hw: f32, hd: f32) -> bool {
    LANDMARK_FOOTPRINTS
        .iter()
        .any(|&(lx, lz, lhw, lhd)| (x - lx).abs() < hw + lhw && (z - lz).abs() < hd + lhd)
}

pub fn plots() -> impl Iterator<Item = &'static [f32; 5]> {
    crate::neighbourhood::PLOTS
        .iter()
        .chain(&[
            [-30.85, -14.4, 2.98, 3.95, 7.67],
            [97.0, 14.1, 3.80, 4.10, 7.40],
            [106.5, -14.1, 3.70, 3.95, 6.80],
            [106.5, 14.1, 3.85, 4.15, 7.20],
            [-64.0, 14.2, 3.65, 3.85, 6.90],
            [-104.5, 14.5, 3.80, 4.00, 6.40],
        ])
        // Bebaskan ruang milik jalan layang (Rumija z = 46 ± 7,2 m) serta tapak 5 landmark fungsional kota!
        .filter(|&&[x, z, w, d, _h]| {
            !(x.abs() < 142.0 && (z - VIADUCT_Z).abs() < d + 7.2)
                && !overlaps_landmark(x, z, w, d)
        })
}

/// 6 Halte Angkot trayek keliling Kota Gemah Ripah (~406 m searah jarum jam, LHT Indonesia).
pub const ANGKOT_STOPS: [(Vec2, &str); 6] = [
    (Vec2::new(16.0, -6.3), "Pangkalan Pasar Mangga"),
    (Vec2::new(82.0, -6.3), "Halte SPBU & Masjid Agung"),
    (Vec2::new(72.0, 6.3), "Halte SMK Negeri 1 Gemah"),
    (Vec2::new(-48.5, 6.3), "Halte Terminal Barat"),
    (Vec2::new(-81.5, 6.3), "Halte Kantor Kelurahan"),
    (Vec2::new(-46.0, -6.3), "Halte Gapura Harapan Barat"),
];

/// Ketinggian permukaan tepat di `(x, z)` dalam meter.
/// Dipakai oleh pemain, NPC, kendaraan, dan properti.
pub fn ground_height(x: f32, z: f32) -> f32 {
    if z.abs() <= ROAD_HALF_W || x.abs() <= ROAD_HALF_W {
        return ROAD_Y + speed_bump_lift(x, z);
    }
    if (18.7..=25.3).contains(&x) && (27.0..=29.45).contains(&z) {
        return 0.13;
    }
    if (PARKING_MIN.x..=PARKING_MAX.x).contains(&x) && (PARKING_MIN.y..=PARKING_MAX.y).contains(&z)
    {
        return PARKING_Y;
    }
    if z.abs() <= SIDEWALK_OUTER || x.abs() <= SIDEWALK_OUTER {
        return SIDEWALK_Y;
    }
    if APRONS
        .iter()
        .any(|&(a, b, w, d)| (x - a).abs() <= w * 0.5 && (z - b).abs() <= d * 0.5)
    {
        return SIDEWALK_Y;
    }
    for &[ax, az, bx, bz, r] in lanes() {
        let d = Vec2::new(bx - ax, bz - az);
        let v = Vec2::new(x - ax, z - az);
        if (v - d * (v.dot(d) / d.length_squared()).clamp(0., 1.)).length_squared() <= r * r {
            return 0.02;
        }
    }
    GROUND_Y
}

pub fn build_district_colliders() -> Vec<ColliderBox> {
    let mut boxes = vec![
        // Kos Mawar (NW)
        ColliderBox::from_center(KOS_POS.x, KOS_POS.y, 3.5, 3.58, 5.3),
        // Warung Bu Sari (NW, tepat sebelah Kos Putra!)
        ColliderBox::from_center(WARUNG_POS.x, WARUNG_POS.y, 2.2, 1.64, 3.74),
        // Deretan ruko NE (facing South +Z)
        ColliderBox::from_center(14.0, -14.0, 3.0, 4.08, 8.3),
        ColliderBox::from_center(21.0, -14.0, 3.0, 4.08, 8.3),
        ColliderBox::from_center(28.0, -14.0, 3.0, 4.08, 8.3),
        // Klinik Harapan (NE)
        ColliderBox::from_center(38.0, -14.0, 3.0, 4.08, 8.3),
        // Ruko SW (facing North -Z)
        ColliderBox::from_center(-15.0, 14.0, 3.0, 4.08, 8.3),
        ColliderBox::from_center(-22.0, 14.0, 3.0, 4.08, 8.3),
        ColliderBox::from_center(-29.0, 14.0, 3.0, 4.08, 8.3),
        // Kantor Tambang / Ruko Barat Daya
        ColliderBox::from_center(TAMBANG_POS.x, TAMBANG_POS.y, 3.0, 4.08, 8.3),
        // KOPDUS — Koperasi Dusun Merah Burgundi (belakang Lahan Parkir SE)
        ColliderBox::from_center(KOPDUS_POS.x, 32.48, 8.12, 3.03, 7.05),
        ColliderBox::from_center(16.29, 28.37, 2.41, 1.08, 7.05),
        ColliderBox::from_center(27.71, 28.37, 2.41, 1.08, 7.05),
        ColliderBox::from_center(19.75, 27.45, 1.05, 0.16, 3.),
        ColliderBox::from_center(24.25, 27.45, 1.05, 0.16, 3.),
        ColliderBox::from_center(KIOSK_POS.x, KIOSK_POS.y, 2.2, 1.69, 3.84),
        // Rumah/ruko tambahan NW & SW
        ColliderBox::from_center(-41.0, -14.0, 3.5, 3.58, 5.3),
        ColliderBox::from_center(46.0, 14.0, 3.0, 4.08, 8.3),
        ColliderBox::from_center(34.16, 18., 0.16, 9., 1.15),
        ColliderBox::from_center(32.26, 27.16, 1.74, 0.16, 1.05),
        ColliderBox::from_center(9.8, -6.9, 0.925, 0.25, 0.48),
        ColliderBox::from_center(9.2, 6.2, 0.15, 0.15, 2.5),
        ColliderBox::from_center(-11.0, -8.98, 1.20, 0.4, 0.81),
        // === 5 LANDMARK FUNGSIONAL KOTA GEMAH RIPAH ===
        // 1. SPBU Gemah Ripah 34.101 (kantor mini, 2 pulau dispenser, totem harga & 4 pilar kanopi)
        ColliderBox::from_center(SPBU_POS.x, SPBU_POS.y - 3.6, 5.8, 1.8, 3.8),
        ColliderBox::from_center(SPBU_POS.x - 3.2, SPBU_POS.y + 1.4, 1.5, 0.55, 1.8),
        ColliderBox::from_center(SPBU_POS.x + 3.2, SPBU_POS.y + 1.4, 1.5, 0.55, 1.8),
        ColliderBox::from_center(SPBU_POS.x - 7.8, SPBU_POS.y + 4.4, 0.55, 0.35, 6.8),
        // 2. Masjid Agung Al-Ikhlas (aula utama + menara adzan timur)
        ColliderBox::from_center(MASJID_POS.x, MASJID_POS.y - 0.6, 5.8, 4.8, 11.4),
        ColliderBox::from_center(MASJID_POS.x + 6.4, MASJID_POS.y + 4.2, 1.15, 1.15, 15.6),
        // 3. SMK Negeri 1 Gemah Ripah (gedung sekolah 2 lantai + tiang bendera upacara)
        ColliderBox::from_center(SMK_POS.x, SMK_POS.y + 2.0, 8.6, 3.4, 7.6),
        ColliderBox::from_center(SMK_POS.x, SMK_POS.y - 4.8, 0.18, 0.18, 7.5),
        // 4. Terminal Bayangan Barat (kanopi & peron tunggu Dishub)
        ColliderBox::from_center(TERMINAL_POS.x, TERMINAL_POS.y + 0.5, 5.5, 2.6, 4.4),
        // 5. Kantor Kelurahan Gemah Ripah (pendopo & gedung pelayanan warga)
        ColliderBox::from_center(KELURAHAN_POS.x, KELURAHAN_POS.y + 0.8, 5.8, 3.5, 6.4),
        ColliderBox::from_center(KELURAHAN_POS.x - 4.8, KELURAHAN_POS.y - 4.4, 0.18, 0.18, 7.0),
    ];
    // 4 Gerbang Batas Kota Gemah Ripah (pilar kokoh di trotoar kanan-kiri, jalan utama tetap terbuka!)
    for edge in [-GATEWAY_EDGE, GATEWAY_EDGE] {
        for side in [-7.1_f32, 7.1] {
            boxes.push(ColliderBox::from_center(edge, side, 0.95, 0.95, 7.2));
            boxes.push(ColliderBox::from_center(side, edge, 0.95, 0.95, 7.2));
        }
    }
    // 5 Halte Angkot Dishub 3D di belakang titik tunggu trotoar (z = ±8.55, bebas jalur pejalan kaki)
    for &(stop, _) in ANGKOT_STOPS.iter().skip(1) {
        let hz = stop.y.signum() * 8.65;
        boxes.push(ColliderBox::from_center(stop.x, hz, 1.75, 0.48, 2.8));
    }
    for &x in VIADUCT_PIER_XS {
        boxes.push(ColliderBox::from_center(x, VIADUCT_Z, 1.15, 1.15, 8.8));
    }
    for z in [-6.8, 6.8] {
        boxes.push(ColliderBox::from_center(39., z, 0.18, 0.18, 7.6));
    }
    for &(x, z, _) in CARTS {
        boxes.push(ColliderBox::from_center(x, z, 0.94, 0.5, 2.28));
    }
    for &(x, z) in FLAGS {
        boxes.push(ColliderBox::from_center(x, z, 0.16, 0.16, 4.));
    }
    let mut add = |x, z, r, h| boxes.push(ColliderBox::from_center(x, z, r, r, h));
    let axis = Vec2::new(BOARD_YAW.cos(), -BOARD_YAW.sin());
    for i in -4..=4 {
        let p = BOARD_POS + axis * (i as f32 * 0.315);
        add(p.x, p.y, 0.19, 2.9);
    }
    for x in POLES {
        add(x, -5.5, 0.15, 7.1)
    }
    for &(x, z) in POTS {
        add(x, z, 0.252, 1.06)
    }
    for &(x, z, _, s) in PLANTS {
        add(x, z, 0.24 * s, 4.5);
        add(x, z, 0.775, 0.22);
        add(x + 1.15, z + 0.5, 0.52, 0.79)
    }
    for &[x, z, w, d, h] in plots() {
        boxes.push(ColliderBox::from_center(x, z, w * 0.92, d * 0.92, h));
    }
    boxes
}
