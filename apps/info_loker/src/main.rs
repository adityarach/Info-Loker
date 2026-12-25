//! INFO LOKER — Entry point game 3D Bevy 0.20.1.

mod mesh_gen;
mod minigame;
mod sfx;
mod state;
mod textures;
mod ui;
mod world_view;

use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::prelude::*;
use state::GameSession;
use std::path::PathBuf;

/// Temukan path absolut folder `assets/` (Bevy menyelesaikan path relatif terhadap lokasi exe!).
fn resolve_assets_dir() -> String {
    if let Ok(exe) = std::env::current_exe()
        && let Some(p) = exe.ancestors().nth(3)
    {
        let beside = p.join("assets");
        if beside.is_dir() {
            return beside.to_string_lossy().into_owned();
        }
    }
    for candidate in ["apps/info_loker/assets", "assets"] {
        let p = PathBuf::from(candidate);
        if p.is_dir()
            && let Ok(abs) = std::fs::canonicalize(p)
        {
            return abs.to_string_lossy().into_owned();
        }
    }
    "assets".to_string()
}

fn main() {
    let mut session = GameSession::init();
    session.apply_debug_env();

    App::new()
        .add_plugins((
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
            FrameTimeDiagnosticsPlugin::default(),
        ))
        .insert_resource(ClearColor(Color::srgb(0.68, 0.82, 0.94)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.96, 0.88),
            brightness: 760.0,
            ..default()
        })
        .insert_resource(session)
        .add_systems(
            Startup,
            (world_view::setup_world, ui::setup_ui, sfx::setup_sfx),
        )
        .add_systems(
            Update,
            (
                world_view::tag_character_bones,
                ui::handle_game_input,
                world_view::sync_cursor_grab,
                world_view::move_player_and_camera,
                world_view::update_ambient_traffic,
                world_view::animate_human_bones,
                world_view::update_daylight,
                ui::update_minimap_dots,
                ui::update_hud,
                ui::rebuild_modal_ui,
                ui::update_board_selection_ui,
                ui::animate_board_flyers,
                ui::animate_shift_gauge,
                sfx::flush_sfx,
            )
                .chain(),
        )
        .run();
}
