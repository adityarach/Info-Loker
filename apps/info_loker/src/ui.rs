//! UI v0.7 INFO LOKER (ringkas, responsif DPI 125%-150%, zero-flicker corkboard, peta distrik kurasi).

use crate::anims::{AnimClip, CharAnimState};
use crate::district::{WORLD_MAX, WORLD_MIN};
use crate::sfx::{SfxKind, SfxQueue};
use crate::state::{
    ACHIEVEMENT_DEFS, ALL_DISTRICTS, DistrictId, GamePhase, GameSession, HOUSING_TIERS, Interact,
    OUTFIT_ITEMS, ParkQuoteKind, PhoneTab, VEHICLE_TIERS, fmt_rp,
};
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
const C_TEXT: Color = Color::srgb(0.96, 0.95, 0.90);
const C_MUTED: Color = Color::srgb(0.74, 0.77, 0.82);

const C_WOOD_DARK: Color = Color::srgb(0.28, 0.16, 0.08);
const C_WOOD_EDGE: Color = Color::srgb(0.46, 0.28, 0.14);
const C_CORK: Color = Color::srgb(0.64, 0.44, 0.25);
const C_INK: Color = Color::srgb(0.13, 0.11, 0.09);
const C_INK_RED: Color = Color::srgb(0.72, 0.12, 0.12);

const MINIMAP_PX: f32 = 160.0;
const BIGMAP_PX: f32 = 400.0;

#[derive(Resource, Clone)]
pub struct UiMapTex {
    pub full: [Handle<Image>; 4],
}

#[derive(Component)]
pub struct DistrictMapImage;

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
    NextSlot,
    StartRun,
    ContinueSave,
    SetPhase(GamePhase),
    TravelDistrict(DistrictId),
    PlayOpening,
    SkipOpening,
    StartRoulette,
    OpenCreator(crate::creator::CreatorReturn),
    ConfirmFate,
    OpenHowTo,
    OpenSettings,
    CloseHelp,
    CloseSettings,
    AdjBgm(i8),
    AdjSfx(i8),
    ToggleMute,
    AdjSens(i8),
    ToggleFullscreen,
    ResetSettings,
    SaveNow,
    OpenBoard,
    SelectBoardFlyer(usize),
    ApplySelectedListing,
    RefreshListings,
    ChatRecruiter,
    CheckAddress,
    ReportListing,
    SetPhoneTab(PhoneTab),
    SetShopPage(u8),
    BuyUpgrade(usize),
    BuyHousing(u8),
    BuyVehicle(u8),
    BuyOutfit(usize),
    ClaimAchievement(&'static str),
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
pub struct HudGoalTitle;
#[derive(Component)]
pub struct HudGoalFill;
#[derive(Component)]
pub struct HudAssetChips;
#[derive(Component)]
pub struct AchievementBanner;
#[derive(Component)]
pub struct AchievementBannerTitle;
#[derive(Component)]
pub struct AchievementBannerSub;
#[derive(Component, Clone, Copy)]
pub struct ButtonFX {
    pub base: Color,
    pub hover: Color,
    pub pressed: Color,
    pub top_edge: Color,
    pub lip: Color,
    pub base_lip_px: f32,
    pub last_state: u8,
}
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
pub struct BigMapTargetDot;
#[derive(Component)]
pub struct OpeningShotText;
#[derive(Component)]
pub struct OpeningSubText;
#[derive(Component)]
pub struct OpeningBarFill;
#[derive(Component)]
pub struct ParkBubblesLayer;
#[derive(Component)]
pub struct ParkBubble {
    pub bay_idx: usize,
    pub cd_box: Entity,
    pub cd_text: Entity,
    pub cd_fill: Entity,
    pub speech_box: Entity,
    pub speech_text: Entity,
}
#[derive(Component)]
pub struct WorldSpeechBubble {
    pub slot: usize,
    pub text_ent: Entity,
}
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

pub fn setup_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let fonts = UiFonts {
        body: asset_server.load("fonts/Poppins-Regular.ttf"),
        bold: asset_server.load("fonts/Poppins-Bold.ttf"),
        typewriter: asset_server.load("fonts/CourierPrime-Regular.ttf"),
        mono_old: asset_server.load("fonts/CutiveMono-Regular.ttf"),
        hand: asset_server.load("fonts/PatrickHand-Regular.ttf"),
    };
    let map_tex = UiMapTex {
        full: ALL_DISTRICTS.map(|d| images.add(crate::atlas::basemap(d))),
    };
    commands.insert_resource(fonts.clone());
    commands.insert_resource(map_tex.clone());
    commands.insert_resource(UiCache::default());
    commands.insert_resource(PendingUiActions::default());

    // Lapisan bubble countdown & ucapan NPC parkir (projected world-to-viewport)
    commands
        .spawn((
            ParkBubblesLayer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|layer| {
            for bay_idx in 0..crate::district::PARKING_BAYS.len() {
                let mut speech_box = Entity::PLACEHOLDER;
                let mut speech_text = Entity::PLACEHOLDER;
                let mut cd_box = Entity::PLACEHOLDER;
                let mut cd_text = Entity::PLACEHOLDER;
                let mut cd_fill = Entity::PLACEHOLDER;
                let root_ent = layer
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            width: Val::Px(248.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(4.0),
                            ..default()
                        },
                        Visibility::Hidden,
                    ))
                    .with_children(|col| {
                        speech_box = col
                            .spawn((
                                Node {
                                    max_width: Val::Px(240.0),
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                    display: Display::None,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(1.0, 0.98, 0.93, 0.96)),
                                BorderColor::all(C_RED),
                            ))
                            .with_children(|sb| {
                                speech_text = sb
                                    .spawn((
                                        Text::new(""),
                                        tf(&fonts.bold, 11.5),
                                        TextColor(C_INK),
                                        TextLayout::justify(Justify::Center),
                                    ))
                                    .id();
                            })
                            .id();

                        cd_box = col
                            .spawn((
                                Node {
                                    min_width: Val::Px(84.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(3.0),
                                    border: UiRect::all(Val::Px(1.8)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    display: Display::None,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.08, 0.12, 0.11, 0.92)),
                                BorderColor::all(C_GREEN),
                            ))
                            .with_children(|cb| {
                                cd_text = cb
                                    .spawn((
                                        Text::new("60s"),
                                        tf(&fonts.bold, 11.0),
                                        TextColor(Color::srgb(1.0, 0.96, 0.86)),
                                    ))
                                    .id();
                                cb.spawn((
                                    Node {
                                        width: Val::Px(68.0),
                                        height: Val::Px(5.0),
                                        border_radius: BorderRadius::all(Val::Px(99.0)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.22)),
                                ))
                                .with_children(|bar| {
                                    cd_fill = bar
                                        .spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Percent(100.0),
                                                border_radius: BorderRadius::all(Val::Px(99.0)),
                                                ..default()
                                            },
                                            BackgroundColor(C_GREEN),
                                        ))
                                        .id();
                                });
                            })
                            .id();
                    })
                    .id();
                layer.commands().entity(root_ent).insert(ParkBubble {
                    bay_idx,
                    cd_box,
                    cd_text,
                    cd_fill,
                    speech_box,
                    speech_text,
                });
            }
            // 4 slot gelembung dialog 3D untuk penumpang angkot (naik/turun makasih) & aktivitas warga jalanan
            for slot in 0..4usize {
                let mut text_ent = Entity::PLACEHOLDER;
                let root_ent = layer
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            max_width: Val::Px(260.0),
                            padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(11.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.98, 0.99, 0.96, 0.96)),
                        BorderColor::all(C_GREEN),
                        Visibility::Hidden,
                    ))
                    .with_children(|sb| {
                        text_ent = sb
                            .spawn((
                                Text::new(""),
                                tf(&fonts.bold, 11.5),
                                TextColor(C_INK),
                                TextLayout::justify(Justify::Center),
                            ))
                            .id();
                    })
                    .id();
                layer
                    .commands()
                    .entity(root_ent)
                    .insert(WorldSpeechBubble { slot, text_ent });
            }
        });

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

                    // Keep the next action visible alongside the current job.
                    col.spawn((
                        Node {
                            width: Val::Px(308.),
                            max_width: Val::Vw(45.),
                            padding: UiRect::axes(Val::Px(14.), Val::Px(11.)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.),
                            border: UiRect::left(Val::Px(4.)),
                            border_radius: BorderRadius::all(Val::Px(9.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.065, 0.145, 0.125, 0.95)),
                        BorderColor::all(C_GOLD),
                    ))
                    .with_children(|obj| {
                        obj.spawn((
                            Text::new("Shift hari ini"),
                            tf(&fonts.bold, 14.0),
                            TextColor(C_GOLD),
                            HudObjectiveTitle,
                        ));
                        obj.spawn((
                            Text::new(""),
                            tf(&fonts.body, 12.5),
                            TextColor(Color::srgb(0.98, 0.98, 0.91)),
                            HudObjectiveHint,
                            Node {
                                width: Val::Percent(100.),
                                ..default()
                            },
                        ));
                        // Garis pemisah tipis + TARGET BERIKUTNYA & aset pemain
                        obj.spawn((
                            Node {
                                width: Val::Percent(100.),
                                height: Val::Px(1.),
                                margin: UiRect::vertical(Val::Px(3.)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.98, 0.80, 0.22, 0.28)),
                        ));
                        obj.spawn((
                            Text::new("TARGET: Penguasa Parkir · +Rp 25.000"),
                            tf(&fonts.bold, 10.5),
                            TextColor(Color::srgb(0.98, 0.88, 0.56)),
                            HudGoalTitle,
                        ));
                        obj.spawn((
                            Node {
                                width: Val::Percent(100.),
                                height: Val::Px(5.5),
                                border_radius: BorderRadius::all(Val::Px(99.)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                            children![(
                                Node {
                                    width: Val::Percent(0.),
                                    height: Val::Percent(100.),
                                    border_radius: BorderRadius::all(Val::Px(99.)),
                                    ..default()
                                },
                                BackgroundColor(C_GOLD),
                                HudGoalFill,
                            )],
                        ));
                        obj.spawn((
                            Text::new("Kos Kipas · Jalan Kaki · 0/9 Target"),
                            tf(&fonts.body, 9.8),
                            TextColor(Color::srgba(0.84, 0.94, 0.88, 0.82)),
                            HudAssetChips,
                        ));
                    });
                });

            // Banner toast Achievement emas di tengah atas
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(16.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|wrap| {
                wrap.spawn((
                    AchievementBanner,
                    Node {
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(2.0),
                        border: UiRect {
                            top: Val::Px(1.5),
                            left: Val::Px(1.5),
                            right: Val::Px(1.5),
                            bottom: Val::Px(4.0),
                        },
                        border_radius: BorderRadius::all(Val::Px(14.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.11, 0.04, 0.96)),
                    BorderColor {
                        top: Color::srgb(1.0, 0.90, 0.52),
                        left: C_GOLD,
                        right: C_GOLD,
                        bottom: Color::srgb(0.62, 0.42, 0.06),
                    },
                    BoxShadow::new(
                        Color::srgba(0.0, 0.0, 0.0, 0.55),
                        Val::Px(0.0),
                        Val::Px(8.0),
                        Val::Px(2.0),
                        Val::Px(20.0),
                    ),
                    Visibility::Hidden,
                    children![
                        (
                            Text::new("TARGET TERCAPAI!"),
                            tf(&fonts.bold, 13.0),
                            TextColor(C_GOLD),
                            AchievementBannerTitle,
                        ),
                        (
                            Text::new("+Rp 25.000 · +2 Nama Baik"),
                            tf(&fonts.body, 11.0),
                            TextColor(C_TEXT),
                            AchievementBannerSub,
                        ),
                    ],
                ));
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
                col.spawn(Node {
                    border_radius: BorderRadius::MAX,
                    overflow: Overflow::clip(),
                    width: Val::Px(MINIMAP_PX),
                    height: Val::Px(MINIMAP_PX),
                    ..default()
                })
                .with_children(|map| populate_map_canvas(map, MINIMAP_PX, true, &map_tex.full[0]));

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

fn mini_position(p: Vec2, margin: f32) -> (f32, f32) {
    let q = p.clamp_length_max(WORLD_MAX - margin);
    world_to_map(q.x, q.y, MINIMAP_PX)
}

fn populate_map_canvas(
    map: &mut ChildSpawnerCommands,
    size_px: f32,
    is_mini: bool,
    map_tex: &Handle<Image>,
) {
    // Peta ilustrasi distrik Kota Gemah Ripah (jalan, blok, KOPDUS, parkir, pohon, kompas U)
    map.spawn((
        DistrictMapImage,
        ImageNode::new(map_tex.clone()),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(size_px),
            height: Val::Px(size_px),
            border_radius: if is_mini {
                BorderRadius::MAX
            } else {
                BorderRadius::all(Val::Px(10.))
            },
            ..default()
        },
    ));

    if is_mini {
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                border: UiRect::all(Val::Px(3.)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(C_TEXT),
        ));
    }
    for i in 0..96 {
        let size = if is_mini { 3.5 } else { 6. };
        map.spawn((
            RouteDot(i, is_mini),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(size),
                height: Val::Px(size),
                border_radius: BorderRadius::all(Val::Px(99.)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(C_GOLD),
        ));
    }
    let (mx, my) = world_to_map(0.0, 0.0, size_px);
    map.spawn((
        HeadingDot(is_mini),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(6.),
            height: Val::Px(6.),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::WHITE),
    ));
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
                border: UiRect::all(Val::Px(2.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.84, 0.12, 0.30)),
            BorderColor::all(C_GOLD),
        ));
        map.spawn((
            MinimapPlayerDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(mx - 5.0),
                top: Val::Px(my - 5.0),
                width: Val::Px(10.0),
                height: Val::Px(10.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(C_RED),
        ));
    } else {
        map.spawn((
            BigMapTargetDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(mx - 10.0),
                top: Val::Px(my - 10.0),
                width: Val::Px(20.0),
                height: Val::Px(20.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 0.84, 0.12, 0.25)),
            BorderColor::all(C_GOLD),
        ));
        map.spawn((
            BigMapPlayerDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(mx - 7.5),
                top: Val::Px(my - 7.5),
                width: Val::Px(15.0),
                height: Val::Px(15.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(2.5)),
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
                    flex_grow: 1.0,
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

fn shift_rgb(c: Color, mult: f32, add: f32) -> Color {
    let s = c.to_srgba();
    Color::srgba(
        (s.red * mult + add).clamp(0.0, 1.0),
        (s.green * mult + add).clamp(0.0, 1.0),
        (s.blue * mult + add).clamp(0.0, 1.0),
        s.alpha,
    )
}

pub(crate) fn button_fx(
    base: Color,
    lip_px: f32,
) -> (
    ButtonFX,
    bevy::picking::hover::Hovered,
    BackgroundColor,
    BorderColor,
    BoxShadow,
    UiTransform,
) {
    let hover = shift_rgb(base, 1.12, 0.05);
    let pressed = shift_rgb(base, 0.78, 0.0);
    let top_edge = shift_rgb(base, 1.24, 0.14);
    let lip = shift_rgb(base, 0.52, 0.0);
    (
        ButtonFX {
            base,
            hover,
            pressed,
            top_edge,
            lip,
            base_lip_px: lip_px,
            last_state: 0,
        },
        bevy::picking::hover::Hovered(false),
        BackgroundColor(base),
        BorderColor {
            top: top_edge,
            left: shift_rgb(base, 1.05, 0.06),
            right: shift_rgb(base, 0.92, 0.02),
            bottom: lip,
        },
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.36),
            Val::Px(0.0),
            Val::Px(4.0),
            Val::Px(0.0),
            Val::Px(9.0),
        ),
        UiTransform {
            translation: Val2::ZERO,
            scale: Vec2::ONE,
            rotation: Rot2::IDENTITY,
        },
    )
}

#[allow(clippy::type_complexity)]
pub fn animate_buttons(
    mut q: Query<(
        Option<&bevy::picking::hover::Hovered>,
        Has<bevy::ui::Pressed>,
        &mut ButtonFX,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Node,
        &mut UiTransform,
        &mut BoxShadow,
    )>,
) {
    for (hovered, is_pressed, mut fx, mut bg, mut border, mut node, mut xf, mut shadow) in &mut q {
        let state = if is_pressed {
            2
        } else if hovered.is_some_and(|h| h.get()) {
            1
        } else {
            0
        };
        if fx.last_state == state {
            continue;
        }
        fx.last_state = state;
        match state {
            2 => {
                *bg = BackgroundColor(fx.pressed);
                node.border.bottom = Val::Px(1.0);
                border.top = shift_rgb(fx.base, 0.85, 0.0);
                border.bottom = fx.pressed;
                xf.translation = Val2 {
                    x: Val::Px(0.0),
                    y: Val::Px(2.8),
                };
                xf.scale = Vec2::splat(0.968);
                *shadow = BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.18),
                    Val::Px(0.0),
                    Val::Px(1.0),
                    Val::Px(0.0),
                    Val::Px(3.0),
                );
            }
            1 => {
                *bg = BackgroundColor(fx.hover);
                node.border.bottom = Val::Px(fx.base_lip_px);
                border.top = fx.top_edge;
                border.bottom = fx.lip;
                xf.translation = Val2 {
                    x: Val::Px(0.0),
                    y: Val::Px(-1.0),
                };
                xf.scale = Vec2::splat(1.022);
                *shadow = BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.44),
                    Val::Px(0.0),
                    Val::Px(6.0),
                    Val::Px(0.5),
                    Val::Px(12.0),
                );
            }
            _ => {
                *bg = BackgroundColor(fx.base);
                node.border.bottom = Val::Px(fx.base_lip_px);
                border.top = fx.top_edge;
                border.bottom = fx.lip;
                xf.translation = Val2::ZERO;
                xf.scale = Vec2::ONE;
                *shadow = BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.36),
                    Val::Px(0.0),
                    Val::Px(4.0),
                    Val::Px(0.0),
                    Val::Px(9.0),
                );
            }
        }
    }
}

pub fn update_goal_hud(
    session: Res<GameSession>,
    mut goal_q: Query<&mut Text, (With<HudGoalTitle>, Without<HudAssetChips>)>,
    mut chips_q: Query<&mut Text, (With<HudAssetChips>, Without<HudGoalTitle>)>,
    mut fill_q: Query<&mut Node, With<HudGoalFill>>,
) {
    if session.phase != GamePhase::Playing {
        return;
    }
    let goal = session.next_active_goal();
    if let Ok(mut t) = goal_q.single_mut() {
        t.set_if_neq(Text(format!(
            "TARGET: {} · {}",
            goal.title, goal.reward_text
        )));
    }
    if let Ok(mut n) = fill_q.single_mut() {
        n.width = Val::Percent((goal.progress * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut c) = chips_q.single_mut() {
        c.set_if_neq(Text(format!(
            "{} · {} · {}/{} Target",
            session.housing_info().short,
            session.vehicle_info().short,
            session.achievements.len(),
            ACHIEVEMENT_DEFS.len()
        )));
    }
}

pub fn update_achievement_banner(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut vis_q: Query<&mut Visibility, With<AchievementBanner>>,
    mut title_q: Query<&mut Text, (With<AchievementBannerTitle>, Without<AchievementBannerSub>)>,
    mut sub_q: Query<&mut Text, (With<AchievementBannerSub>, Without<AchievementBannerTitle>)>,
) {
    session.tick_achievement_toast(time.delta_secs());
    let Ok(mut vis) = vis_q.single_mut() else {
        return;
    };
    if let Some((ref title, reward, _)) = session.achievement_toast {
        *vis = Visibility::Visible;
        if let Ok(mut t) = title_q.single_mut() {
            t.set_if_neq(Text(format!("TARGET TERCAPAI: {}", title.to_uppercase())));
        }
        if let Ok(mut s) = sub_q.single_mut() {
            s.set_if_neq(Text(format!(
                "Buka HP [Tab] -> Target untuk klaim +Rp {}",
                fmt_rp(reward)
            )));
        }
    } else {
        *vis = Visibility::Hidden;
    }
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
            padding: UiRect {
                left: Val::Px(13.0),
                right: Val::Px(13.0),
                top: Val::Px(7.5),
                bottom: Val::Px(7.5),
            },
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect {
                top: Val::Px(1.2),
                left: Val::Px(1.2),
                right: Val::Px(1.2),
                bottom: Val::Px(4.0),
            },
            border_radius: BorderRadius::all(Val::Px(10.0)),
            ..default()
        },
        button_fx(bg, 4.0),
        observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| q.0.push(action)),
        children![(Text::new(label), tf(&fonts.bold, 12.0), TextColor(fg))],
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn handle_game_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    mut sleep_seq: ResMut<crate::sleep::SleepSeq>,
    mut eating: ResMut<crate::world_view::EatingSeq>,
    mut cstate: ResMut<crate::creator::CreatorState>,
    mut actions: ResMut<PendingUiActions>,
    mut sfx: ResMut<SfxQueue>,
    mut player_q: Query<(&NearbyInteract, &mut CharAnimState), With<Player>>,
    mut motors_q: Query<(&Transform, &mut ParkableMotor)>,
) {
    // Satu aktivasi per frame agar klik + Enter tidak melewati konfirmasi timpa.
    if let Some(act) = actions.0.drain(..).next() {
        apply_action(act, &mut session, &mut cstate, &mut sfx);
        return;
    }

    match session.phase {
        GamePhase::CharCreator => {}
        GamePhase::Opening => {
            if keys.just_pressed(KeyCode::Space)
                || keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::Escape)
            {
                apply_action(UiAction::SkipOpening, &mut session, &mut cstate, &mut sfx);
            }
        }
        GamePhase::Sleeping => {}
        GamePhase::Roulette => {
            if keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Menu),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                if !session.roulette_settled {
                    session.roulette_settled = true;
                    session.roulette_shown = session.roulette_target;
                    session.roulette_time = 2.5;
                    sfx.0.push(SfxKind::Promo);
                } else {
                    apply_action(UiAction::ConfirmFate, &mut session, &mut cstate, &mut sfx);
                }
            }
        }
        GamePhase::Menu => {
            if keys.just_pressed(KeyCode::KeyV) {
                apply_action(UiAction::NextSlot, &mut session, &mut cstate, &mut sfx);
                return;
            }
            if keys.just_pressed(KeyCode::Escape) {
                session.confirm_overwrite = false;
                return;
            }
            if keys.just_pressed(KeyCode::Digit1) {
                apply_action(UiAction::SelectBg(0), &mut session, &mut cstate, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Digit2) {
                apply_action(UiAction::SelectBg(1), &mut session, &mut cstate, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Digit3) {
                apply_action(UiAction::SelectBg(2), &mut session, &mut cstate, &mut sfx);
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                apply_action(UiAction::StartRun, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyC) && session.has_saved_run {
                apply_action(UiAction::ContinueSave, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyU) {
                apply_action(
                    UiAction::OpenCreator(crate::creator::CreatorReturn::Menu),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F1) {
                apply_action(UiAction::OpenHowTo, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyO) {
                apply_action(UiAction::OpenSettings, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyI) {
                apply_action(UiAction::PlayOpening, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyK) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Credits),
                    &mut session,
                    &mut cstate,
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
                apply_action(UiAction::CloseHelp, &mut session, &mut cstate, &mut sfx);
            }
        }
        GamePhase::Settings => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyO) {
                apply_action(UiAction::CloseSettings, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyM) {
                apply_action(UiAction::ToggleMute, &mut session, &mut cstate, &mut sfx);
            }
        }
        GamePhase::Playing => {
            if keys.just_pressed(KeyCode::F5) {
                session.toast = if session.debug_mode {
                    "Mode debug tidak menyimpan progres.".into()
                } else {
                    format!("Progres disimpan di slot {}.", session.save_slot + 1)
                };
                session.persist_save();
            } else if keys.just_pressed(KeyCode::KeyY) {
                session.toggle_overtime();
            } else if keys.just_pressed(KeyCode::KeyT) {
                session.toggle_extra();
                sfx.0.push(SfxKind::Click);
            } else if keys.just_pressed(KeyCode::KeyE) {
                if let Ok((nearby, mut anim)) = player_q.single_mut() {
                    match nearby.0.clone() {
                        Some((Interact::LocalTask, _, _)) => {
                            if session.finish_extra() {
                                anim.play_one_shot(AnimClip::Interact, 1.2);
                                sfx.0.push(SfxKind::Cash);
                            }
                        }
                        Some((Interact::Board, _, _)) => {
                            anim.play_one_shot(AnimClip::Interact, 1.1);
                            session.open_board();
                            sfx.0.push(SfxKind::Notif);
                        }
                        Some((Interact::ParkVehicle, _, Some(ent))) => {
                            if let Ok((mtf, mut m)) = motors_q.get_mut(ent)
                                && m.state == ParkState::WaitingToPark
                            {
                                m.state = ParkState::MovingIn;
                                session.player_yaw =
                                    crate::motion::angle(mtf.translation.xz() - session.player_pos);
                                anim.play_one_shot(AnimClip::Marshal, 1.65);
                                let (paid, quote) = session.record_parking_scenario(
                                    Interact::ParkVehicle,
                                    m.is_car,
                                    m.scenario,
                                    m.prepaid,
                                );
                                sfx.0.push(SfxKind::Whistle);
                                if paid > 0 {
                                    m.prepaid = true;
                                    m.speech = format!("{quote} (+Rp {})", fmt_rp(paid));
                                    sfx.0.push(SfxKind::Cash);
                                } else {
                                    m.speech = quote.to_string();
                                }
                                m.speech_timer = 5.5;
                                m.angry = false;
                                m.skipped_attendant = false;
                            }
                        }
                        Some((Interact::HelpExitVehicle, _, Some(ent))) => {
                            if let Ok((mtf, mut m)) = motors_q.get_mut(ent)
                                && m.state == ParkState::WaitingToExit
                            {
                                m.state = ParkState::Leaving;
                                m.timer = 0.0;
                                if m.skipped_attendant {
                                    let q = session
                                        .random_park_quote(ParkQuoteKind::AngryExit, m.is_car);
                                    m.speech = q.to_string();
                                    m.speech_timer = 6.0;
                                    m.angry = true;
                                    session.toast = format!("\"{q}\" (Rp 0, tadi dicuekin!)");
                                    sfx.0.push(SfxKind::Click);
                                } else {
                                    session.player_yaw = crate::motion::angle(
                                        mtf.translation.xz() - session.player_pos,
                                    );
                                    anim.play_one_shot(AnimClip::Marshal, 1.65);
                                    let (paid, quote) = session.record_parking_scenario(
                                        Interact::HelpExitVehicle,
                                        m.is_car,
                                        m.scenario,
                                        m.prepaid,
                                    );
                                    sfx.0.push(SfxKind::Whistle);
                                    if paid > 0 {
                                        m.speech = format!("{quote} (+Rp {})", fmt_rp(paid));
                                        sfx.0.push(SfxKind::Cash);
                                    } else {
                                        m.speech = quote.to_string();
                                    }
                                    m.speech_timer = 5.5;
                                    m.angry = false;
                                }
                            }
                        }
                        Some((Interact::Home, _, _)) => {
                            let h = session.clock_h.rem_euclid(24.0);
                            if (6.0..18.0).contains(&h) || session.can_sleep_now() {
                                let from = session.player_pos;
                                sleep_seq.begin(&mut session, from);
                                sfx.0.push(SfxKind::Click);
                            } else {
                                session.try_sleep();
                                sfx.0.push(SfxKind::Click);
                            }
                        }
                        Some((Interact::WarungMeal, _, _)) => {
                            if session.buy_warung_meal(false) {
                                eating.begin();
                                anim.play_one_shot(AnimClip::Interact, 2.8);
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
                            session.toast = "Naik ambulans [F] lalu antar pasien ke klinik untuk menyelesaikan shift.".into();
                            sfx.0.push(SfxKind::Notif);
                        }
                        Some((Interact::TambangShift, _, _)) => {
                            anim.play_one_shot(AnimClip::Interact, 1.2);
                            sfx.0.push(if session.do_tambang_shift() {
                                SfxKind::Cash
                            } else {
                                SfxKind::Click
                            });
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
                            session.toast = "Dekati kendaraan yang menunggu, Papan Info Loker, Warung, Angkot [F], atau Kos Putra.".into();
                            sfx.0.push(SfxKind::Click);
                        }
                    }
                }
            } else if keys.just_pressed(KeyCode::KeyU)
                && session
                    .player_pos
                    .distance(crate::district::HOME_INTERACT_POS)
                    < 5.0
            {
                apply_action(
                    UiAction::OpenCreator(crate::creator::CreatorReturn::Playing),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Tab) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Phone),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyM) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Map),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F1) {
                apply_action(UiAction::OpenHowTo, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Pause),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
        GamePhase::Pause => {
            if keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::F5) {
                apply_action(UiAction::SaveNow, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F1) {
                apply_action(UiAction::OpenHowTo, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyO) {
                apply_action(UiAction::OpenSettings, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyM) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Map),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyU) {
                apply_action(
                    UiAction::OpenCreator(crate::creator::CreatorReturn::Playing),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
        GamePhase::Board => {
            let count = session.listings.len();
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyE) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if let Some(idx) = pressed_1_to_4(&keys)
                && idx < count
            {
                apply_action(
                    UiAction::SelectBoardFlyer(idx),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if count > 0
                && (keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD))
            {
                let next = (session.board_selected + 1) % count;
                apply_action(
                    UiAction::SelectBoardFlyer(next),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if count > 0
                && (keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA))
            {
                let next = (session.board_selected + count - 1) % count;
                apply_action(
                    UiAction::SelectBoardFlyer(next),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if count > 0 && keys.just_pressed(KeyCode::Enter) {
                apply_action(
                    UiAction::ApplySelectedListing,
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if count > 0 && keys.just_pressed(KeyCode::KeyC) {
                apply_action(UiAction::ChatRecruiter, &mut session, &mut cstate, &mut sfx);
            } else if count > 0 && keys.just_pressed(KeyCode::KeyI) {
                apply_action(UiAction::CheckAddress, &mut session, &mut cstate, &mut sfx);
            } else if count > 0 && keys.just_pressed(KeyCode::KeyQ) {
                apply_action(UiAction::ReportListing, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyR) {
                apply_action(
                    UiAction::RefreshListings,
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
        GamePhase::Phone => {
            if keys.just_pressed(KeyCode::Tab) || keys.just_pressed(KeyCode::Escape) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Backspace) || keys.just_pressed(KeyCode::KeyH) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Home),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit1) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Status),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit2) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Karir),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit3) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Toko),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit4) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Target),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit5) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Inbox),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::Digit6) {
                apply_action(
                    UiAction::SetPhoneTab(PhoneTab::Pinjol),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if session.phone_tab == PhoneTab::Pinjol && keys.just_pressed(KeyCode::KeyP) {
                apply_action(UiAction::TakePinjol, &mut session, &mut cstate, &mut sfx);
            } else if session.phone_tab == PhoneTab::Pinjol && keys.just_pressed(KeyCode::KeyT) {
                apply_action(UiAction::RepayDebt, &mut session, &mut cstate, &mut sfx);
            } else if keys.just_pressed(KeyCode::KeyL) {
                apply_action(UiAction::OpenBoard, &mut session, &mut cstate, &mut sfx);
            }
        }
        GamePhase::Jakarta => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyM) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Map),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
        GamePhase::Map => {
            if keys.just_pressed(KeyCode::KeyJ) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Jakarta),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyM)
                || keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::Enter)
            {
                apply_action(
                    UiAction::SetPhase(GamePhase::Playing),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
        GamePhase::Event => {
            if let Some(idx) = pressed_1_to_4(&keys) {
                apply_action(
                    UiAction::EventChoice(idx),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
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
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
        GamePhase::Ending => {
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                apply_action(
                    UiAction::SetPhase(GamePhase::Menu),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            } else if keys.just_pressed(KeyCode::KeyB) {
                apply_action(
                    UiAction::SetPhase(GamePhase::BukuNasib),
                    &mut session,
                    &mut cstate,
                    &mut sfx,
                );
            }
        }
    }
}

fn apply_action(
    act: UiAction,
    session: &mut GameSession,
    cstate: &mut crate::creator::CreatorState,
    sfx: &mut SfxQueue,
) {
    match act {
        UiAction::NextSlot => {
            session.next_slot();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::SelectBg(i) => {
            session.confirm_overwrite = false;
            session.selected_bg_idx = i % session.content.backgrounds().len();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::StartRun => {
            session.request_new_run();
            sfx.0.push(SfxKind::Whistle);
        }
        UiAction::ContinueSave => {
            session.continue_saved_run();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::SetPhase(p) => {
            session.confirm_overwrite = false;
            if session.phase == GamePhase::Playing
                && matches!(
                    p,
                    GamePhase::Pause | GamePhase::Menu | GamePhase::BukuNasib | GamePhase::Credits
                )
            {
                session.persist_save();
            }
            session.phase = p;
            sfx.0.push(if p == GamePhase::Phone {
                SfxKind::Notif
            } else {
                SfxKind::Click
            });
        }
        UiAction::TravelDistrict(d) => {
            session.travel_to_district(d, true);
            session.phase = GamePhase::Playing;
            sfx.0.push(SfxKind::Whistle);
        }
        UiAction::StartRoulette => {
            if session.has_saved_run && !session.confirm_overwrite {
                session.confirm_overwrite = true;
                sfx.0.push(SfxKind::Click);
            } else {
                session.confirm_overwrite = false;
                // Buka Ruang Gaya dulu sebelum memutar Roda Takdir!
                cstate.open(crate::creator::CreatorReturn::StartRoulette, session);
                sfx.0.push(SfxKind::Whistle);
            }
        }
        UiAction::OpenCreator(ret) => {
            cstate.open(ret, session);
            sfx.0.push(SfxKind::Click);
        }
        UiAction::ConfirmFate => {
            session.apply_fate_and_start();
            sfx.0.push(SfxKind::Cash);
        }
        UiAction::PlayOpening => {
            session.opening_time = 0.0;
            session.phase = GamePhase::Opening;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::SkipOpening => {
            session.opening_time = 0.0;
            session.phase = GamePhase::Menu;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::OpenHowTo => {
            session.help_return = session.phase;
            session.phase = GamePhase::Help;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::CloseHelp => {
            let ret = if session.help_return == GamePhase::Help {
                GamePhase::Playing
            } else {
                session.help_return
            };
            session.phase = ret;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::OpenSettings => {
            session.settings_return = session.phase;
            session.phase = GamePhase::Settings;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::CloseSettings => {
            let ret = if session.settings_return == GamePhase::Settings {
                GamePhase::Menu
            } else {
                session.settings_return
            };
            session.phase = ret;
            sfx.0.push(SfxKind::Click);
        }
        UiAction::AdjBgm(step) => {
            session.settings.bgm_volume =
                ((session.settings.bgm_volume * 10.0).round() + step as f32).clamp(0.0, 10.0)
                    / 10.0;
            session.settings.muted = false;
            session.save_settings();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::AdjSfx(step) => {
            session.settings.sfx_volume =
                ((session.settings.sfx_volume * 10.0).round() + step as f32).clamp(0.0, 10.0)
                    / 10.0;
            session.settings.muted = false;
            session.save_settings();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::ToggleMute => {
            session.settings.muted = !session.settings.muted;
            session.save_settings();
        }
        UiAction::AdjSens(step) => {
            session.settings.mouse_sens =
                ((session.settings.mouse_sens * 10.0).round() + step as f32).clamp(5.0, 20.0)
                    / 10.0;
            session.save_settings();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::ToggleFullscreen => {
            session.settings.fullscreen = !session.settings.fullscreen;
            session.save_settings();
            sfx.0.push(SfxKind::Click);
        }
        UiAction::ResetSettings => {
            session.settings = crate::state::GameSettings::default();
            session.save_settings();
            sfx.0.push(SfxKind::Notif);
        }
        UiAction::SaveNow => {
            session.toast = if session.debug_mode {
                "Mode debug tidak menyimpan progres.".into()
            } else {
                format!("Progres disimpan di slot {}.", session.save_slot + 1)
            };
            session.persist_save();
            sfx.0.push(SfxKind::Cash);
        }
        UiAction::OpenBoard => {
            session.open_board();
            sfx.0.push(SfxKind::Notif);
        }
        UiAction::SelectBoardFlyer(idx) => {
            if idx < session.listings.len() && idx != session.board_selected {
                session.board_chat_reply.clear();
                session.board_notice.clear();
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
        UiAction::SetShopPage(pg) => {
            session.shop_page = pg.min(3);
            sfx.0.push(SfxKind::Click);
        }
        UiAction::BuyUpgrade(idx) => {
            let before = session.achievements.len();
            if session.buy_upgrade(idx) {
                sfx.0.push(if session.achievements.len() > before {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            } else {
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::BuyHousing(tier) => {
            let before = session.achievements.len();
            if session.buy_housing(tier) {
                sfx.0.push(if session.achievements.len() > before {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            } else {
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::BuyVehicle(tier) => {
            let before = session.achievements.len();
            if session.buy_vehicle(tier) {
                sfx.0.push(if session.achievements.len() > before {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            } else {
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::BuyOutfit(idx) => {
            let before = session.achievements.len();
            if session.buy_or_wear_outfit(idx) {
                sfx.0.push(if session.achievements.len() > before {
                    SfxKind::Promo
                } else {
                    SfxKind::Cash
                });
            } else {
                sfx.0.push(SfxKind::Click);
            }
        }
        UiAction::ClaimAchievement(id) => {
            if session.claim_achievement(id) {
                sfx.0.push(SfxKind::Promo);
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
    Without<BigMapTargetDot>,
);
type MiniTargetFilter = (
    With<MinimapTargetDot>,
    Without<MinimapPlayerDot>,
    Without<BigMapPlayerDot>,
    Without<BigMapTargetDot>,
);
type BigDotFilter = (
    With<BigMapPlayerDot>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
    Without<BigMapTargetDot>,
);
type BigTargetFilter = (
    With<BigMapTargetDot>,
    Without<MinimapPlayerDot>,
    Without<MinimapTargetDot>,
    Without<BigMapPlayerDot>,
);

#[derive(Component)]
pub struct RouteDot(usize, bool);

#[derive(Component)]
pub struct HeadingDot(bool);

pub fn route_dots(
    route: Res<crate::navigation::Route>,
    session: Res<GameSession>,
    mut dots: Query<(&RouteDot, &mut Node)>,
    mut bearings: Query<(&HeadingDot, &mut Node), Without<RouteDot>>,
) {
    let yaw = if session.driving_angkot {
        session.angkot_yaw
    } else if session.driving_ambulans {
        session.amb_yaw
    } else {
        session.player_yaw
    };
    for (dot, mut n) in &mut bearings {
        let p = session.player_pos;
        let (x, y) = if dot.0 {
            mini_position(p, 5.)
        } else {
            world_to_map(p.x, p.y, BIGMAP_PX)
        };
        let offset = crate::motion::direction(yaw) * if dot.0 { 8. } else { 12. };
        n.left = Val::Px(x + offset.x - 3.);
        n.top = Val::Px(y + offset.y - 3.);
    }
    let path = &route.path;
    for (dot, mut node) in &mut dots {
        if (dot.1 && session.phase != GamePhase::Playing)
            || (!dot.1 && session.phase != GamePhase::Map)
        {
            continue;
        }
        let stride = path.len().div_ceil(97).max(if dot.1 { 3 } else { 1 });
        let k = (dot.0 + 1) * stride;
        if k + 1 >= path.len() {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        }
        let p = path[path.len() - k - 1];
        let (x, y) = if dot.1 {
            mini_position(p, 5.)
        } else {
            world_to_map(p.x, p.y, BIGMAP_PX)
        };
        let r = if dot.1 { 1.75 } else { 3. };
        if node.display != Display::Flex
            || node.left != Val::Px(x - r)
            || node.top != Val::Px(y - r)
        {
            node.display = Display::Flex;
            node.left = Val::Px(x - r);
            node.top = Val::Px(y - r);
        }
    }
}
pub fn update_minimap_dots(
    session: Res<GameSession>,
    maps: Res<UiMapTex>,
    mut images: Query<&mut ImageNode, With<DistrictMapImage>>,
    mut mini_dot_q: Query<&mut Node, MiniDotFilter>,
    mut mini_target_q: Query<&mut Node, MiniTargetFilter>,
    mut big_dot_q: Query<&mut Node, BigDotFilter>,
    mut big_target_q: Query<&mut Node, BigTargetFilter>,
) {
    let atlas = &maps.full[session.active_district as usize];
    for mut image in &mut images {
        if image.image != *atlas {
            image.image = atlas.clone();
        }
    }
    if let Ok(mut dot) = mini_dot_q.single_mut() {
        let (px, py) = mini_position(session.player_pos, 5.);
        dot.left = Val::Px(px - 5.0);
        dot.top = Val::Px(py - 5.0);
    }
    if let Some(tp) = session.current_objective().target_pos {
        if let Ok(mut tdot) = mini_target_q.single_mut() {
            let (tx, ty) = mini_position(tp, 8.);
            tdot.left = Val::Px(tx - 8.0);
            tdot.top = Val::Px(ty - 8.0);
        }
        if let Ok(mut btdot) = big_target_q.single_mut() {
            let (tx, ty) = world_to_map(tp.x, tp.y, BIGMAP_PX);
            btdot.left = Val::Px(tx - 10.0);
            btdot.top = Val::Px(ty - 10.0);
        }
    }
    if let Ok(mut dot) = big_dot_q.single_mut() {
        let (px, py) = world_to_map(session.player_pos.x, session.player_pos.y, BIGMAP_PX);
        dot.left = Val::Px(px - 7.5);
        dot.top = Val::Px(py - 7.5);
    }
}

pub fn update_world_speech_bubbles(
    session: Res<GameSession>,
    bubbles_res: Option<Res<crate::ambulance::LiveSpeechBubbles>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    window_q: Query<&Window>,
    mut nodes_q: Query<(
        &WorldSpeechBubble,
        &mut Node,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut Visibility,
    )>,
    mut text_q: Query<(&mut Text, &mut TextColor)>,
) {
    let playing = session.phase == GamePhase::Playing;
    let Some(res) = bubbles_res.as_deref() else {
        for (_, _, _, _, mut vis) in &mut nodes_q {
            *vis = Visibility::Hidden;
        }
        return;
    };
    let (Ok((cam, cam_gtf)), Ok(win)) = (cam_q.single(), window_q.single()) else {
        return;
    };
    let win_w = win.width();
    let win_h = win.height();
    for (wb, mut node, mut bg, mut bd, mut vis) in &mut nodes_q {
        let Some(slot) = res.slots.get(wb.slot) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if !playing || !slot.active || slot.text.is_empty() {
            *vis = Visibility::Hidden;
            continue;
        }
        if slot.world_pos.distance(cam_gtf.translation()) > 26.0 {
            *vis = Visibility::Hidden;
            continue;
        }
        let Ok(vp) = cam.world_to_viewport(cam_gtf, slot.world_pos) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if vp.x < -80.0 || vp.x > win_w + 80.0 || vp.y < -80.0 || vp.y > win_h + 80.0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        node.left = Val::Px((vp.x - 120.0).clamp(6.0, (win_w - 266.0).max(6.0)));
        node.bottom = Val::Px((win_h - vp.y).clamp(12.0, (win_h - 60.0).max(12.0)));
        let (fill, border, ink) = match slot.tone {
            crate::ambulance::SpeechTone::Green => (
                Color::srgba(0.92, 1.0, 0.94, 0.97),
                C_GREEN,
                Color::srgb(0.06, 0.28, 0.14),
            ),
            crate::ambulance::SpeechTone::Blue => (
                Color::srgba(0.93, 0.97, 1.0, 0.97),
                C_BLUE,
                Color::srgb(0.08, 0.18, 0.34),
            ),
            crate::ambulance::SpeechTone::Warm => (
                Color::srgba(1.0, 0.98, 0.92, 0.96),
                C_GOLD,
                C_INK,
            ),
        };
        *bg = BackgroundColor(fill);
        *bd = BorderColor::all(border);
        if let Ok((mut txt, mut col)) = text_q.get_mut(wb.text_ent) {
            **txt = format!("“{}”", slot.text);
            *col = TextColor(ink);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_park_bubbles(
    session: Res<GameSession>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    window_q: Query<&Window>,
    motors_q: Query<(&GlobalTransform, &ParkableMotor)>,
    mut layer_q: Query<&mut Visibility, With<ParkBubblesLayer>>,
    mut bubbles_q: Query<(&ParkBubble, &mut Node, &mut Visibility), Without<ParkBubblesLayer>>,
    mut box_q: Query<(&mut Node, &mut BackgroundColor, &mut BorderColor), Without<ParkBubble>>,
    mut text_q: Query<(&mut Text, &mut TextColor)>,
) {
    let playing = session.phase == GamePhase::Playing;
    if let Ok(mut lvis) = layer_q.single_mut() {
        *lvis = if playing {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !playing {
        return;
    }
    let (Ok((cam, cam_gtf)), Ok(win)) = (cam_q.single(), window_q.single()) else {
        return;
    };
    let win_w = win.width();
    let win_h = win.height();

    let mut motor_by_bay: [Option<(&GlobalTransform, &ParkableMotor)>; 6] = [None; 6];
    for (gtf, m) in &motors_q {
        if m.bay_idx < motor_by_bay.len() {
            motor_by_bay[m.bay_idx] = Some((gtf, m));
        }
    }

    for (bubble, mut root_node, mut vis) in &mut bubbles_q {
        let Some((gtf, m)) = motor_by_bay.get(bubble.bay_idx).copied().flatten() else {
            *vis = Visibility::Hidden;
            continue;
        };
        let show_cd = matches!(m.state, ParkState::WaitingToPark | ParkState::WaitingToExit)
            && !m.skipped_attendant;
        let show_sp = m.speech_timer > 0.0 && !m.speech.is_empty();
        if !show_cd && !show_sp {
            *vis = Visibility::Hidden;
            continue;
        }
        let anchor = gtf.translation() + Vec3::Y * if m.is_car { 2.05 } else { 2.25 };
        if anchor.distance(cam_gtf.translation()) > 24.0 {
            *vis = Visibility::Hidden;
            continue;
        }
        let Ok(vp) = cam.world_to_viewport(cam_gtf, anchor) else {
            *vis = Visibility::Hidden;
            continue;
        };
        if vp.x < -80.0 || vp.x > win_w + 80.0 || vp.y < -80.0 || vp.y > win_h + 80.0 {
            *vis = Visibility::Hidden;
            continue;
        }

        *vis = Visibility::Visible;
        root_node.left = Val::Px((vp.x - 124.0).clamp(4.0, (win_w - 252.0).max(4.0)));
        root_node.bottom = Val::Px((win_h - vp.y).clamp(8.0, (win_h - 60.0).max(8.0)));

        if let Ok((mut snode, mut sbg, mut sbd)) = box_q.get_mut(bubble.speech_box) {
            snode.display = if show_sp {
                Display::Flex
            } else {
                Display::None
            };
            if show_sp {
                if m.angry {
                    *sbg = BackgroundColor(Color::srgba(1.0, 0.94, 0.92, 0.97));
                    *sbd = BorderColor::all(C_RED);
                } else {
                    *sbg = BackgroundColor(Color::srgba(0.92, 1.0, 0.94, 0.97));
                    *sbd = BorderColor::all(C_GREEN);
                }
            }
        }
        if show_sp && let Ok((mut stxt, mut scol)) = text_q.get_mut(bubble.speech_text) {
            **stxt = format!("\"{}\"", m.speech);
            *scol = TextColor(if m.angry { C_INK_RED } else { C_INK });
        }

        if let Ok((mut cnode, _, mut cbd)) = box_q.get_mut(bubble.cd_box) {
            cnode.display = if show_cd {
                Display::Flex
            } else {
                Display::None
            };
            if show_cd {
                let frac = (m.countdown / m.max_countdown.max(1.0)).clamp(0.0, 1.0);
                let col = if frac > 0.50 {
                    C_GREEN
                } else if frac > 0.25 {
                    C_GOLD
                } else {
                    C_RED
                };
                *cbd = BorderColor::all(col);
            }
        }
        if show_cd {
            let max_cd = m.max_countdown.max(1.0);
            let frac = (m.countdown / max_cd).clamp(0.0, 1.0);
            let pct = frac * 100.0;
            let col = if frac > 0.50 {
                C_GREEN
            } else if frac > 0.25 {
                C_GOLD
            } else {
                C_RED
            };
            if let Ok((mut fnode, mut fbg, _)) = box_q.get_mut(bubble.cd_fill) {
                fnode.width = Val::Percent(pct);
                *fbg = BackgroundColor(col);
            }
            if let Ok((mut ctxt, mut ccol)) = text_q.get_mut(bubble.cd_text) {
                let tag = if m.state == ParkState::WaitingToExit {
                    if m.prepaid {
                        "Keluar (lunas)"
                    } else {
                        "Keluar"
                    }
                } else if m.is_car {
                    "Mobil masuk"
                } else {
                    "Motor masuk"
                };
                ctxt.set_if_neq(Text::new(format!(
                    "{tag} {:.0}s",
                    m.countdown.ceil().max(0.)
                )));
                *ccol = TextColor(col);
            }
        }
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
        t.set_if_neq(Text(obj.title));
    }
    if let Ok(mut t) = obj_hint_q.single_mut() {
        let mut hint = obj.hint;
        if let Some(chapter) = session.story_hint() {
            hint.push('\n');
            hint.push_str(&chapter);
        }
        t.set_if_neq(Text(hint));
    }
    if let Ok(mut t) = clock_q.single_mut() {
        t.set_if_neq(Text(format!(
            "Hari {}   {}",
            session.run.day + 1,
            session.clock_text().replace(':', ".")
        )));
    }
    if let Ok(mut t) = money_q.single_mut() {
        t.set_if_neq(Text(format!("Rp{}", fmt_rp(session.run.uang))));
    }
    if let Ok(mut t) = job_q.single_mut() {
        t.set_if_neq(Text(if session.wrong_way {
            "LAWAN ARAH · Kembali ke kiri".into()
        } else if session.driving_ambulans {
            format!(
                "{:.0} km/j · [G] Sirene {} · {} · {}",
                session.amb_speed.abs() * 3.6,
                if session.amb_siren { "ON" } else { "OFF" },
                session.active_district.profile().short,
                session.weather.label()
            )
        } else if session.driving_angkot {
            format!(
                "{:.0} km/j · BBM {:.0}% · {} penumpang",
                session.angkot_speed.abs() * 3.6,
                session.angkot_fuel,
                session.angkot_passengers
            )
        } else {
            format!(
                "{} (T{}) · {} · {} [F9]",
                session.job_name(),
                session.job_tier(),
                session.active_district.profile().name,
                session.weather.label()
            )
        }));
    }
    if let Ok(mut t) = fps_q.single_mut() {
        if std::env::var_os("INFO_LOKER_SHOW_FPS").is_some() {
            let fps = diagnostics
                .get(&FrameTimeDiagnosticsPlugin::FPS)
                .and_then(|d| d.smoothed())
                .unwrap_or(0.0);
            t.set_if_neq(Text(format!("[M] Peta · {fps:.0} FPS")));
        } else {
            t.set_if_neq(Text("[M] Peta · [Tab] HP".into()));
        }
    }
    let nearby = nearby_q.single().ok().and_then(|n| n.0.clone());
    if let (Ok(mut pvis), Ok(mut ptxt)) = (prompt_vis_q.single_mut(), prompt_text_q.single_mut()) {
        if let Some((kind, lbl, _)) = nearby {
            *pvis = Visibility::Visible;
            ptxt.set_if_neq(Text(match kind {
                Interact::Board => "[E] Cari pekerjaan lain (opsional)".into(),
                Interact::Home if session.is_parking_job() && session.can_sleep_now() => {
                    "[E] Tidur (rekap hari)  ·  [U] Cermin Kustom".into()
                }
                Interact::Home if session.shift_work_fraction() >= 1. => {
                    "[E] Tidur (rekap hari)  ·  [U] Cermin Kustom".into()
                }
                Interact::Home if session.shift_work_fraction() > 0. => {
                    "[E] Istirahat di kos  ·  [U] Cermin Kustom".into()
                }
                Interact::Home if session.clock_h < 18. => {
                    "Kos Putra  ·  [U] Cermin Kustom Karakter".into()
                }
                Interact::Home => "[E] Masuk kos & tidur  ·  [U] Cermin Kustom".into(),
                Interact::EnterAngkot => "[F] Naik angkot".into(),
                Interact::EnterAmbulans => "[F] Naik ambulans".into(),
                _ => format!("[E] {lbl}"),
            }));
        } else {
            *pvis = Visibility::Hidden;
        }
    }
    if let Ok(mut t) = toast_q.single_mut() {
        t.set_if_neq(Text(session.toast.clone()));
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
                "Perush   : {comp} ({rec})\nSumber   : {stamp}\nUpah/hari: Rp {}\nShift    : 07:00 - 20:00\nPeluang  : {:.0}%\nSyarat   : {reqs}\nLokasi   : {wp} ({dist:.0} m)\nDompetmu : Rp {} | Utang: Rp {}",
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
                **t = format!("TANDA BAHAYA\n{hint}");
                *c = TextColor(Color::srgb(1.0, 0.68, 0.66));
            }
        } else {
            if let Ok((mut bg, mut bd)) = warn_box_q.single_mut() {
                *bg = BackgroundColor(Color::srgba(0.24, 0.76, 0.45, 0.14));
                *bd = BorderColor::all(C_GREEN);
            }
            if let Ok((mut t, mut c)) = warn_txt_q.single_mut() {
                **t = "Cek chat dan lokasi sebelum memutuskan.".into();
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

fn opening_captions(t: f32) -> (&'static str, &'static str) {
    if t < 3.5 {
        (
            "OPENING  ·  KOTA GEMAH RIPAH  ·  07.00",
            "Satu kota. Ribuan mimpi. Sedikit loker yang jujur.",
        )
    } else if t < 7.0 {
        (
            "KOS PUTRA  &  WARUNG BU SARI",
            "Mulai dari nol. Jaga motor, tahan lapar, cari jalan naik.",
        )
    } else if t < 10.5 {
        (
            "PARKIRAN KOPDUS  ·  MERAH BURGUNDI",
            "Jangan cuekin pelanggan... atau pulang tanpa bayar.",
        )
    } else {
        ("INFO LOKER", "Hidup itu keras. Untung ada info loker.")
    }
}

pub fn update_opening_ui(
    session: Res<GameSession>,
    mut shot_q: Query<&mut Text, (With<OpeningShotText>, Without<OpeningSubText>)>,
    mut sub_q: Query<&mut Text, (With<OpeningSubText>, Without<OpeningShotText>)>,
    mut bar_q: Query<&mut Node, With<OpeningBarFill>>,
) {
    if session.phase != GamePhase::Opening {
        return;
    }
    let (shot, sub) = opening_captions(session.opening_time);
    if let Ok(mut t) = shot_q.single_mut() {
        **t = shot.into();
    }
    if let Ok(mut t) = sub_q.single_mut() {
        **t = sub.into();
    }
    if let Ok(mut n) = bar_q.single_mut() {
        let pct = (session.opening_time / crate::state::OPENING_DURATION).clamp(0.0, 1.0) * 100.0;
        n.width = Val::Percent(pct);
    }
}

pub fn rebuild_modal_ui(
    mut commands: Commands,
    session: Res<GameSession>,
    fonts: Res<UiFonts>,
    map_tex: Res<UiMapTex>,
    mut cache: ResMut<UiCache>,
    mut modal_q: Query<(Entity, &mut Visibility, Option<&Children>), With<ModalHost>>,
    mut bg_q: Query<&mut BackgroundColor, With<ModalHost>>,
) {
    let rev = (session.selected_bg_idx as u64)
        ^ ((session.save_slot as u64) << 56)
        ^ ((session.confirm_overwrite as u64) << 58)
        ^ ((session.save_failed as u64) << 59)
        ^ ((session.has_saved_run as u64) << 60)
        ^ ((session.chatted_ids.len() as u64) << 19)
        ^ ((session.checked_addr_ids.len() as u64) << 22)
        ^ ((session.board_refreshes_left as u64) << 4)
        ^ ((session.listings.len() as u64) << 8)
        ^ ((session.parked_today as u64) << 12)
        ^ ((session.angkot_stops_today as u64) << 14)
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
        ^ ((session.housing_tier as u64) << 1)
        ^ ((session.vehicle_tier as u64) << 6)
        ^ ((session.outfit_mask as u64) << 11)
        ^ ((session.active_outfit as u64) << 21)
        ^ ((session.shop_page as u64) << 28)
        ^ ((session.achievements.len() as u64) << 41)
        ^ ((session.claimed_achievements.len() as u64) << 55)
        ^ ((session.total_parked_all as u64) << 46)
        ^ ((session.buku_nasib.unlocked_endings.len() as u64) << 40)
        ^ (((session.settings.bgm_volume * 100.0).round() as u64) << 3)
        ^ (((session.settings.sfx_volume * 100.0).round() as u64) << 10)
        ^ (((session.settings.mouse_sens * 100.0).round() as u64) << 26)
        ^ (if session.settings.muted { 1 << 61 } else { 0 })
        ^ (if session.settings.fullscreen {
            1 << 62
        } else {
            0
        })
        ^ ((session.roulette_shown as u64) << 33)
        ^ (if session.roulette_settled { 1 << 39 } else { 0 })
        ^ ((session.help_return as u64) << 47)
        ^ ((session.settings_return as u64) << 54)
        ^ ((session.active_district as u64 + 1).wrapping_mul(0x517c_c1b7_2722_0a95));

    if cache.last_phase == Some(session.phase) && cache.last_revision == rev {
        return;
    }
    cache.last_phase = Some(session.phase);
    cache.last_revision = rev;

    let Ok((host, mut host_vis, children)) = modal_q.single_mut() else {
        return;
    };
    *host_vis = if session.phase == GamePhase::CharCreator {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    if let Some(ch) = children {
        for entity in ch.iter() {
            commands.entity(entity).despawn();
        }
    }
    if let Ok(mut bg) = bg_q.single_mut() {
        *bg = match session.phase {
            GamePhase::Playing
            | GamePhase::Sleeping
            | GamePhase::CharCreator
            | GamePhase::Jakarta
            | GamePhase::Opening
            | GamePhase::Menu => BackgroundColor(Color::NONE),
            GamePhase::Pause | GamePhase::Settings => {
                BackgroundColor(Color::srgba(0.03, 0.05, 0.07, 0.54))
            }
            GamePhase::Board => BackgroundColor(Color::srgba(0.05, 0.03, 0.01, 0.52)),
            GamePhase::Phone => BackgroundColor(Color::NONE),
            _ => BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.56)),
        };
    }

    commands
        .entity(host)
        .with_children(|root| match session.phase {
            GamePhase::Playing | GamePhase::Sleeping | GamePhase::CharCreator => {}
            GamePhase::Opening => build_opening_overlay(root, &session, &fonts),
            GamePhase::Roulette => build_roulette_card(root, &session, &fonts),
            GamePhase::Settings => build_settings_card(root, &session, &fonts),
            GamePhase::Jakarta => {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(20.),
                        left: Val::Px(20.),
                        padding: UiRect::all(Val::Px(15.)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.),
                        border_radius: BorderRadius::all(Val::Px(12.)),
                        ..default()
                    },
                    BackgroundColor(C_BG_CARD),
                ))
                .with_children(|c| {
                    c.spawn((
                        Text::new("SIMPANG KEMAKMURAN  ·  LATIHAN ANGKOT"),
                        tf(&fonts.bold, 13.),
                        TextColor(C_GOLD),
                    ));
                    c.spawn((
                        Text::new("Jl. Raya Kemakmuran  ·  Koridor Layang"),
                        tf(&fonts.bold, 17.),
                        TextColor(C_TEXT),
                    ));
                    c.spawn((
                        crate::jakarta::TripText,
                        Text::new(""),
                        tf(&fonts.body, 14.),
                        TextColor(C_TEXT),
                    ));
                    c.spawn((
                        Text::new("[W/S] maju/mundur   [A/D] geser   [Spasi] rem"),
                        tf(&fonts.body, 12.),
                        TextColor(C_GOLD),
                    ));
                    c.spawn((
                        Text::new("[R] ulang    [Esc] kembali   ·   Progres karier dijeda"),
                        tf(&fonts.body, 12.),
                        TextColor(C_TEXT),
                    ));
                });
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(12.),
                        right: Val::Px(14.),
                        padding: UiRect::all(Val::Px(6.)),
                        ..default()
                    },
                    BackgroundColor(C_BG_CARD),
                    Text::new(
                        "© OpenStreetMap contributors  ·  ODbL 1.0  ·  openstreetmap.org/copyright",
                    ),
                    tf(&fonts.body, 10.5),
                    TextColor(C_TEXT),
                ));
            }
            GamePhase::Menu => build_menu_card(root, &session, &fonts),
            GamePhase::Pause => build_pause_card(root, &session, &fonts),
            GamePhase::Help => build_help_card(root, &fonts, &session),
            GamePhase::Board => build_corkboard_card(root, &session, &fonts),
            GamePhase::Phone => build_phone_card(root, &session, &fonts),
            GamePhase::Map => build_big_map_card(
                root,
                &session,
                &fonts,
                &map_tex.full[session.active_district as usize],
            ),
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

fn build_pause_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    root.spawn((
        Node {
            width: Val::Px(420.0),
            padding: UiRect::all(Val::Px(24.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            row_gap: Val::Px(12.0),
            border: UiRect::all(Val::Px(2.5)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.14, 0.12, 0.96)),
        BorderColor::all(C_GOLD),
    ))
    .with_children(|c| {
        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|hdr| {
            hdr.spawn((Text::new("JEDA"), tf(&fonts.bold, 28.0), TextColor(C_GOLD)));
            hdr.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    border: UiRect::all(Val::Px(1.2)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.98, 0.80, 0.22, 0.16)),
                BorderColor::all(C_GOLD),
                children![(
                    Text::new(format!(
                        "Hari {} · {}",
                        session.run.day + 1,
                        session.clock_text().replace(':', ".")
                    )),
                    tf(&fonts.bold, 11.5),
                    TextColor(Color::srgb(1.0, 0.95, 0.82))
                )],
            ));
        });

        // Ringkasan progres singkat
        c.spawn((
            Node {
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.2)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.05)),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.14)),
        ))
        .with_children(|st| {
            st.spawn((
                Text::new(format!("{} (T{})", session.job_name(), session.job_tier())),
                tf(&fonts.bold, 13.5),
                TextColor(C_TEXT),
            ));
            st.spawn((
                Text::new(format!(
                    "Dompet: Rp {}   ·   Utang: Rp {}",
                    fmt_rp(session.run.uang),
                    fmt_rp(session.run.utang)
                )),
                tf(&fonts.typewriter, 11.5),
                TextColor(C_GOLD),
            ));
            st.spawn((
                Text::new(format!(
                    "Parkir: {} kendaraan   ·   Angkot: {} halte   ·   Slot {}",
                    session.parked_today,
                    session.angkot_stops_today,
                    session.save_slot + 1
                )),
                tf(&fonts.body, 11.0),
                TextColor(C_MUTED),
            ));
        });

        // Tombol vertikal rapi
        for (label, bg, fg, act) in [
            (
                "LANJUTKAN BERMAIN [Esc]",
                C_GREEN,
                Color::WHITE,
                UiAction::SetPhase(GamePhase::Playing),
            ),
            (
                "Simpan Progres [F5]",
                C_BLUE,
                Color::WHITE,
                UiAction::SaveNow,
            ),
            (
                "Buka Peta Kota [M]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::SetPhase(GamePhase::Map),
            ),
            (
                "Panduan Kontrol [H]",
                C_BG_SOFT,
                C_TEXT,
                UiAction::OpenHowTo,
            ),
            ("Pengaturan [O]", C_BG_SOFT, C_TEXT, UiAction::OpenSettings),
            (
                "Ruang Gaya [U]",
                Color::srgba(0.24, 0.34, 0.48, 0.96),
                C_GOLD,
                UiAction::OpenCreator(crate::creator::CreatorReturn::Playing),
            ),
            (
                "Kembali ke Menu Utama",
                Color::srgba(0.66, 0.22, 0.20, 0.92),
                Color::WHITE,
                UiAction::SetPhase(GamePhase::Menu),
            ),
        ] {
            c.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(bg),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.22)),
                observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| q.0.push(act)),
                children![(Text::new(label), tf(&fonts.bold, 13.0), TextColor(fg))],
            ));
        }
    });
}

fn build_opening_overlay(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let (shot, sub) = opening_captions(session.opening_time);
    let pct = (session.opening_time / crate::state::OPENING_DURATION).clamp(0.0, 1.0) * 100.0;

    // Bar sinematik atas (widescreen letterbox)
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            height: Val::Px(62.0),
            padding: UiRect::axes(Val::Px(28.0), Val::Px(0.0)),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.05, 0.05, 0.86)),
    ))
    .with_children(|top| {
        top.spawn((
            OpeningShotText,
            Text::new(shot),
            tf(&fonts.bold, 12.5),
            TextColor(C_GOLD),
        ));
        top.spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.98, 0.80, 0.22, 0.16)),
            BorderColor::all(C_GOLD),
            observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                q.0.push(UiAction::SkipOpening)
            }),
            children![(
                Text::new("Lewati Intro [Esc]"),
                tf(&fonts.bold, 12.0),
                TextColor(C_GOLD)
            )],
        ));
    });

    // Bar sinematik bawah + narasi + progress bar emas
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            height: Val::Px(92.0),
            padding: UiRect::axes(Val::Px(32.0), Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(10.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.05, 0.05, 0.86)),
    ))
    .with_children(|bot| {
        bot.spawn((
            OpeningSubText,
            Text::new(sub),
            tf(&fonts.hand, 23.0),
            TextColor(Color::srgb(1.0, 0.96, 0.86)),
        ));
        bot.spawn((
            Node {
                width: Val::Px(460.0),
                height: Val::Px(4.0),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.18)),
            children![(
                OpeningBarFill,
                Node {
                    width: Val::Percent(pct),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    ..default()
                },
                BackgroundColor(C_GOLD)
            )],
        ));
    });
}

fn spawn_setting_row(
    parent: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    label: &str,
    value_text: String,
    pct: f32,
    dec: UiAction,
    inc: UiAction,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.2)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.05)),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.14)),
        ))
        .with_children(|box_col| {
            box_col
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((Text::new(label), tf(&fonts.bold, 12.5), TextColor(C_TEXT)));
                    hdr.spawn((
                        Text::new(value_text),
                        tf(&fonts.typewriter, 12.5),
                        TextColor(C_GOLD),
                    ));
                });
            box_col
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|ctrl| {
                    spawn_action_button(ctrl, fonts, " - ", C_BG_SOFT, C_TEXT, dec);
                    ctrl.spawn((
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(9.0),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                        children![(
                            Node {
                                width: Val::Percent(pct.clamp(0.0, 100.0)),
                                height: Val::Percent(100.0),
                                border_radius: BorderRadius::all(Val::Px(99.0)),
                                ..default()
                            },
                            BackgroundColor(C_GOLD)
                        )],
                    ));
                    spawn_action_button(ctrl, fonts, " + ", C_BG_SOFT, C_TEXT, inc);
                });
        });
}

fn build_roulette_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let idx = session.roulette_shown % crate::state::FATE_CARDS.len();
    let card = crate::state::FATE_CARDS[idx];
    let rarity_col = match card.rarity {
        "HOKI" => C_GOLD,
        "LANGKA" => Color::srgb(0.76, 0.48, 0.98),
        "BIASA" => C_BLUE,
        _ => C_GREEN,
    };

    root.spawn((
        Node {
            width: Val::Px(640.0),
            padding: UiRect::all(Val::Px(26.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(13.0),
            border: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(22.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.12, 0.11, 0.96)),
        BorderColor::all(if session.roulette_settled {
            rarity_col
        } else {
            C_GOLD
        }),
    ))
    .with_children(|c| {
        c.spawn((
            Text::new(if session.roulette_settled {
                "TAKDIRMU SUDAH DITENTUKAN!"
            } else {
                "MEMUTAR RODA TAKDIR NASIB..."
            }),
            tf(&fonts.bold, 13.0),
            TextColor(C_GOLD),
        ));

        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|dots| {
            for i in 0..crate::state::FATE_CARDS.len() {
                let active = i == idx;
                dots.spawn((
                    Node {
                        width: Val::Px(if active { 46.0 } else { 18.0 }),
                        height: Val::Px(10.0),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        border: UiRect::all(Val::Px(if active { 2.0 } else { 0.0 })),
                        ..default()
                    },
                    BackgroundColor(if active {
                        rarity_col
                    } else {
                        Color::srgba(1.0, 1.0, 1.0, 0.18)
                    }),
                    BorderColor::all(Color::WHITE),
                ));
            }
        });

        c.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(2.5)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.11, 0.18, 0.17, 0.96)),
            BorderColor::all(rarity_col),
        ))
        .with_children(|f| {
            f.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(rarity_col),
                    children![(
                        Text::new(card.rarity),
                        tf(&fonts.bold, 10.5),
                        TextColor(C_INK)
                    )],
                ));
                hdr.spawn((
                    Text::new(format!(
                        "{:02}:{:02} · {}",
                        card.clock_h.floor() as u32,
                        (card.clock_h.fract() * 60.0) as u32,
                        card.district
                    )),
                    tf(&fonts.bold, 11.5),
                    TextColor(C_HOME),
                ));
            });
            f.spawn((
                Text::new(card.title),
                tf(&fonts.bold, 30.0),
                TextColor(C_TEXT),
            ));
            f.spawn((
                Text::new(format!("Suasana: {}", card.crowd_vibe)),
                tf(&fonts.body, 12.5),
                TextColor(Color::srgb(0.86, 0.94, 0.90)),
            ));
            f.spawn((
                Text::new(format!("\"{}\"", card.twist)),
                tf(&fonts.hand, 20.0),
                TextColor(C_GOLD),
            ));
            f.spawn((
                Text::new(format!(
                    "Modal: Rp {}   ·   Utang: Rp {}   ·   Ijazah: {}",
                    fmt_rp(card.uang),
                    fmt_rp(card.utang),
                    if card.ijazah { "Ada" } else { "Tidak" }
                )),
                tf(&fonts.typewriter, 12.0),
                TextColor(C_TEXT),
            ));
        });

        c.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|btns| {
            if session.roulette_settled {
                spawn_action_button(
                    btns,
                    fonts,
                    "GAS MULAI! [Enter]",
                    C_GREEN,
                    Color::WHITE,
                    UiAction::ConfirmFate,
                );
            } else {
                spawn_action_button(
                    btns,
                    fonts,
                    "Hentikan Sekarang [Spasi]",
                    C_ORANGE,
                    Color::WHITE,
                    UiAction::ConfirmFate,
                );
            }
            spawn_action_button(
                btns,
                fonts,
                "Kembali [Esc]",
                C_BG_SOFT,
                C_MUTED,
                UiAction::SetPhase(GamePhase::Menu),
            );
        });
    });
}

fn build_settings_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let s = &session.settings;
    root.spawn((
        Node {
            width: Val::Px(490.0),
            padding: UiRect::all(Val::Px(24.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(11.0),
            border: UiRect::all(Val::Px(2.5)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.06, 0.14, 0.12, 0.96)),
        BorderColor::all(C_GOLD),
    ))
    .with_children(|c| {
        c.spawn((
            Text::new("PENGATURAN"),
            tf(&fonts.bold, 26.0),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new("Perubahan langsung aktif & tersimpan otomatis."),
            tf(&fonts.body, 11.5),
            TextColor(C_MUTED),
        ));
        spawn_setting_row(
            c,
            fonts,
            "Musik Latar (BGM)",
            format!("{:.0}%", s.bgm_volume * 100.0),
            s.bgm_volume * 100.0,
            UiAction::AdjBgm(-1),
            UiAction::AdjBgm(1),
        );
        spawn_setting_row(
            c,
            fonts,
            "Efek Suara (SFX)",
            format!("{:.0}%", s.sfx_volume * 100.0),
            s.sfx_volume * 100.0,
            UiAction::AdjSfx(-1),
            UiAction::AdjSfx(1),
        );
        spawn_setting_row(
            c,
            fonts,
            "Sensitivitas Mouse",
            format!("{:.1}x", s.mouse_sens),
            ((s.mouse_sens - 0.5) / 1.5) * 100.0,
            UiAction::AdjSens(-1),
            UiAction::AdjSens(1),
        );
        c.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Button,
                Node {
                    flex_grow: 1.0,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(if s.muted { C_RED } else { C_GREEN }),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                    q.0.push(UiAction::ToggleMute)
                }),
                children![(
                    Text::new(if s.muted {
                        "Audio: BISU [M]"
                    } else {
                        "Audio: AKTIF [M]"
                    }),
                    tf(&fonts.bold, 12.0),
                    TextColor(Color::WHITE)
                )],
            ));
            row.spawn((
                Button,
                Node {
                    flex_grow: 1.0,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(if s.fullscreen { C_BLUE } else { C_BG_SOFT }),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                    q.0.push(UiAction::ToggleFullscreen)
                }),
                children![(
                    Text::new(if s.fullscreen {
                        "Layar: Penuh"
                    } else {
                        "Layar: Jendela"
                    }),
                    tf(&fonts.bold, 12.0),
                    TextColor(Color::WHITE)
                )],
            ));
        });
        c.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|bot| {
            spawn_action_button(
                bot,
                fonts,
                "Reset Default",
                C_BG_SOFT,
                C_MUTED,
                UiAction::ResetSettings,
            );
            spawn_action_button(
                bot,
                fonts,
                "Kembali [Esc]",
                C_ORANGE,
                Color::WHITE,
                UiAction::CloseSettings,
            );
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_menu_btn(
    parent: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    label: &str,
    bg: Color,
    fg: Color,
    _border: Color,
    action: UiAction,
    size: f32,
) {
    parent.spawn((
        Button,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect {
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                top: Val::Px(9.5),
                bottom: Val::Px(9.5),
            },
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect {
                top: Val::Px(1.5),
                left: Val::Px(1.5),
                right: Val::Px(1.5),
                bottom: Val::Px(4.5),
            },
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        button_fx(bg, 4.5),
        observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| q.0.push(action)),
        children![(Text::new(label), tf(&fonts.bold, size), TextColor(fg))],
    ));
}

fn build_menu_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    // Panel editorial kiri ramping (390px) -> ~70% sisi kanan kota 3D terbuka penuh & hidup!
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Px(392.0),
            padding: UiRect {
                left: Val::Px(30.0),
                right: Val::Px(26.0),
                top: Val::Px(32.0),
                bottom: Val::Px(22.0),
            },
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::right(Val::Px(2.5)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.12, 0.10, 0.91)),
        BorderColor::all(C_GOLD),
    ))
    .with_children(|panel| {
        // Bagian atas: badge, judul besar, tagline
        panel
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    Node {
                        align_self: AlignSelf::FlexStart,
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        border: UiRect::all(Val::Px(1.2)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.98, 0.80, 0.22, 0.18)),
                    BorderColor::all(C_GOLD),
                    children![(
                        Text::new("KOTA GEMAH RIPAH"),
                        tf(&fonts.bold, 10.5),
                        TextColor(C_GOLD)
                    )],
                ));
                top.spawn((
                    Text::new("INFO LOKER"),
                    tf(&fonts.bold, 50.0),
                    TextColor(Color::srgb(1.0, 0.97, 0.90)),
                ));
                top.spawn((
                    Node {
                        width: Val::Px(64.0),
                        height: Val::Px(3.5),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(C_GOLD),
                ));
                top.spawn((
                    Text::new("\"Hidup itu keras. Untung ada info loker.\""),
                    tf(&fonts.hand, 19.0),
                    TextColor(C_GOLD),
                ));
            });

        // Bagian tengah: tombol utama & pemilih latar belakang ringkas
        panel
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|mid| {
                if session.has_saved_run {
                    spawn_menu_btn(
                        mid,
                        fonts,
                        "LANJUTKAN SAVE  [C]",
                        C_GREEN,
                        Color::WHITE,
                        Color::srgba(1.0, 1.0, 1.0, 0.26),
                        UiAction::ContinueSave,
                        14.0,
                    );
                }
                spawn_menu_btn(
                    mid,
                    fonts,
                    if session.confirm_overwrite {
                        "TIMPA & PUTAR NASIB!"
                    } else {
                        "PUTAR NASIB (GACHA)!"
                    },
                    if session.confirm_overwrite {
                        C_RED
                    } else {
                        C_ORANGE
                    },
                    Color::WHITE,
                    Color::srgba(1.0, 1.0, 1.0, 0.28),
                    UiAction::StartRoulette,
                    14.0,
                );
                mid.spawn((
                    Text::new("Atau tekan [Enter] untuk langsung mulai profil terpilih."),
                    tf(&fonts.body, 9.5),
                    TextColor(C_MUTED),
                ));

                // Pemilih profil ringkas 3 chip
                mid.spawn((
                    Text::new("PILIH LATAR BELAKANG [1-3]"),
                    tf(&fonts.bold, 9.5),
                    TextColor(C_MUTED),
                    Node {
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    },
                ));
                mid.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|row| {
                    for (i, short) in ["Perantau", "SMK", "PHK"].iter().enumerate() {
                        let sel = i == session.selected_bg_idx;
                        let chip_bg = if sel {
                            Color::srgba(0.62, 0.46, 0.12, 0.92)
                        } else {
                            C_BG_SOFT
                        };
                        row.spawn((
                            Button,
                            Node {
                                flex_grow: 1.0,
                                padding: UiRect::axes(Val::Px(6.0), Val::Px(7.0)),
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    top: Val::Px(1.2),
                                    left: Val::Px(1.2),
                                    right: Val::Px(1.2),
                                    bottom: Val::Px(3.5),
                                },
                                border_radius: BorderRadius::all(Val::Px(9.0)),
                                ..default()
                            },
                            button_fx(chip_bg, 3.5),
                            observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                q.0.push(UiAction::SelectBg(i))
                            }),
                            children![(
                                Text::new(format!("[{}] {short}", i + 1)),
                                tf(&fonts.bold, 11.0),
                                TextColor(if sel {
                                    Color::srgb(1.0, 0.96, 0.80)
                                } else {
                                    C_TEXT
                                })
                            )],
                        ));
                    }
                });
                let bg = &session.content.backgrounds()
                    [session.selected_bg_idx % session.content.backgrounds().len()];
                mid.spawn((
                    Text::new(format!(
                        "{} · Modal Rp{} · Utang Rp{} · Ijazah: {}",
                        bg.nama,
                        fmt_rp(bg.uang),
                        fmt_rp(bg.utang),
                        if bg.ijazah { "Ada" } else { "Tidak" }
                    )),
                    tf(&fonts.body, 10.5),
                    TextColor(Color::srgb(0.86, 0.92, 0.88)),
                ));

                // Navigasi fitur penting: Cara Bermain, Pengaturan, Putar Intro
                mid.spawn(Node {
                    height: Val::Px(4.0),
                    ..default()
                });
                spawn_menu_btn(
                    mid,
                    fonts,
                    "Ruang Gaya  [U]",
                    Color::srgba(0.20, 0.30, 0.44, 0.94),
                    C_GOLD,
                    Color::srgba(0.98, 0.80, 0.22, 0.45),
                    UiAction::OpenCreator(crate::creator::CreatorReturn::Menu),
                    12.5,
                );
                spawn_menu_btn(
                    mid,
                    fonts,
                    "Cara Bermain  [H]",
                    Color::srgba(0.16, 0.30, 0.25, 0.92),
                    C_TEXT,
                    Color::srgba(0.98, 0.80, 0.22, 0.35),
                    UiAction::OpenHowTo,
                    12.5,
                );
                mid.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Button,
                        Node {
                            flex_grow: 1.0,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(8.5)),
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                top: Val::Px(1.2),
                                left: Val::Px(1.2),
                                right: Val::Px(1.2),
                                bottom: Val::Px(3.5),
                            },
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            ..default()
                        },
                        button_fx(C_BG_SOFT, 3.5),
                        observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                            q.0.push(UiAction::OpenSettings)
                        }),
                        children![(
                            Text::new("Pengaturan [O]"),
                            tf(&fonts.bold, 11.5),
                            TextColor(C_TEXT)
                        )],
                    ));
                    row.spawn((
                        Button,
                        Node {
                            flex_grow: 1.0,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(8.5)),
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                top: Val::Px(1.2),
                                left: Val::Px(1.2),
                                right: Val::Px(1.2),
                                bottom: Val::Px(3.5),
                            },
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            ..default()
                        },
                        button_fx(C_BG_SOFT, 3.5),
                        observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                            q.0.push(UiAction::PlayOpening)
                        }),
                        children![(
                            Text::new("Putar Intro [I]"),
                            tf(&fonts.bold, 11.5),
                            TextColor(C_GOLD)
                        )],
                    ));
                });
            });

        // Bagian bawah: slot save + Buku Nasib + Kredit
        panel
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|bot| {
                let status = if session.has_saved_run {
                    "Terisi"
                } else {
                    "Kosong"
                };
                bot.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|r| {
                    r.spawn((
                        Button,
                        Node {
                            flex_grow: 1.3,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                top: Val::Px(1.2),
                                left: Val::Px(1.2),
                                right: Val::Px(1.2),
                                bottom: Val::Px(3.5),
                            },
                            border_radius: BorderRadius::all(Val::Px(9.0)),
                            ..default()
                        },
                        button_fx(Color::srgba(0.16, 0.36, 0.56, 0.94), 3.5),
                        observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                            q.0.push(UiAction::NextSlot)
                        }),
                        children![(
                            Text::new(format!("[V] Slot {} · {status}", session.save_slot + 1)),
                            tf(&fonts.bold, 11.0),
                            TextColor(Color::WHITE)
                        )],
                    ));
                    r.spawn((
                        Button,
                        Node {
                            flex_grow: 1.0,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                top: Val::Px(1.2),
                                left: Val::Px(1.2),
                                right: Val::Px(1.2),
                                bottom: Val::Px(3.5),
                            },
                            border_radius: BorderRadius::all(Val::Px(9.0)),
                            ..default()
                        },
                        button_fx(C_BG_SOFT, 3.5),
                        observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                            q.0.push(UiAction::SetPhase(GamePhase::BukuNasib))
                        }),
                        children![(
                            Text::new("Buku Nasib"),
                            tf(&fonts.bold, 11.0),
                            TextColor(C_TEXT)
                        )],
                    ));
                    r.spawn((
                        Button,
                        Node {
                            flex_grow: 0.8,
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(7.0)),
                            justify_content: JustifyContent::Center,
                            border: UiRect {
                                top: Val::Px(1.2),
                                left: Val::Px(1.2),
                                right: Val::Px(1.2),
                                bottom: Val::Px(3.5),
                            },
                            border_radius: BorderRadius::all(Val::Px(9.0)),
                            ..default()
                        },
                        button_fx(C_BG_SOFT, 3.5),
                        observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                            q.0.push(UiAction::SetPhase(GamePhase::Credits))
                        }),
                        children![(
                            Text::new("Kredit"),
                            tf(&fonts.bold, 11.0),
                            TextColor(C_MUTED)
                        )],
                    ));
                });
                let note = if session.confirm_overwrite {
                    "Slot sudah terisi! [Enter] Timpa atau [Esc] Batal."
                } else if session.save_failed {
                    "Gagal membaca/menulis save. Cek folder atau ganti slot."
                } else if session.settings.muted {
                    "Audio dibisukan · Buka Pengaturan [O] untuk menyalakan."
                } else {
                    "[F10] Jelajah Indonesia  ·  Peta OSM dan medan 3D"
                };
                bot.spawn((Text::new(note), tf(&fonts.body, 10.5), TextColor(C_GOLD)));
            });
    });
}

fn spawn_key_chip(parent: &mut ChildSpawnerCommands, fonts: &UiFonts, key: &str, desc: &str) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(9.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    min_width: Val::Px(64.0),
                    padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.18, 0.24, 0.22)),
                BorderColor::all(C_GOLD),
                children![(Text::new(key), tf(&fonts.bold, 10.5), TextColor(C_GOLD))],
            ));
            row.spawn((Text::new(desc), tf(&fonts.body, 11.0), TextColor(C_TEXT)));
        });
}

fn build_help_card(root: &mut ChildSpawnerCommands, fonts: &UiFonts, session: &GameSession) {
    let from_menu = session.help_return == GamePhase::Menu;
    root.spawn((
        Node {
            width: Val::Percent(92.0),
            max_width: Val::Px(880.0),
            padding: UiRect::all(Val::Px(22.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(12.0),
            border: UiRect::all(Val::Px(2.5)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.06, 0.14, 0.12, 0.96)),
        BorderColor::all(C_GOLD),
    ))
    .with_children(|c| {
        c.spawn((
            Text::new("CARA BERMAIN  ·  KOTA GEMAH RIPAH"),
            tf(&fonts.bold, 21.0),
            TextColor(C_GOLD),
        ));
        c.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(14.0),
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_children(|cols| {
            // Kolom kiri: alur 1 hari
            cols.spawn(Node {
                flex_grow: 1.25,
                flex_basis: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Text::new("ALUR SATU HARI"),
                    tf(&fonts.bold, 11.0),
                    TextColor(C_HOME),
                ));
                for (col, title, desc) in [
                    (
                        C_GOLD,
                        "1. Cek pekerjaanmu",
                        "Kamu sudah punya pekerjaan. Baca target di kiri atas, ikuti panah kuning atau tekan [M] untuk melihat rute.",
                    ),
                    (
                        C_ORANGE,
                        "2. Tuntaskan satu shift",
                        "Layani 3 kendaraan [E], layani 3 halte, antar 1 pasien, atau inspeksi kantor tambang [E]. Saat menyetir, berhenti di kotak kuning dan tunggu penumpang.",
                    ),
                    (
                        C_BLUE,
                        "3. Cek Loker & Hindari Scam",
                        "Baca Papan Info Loker [E]: Chat perekrut [C], Cek alamat [I], Lapor palsu [Q], baru Lamar [Enter]. Jauhi pinjol DanaKilat bila tidak kepepet (HP retak saat utang!).",
                    ),
                    (
                        C_HOME,
                        "4. Pulang dan ikuti cerita Dini",
                        "Di Kopdus, pilih [Y] untuk lanjut jaga. [T] bantu warga (+Rp12.000) atau tidur di kos [E]. Setelah shift pertama, pilih cara membantu Dini.",
                    ),
                ] {
                    left.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(9.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(C_BG_SOFT),
                        BorderColor::all(col),
                        children![
                            (Text::new(title), tf(&fonts.bold, 12.0), TextColor(col)),
                            (Text::new(desc), tf(&fonts.body, 11.0), TextColor(C_TEXT)),
                        ],
                    ));
                }
            });

            // Kolom kanan: keycap kontrol lengkap
            cols.spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.04)),
                BorderColor::all(Color::srgba(0.98, 0.80, 0.22, 0.35)),
            ))
            .with_children(|right| {
                right.spawn((
                    Text::new("KONTROL KEYBOARD & MOUSE"),
                    tf(&fonts.bold, 11.0),
                    TextColor(C_GOLD),
                ));
                for (k, d) in [
                    ("WASD", "Jalan / setir angkot & ambulans"),
                    ("Mouse", "Lihat sekitar & scroll zoom kamera"),
                    ("Shift", "Lari cepat (+15% dgn Sepatu Kerja)"),
                    ("E", "Interaksi: Parkir, Loker, Warung, Kos"),
                    ("F / G", "Naik atau turun / sirene ambulans"),
                    ("R / Spasi", "Tahan R bantu setir / Spasi rem"),
                    ("Tab", "Buka HP SakuWarga (Status/Chat/Toko)"),
                    ("M", "Peta kota & koridor Simpang Kemakmuran"),
                    ("O", "Pengaturan audio, sensitivitas, layar"),
                    ("F5 / F8", "Simpan progres / ganti detail grafis"),
                    ("Esc", "Menu Jeda / kembali"),
                ] {
                    spawn_key_chip(right, fonts, k, d);
                }
            });
        });

        c.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexEnd,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|bot| {
            spawn_action_button(
                bot,
                fonts,
                if from_menu {
                    "Kembali ke Menu [Esc]"
                } else {
                    "LANJUT [Enter]"
                },
                C_ORANGE,
                Color::WHITE,
                UiAction::CloseHelp,
            );
        });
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
                        "Jeli: {} · [R] sisa {} · Pilih [1-4/Panah] · Lamar [Enter] · Tutup [Esc]",
                        session.run.skill(Skill::Jeli),
                        session.board_refreshes_left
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
                    if session.listings.is_empty() {
                        cork.spawn((
                            Text::new(
                                "Brosur habis. Tekan [R] jika masih ada jatah atau kembali besok.",
                            ),
                            tf(&fonts.bold, 14.0),
                            TextColor(C_INK),
                        ));
                    }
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
                                Text::new(format!("Upah: Rp {}/hari", fmt_rp(l.advertised_wage))),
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

fn build_big_map_card(
    root: &mut ChildSpawnerCommands,
    session: &GameSession,
    fonts: &UiFonts,
    map_tex: &Handle<Image>,
) {
    root.spawn((
        Node {
            width: Val::Percent(92.0),
            max_width: Val::Px(710.0),
            padding: UiRect::all(Val::Px(22.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(12.0),
            border: UiRect::all(Val::Px(2.5)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.14, 0.12, 0.96)),
        BorderColor::all(C_GOLD),
    ))
    .with_children(|c| {
        c.spawn((
            Text::new(format!(
                "{}  ·  KOTA GEMAH RIPAH  ·  ({:.0}, {:.0})",
                session.active_district.profile().name.to_uppercase(),
                session.player_pos.x,
                session.player_pos.y
            )),
            tf(&fonts.bold, 17.5),
            TextColor(C_GOLD),
        ));
        c.spawn((
            Text::new("[F10] Jelajah Indonesia  ·  Distrik lokal fiktif  ·  Koridor TB Simatupang & atlas © OpenStreetMap contributors (ODbL 1.0)"),
            tf(&fonts.body, 10.5),
            TextColor(Color::srgb(0.70, 0.78, 0.76)),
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
                    width: Val::Px(BIGMAP_PX + 6.),
                    height: Val::Px(BIGMAP_PX + 6.),
                    flex_shrink: 0.,
                    border: UiRect::all(Val::Px(3.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.36, 0.54, 0.32)),
                BorderColor::all(Color::srgb(1.0, 0.95, 0.82)),
            ))
            .with_children(|map| {
                populate_map_canvas(map, BIGMAP_PX, false, map_tex);
                map_labels(map, session, fonts);
            });

            row.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(9.0),
                ..default()
            })
            .with_children(|leg| {
                leg.spawn((
                    Text::new("LEGENDA LOKASI"),
                    tf(&fonts.bold, 11.5),
                    TextColor(C_GOLD),
                ));
                for (lbl, col) in [
                    ("Kamu dan arah hadap", Color::WHITE),
                    ("Kerja tambahan setelah shift", C_BLUE),
                    ("Rute dan tujuan shift", C_GOLD),
                    ("Kos Putra (Tidur & Gajian)", C_HOME),
                    ("Papan Info Loker", Color::srgb(0.94, 0.74, 0.18)),
                    ("Warung Bu Sari", Color::srgb(0.18, 0.62, 0.58)),
                    (
                        "Parkiran KOPDUS (Motor/Mobil)",
                        Color::srgb(0.56, 0.16, 0.24),
                    ),
                    ("Klinik Harapan & Ambulans", C_RED),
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
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(col),
                            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                        ));
                        item.spawn((Text::new(lbl), tf(&fonts.body, 11.5), TextColor(C_TEXT)));
                    });
                }
                leg.spawn((
                    Text::new(format!("Tujuan: {}", session.current_objective().title)),
                    tf(&fonts.bold, 11.5),
                    TextColor(C_HOME),
                ));
                leg.spawn((
                    Text::new(if session.driving_angkot || session.driving_ambulans {"TURUN UNTUK PINDAH DISTRIK"} else {"PINDAH DISTRIK"}),
                    tf(&fonts.bold, 10.5),
                    TextColor(C_GOLD),
                ));
                leg.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|grid| {
                    for chunk in ALL_DISTRICTS.chunks(2) {
                        grid.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|r| {
                            for &d in chunk {
                                let active = d == session.active_district;
                                r.spawn((
                                    Button,
                                    Node {
                                        flex_grow: 1.0,
                                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(8.0)),
                                        ..default()
                                    },
                                    BackgroundColor(if active { C_GREEN } else { C_BG_SOFT }),
                                    BorderColor::all(if active { C_GOLD } else { C_MUTED }),
                                    observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                        q.0.push(UiAction::TravelDistrict(d))
                                    }),
                                    children![(
                                        Text::new(d.profile().short),
                                        tf(&fonts.bold, 10.5),
                                        TextColor(Color::WHITE)
                                    )],
                                ));
                            }
                        });
                    }
                });
                leg.spawn((
                    Text::new(session.current_objective().hint),
                    tf(&fonts.body, 10.5),
                    TextColor(C_MUTED),
                ));
                spawn_action_button(
                    leg,
                    fonts,
                    "LATIHAN SIMPANG KEMAKMURAN [J]",
                    C_GOLD,
                    C_BG_CARD,
                    UiAction::SetPhase(GamePhase::Jakarta),
                );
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum PhoneTier {
    Broke,
    Normal,
    Sultan,
}

fn phone_tier(session: &GameSession) -> PhoneTier {
    if session.run.uang < 100_000 || session.run.utang > 0 {
        PhoneTier::Broke
    } else if session.run.uang >= 1_000_000 && session.run.utang == 0 {
        PhoneTier::Sultan
    } else {
        PhoneTier::Normal
    }
}

#[derive(Component)]
pub struct PhonePopupShell;

#[derive(Resource, Default)]
pub struct PhoneSlideAnim {
    pub active: bool,
    pub t: f32,
}

/// Animasi popup HP meluncur naik mulus dari sudut kanan bawah (seperti HP asli / GTA 5).
pub fn animate_phone_popup(
    time: Res<Time>,
    session: Res<GameSession>,
    mut anim: ResMut<PhoneSlideAnim>,
    mut q: Query<&mut Node, With<PhonePopupShell>>,
) {
    let want = session.phase == GamePhase::Phone;
    if want && !anim.active {
        anim.active = true;
        anim.t = 0.0;
    } else if !want {
        anim.active = false;
        anim.t = 0.0;
        return;
    }
    let dt = if std::env::var_os("INFO_LOKER_CAPTURE").is_some() {
        1.0
    } else {
        time.delta_secs()
    };
    anim.t = (anim.t + dt * 3.8).min(1.0);
    let eased = 1.0 - (1.0 - anim.t).powi(3);
    let bottom_px = -610.0 + (20.0 - (-610.0)) * eased;
    for mut node in &mut q {
        node.bottom = Val::Px(bottom_px);
    }
}

fn phone_app_tile(
    row: &mut ChildSpawnerCommands,
    fonts: &UiFonts,
    label: &str,
    glyph: &str,
    bg: Color,
    badge: Option<String>,
    tab: PhoneTab,
) {
    row.spawn((
        Button,
        Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            padding: UiRect::axes(Val::Px(4.0), Val::Px(8.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(5.0),
            border: UiRect {
                top: Val::Px(1.5),
                left: Val::Px(1.5),
                right: Val::Px(1.5),
                bottom: Val::Px(4.5),
            },
            border_radius: BorderRadius::all(Val::Px(18.0)),
            ..default()
        },
        button_fx(bg, 4.5),
        observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
            q.0.push(UiAction::SetPhoneTab(tab))
        }),
    ))
    .with_children(|tile| {
        if let Some(txt) = badge {
            tile.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(5.0),
                    top: Val::Px(4.0),
                    min_width: Val::Px(17.0),
                    height: Val::Px(17.0),
                    padding: UiRect::axes(Val::Px(4.0), Val::Px(0.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(99.0)),
                    border: UiRect::all(Val::Px(1.2)),
                    ..default()
                },
                BackgroundColor(C_RED),
                BorderColor::all(Color::WHITE),
                children![(
                    Text::new(txt),
                    tf(&fonts.bold, 9.0),
                    TextColor(Color::WHITE)
                )],
            ));
        }
        tile.spawn((
            Node {
                width: Val::Px(36.0),
                height: Val::Px(36.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(11.0)),
                border: UiRect::all(Val::Px(1.2)),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.22)),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.34)),
            children![(
                Text::new(glyph),
                tf(&fonts.bold, 13.0),
                TextColor(Color::WHITE)
            )],
        ));
        tile.spawn((
            Text::new(label),
            tf(&fonts.bold, 10.0),
            TextColor(Color::srgb(0.98, 0.98, 0.96)),
        ));
    });
}

fn build_phone_card(root: &mut ChildSpawnerCommands, session: &GameSession, fonts: &UiFonts) {
    let tier = phone_tier(session);
    let (chassis_col, rim_col, screen_col, wall_top, accent_col, bat_pct, bat_col, badge_txt) =
        match tier {
            PhoneTier::Sultan => (
                Color::srgb(0.11, 0.14, 0.13),
                Color::srgb(0.88, 0.72, 0.30),
                Color::srgb(0.04, 0.11, 0.09),
                Color::srgba(0.12, 0.34, 0.24, 0.92),
                Color::srgb(0.96, 0.80, 0.28),
                100.0_f32,
                C_GREEN,
                "SULTAN",
            ),
            PhoneTier::Normal => (
                Color::srgb(0.16, 0.18, 0.22),
                Color::srgb(0.56, 0.61, 0.70),
                Color::srgb(0.06, 0.09, 0.15),
                Color::srgba(0.11, 0.22, 0.38, 0.94),
                Color::srgb(0.38, 0.72, 0.98),
                68.0_f32,
                C_GREEN,
                "4G AKTIF",
            ),
            PhoneTier::Broke => (
                Color::srgb(0.18, 0.14, 0.12),
                Color::srgb(0.58, 0.42, 0.26),
                Color::srgb(0.09, 0.06, 0.06),
                Color::srgba(0.30, 0.12, 0.11, 0.92),
                C_RED,
                12.0_f32,
                C_RED,
                "HEMAT!",
            ),
        };

    // Popup smartphone titanium di sudut KANAN BAWAH
    let start_bottom = if std::env::var_os("INFO_LOKER_CAPTURE").is_some() {
        18.0
    } else {
        -620.0
    };
    root.spawn((
        PhonePopupShell,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(26.0),
            bottom: Val::Px(start_bottom),
            width: Val::Px(326.0),
            height: Val::Px(592.0),
            padding: UiRect {
                left: Val::Px(8.0),
                right: Val::Px(8.0),
                top: Val::Px(8.0),
                bottom: Val::Px(6.0),
            },
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            border: UiRect::all(Val::Px(3.5)),
            border_radius: BorderRadius::all(Val::Px(40.0)),
            ..default()
        },
        BackgroundColor(chassis_col),
        BorderColor {
            top: shift_rgb(rim_col, 1.18, 0.12),
            left: rim_col,
            right: shift_rgb(rim_col, 0.85, 0.0),
            bottom: shift_rgb(rim_col, 0.58, 0.0),
        },
        BoxShadow::new(
            Color::srgba(0.0, 0.0, 0.0, 0.65),
            Val::Px(-4.0),
            Val::Px(14.0),
            Val::Px(4.0),
            Val::Px(38.0),
        ),
    ))
    .with_children(|shell| {
        // Tombol samping fisik (Silent notch + Volume Up/Down kiri, Power kanan)
        for (left, top, h) in [(-7.5, 92.0, 20.0), (-7.5, 126.0, 38.0), (-7.5, 174.0, 38.0)] {
            shell.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    top: Val::Px(top),
                    width: Val::Px(4.5),
                    height: Val::Px(h),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(rim_col),
            ));
        }
        shell.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(-7.5),
                top: Val::Px(146.0),
                width: Val::Px(4.5),
                height: Val::Px(60.0),
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(rim_col),
        ));

        // Bingkai layar kaca berlapis + Dynamic Island
        shell
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    padding: UiRect {
                        left: Val::Px(12.0),
                        right: Val::Px(12.0),
                        top: Val::Px(8.0),
                        bottom: Val::Px(8.0),
                    },
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(30.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(screen_col),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.14)),
            ))
            .with_children(|scr| {
                // Kilau pantulan kaca diagonal halus (specular sheen sudut kiri atas)
                scr.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(-60.0),
                        top: Val::Px(-30.0),
                        width: Val::Px(250.0),
                        height: Val::Px(110.0),
                        ..default()
                    },
                    UiTransform {
                        rotation: Rot2::degrees(-26.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.045)),
                ));
                // Ornamen wallpaper radial halus
                scr.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(-40.0),
                        top: Val::Px(40.0),
                        width: Val::Px(210.0),
                        height: Val::Px(210.0),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        ..default()
                    },
                    BackgroundColor(shift_rgb(wall_top, 1.15, 0.0).with_alpha(0.32)),
                ));
                scr.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(-50.0),
                        bottom: Val::Px(40.0),
                        width: Val::Px(180.0),
                        height: Val::Px(180.0),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        ..default()
                    },
                    BackgroundColor(accent_col.with_alpha(0.11)),
                ));

                // Retakan kaca HP saat bokek / utang menumpuk
                if tier == PhoneTier::Broke {
                    for &(left, top, len, deg, alpha) in &[
                        (-12.0_f32, 34.0_f32, 220.0_f32, 28.0_f32, 0.36_f32),
                        (26.0, 96.0, 180.0, -42.0, 0.28),
                        (-8.0, 48.0, 165.0, 62.0, 0.26),
                        (88.0, 152.0, 210.0, 19.0, 0.22),
                        (118.0, 210.0, 145.0, -58.0, 0.24),
                    ] {
                        scr.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(left),
                                top: Val::Px(top),
                                width: Val::Px(len),
                                height: Val::Px(2.0),
                                ..default()
                            },
                            UiTransform {
                                rotation: Rot2::degrees(deg),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.95, 0.92, 0.86, alpha)),
                        ));
                    }
                }

                // Status bar + Dynamic Island (lensa kamera + earpiece + titik mic)
                scr.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|sb| {
                    sb.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|lt| {
                        lt.spawn((
                            Text::new(session.clock_text().replace(':', ".")),
                            tf(&fonts.bold, 11.0),
                            TextColor(C_TEXT),
                        ));
                        lt.spawn((
                            Text::new("GEMAH-5G"),
                            tf(&fonts.bold, 8.2),
                            TextColor(Color::srgba(0.84, 0.88, 0.94, 0.88)),
                        ));
                    });
                    sb.spawn((
                        Node {
                            width: Val::Px(94.0),
                            height: Val::Px(20.0),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.01, 0.01, 0.02)),
                        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)),
                        children![
                            (
                                Node {
                                    width: Val::Px(30.0),
                                    height: Val::Px(3.5),
                                    border_radius: BorderRadius::all(Val::Px(99.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.18, 0.20, 0.24)),
                            ),
                            (
                                Node {
                                    width: Val::Px(9.0),
                                    height: Val::Px(9.0),
                                    border_radius: BorderRadius::all(Val::Px(99.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.08, 0.16, 0.28)),
                                BorderColor::all(Color::srgb(0.24, 0.30, 0.40)),
                                children![(
                                    Node {
                                        width: Val::Px(3.0),
                                        height: Val::Px(3.0),
                                        border_radius: BorderRadius::all(Val::Px(99.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.32, 0.62, 0.92)),
                                )],
                            ),
                        ],
                    ));
                    sb.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(3.0),
                        ..default()
                    })
                    .with_children(|rt| {
                        for bar_h in [4.0, 6.0, 8.5, 10.5] {
                            rt.spawn((
                                Node {
                                    width: Val::Px(2.3),
                                    height: Val::Px(bar_h),
                                    border_radius: BorderRadius::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(C_TEXT),
                            ));
                        }
                        rt.spawn((
                            Text::new(format!("{:.0}%", bat_pct)),
                            tf(&fonts.bold, 9.0),
                            TextColor(bat_col),
                        ));
                        rt.spawn((
                            Node {
                                width: Val::Px(22.0),
                                height: Val::Px(10.5),
                                padding: UiRect::all(Val::Px(1.5)),
                                border: UiRect::all(Val::Px(1.2)),
                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                ..default()
                            },
                            BorderColor::all(C_MUTED),
                            children![(
                                Node {
                                    width: Val::Percent(bat_pct),
                                    height: Val::Percent(100.0),
                                    border_radius: BorderRadius::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(bat_col)
                            )],
                        ));
                    });
                });

                // Header aplikasi: di Home tampil merek SakuOS, di sub-app tampil tombol ← Home!
                if session.phone_tab == PhoneTab::Home {
                    scr.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("SakuOS"),
                            tf(&fonts.bold, 13.5),
                            TextColor(Color::srgb(0.95, 0.96, 0.98)),
                        ));
                        hdr.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(99.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)),
                            BorderColor::all(accent_col),
                            children![(
                                Text::new(badge_txt),
                                tf(&fonts.bold, 8.5),
                                TextColor(accent_col)
                            )],
                        ));
                    });
                } else {
                    let app_name = match session.phone_tab {
                        PhoneTab::Status => "SakuPay",
                        PhoneTab::Karir => "Jenjang Karir",
                        PhoneTab::Toko => "Toko Gemah",
                        PhoneTab::Target => "Target & Hadiah",
                        PhoneTab::Inbox => "Pesan Warga",
                        PhoneTab::Pinjol => "DanaKilat",
                        PhoneTab::Home => "SakuOS",
                    };
                    scr.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                border: UiRect {
                                    top: Val::Px(1.0),
                                    left: Val::Px(1.0),
                                    right: Val::Px(1.0),
                                    bottom: Val::Px(3.0),
                                },
                                border_radius: BorderRadius::all(Val::Px(9.0)),
                                ..default()
                            },
                            button_fx(Color::srgba(0.20, 0.25, 0.34, 0.96), 3.0),
                            observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                q.0.push(UiAction::SetPhoneTab(PhoneTab::Home))
                            }),
                            children![(
                                Text::new("< Home"),
                                tf(&fonts.bold, 9.8),
                                TextColor(C_TEXT)
                            )],
                        ));
                        hdr.spawn((
                            Text::new(app_name),
                            tf(&fonts.bold, 12.0),
                            TextColor(C_TEXT),
                        ));
                        hdr.spawn((
                            Text::new(format!("Rp{}", fmt_rp(session.run.uang))),
                            tf(&fonts.bold, 9.5),
                            TextColor(C_GOLD),
                        ));
                    });
                }

                // Konten aplikasi aktif
                scr.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    ..default()
                })
                .with_children(|c| match session.phone_tab {
                    PhoneTab::Home => {
                        let goal = session.next_active_goal();
                        let unclaimed = session.unclaimed_achievement_count();
                        let pending_targets = if unclaimed > 0 {
                            unclaimed
                        } else {
                            ACHIEVEMENT_DEFS
                                .len()
                                .saturating_sub(session.achievements.len())
                        };
                        // Kartu Hero Wallpaper + Saldo
                        c.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(11.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.5),
                                border_radius: BorderRadius::all(Val::Px(16.0)),
                                border: UiRect::all(Val::Px(1.2)),
                                ..default()
                            },
                            BackgroundColor(wall_top),
                            BorderColor::all(accent_col.with_alpha(0.65)),
                        ))
                        .with_children(|w| {
                            w.spawn((
                                Text::new(format!(
                                    "Hr {} · {}",
                                    session.run.day + 1,
                                    session.job_name()
                                )),
                                tf(&fonts.body, 9.5),
                                TextColor(Color::srgba(0.96, 0.96, 0.92, 0.85)),
                            ));
                            w.spawn((
                                Text::new(format!("Rp {}", fmt_rp(session.run.uang))),
                                tf(&fonts.bold, 22.0),
                                TextColor(if tier == PhoneTier::Broke {
                                    Color::srgb(1.0, 0.68, 0.62)
                                } else {
                                    C_GOLD
                                }),
                            ));
                            w.spawn((
                                Text::new(format!(
                                    "{} · {}",
                                    session.housing_info().short,
                                    session.vehicle_info().short
                                )),
                                tf(&fonts.bold, 9.2),
                                TextColor(C_HOME),
                            ));
                        });

                        // Widget Mini Goal di Home Screen
                        c.spawn((
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(9.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                border: UiRect {
                                    top: Val::Px(1.2),
                                    left: Val::Px(1.2),
                                    right: Val::Px(1.2),
                                    bottom: Val::Px(3.5),
                                },
                                border_radius: BorderRadius::all(Val::Px(14.0)),
                                ..default()
                            },
                            button_fx(Color::srgba(0.11, 0.16, 0.22, 0.94), 3.5),
                            observe(|_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                q.0.push(UiAction::SetPhoneTab(PhoneTab::Target))
                            }),
                        ))
                        .with_children(|g| {
                            g.spawn(Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            })
                            .with_children(|r| {
                                r.spawn((
                                    Text::new(format!("TARGET: {}", goal.title)),
                                    tf(&fonts.bold, 9.5),
                                    TextColor(C_GOLD),
                                ));
                                r.spawn((
                                    Text::new(goal.reward_text),
                                    tf(&fonts.bold, 9.2),
                                    TextColor(C_HOME),
                                ));
                            });
                            g.spawn((
                                Text::new(goal.detail),
                                tf(&fonts.body, 8.8),
                                TextColor(C_MUTED),
                            ));
                            g.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(5.5),
                                    border_radius: BorderRadius::all(Val::Px(99.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.15)),
                                children![(
                                    Node {
                                        width: Val::Percent(
                                            (goal.progress * 100.0).clamp(2.0, 100.0),
                                        ),
                                        height: Val::Percent(100.0),
                                        border_radius: BorderRadius::all(Val::Px(99.0)),
                                        ..default()
                                    },
                                    BackgroundColor(C_GOLD),
                                )],
                            ));
                        });

                        // Grid 3×2 ikon aplikasi warna-warni tactile 3D!
                        c.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|r| {
                            phone_app_tile(
                                r,
                                fonts,
                                "SakuPay",
                                "Rp",
                                Color::srgb(0.14, 0.56, 0.36),
                                None,
                                PhoneTab::Status,
                            );
                            phone_app_tile(
                                r,
                                fonts,
                                "Karir",
                                "KR",
                                Color::srgb(0.18, 0.44, 0.78),
                                None,
                                PhoneTab::Karir,
                            );
                            phone_app_tile(
                                r,
                                fonts,
                                "Toko",
                                "TK",
                                Color::srgb(0.84, 0.44, 0.14),
                                None,
                                PhoneTab::Toko,
                            );
                        });
                        c.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|r| {
                            phone_app_tile(
                                r,
                                fonts,
                                "Target",
                                "TG",
                                Color::srgb(0.76, 0.56, 0.10),
                                (pending_targets > 0).then(|| pending_targets.to_string()),
                                PhoneTab::Target,
                            );
                            phone_app_tile(
                                r,
                                fonts,
                                "Chat",
                                "CH",
                                Color::srgb(0.12, 0.56, 0.58),
                                (!session.inbox.is_empty())
                                    .then(|| session.inbox.len().min(9).to_string()),
                                PhoneTab::Inbox,
                            );
                            phone_app_tile(
                                r,
                                fonts,
                                "Pinjol",
                                "!",
                                Color::srgb(0.72, 0.18, 0.20),
                                (session.run.utang > 0).then(|| "!".to_string()),
                                PhoneTab::Pinjol,
                            );
                        });
                        if tier == PhoneTier::Broke {
                            c.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.92, 0.22, 0.20, 0.22)),
                                BorderColor::all(C_RED),
                                children![(
                                    Text::new("Tagihan / saldo kritis! Layar retak & baterai low."),
                                    tf(&fonts.bold, 8.8),
                                    TextColor(Color::srgb(1.0, 0.78, 0.74))
                                )],
                            ));
                        }
                    }
                    PhoneTab::Status => {
                        c.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(3.0),
                                border_radius: BorderRadius::all(Val::Px(14.0)),
                                border: UiRect::all(Val::Px(1.4)),
                                ..default()
                            },
                            BackgroundColor(wall_top),
                            BorderColor::all(accent_col),
                        ))
                        .with_children(|w| {
                            w.spawn((
                                Text::new("SALDO DOMPET"),
                                tf(&fonts.body, 9.5),
                                TextColor(C_MUTED),
                            ));
                            w.spawn((
                                Text::new(format!("Rp {}", fmt_rp(session.run.uang))),
                                tf(&fonts.bold, 24.0),
                                TextColor(C_GOLD),
                            ));
                            w.spawn((
                                Text::new(format!("Utang: Rp {}", fmt_rp(session.run.utang))),
                                tf(&fonts.typewriter, 10.5),
                                TextColor(if session.run.utang > 0 {
                                    Color::srgb(1.0, 0.60, 0.56)
                                } else {
                                    C_HOME
                                }),
                            ));
                        });
                        c.spawn((
                            Text::new(format!(
                                "Hari {} · {} (T{})\nHunian   : {}\nKendaraan: {}\nSkill    : Jeli {} · Shift {:.0}%",
                                session.run.day + 1,
                                session.job_name(),
                                session.job_tier(),
                                session.housing_info().name,
                                session.vehicle_info().name,
                                session.run.skill(Skill::Jeli),
                                session.shift_work_fraction() * 100.0,
                            )),
                            tf(&fonts.typewriter, 9.8),
                            TextColor(C_TEXT),
                        ));
                        spawn_stat_bar(c, fonts, "Sehat ", StatBarKind::Sehat, C_GREEN);
                        spawn_stat_bar(c, fonts, "Waras ", StatBarKind::Waras, C_BLUE);
                        spawn_stat_bar(c, fonts, "Nama  ", StatBarKind::Nama, C_GOLD);
                        spawn_stat_bar(c, fonts, "Relasi", StatBarKind::Relasi, C_ORANGE);
                    }
                    PhoneTab::Karir => {
                        for step in session.career_ladder() {
                            let status_txt = if step.is_current {
                                "AKTIF"
                            } else if step.unlocked {
                                "SIAP"
                            } else {
                                "KUNCI"
                            };
                            let border_c = if step.is_current {
                                C_GOLD
                            } else if step.unlocked {
                                C_GREEN
                            } else {
                                Color::srgba(1.0, 1.0, 1.0, 0.14)
                            };
                            let veh_name = VEHICLE_TIERS
                                .get(step.min_vehicle as usize)
                                .map(|v| v.short)
                                .unwrap_or("Jalan Kaki");
                            c.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(9.0), Val::Px(6.5)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(2.0),
                                    border_radius: BorderRadius::all(Val::Px(11.0)),
                                    border: UiRect::all(Val::Px(1.2)),
                                    ..default()
                                },
                                BackgroundColor(if step.is_current {
                                    Color::srgba(0.24, 0.20, 0.06, 0.90)
                                } else {
                                    Color::srgba(0.11, 0.15, 0.22, 0.88)
                                }),
                                BorderColor::all(border_c),
                            ))
                            .with_children(|row| {
                                row.spawn(Node {
                                    width: Val::Percent(100.0),
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn((
                                        Text::new(format!("T{} · {}", step.tier, step.name)),
                                        tf(&fonts.bold, 10.2),
                                        TextColor(if step.is_current { C_GOLD } else { C_TEXT }),
                                    ));
                                    top.spawn((
                                        Text::new(status_txt),
                                        tf(&fonts.bold, 8.8),
                                        TextColor(border_c),
                                    ));
                                });
                                row.spawn((
                                    Text::new(format!(
                                        "Rp{}/hr · Modal Rp{} · Nama {} · {}",
                                        fmt_rp(step.wage),
                                        fmt_rp(step.min_modal),
                                        step.min_nama,
                                        veh_name
                                    )),
                                    tf(&fonts.body, 8.6),
                                    TextColor(C_MUTED),
                                ));
                            });
                        }
                        c.spawn((
                            Text::new("Lamar kerja di Papan Info Loker [L] atau raih promosi!"),
                            tf(&fonts.body, 8.8),
                            TextColor(C_HOME),
                        ));
                    }
                    PhoneTab::Toko => {
                        // 4 Sub-tab Toko: Alat, Baju, Motor, Hunian
                        c.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for (pg, label) in
                                [(0u8, "Alat"), (1, "Baju"), (2, "Motor"), (3, "Hunian")]
                            {
                                let active = session.shop_page == pg;
                                tabs.spawn((
                                    Button,
                                    Node {
                                        flex_grow: 1.0,
                                        padding: UiRect::axes(Val::Px(2.0), Val::Px(5.5)),
                                        justify_content: JustifyContent::Center,
                                        border: UiRect {
                                            top: Val::Px(1.0),
                                            left: Val::Px(1.0),
                                            right: Val::Px(1.0),
                                            bottom: Val::Px(3.0),
                                        },
                                        border_radius: BorderRadius::all(Val::Px(8.0)),
                                        ..default()
                                    },
                                    button_fx(
                                        if active {
                                            Color::srgb(0.88, 0.56, 0.14)
                                        } else {
                                            Color::srgba(0.16, 0.20, 0.28, 0.96)
                                        },
                                        3.0,
                                    ),
                                    observe(
                                        move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                            q.0.push(UiAction::SetShopPage(pg))
                                        },
                                    ),
                                    children![(
                                        Text::new(label),
                                        tf(&fonts.bold, 9.2),
                                        TextColor(if active { C_INK } else { C_TEXT })
                                    )],
                                ));
                            }
                        });

                        let mut spawn_shop_row =
                            |title: &str, perk: &str, btn_txt: String, bg: Color, act: UiAction| {
                                c.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(9.0), Val::Px(7.0)),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(4.0),
                                        border_radius: BorderRadius::all(Val::Px(11.0)),
                                        border: UiRect::all(Val::Px(1.2)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.11, 0.15, 0.22, 0.90)),
                                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                                ))
                                .with_children(|card| {
                                    card.spawn((
                                        Text::new(title),
                                        tf(&fonts.bold, 10.2),
                                        TextColor(C_TEXT),
                                    ));
                                    card.spawn((
                                        Text::new(perk),
                                        tf(&fonts.body, 8.6),
                                        TextColor(C_MUTED),
                                    ));
                                    spawn_action_button(
                                        card,
                                        fonts,
                                        &btn_txt,
                                        bg,
                                        Color::WHITE,
                                        act,
                                    );
                                });
                            };

                        match session.shop_page {
                            0 => {
                                let items = [
                                    (0usize, "Sepatu Kerja", "+15% kecepatan lari", 95_000, session.has_shoes),
                                    (1, "Kipas Kos", "+10 Waras setiap tidur", 140_000, session.has_fan),
                                    (2, "Rompi & Peluit", "+Rp1.000 tip parkir", 75_000, session.has_vest),
                                    (3, "Laptop Bekas", "+10 Jeli & +10 Ilmu", 450_000, session.has_laptop),
                                ];
                                for (idx, name, perk, cost, owned) in items {
                                    let (txt, bg) = if owned {
                                        ("SUDAH DIMILIKI".to_string(), Color::srgb(0.22, 0.26, 0.30))
                                    } else {
                                        (format!("BELI · Rp {}", fmt_rp(cost)), C_BLUE)
                                    };
                                    spawn_shop_row(name, perk, txt, bg, UiAction::BuyUpgrade(idx));
                                }
                            }
                            1 => {
                                for o in OUTFIT_ITEMS {
                                    let owned = (session.outfit_mask & (1u8 << o.idx)) != 0;
                                    let active = session.active_outfit == o.idx;
                                    let (txt, bg) = if active {
                                        ("DIPAKAI".to_string(), C_GREEN)
                                    } else if owned {
                                        ("PAKAI".to_string(), Color::srgb(0.20, 0.44, 0.66))
                                    } else {
                                        (format!("BELI · Rp {}", fmt_rp(o.cost)), C_ORANGE)
                                    };
                                    spawn_shop_row(o.name, o.perk, txt, bg, UiAction::BuyOutfit(o.idx));
                                }
                            }
                            2 => {
                                for v in VEHICLE_TIERS {
                                    let owned = session.vehicle_tier >= v.tier;
                                    let active = session.vehicle_tier == v.tier;
                                    let (txt, bg) = if active {
                                        ("AKTIF".to_string(), C_GREEN)
                                    } else if owned {
                                        ("TERLEWATI".to_string(), Color::srgb(0.22, 0.26, 0.30))
                                    } else {
                                        (format!("BELI · Rp {}", fmt_rp(v.cost)), C_BLUE)
                                    };
                                    spawn_shop_row(v.name, v.perk, txt, bg, UiAction::BuyVehicle(v.tier));
                                }
                            }
                            _ => {
                                for h in HOUSING_TIERS {
                                    let owned = session.housing_tier >= h.tier;
                                    let active = session.housing_tier == h.tier;
                                    let (txt, bg) = if active {
                                        ("TEMPAT TINGGAL".to_string(), C_GREEN)
                                    } else if owned {
                                        ("TERLEWATI".to_string(), Color::srgb(0.22, 0.26, 0.30))
                                    } else {
                                        (format!("PINDAH · Rp {}", fmt_rp(h.cost)), C_ORANGE)
                                    };
                                    spawn_shop_row(h.name, h.perk, txt, bg, UiAction::BuyHousing(h.tier));
                                }
                            }
                        }
                    }
                    PhoneTab::Target => {
                        c.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                                justify_content: JustifyContent::SpaceBetween,
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.98, 0.80, 0.22, 0.14)),
                            children![
                                (
                                    Text::new(format!(
                                        "Pencapaian: {}/{}",
                                        session.achievements.len(),
                                        ACHIEVEMENT_DEFS.len()
                                    )),
                                    tf(&fonts.bold, 10.0),
                                    TextColor(C_GOLD),
                                ),
                                (
                                    Text::new(if session.unclaimed_achievement_count() > 0 {
                                        format!("{} siap diklaim!", session.unclaimed_achievement_count())
                                    } else {
                                        "Selesaikan & klaim hadiah".into()
                                    }),
                                    tf(&fonts.body, 8.6),
                                    TextColor(C_HOME),
                                ),
                            ],
                        ));
                        for def in ACHIEVEMENT_DEFS {
                            let done = session.has_achievement(def.id);
                            let claimed = session.has_claimed_achievement(def.id);
                            let pct = (session.achievement_progress(def.id) * 100.0).clamp(0.0, 100.0);
                            c.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.5)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(2.0),
                                    border_radius: BorderRadius::all(Val::Px(9.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(if done && !claimed {
                                    Color::srgba(0.28, 0.22, 0.06, 0.94)
                                } else if done {
                                    Color::srgba(0.14, 0.30, 0.20, 0.90)
                                } else {
                                    Color::srgba(0.11, 0.14, 0.20, 0.88)
                                }),
                                BorderColor::all(if done {
                                    C_GOLD
                                } else {
                                    Color::srgba(1.0, 1.0, 1.0, 0.10)
                                }),
                            ))
                            .with_children(|row| {
                                row.spawn(Node {
                                    width: Val::Percent(100.0),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|top| {
                                    top.spawn((
                                        Text::new(def.title),
                                        tf(&fonts.bold, 9.2),
                                        TextColor(if done { C_GOLD } else { C_TEXT }),
                                    ));
                                    if done && !claimed {
                                        let id = def.id;
                                        top.spawn((
                                            Button,
                                            Node {
                                                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.5)),
                                                border: UiRect {
                                                    top: Val::Px(0.8),
                                                    left: Val::Px(0.8),
                                                    right: Val::Px(0.8),
                                                    bottom: Val::Px(2.5),
                                                },
                                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                                ..default()
                                            },
                                            button_fx(Color::srgb(0.86, 0.56, 0.10), 2.5),
                                            observe(
                                                move |_ev: On<Activate>,
                                                      mut q: ResMut<PendingUiActions>| {
                                                    q.0.push(UiAction::ClaimAchievement(id))
                                                },
                                            ),
                                            children![(
                                                Text::new(format!("KLAIM +{}rb", def.reward / 1_000)),
                                                tf(&fonts.bold, 7.8),
                                                TextColor(Color::WHITE)
                                            )],
                                        ));
                                    } else {
                                        top.spawn((
                                            Text::new(if claimed {
                                                "DITERIMA".to_string()
                                            } else {
                                                format!("+Rp{}", fmt_rp(def.reward))
                                            }),
                                            tf(&fonts.bold, 8.2),
                                            TextColor(if claimed { C_GREEN } else { C_HOME }),
                                        ));
                                    }
                                });
                                row.spawn((
                                    Text::new(def.desc),
                                    tf(&fonts.body, 7.9),
                                    TextColor(C_MUTED),
                                ));
                                row.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(5.5),
                                        min_height: Val::Px(5.5),
                                        border_radius: BorderRadius::all(Val::Px(99.0)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                                    children![(
                                        Node {
                                            width: Val::Percent(pct),
                                            height: Val::Percent(100.0),
                                            border_radius: BorderRadius::all(Val::Px(99.0)),
                                            ..default()
                                        },
                                        BackgroundColor(if done { C_GREEN } else { C_GOLD }),
                                    )],
                                ));
                            });
                        }
                    }
                    PhoneTab::Inbox => {
                        for (i, m) in session.inbox.iter().take(4).enumerate() {
                            let incoming = i % 2 == 0;
                            c.spawn((
                                Node {
                                    width: Val::Percent(92.0),
                                    align_self: if incoming {
                                        AlignSelf::FlexStart
                                    } else {
                                        AlignSelf::FlexEnd
                                    },
                                    padding: UiRect::all(Val::Px(9.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(2.0),
                                    border_radius: BorderRadius::all(Val::Px(13.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(if incoming {
                                    Color::srgba(0.12, 0.34, 0.24, 0.94)
                                } else {
                                    Color::srgba(0.96, 0.94, 0.88, 0.94)
                                }),
                                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.16)),
                                children![
                                    (
                                        Text::new(format!("{} · {}", m.sender, m.time)),
                                        tf(&fonts.bold, 9.6),
                                        TextColor(if incoming { C_GOLD } else { C_WOOD_DARK })
                                    ),
                                    (
                                        Text::new(m.text.clone()),
                                        tf(&fonts.body, 10.2),
                                        TextColor(if incoming { C_TEXT } else { C_INK })
                                    ),
                                ],
                            ));
                        }
                    }
                    PhoneTab::Pinjol => {
                        c.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(11.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                border_radius: BorderRadius::all(Val::Px(13.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.30, 0.10, 0.10, 0.68)),
                            BorderColor::all(C_RED),
                            children![
                                (
                                    Text::new("DANAKILAT · BUNGA 14%/BLN"),
                                    tf(&fonts.bold, 11.0),
                                    TextColor(Color::srgb(1.0, 0.68, 0.62))
                                ),
                                (
                                    Text::new(format!(
                                        "Dompet: Rp {}\nUtang aktif: Rp {}\nHati-hati spiral bunga & layar retak.",
                                        fmt_rp(session.run.uang),
                                        fmt_rp(session.run.utang)
                                    )),
                                    tf(&fonts.typewriter, 10.5),
                                    TextColor(C_GOLD)
                                ),
                            ],
                        ));
                        spawn_action_button(
                            c,
                            fonts,
                            "Ambil Pinjol +2jt [P]",
                            C_RED,
                            Color::WHITE,
                            UiAction::TakePinjol,
                        );
                        spawn_action_button(
                            c,
                            fonts,
                            "Cicil Utang [T]",
                            C_GREEN,
                            Color::WHITE,
                            UiAction::RepayDebt,
                        );
                    }
                });

                // Floating glass dock bawah
                scr.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(6.0),
                        justify_content: JustifyContent::SpaceBetween,
                        border_radius: BorderRadius::all(Val::Px(16.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)),
                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.14)),
                ))
                .with_children(|dock| {
                    for (lbl, bg, act) in [
                        ("Home", Color::srgba(0.18, 0.24, 0.34, 0.96), UiAction::SetPhoneTab(PhoneTab::Home)),
                        ("Loker [L]", C_BLUE, UiAction::OpenBoard),
                        ("Tutup", Color::srgba(0.24, 0.24, 0.28, 0.96), UiAction::SetPhase(GamePhase::Playing)),
                    ] {
                        dock.spawn((
                            Button,
                            Node {
                                flex_grow: 1.0,
                                padding: UiRect::axes(Val::Px(4.0), Val::Px(6.0)),
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    top: Val::Px(1.0),
                                    left: Val::Px(1.0),
                                    right: Val::Px(1.0),
                                    bottom: Val::Px(3.0),
                                },
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                ..default()
                            },
                            button_fx(bg, 3.0),
                            observe(move |_ev: On<Activate>, mut q: ResMut<PendingUiActions>| {
                                q.0.push(act)
                            }),
                            children![(Text::new(lbl), tf(&fonts.bold, 9.5), TextColor(Color::WHITE))],
                        ));
                    }
                });

                // Home gesture indicator pill
                scr.spawn((
                    Node {
                        align_self: AlignSelf::Center,
                        width: Val::Px(104.0),
                        height: Val::Px(3.8),
                        border_radius: BorderRadius::all(Val::Px(99.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.48)),
                ));
            });

        // Strip speaker grill & port USB-C di bingkai bawah fisik
        shell
            .spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(6.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|bot| {
                for _ in 0..3 {
                    bot.spawn((
                        Node {
                            width: Val::Px(3.0),
                            height: Val::Px(3.0),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
                    ));
                }
                bot.spawn((
                    Node {
                        width: Val::Px(22.0),
                        height: Val::Px(3.5),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.78)),
                ));
                for _ in 0..3 {
                    bot.spawn((
                        Node {
                            width: Val::Px(3.0),
                            height: Val::Px(3.0),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
                    ));
                }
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
            Text::new(match ev.id.as_str() {
                "sari_pesan" => "KABAR DINI    /    01    ·    DUA BROSUR",
                "sari_alamat" => "KABAR DINI    /    02    ·    ALAMAT ASLI",
                "sari_tetangga" => "KABAR DINI    /    02    ·    SEGELAS TEH",
                _ => "KEJADIAN KOTA",
            }),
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
                    border: UiRect {
                        top: Val::Px(1.2),
                        left: Val::Px(1.2),
                        right: Val::Px(1.2),
                        bottom: Val::Px(4.0),
                    },
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                button_fx(C_BG_SOFT, 4.0),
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
            Text::new("INFO LOKER v0.33\nEngine: Rust + Bevy 0.20.1 (Vulkan)\n\nKarakter MPFB2 / MakeHuman CC0, animasi dan rambu\nQuaternius (modular_men, modular_women, UAL1, nature_pack, street_pack)\nLisensi: CC0 1.0 Universal (Public Domain)\n\nBangunan, 6 siluet mobil, pengendara, vegetasi berakar gantung & properti:\nSculta (wrong-nebula/sculta) + Blender 5 (bpy)\n\nTipografi (SIL OFL 1.1):\nPoppins, Courier Prime, Cutive Mono, Patrick Hand (Google Fonts)\n\nReferensi peta & koridor latihan:\n- Distrik utama: tata kota fiktif bergaya ruko-gang Indonesia\n- Koridor Jakarta: Jl. TB Simatupang (106.7953 E, 6.29194 S)\n- Arsip paket OSM kedua: packs/p1_real_ri (Ambon / Maluku)\n© OpenStreetMap contributors (ODbL 1.0)\nhttps://www.openstreetmap.org/copyright\n\nSeluruh nama tempat, merek mobil, instansi, dan tokoh 100% fiktif."),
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

fn map_labels(map: &mut ChildSpawnerCommands, game: &GameSession, fonts: &UiFonts) {
    use crate::district::*;
    let mut label = |name: &str, p: Vec2, w: f32, color: Color| {
        let (x, y) = world_to_map(p.x, p.y, BIGMAP_PX);
        map.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(x - w * 0.5),
                top: Val::Px(y - 8.),
                width: Val::Px(w),
                height: Val::Px(16.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(4.)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.085, 0.11, 0.93)),
        ))
        .with_children(|row| {
            row.spawn((Text::new(name), tf(&fonts.bold, 10.), TextColor(color)));
        });
    };
    label("U", Vec2::new(112., -112.), 22., Color::WHITE);
    label("KOS", KOS_POS + Vec2::new(-6., -8.), 34., C_HOME);
    label(
        "WARUNG",
        WARUNG_POS + Vec2::new(0., -18.),
        58.,
        Color::srgb(0.35, 0.86, 0.84),
    );
    label("LOKER", BOARD_POS + Vec2::new(2., -6.), 43., C_GOLD);
    label(
        "KLINIK",
        KLINIK_POS + Vec2::new(-4., -16.),
        46.,
        Color::srgb(1., 0.49, 0.46),
    );
    label(
        "SPBU",
        SPBU_POS + Vec2::new(2., -6.),
        42.,
        Color::srgb(1.0, 0.36, 0.34),
    );
    label(
        "MASJID",
        MASJID_POS + Vec2::new(8., -16.),
        52.,
        Color::srgb(0.32, 0.94, 0.64),
    );
    label(
        "SMK 1",
        SMK_POS + Vec2::new(4., 14.),
        46.,
        Color::srgb(0.42, 0.78, 1.0),
    );
    label(
        "TERMINAL",
        TERMINAL_POS + Vec2::new(-6., 24.),
        64.,
        Color::srgb(1.0, 0.82, 0.28),
    );
    label(
        "KELURAHAN",
        KELURAHAN_POS + Vec2::new(-8., 11.),
        74.,
        Color::srgb(0.98, 0.66, 0.40),
    );
    label(
        "TAMBANG",
        TAMBANG_POS + Vec2::new(6., 8.),
        62.,
        Color::srgb(1., 0.7, 0.33),
    );
    label(
        "KOPDUS",
        KOPDUS_POS + Vec2::Y * 8.,
        54.,
        Color::srgb(1., 0.55, 0.68),
    );
    label(
        "PARKIR",
        PARKING_DUTY_POS + Vec2::new(4., 11.),
        46.,
        Color::WHITE,
    );
    label("CBD", Vec2::new(56., -106.), 36., Color::srgb(0.68, 0.84, 1.0));
    let local = crate::local::stop(game.active_district);
    label(
        local.label,
        local.center - Vec2::Y * local.front * 5.5,
        53.,
        C_BLUE,
    );
    if game.is_angkot_job() || game.run.job_id == "supir_ambulans" {
        for sign in [-1., 1.] {
            label(
                "PUTAR",
                Vec2::new(sign * crate::transit::TURN_X, sign * 11.),
                42.,
                C_GOLD,
            );
        }
        if game.is_angkot_job() {
            label("ANGKOT", ANGKOT_BAY_POS - Vec2::Y * 11., 54., C_BLUE);
            for (i, (stop, _)) in ANGKOT_STOPS.iter().enumerate().skip(1) {
                let ink = if i <= game.angkot_stops_today as usize {
                    C_HOME
                } else {
                    C_TEXT
                };
                label(
                    &i.to_string(),
                    *stop + Vec2::Y * stop.y.signum() * 5.4,
                    16.,
                    ink,
                );
            }
        }
    }
    label(
        "© OpenStreetMap contributors",
        Vec2::new(-62., 118.),
        177.,
        C_MUTED,
    );
}
