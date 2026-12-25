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

fn main() {
    let session = GameSession::init();
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "INFO LOKER — Kota Gemah Ripah".into(),
                    resolution: (1280, 720).into(),
                    focused: true,
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin::default(),
        ))
        // Langit sore tropis hangat
        .insert_resource(ClearColor(Color::srgb(0.86, 0.72, 0.56)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.94, 0.85),
            brightness: 300.0,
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
                ui::handle_game_input,
                world_view::sync_cursor_grab,
                world_view::move_player_and_camera,
                world_view::update_ambient_traffic,
                world_view::sync_player_uniform_color,
                ui::update_hud,
                ui::rebuild_modal_ui,
                ui::animate_shift_gauge,
                sfx::flush_sfx,
            )
                .chain(),
        )
        .run();
}
