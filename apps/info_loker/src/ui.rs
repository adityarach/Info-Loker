//! UI game lengkap bergaya Indonesia modern:
//! - Seluruh tombol & kartu bisa DIKLIK MOUSE (`bevy::ui_widgets::Button` + `observe(Activate)`)
//!   sekaligus mendukung shortcut keyboard.
//! - **Minimap real-time** di pojok kanan atas (jalan, bangunan, penanda POI, titik pemain live!).
//! - **Peta Kota Penuh `[M]`** lengkap dengan legenda lokasi & koordinat pemain.
//! - Kartu HUD stat visual, HP In-Game mockup chat, Shift Gauge grafis, Event, Buku Nasib, Kredit ODbL, Ending.

use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, fmt_rp};
use crate::world_view::{NearbySlot, Player};
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use il_core::{EndingCategory, Skill};
use osm_baker::model::SlotKind;

const C_BG_CARD: Color = Color::srgba(0.08, 0.10, 0.13, 0.92);
const C_BG_SOFT: Color = Color::srgba(0.14, 0.17, 0.23, 0.95);
const C_GOLD: Color = Color::srgb(0.98, 0.80, 0.22);
const C_ORANGE: Color = Color::srgb(0.94, 0.48, 0.18);
const C_GREEN: Color = Color::srgb(0.24, 0.76, 0.45);
const C_RED: Color = Color::srgb(0.92, 0.30, 0.28);
const C_BLUE: Color = Color::srgb(0.28, 0.64, 0.94);
const C_TEXT: Color = Color::srgb(0.96, 0.95, 0.90);
const C_MUTED: Color = Color::srgb(0.72, 0.75, 0.80);

const MINIMAP_PX: f32 = 156.0;
const BIGMAP_PX: f32 = 340.0;

#[derive(Clone, Copy, Debug)]
pub enum UiAction {
    SelectBg(usize),
    StartRun,
    ContinueSave,
    SetPhase(GamePhase),
    ApplyListing(usize),
    RefreshListings,
    TakePinjol,
    RepayDebt,
    StartShift,
    ShiftPress,
    ShiftAuto,
    ShiftCancel,
    AutoDay,
    EventChoice(usize),
}

#[derive(Resource, Default)]
pub struct PendingUiActions(pub Vec<UiAction>);

#[derive(Component)]
pub struct HudLayer;
#[derive(Component)]
pub struct HudJobText;
#[derive(Component)]
pub struct HudMoneyText;
#[derive(Component)]
pub struct HudObjectiveTitle;
#[derive(Component)]
pub struct HudObjectiveHint;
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
#[derive(Component)]
pub struct MinimapPlayerDot;
#[derive(Component)]
pub struct MinimapTargetDot;
#[derive(Component)]
pub struct BigMapPlayerDot;
#[derive(Component)]
pub struct ShiftCursorBar;
#[derive(Component)]
pub struct ShiftZoneBar;
#[derive(Component)]
pub struct ShiftMetaText;

#[derive(Resource, Default)]
pub struct UiCache {
    last_phase: Option<GamePhase>,
    last_revision: u64,
}

type ObjTitleFilter = (
    With<HudObjectiveTitle>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveHint>,
);
type ObjHintFilter = (
    With<HudObjectiveHint>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
);
type JobTextFilter = (
    With<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type MoneyTextFilter = (
    With<HudMoneyText>,
    Without<HudJobText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type FpsTextFilter = (
    With<HudFpsText>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type PromptTextFilter = (
    With<PromptPillText>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type ToastTextFilter = (
    With<ToastText>,
    Without<HudJobText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type MiniDotFilter = (
    With<MinimapPlayerDot>,
    Without<StatFill>,
    Without<BigMapPlayerDot>,
    Without<MinimapTargetDot>,
);
type MiniTargetFilter = (
    With<MinimapTargetDot>,
    Without<StatFill>,
    Without<BigMapPlayerDot>,
    Without<MinimapPlayerDot>,
);
type BigDotFilter = (
    With<BigMapPlayerDot>,
    Without<StatFill>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
);

pub fn setup_ui(mut commands: Commands, session: Res<GameSession>) {
    commands.insert_resource(UiCache::default());
    commands.insert_resource(PendingUiActions::default());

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
                    width: Val::Px(280.0),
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
                        font_size: FontSize::Px(15.5),
                        ..default()
                    },
                    TextColor(C_GOLD),
                    HudJobText,
                ));
                card.spawn((
                    Text::new("Rp 0"),
                    TextFont {
                        font_size: FontSize::Px(12.5),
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

            // Kartu Misi Sekarang (arah jelas apa yang harus dilakukan!)
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(176.0),
                    left: Val::Px(14.0),
                    width: Val::Px(280.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.14, 0.11, 0.04, 0.90)),
                BorderColor::all(C_GOLD),
            ))
            .with_children(|obj| {
                obj.spawn((
                    Text::new("MISI SEKARANG"),
                    TextFont {
                        font_size: FontSize::Px(10.5),
                        ..default()
                    },
                    TextColor(C_ORANGE),
                ));
                obj.spawn((
                    Text::new("1/5 Cari Papan Info Loker"),
                    TextFont {
                        font_size: FontSize::Px(13.5),
                        ..default()
                    },
                    TextColor(C_GOLD),
                    HudObjectiveTitle,
                ));
                obj.spawn((
                    Text::new("Ikuti panah emas di layar"),
                    TextFont {
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(C_TEXT),
                    HudObjectiveHint,
                ));
            });

            // Minimap + chip FPS pojok kanan atas
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                right: Val::Px(14.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    Node {
                        width: Val::Px(MINIMAP_PX),
                        height: Val::Px(MINIMAP_PX),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.10, 0.14, 0.12, 0.90)),
                    BorderColor::all(C_GOLD),
                ))
                .with_children(|map| {
                    populate_map_canvas(map, &session, MINIMAP_PX, true);
                });

                col.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(C_BG_CARD),
                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                    children![(
                        Text::new("PETA [M] · 60 FPS"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(C_MUTED),
                        HudFpsText,
                    )],
                ));
            });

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

            // Prompt interaksi kuning kontekstual
            root.spawn((
                PromptPill,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(92.0),
                    left: Val::Percent(50.0),
                    margin: UiRect {
                        left: Val::Px(-170.0),
                        ..default()
                    },
                    width: Val::Px(340.0),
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

            // Toast + strip kontrol bawah
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(12.0),
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                align_items: AlignItems::Center,
                ..default()
            })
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
                    BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.78)),
                    children![(
                        Text::new("WASD Jalan · Mouse Lihat · Scroll Zoom · [M] Peta · [Tab] HP Loker · [Space] Shift · [N] Hari Baru · [P] Pinjol · [Esc] Menu"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(C_MUTED),
                    )],
                ));
            });
        });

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
        BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.45)),
    ));
}

fn world_to_map(x: f32, z: f32, size_px: f32, bounds: (f32, f32, f32, f32)) -> (f32, f32) {
    let (min_x, max_x, min_z, max_z) = bounds;
    let span_x = (max_x - min_x).max(1.0);
    let span_z = (max_z - min_z).max(1.0);
    let px = ((x - min_x) / span_x).clamp(0.02, 0.98) * size_px;
    let py = ((z - min_z) / span_z).clamp(0.02, 0.98) * size_px;
    (px, py)
}

fn slot_color(kind: SlotKind) -> Color {
    match kind {
        SlotKind::InfoLokerBoard => C_GOLD,
        SlotKind::Parking => C_ORANGE,
        SlotKind::Terminal => C_BLUE,
        SlotKind::Market => C_GREEN,
        SlotKind::Hospital => C_RED,
        SlotKind::Mine => Color::srgb(0.92, 0.68, 0.14),
        _ => C_MUTED,
    }
}

fn populate_map_canvas(
    map: &mut ChildSpawnerCommands,
    session: &GameSession,
    size_px: f32,
    is_mini: bool,
) {
    let bounds = session.world.world_bounds();
    let (min_x, max_x, min_z, max_z) = bounds;
    let sx = size_px / (max_x - min_x).max(1.0);
    let sz = size_px / (max_z - min_z).max(1.0);

    // Garis jalan silang utama sebagai referensi navigasi
    let (rx, rz) = world_to_map(0.0, 0.0, size_px, bounds);
    map.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(rz - 2.0),
            width: Val::Px(size_px),
            height: Val::Px(if is_mini { 4.0 } else { 8.0 }),
            ..default()
        },
        BackgroundColor(Color::srgba(0.32, 0.34, 0.38, 0.9)),
    ));
    map.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(rx - 2.0),
            top: Val::Px(0.0),
            width: Val::Px(if is_mini { 4.0 } else { 8.0 }),
            height: Val::Px(size_px),
            ..default()
        },
        BackgroundColor(Color::srgba(0.32, 0.34, 0.38, 0.9)),
    ));

    // Gambar hingga 260 bangunan terbesar/tersebar agar Minimap & Peta Penuh tetap tajam & ringan
    let stride = (session.world.colliders.len() / 260).max(1);
    for b in session.world.colliders.iter().step_by(stride) {
        let (x0, y0) = world_to_map(b.min_x, b.min_z, size_px, bounds);
        let w = ((b.max_x - b.min_x) * sx).max(2.0);
        let h = ((b.max_z - b.min_z) * sz).max(2.0);
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(x0),
                top: Val::Px(y0),
                width: Val::Px(w),
                height: Val::Px(h),
                ..default()
            },
            BackgroundColor(Color::srgba(0.68, 0.62, 0.52, 0.85)),
        ));
    }

    // Penanda warna POI (batasi 48 agar tidak penuh sesak di peta OSM padat)
    let dot_sz = if is_mini { 7.0 } else { 11.0 };
    let slot_stride = (session.world.slots.len() / 48).max(1);
    for s in session.world.slots.iter().step_by(slot_stride) {
        let (px, py) = world_to_map(s.pos[0], s.pos[2], size_px, bounds);
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(px - dot_sz * 0.5),
                top: Val::Px(py - dot_sz * 0.5),
                width: Val::Px(dot_sz),
                height: Val::Px(dot_sz),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(slot_color(s.kind)),
            BorderColor::all(Color::BLACK),
        ));
    }

    // Titik posisi pemain live
    let p_sz = if is_mini { 9.0 } else { 14.0 };
    let (ppx, ppy) = world_to_map(session.player_pos.x, session.player_pos.y, size_px, bounds);
    if is_mini {
        map.spawn((
            MinimapTargetDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ppx - 7.0),
                top: Val::Px(ppy - 7.0),
                width: Val::Px(14.0),
                height: Val::Px(14.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.84, 0.12, 0.35)),
            BorderColor::all(C_GOLD),
        ));
        map.spawn((
            MinimapPlayerDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ppx - p_sz * 0.5),
                top: Val::Px(ppy - p_sz * 0.5),
                width: Val::Px(p_sz),
                height: Val::Px(p_sz),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::srgb(0.94, 0.25, 0.15)),
        ));
    } else {
        map.spawn((
            BigMapPlayerDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ppx - p_sz * 0.5),
                top: Val::Px(ppy - p_sz * 0.5),
                width: Val::Px(p_sz),
                height: Val::Px(p_sz),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::srgb(0.94, 0.25, 0.15)),
        ));
    }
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
                    width: Val::Px(194.0),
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

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    bg: Color,
    fg: Color,
    action: UiAction,
) {
    parent.spawn((
        Button,
        Node {
            padding: UiRect::axes(Val::Px(13.0), Val::Px(8.0)),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.22)),
        observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
            q.0.push(action);
        }),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(12.5),
                ..default()
            },
            TextColor(fg),
        )],
    ));
}

pub fn handle_game_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut actions: ResMut<PendingUiActions>,
    mut sfx: ResMut<SfxQueue>,
    nearby_q: Query<&NearbySlot, With<Player>>,
) {
    let dt = time.delta_secs();
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());

    // 1. Proses klik tombol UI mouse
    for act in actions.0.drain(..) {
        apply_action(act, &mut session, &mut sfx);
    }

    // 2. Shortcut keyboard
    match session.phase {
        GamePhase::Menu => {
            if keys.just_pressed(KeyCode::Digit1) {
                apply_action(UiAction::SelectBg(0), &mut session, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Digit2) {
                apply_action(UiAction::SelectBg(1), &mut session, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Digit3) {
                apply_action(UiAction::SelectBg(2), &mut session, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                apply_action(UiAction::StartRun, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyC) && session.has_saved_run {
                apply_action(UiAction::ContinueSave, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyK) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Credits),
                    &mut session,
                    &mut sfx,
                );
            }
        }
        GamePhase::Playing => {
            if keys.just_pressed(KeyCode::Tab) {
                apply_action(UiAction::SetPhase(GamePhase::Phone), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyM) {
                apply_action(UiAction::SetPhase(GamePhase::Map), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::Space) {
                apply_action(UiAction::StartShift, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyN) {
                apply_action(UiAction::AutoDay, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyP) {
                apply_action(UiAction::TakePinjol, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyT) {
                apply_action(UiAction::RepayDebt, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Escape) {
                apply_action(UiAction::SetPhase(GamePhase::Menu), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyE)
                && let Some((kind, _)) = nearby
            {
                match kind {
                    SlotKind::InfoLokerBoard => {
                        apply_action(UiAction::SetPhase(GamePhase::Phone), &mut session, &mut sfx);
                    }
                    _ => apply_action(UiAction::StartShift, &mut session, &mut sfx),
                }
            }
        }
        GamePhase::Phone => {
            if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut sfx,
                );
            } else if let Some(idx) = pressed_1_to_4(&keys) {
                apply_action(UiAction::ApplyListing(idx), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyR) {
                apply_action(UiAction::RefreshListings, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyP) {
                apply_action(UiAction::TakePinjol, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyT) {
                apply_action(UiAction::RepayDebt, &mut session, &mut sfx);
            }
        }
        GamePhase::Map => {
            if keys.just_pressed(KeyCode::KeyM)
                || keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::Enter)
            {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut sfx,
                );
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
                sfx.0.push(if session.run.job_id != before_job {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            } else if keys.just_pressed(KeyCode::KeyL) {
                apply_action(UiAction::ShiftAuto, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::Escape) {
                apply_action(UiAction::ShiftCancel, &mut session, &mut sfx);
            }
        }
        GamePhase::Event => {
            if let Some(idx) = pressed_1_to_4(&keys)
                && idx < 3
            {
                apply_action(UiAction::EventChoice(idx), &mut session, &mut sfx);
            }
        }
        GamePhase::BukuNasib | GamePhase::Credits => {
            if keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::KeyB)
                || keys.just_pressed(KeyCode::KeyK)
                || keys.just_pressed(KeyCode::Enter)
            {
                apply_action(UiAction::SetPhase(GamePhase::Menu), &mut session, &mut sfx);
            }
        }
        GamePhase::Ending => {
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                apply_action(UiAction::SetPhase(GamePhase::Menu), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut sfx,
                );
            }
        }
    }
}

fn apply_action(act: UiAction, session: &mut GameSession, sfx: &mut SfxQueue) {
    match act {
        UiAction::SelectBg(i) => {
            session.selected_bg_idx = i % session.content.backgrounds().len();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::StartRun => {
            session.start_new_run();
            sfx.0.push(SfxKind::Whistle);
        }
        UiAction::ContinueSave => {
            session.continue_saved_run();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::SetPhase(p) => {
            if p == GamePhase::Phone && session.listings.is_empty() {
                session.refresh_listings();
            }
            session.phase = p;
            sfx.0.push(if p == GamePhase::Phone {
                SfxKind::Notif
            } else {
                SfxKind::Click
            });
        }
        UiAction::ApplyListing(idx) => {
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
        }
        UiAction::RefreshListings => {
            session.refresh_listings();
            session.toast = "Grup chat INFO LOKER disegarkan!".into();
            sfx.0.push(SfxKind::Notif);
        }
        UiAction::TakePinjol => {
            session.take_pinjol();
            sfx.0.push(SfxKind::Scam);
        }
        UiAction::RepayDebt => {
            session.repay_debt();
            sfx.0.push(SfxKind::Cash);
        }
        UiAction::StartShift => {
            session.begin_shift();
            sfx.0.push(SfxKind::Whistle);
        }
        UiAction::ShiftPress => {
            let mut finished_mult = None;
            if let Some(ref mut mg) = session.shift {
                finished_mult = mg.press();
                sfx.0.push(SfxKind::Click);
            }
            if let Some(mult) = finished_mult {
                let before_job = session.run.job_id.clone();
                session.finish_shift_and_advance_day(mult, "Shift");
                sfx.0.push(if session.run.job_id != before_job {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            }
        }
        UiAction::ShiftAuto => {
            session.finish_shift_and_advance_day(1.0, "Auto-Shift");
            sfx.0.push(SfxKind::Cash);
        }
        UiAction::ShiftCancel => {
            session.shift = None;
            session.phase = GamePhase::Playing;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::AutoDay => {
            let before_job = session.run.job_id.clone();
            session.finish_shift_and_advance_day(1.0, "Auto");
            sfx.0.push(
                if session.run.job_id != before_job && session.phase != GamePhase::Ending {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                },
            );
        }
        UiAction::EventChoice(idx) => {
            session.choose_event_option(idx);
            sfx.0.push(SfxKind::Click);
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
    mut obj_title_q: Query<&mut Text, ObjTitleFilter>,
    mut obj_hint_q: Query<&mut Text, ObjHintFilter>,
    mut fps_q: Query<&mut Text, FpsTextFilter>,
    mut bars_q: Query<(&mut Node, &StatFill)>,
    mut mini_dot_q: Query<&mut Node, MiniDotFilter>,
    mut mini_target_q: Query<&mut Node, MiniTargetFilter>,
    mut big_dot_q: Query<&mut Node, BigDotFilter>,
    mut prompt_vis_q: Query<&mut Visibility, (With<PromptPill>, Without<HudLayer>)>,
    mut prompt_text_q: Query<&mut Text, PromptTextFilter>,
    mut toast_q: Query<&mut Text, ToastTextFilter>,
) {
    let bounds = session.world.world_bounds();
    if let Ok(mut dot) = mini_dot_q.single_mut() {
        let (px, py) = world_to_map(
            session.player_pos.x,
            session.player_pos.y,
            MINIMAP_PX,
            bounds,
        );
        dot.left = Val::Px(px - 4.5);
        dot.top = Val::Px(py - 4.5);
    }
    if let Ok(mut dot) = big_dot_q.single_mut() {
        let (px, py) = world_to_map(
            session.player_pos.x,
            session.player_pos.y,
            BIGMAP_PX,
            bounds,
        );
        dot.left = Val::Px(px - 7.0);
        dot.top = Val::Px(py - 7.0);
    }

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

    let obj = session.current_objective();
    if let Ok(mut tdot) = mini_target_q.single_mut()
        && let Some(tp) = obj.target_pos
    {
        let (tx, ty) = world_to_map(tp.x, tp.y, MINIMAP_PX, bounds);
        tdot.left = Val::Px(tx - 7.0);
        tdot.top = Val::Px(ty - 7.0);
    }
    if let Ok(mut t) = obj_title_q.single_mut() {
        **t = obj.title;
    }
    if let Ok(mut t) = obj_hint_q.single_mut() {
        **t = obj.hint;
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
            "Rp {}  |  Utang Rp {}  |  Jeli {}",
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
        **t = format!("PETA [M]  ·  {fps:.0} FPS");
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
        ^ ((session.toast.len() as u64) << 24)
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
            GamePhase::Map => build_big_map_card(root, &session),
            GamePhase::Shift => build_shift_card(root, &session),
            GamePhase::Event => build_event_card(root, &session),
            GamePhase::BukuNasib => build_buku_nasib_card(root, &session),
            GamePhase::Credits => build_credits_card(root, &session),
            GamePhase::Ending => build_ending_card(root, &session),
        });
}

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
                padding: UiRect::all(Val::Px(22.0)),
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

fn build_menu_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 800.0, C_GOLD, |c| {
        c.spawn((
            Node {
                align_self: AlignSelf::FlexStart,
                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(C_GOLD),
            children![(
                Text::new("KOTA GEMAH RIPAH  ·  SIMULASI KARIER 3D"),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(Color::srgb(0.10, 0.08, 0.04)),
            )],
        ));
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
                font_size: FontSize::Px(15.5),
                ..default()
            },
            TextColor(C_MUTED),
        ));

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
                    Button,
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
                    observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                        q.0.push(UiAction::SelectBg(i));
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
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(C_MUTED),
                    ));
                });
            }
        });

        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(10.0),
            row_gap: Val::Px(8.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|btns| {
            spawn_action_button(
                btns,
                "MULAI RUN BARU  [Enter]",
                C_ORANGE,
                Color::WHITE,
                UiAction::StartRun,
            );
            if session.has_saved_run {
                spawn_action_button(
                    btns,
                    "LANJUT SAVE  [C]",
                    C_GREEN,
                    Color::WHITE,
                    UiAction::ContinueSave,
                );
            }
            spawn_action_button(
                btns,
                "BUKU NASIB  [B]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::SetPhase(GamePhase::BukuNasib),
            );
            spawn_action_button(
                btns,
                "KREDIT OSM  [K]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::SetPhase(GamePhase::Credits),
            );
        });
    });
}

fn build_big_map_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 640.0, C_GOLD, |c| {
        c.spawn((
            Text::new(format!(
                "PETA KOTA GEMAH RIPAH  ·  Posisi kamu: ({:.0}, {:.0})",
                session.player_pos.x, session.player_pos.y
            )),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(C_GOLD),
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(18.0),
            align_items: AlignItems::FlexStart,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: Val::Px(BIGMAP_PX),
                    height: Val::Px(BIGMAP_PX),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.10, 0.14, 0.12, 0.95)),
                BorderColor::all(C_GOLD),
            ))
            .with_children(|map| {
                populate_map_canvas(map, session, BIGMAP_PX, false);
            });

            // Legenda warna
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|leg| {
                for (lbl, col) in [
                    ("Kamu (Posisi Live)", Color::WHITE),
                    ("Papan Info Loker", C_GOLD),
                    ("Pos Parkir Simpang", C_ORANGE),
                    ("Terminal Gemah", C_BLUE),
                    ("Pasar Gemah", C_GREEN),
                    ("Klinik / RS Harapan", C_RED),
                    ("Tambang Bumi Rata", Color::srgb(0.92, 0.68, 0.14)),
                ] {
                    leg.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|item| {
                        item.spawn((
                            Node {
                                width: Val::Px(12.0),
                                height: Val::Px(12.0),
                                border_radius: BorderRadius::all(Val::Px(99.0)),
                                ..default()
                            },
                            BackgroundColor(col),
                        ));
                        item.spawn((
                            Text::new(lbl),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(C_TEXT),
                        ));
                    });
                }
                spawn_action_button(
                    leg,
                    "TUTUP PETA  [M / Esc]",
                    C_ORANGE,
                    Color::WHITE,
                    UiAction::SetPhase(GamePhase::Playing),
                );
            });
        });
    });
}

fn build_phone_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 490.0, C_GREEN, |c| {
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
                    "428 anggota  ·  Skill Jeli: {} (klik lowongan untuk melamar)",
                    session.run.skill(Skill::Jeli)
                )),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.96, 0.88)),
            ));
        });

        if session.listings.is_empty() {
            c.spawn((
                Text::new("Belum ada lowongan baru. Klik Segarkan!"),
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
                    Button,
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
                        Color::srgba(1.0, 1.0, 1.0, 0.14)
                    }),
                    observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                        q.0.push(UiAction::ApplyListing(i));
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
            spawn_action_button(
                btns,
                "Segarkan [R]",
                C_BLUE,
                Color::WHITE,
                UiAction::RefreshListings,
            );
            spawn_action_button(
                btns,
                "Pinjol +2jt [P]",
                C_RED,
                Color::WHITE,
                UiAction::TakePinjol,
            );
            spawn_action_button(btns, "Cicil [T]", C_BG_SOFT, C_TEXT, UiAction::RepayDebt);
            spawn_action_button(
                btns,
                "Tutup [Tab]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::SetPhase(GamePhase::Playing),
            );
        });
    });
}

fn build_shift_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    let Some(ref mg) = session.shift else {
        return;
    };
    spawn_card(root, 560.0, C_ORANGE, |c| {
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
            spawn_action_button(
                btns,
                "EKSEKUSI [Space]",
                C_GREEN,
                Color::WHITE,
                UiAction::ShiftPress,
            );
            spawn_action_button(
                btns,
                "Lewati Shift [L]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::ShiftAuto,
            );
            spawn_action_button(
                btns,
                "Batal [Esc]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::ShiftCancel,
            );
        });
    });
}

fn build_event_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    let Some(ref ev) = session.active_event else {
        return;
    };
    spawn_card(root, 600.0, C_ORANGE, |c| {
        c.spawn((
            Text::new("KEJADIAN DI KOTA GEMAH RIPAH"),
            TextFont {
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(C_ORANGE),
        ));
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
                Button,
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(C_BG_SOFT),
                BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.45)),
                observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                    q.0.push(UiAction::EventChoice(i));
                }),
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
        c.spawn((
            Text::new(format!(
                "BUKU NASIB  ·  {}/{} TERBUKA  ·  TOTAL RUN: {}",
                session.buku_nasib.unlocked_endings.len(),
                session.content.endings().len(),
                session.buku_nasib.total_runs
            )),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(C_BLUE),
        ));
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
                        "Ending Terkunci (???)".into()
                    }),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(if unlocked { C_TEXT } else { C_MUTED }),
                ));
            });
        }
        spawn_action_button(
            c,
            "Kembali ke Menu [Esc]",
            C_BG_SOFT,
            C_TEXT,
            UiAction::SetPhase(GamePhase::Menu),
        );
    });
}

fn build_credits_card(root: &mut ChildSpawnerCommands, session: &GameSession) {
    spawn_card(root, 620.0, C_GOLD, |c| {
        c.spawn((
            Text::new("KREDIT & LISENSI DATA"),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new(format!(
                "INFO LOKER — Vertical Slice v0.3\nEngine: Rust + Bevy 0.20.1 (Vulkan)\nPeta: {}\n\nAtribusi wajib:\n{}\nLisensi: {}\n\nSeluruh nama tempat, instansi, perusahaan, dan tokoh di dalam game 100% fiktif.",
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
        spawn_action_button(
            c,
            "Kembali ke Menu [Esc]",
            C_BG_SOFT,
            C_TEXT,
            UiAction::SetPhase(GamePhase::Menu),
        );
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
        c.spawn((
            Text::new(format!("AKHIR PERJALANAN  ·  {kat}")),
            TextFont {
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(C_GOLD),
        ));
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
            spawn_action_button(
                btns,
                "Main Lagi [Enter]",
                C_ORANGE,
                Color::WHITE,
                UiAction::SetPhase(GamePhase::Menu),
            );
            spawn_action_button(
                btns,
                "Lihat Buku Nasib [B]",
                C_BLUE,
                Color::WHITE,
                UiAction::SetPhase(GamePhase::BukuNasib),
            );
        });
    });
}
