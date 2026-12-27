//! Mask incomplete rigs while the renderer prepares skin and garment shaders.
use super::*;
use bevy::render::{Render, RenderApp, render_resource::PipelineCache};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Resource, Clone, Default)]
struct Prepared(Arc<AtomicBool>);
#[derive(Component)]
struct Curtain;

pub fn studio_plugin(app: &mut App) {
    let flag = Prepared::default();
    app.insert_resource(flag.clone())
        .add_systems(Startup, setup)
        .add_systems(Update, mask.after(sync_hero_appearance));
    app.sub_app_mut(RenderApp)
        .insert_resource(flag)
        .add_systems(Render, check);
}

fn check(cache: Res<PipelineCache>, ready: Res<Prepared>) {
    ready.0.store(
        cache.waiting_pipelines().next().is_none(),
        Ordering::Release,
    );
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands
        .spawn((
            Curtain,
            GlobalZIndex(100),
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.035, 0.085, 0.1)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("Menyiapkan Ruang Gaya ..."),
                TextFont {
                    font: assets.load("fonts/Poppins-Bold.ttf").into(),
                    font_size: FontSize::Px(19.),
                    ..default()
                },
                TextColor(Color::srgb(0.37, 0.92, 0.75)),
            ));
        });
}

#[derive(Default)]
struct Loading {
    gender: Option<bool>,
    frames: u32,
    stable: u32,
    done: bool,
}

fn mask(
    session: Res<GameSession>,
    ap: Res<HeroAppearance>,
    ready: Res<Prepared>,
    mut status: Local<Loading>,
    slots: Query<&Children, With<CreatorModelSlot>>,
    mut cover: Single<&mut Visibility, With<Curtain>>,
) {
    if session.phase != GamePhase::CharCreator {
        **cover = Visibility::Hidden;
        status.gender = None;
        return;
    }
    if status.gender != Some(ap.female) {
        *status = Loading {
            gender: Some(ap.female),
            ..default()
        };
    }
    if status.done {
        return;
    }
    status.frames += 1;
    if !slots.is_empty() && ready.0.load(Ordering::Acquire) {
        status.stable += 1;
    } else {
        status.stable = 0;
    }
    // Account for pipelined frames between scene creation and shader requests.
    // Always allow exit even if a device never finishes unrelated pipelines.
    status.done = status.stable >= 8 || status.frames >= 600;
    **cover = if status.done {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
}
