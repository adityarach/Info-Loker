//! INFO LOKER v0.7 — Clean-slate build (Sculta kit + Blender-retargeted UAL1 humans + GTA-style jobs).

mod ambulance;
mod anims;
mod atlas;
mod corridor;
mod creator;
mod district;
mod district_theme;
mod effects;
mod jakarta;
mod local;
mod locomotion;
mod motion;
mod navigation;
mod neighbourhood;
mod osm_skyline;
mod overworld;
mod parking;
mod procedural;
mod sfx;
mod sleep;
mod state;
mod steering;
mod textures;
mod transit;
mod ui;
mod weather_fx;
mod world_view;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use state::GameSession;
use std::path::PathBuf;

fn resolve_assets_dir() -> String {
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors() {
            for rel in ["assets", "apps/info_loker/assets"] {
                let candidate = anc.join(rel);
                if candidate.join("fonts").is_dir() {
                    return candidate.to_string_lossy().into_owned();
                }
            }
        }
    }
    for candidate in ["apps/info_loker/assets", "assets"] {
        let p = PathBuf::from(candidate);
        if p.join("fonts").is_dir()
            && let Ok(abs) = std::fs::canonicalize(p)
        {
            return abs.to_string_lossy().into_owned();
        }
    }
    "assets".to_string()
}

fn save_on_close(
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    mut session: ResMut<GameSession>,
) {
    if close.read().next().is_some()
        && matches!(
            session.phase,
            state::GamePhase::Playing
                | state::GamePhase::Pause
                | state::GamePhase::Board
                | state::GamePhase::Phone
                | state::GamePhase::Map
                | state::GamePhase::Jakarta
                | state::GamePhase::Help
                | state::GamePhase::Event
        )
    {
        session.persist_save();
    }
}

// Uji visual satu frame dari kamera game tanpa merekam desktop.
fn capture_debug_frame(
    mut commands: Commands,
    mut frame: Local<u32>,
    mut stable: Local<u32>,
    session: Res<GameSession>,
    prepared: Option<Res<creator::Prepared>>,
    mut replay: Option<ResMut<StrideCapture>>,
    mut exit: MessageWriter<AppExit>,
) {
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
    *frame += 1;
    let ready = prepared
        .as_ref()
        .is_some_and(|p| p.ready.load(std::sync::atomic::Ordering::Acquire));
    if *frame >= 180 && ready {
        *stable += 1;
    } else {
        *stable = 0;
    }
    // Tunggu sampai semua pipeline shader selesai dikompilasi (atau fallback frame 1800).
    let min_frames = if session.phase == state::GamePhase::CharCreator {
        440
    } else {
        280
    };
    let fire = if let Some(s) = replay.as_deref_mut() {
        if s.frame == 0 && (*stable >= 12 || *frame >= 1500) {
            s.frame = 1;
        }
        s.frame == 91
    } else {
        (*frame >= min_frames && *stable >= 12) || *frame == 1800
    };
    if fire {
        let path = std::env::var_os("INFO_LOKER_CAPTURE").expect("lokasi screenshot");
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(PathBuf::from(path)))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    } else if *frame > 2100 {
        exit.write(AppExit::error());
    }
}

/// Repeat the same walk and run after shader warmup. The simulation clock
/// is fixed, so measure presentation intervals against the wall clock.
#[derive(Resource, Default)]
struct StrideCapture {
    frame: u32,
    last: Option<std::time::Instant>,
    samples: Vec<f32>,
    lite: bool,
}

fn stride_capture(
    mut replay: ResMut<StrideCapture>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut camera: Query<&mut world_view::FollowCamera>,
    session: Res<GameSession>,
    player: Query<&anims::CharAnimState, With<world_view::Player>>,
) {
    if replay.lite {
        keys.press(KeyCode::F8);
        replay.lite = false;
    }
    if replay.frame == 0 {
        return;
    }
    let now = std::time::Instant::now();
    if let Some(before) = replay.last.replace(now) {
        replay.samples.push((now - before).as_secs_f32() * 1000.);
    }
    match replay.frame {
        1 => {
            if let Ok(mut cam) = camera.single_mut() {
                cam.yaw = -std::f32::consts::FRAC_PI_4;
            }
        }
        24 => {
            keys.press(KeyCode::KeyW);
            keys.press(KeyCode::KeyD);
        }
        63 => keys.press(KeyCode::ShiftLeft),
        90 => {
            replay.samples.sort_by(f32::total_cmp);
            if let Ok(st) = player.single() {
                println!(
                    "Playtest p50={:.1} ms p95={:.1} ms, {:?}, pos {:?}",
                    replay.samples[44], replay.samples[84], st.desired, session.player_pos
                );
            }
        }
        _ => {}
    }
    replay.frame += 1;
}

fn main() {
    let mut session = GameSession::init();
    session.apply_debug_env();

    let mut app = App::new();
    if std::env::var_os("INFO_LOKER_CAPTURE").is_some() {
        // Deterministic trip checkpoints, independent of shader compilation time.
        let seconds = match std::env::var("INFO_LOKER_DEBUG").as_deref() {
            Ok(mode @ ("stride" | "stride_lite")) => {
                app.insert_resource(StrideCapture {
                    lite: mode == "stride_lite",
                    ..default()
                });
                app.add_systems(
                    Update,
                    stride_capture
                        .before(world_view::toggle_detail)
                        .before(ui::handle_game_input),
                );
                Some(239. / 60.)
            }
            Ok("pelanggan") => Some(3.90),
            Ok("pintu") => Some(13.24),
            Ok("kedatangan") => Some(5.93),
            _ => None,
        };
        if let Some(t) = seconds {
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(t / 239.),
            ));
        }
    }
    if session.debug_mode && std::env::var_os("INFO_LOKER_CAPTURE").is_some() {
        app.add_systems(Update, capture_debug_frame.after(stride_capture));
    }
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "INFO LOKER: Kota Gemah Ripah".into(),
                    resolution: (1280, 720).into(),
                    focused: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: resolve_assets_dir(),
                ..default()
            }),
        MaterialPlugin::<world_view::Sky>::default(),
        MaterialPlugin::<procedural::ShaftMat>::default(),
        FrameTimeDiagnosticsPlugin::default(),
        creator::studio_plugin,
        overworld::plugin,
    ))
    .insert_resource(ClearColor(Color::srgb(0.68, 0.82, 0.94)))
    .insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.84, 0.90, 1.0),
        brightness: 215.0,
        ..default()
    })
    .insert_resource(session)
    .insert_resource(bevy::light::DirectionalLightShadowMap { size: 2048 })
    .init_resource::<motion::Contacts>()
    .init_resource::<navigation::Route>()
    .init_resource::<jakarta::Lesson>()
    .init_resource::<sleep::SleepSeq>()
    .init_resource::<world_view::EatingSeq>()
    .init_resource::<world_view::TrafficSignal>()
    .init_resource::<world_view::PoliceIncident>()
    .init_resource::<ambulance::AngkotPaxState>()
    .init_resource::<ambulance::LiveSpeechBubbles>()
    .init_resource::<anims::HeroStepSync>()
    .init_resource::<creator::HeroAppearance>()
    .init_resource::<creator::CreatorState>()
    .init_resource::<weather_fx::WeatherTimers>()
    .init_resource::<ui::PhoneSlideAnim>()
    .init_resource::<sfx::SpatialAudioState>()
    .init_resource::<sfx::SpatialSfxQueue>()
    .add_systems(
        Startup,
        (
            world_view::setup_world,
            weather_fx::setup_weather_fx,
            district_theme::setup_district_themes,
            ambulance::setup_ambulance_and_pax,
            navigation::setup,
            jakarta::setup,
            sleep::setup_kos_bedroom,
            creator::setup_creator_studio.before(world_view::setup_world),
            ui::setup_ui,
            sfx::setup_sfx,
        ),
    )
    .add_systems(
        Update,
        (
            anims::link_char_anim_players,
            ui::handle_game_input,
            (
                district_theme::sync_district_themes,
                motion::collect_contacts,
            )
                .chain(),
            (world_view::toggle_detail, world_view::sync_cursor_grab).chain(),
            world_view::move_player_angkot_and_camera,
            world_view::update_traffic_signals,
            world_view::update_police_patrol,
            world_view::update_world_life,
            world_view::upgrade_realistic_materials,
            parking::update,
            parking::animate_doors,
            parking::link_helmets,
            (jakarta::update, effects::update).chain(),
            (sleep::animate_room_props, sleep::update_sleep_cutscene).chain(),
            (
                creator::handle_creator_input,
                creator::sync_hero_appearance,
                creator::update_creator_camera,
                creator::rebuild_creator_ui,
            )
                .chain(),
            (
                anims::update_char_animations,
                anims::link_eyes,
                anims::blink,
            )
                .chain(),
            (
                weather_fx::update_weather_fx,
                ambulance::update_ambulance_and_pax,
                world_view::update_street_speech,
                procedural::update_foliage_and_puddles,
                world_view::update_daylight,
            )
                .chain(),
            (navigation::update, ui::update_minimap_dots, ui::route_dots).chain(),
            (
                ui::update_park_bubbles,
                ui::update_world_speech_bubbles,
                ui::update_opening_ui,
                ui::update_hud,
                ui::update_goal_hud,
                ui::update_achievement_banner,
                ui::animate_buttons,
                ui::rebuild_modal_ui,
                ui::animate_phone_popup,
                ui::update_board_selection_ui,
                ui::animate_board_flyers,
                sfx::sync_audio_and_window,
                sfx::flush_sfx,
            )
                .chain(),
        )
            .chain()
            .run_if(overworld::city),
    )
    .add_systems(
        PostUpdate,
        parking::helmets
            .after(bevy::app::AnimationSystems)
            .before(bevy::transform::TransformSystems::Propagate),
    )
    .add_systems(Update, save_on_close)
    .run();
}
