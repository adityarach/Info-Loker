//! UI visual bergaya game modern Indonesia (bukan tampilan terminal!):
//! - Kartu HUD pojok kiri atas dengan bar progres visual (Sehat, Waras, Nama, Relasi).
//! - Crosshair titik halus + chip interaksi kuning saat dekat Papan Info Loker / Pos Kerja.
//! - Menu utama bergaya kartu judul di atas panorama 3D Kota Gemah Ripah.
//! - HP In-Game mockup smartphone dengan bubble chat grup "Info Loker Kota".
//! - Shift Minigame dengan gauge bar grafis & zona hijau bergerak.
//! - Event satir berbentuk kartu berita, Buku Nasib ber-badge warna, Kredit ODbL, & Ending.

use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, fmt_rp};
use crate::world_view::{NearbySlot, Player};
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use il_core::{EndingCategory, Skill};
use osm_baker::model::SlotKind;

const C_BG_CARD: Color = Color::srgba(0.08, 0.10, 0.13, 0.90);
const C_BG_SOFT: Color = Color::srgba(0.13, 0.16, 0.21, 0.94);
const C_GOLD: Color = Color::srgb(0.98, 0.80, 0.22);
const C_ORANGE: Color = Color::srgb(0.94, 0.48, 0.18);
const C_GREEN: Color = Color::srgb(0.24, 0.76, 0.45);
const C_RED: Color = Color::srgb(0.92, 0.30, 0.28);
const C_BLUE: Color = Color::srgb(0.28, 0.64, 0.94);
const C_TEXT: Color = Color::srgb(0.96, 0.95, 0.90);
const C_MUTED: Color = Color::srgb(0.72, 0.75, 0.80);

#[derive(Component)]
pub struct HudLayer;

#[derive(Component)]
pub struct HudJobText;

#[derive(Component)]
pub struct HudMoneyText;

#[derive(Component)]
pub struct HudFpsText;

#[derive(Component)]
pub struct StatFill(pub StatBarKind);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatBarKind {
    Sehat,
    Waras,
    Nama,
    Relasi,
}

#[derive(Component)]
pub struct PromptPill;

#[derive(Component)]
pub struct PromptPillText;

#[derive(Component)]
pub struct ToastText;

#[derive(Component)]
pub struct Crosshair;

#[derive(Component)]
pub struct ModalHost;

#[derive(Resource, Default)]
pub struct UiCache {
    last_phase: Option<GamePhase>,
    last_revision: u64,
}

#[derive(Component)]
pub struct ShiftCursorBar;

#[derive(Component)]
pub struct ShiftZoneBar;

#[derive(Component)]
pub struct ShiftMetaText;

type JobTextFilter = (
    With<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
);
type MoneyTextFilter = (
    With<HudMoneyText>,
    Without<HudJobText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
);
type FpsTextFilter = (
    With<HudFpsText>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<PromptPillText>,
    Without<ToastText>,
);
type PromptTextFilter = (
    With<PromptPillText>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<ToastText>,
);
type ToastTextFilter = (
    With<ToastText>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
);

pub fn setup_ui(mut commands: Commands) {
    commands.insert_resource(UiCache::default());

    // === HUD Layer (tampil saat bermain) ===
    commands
        .spawn((
            HudLayer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|root| {
            // Kartu status pojok kiri atas
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(14.0),
                    left: Val::Px(14.0),
                    width: Val::Px(276.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(C_BG_CARD),
                BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.45)),
            ))
            .with_children(|card| {
                card.spawn((
                    Text::new("Tukang Parkir (T0)"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(C_GOLD),
                    HudJobText,
                ));
                card.spawn((
                    Text::new("Rp 0"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(C_TEXT),
                    HudMoneyText,
                ));
                spawn_stat_bar(card, "Sehat ", StatBarKind::Sehat, C_GREEN);
                spawn_stat_bar(card, "Waras ", StatBarKind::Waras, C_BLUE);
                spawn_stat_bar(card, "Nama  ", StatBarKind::Nama, C_GOLD);
                spawn_stat_bar(card, "Relasi", StatBarKind::Relasi, C_ORANGE);
            });

            // Chip FPS & HP pojok kanan atas
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(14.0),
                    right: Val::Px(14.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    ..default()
                },
                BackgroundColor(C_BG_CARD),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                children![(
                    Text::new("60 FPS"),
                    TextFont {
                        font_size: FontSize::Px(12.5),
                        ..default()
                    },
                    TextColor(C_MUTED),
                    HudFpsText,
                )],
            ));

            // Crosshair titik halus di tengah layar
            root.spawn((
                Crosshair,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::Px(6.0),
                    height: Val::Px(6.0),
                    margin: UiRect {
                        left: Val::Px(-3.0),
                        top: Val::Px(-3.0),
                        ..default()
                    },
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.72)),
            ));

            // Prompt interaksi kuning kontekstual (muncul saat dekat papan/pos)
            root.spawn((
                PromptPill,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(92.0),
                    align_self: AlignSelf::Center,
                    left: Val::Percent(50.0),
                    margin: UiRect {
                        left: Val::Px(-165.0),
                        ..default()
                    },
                    width: Val::Px(330.0),
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.98, 0.82, 0.18, 0.96)),
                BorderColor::all(Color::srgb(0.22, 0.16, 0.04)),
                Visibility::Hidden,
                children![(
                    Text::new("[E] Interaksi"),
                    TextFont {
                        font_size: FontSize::Px(14.5),
                        ..default()
                    },
                    TextColor(Color::srgb(0.10, 0.09, 0.06)),
                    PromptPillText,
                )],
            ));

            // Toast notifikasi + strip panduan kontrol tipis di bawah
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(12.0),
                    left: Val::Px(14.0),
                    right: Val::Px(14.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|bot| {
                bot.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(C_BG_CARD),
                    children![(
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(13.5),
                            ..default()
                        },
                        TextColor(C_GOLD),
                        ToastText,
                    )],
                ));
                bot.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.72)),
                    children![(
                        Text::new("WASD Jalan  ·  Mouse Lihat  ·  Scroll Zoom  ·  [Tab] HP Loker  ·  [Space] Shift  ·  [N] Hari Baru  ·  [P] Pinjol  ·  [Esc] Menu"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(C_MUTED),
                    )],
                ));
            });
        });

    // === Modal Host (Menu / HP / Shift / Event / Buku Nasib / Kredit / Ending) ===
    commands.spawn((
        ModalHost,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.42)),
    ));
}

fn spawn_stat_bar(parent: &mut ChildSpawnerCommands, label: &str, kind: StatBarKind, color: Color) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(C_MUTED),
                Node {
                    width: Val::Px(44.0),
                    ..default()
                },
            ));
            row.spawn((
                Node {
                    width: Val::Px(190.0),
                    height: Val::Px(8.0),
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                children![(
                    Node {
                        width: Val::Percent(80.0),
                        height: Val::Percent(100.0),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    StatFill(kind),
                )],
            ));
        });
}

pub fn handle_game_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
    nearby_q: Query<&NearbySlot, With<Player>>,
) {
    let dt = time.delta_secs();
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());

    match session.phase {
        GamePhase::Menu => {
            if keys.just_pressed(KeyCode::Digit1) {
                session.selected_bg_idx = 0;
                sfx.0.push(SfxKind::Click);
            }
            if keys.just_pressed(KeyCode::Digit2) {
                session.selected_bg_idx = 1;
                sfx.0.push(SfxKind::Click);
            }
            if keys.just_pressed(KeyCode::Digit3) {
                session.selected_bg_idx = 2;
                sfx.0.push(SfxKind::Click);
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                session.start_new_run();
                sfx.0.push(SfxKind::Whistle);
            } else if keys.just_pressed(KeyCode::KeyC) && session.has_saved_run {
                session.continue_saved_run();
                sfx.0.push(SfxKind::Click);
            } else if keys.just_pressed(KeyCode::KeyB) {
                session.phase = GamePhase::BukuNasib;
                sfx.0.push(SfxKind::Click);
            } else if keys.just_pressed(KeyCode::KeyK) {
                session.phase = GamePhase::Credits;
                sfx.0.push(SfxKind::Click);
            }
        }
        GamePhase::Playing => {
            if keys.just_pressed(KeyCode::Tab) {
                if session.listings.is_empty() {
                    session.refresh_listings();
                }
                session.phase = GamePhase::Phone;
                sfx.0.push(SfxKind::Notif);
            } else if keys.just_pressed(KeyCode::Space) {
                session.begin_shift();
                sfx.0.push(SfxKind::Whistle);
            } else if keys.just_pressed(KeyCode::KeyN) {
                let before_job = session.run.job_id.clone();
                session.finish_shift_and_advance_day(1.0, "Auto");
                if session.run.job_id != before_job && session.phase != GamePhase::Ending {
                    sfx.0.push(SfxKind::Promo);
                } else {
                    sfx.0.push(SfxKind::Cash);
                }
            } else if keys.just_pressed(KeyCode::KeyP) {
                session.take_pinjol();
                sfx.0.push(SfxKind::Scam);
            } else if keys.just_pressed(KeyCode::KeyT) {
                session.repay_debt();
                sfx.0.push(SfxKind::Cash);
            } else if keys.just_pressed(KeyCode::KeyB) {
                session.phase = GamePhase::BukuNasib;
                sfx.0.push(SfxKind::Click);
            } else if keys.just_pressed(KeyCode::Escape) {
                session.phase = GamePhase::Menu;
                sfx.0.push(SfxKind::Click);
            } else if keys.just_pressed(KeyCode::KeyE)
                && let Some((kind, _)) = nearby
            {
                match kind {
                    SlotKind::InfoLokerBoard => {
                        if session.listings.is_empty() {
                            session.refresh_listings();
                        }
                        session.phase = GamePhase::Phone;
                        sfx.0.push(SfxKind::Notif);
                    }
                    _ => {
                        session.begin_shift();
                        sfx.0.push(SfxKind::Whistle);
                    }
                }
            }
        }
        GamePhase::Phone => {
            if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::Escape) {
                session.phase = GamePhase::Playing;
                sfx.0.push(SfxKind::Click);
            } else if let Some(idx) = pressed_1_to_4(&keys) {
                let before_scam = session.run.flag("kena_scam");
                let before_job = session.run.job_id.clone();
                session.apply_to_listing(idx);
                if session.run.flag("kena_scam") > before_scam {
                    sfx.0.push(SfxKind::Scam);
                } else if session.run.job_id != before_job {
                    sfx.0.push(SfxKind::Promo);
                } else {
                    sfx.0.push(SfxKind::Click);
                }
            } else if keys.just_pressed(KeyCode::KeyR) {
                session.refresh_listings();
                session.toast = "Grup chat INFO LOKER disegarkan!".into();
                sfx.0.push(SfxKind::Notif);
            } else if keys.just_pressed(KeyCode::KeyP) {
                session.take_pinjol();
                sfx.0.push(SfxKind::Scam);
            } else if keys.just_pressed(KeyCode::KeyT) {
                session.repay_debt();
                sfx.0.push(SfxKind::Cash);
            }
        }
        GamePhase::Shift => {
            let mut finished_mult = None;
            if let Some(ref mut mg) = session.shift {
                mg.tick(dt);
                if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter) {
                    finished_mult = mg.press();
                    sfx.0.push(SfxKind::Click);
                }
            }
            if let Some(mult) = finished_mult {
                let before_job = session.run.job_id.clone();
                session.finish_shift_and_advance_day(mult, "Shift");
                if session.run.job_id != before_job {
                    sfx.0.push(SfxKind::Promo);
                } else {
                    sfx.0.push(SfxKind::Cash);
                }
            } else if keys.just_pressed(KeyCode::KeyL) {
                session.finish_shift_and_advance_day(1.0, "Auto-Shift");
                sfx.0.push(SfxKind::Cash);
            } else if keys.just_pressed(KeyCode::Escape) {
                session.shift = None;
                session.phase = GamePhase::Playing;
                sfx.0.push(SfxKind::Click);
            }
        }
        GamePhase::Event => {
            if let Some(idx) = pressed_1_to_4(&keys)
                && idx < 3
            {
                session.choose_event_option(idx);
                sfx.0.push(SfxKind::Click);
            }
        }
        GamePhase::BukuNasib | GamePhase::Credits => {
            if keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::KeyB)
                || keys.just_pressed(KeyCode::KeyK)
                || keys.just_pressed(KeyCode::Enter)
            {
                session.phase = GamePhase::Menu;
                sfx.0.push(SfxKind::Click);
            }
        }
        GamePhase::Ending => {
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                session.phase = GamePhase::Menu;
                sfx.0.push(SfxKind::Click);
            } else if keys.just_pressed(KeyCode::KeyB) {
                session.phase = GamePhase::BukuNasib;
                sfx.0.push(SfxKind::Click);
            }
        }
    }
}

fn pressed_1_to_4(keys: &ButtonInput<KeyCode>) -> Option<usize> {
    if keys.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else if keys.just_pressed(KeyCode::Digit4) {
        Some(3)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    session: Res<GameSession>,
    diagnostics: Res<DiagnosticsStore>,
    nearby_q: Query<&NearbySlot, With<Player>>,
    mut hud_vis_q: Query<&mut Visibility, With<HudLayer>>,
    mut job_q: Query<&mut Text, JobTextFilter>,
    mut money_q: Query<&mut Text, MoneyTextFilter>,
    mut fps_q: Query<&mut Text, FpsTextFilter>,
    mut bars_q: Query<(&mut Node, &StatFill)>,
    mut prompt_vis_q: Query<&mut Visibility, (With<PromptPill>, Without<HudLayer>)>,
    mut prompt_text_q: Query<&mut Text, PromptTextFilter>,
    mut toast_q: Query<&mut Text, ToastTextFilter>,
) {
    let playing = session.phase == GamePhase::Playing;
    if let Ok(mut vis) = hud_vis_q.single_mut() {
        *vis = if playing {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !playing {
        return;
    }

    if let Ok(mut t) = job_q.single_mut() {
        **t = format!(
            "{} (T{})  ·  Hr {} (Usia {})",
            session.job_name(),
            session.job_tier(),
            session.run.day + 1,
            session.run.age()
        );
    }
    if let Ok(mut t) = money_q.single_mut() {
        **t = format!(
            "Rp {}   |   Utang Rp {}   |   Jeli {}",
            fmt_rp(session.run.uang),
            fmt_rp(session.run.utang),
            session.run.skill(Skill::Jeli)
        );
    }
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    if let Ok(mut t) = fps_q.single_mut() {
        **t = format!("{fps:.0} FPS");
    }

    for (mut node, fill) in &mut bars_q {
        let pct = match fill.0 {
            StatBarKind::Sehat => session.run.stats.kesehatan,
            StatBarKind::Waras => session.run.stats.waras,
            StatBarKind::Nama => session.run.stats.nama_baik,
            StatBarKind::Relasi => session.run.stats.relasi,
        }
        .clamp(0, 100);
        node.width = Val::Percent(pct as f32);
    }

    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());
    if let (Ok(mut pvis), Ok(mut ptxt)) = (prompt_vis_q.single_mut(), prompt_text_q.single_mut()) {
        match nearby {
            Some((SlotKind::InfoLokerBoard, lbl)) => {
                *pvis = Visibility::Visible;
                **ptxt = format!("[E] Baca {lbl}");
            }
            Some((_, lbl)) => {
                *pvis = Visibility::Visible;
                **ptxt = format!("[E] Mulai Shift di {lbl}");
            }
            None => {
                *pvis = Visibility::Hidden;
            }
        }
    }

    if let Ok(mut t) = toast_q.single_mut() {
        **t = session.toast.clone();
    }
}

/// Bangun ulang kartu modal HANYA saat phase atau isi state berubah (super ringan, 0 alokasi per frame!).
pub fn rebuild_modal_ui(
    mut commands: Commands,
    session: Res<GameSession>,
    mut cache: ResMut<UiCache>,
    modal_q: Query<(Entity, Option<&Children>), With<ModalHost>>,
    mut bg_q: Query<&mut BackgroundColor, With<ModalHost>>,
) {
    let rev = (session.selected_bg_idx as u64)
        ^ ((session.listings.len() as u64) << 8)
        ^ ((session.run.day as u64) << 16)
        ^ ((session.run.uang as u64).wrapping_mul(31))
        ^ ((session.run.utang as u64).wrapping_mul(17))
        ^ ((session.buku_nasib.unlocked_endings.len() as u64) << 40);

    if cache.last_phase == Some(session.phase) && cache.last_revision == rev {
        return;
    }
    cache.last_phase = Some(session.phase);
    cache.last_revision = rev;

    let Ok((host, children)) = modal_q.single() else {
        return;
    };
    if let Some(ch) = children {
        for entity in ch.iter() {
            commands.entity(entity).despawn();
        }
    }
    if let Ok(mut bg) = bg_q.single_mut() {
        *bg = if session.phase == GamePhase::Playing {
            BackgroundColor(Color::NONE)
        } else {
            BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.56))
        };
    }

    commands
        .entity(host)
        .with_children(|root| match session.phase {
            GamePhase::Playing => {}
            GamePhase::Menu => build_menu_card(root, &session),
            GamePhase::Phone => build_phone_card(root, &session),
            GamePhase::Shift => build_shift_card(root, &session),
            GamePhase::Event => build_event_card(root, &session),
            GamePhase::BukuNasib => build_buku_nasib_card(root, &session),
            GamePhase::Credits => build_credits_card(root, &session),
            GamePhase::Ending => build_ending_card(root, &session),
        });
}

/// Update posisi jarum & zona hijau pada Shift Minigame setiap frame tanpa rebuild modal.
pub fn animate_shift_gauge(
    session: Res<GameSession>,
    mut cursor_q: Query<&mut Node, (With<ShiftCursorBar>, Without<ShiftZoneBar>)>,
    mut zone_q: Query<&mut Node, (With<ShiftZoneBar>, Without<ShiftCursorBar>)>,
    mut meta_q: Query<&mut Text, With<ShiftMetaText>>,
) {
    if session.phase != GamePhase::Shift {
        return;
    }
    let Some(ref mg) = session.shift else {
        return;
    };
    if let Ok(mut n) = cursor_q.single_mut() {
        n.left = Val::Percent((mg.cursor * 96.0).clamp(0.0, 96.0));
    }
    if let Ok(mut n) = zone_q.single_mut() {
        let start = ((mg.zone_center - mg.zone_half) * 100.0).clamp(0.0, 100.0);
        let width = (mg.zone_half * 2.0 * 100.0).clamp(4.0, 100.0 - start);
        n.left = Val::Percent(start);
        n.width = Val::Percent(width);
    }
    if let Ok(mut t) = meta_q.single_mut() {
        **t = format!(
            "Ronde {}/{}   ·   Tepat: {}   ·   {}",
            mg.round, mg.total_rounds, mg.hits, mg.last_feedback
        );
    }
}

fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    width_px: f32,
    border: Color,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: Val::Px(width_px),
                padding: UiRect::all(Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                ..default()
            },
            BackgroundColor(C_BG_CARD),
            BorderColor::all(border),
        ))
        .with_children(build);
}

fn spawn_badge(parent: &mut ChildSpawnerCommands, label: &str, bg: Color, fg: Color) {
    parent.spawn((
        Node {
            align_self: AlignSelf::FlexStart,
            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(bg),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(12.0),
                ..default()
            },
            TextColor(fg),
        )],
    ));
}

fn build_menu_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 780.0, C_GOLD, |c| {
        spawn_badge(
            c,
            "KOTA GEMAH RIPAH  ·  SIMULASI KARIER 3D",
            C_GOLD,
            Color::srgb(0.10, 0.08, 0.04),
        );
        c.spawn((
            Text::new("INFO LOKER"),
            TextFont {
                font_size: FontSize::Px(42.0),
                ..default()
            },
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new("\"Hidup itu keras. Untung ada info loker.\""),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(C_MUTED),
        ));

        c.spawn((
            Text::new("Pilih Latar Belakang (tekan [1], [2], atau [3]):"),
            TextFont {
                font_size: FontSize::Px(13.5),
                ..default()
            },
            TextColor(C_GOLD),
        ));

        // 3 kartu latar belakang sejajar
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            width: Val::Percent(100.0),
            ..default()
        })
        .with_children(|row| {
            for (i, bg) in session.content.backgrounds().iter().enumerate() {
                let selected = i == session.selected_bg_idx;
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        border: UiRect::all(Val::Px(if selected { 2.5 } else { 1.0 })),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(if selected {
                        Color::srgba(0.98, 0.80, 0.22, 0.16)
                    } else {
                        C_BG_SOFT
                    }),
                    BorderColor::all(if selected {
                        C_GOLD
                    } else {
                        Color::srgba(1.0, 1.0, 1.0, 0.15)
                    }),
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new(format!("[{}] {}", i + 1, bg.nama)),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(if selected { C_GOLD } else { C_TEXT }),
                    ));
                    card.spawn((
                        Text::new(format!(
                            "Modal: Rp {}\nUtang: Rp {}\nIjazah: {}",
                            fmt_rp(bg.uang),
                            fmt_rp(bg.utang),
                            if bg.ijazah { "Ada" } else { "Tidak" }
                        )),
                        TextFont {
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(C_MUTED),
                    ));
                });
            }
        });

        // Strip tombol bawah
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            margin: UiRect::top(Val::Px(6.0)),
            ..default()
        })
        .with_children(|btns| {
            spawn_badge(btns, "[Enter]  MULAI RUN BARU", C_ORANGE, Color::WHITE);
            if session.has_saved_run {
                spawn_badge(btns, "[C]  LANJUT SAVE", C_GREEN, Color::WHITE);
            }
            spawn_badge(btns, "[B]  BUKU NASIB", C_BG_SOFT, C_TEXT);
            spawn_badge(btns, "[K]  KREDIT & LISENSI OSM", C_BG_SOFT, C_MUTED);
        });
    });
}

fn build_phone_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 460.0, C_GREEN, |c| {
        // Header smartphone hijau ala grup chat Info Loker
        c.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.44, 0.30)),
        ))
        .with_children(|hdr| {
            hdr.spawn((
                Text::new("GRUP: INFO LOKER KOTA"),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            hdr.spawn((
                Text::new(format!(
                    "428 anggota  ·  Skill Jeli kamu: {} (membuka tanda bahaya)",
                    session.run.skill(Skill::Jeli)
                )),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.96, 0.88)),
            ));
        });

        // Bubble pesan lowongan
        if session.listings.is_empty() {
            c.spawn((
                Text::new("Belum ada lowongan baru. Tekan [R] untuk segarkan."),
                TextFont {
                    font_size: FontSize::Px(13.5),
                    ..default()
                },
                TextColor(C_MUTED),
            ));
        } else {
            for (i, l) in session.listings.iter().enumerate() {
                let flagged = l.visible_hint.is_some();
                c.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(if flagged {
                        Color::srgba(0.92, 0.26, 0.24, 0.16)
                    } else {
                        C_BG_SOFT
                    }),
                    BorderColor::all(if flagged {
                        C_RED
                    } else {
                        Color::srgba(1.0, 1.0, 1.0, 0.12)
                    }),
                ))
                .with_children(|bub| {
                    bub.spawn((
                        Text::new(format!("[{}] {}  ·  {:?}", i + 1, l.title, l.source)),
                        TextFont {
                            font_size: FontSize::Px(14.5),
                            ..default()
                        },
                        TextColor(C_TEXT),
                    ));
                    bub.spawn((
                        Text::new(format!(
                            "Gaji ditawarkan: Rp {}/hari",
                            fmt_rp(l.advertised_wage)
                        )),
                        TextFont {
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(C_GREEN),
                    ));
                    if let Some(h) = &l.visible_hint {
                        bub.spawn((
                            Text::new(format!("WASPADA: {h}")),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.56, 0.54)),
                        ));
                    }
                });
            }
        }

        // Info dompet & tombol cepat
        c.spawn((
            Text::new(format!(
                "Dompet: Rp {}   |   Utang Pinjol: Rp {} (14%/bln)",
                fmt_rp(session.run.uang),
                fmt_rp(session.run.utang)
            )),
            TextFont {
                font_size: FontSize::Px(12.5),
                ..default()
            },
            TextColor(C_GOLD),
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|btns| {
            spawn_badge(btns, "[1-4] Lamar", C_GREEN, Color::WHITE);
            spawn_badge(btns, "[R] Segarkan", C_BLUE, Color::WHITE);
            spawn_badge(btns, "[P] Pinjol +2jt", C_RED, Color::WHITE);
            spawn_badge(btns, "[T] Cicil Utang", C_BG_SOFT, C_TEXT);
            spawn_badge(btns, "[Tab] Tutup HP", C_BG_SOFT, C_MUTED);
        });
    });
}

fn build_shift_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    let Some(ref mg) = session.shift else {
        return;
    };
    spawn_card(root, 560.0, C_ORANGE, |c| {
        spawn_badge(c, "SHIFT KERJA AKTIF", C_ORANGE, Color::WHITE);
        c.spawn((
            Text::new(mg.title.clone()),
            TextFont {
                font_size: FontSize::Px(22.0),
                ..default()
            },
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new(mg.prompt.clone()),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(C_MUTED),
        ));

        // Gauge bar grafis sungguhan (trak gelap + zona hijau + jarum emas!)
        c.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(34.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                margin: UiRect::vertical(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.14, 0.16, 0.20)),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.25)),
        ))
        .with_children(|track| {
            track.spawn((
                ShiftZoneBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(40.0),
                    width: Val::Percent(26.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.22, 0.80, 0.44, 0.80)),
            ));
            track.spawn((
                ShiftCursorBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(5.0),
                    width: Val::Px(14.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(C_GOLD),
            ));
        });

        c.spawn((
            ShiftMetaText,
            Text::new("Ronde 1/3"),
            TextFont {
                font_size: FontSize::Px(14.5),
                ..default()
            },
            TextColor(C_GOLD),
        ));

        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|btns| {
            spawn_badge(btns, "[SPACE] EKSEKUSI", C_GREEN, Color::WHITE);
            spawn_badge(btns, "[L] Lewati Shift (Auto)", C_BG_SOFT, C_TEXT);
            spawn_badge(btns, "[Esc] Batal", C_BG_SOFT, C_MUTED);
        });
    });
}

fn build_event_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    let Some(ref ev) = session.active_event else {
        return;
    };
    spawn_card(root, 600.0, C_ORANGE, |c| {
        spawn_badge(c, "KEJADIAN DI KOTA GEMAH RIPAH", C_ORANGE, Color::WHITE);
        c.spawn((
            Text::new(ev.text.clone()),
            TextFont {
                font_size: FontSize::Px(17.5),
                ..default()
            },
            TextColor(C_TEXT),
        ));
        for (i, ch) in ev.choices.iter().enumerate() {
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(C_BG_SOFT),
                BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.45)),
                children![(
                    Text::new(format!("[{}]  {}", i + 1, ch.text)),
                    TextFont {
                        font_size: FontSize::Px(14.5),
                        ..default()
                    },
                    TextColor(C_GOLD),
                )],
            ));
        }
    });
}

fn build_buku_nasib_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 720.0, C_BLUE, |c| {
        spawn_badge(
            c,
            &format!(
                "BUKU NASIB  ·  {}/{} TERBUKA  ·  TOTAL RUN: {}",
                session.buku_nasib.unlocked_endings.len(),
                session.content.endings().len(),
                session.buku_nasib.total_runs
            ),
            C_BLUE,
            Color::WHITE,
        );
        for e in session.content.endings() {
            let unlocked = session.buku_nasib.unlocked_endings.contains(&e.id);
            let cat_color = match e.category {
                EndingCategory::Puncak => C_GOLD,
                EndingCategory::Mapan => C_BLUE,
                EndingCategory::Biasa => C_GREEN,
                EndingCategory::Gagal => C_RED,
                EndingCategory::Moral => Color::srgb(0.68, 0.42, 0.94),
                EndingCategory::Absurd => C_ORANGE,
            };
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(C_BG_SOFT),
            ))
            .with_children(|row| {
                row.spawn((
                    Text::new(format!("{:?}", e.category).to_uppercase()),
                    TextFont {
                        font_size: FontSize::Px(10.5),
                        ..default()
                    },
                    TextColor(cat_color),
                    Node {
                        width: Val::Px(62.0),
                        ..default()
                    },
                ));
                row.spawn((
                    Text::new(if unlocked {
                        format!("{} — {}", e.nama, e.deskripsi)
                    } else {
                        "Ending Terkunci (??? )".into()
                    }),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(if unlocked { C_TEXT } else { C_MUTED }),
                ));
            });
        }
        spawn_badge(c, "[Esc / Enter] Kembali ke Menu", C_BG_SOFT, C_TEXT);
    });
}

fn build_credits_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 620.0, C_GOLD, |c| {
        spawn_badge(
            c,
            "KREDIT & LISENSI DATA",
            C_GOLD,
            Color::srgb(0.1, 0.08, 0.04),
        );
        c.spawn((
            Text::new(format!(
                "INFO LOKER — Vertical Slice v0.2\nEngine: Rust + Bevy 0.20.1 (Vulkan)\nPeta: {}\n\nAtribusi wajib:\n{}\nLisensi: {}\n\nSeluruh nama tempat, instansi, perusahaan, dan tokoh di dalam game 100% fiktif.",
                session.world.manifest.display_name,
                session.world.manifest.attribution,
                session.world.manifest.license
            )),
            TextFont {
                font_size: FontSize::Px(14.5),
                ..default()
            },
            TextColor(C_TEXT),
        ));
        spawn_badge(c, "[Esc / Enter] Kembali ke Menu", C_BG_SOFT, C_TEXT);
    });
}

fn build_ending_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    let eid = session.run.ending_id.as_deref().unwrap_or("pensiun_biasa");
    let (nama, kat, desk) = match session.content.ending(eid) {
        Some(e) => (
            e.nama.as_str(),
            format!("{:?}", e.category).to_uppercase(),
            e.deskripsi.as_str(),
        ),
        None => (eid, "-".into(), "-"),
    };
    spawn_card(root, 600.0, C_GOLD, |c| {
        spawn_badge(
            c,
            &format!("AKHIR PERJALANAN  ·  {kat}"),
            C_GOLD,
            Color::srgb(0.1, 0.08, 0.04),
        );
        c.spawn((
            Text::new(nama.to_string()),
            TextFont {
                font_size: FontSize::Px(30.0),
                ..default()
            },
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new(format!("\"{desk}\"")),
            TextFont {
                font_size: FontSize::Px(15.5),
                ..default()
            },
            TextColor(C_MUTED),
        ));
        c.spawn((
            Text::new(format!(
                "Pekerjaan Akhir : {}\nLama Hidup      : {} hari (usia {})\nSaldo Akhir     : Rp {}\nUtang Akhir     : Rp {}\nBuku Nasib      : {}/{} terbuka",
                session.job_name(),
                session.run.day,
                session.run.age(),
                fmt_rp(session.run.uang),
                fmt_rp(session.run.utang),
                session.buku_nasib.unlocked_endings.len(),
                session.content.endings().len()
            )),
            TextFont {
                font_size: FontSize::Px(14.0),
                ..default()
            },
            TextColor(C_GOLD),
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|btns| {
            spawn_badge(btns, "[Enter] Main Lagi", C_ORANGE, Color::WHITE);
            spawn_badge(btns, "[B] Lihat Buku Nasib", C_BLUE, Color::WHITE);
        });
    });
}
