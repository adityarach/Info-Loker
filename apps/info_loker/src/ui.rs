//! UI overlay & kontrol keyboard lengkap untuk seluruh layar INFO LOKER:
//! Menu Utama, HUD Bermain, HP Info Loker, Shift Minigame, Event Satir, Buku Nasib, Kredit ODbL, Ending.

use crate::state::{GamePhase, GameSession, fmt_rp};
use crate::world_view::{NearbySlot, Player};
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use il_core::Skill;
use osm_baker::model::SlotKind;

#[derive(Component)]
pub struct HudTopText;

#[derive(Component)]
pub struct CenterPanelNode;

#[derive(Component)]
pub struct CenterPanelText;

#[derive(Component)]
pub struct BottomHintText;

type TopTextFilter = (
    With<HudTopText>,
    Without<CenterPanelText>,
    Without<BottomHintText>,
);
type CenterTextFilter = (
    With<CenterPanelText>,
    Without<HudTopText>,
    Without<BottomHintText>,
);
type BottomTextFilter = (
    With<BottomHintText>,
    Without<HudTopText>,
    Without<CenterPanelText>,
);

pub fn setup_ui(mut commands: Commands) {
    // Bar HUD atas
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(12.0),
            right: Val::Px(12.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.09, 0.11, 0.82)),
        children![(
            Text::new("INFO LOKER"),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(Color::srgb(0.98, 0.96, 0.88)),
            HudTopText,
        )],
    ));

    // Panel tengah untuk Menu / HP / Shift / Event / Buku Nasib / Kredit / Ending
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(82.0),
            left: Val::Px(60.0),
            right: Val::Px(60.0),
            padding: UiRect::all(Val::Px(18.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.08, 0.10, 0.90)),
        CenterPanelNode,
        children![(
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(17.0),
                ..default()
            },
            TextColor(Color::srgb(0.98, 0.95, 0.85)),
            CenterPanelText,
        )],
    ));

    // Toast + panduan kontrol bawah
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            left: Val::Px(12.0),
            right: Val::Px(12.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.09, 0.11, 0.84)),
        children![(
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(Color::srgb(0.98, 0.88, 0.34)),
            BottomHintText,
        )],
    ));
}

pub fn handle_game_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    nearby_q: Query<&NearbySlot, With<Player>>,
) {
    let dt = time.delta_secs();
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());

    match session.phase {
        GamePhase::Menu => {
            if keys.just_pressed(KeyCode::Digit1) {
                session.selected_bg_idx = 0;
            }
            if keys.just_pressed(KeyCode::Digit2) {
                session.selected_bg_idx = 1;
            }
            if keys.just_pressed(KeyCode::Digit3) {
                session.selected_bg_idx = 2;
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                session.start_new_run();
            } else if keys.just_pressed(KeyCode::KeyC) && session.has_saved_run {
                session.continue_saved_run();
            } else if keys.just_pressed(KeyCode::KeyB) {
                session.phase = GamePhase::BukuNasib;
            } else if keys.just_pressed(KeyCode::KeyK) {
                session.phase = GamePhase::Credits;
            }
        }
        GamePhase::Playing => {
            if keys.just_pressed(KeyCode::Tab) {
                if session.listings.is_empty() {
                    session.refresh_listings();
                }
                session.phase = GamePhase::Phone;
            } else if keys.just_pressed(KeyCode::Space) {
                session.begin_shift();
            } else if keys.just_pressed(KeyCode::KeyN) {
                session.finish_shift_and_advance_day(1.0, "Auto");
            } else if keys.just_pressed(KeyCode::KeyP) {
                session.take_pinjol();
            } else if keys.just_pressed(KeyCode::KeyT) {
                session.repay_debt();
            } else if keys.just_pressed(KeyCode::KeyB) {
                session.phase = GamePhase::BukuNasib;
            } else if keys.just_pressed(KeyCode::Escape) {
                session.phase = GamePhase::Menu;
            } else if keys.just_pressed(KeyCode::KeyE)
                && let Some((kind, _)) = nearby
            {
                match kind {
                    SlotKind::InfoLokerBoard => {
                        if session.listings.is_empty() {
                            session.refresh_listings();
                        }
                        session.phase = GamePhase::Phone;
                    }
                    _ => session.begin_shift(),
                }
            }
        }
        GamePhase::Phone => {
            if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::Escape) {
                session.phase = GamePhase::Playing;
            } else if keys.just_pressed(KeyCode::Digit1) {
                session.apply_to_listing(0);
            } else if keys.just_pressed(KeyCode::Digit2) {
                session.apply_to_listing(1);
            } else if keys.just_pressed(KeyCode::Digit3) {
                session.apply_to_listing(2);
            } else if keys.just_pressed(KeyCode::Digit4) {
                session.apply_to_listing(3);
            } else if keys.just_pressed(KeyCode::KeyR) {
                session.refresh_listings();
                session.toast = "Grup chat INFO LOKER disegarkan!".into();
            } else if keys.just_pressed(KeyCode::KeyP) {
                session.take_pinjol();
            } else if keys.just_pressed(KeyCode::KeyT) {
                session.repay_debt();
            }
        }
        GamePhase::Shift => {
            let mut finished_mult = None;
            if let Some(ref mut mg) = session.shift {
                mg.tick(dt);
                if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter) {
                    finished_mult = mg.press();
                }
            }
            if let Some(mult) = finished_mult {
                session.finish_shift_and_advance_day(mult, "Shift");
            } else if keys.just_pressed(KeyCode::KeyL) {
                session.finish_shift_and_advance_day(1.0, "Auto-Shift");
            } else if keys.just_pressed(KeyCode::Escape) {
                session.shift = None;
                session.phase = GamePhase::Playing;
            }
        }
        GamePhase::Event => {
            if keys.just_pressed(KeyCode::Digit1) {
                session.choose_event_option(0);
            } else if keys.just_pressed(KeyCode::Digit2) {
                session.choose_event_option(1);
            } else if keys.just_pressed(KeyCode::Digit3) {
                session.choose_event_option(2);
            }
        }
        GamePhase::BukuNasib | GamePhase::Credits => {
            if keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::KeyB)
                || keys.just_pressed(KeyCode::KeyK)
                || keys.just_pressed(KeyCode::Enter)
            {
                session.phase = GamePhase::Menu;
            }
        }
        GamePhase::Ending => {
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                session.phase = GamePhase::Menu;
            } else if keys.just_pressed(KeyCode::KeyB) {
                session.phase = GamePhase::BukuNasib;
            }
        }
    }
}

pub fn render_ui_text(
    session: Res<GameSession>,
    diagnostics: Res<DiagnosticsStore>,
    nearby_q: Query<&NearbySlot, With<Player>>,
    mut top_q: Query<&mut Text, TopTextFilter>,
    mut center_node_q: Query<&mut Visibility, With<CenterPanelNode>>,
    mut center_text_q: Query<&mut Text, CenterTextFilter>,
    mut bottom_q: Query<&mut Text, BottomTextFilter>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());

    if let Ok(mut top) = top_q.single_mut() {
        **top = format!(
            "INFO LOKER | Hari {} (Usia {}) | {} (T{}) | Rp {} | Utang Rp {} | Sehat {} | Waras {} | Nama {} | Relasi {} | Jeli {} | {fps:.0} FPS",
            session.run.day + 1,
            session.run.age(),
            session.job_name(),
            session.job_tier(),
            fmt_rp(session.run.uang),
            fmt_rp(session.run.utang),
            session.run.stats.kesehatan,
            session.run.stats.waras,
            session.run.stats.nama_baik,
            session.run.stats.relasi,
            session.run.skill(Skill::Jeli),
        );
    }

    let show_panel = session.phase != GamePhase::Playing;
    if let Ok(mut vis) = center_node_q.single_mut() {
        *vis = if show_panel {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut panel) = center_text_q.single_mut() {
        **panel = match session.phase {
            GamePhase::Menu => {
                let mut s = String::from(
                    "INFO LOKER — Kota Gemah Ripah\n\"Hidup itu keras. Untung ada info loker.\"\n\nPilih Latar Belakang ([1]/[2]/[3]):\n",
                );
                for (i, bg) in session.content.backgrounds().iter().enumerate() {
                    let mark = if i == session.selected_bg_idx {
                        ">"
                    } else {
                        " "
                    };
                    s.push_str(&format!(
                        "{mark} [{}] {}  (Modal Rp {}, Utang Rp {}, Ijazah: {})\n",
                        i + 1,
                        bg.nama,
                        fmt_rp(bg.uang),
                        fmt_rp(bg.utang),
                        if bg.ijazah { "Ada" } else { "Tidak" }
                    ));
                }
                s.push_str("\n[Enter] Mulai Run Baru");
                if session.has_saved_run {
                    s.push_str("   |   [C] Lanjut Save");
                }
                s.push_str("   |   [B] Buku Nasib   |   [K] Kredit & Lisensi OSM");
                s
            }
            GamePhase::Playing => String::new(),
            GamePhase::Phone => {
                let mut s = String::from(
                    "HP IN-GAME — Grup Chat INFO LOKER KOTA\n(Hati-hati loker palsu! Skill Jeli membongkar tanda bahaya)\n\n",
                );
                if session.listings.is_empty() {
                    s.push_str("Belum ada lowongan baru. Tekan [R] untuk segarkan!\n");
                } else {
                    for (i, l) in session.listings.iter().enumerate() {
                        let hint = match &l.visible_hint {
                            Some(h) => format!("  [WASPADA: {h}]"),
                            None => String::new(),
                        };
                        s.push_str(&format!(
                            "[{}] {} — Rp {}/hari ({:?}){hint}\n",
                            i + 1,
                            l.title,
                            fmt_rp(l.advertised_wage),
                            l.source
                        ));
                    }
                }
                s.push_str(&format!(
                    "\nDompet: Rp {} | Utang Pinjol: Rp {} (bunga 14%/bulan)\n[1-4] Lamar   |   [R] Segarkan   |   [P] Pinjol +Rp 2jt   |   [T] Cicil Utang   |   [Tab] Tutup",
                    fmt_rp(session.run.uang),
                    fmt_rp(session.run.utang)
                ));
                s
            }
            GamePhase::Shift => match &session.shift {
                Some(mg) => format!(
                    "{}\n{}\n\nRonde {}/{}  |  Skor Tepat: {}\n\n    {}\n\n{}\n\n[SPACE] Eksekusi   |   [L] Lewati Shift (Auto-Resolve)   |   [Esc] Batal",
                    mg.title,
                    mg.prompt,
                    mg.round,
                    mg.total_rounds,
                    mg.hits,
                    mg.bar_ascii(),
                    mg.last_feedback
                ),
                None => String::new(),
            },
            GamePhase::Event => match &session.active_event {
                Some(ev) => {
                    let mut s = format!("KEJADIAN DI KOTA GEMAH RIPAH\n\n{}\n\n", ev.text);
                    for (i, ch) in ev.choices.iter().enumerate() {
                        s.push_str(&format!("[{}] {}\n", i + 1, ch.text));
                    }
                    s
                }
                None => String::new(),
            },
            GamePhase::BukuNasib => {
                let mut s = format!(
                    "BUKU NASIB — Koleksi Ending ({}/{}) | Total Run: {}\n\n",
                    session.buku_nasib.unlocked_endings.len(),
                    session.content.endings().len(),
                    session.buku_nasib.total_runs
                );
                for e in session.content.endings() {
                    if session.buku_nasib.unlocked_endings.contains(&e.id) {
                        s.push_str(&format!(
                            "[OK] {} ({:?}) — {}\n",
                            e.nama, e.category, e.deskripsi
                        ));
                    } else {
                        s.push_str(&format!("[??] Ending Terkunci ({:?})\n", e.category));
                    }
                }
                s.push_str("\n[Esc / Enter] Kembali ke Menu");
                s
            }
            GamePhase::Credits => format!(
                "KREDIT & LISENSI DATA\n\nGame: INFO LOKER (Vertical Slice v0.1)\nEngine: Rust + Bevy 0.20.1\nPeta: {}\nAtribusi wajib: {}\nLisensi: {}\n\nCatatan: Seluruh nama tempat, instansi, perusahaan, dan tokoh di dalam game bersifat 100% fiktif.\n\n[Esc / Enter] Kembali ke Menu",
                session.world.manifest.display_name,
                session.world.manifest.attribution,
                session.world.manifest.license,
            ),
            GamePhase::Ending => {
                let eid = session.run.ending_id.as_deref().unwrap_or("pensiun_biasa");
                let (nama, kat, desk) = match session.content.ending(eid) {
                    Some(e) => (
                        e.nama.as_str(),
                        format!("{:?}", e.category),
                        e.deskripsi.as_str(),
                    ),
                    None => (eid, "-".into(), "-"),
                };
                format!(
                    "=== AKHIR PERJALANAN ===\n\n{} ({kat})\n\"{desk}\"\n\nRingkasan:\n- Pekerjaan Akhir : {}\n- Lama Hidup      : {} hari (usia {})\n- Saldo Akhir     : Rp {}\n- Utang Akhir     : Rp {}\n- Ending Terbuka  : {}/{}\n\n[Enter] Main Lagi (Menu)   |   [B] Lihat Buku Nasib",
                    nama,
                    session.job_name(),
                    session.run.day,
                    session.run.age(),
                    fmt_rp(session.run.uang),
                    fmt_rp(session.run.utang),
                    session.buku_nasib.unlocked_endings.len(),
                    session.content.endings().len(),
                )
            }
        };
    }

    if let Ok(mut bottom) = bottom_q.single_mut() {
        let prompt = match (session.phase, nearby) {
            (GamePhase::Playing, Some((SlotKind::InfoLokerBoard, lbl))) => {
                format!("Dekat {lbl} -> [E] Baca Papan Info Loker")
            }
            (GamePhase::Playing, Some((_, lbl))) => {
                format!("Dekat {lbl} -> [E] Mulai Shift Kerja")
            }
            (GamePhase::Playing, None) => {
                "WASD Jalan | Q/E / Klik-Kanan Orbit | [Tab] HP Loker | [Space] Shift | [N] Auto-Hari | [P] Pinjol | [T] Cicil | [Esc] Menu".into()
            }
            _ => "Gunakan tombol di panel atas untuk berinteraksi.".into(),
        };
        **bottom = format!("{}   ||   {prompt}", session.toast);
    }
}
