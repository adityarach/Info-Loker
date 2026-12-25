//! UI game lengkap bergaya Indonesia modern:
//! - Font OFL nyata: Poppins (UI), Courier Prime / Cutive Mono (brosur fotokopi), Patrick Hand (catatan spidol).
//! - **Papan Info Loker (Corkboard)** realistis (`GamePhase::Board`): bingkai kayu, latar gabus hangat,
//!   4 brosur miring ber-paku payung yang melurus & membesar halus saat dipilih (`UiTransform` + `Rot2`),
//!   lengkap dengan papan klip detail lowongan & tombol `LAMAR KERJA`.
//! - **Panduan 3 Langkah (`GamePhase::Help`)** di awal permainan (dan bisa dibuka ulang lewat `[H]` / `[F1]`).
//! - **Minimap real-time** + **Peta Penuh `[M]`** (Kos Mawar, Papan Info, Tempat Kerja aktif, ring objektif).
//! - Alur harian masuk akal: tidak bisa tekan `[Space]` kerja sembarangan di jalan — harus ke lokasi kerja (`[E]`).

use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, Interact, fmt_rp};
use crate::world_view::{NearbyInteract, Player};
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use il_core::loker::LokerSource;
use il_core::{EndingCategory, Skill};
use osm_baker::model::SlotKind;

const C_BG_CARD: Color = Color::srgba(0.08, 0.10, 0.13, 0.94);
const C_BG_SOFT: Color = Color::srgba(0.14, 0.17, 0.23, 0.96);
const C_GOLD: Color = Color::srgb(0.98, 0.80, 0.22);
const C_ORANGE: Color = Color::srgb(0.94, 0.48, 0.18);
const C_GREEN: Color = Color::srgb(0.24, 0.76, 0.45);
const C_RED: Color = Color::srgb(0.92, 0.30, 0.28);
const C_BLUE: Color = Color::srgb(0.28, 0.64, 0.94);
const C_HOME: Color = Color::srgb(0.32, 0.92, 0.66);
const C_WORK: Color = Color::srgb(0.26, 0.76, 0.98);
const C_TEXT: Color = Color::srgb(0.96, 0.95, 0.90);
const C_MUTED: Color = Color::srgb(0.74, 0.77, 0.82);

const C_WOOD_DARK: Color = Color::srgb(0.28, 0.16, 0.08);
const C_WOOD_EDGE: Color = Color::srgb(0.46, 0.28, 0.14);
const C_CORK: Color = Color::srgb(0.64, 0.44, 0.25);
const C_INK: Color = Color::srgb(0.13, 0.11, 0.09);
const C_INK_RED: Color = Color::srgb(0.72, 0.12, 0.12);

const MINIMAP_PX: f32 = 160.0;
const BIGMAP_PX: f32 = 350.0;

#[derive(Resource, Clone)]
pub struct UiFonts {
    pub body: Handle<Font>,
    pub bold: Handle<Font>,
    pub typewriter: Handle<Font>,
    pub mono_old: Handle<Font>,
    pub hand: Handle<Font>,
}

fn tf(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}

#[derive(Clone, Copy, Debug)]
pub enum UiAction {
    SelectBg(usize),
    StartRun,
    ContinueSave,
    SetPhase(GamePhase),
    OpenBoard,
    SelectBoardFlyer(usize),
    ApplySelectedListing,
    ApplyListing(usize),
    RefreshListings,
    TakePinjol,
    RepayDebt,
    InteractNow,
    ShiftPress,
    ShiftAuto,
    ShiftCancel,
    EventChoice(usize),
}

#[derive(Resource, Default)]
pub struct PendingUiActions(pub Vec<UiAction>);

#[derive(Component)]
pub struct HudLayer;
#[derive(Component)]
pub struct HudJobText;
#[derive(Component)]
pub struct HudClockText;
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
pub struct MinimapHomeDot;
#[derive(Component)]
pub struct MinimapWorkDot;
#[derive(Component)]
pub struct BigMapPlayerDot;
#[derive(Component)]
pub struct ShiftCursorBar;
#[derive(Component)]
pub struct ShiftZoneBar;
#[derive(Component)]
pub struct ShiftMetaText;
#[derive(Component)]
pub struct BoardFlyerCard {
    pub idx: usize,
    pub base_deg: f32,
}
#[derive(Component)]
pub struct BoardDetailTitle;
#[derive(Component)]
pub struct BoardDetailMeta;
#[derive(Component)]
pub struct BoardDetailWarnBox;
#[derive(Component)]
pub struct BoardDetailWarnText;
#[derive(Component)]
pub struct BoardNoticeText;

#[derive(Resource, Default)]
pub struct UiCache {
    last_phase: Option<GamePhase>,
    last_revision: u64,
}

type ObjTitleFilter = (
    With<HudObjectiveTitle>,
    Without<HudJobText>,
    Without<HudClockText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveHint>,
);
type ObjHintFilter = (
    With<HudObjectiveHint>,
    Without<HudJobText>,
    Without<HudClockText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
);
type JobTextFilter = (
    With<HudJobText>,
    Without<HudClockText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type ClockTextFilter = (
    With<HudClockText>,
    Without<HudJobText>,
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
    Without<HudClockText>,
    Without<HudFpsText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type FpsTextFilter = (
    With<HudFpsText>,
    Without<HudJobText>,
    Without<HudClockText>,
    Without<HudMoneyText>,
    Without<PromptPillText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type PromptTextFilter = (
    With<PromptPillText>,
    Without<HudJobText>,
    Without<HudClockText>,
    Without<HudMoneyText>,
    Without<HudFpsText>,
    Without<ToastText>,
    Without<HudObjectiveTitle>,
    Without<HudObjectiveHint>,
);
type ToastTextFilter = (
    With<ToastText>,
    Without<HudJobText>,
    Without<HudClockText>,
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
    Without<MinimapHomeDot>,
    Without<MinimapWorkDot>,
);
type MiniTargetFilter = (
    With<MinimapTargetDot>,
    Without<StatFill>,
    Without<BigMapPlayerDot>,
    Without<MinimapPlayerDot>,
    Without<MinimapHomeDot>,
    Without<MinimapWorkDot>,
);
type MiniHomeFilter = (
    With<MinimapHomeDot>,
    Without<StatFill>,
    Without<BigMapPlayerDot>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
    Without<MinimapWorkDot>,
);
type MiniWorkFilter = (
    With<MinimapWorkDot>,
    Without<StatFill>,
    Without<BigMapPlayerDot>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
    Without<MinimapHomeDot>,
);
type BigDotFilter = (
    With<BigMapPlayerDot>,
    Without<StatFill>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
    Without<MinimapHomeDot>,
    Without<MinimapWorkDot>,
);

pub fn setup_ui(mut commands: Commands, session: Res<GameSession>, asset_server: Res<AssetServer>) {
    let fonts = UiFonts {
        body: asset_server.load("fonts/Poppins-Regular.ttf"),
        bold: asset_server.load("fonts/Poppins-Bold.ttf"),
        typewriter: asset_server.load("fonts/CourierPrime-Regular.ttf"),
        mono_old: asset_server.load("fonts/CutiveMono-Regular.ttf"),
        hand: asset_server.load("fonts/PatrickHand-Regular.ttf"),
    };
    commands.insert_resource(fonts.clone());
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
                    width: Val::Px(292.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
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
                    tf(&fonts.bold, 14.5),
                    TextColor(C_GOLD),
                    HudJobText,
                ));
                card.spawn((
                    Text::new("06:00  ·  Belum kerja"),
                    tf(&fonts.typewriter, 12.0),
                    TextColor(C_HOME),
                    HudClockText,
                ));
                card.spawn((
                    Text::new("Rp 0"),
                    tf(&fonts.body, 11.5),
                    TextColor(C_TEXT),
                    HudMoneyText,
                ));
                spawn_stat_bar(card, &fonts, "Sehat ", StatBarKind::Sehat, C_GREEN);
                spawn_stat_bar(card, &fonts, "Waras ", StatBarKind::Waras, C_BLUE);
                spawn_stat_bar(card, &fonts, "Nama  ", StatBarKind::Nama, C_GOLD);
                spawn_stat_bar(card, &fonts, "Relasi", StatBarKind::Relasi, C_ORANGE);
            });

            // Kartu Misi Sekarang
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(198.0),
                    left: Val::Px(14.0),
                    width: Val::Px(292.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.14, 0.11, 0.04, 0.92)),
                BorderColor::all(C_GOLD),
            ))
            .with_children(|obj| {
                obj.spawn((
                    Text::new("MISI HARI INI"),
                    tf(&fonts.bold, 10.0),
                    TextColor(C_ORANGE),
                ));
                obj.spawn((
                    Text::new("Baca Papan Info Loker"),
                    tf(&fonts.bold, 12.5),
                    TextColor(C_GOLD),
                    HudObjectiveTitle,
                ));
                obj.spawn((
                    Text::new("Ikuti panah emas di kota."),
                    tf(&fonts.body, 11.0),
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
                    BackgroundColor(Color::srgba(0.09, 0.13, 0.11, 0.92)),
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
                        Text::new("PETA [M]  ·  60 FPS"),
                        tf(&fonts.body, 11.0),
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
                    bottom: Val::Px(90.0),
                    left: Val::Percent(50.0),
                    margin: UiRect {
                        left: Val::Px(-185.0),
                        ..default()
                    },
                    width: Val::Px(370.0),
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
                    tf(&fonts.bold, 13.5),
                    TextColor(C_INK),
                    PromptPillText,
                )],
            ));

            // Toast + strip kontrol bawah (tanpa tombol cheat work!)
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
                        tf(&fonts.body, 12.5),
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
                    BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.80)),
                    children![(
                        Text::new("WASD Jalan · Shift Lari · Mouse Lihat · Scroll Zoom · [E] Interaksi (Papan / Kerja / Kos) · [M] Peta · [Tab] HP · [H] Panduan · [Esc] Menu"),
                        tf(&fonts.body, 11.0),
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

    // Bangunan OSM (dibatasi agar minimap ringan)
    let stride = (session.world.colliders.len() / 240).max(1);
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
            BackgroundColor(Color::srgba(0.68, 0.62, 0.52, 0.78)),
        ));
    }

    // Penanda POI
    let dot_sz = if is_mini { 6.0 } else { 9.0 };
    let slot_stride = (session.world.slots.len() / 42).max(1);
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

    // Kos Mawar (hijau tosca), Tempat Kerja aktif (biru), dan Target Misi (ring emas)
    let (hx, hy) = world_to_map(session.home_pos.x, session.home_pos.y, size_px, bounds);
    let (wp, _) = session.current_workplace();
    let (wx, wy) = world_to_map(wp.x, wp.y, size_px, bounds);
    let (ppx, ppy) = world_to_map(session.player_pos.x, session.player_pos.y, size_px, bounds);

    if is_mini {
        map.spawn((
            MinimapHomeDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hx - 4.5),
                top: Val::Px(hy - 4.5),
                width: Val::Px(9.0),
                height: Val::Px(9.0),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(C_HOME),
            BorderColor::all(Color::BLACK),
        ));
        map.spawn((
            MinimapWorkDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(wx - 4.5),
                top: Val::Px(wy - 4.5),
                width: Val::Px(9.0),
                height: Val::Px(9.0),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(C_WORK),
            BorderColor::all(Color::BLACK),
        ));
        map.spawn((
            MinimapTargetDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ppx - 8.0),
                top: Val::Px(ppy - 8.0),
                width: Val::Px(16.0),
                height: Val::Px(16.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.84, 0.12, 0.28)),
            BorderColor::all(C_GOLD),
        ));
        map.spawn((
            MinimapPlayerDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ppx - 4.5),
                top: Val::Px(ppy - 4.5),
                width: Val::Px(9.0),
                height: Val::Px(9.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::srgb(0.94, 0.25, 0.15)),
        ));
    } else {
        // Kotak Kos Mawar & Tempat Kerja besar di peta penuh
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hx - 6.0),
                top: Val::Px(hy - 6.0),
                width: Val::Px(12.0),
                height: Val::Px(12.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(C_HOME),
            BorderColor::all(Color::BLACK),
        ));
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(wx - 6.0),
                top: Val::Px(wy - 6.0),
                width: Val::Px(12.0),
                height: Val::Px(12.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(C_WORK),
            BorderColor::all(Color::BLACK),
        ));
        map.spawn((
            BigMapPlayerDot,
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
            BackgroundColor(Color::WHITE),
            BorderColor::all(Color::srgb(0.94, 0.25, 0.15)),
        ));
    }
}

fn spawn_stat_bar(
    parent: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    label: &str,
    kind: StatBarKind,
    color: Color,
) {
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
                tf(&fonts.body, 11.0),
                TextColor(C_MUTED),
                Node {
                    width: Val::Px(44.0),
                    ..default()
                },
            ));
            row.spawn((
                Node {
                    width: Val::Px(206.0),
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
    fonts: &UiFonts,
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
        children![(Text::new(label), tf(&fonts.bold, 12.0), TextColor(fg),)],
    ));
}

pub fn handle_game_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut actions: ResMut<PendingUiActions>,
    mut sfx: ResMut<SfxQueue>,
    nearby_q: Query<&NearbyInteract, With<Player>>,
) {
    let dt = time.delta_secs();
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());

    // 1. Proses klik tombol UI mouse
    for act in actions.0.drain(..) {
        apply_action(act, &nearby, &mut session, &mut sfx);
    }

    // 2. Shortcut keyboard
    match session.phase {
        GamePhase::Menu => {
            if keys.just_pressed(KeyCode::Digit1) {
                apply_action(UiAction::SelectBg(0), &nearby, &mut session, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Digit2) {
                apply_action(UiAction::SelectBg(1), &nearby, &mut session, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Digit3) {
                apply_action(UiAction::SelectBg(2), &nearby, &mut session, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                apply_action(UiAction::StartRun, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyC) && session.has_saved_run {
                apply_action(UiAction::ContinueSave, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyK) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Credits),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            }
        }
        GamePhase::Help => {
            if keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::Space)
                || keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::KeyH)
                || keys.just_pressed(KeyCode::F1)
            {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            }
        }
        GamePhase::Playing => {
            if keys.just_pressed(KeyCode::KeyE) {
                apply_action(UiAction::InteractNow, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::Tab) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Phone),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyM) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Map),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F1) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Help),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Menu),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            }
        }
        GamePhase::Board => {
            let count = session.listings.len();
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyE) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if let Some(idx) = pressed_1_to_4(&keys)
                && idx < count
            {
                apply_action(
                    UiAction::SelectBoardFlyer(idx),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if count > 0
                && (keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD))
            {
                let next = (session.board_selected + 1) % count;
                apply_action(
                    UiAction::SelectBoardFlyer(next),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if count > 0
                && (keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA))
            {
                let next = (session.board_selected + count - 1) % count;
                apply_action(
                    UiAction::SelectBoardFlyer(next),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if count > 0 && keys.just_pressed(KeyCode::Enter) {
                let idx = session.board_selected.min(count - 1);
                apply_action(UiAction::ApplyListing(idx), &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyR) {
                apply_action(UiAction::RefreshListings, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyP) {
                apply_action(UiAction::TakePinjol, &nearby, &mut session, &mut sfx);
            }
        }
        GamePhase::Phone => {
            if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyL) {
                apply_action(UiAction::OpenBoard, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyP) {
                apply_action(UiAction::TakePinjol, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyT) {
                apply_action(UiAction::RepayDebt, &nearby, &mut session, &mut sfx);
            }
        }
        GamePhase::Map => {
            if keys.just_pressed(KeyCode::KeyM)
                || keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::Enter)
            {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &nearby,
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
                session.complete_shift(mult);
                sfx.0.push(if mult >= 1.15 {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            } else if keys.just_pressed(KeyCode::KeyL) {
                apply_action(UiAction::ShiftAuto, &nearby, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::Escape) {
                apply_action(UiAction::ShiftCancel, &nearby, &mut session, &mut sfx);
            }
        }
        GamePhase::Event => {
            if let Some(idx) = pressed_1_to_4(&keys)
                && idx < 3
            {
                apply_action(UiAction::EventChoice(idx), &nearby, &mut session, &mut sfx);
            }
        }
        GamePhase::BukuNasib | GamePhase::Credits => {
            if keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::KeyB)
                || keys.just_pressed(KeyCode::KeyK)
                || keys.just_pressed(KeyCode::Enter)
            {
                apply_action(
                    UiAction::SetPhase(GamePhase::Menu),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            }
        }
        GamePhase::Ending => {
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Menu),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &nearby,
                    &mut session,
                    &mut sfx,
                );
            }
        }
    }
}

fn apply_action(
    act: UiAction,
    nearby: &Option<(Interact, String)>,
    session: &mut GameSession,
    sfx: &mut SfxQueue,
) {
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
        UiAction::OpenBoard => {
            session.open_board();
            sfx.0.push(SfxKind::Notif);
        }
        UiAction::SelectBoardFlyer(idx) => {
            if idx < session.listings.len() {
                session.board_selected = idx;
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::ApplySelectedListing => {
            if !session.listings.is_empty() {
                let idx = session.board_selected.min(session.listings.len() - 1);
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
            session.board_notice = "Brosur baru baru saja ditempel di Papan Info Loker.".into();
            session.toast = session.board_notice.clone();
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
        UiAction::InteractNow => match nearby {
            Some((Interact::Board, _)) => {
                session.open_board();
                sfx.0.push(SfxKind::Notif);
            }
            Some((Interact::Work, _)) => {
                let prev = session.phase;
                session.try_start_shift();
                if session.phase != prev {
                    sfx.0.push(SfxKind::Whistle);
                } else {
                    sfx.0.push(SfxKind::Click);
                }
            }
            Some((Interact::Home, _)) => {
                let before_day = session.run.day;
                let before_job = session.run.job_id.clone();
                session.try_sleep();
                if session.run.day > before_day {
                    sfx.0.push(if session.run.job_id != before_job {
                        SfxKind::Promo
                    } else {
                        SfxKind::Cash
                    });
                } else {
                    sfx.0.push(SfxKind::Click);
                }
            }
            None => {
                session.toast =
                    "Dekati Papan Info Loker, tempat kerjamu, atau Kos Mawar lalu tekan [E]."
                        .into();
                sfx.0.push(SfxKind::Click);
            }
        },
        UiAction::ShiftPress => {
            let mut finished_mult = None;
            if let Some(ref mut mg) = session.shift {
                finished_mult = mg.press();
                sfx.0.push(SfxKind::Click);
            }
            if let Some(mult) = finished_mult {
                session.complete_shift(mult);
                sfx.0.push(if mult >= 1.15 {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            }
        }
        UiAction::ShiftAuto => {
            session.complete_shift(1.0);
            sfx.0.push(SfxKind::Cash);
        }
        UiAction::ShiftCancel => {
            session.shift = None;
            session.phase = GamePhase::Playing;
            sfx.0.push(SfxKind::Click);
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

pub fn update_minimap_dots(
    session: Res<GameSession>,
    mut mini_dot_q: Query<&mut Node, MiniDotFilter>,
    mut mini_target_q: Query<&mut Node, MiniTargetFilter>,
    mut mini_home_q: Query<&mut Node, MiniHomeFilter>,
    mut mini_work_q: Query<&mut Node, MiniWorkFilter>,
    mut big_dot_q: Query<&mut Node, BigDotFilter>,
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
    if let Ok(mut hdot) = mini_home_q.single_mut() {
        let (hx, hy) = world_to_map(session.home_pos.x, session.home_pos.y, MINIMAP_PX, bounds);
        hdot.left = Val::Px(hx - 4.5);
        hdot.top = Val::Px(hy - 4.5);
    }
    if let Ok(mut wdot) = mini_work_q.single_mut() {
        let (wp, _) = session.current_workplace();
        let (wx, wy) = world_to_map(wp.x, wp.y, MINIMAP_PX, bounds);
        wdot.left = Val::Px(wx - 4.5);
        wdot.top = Val::Px(wy - 4.5);
    }
    if let Ok(mut tdot) = mini_target_q.single_mut()
        && let Some(tp) = session.current_objective().target_pos
    {
        let (tx, ty) = world_to_map(tp.x, tp.y, MINIMAP_PX, bounds);
        tdot.left = Val::Px(tx - 8.0);
        tdot.top = Val::Px(ty - 8.0);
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
}

#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    session: Res<GameSession>,
    diagnostics: Res<DiagnosticsStore>,
    nearby_q: Query<&NearbyInteract, With<Player>>,
    mut hud_vis_q: Query<&mut Visibility, With<HudLayer>>,
    mut job_q: Query<&mut Text, JobTextFilter>,
    mut clock_q: Query<&mut Text, ClockTextFilter>,
    mut money_q: Query<&mut Text, MoneyTextFilter>,
    mut obj_title_q: Query<&mut Text, ObjTitleFilter>,
    mut obj_hint_q: Query<&mut Text, ObjHintFilter>,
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

    let obj = session.current_objective();
    if let Ok(mut t) = obj_title_q.single_mut() {
        **t = obj.title;
    }
    if let Ok(mut t) = obj_hint_q.single_mut() {
        **t = obj.hint;
    }

    if let Ok(mut t) = job_q.single_mut() {
        **t = format!(
            "{} (T{}) · Hr {}",
            session.job_name(),
            session.job_tier(),
            session.run.day + 1
        );
    }
    if let Ok(mut t) = clock_q.single_mut() {
        let status = if session.worked_today {
            "Sudah kerja · pulang ke kos!"
        } else if session.clock_h >= crate::state::WORK_CLOSE_H {
            "Tutup · pulang & tidur"
        } else {
            "Belum kerja hari ini"
        };
        **t = format!("{}  ·  {status}", session.clock_text());
    }
    if let Ok(mut t) = money_q.single_mut() {
        **t = format!(
            "Rp {} | Utang Rp {} | Jeli {}",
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
        **t = format!("PETA [M] · {fps:.0} FPS");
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
            Some((Interact::Board, lbl)) => {
                *pvis = Visibility::Visible;
                **ptxt = format!("[E] Baca {lbl}");
            }
            Some((Interact::Work, lbl)) => {
                *pvis = Visibility::Visible;
                **ptxt = if session.worked_today {
                    format!("Sudah shift di {lbl} — pulang ke Kos Mawar")
                } else {
                    format!("[E] Mulai Shift (6 jam) di {lbl}")
                };
            }
            Some((Interact::Home, lbl)) => {
                *pvis = Visibility::Visible;
                **ptxt = if session.worked_today {
                    format!("[E] Tidur & Gajian di {lbl}")
                } else {
                    format!("[E] Istirahat di {lbl}")
                };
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

/// Animasi halus brosur di Papan Info Loker: kartu terpilih membesar & melurus dari kemiringan aslinya.
pub fn animate_board_flyers(
    time: Res<Time>,
    session: Res<GameSession>,
    mut q: Query<(&BoardFlyerCard, &mut UiTransform)>,
) {
    if session.phase != GamePhase::Board {
        return;
    }
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    for (card, mut xform) in &mut q {
        let selected = card.idx == session.board_selected;
        let target_scale = if selected {
            1.055 + (t * 3.0).sin() * 0.008
        } else {
            0.97
        };
        let target_rad = if selected {
            0.0
        } else {
            card.base_deg.to_radians()
        };
        let blend = (dt * 12.0).min(1.0);
        xform.scale = xform.scale.lerp(Vec2::splat(target_scale), blend);
        let cur_rad = xform.rotation.as_radians();
        xform.rotation = Rot2::radians(cur_rad + (target_rad - cur_rad) * blend);
    }
}

/// Perbarui sorotan brosur & detail papan klip di tempat (tanpa rebuild DOM -> bebas glitch!).
#[allow(clippy::type_complexity)]
pub fn update_board_selection_ui(
    session: Res<GameSession>,
    mut cards_q: Query<(&BoardFlyerCard, &mut BorderColor)>,
    mut title_q: Query<
        &mut Text,
        (
            With<BoardDetailTitle>,
            Without<BoardDetailMeta>,
            Without<BoardDetailWarnText>,
            Without<BoardNoticeText>,
        ),
    >,
    mut meta_q: Query<
        &mut Text,
        (
            With<BoardDetailMeta>,
            Without<BoardDetailTitle>,
            Without<BoardDetailWarnText>,
            Without<BoardNoticeText>,
        ),
    >,
    mut warn_box_q: Query<
        (&mut BackgroundColor, &mut BorderColor),
        (With<BoardDetailWarnBox>, Without<BoardFlyerCard>),
    >,
    mut warn_txt_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<BoardDetailWarnText>,
            Without<BoardDetailTitle>,
            Without<BoardDetailMeta>,
            Without<BoardNoticeText>,
        ),
    >,
    mut notice_q: Query<
        &mut Text,
        (
            With<BoardNoticeText>,
            Without<BoardDetailTitle>,
            Without<BoardDetailMeta>,
            Without<BoardDetailWarnText>,
        ),
    >,
) {
    if session.phase != GamePhase::Board {
        return;
    }
    for (card, mut border) in &mut cards_q {
        *border = if card.idx == session.board_selected {
            BorderColor::all(C_GOLD)
        } else {
            BorderColor::all(Color::srgba(0.20, 0.16, 0.12, 0.45))
        };
    }

    if let Some(l) = session.listings.get(session.board_selected) {
        let (stamp_txt, _) = source_stamp(l.source);
        if let Ok(mut t) = title_q.single_mut() {
            **t = l.title.clone();
        }
        if let Ok(mut t) = meta_q.single_mut() {
            let (chance, reqs, wp_name, dist) = session
                .listing_details(session.board_selected)
                .unwrap_or((0.5, "Standar".into(), "Kota Gemah Ripah".into(), 0.0));
            **t = format!(
                "Sumber   : {stamp_txt}\nUpah/hr  : Rp {}\nShift    : 6 jam (buka 06:00 - 19:00)\nPeluang  : {:.0}%\nSyarat   : {reqs}\nLokasi   : {wp_name} ({dist:.0} m)\nDompetmu : Rp {}  |  Utang: Rp {}",
                fmt_rp(l.advertised_wage),
                chance * 100.0,
                fmt_rp(session.run.uang),
                fmt_rp(session.run.utang)
            );
        }
        if let Some(hint) = &l.visible_hint {
            if let Ok((mut bg, mut bd)) = warn_box_q.single_mut() {
                *bg = BackgroundColor(Color::srgba(0.92, 0.24, 0.22, 0.18));
                *bd = BorderColor::all(C_RED);
            }
            if let Ok((mut t, mut col)) = warn_txt_q.single_mut() {
                **t = format!("PERINGATAN INSTING JELI:\n{hint}");
                *col = TextColor(Color::srgb(1.0, 0.68, 0.66));
            }
        } else {
            if let Ok((mut bg, mut bd)) = warn_box_q.single_mut() {
                *bg = BackgroundColor(Color::srgba(0.24, 0.76, 0.45, 0.14));
                *bd = BorderColor::all(C_GREEN);
            }
            if let Ok((mut t, mut col)) = warn_txt_q.single_mut() {
                **t = "Belum terlihat tanda penipuan. Tetap cek syarat & lokasi sebelum melamar."
                    .into();
                *col = TextColor(Color::srgb(0.80, 0.96, 0.84));
            }
        }
    }
    if let Ok(mut n) = notice_q.single_mut() {
        **n = session.board_notice.clone();
    }
}

pub fn rebuild_modal_ui(
    mut commands: Commands,
    session: Res<GameSession>,
    fonts: Res<UiFonts>,
    mut cache: ResMut<UiCache>,
    modal_q: Query<(Entity, Option<&Children>), With<ModalHost>>,
    mut bg_q: Query<&mut BackgroundColor, With<ModalHost>>,
) {
    // Jangan masukkan `board_selected` agar klik brosur tidak membangun ulang DOM (bebas glitch!).
    let rev = (session.selected_bg_idx as u64)
        ^ ((session.listings.len() as u64) << 8)
        ^ ((session.run.day as u64) << 16)
        ^ ((session.run.uang as u64).wrapping_mul(31))
        ^ ((session.run.utang as u64).wrapping_mul(17))
        ^ ((session.board_notice.len() as u64) << 24)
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
        *bg = match session.phase {
            GamePhase::Playing => BackgroundColor(Color::NONE),
            GamePhase::Board => BackgroundColor(Color::srgba(0.05, 0.03, 0.01, 0.72)),
            _ => BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.62)),
        };
    }

    commands
        .entity(host)
        .with_children(|root| match session.phase {
            GamePhase::Playing => {}
            GamePhase::Menu => build_menu_card(root, &session, &fonts),
            GamePhase::Help => build_help_card(root, &fonts),
            GamePhase::Board => build_corkboard_card(root, &session, &fonts),
            GamePhase::Phone => build_phone_card(root, &session, &fonts),
            GamePhase::Map => build_big_map_card(root, &session, &fonts),
            GamePhase::Shift => build_shift_card(root, &session, &fonts),
            GamePhase::Event => build_event_card(root, &session, &fonts),
            GamePhase::BukuNasib => build_buku_nasib_card(root, &session, &fonts),
            GamePhase::Credits => build_credits_card(root, &session, &fonts),
            GamePhase::Ending => build_ending_card(root, &session, &fonts),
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
                width: Val::Percent(92.0),
                max_width: Val::Px(width_px),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                ..default()
            },
            BackgroundColor(C_BG_CARD),
            BorderColor::all(border),
        ))
        .with_children(build);
}

fn build_menu_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    spawn_card(root, 820.0, C_GOLD, |c| {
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
                tf(&fonts.bold, 11.0),
                TextColor(C_INK),
            )],
        ));
        c.spawn((
            Text::new("INFO LOKER"),
            tf(&fonts.bold, 42.0),
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new("\"Hidup itu keras. Untung ada info loker.\""),
            tf(&fonts.hand, 19.0),
            TextColor(C_GOLD),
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
                        tf(&fonts.bold, 13.5),
                        TextColor(if selected { C_GOLD } else { C_TEXT }),
                    ));
                    card.spawn((
                        Text::new(format!(
                            "Modal: Rp {}\nUtang: Rp {}\nIjazah: {}",
                            fmt_rp(bg.uang),
                            fmt_rp(bg.utang),
                            if bg.ijazah { "Ada" } else { "Tidak" }
                        )),
                        tf(&fonts.body, 11.5),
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
                fonts,
                "MULAI RUN BARU  [Enter]",
                C_ORANGE,
                Color::WHITE,
                UiAction::StartRun,
            );
            if session.has_saved_run {
                spawn_action_button(
                    btns,
                    fonts,
                    "LANJUT SAVE  [C]",
                    C_GREEN,
                    Color::WHITE,
                    UiAction::ContinueSave,
                );
            }
            spawn_action_button(
                btns,
                fonts,
                "BUKU NASIB  [B]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::SetPhase(GamePhase::BukuNasib),
            );
            spawn_action_button(
                btns,
                fonts,
                "KREDIT & LISENSI  [K]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::SetPhase(GamePhase::Credits),
            );
        });
    });
}

fn build_help_card(root: &mut ChildSpawnerCommands, fonts: &UiFonts) {
    spawn_card(root, 720.0, C_GOLD, |c| {
        c.spawn((
            Text::new("CARA MAIN — SATU HARI DI KOTA GEMAH RIPAH"),
            tf(&fonts.bold, 20.0),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new("Alur dibuat masuk akal seperti kerja sungguhan: kamu harus berjalan ke tempatnya, tidak bisa kerja dari mana saja."),
            tf(&fonts.body, 12.5),
            TextColor(C_MUTED),
        ));

        for (num, col, title, desc) in [
            (
                "1",
                C_GOLD,
                "Pagi 06:00 — Baca Papan Info Loker [E]",
                "Dari Kos Mawar, ikuti panah emas ke papan pengumuman kayu di dekatmu. Periksa brosur fotokopi, bandingkan gaji, dan waspadai loker palsu!",
            ),
            (
                "2",
                C_WORK,
                "Jalan ke Tempat Kerja Sesuai Profesi [E]",
                "Cek titik biru di minimap / peta [M]. Tekan [E] saat tiba di pos parkir, terminal, klinik, atau kantor tambang untuk menjalankan shift 6 jam.",
            ),
            (
                "3",
                C_HOME,
                "Pulang ke Kos Mawar & Tidur [E]",
                "Upah harian baru cair saat kamu tidur di kos (titik hijau tosca). Biaya hidup dipotong, lalu kejadian kota atau promosi bisa muncul!",
            ),
        ] {
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(C_BG_SOFT),
                BorderColor::all(col),
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(34.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(col),
                    children![(Text::new(num), tf(&fonts.bold, 17.0), TextColor(C_INK))],
                ));
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    flex_shrink: 1.0,
                    ..default()
                })
                .with_children(|col_t| {
                    col_t.spawn((Text::new(title), tf(&fonts.bold, 13.5), TextColor(col)));
                    col_t.spawn((Text::new(desc), tf(&fonts.body, 11.5), TextColor(C_TEXT)));
                });
            });
        }

        c.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.06)),
            children![(
                Text::new("Kontrol:  WASD / Panah = Jalan  ·  Mouse = Putar Kamera  ·  Scroll = Zoom  ·  [E] = Interaksi  ·  [M] = Peta  ·  [Tab] = HP (Pinjol/Cicil)  ·  [H] / [F1] = Panduan"),
                tf(&fonts.typewriter, 11.0),
                TextColor(C_MUTED),
            )],
        ));

        spawn_action_button(
            c,
            fonts,
            "MENGERTI, MULAI!  [Enter]",
            C_ORANGE,
            Color::WHITE,
            UiAction::SetPhase(GamePhase::Playing),
        );
    });
}

fn source_stamp(src: LokerSource) -> (&'static str, Color) {
    match src {
        LokerSource::PapanTiang => ("TEMPELAN TIANG", Color::srgb(0.62, 0.24, 0.12)),
        LokerSource::GrupChat => ("GRUP CHAT", Color::srgb(0.08, 0.44, 0.28)),
        LokerSource::OrangDalam => ("ORANG DALAM", Color::srgb(0.18, 0.36, 0.68)),
    }
}

/// Papan Pengumuman (Corkboard) autentik dengan brosur fotokopi miring ber-paku payung + klip detail.
fn build_corkboard_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let flyer_paper = [
        Color::srgb(0.97, 0.96, 0.92), // HVS putih
        Color::srgb(0.99, 0.93, 0.68), // Fotokopi kuning pudar
        Color::srgb(0.84, 0.93, 0.97), // Brosur biru muda
        Color::srgb(0.98, 0.85, 0.81), // Brosur salmon
    ];
    let pin_colors = [
        Color::srgb(0.86, 0.18, 0.18),
        Color::srgb(0.16, 0.46, 0.84),
        Color::srgb(0.94, 0.72, 0.12),
        Color::srgb(0.18, 0.64, 0.34),
    ];
    let tilts = [-3.6_f32, 2.5, -2.0, 3.8];

    // Bingkai kayu luar (responsif agar tidak pernah terpotong pada DPI 125%-150%)
    root.spawn((
        Node {
            width: Val::Percent(95.0),
            max_width: Val::Px(1000.0),
            padding: UiRect::all(Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            border: UiRect::all(Val::Px(5.0)),
            border_radius: BorderRadius::all(Val::Px(14.0)),
            ..default()
        },
        BackgroundColor(C_WOOD_DARK),
        BorderColor::all(C_WOOD_EDGE),
    ))
    .with_children(|frame| {
        // Spanduk judul di atas papan
        frame
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.14, 0.38, 0.24)),
                BorderColor::all(C_GOLD),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Text::new("PAPAN INFO LOKER — KOTA GEMAH RIPAH"),
                    tf(&fonts.bold, 17.5),
                    TextColor(C_GOLD),
                ));
                bar.spawn((
                    Text::new(format!(
                        "Skill Jeli: {}  ·  Pilih [1-4 / Panah]  ·  Lamar [Enter]  ·  Tutup [Esc]",
                        session.run.skill(Skill::Jeli)
                    )),
                    tf(&fonts.typewriter, 11.0),
                    TextColor(Color::srgb(0.92, 0.96, 0.88)),
                ));
            });

        // Area gabus + papan klip kanan
        frame
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(14.0),
                align_items: AlignItems::Stretch,
                ..default()
            })
            .with_children(|body| {
                // Kiri: Papan gabus penuh brosur miring
                body.spawn((
                    Node {
                        flex_grow: 1.55,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(370.0),
                        padding: UiRect::all(Val::Px(16.0)),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::SpaceAround,
                        align_content: AlignContent::SpaceAround,
                        row_gap: Val::Px(16.0),
                        column_gap: Val::Px(16.0),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(C_CORK),
                    BorderColor::all(C_WOOD_EDGE),
                ))
                .with_children(|cork| {
                    if session.listings.is_empty() {
                        cork.spawn((
                            Node {
                                padding: UiRect::all(Val::Px(24.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.97, 0.95, 0.90)),
                            children![(
                                Text::new("Papan sedang kosong.\nTekan [R] atau klik Ganti Brosur!"),
                                tf(&fonts.hand, 20.0),
                                TextColor(C_INK),
                            )],
                        ));
                    } else {
                        for (i, l) in session.listings.iter().enumerate() {
                            let selected = i == session.board_selected;
                            let base_deg = tilts[i % tilts.len()];
                            let paper = flyer_paper[i % flyer_paper.len()];
                            let pin = pin_colors[i % pin_colors.len()];
                            let (stamp_txt, stamp_col) = source_stamp(l.source);
                            let flagged = l.visible_hint.is_some();
                            let title_font = if i % 2 == 0 {
                                &fonts.typewriter
                            } else {
                                &fonts.mono_old
                            };

                            cork.spawn((
                                Button,
                                BoardFlyerCard { idx: i, base_deg },
                                UiTransform {
                                    translation: Val2::ZERO,
                                    scale: Vec2::splat(if selected { 1.055 } else { 0.97 }),
                                    rotation: Rot2::degrees(if selected { 0.0 } else { base_deg }),
                                },
                                Node {
                                    width: Val::Px(224.0),
                                    min_height: Val::Px(156.0),
                                    padding: UiRect {
                                        left: Val::Px(12.0),
                                        right: Val::Px(12.0),
                                        top: Val::Px(18.0),
                                        bottom: Val::Px(10.0),
                                    },
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(5.0),
                                    border: UiRect::all(Val::Px(if selected { 3.5 } else { 1.5 })),
                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(paper),
                                BorderColor::all(if selected {
                                    C_GOLD
                                } else {
                                    Color::srgba(0.20, 0.16, 0.12, 0.45)
                                }),
                                observe(
                                    move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                        q.0.push(UiAction::SelectBoardFlyer(i));
                                    },
                                ),
                            ))
                            .with_children(|flyer| {
                                // Paku payung di atas tengah brosur
                                flyer.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        top: Val::Px(-9.0),
                                        left: Val::Percent(50.0),
                                        margin: UiRect {
                                            left: Val::Px(-9.0),
                                            ..default()
                                        },
                                        width: Val::Px(18.0),
                                        height: Val::Px(18.0),
                                        border_radius: BorderRadius::all(Val::Px(99.0)),
                                        border: UiRect::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(pin),
                                    BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.45)),
                                ));

                                // Cap sumber + nomor
                                flyer
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|hdr| {
                                        hdr.spawn((
                                            Node {
                                                padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                                ..default()
                                            },
                                            BorderColor::all(stamp_col),
                                            children![(
                                                Text::new(stamp_txt),
                                                tf(&fonts.bold, 9.0),
                                                TextColor(stamp_col),
                                            )],
                                        ));
                                        hdr.spawn((
                                            Text::new(format!("#{}", i + 1)),
                                            tf(&fonts.hand, 16.0),
                                            TextColor(C_INK),
                                        ));
                                    });

                                // Judul lowongan bergaya ketikan / fotokopi
                                flyer.spawn((
                                    Text::new(l.title.to_uppercase()),
                                    tf(title_font, 14.5),
                                    TextColor(C_INK),
                                ));

                                // Garis pemisah tinta
                                flyer.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(1.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.15, 0.12, 0.09, 0.35)),
                                ));

                                flyer.spawn((
                                    Text::new(format!("Upah: Rp {}/hari", fmt_rp(l.advertised_wage))),
                                    tf(&fonts.typewriter, 12.5),
                                    TextColor(Color::srgb(0.10, 0.42, 0.20)),
                                ));

                                // Catatan tulisan tangan spidol
                                if flagged {
                                    flyer.spawn((
                                        Text::new("! MENCURIGAKAN — cek detail"),
                                        tf(&fonts.hand, 15.0),
                                        TextColor(C_INK_RED),
                                    ));
                                } else {
                                    flyer.spawn((
                                        Text::new("Butuh cepat, langsung datang!"),
                                        tf(&fonts.hand, 14.5),
                                        TextColor(Color::srgb(0.28, 0.24, 0.20)),
                                    ));
                                }
                            });
                        }
                    }
                });

                // Kanan: Papan klip detail lowongan terpilih + tombol Lamar
                body.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        padding: UiRect::all(Val::Px(16.0)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: Val::Px(10.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(C_BG_CARD),
                    BorderColor::all(C_GOLD),
                ))
                .with_children(|side| {
                    side.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn((
                            Text::new("DETAIL BROSUR TERPILIH"),
                            tf(&fonts.bold, 11.0),
                            TextColor(C_ORANGE),
                        ));
                        if let Some(l) = session.listings.get(session.board_selected) {
                            let (stamp_txt, _) = source_stamp(l.source);
                            let (chance, reqs, wp_name, dist) = session
                                .listing_details(session.board_selected)
                                .unwrap_or((0.5, "Standar".into(), "Kota Gemah Ripah".into(), 0.0));
                            top.spawn((
                                BoardDetailTitle,
                                Text::new(l.title.clone()),
                                tf(&fonts.bold, 17.5),
                                TextColor(C_TEXT),
                            ));
                            top.spawn((
                                BoardDetailMeta,
                                Text::new(format!(
                                    "Sumber   : {stamp_txt}\nUpah/hr  : Rp {}\nShift    : 6 jam (buka 06:00 - 19:00)\nPeluang  : {:.0}%\nSyarat   : {reqs}\nLokasi   : {wp_name} ({dist:.0} m)\nDompetmu : Rp {}  |  Utang: Rp {}",
                                    fmt_rp(l.advertised_wage),
                                    chance * 100.0,
                                    fmt_rp(session.run.uang),
                                    fmt_rp(session.run.utang)
                                )),
                                tf(&fonts.typewriter, 11.2),
                                TextColor(C_MUTED),
                            ));
                            let is_warn = l.visible_hint.is_some();
                            top.spawn((
                                BoardDetailWarnBox,
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::all(Val::Px(9.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(if is_warn {
                                    Color::srgba(0.92, 0.24, 0.22, 0.18)
                                } else {
                                    Color::srgba(0.24, 0.76, 0.45, 0.14)
                                }),
                                BorderColor::all(if is_warn { C_RED } else { C_GREEN }),
                                children![(
                                    BoardDetailWarnText,
                                    Text::new(if let Some(hint) = &l.visible_hint {
                                        format!("PERINGATAN INSTING JELI:\n{hint}")
                                    } else {
                                        "Belum terlihat tanda penipuan. Tetap cek syarat & lokasi sebelum melamar.".into()
                                    }),
                                    tf(&fonts.body, 11.0),
                                    TextColor(if is_warn {
                                        Color::srgb(1.0, 0.68, 0.66)
                                    } else {
                                        Color::srgb(0.80, 0.96, 0.84)
                                    }),
                                )],
                            ));
                        } else {
                            top.spawn((
                                BoardDetailTitle,
                                Text::new("Papan kosong"),
                                tf(&fonts.bold, 16.0),
                                TextColor(C_TEXT),
                            ));
                            top.spawn((
                                BoardDetailMeta,
                                Text::new("Pilih brosur di papan gabus atau klik Ganti Brosur."),
                                tf(&fonts.body, 12.0),
                                TextColor(C_MUTED),
                            ));
                        }

                        top.spawn((
                            BoardNoticeText,
                            Text::new(session.board_notice.clone()),
                            tf(&fonts.hand, 16.0),
                            TextColor(C_GOLD),
                        ));
                    });

                    // Tombol aksi kanan bawah
                    side.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|btns| {
                        if !session.listings.is_empty() {
                            spawn_action_button(
                                btns,
                                fonts,
                                "LAMAR KERJA INI  [Enter]",
                                C_GREEN,
                                Color::WHITE,
                                UiAction::ApplySelectedListing,
                            );
                        }
                        btns.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|sub| {
                            spawn_action_button(
                                sub,
                                fonts,
                                "Ganti Brosur [R]",
                                C_BLUE,
                                Color::WHITE,
                                UiAction::RefreshListings,
                            );
                            spawn_action_button(
                                sub,
                                fonts,
                                "Tutup [Esc]",
                                C_BG_SOFT,
                                C_TEXT,
                                UiAction::SetPhase(GamePhase::Playing),
                            );
                        });
                    });
                });
            });
    });
}

fn build_big_map_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let (_, wp_label) = session.current_workplace();
    spawn_card(root, 680.0, C_GOLD, |c| {
        c.spawn((
            Text::new(format!(
                "PETA KOTA GEMAH RIPAH  ·  Posisi: ({:.0}, {:.0})",
                session.player_pos.x, session.player_pos.y
            )),
            tf(&fonts.bold, 17.0),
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
                BackgroundColor(Color::srgba(0.09, 0.13, 0.11, 0.96)),
                BorderColor::all(C_GOLD),
            ))
            .with_children(|map| {
                populate_map_canvas(map, session, BIGMAP_PX, false);
            });

            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|leg| {
                for (lbl, col) in [
                    ("Kamu (Posisi Live)", Color::WHITE),
                    ("Kos Mawar (Rumah)", C_HOME),
                    ("Tempat Kerja Aktif", C_WORK),
                    ("Papan Info Loker", C_GOLD),
                    ("Pos Parkir Simpang", C_ORANGE),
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
                        item.spawn((Text::new(lbl), tf(&fonts.body, 12.0), TextColor(C_TEXT)));
                    });
                }
                leg.spawn((
                    Text::new(format!("Kerja saat ini:\n{wp_label}")),
                    tf(&fonts.typewriter, 11.0),
                    TextColor(C_WORK),
                ));
                spawn_action_button(
                    leg,
                    fonts,
                    "TUTUP PETA  [M / Esc]",
                    C_ORANGE,
                    Color::WHITE,
                    UiAction::SetPhase(GamePhase::Playing),
                );
            });
        });
    });
}

fn build_phone_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let (_, wp_label) = session.current_workplace();
    spawn_card(root, 470.0, C_GREEN, |c| {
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
                Text::new("HP — DOMPET & PINJOL"),
                tf(&fonts.bold, 16.5),
                TextColor(Color::WHITE),
            ));
            hdr.spawn((
                Text::new(format!(
                    "Hari {} · {} · {}",
                    session.run.day + 1,
                    session.clock_text(),
                    session.job_name()
                )),
                tf(&fonts.typewriter, 11.0),
                TextColor(Color::srgb(0.84, 0.96, 0.88)),
            ));
        });

        c.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(C_BG_SOFT),
            children![
                (
                    Text::new(format!(
                        "Dompet : Rp {}\nUtang  : Rp {} (bunga 14%/bln)\nKerja  : {wp_label}",
                        fmt_rp(session.run.uang),
                        fmt_rp(session.run.utang)
                    )),
                    tf(&fonts.typewriter, 12.5),
                    TextColor(C_GOLD),
                ),
                (
                    Text::new("Ingin ganti pekerjaan? Datangi Papan Info Loker di jalan dan tekan [E] untuk melihat brosur fotokopi!"),
                    tf(&fonts.body, 11.5),
                    TextColor(C_MUTED),
                ),
            ],
        ));

        if !session.day_summary.is_empty() {
            c.spawn((
                Text::new(format!("Catatan terakhir:\n{}", session.day_summary)),
                tf(&fonts.hand, 15.5),
                TextColor(C_TEXT),
            ));
        }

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
                fonts,
                "Pinjol +2jt [P]",
                C_RED,
                Color::WHITE,
                UiAction::TakePinjol,
            );
            spawn_action_button(
                btns,
                fonts,
                "Cicil Utang [T]",
                C_GREEN,
                Color::WHITE,
                UiAction::RepayDebt,
            );
            spawn_action_button(
                btns,
                fonts,
                "Intip Papan [L]",
                C_BLUE,
                Color::WHITE,
                UiAction::OpenBoard,
            );
            spawn_action_button(
                btns,
                fonts,
                "Tutup [Tab]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::SetPhase(GamePhase::Playing),
            );
        });
    });
}

fn build_shift_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let Some(ref mg) = session.shift else {
        return;
    };
    spawn_card(root, 560.0, C_ORANGE, |c| {
        c.spawn((
            Text::new(mg.title.clone()),
            tf(&fonts.bold, 21.0),
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new(mg.prompt.clone()),
            tf(&fonts.body, 13.0),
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
            tf(&fonts.bold, 14.0),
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
                fonts,
                "EKSEKUSI [Space]",
                C_GREEN,
                Color::WHITE,
                UiAction::ShiftPress,
            );
            spawn_action_button(
                btns,
                fonts,
                "Lewati Shift [L]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::ShiftAuto,
            );
            spawn_action_button(
                btns,
                fonts,
                "Batal [Esc]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::ShiftCancel,
            );
        });
    });
}

fn build_event_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let Some(ref ev) = session.active_event else {
        return;
    };
    spawn_card(root, 620.0, C_ORANGE, |c| {
        if !session.day_summary.is_empty() {
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.24, 0.76, 0.45, 0.14)),
                children![(
                    Text::new(session.day_summary.clone()),
                    tf(&fonts.typewriter, 11.0),
                    TextColor(C_HOME),
                )],
            ));
        }
        c.spawn((
            Text::new("KEJADIAN DI KOTA GEMAH RIPAH"),
            tf(&fonts.bold, 12.0),
            TextColor(C_ORANGE),
        ));
        c.spawn((
            Text::new(ev.text.clone()),
            tf(&fonts.body, 16.0),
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
                    tf(&fonts.bold, 13.5),
                    TextColor(C_GOLD),
                )],
            ));
        }
    });
}

fn build_buku_nasib_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    spawn_card(root, 740.0, C_BLUE, |c| {
        c.spawn((
            Text::new(format!(
                "BUKU NASIB  ·  {}/{} TERBUKA  ·  TOTAL RUN: {}",
                session.buku_nasib.unlocked_endings.len(),
                session.content.endings().len(),
                session.buku_nasib.total_runs
            )),
            tf(&fonts.bold, 15.5),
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
                    tf(&fonts.bold, 10.0),
                    TextColor(cat_color),
                    Node {
                        width: Val::Px(64.0),
                        ..default()
                    },
                ));
                row.spawn((
                    Text::new(if unlocked {
                        format!("{} — {}", e.nama, e.deskripsi)
                    } else {
                        "Ending Terkunci (???)".into()
                    }),
                    tf(&fonts.body, 11.5),
                    TextColor(if unlocked { C_TEXT } else { C_MUTED }),
                ));
            });
        }
        spawn_action_button(
            c,
            fonts,
            "Kembali ke Menu [Esc]",
            C_BG_SOFT,
            C_TEXT,
            UiAction::SetPhase(GamePhase::Menu),
        );
    });
}

fn build_credits_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    spawn_card(root, 640.0, C_GOLD, |c| {
        c.spawn((
            Text::new("KREDIT & LISENSI DATA / ASET"),
            tf(&fonts.bold, 17.5),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new(format!(
                "INFO LOKER: Vertical Slice v0.6\nEngine: Rust + Bevy 0.20.1 (Vulkan)\nPeta: {}\n\nAtribusi Peta (ODbL 1.0):\n{}\nLisensi: {}\n\nModel 3D Karakter, Pohon & Properti Jalan:\nQuaternius (modular_men, modular_women, nature_pack, street_pack)\nLisensi: CC0 1.0 Universal (Public Domain)\n\nTipografi (SIL OFL 1.1):\nPoppins, Courier Prime, Cutive Mono, Patrick Hand (Google Fonts)\n\nSeluruh nama tempat, instansi, perusahaan, dan tokoh di dalam game 100% fiktif.",
                session.world.manifest.display_name,
                session.world.manifest.attribution,
                session.world.manifest.license
            )),
            tf(&fonts.body, 12.5),
            TextColor(C_TEXT),
        ));
        spawn_action_button(
            c,
            fonts,
            "Kembali ke Menu [Esc]",
            C_BG_SOFT,
            C_TEXT,
            UiAction::SetPhase(GamePhase::Menu),
        );
    });
}

fn build_ending_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let eid = session.run.ending_id.as_deref().unwrap_or("pensiun_biasa");
    let (nama, kat, desk) = match session.content.ending(eid) {
        Some(e) => (
            e.nama.as_str(),
            format!("{:?}", e.category).to_uppercase(),
            e.deskripsi.as_str(),
        ),
        None => (eid, "-".into(), "-"),
    };
    spawn_card(root, 620.0, C_GOLD, |c| {
        c.spawn((
            Text::new(format!("AKHIR PERJALANAN  ·  {kat}")),
            tf(&fonts.bold, 12.0),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new(nama.to_string()),
            tf(&fonts.bold, 29.0),
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new(format!("\"{desk}\"")),
            tf(&fonts.hand, 19.0),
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
            tf(&fonts.typewriter, 12.5),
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
                fonts,
                "Main Lagi [Enter]",
                C_ORANGE,
                Color::WHITE,
                UiAction::SetPhase(GamePhase::Menu),
            );
            spawn_action_button(
                btns,
                fonts,
                "Lihat Buku Nasib [B]",
                C_BLUE,
                Color::WHITE,
                UiAction::SetPhase(GamePhase::BukuNasib),
            );
        });
    });
}
