//! UI v0.7 INFO LOKER (ringkas, responsif DPI 125%-150%, zero-flicker corkboard, peta distrik kurasi).

use crate::anims::{AnimClip, CharAnimState};
use crate::district::{
    ANGKOT_BAY_POS, BOARD_POS, HOME_INTERACT_POS, KLINIK_POS, PARKING_DUTY_POS, PARKING_MAX,
    PARKING_MIN, ROAD_HALF_W, TAMBANG_POS, WORLD_MAX, WORLD_MIN,
};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, Interact, PhoneTab, fmt_rp};
use crate::world_view::{NearbyInteract, ParkState, ParkableMotor, Player};
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use il_core::loker::LokerSource;
use il_core::{EndingCategory, Skill};

const C_BG_CARD: Color = Color::srgba(0.08, 0.10, 0.13, 0.92);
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
const BIGMAP_PX: f32 = 340.0;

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
    RefreshListings,
    ChatRecruiter,
    CheckAddress,
    ReportListing,
    SetPhoneTab(PhoneTab),
    BuyUpgrade(usize),
    TakePinjol,
    RepayDebt,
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
pub struct ModalHost;
#[derive(Component)]
pub struct MinimapPlayerDot;
#[derive(Component)]
pub struct MinimapTargetDot;
#[derive(Component)]
pub struct BigMapPlayerDot;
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

pub fn setup_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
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
            // HUD kiri atas minimalis ala konsep "Info Loker: Tropical Job Board"
            root.spawn((Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(7.0),
                align_items: AlignItems::FlexStart,
                ..default()
            },))
                .with_children(|col| {
                    col.spawn((
                        Node {
                            min_width: Val::Px(218.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            border: UiRect::all(Val::Px(1.8)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.11, 0.25, 0.20, 0.94)),
                        BorderColor::all(Color::srgba(0.96, 0.79, 0.27, 0.85)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new("Hari 1 · 07.00"),
                            tf(&fonts.bold, 13.0),
                            TextColor(Color::srgb(1.0, 0.95, 0.82)),
                            HudClockText,
                        ));
                        card.spawn((
                            Text::new("Rp450.000"),
                            tf(&fonts.bold, 17.5),
                            TextColor(Color::srgb(0.96, 0.79, 0.27)),
                            HudMoneyText,
                        ));
                        card.spawn((
                            Text::new("Tukang Parkir"),
                            tf(&fonts.body, 10.5),
                            TextColor(Color::srgba(0.86, 0.94, 0.88, 0.85)),
                            HudJobText,
                        ));
                    });

                    // Pill tujuan aktif 1 baris (kertas krem hangat)
                    col.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(13.0), Val::Px(6.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1.0, 0.95, 0.82)),
                        BorderColor::all(Color::srgb(0.14, 0.33, 0.26)),
                    ))
                    .with_children(|obj| {
                        obj.spawn((
                            Text::new("Cari kerja di papan loker"),
                            tf(&fonts.bold, 12.0),
                            TextColor(Color::srgb(0.12, 0.18, 0.16)),
                            HudObjectiveTitle,
                        ));
                        obj.spawn((
                            Text::new(""),
                            tf(&fonts.body, 10.5),
                            TextColor(Color::srgb(0.28, 0.36, 0.32)),
                            HudObjectiveHint,
                            Node {
                                display: Display::None,
                                ..default()
                            },
                        ));
                    });
                });

            // Minimap BULAT kanan atas (sesuai target konsep!)
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                right: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    Node {
                        width: Val::Px(MINIMAP_PX),
                        height: Val::Px(MINIMAP_PX),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Percent(50.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.16, 0.28, 0.20)),
                    BorderColor::all(Color::srgb(1.0, 0.95, 0.82)),
                ))
                .with_children(|map| populate_map_canvas(map, MINIMAP_PX, true));

                col.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                        border: UiRect::all(Val::Px(1.2)),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.11, 0.25, 0.20, 0.90)),
                    BorderColor::all(Color::srgba(1.0, 0.95, 0.82, 0.45)),
                    children![(
                        Text::new("[M] Peta · [Tab] HP"),
                        tf(&fonts.body, 10.5),
                        TextColor(Color::srgb(1.0, 0.95, 0.82)),
                        HudFpsText
                    )],
                ));
            });

            // Prompt interaksi kontekstual (terpusat otomatis di atas toast, satu baris rapi)
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(56.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|wrap| {
                wrap.spawn((
                    PromptPill,
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.33, 0.26, 0.95)),
                    BorderColor::all(Color::srgb(0.96, 0.79, 0.27)),
                    Visibility::Hidden,
                    children![(
                        Text::new("[E] Baca lowongan"),
                        tf(&fonts.bold, 12.5),
                        TextColor(Color::srgb(1.0, 0.95, 0.82)),
                        PromptPillText
                    )],
                ));
            });

            // Notifikasi sementara ramping di bawah (tanpa bar tombol panjang yang menutupi dunia 3D)
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(14.0),
                left: Val::Px(16.0),
                right: Val::Px(16.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|bot| {
                bot.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.10, 0.16, 0.14, 0.78)),
                    children![(
                        Text::new(""),
                        tf(&fonts.body, 11.5),
                        TextColor(Color::srgb(1.0, 0.95, 0.82)),
                        ToastText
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
        BackgroundColor(Color::srgba(0.04, 0.05, 0.07, 0.40)),
    ));
}

fn world_to_map(x: f32, z: f32, size_px: f32) -> (f32, f32) {
    let span = WORLD_MAX - WORLD_MIN;
    let px = ((x - WORLD_MIN) / span).clamp(0.03, 0.97) * size_px;
    let py = ((z - WORLD_MIN) / span).clamp(0.03, 0.97) * size_px;
    (px, py)
}

fn populate_map_canvas(map: &mut ChildSpawnerCommands, size_px: f32, is_mini: bool) {
    let scale = size_px / (WORLD_MAX - WORLD_MIN);
    let (_, ry) = world_to_map(0.0, 0.0, size_px);
    let (rx, _) = world_to_map(0.0, 0.0, size_px);
    let rw = (ROAD_HALF_W * 2.0 * scale).max(6.0);

    // Jalan Utama & Jalan Pasar
    map.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(ry - rw * 0.5),
            width: Val::Px(size_px),
            height: Val::Px(rw),
            ..default()
        },
        BackgroundColor(Color::srgb(0.24, 0.26, 0.29)),
    ));
    map.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(rx - rw * 0.5),
            top: Val::Px(0.0),
            width: Val::Px(rw),
            height: Val::Px(size_px),
            ..default()
        },
        BackgroundColor(Color::srgb(0.24, 0.26, 0.29)),
    ));

    // Area Lahan Parkir Pasar
    let (px0, py0) = world_to_map(PARKING_MIN.x, PARKING_MIN.y, size_px);
    let (px1, py1) = world_to_map(PARKING_MAX.x, PARKING_MAX.y, size_px);
    map.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(px0),
            top: Val::Px(py0),
            width: Val::Px(px1 - px0),
            height: Val::Px(py1 - py0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.66, 0.62, 0.54, 0.90)),
    ));

    // Landmark titik berwarna
    let ds = if is_mini { 8.0 } else { 12.0 };
    for &(pos, col) in &[
        (HOME_INTERACT_POS, C_HOME),
        (BOARD_POS, C_GOLD),
        (PARKING_DUTY_POS, C_ORANGE),
        (ANGKOT_BAY_POS, C_WORK),
        (KLINIK_POS, C_RED),
        (TAMBANG_POS, Color::srgb(0.86, 0.64, 0.14)),
    ] {
        let (x, y) = world_to_map(pos.x, pos.y, size_px);
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(x - ds * 0.5),
                top: Val::Px(y - ds * 0.5),
                width: Val::Px(ds),
                height: Val::Px(ds),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(1.2)),
                ..default()
            },
            BackgroundColor(col),
            BorderColor::all(Color::BLACK),
        ));
    }

    let (mx, my) = world_to_map(0.0, 0.0, size_px);
    if is_mini {
        map.spawn((
            MinimapTargetDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(mx - 8.0),
                top: Val::Px(my - 8.0),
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
                left: Val::Px(mx - 4.5),
                top: Val::Px(my - 4.5),
                width: Val::Px(9.0),
                height: Val::Px(9.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(C_RED),
        ));
    } else {
        map.spawn((
            BigMapPlayerDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(mx - 7.0),
                top: Val::Px(my - 7.0),
                width: Val::Px(14.0),
                height: Val::Px(14.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(C_RED),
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
                    width: Val::Px(200.0),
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
                    StatFill(kind)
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
        observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| q.0.push(action)),
        children![(Text::new(label), tf(&fonts.bold, 12.0), TextColor(fg))],
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn handle_game_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut actions: ResMut<PendingUiActions>,
    mut sfx: ResMut<SfxQueue>,
    mut player_q: Query<(&NearbyInteract, &mut CharAnimState), With<Player>>,
    mut motors_q: Query<&mut ParkableMotor>,
) {
    for act in actions.0.drain(..) {
        apply_action(act, &mut session, &mut sfx);
    }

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
        GamePhase::Help => {
            if keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::Space)
                || keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::KeyH)
                || keys.just_pressed(KeyCode::F1)
            {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut sfx,
                );
            }
        }
        GamePhase::Playing => {
            if keys.just_pressed(KeyCode::KeyE) {
                if let Ok((nearby, mut anim)) = player_q.single_mut() {
                    match nearby.0.clone() {
                        Some((Interact::Board, _, _)) => {
                            anim.play_one_shot(AnimClip::Interact, 1.1);
                            session.open_board();
                            sfx.0.push(SfxKind::Notif);
                        }
                        Some((Interact::ParkVehicle, _, Some(ent))) => {
                            if let Ok(mut m) = motors_q.get_mut(ent)
                                && m.state == ParkState::WaitingToPark
                            {
                                m.state = ParkState::MovingIn;
                                anim.play_one_shot(AnimClip::Wave, 1.4);
                                sfx.0.push(SfxKind::Whistle);
                                session.record_parking_cash(
                                    2_000,
                                    "Priiit! Motor diarahkan masuk slot parkir: +Rp 2.000!".into(),
                                );
                            }
                        }
                        Some((Interact::HelpExitVehicle, _, Some(ent))) => {
                            if let Ok(mut m) = motors_q.get_mut(ent)
                                && m.state == ParkState::WaitingToExit
                            {
                                m.state = ParkState::Leaving;
                                anim.play_one_shot(AnimClip::Wave, 1.3);
                                sfx.0.push(SfxKind::Whistle);
                                session.record_parking_cash(
                                    1_000,
                                    "Priiit! Bantu mundur ke jalan raya: tip +Rp 1.000!".into(),
                                );
                            }
                        }
                        Some((Interact::Home, _, _)) => {
                            let before = session.run.day;
                            session.try_sleep();
                            sfx.0.push(if session.run.day > before {
                                SfxKind::Cash
                            } else {
                                SfxKind::Click
                            });
                        }
                        Some((Interact::WarungMeal, _, _)) => {
                            anim.play_one_shot(AnimClip::Interact, 1.0);
                            if session.buy_warung_meal(false) {
                                sfx.0.push(SfxKind::Cash);
                            } else {
                                sfx.0.push(SfxKind::Click);
                            }
                        }
                        Some((Interact::RefuelStation, _, _)) => {
                            if session.refuel_angkot() {
                                sfx.0.push(SfxKind::Cash);
                            } else {
                                sfx.0.push(SfxKind::Click);
                            }
                        }
                        Some((Interact::KlinikCheckIn, _, _)) => {
                            session.worked_today = true;
                            session.toast =
                                "Absen Klinik Harapan tercatat! Naik Ambulans [F] untuk panggilan darurat."
                                    .into();
                            sfx.0.push(SfxKind::Notif);
                        }
                        Some((Interact::TambangShift, _, _)) => {
                            anim.play_one_shot(AnimClip::Interact, 1.2);
                            session.do_tambang_shift();
                            sfx.0.push(SfxKind::Cash);
                        }
                        Some((Interact::EnterAmbulans, _, _)) => {
                            session.toast =
                                "Tekan [F] untuk masuk Ambulans & [G] menyalakan sirene.".into();
                            sfx.0.push(SfxKind::Click);
                        }
                        Some((Interact::EnterAngkot, _, _)) => {
                            session.toast =
                                "Tekan [F] untuk masuk dan menyetir angkot biru.".into();
                            sfx.0.push(SfxKind::Click);
                        }
                        _ => {
                            session.toast = "Dekati motor parkir, Papan Info Loker, Warung, Angkot [F], atau Kos Putra.".into();
                            sfx.0.push(SfxKind::Click);
                        }
                    }
                }
            } else if keys.just_pressed(KeyCode::Tab) {
                apply_action(UiAction::SetPhase(GamePhase::Phone), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyM) {
                apply_action(UiAction::SetPhase(GamePhase::Map), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F1) {
                apply_action(UiAction::SetPhase(GamePhase::Help), &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Escape) {
                apply_action(UiAction::SetPhase(GamePhase::Menu), &mut session, &mut sfx);
            }
        }
        GamePhase::Board => {
            let count = session.listings.len();
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyE) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut sfx,
                );
            } else if let Some(idx) = pressed_1_to_4(&keys)
                && idx < count
            {
                apply_action(UiAction::SelectBoardFlyer(idx), &mut session, &mut sfx);
            } else if count > 0
                && (keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD))
            {
                let next = (session.board_selected + 1) % count;
                apply_action(UiAction::SelectBoardFlyer(next), &mut session, &mut sfx);
            } else if count > 0
                && (keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA))
            {
                let next = (session.board_selected + count - 1) % count;
                apply_action(UiAction::SelectBoardFlyer(next), &mut session, &mut sfx);
            } else if count > 0 && keys.just_pressed(KeyCode::Enter) {
                apply_action(UiAction::ApplySelectedListing, &mut session, &mut sfx);
            } else if count > 0 && keys.just_pressed(KeyCode::KeyC) {
                apply_action(UiAction::ChatRecruiter, &mut session, &mut sfx);
            } else if count > 0 && keys.just_pressed(KeyCode::KeyI) {
                apply_action(UiAction::CheckAddress, &mut session, &mut sfx);
            } else if count > 0 && keys.just_pressed(KeyCode::KeyQ) {
                apply_action(UiAction::ReportListing, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyR) {
                apply_action(UiAction::RefreshListings, &mut session, &mut sfx);
            }
        }
        GamePhase::Phone => {
            if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit1) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Status),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit2) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Inbox),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit3) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Pinjol),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit4) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Toko),
                    &mut session,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyP) {
                apply_action(UiAction::TakePinjol, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyT) {
                apply_action(UiAction::RepayDebt, &mut session, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyL) {
                apply_action(UiAction::OpenBoard, &mut session, &mut sfx);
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
        UiAction::RefreshListings => {
            if session.try_refresh_listings() {
                sfx.0.push(SfxKind::Notif);
            } else {
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::ChatRecruiter => {
            session.chat_selected_listing();
            sfx.0.push(SfxKind::Notif);
        }
        UiAction::CheckAddress => {
            session.check_address_selected_listing();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::ReportListing => {
            if session.report_selected_listing() {
                sfx.0.push(SfxKind::Cash);
            } else {
                sfx.0.push(SfxKind::Scam);
            }
        }
        UiAction::SetPhoneTab(tab) => {
            session.phone_tab = tab;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::BuyUpgrade(idx) => {
            if session.buy_upgrade(idx) {
                sfx.0.push(SfxKind::Cash);
            } else {
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::TakePinjol => {
            session.take_pinjol();
            sfx.0.push(SfxKind::Scam);
        }
        UiAction::RepayDebt => {
            session.repay_debt();
            sfx.0.push(SfxKind::Cash);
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

type MiniDotFilter = (
    With<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
    Without<BigMapPlayerDot>,
);
type MiniTargetFilter = (
    With<MinimapTargetDot>,
    Without<MinimapPlayerDot>,
    Without<BigMapPlayerDot>,
);
type BigDotFilter = (
    With<BigMapPlayerDot>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
);

pub fn update_minimap_dots(
    session: Res<GameSession>,
    mut mini_dot_q: Query<&mut Node, MiniDotFilter>,
    mut mini_target_q: Query<&mut Node, MiniTargetFilter>,
    mut big_dot_q: Query<&mut Node, BigDotFilter>,
) {
    if let Ok(mut dot) = mini_dot_q.single_mut() {
        let (px, py) = world_to_map(session.player_pos.x, session.player_pos.y, MINIMAP_PX);
        dot.left = Val::Px(px - 4.5);
        dot.top = Val::Px(py - 4.5);
    }
    if let Ok(mut tdot) = mini_target_q.single_mut()
        && let Some(tp) = session.current_objective().target_pos
    {
        let (tx, ty) = world_to_map(tp.x, tp.y, MINIMAP_PX);
        tdot.left = Val::Px(tx - 8.0);
        tdot.top = Val::Px(ty - 8.0);
    }
    if let Ok(mut dot) = big_dot_q.single_mut() {
        let (px, py) = world_to_map(session.player_pos.x, session.player_pos.y, BIGMAP_PX);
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
    let playing = session.phase == GamePhase::Playing;
    if let Ok(mut vis) = hud_vis_q.single_mut() {
        *vis = if playing {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !playing {
        if let Ok(mut pvis) = prompt_vis_q.single_mut() {
            *pvis = Visibility::Hidden;
        }
        return;
    }

    let obj = session.current_objective();
    if let Ok(mut t) = obj_title_q.single_mut() {
        **t = obj.title;
    }
    if let Ok(mut t) = obj_hint_q.single_mut() {
        **t = obj.hint;
    }
    if let Ok(mut t) = clock_q.single_mut() {
        **t = format!(
            "Hari {}   {}",
            session.run.day + 1,
            session.clock_text().replace(':', ".")
        );
    }
    if let Ok(mut t) = money_q.single_mut() {
        **t = format!("Rp{}", fmt_rp(session.run.uang));
    }
    if let Ok(mut t) = job_q.single_mut() {
        **t = if session.driving_ambulans {
            format!(
                "Ambulans · Sirene {}",
                if session.amb_siren { "ON" } else { "OFF" }
            )
        } else if session.driving_angkot {
            format!(
                "Angkot · BBM {:.0}% · {} pnp",
                session.angkot_fuel, session.angkot_passengers
            )
        } else {
            format!("{} (T{})", session.job_name(), session.job_tier())
        };
    }
    if let Ok(mut t) = fps_q.single_mut() {
        if session.debug_mode {
            let fps = diagnostics
                .get(&FrameTimeDiagnosticsPlugin::FPS)
                .and_then(|d| d.smoothed())
                .unwrap_or(0.0);
            **t = format!("[M] Peta · {fps:.0} FPS");
        } else {
            **t = "[M] Peta · [Tab] HP".into();
        }
    }
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());
    if let (Ok(mut pvis), Ok(mut ptxt)) = (prompt_vis_q.single_mut(), prompt_text_q.single_mut()) {
        if let Some((kind, lbl, _)) = nearby {
            *pvis = Visibility::Visible;
            **ptxt = match kind {
                Interact::Board => "[E] Baca lowongan".into(),
                Interact::Home => "[E] Masuk Kos Putra".into(),
                Interact::EnterAngkot => "[F] Naik angkot".into(),
                Interact::EnterAmbulans => "[F] Naik ambulans".into(),
                _ => format!("[E] {lbl}"),
            };
        } else {
            *pvis = Visibility::Hidden;
        }
    }
    if let Ok(mut t) = toast_q.single_mut() {
        **t = session.toast.clone();
    }
}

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
            1.05 + (t * 3.0).sin() * 0.008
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
        let cur = xform.rotation.as_radians();
        xform.rotation = Rot2::radians(cur + (target_rad - cur) * blend);
    }
}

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
        let (stamp, _) = source_stamp(l.source);
        if let Ok(mut t) = title_q.single_mut() {
            **t = l.title.clone();
        }
        if let Ok(mut t) = meta_q.single_mut() {
            let (chance, reqs, wp, dist) = session
                .listing_details(session.board_selected)
                .unwrap_or((0.5, "Standar".into(), "Kota".into(), 0.0));
            let (comp, rec) = session.listing_recruiter(l);
            **t = format!(
                "Perush   : {comp} ({rec})\nSumber   : {stamp}\nUpah/hr  : Rp {}\nShift    : 07:00 - 20:00\nPeluang  : {:.0}%\nSyarat   : {reqs}\nLokasi   : {wp} ({dist:.0} m)\nDompetmu : Rp {} | Utang: Rp {}",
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
            if let Ok((mut t, mut c)) = warn_txt_q.single_mut() {
                **t = format!("PERINGATAN INSTING JELI:\n{hint}");
                *c = TextColor(Color::srgb(1.0, 0.68, 0.66));
            }
        } else {
            if let Ok((mut bg, mut bd)) = warn_box_q.single_mut() {
                *bg = BackgroundColor(Color::srgba(0.24, 0.76, 0.45, 0.14));
                *bd = BorderColor::all(C_GREEN);
            }
            if let Ok((mut t, mut c)) = warn_txt_q.single_mut() {
                **t = "Belum terlihat tanda penipuan. Tetap cek syarat & lokasi.".into();
                *c = TextColor(Color::srgb(0.80, 0.96, 0.84));
            }
        }
    }
    if let Ok(mut n) = notice_q.single_mut() {
        **n = if !session.board_chat_reply.is_empty() {
            session.board_chat_reply.clone()
        } else {
            session.board_notice.clone()
        };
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
    let rev = (session.selected_bg_idx as u64)
        ^ ((session.listings.len() as u64) << 8)
        ^ ((session.run.day as u64) << 16)
        ^ ((session.run.uang as u64).wrapping_mul(31))
        ^ ((session.run.utang as u64).wrapping_mul(17))
        ^ ((session.board_notice.len() as u64) << 24)
        ^ ((session.board_chat_reply.len() as u64) << 30)
        ^ ((session.phone_tab as u64) << 36)
        ^ ((session.inbox.len() as u64) << 44)
        ^ (if session.has_shoes { 1 << 50 } else { 0 })
        ^ (if session.has_fan { 1 << 51 } else { 0 })
        ^ (if session.has_vest { 1 << 52 } else { 0 })
        ^ (if session.has_laptop { 1 << 53 } else { 0 })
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
            GamePhase::Board => BackgroundColor(Color::srgba(0.05, 0.03, 0.01, 0.56)),
            _ => BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.58)),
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
            GamePhase::Event => build_event_card(root, &session, &fonts),
            GamePhase::BukuNasib => build_buku_nasib_card(root, &session, &fonts),
            GamePhase::Credits => build_credits_card(root, &fonts),
            GamePhase::Ending => build_ending_card(root, &session, &fonts),
        });
}

fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    max_w: f32,
    border: Color,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(92.0),
                max_width: Val::Px(max_w),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(C_BG_CARD),
            BorderColor::all(border),
        ))
        .with_children(build);
}

fn build_menu_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    spawn_card(root, 800.0, C_GOLD, |c| {
        c.spawn((
            Text::new("KOTA GEMAH RIPAH"),
            tf(&fonts.bold, 11.5),
            TextColor(C_GOLD),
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
                let sel = i == session.selected_bg_idx;
                row.spawn((
                    Button,
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(if sel { 2.5 } else { 1.0 })),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(if sel {
                        Color::srgba(0.98, 0.80, 0.22, 0.16)
                    } else {
                        C_BG_SOFT
                    }),
                    BorderColor::all(if sel {
                        C_GOLD
                    } else {
                        Color::srgba(1.0, 1.0, 1.0, 0.15)
                    }),
                    observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                        q.0.push(UiAction::SelectBg(i))
                    }),
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new(format!("[{}] {}", i + 1, bg.nama)),
                        tf(&fonts.bold, 13.5),
                        TextColor(if sel { C_GOLD } else { C_TEXT }),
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
            ..default()
        })
        .with_children(|btns| {
            spawn_action_button(
                btns,
                fonts,
                "MULAI RUN BARU [Enter]",
                C_ORANGE,
                Color::WHITE,
                UiAction::StartRun,
            );
            if session.has_saved_run {
                spawn_action_button(
                    btns,
                    fonts,
                    "LANJUT SAVE [C]",
                    C_GREEN,
                    Color::WHITE,
                    UiAction::ContinueSave,
                );
            }
            spawn_action_button(
                btns,
                fonts,
                "BUKU NASIB [B]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::SetPhase(GamePhase::BukuNasib),
            );
            spawn_action_button(
                btns,
                fonts,
                "KREDIT [K]",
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
            Text::new("PANDUAN BERMAIN: KOTA GEMAH RIPAH"),
            tf(&fonts.bold, 19.0),
            TextColor(C_GOLD),
        ));
        for (col, title, desc) in [
            (
                C_GOLD,
                "1. Baca Papan Info Loker [E]",
                "Jalan di trotoar dari Kos Putra ke papan kayu hijau. Kamera akan mendekat untuk memeriksa brosur, chat perekrut [C], cek lokasi [I], dan lapor loker palsu [Q].",
            ),
            (
                C_ORANGE,
                "2. Kerja Nyata: Tukang Parkir [E]",
                "Ke Lahan Parkir Pasar (seberang tenggara). Hampiri motor yang datang, tekan [E] untuk aba-aba peluit & terima Rp 2.000, lalu bantu mundur keluar untuk tip Rp 1.000.",
            ),
            (
                C_WORK,
                "3. Kerja Nyata: Supir Angkot [F]",
                "Hampiri angkot biru di Pangkalan Angkot Timur, tekan [F] untuk masuk & menyetir langsung dengan WASD. Berhenti di halte hijau untuk mengangkut penumpang (+Rp 5.000).",
            ),
            (
                C_HOME,
                "4. Pulang ke Kos Putra [E]",
                "Tidur di gerbang Kos Putra untuk mencairkan upah shift (proporsional kerja), membayar setoran/hidup, dan memicu kejadian kota.",
            ),
        ] {
            c.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(C_BG_SOFT),
                BorderColor::all(col),
                children![
                    (Text::new(title), tf(&fonts.bold, 13.0), TextColor(col)),
                    (Text::new(desc), tf(&fonts.body, 11.5), TextColor(C_TEXT)),
                ],
            ));
        }
        spawn_action_button(
            c,
            fonts,
            "MENGERTI, MULAI! [Enter]",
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

fn build_corkboard_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let papers = [
        Color::srgb(0.97, 0.96, 0.92),
        Color::srgb(0.99, 0.93, 0.68),
        Color::srgb(0.84, 0.93, 0.97),
        Color::srgb(0.98, 0.85, 0.81),
    ];
    let pins = [
        Color::srgb(0.86, 0.18, 0.18),
        Color::srgb(0.16, 0.46, 0.84),
        Color::srgb(0.94, 0.72, 0.12),
        Color::srgb(0.18, 0.64, 0.34),
    ];
    let tilts = [-3.4_f32, 2.5, -2.0, 3.6];

    root.spawn((
        Node {
            width: Val::Percent(94.0),
            max_width: Val::Px(980.0),
            padding: UiRect::all(Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            border: UiRect::all(Val::Px(5.0)),
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        BackgroundColor(C_WOOD_DARK),
        BorderColor::all(C_WOOD_EDGE),
    ))
    .with_children(|frame| {
        frame.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.36, 0.22)),
            BorderColor::all(C_GOLD),
            children![
                (
                    Text::new("PAPAN INFO LOKER: KOTA GEMAH RIPAH"),
                    tf(&fonts.bold, 16.5),
                    TextColor(C_GOLD)
                ),
                (
                    Text::new(format!(
                        "Jeli: {} · Pilih [1-4/Panah] · Lamar [Enter] · Tutup [Esc]",
                        session.run.skill(Skill::Jeli)
                    )),
                    tf(&fonts.typewriter, 11.0),
                    TextColor(Color::srgb(0.92, 0.96, 0.88))
                ),
            ],
        ));

        frame
            .spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(12.0),
                align_items: AlignItems::Stretch,
                ..default()
            })
            .with_children(|body| {
                body.spawn((
                    Node {
                        flex_grow: 1.55,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(360.0),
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
                    for (i, l) in session.listings.iter().enumerate() {
                        let sel = i == session.board_selected;
                        let deg = tilts[i % tilts.len()];
                        let (stamp_txt, stamp_col) = source_stamp(l.source);
                        let tfont = if i % 2 == 0 {
                            &fonts.typewriter
                        } else {
                            &fonts.mono_old
                        };

                        cork.spawn((
                            Button,
                            BoardFlyerCard {
                                idx: i,
                                base_deg: deg,
                            },
                            UiTransform {
                                translation: Val2::ZERO,
                                scale: Vec2::splat(if sel { 1.05 } else { 0.97 }),
                                rotation: Rot2::degrees(if sel { 0.0 } else { deg }),
                            },
                            Node {
                                width: Val::Px(220.0),
                                min_height: Val::Px(152.0),
                                padding: UiRect {
                                    left: Val::Px(12.0),
                                    right: Val::Px(12.0),
                                    top: Val::Px(18.0),
                                    bottom: Val::Px(10.0),
                                },
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(papers[i % papers.len()]),
                            BorderColor::all(if sel {
                                C_GOLD
                            } else {
                                Color::srgba(0.20, 0.16, 0.12, 0.45)
                            }),
                            observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                q.0.push(UiAction::SelectBoardFlyer(i))
                            }),
                        ))
                        .with_children(|flyer| {
                            flyer.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    top: Val::Px(-8.0),
                                    left: Val::Percent(50.0),
                                    margin: UiRect {
                                        left: Val::Px(-8.0),
                                        ..default()
                                    },
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    border_radius: BorderRadius::all(Val::Px(99.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(pins[i % pins.len()]),
                                BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.45)),
                            ));
                            flyer
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|h| {
                                    h.spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(1.5)),
                                            border: UiRect::all(Val::Px(1.5)),
                                            ..default()
                                        },
                                        BorderColor::all(stamp_col),
                                        children![(
                                            Text::new(stamp_txt),
                                            tf(&fonts.bold, 9.0),
                                            TextColor(stamp_col)
                                        )],
                                    ));
                                    h.spawn((
                                        Text::new(format!("#{}", i + 1)),
                                        tf(&fonts.hand, 15.0),
                                        TextColor(C_INK),
                                    ));
                                });
                            flyer.spawn((
                                Text::new(l.title.to_uppercase()),
                                tf(tfont, 14.0),
                                TextColor(C_INK),
                            ));
                            flyer.spawn((
                                Text::new(format!("Upah: Rp {}/hr", fmt_rp(l.advertised_wage))),
                                tf(&fonts.typewriter, 12.0),
                                TextColor(Color::srgb(0.10, 0.42, 0.20)),
                            ));
                            flyer.spawn((
                                Text::new(if l.visible_hint.is_some() {
                                    "! MENCURIGAKAN"
                                } else {
                                    "Butuh cepat, datang langsung"
                                }),
                                tf(&fonts.hand, 14.5),
                                TextColor(if l.visible_hint.is_some() {
                                    C_INK_RED
                                } else {
                                    Color::srgb(0.28, 0.24, 0.20)
                                }),
                            ));
                        });
                    }
                });

                body.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        padding: UiRect::all(Val::Px(14.0)),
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
                        top.spawn((
                            BoardDetailTitle,
                            Text::new("-"),
                            tf(&fonts.bold, 17.5),
                            TextColor(C_TEXT),
                        ));
                        top.spawn((
                            BoardDetailMeta,
                            Text::new(""),
                            tf(&fonts.typewriter, 11.2),
                            TextColor(C_MUTED),
                        ));
                        top.spawn((
                            BoardDetailWarnBox,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(9.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.24, 0.76, 0.45, 0.14)),
                            BorderColor::all(C_GREEN),
                            children![(
                                BoardDetailWarnText,
                                Text::new(""),
                                tf(&fonts.body, 11.0),
                                TextColor(Color::srgb(0.80, 0.96, 0.84))
                            )],
                        ));
                        top.spawn((
                            BoardNoticeText,
                            Text::new(session.board_notice.clone()),
                            tf(&fonts.hand, 16.0),
                            TextColor(C_GOLD),
                        ));
                    });
                    side.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|btns| {
                        if !session.listings.is_empty() {
                            btns.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(6.0),
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|inv| {
                                spawn_action_button(
                                    inv,
                                    fonts,
                                    "Chat [C]",
                                    C_BLUE,
                                    Color::WHITE,
                                    UiAction::ChatRecruiter,
                                );
                                spawn_action_button(
                                    inv,
                                    fonts,
                                    "Cek Lokasi [I]",
                                    C_ORANGE,
                                    Color::WHITE,
                                    UiAction::CheckAddress,
                                );
                                spawn_action_button(
                                    inv,
                                    fonts,
                                    "Lapor [Q]",
                                    C_RED,
                                    Color::WHITE,
                                    UiAction::ReportListing,
                                );
                            });
                            spawn_action_button(
                                btns,
                                fonts,
                                "LAMAR KERJA INI [Enter]",
                                C_GREEN,
                                Color::WHITE,
                                UiAction::ApplySelectedListing,
                            );
                        }
                        btns.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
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
    spawn_card(root, 680.0, C_GOLD, |c| {
        c.spawn((
            Text::new(format!(
                "PETA KOTA GEMAH RIPAH · ({:.0}, {:.0})",
                session.player_pos.x, session.player_pos.y
            )),
            tf(&fonts.bold, 16.5),
            TextColor(C_GOLD),
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(16.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: Val::Px(BIGMAP_PX),
                    height: Val::Px(BIGMAP_PX),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.22, 0.16)),
                BorderColor::all(C_GOLD),
            ))
            .with_children(|map| populate_map_canvas(map, BIGMAP_PX, false));

            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|leg| {
                for (lbl, col) in [
                    ("Kamu (Live)", Color::WHITE),
                    ("Kos Putra (Tidur & Gajian)", C_HOME),
                    ("Papan Info Loker", C_GOLD),
                    ("Lahan Parkir Pasar", C_ORANGE),
                    ("Pangkalan Angkot [F]", C_WORK),
                    ("Klinik Harapan", C_RED),
                    ("Kantor Tambang", Color::srgb(0.86, 0.64, 0.14)),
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
                spawn_action_button(
                    leg,
                    fonts,
                    "TUTUP PETA [M]",
                    C_ORANGE,
                    Color::WHITE,
                    UiAction::SetPhase(GamePhase::Playing),
                );
            });
        });
    });
}

fn build_phone_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    spawn_card(root, 540.0, C_GREEN, |c| {
        c.spawn((
            Text::new("HP · KOTA GEMAH RIPAH"),
            tf(&fonts.bold, 16.5),
            TextColor(C_GREEN),
        ));
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|tabs| {
            for (tab, label) in [
                (PhoneTab::Status, "[1] Status"),
                (PhoneTab::Inbox, "[2] Ngobrol"),
                (PhoneTab::Pinjol, "[3] DanaKilat"),
                (PhoneTab::Toko, "[4] Toko"),
            ] {
                let active = session.phone_tab == tab;
                spawn_action_button(
                    tabs,
                    fonts,
                    label,
                    if active { C_GOLD } else { C_BG_SOFT },
                    if active { C_INK } else { C_TEXT },
                    UiAction::SetPhoneTab(tab),
                );
            }
        });

        match session.phone_tab {
            PhoneTab::Status => {
                c.spawn((
                    Text::new(format!(
                        "Hari {} · {} · {} (T{})\nDompet: Rp {} | Utang: Rp {}\nJeli: {} | Kerja hari ini: {:.0}% | Sisa ganti brosur: {}",
                        session.run.day + 1,
                        session.clock_text(),
                        session.job_name(),
                        session.job_tier(),
                        fmt_rp(session.run.uang),
                        fmt_rp(session.run.utang),
                        session.run.skill(Skill::Jeli),
                        session.shift_work_fraction() * 100.0,
                        session.board_refreshes_left,
                    )),
                    tf(&fonts.typewriter, 11.5),
                    TextColor(C_GOLD),
                ));
                spawn_stat_bar(c, fonts, "Sehat ", StatBarKind::Sehat, C_GREEN);
                spawn_stat_bar(c, fonts, "Waras ", StatBarKind::Waras, C_BLUE);
                spawn_stat_bar(c, fonts, "Nama  ", StatBarKind::Nama, C_GOLD);
                spawn_stat_bar(c, fonts, "Relasi", StatBarKind::Relasi, C_ORANGE);
            }
            PhoneTab::Inbox => {
                for m in session.inbox.iter().take(4) {
                    c.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(C_BG_SOFT),
                        BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.35)),
                        children![
                            (
                                Text::new(format!("{} · {} ({})", m.sender, m.role, m.time)),
                                tf(&fonts.bold, 11.5),
                                TextColor(C_GOLD)
                            ),
                            (
                                Text::new(m.text.clone()),
                                tf(&fonts.body, 11.0),
                                TextColor(C_TEXT)
                            ),
                        ],
                    ));
                }
            }
            PhoneTab::Pinjol => {
                c.spawn((
                    Text::new(format!(
                        "Dompet: Rp {}\nUtang aktif: Rp {} (bunga 14%/bulan!)\nHati-hati spiral utang pinjol.",
                        fmt_rp(session.run.uang),
                        fmt_rp(session.run.utang)
                    )),
                    tf(&fonts.typewriter, 12.0),
                    TextColor(C_GOLD),
                ));
                c.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|b| {
                    spawn_action_button(
                        b,
                        fonts,
                        "Pinjol +2jt [P]",
                        C_RED,
                        Color::WHITE,
                        UiAction::TakePinjol,
                    );
                    spawn_action_button(
                        b,
                        fonts,
                        "Cicil Utang [T]",
                        C_GREEN,
                        Color::WHITE,
                        UiAction::RepayDebt,
                    );
                });
            }
            PhoneTab::Toko => {
                let items = [
                    (0, "Sepatu Kerja (+15% lari) - Rp95rb", session.has_shoes),
                    (1, "Kipas Kos (+10 Waras tidur) - Rp140rb", session.has_fan),
                    (2, "Rompi & Peluit (+Rp1rb tip) - Rp75rb", session.has_vest),
                    (
                        3,
                        "Laptop Bekas (+10 Jeli/Ilmu) - Rp450rb",
                        session.has_laptop,
                    ),
                ];
                for (idx, lbl, owned) in items {
                    let txt = if owned {
                        format!("[DIMILIKI] {lbl}")
                    } else {
                        lbl.to_string()
                    };
                    spawn_action_button(
                        c,
                        fonts,
                        &txt,
                        if owned { C_BG_SOFT } else { C_BLUE },
                        if owned { C_MUTED } else { Color::WHITE },
                        UiAction::BuyUpgrade(idx),
                    );
                }
            }
        }
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|btns| {
            spawn_action_button(
                btns,
                fonts,
                "Buka Papan [L]",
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

fn build_event_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let Some(ref ev) = session.active_event else {
        return;
    };
    spawn_card(root, 600.0, C_ORANGE, |c| {
        if !session.day_summary.is_empty() {
            c.spawn((
                Text::new(session.day_summary.clone()),
                tf(&fonts.typewriter, 11.0),
                TextColor(C_HOME),
            ));
        }
        c.spawn((
            Text::new("KEJADIAN KOTA"),
            tf(&fonts.bold, 12.0),
            TextColor(C_ORANGE),
        ));
        c.spawn((
            Text::new(ev.text.clone()),
            tf(&fonts.body, 15.5),
            TextColor(C_TEXT),
        ));
        for (i, ch) in ev.choices.iter().enumerate() {
            c.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(C_BG_SOFT),
                BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.45)),
                observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                    q.0.push(UiAction::EventChoice(i))
                }),
                children![(
                    Text::new(format!("[{}] {}", i + 1, ch.text)),
                    tf(&fonts.bold, 13.0),
                    TextColor(C_GOLD)
                )],
            ));
        }
    });
}

fn build_buku_nasib_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    spawn_card(root, 720.0, C_BLUE, |c| {
        c.spawn((
            Text::new(format!(
                "BUKU NASIB · {}/{} TERBUKA",
                session.buku_nasib.unlocked_endings.len(),
                session.content.endings().len()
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
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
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
                        format!("{}: {}", e.nama, e.deskripsi)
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
            "Kembali [Esc]",
            C_BG_SOFT,
            C_TEXT,
            UiAction::SetPhase(GamePhase::Menu),
        );
    });
}

fn build_credits_card(root: &mut ChildSpawnerCommands, fonts: &UiFonts) {
    spawn_card(root, 640.0, C_GOLD, |c| {
        c.spawn((
            Text::new("KREDIT & LISENSI ASET"),
            tf(&fonts.bold, 17.0),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new("INFO LOKER v0.7 (Clean-Slate District Rebuild)\nEngine: Rust + Bevy 0.20.1 (Vulkan)\n\nAset Karakter, Animasi, Pohon & Properti:\nQuaternius (modular_men, modular_women, UAL1, nature_pack, street_pack)\nLisensi: CC0 1.0 Universal (Public Domain)\n\nAset Bangunan, Kendaraan & Properti Jalan (Build-Time):\nSculta (wrong-nebula/sculta) + Blender 5.3 Headless\n\nTipografi (SIL OFL 1.1):\nPoppins, Courier Prime, Cutive Mono, Patrick Hand (Google Fonts)\n\nAtribusi Peta Referensi:\n© OpenStreetMap contributors (ODbL 1.0)\nhttps://www.openstreetmap.org/copyright\n\nSeluruh nama tempat, instansi, perusahaan, dan tokoh 100% fiktif."),
            tf(&fonts.body, 12.0),
            TextColor(C_TEXT),
        ));
        spawn_action_button(
            c,
            fonts,
            "Kembali [Esc]",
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
            Text::new(format!("AKHIR PERJALANAN · {kat}")),
            tf(&fonts.bold, 12.0),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new(nama.to_string()),
            tf(&fonts.bold, 28.0),
            TextColor(C_TEXT),
        ));
        c.spawn((
            Text::new(format!("\"{desk}\"")),
            tf(&fonts.hand, 19.0),
            TextColor(C_MUTED),
        ));
        c.spawn((
            Text::new(format!(
                "Pekerjaan: {}\nDurasi: {} hari\nSaldo: Rp {} | Utang: Rp {}",
                session.job_name(),
                session.run.day,
                fmt_rp(session.run.uang),
                fmt_rp(session.run.utang)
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
                "Buku Nasib [B]",
                C_BLUE,
                Color::WHITE,
                UiAction::SetPhase(GamePhase::BukuNasib),
            );
        });
    });
}
