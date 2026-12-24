//! INFO LOKER — Entry point game 3D Bevy 0.20.1.

mod mesh_gen;
mod minigame;
mod state;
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
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(1.0, 0.95, 0.88),
            brightness: 280.0,
            ..default()
        })
        .insert_resource(session)
        .add_systems(Startup, (world_view::setup_world, ui::setup_ui))
        .add_systems(
            Update,
            (
                ui::handle_game_input,
                world_view::move_player_and_camera,
                world_view::update_ambient_traffic,
                world_view::sync_player_uniform_color,
                ui::render_ui_text,
            )
                .chain(),
        )
        .run();
}
