//! The same coordinates anchor the rendered stop, its path, map, and interaction.
use crate::state::{DistrictId, GameSession, ObjectiveInfo};
use bevy::prelude::*;

pub struct Stop {
    pub model: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub task: &'static str,
    pub thanks: &'static str,
    pub center: Vec2,
    pub front: f32,
    pub host: &'static str,
    pub links: &'static [[f32; 5]],
}

impl Stop {
    pub fn counter(&self) -> Vec2 {
        self.center + Vec2::Y * self.front * 3.3
    }
    pub fn vendor(&self) -> Vec2 {
        self.counter() + Vec2::new(-1.28, -self.front * 0.66)
    }
    pub fn flag(&self) -> Vec2 {
        self.center + Vec2::new(2.40, self.front * 2.16)
    }
    pub fn paved(&self, p: Vec2) -> bool {
        self.links.iter().any(|&[x, z, u, v, r]| {
            let a = Vec2::new(x, z);
            let d = Vec2::new(u, v) - a;
            p.distance_squared(a + d * ((p - a).dot(d) / d.length_squared()).clamp(0., 1.)) <= r * r
        })
    }
}

pub fn stop(id: DistrictId) -> Stop {
    match id {
        DistrictId::PasarManggaMuda => Stop {
            model: "lapak_buah",
            name: "Lapak Buah",
            label: "BUAH",
            task: "Susun peti buah",
            thanks: "“Terima kasih, petinya sudah rapi!”",
            center: Vec2::new(47.8, 21.55),
            front: 1.,
            host: "man_casual2",
            links: &[
                [37.8, 7.6, 37.2, 24.5, 1.28],
                [37.2, 24.5, 48., 24.85, 1.29],
                [48., 24.85, 52., 26.6, 1.24],
            ],
        },
        DistrictId::SimpangKemakmuran => Stop {
            model: "loket_bus",
            name: "Loket Bus",
            label: "LOKET",
            task: "Rekap tiket bus",
            thanks: "“Pas, jumlah tiketnya cocok.”",
            center: Vec2::new(-21.4, 25.64),
            front: -1.,
            host: "woman_worker",
            links: &[
                [-7.45, 24., -15., 22.34, 1.35],
                [-15., 22.34, -26., 22.34, 1.44],
                [-26., 22.34, -33.7, 24.9, 1.37],
                [-33.7, 24.9, -33.48, 8., 1.25],
            ],
        },
        DistrictId::GangSempitHarapan => Stop {
            model: "pos_ronda",
            name: "Pos Ronda",
            label: "RONDA",
            task: "Catat jadwal ronda",
            thanks: "“Jadwal baru sudah siap dibagikan.”",
            center: Vec2::new(-16., -34.),
            front: 1.,
            host: "bapak_peci",
            links: &[
                [-7.5, -26., -13., -26., 0.98],
                [-13., -26., -13., -30.7, 0.98],
                [-13., -30.7, -22.8, -30.7, 0.98],
                [-18., -30.7, -18., -21.37, 0.98],
            ],
        },
        DistrictId::ArteriMedikaJaya => Stop {
            model: "apotek_jaga",
            name: "Apotek Jaga",
            label: "APOTEK",
            task: "Hitung stok perban",
            thanks: "“Stok perban sudah tercatat. Terima kasih!”",
            center: Vec2::new(11.75, -29.),
            front: 1.,
            host: "ibu_hijab",
            links: &[
                [7.48, -25.7, 15.88, -25.7, 1.37],
                [11.75, -25.7, 11.75, -20.2, 1.4],
                [15.98, -33., 7.48, -33., 1.23],
            ],
        },
    }
}

impl GameSession {
    pub fn can_do_extra(&self) -> bool {
        self.shift_work_fraction() >= 1.
            && !self.extra_paid
            && self.clock_h < 23.75
            && !self.driving_angkot
            && !self.driving_ambulans
    }
    pub fn toggle_extra(&mut self) {
        if !self.can_do_extra() {
            self.toast = if self.extra_paid {
                "Bantuan hari ini sudah dibayar."
            } else if self.clock_h >= 23.75 {
                "Sudah tutup. Pulang ke kos untuk istirahat."
            } else {
                "Selesaikan shift utama dan turun dari kendaraan dulu."
            }
            .into();
            return;
        }
        self.run.flags.remove("kopdus_lembur");
        self.extra_route = !self.extra_route;
        self.toast = if self.extra_route {
            format!("{} · 15 menit · +Rp12.000", stop(self.active_district).task)
        } else {
            "Ikuti arah pulang ke kos.".into()
        };
        self.persist_save();
    }
    pub fn extra_objective(&self) -> Option<ObjectiveInfo> {
        if !self.extra_route || !self.can_do_extra() {
            return None;
        }
        let place = stop(self.active_district);
        let distance = place.counter().distance(self.player_pos);
        Some(ObjectiveInfo {
            title: format!("{} · {:.0} m", place.name, distance),
            hint: if distance <= 1.95 {
                "[E] Bantu warga · 15 menit · +Rp12.000\n[T] Kembali ke rute kos".into()
            } else {
                format!("{} · +Rp12.000\n[T] Kembali ke rute kos", place.task)
            },
            target_pos: Some(place.counter()),
        })
    }
    pub fn near_extra(&self) -> bool {
        self.can_do_extra()
            && self
                .player_pos
                .distance(stop(self.active_district).counter())
                <= 1.95
    }
    pub fn finish_extra(&mut self) -> bool {
        if !self.near_extra() {
            return false;
        }
        self.extra_route = false;
        self.extra_paid = true;
        if self.run.flag("sari_titip") > 0 {
            self.run.flags.insert("sari_warga".into(), 1);
        }
        self.run.uang += 12_000;
        self.shift_cash_earned += 12_000;
        self.clock_h += 0.25;
        self.toast = format!(
            "{} +Rp12.000 · Pulang untuk rekap hari.",
            stop(self.active_district).thanks
        );
        self.persist_save();
        true
    }
}

pub fn spawn_stops(
    commands: &mut Commands,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &crate::textures::ProceduralTextures,
) {
    use crate::anims::{AnimClip, CharAnimState};
    use crate::district_theme::DistrictThemeProp;
    use bevy::{gltf::GltfAssetLabel, world_serialization::WorldAssetRoot};
    let paving = materials.add(StandardMaterial {
        base_color_texture: Some(tex.conblock_albedo.clone()),
        normal_map_texture: Some(tex.conblock_normal.clone()),
        perceptual_roughness: 0.84,
        ..default()
    });
    for district in crate::state::ALL_DISTRICTS {
        let place = stop(district);
        let p = place.center;
        let f = place.front;
        let model = server
            .load(GltfAssetLabel::Scene(0).from_asset(format!("models/kota/{}.glb", place.model)));
        let yaw = if f > 0. { 0. } else { std::f32::consts::PI };
        commands.spawn((
            DistrictThemeProp(district),
            Visibility::Hidden,
            WorldAssetRoot(model),
            Transform::from_xyz(p.x, 0., p.y).with_rotation(Quat::from_rotation_y(yaw)),
        ));
        let flag = place.flag();
        commands.spawn((
            DistrictThemeProp(district),
            Visibility::Hidden,
            WorldAssetRoot(
                server.load(GltfAssetLabel::Scene(0).from_asset("models/kota/merah_putih.glb")),
            ),
            Transform::from_xyz(flag.x, if place.paved(flag) { 0.026 } else { 0. }, flag.y),
        ));
        let host = place.vendor();
        let mut anim = CharAnimState::new(place.host, AnimClip::Idle);
        anim.greeting_at = Some(host);
        let person = server.load(
            GltfAssetLabel::Scene(0).from_asset(format!("models/kota/npc_{}.glb", place.host)),
        );
        let turn = crate::motion::angle(Vec2::new(0.46, f));
        commands
            .spawn((
                DistrictThemeProp(district),
                Visibility::Hidden,
                anim,
                Transform::from_xyz(host.x, 0.029, host.y)
                    .with_rotation(Quat::from_rotation_y(turn)),
            ))
            .with_children(|root| {
                root.spawn((
                    WorldAssetRoot(person),
                    Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                ));
            });
        commands.spawn((
            DistrictThemeProp(district),
            Visibility::Hidden,
            crate::world_view::NightLampLight,
            PointLight {
                color: Color::srgb(1., 0.91, 0.76),
                intensity: 0.,
                range: 6.,
                radius: 0.48,
                ..default()
            },
            Transform::from_xyz(p.x, 2.44, p.y + f * 2.77),
        ));
        for (i, &[x, z, u, v, r]) in place.links.iter().enumerate() {
            let d = Vec2::new(u - x, v - z);
            // A tiny stagger avoids coplanar joins where paving meets the older asphalt.
            let height = 0.025 + i as f32 * 0.0015;
            commands.spawn((
                DistrictThemeProp(district),
                Visibility::Hidden,
                Mesh3d(meshes.add(crate::world_view::tile_cuboid_uv(
                    2. * r,
                    height,
                    d.length() + 0.65,
                    3.6,
                ))),
                MeshMaterial3d(paving.clone()),
                Transform::from_xyz((x + u) / 2., height / 2., (z + v) / 2.)
                    .with_rotation(Quat::from_rotation_y(d.x.atan2(d.y))),
            ));
        }
    }
}
