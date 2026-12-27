//! Mask incomplete rigs while the renderer prepares skin, world, and garment shaders.
use super::*;
use bevy::render::{Render, RenderApp, render_resource::PipelineCache};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

#[derive(Resource, Clone)]
pub struct Prepared {
    pub ready: Arc<AtomicBool>,
    pub waiting: Arc<AtomicUsize>,
}

impl Default for Prepared {
    fn default() -> Self {
        Self {
            ready: Arc::new(AtomicBool::new(false)),
            waiting: Arc::new(AtomicUsize::new(1)),
        }
    }
}

/// Gerbang sinkronisasi boot visual dan audio:
/// audio tetap senyap sampai pipeline shader awal selesai dan layar 3D tampil.
#[derive(Resource, Debug, Clone)]
pub struct VisualBootState {
    pub ready: bool,
    pub audio_fade: f32,
    pub frames: u32,
    pub stable: u32,
}

impl Default for VisualBootState {
    fn default() -> Self {
        let capture = std::env::var_os("INFO_LOKER_CAPTURE").is_some();
        Self {
            ready: capture,
            audio_fade: if capture { 1.0 } else { 0.0 },
            frames: 0,
            stable: 0,
        }
    }
}

#[derive(Component)]
struct Curtain;
#[derive(Component)]
struct BootSplash;
#[derive(Component)]
struct BootStatusText;

pub fn studio_plugin(app: &mut App) {
    let flag = Prepared::default();
    app.insert_resource(flag.clone())
        .init_resource::<VisualBootState>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (update_boot_splash, mask.after(sync_hero_appearance)),
        );
    app.sub_app_mut(RenderApp)
        .insert_resource(flag)
        .add_systems(Render, check);
}

fn check(cache: Res<PipelineCache>, ready: Res<Prepared>, mut n: Local<u32>) {
    let waiting = cache.waiting_pipelines().count();
    *n += 1;
    if std::env::var_os("INFO_LOKER_DIAG").is_some() && (*n).is_multiple_of(30) {
        eprintln!("[DIAG] render_frame={} waiting_pipelines={}", *n, waiting);
    }
    ready.waiting.store(waiting, Ordering::Release);
    ready.ready.store(waiting == 0, Ordering::Release);
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, boot: Res<VisualBootState>) {
    let bold: Handle<Font> = assets.load("fonts/Poppins-Bold.ttf");
    let body: Handle<Font> = assets.load("fonts/Poppins-Regular.ttf");
    // Tirai loading awal pada Frame 1: mencegah layar hitam kosong dan menahan audio.
    commands
        .spawn((
            BootSplash,
            GlobalZIndex(220),
            if boot.ready {
                Visibility::Hidden
            } else {
                Visibility::Visible
            },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.055, 0.095, 0.115)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("INFO LOKER"),
                TextFont {
                    font: bold.clone().into(),
                    font_size: FontSize::Px(42.),
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.78, 0.24)),
            ));
            p.spawn((
                Text::new("KOTA GEMAH RIPAH"),
                TextFont {
                    font: body.clone().into(),
                    font_size: FontSize::Px(15.),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.85, 0.88)),
            ));
            p.spawn((
                BootStatusText,
                Text::new("Menyiapkan grafis kota & shader..."),
                TextFont {
                    font: body.into(),
                    font_size: FontSize::Px(14.),
                    ..default()
                },
                TextColor(Color::srgb(0.45, 0.90, 0.76)),
            ));
        });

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
                    font: bold.into(),
                    font_size: FontSize::Px(19.),
                    ..default()
                },
                TextColor(Color::srgb(0.37, 0.92, 0.75)),
            ));
        });
}

fn update_boot_splash(
    time: Res<Time>,
    prepared: Res<Prepared>,
    mut boot: ResMut<VisualBootState>,
    mut splash_q: Query<&mut Visibility, With<BootSplash>>,
    mut status_q: Query<&mut Text, With<BootStatusText>>,
) {
    if boot.ready {
        boot.audio_fade = (boot.audio_fade + time.delta_secs() * 1.25).min(1.0);
        for mut vis in &mut splash_q {
            *vis = Visibility::Hidden;
        }
        return;
    }
    boot.frames += 1;
    let waiting = prepared.waiting.load(Ordering::Acquire);
    if boot.frames >= 8 && waiting == 0 {
        boot.stable += 1;
    } else {
        boot.stable = 0;
    }
    if boot.stable >= 4 || boot.frames >= 480 {
        boot.ready = true;
        for mut vis in &mut splash_q {
            *vis = Visibility::Hidden;
        }
    } else {
        for mut vis in &mut splash_q {
            *vis = Visibility::Visible;
        }
        for mut txt in &mut status_q {
            txt.0 = if waiting > 0 {
                format!("Menyiapkan grafis Kota Gemah Ripah ({waiting} shader tersisa)...")
            } else {
                "Menyelaraskan dunia & pencahayaan...".into()
            };
        }
    }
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
    if !slots.is_empty() && ready.ready.load(Ordering::Acquire) {
        status.stable += 1;
    } else {
        status.stable = 0;
    }
    status.done = status.stable >= 8 || status.frames >= 1800;
    **cover = if status.done {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_splash_mutes_audio_until_shaders_ready() {
        let mut app = App::new();
        let prep = Prepared::default();
        app.init_resource::<Time>()
            .insert_resource(prep.clone())
            .insert_resource(VisualBootState {
                ready: false,
                audio_fade: 0.0,
                frames: 0,
                stable: 0,
            })
            .add_systems(Update, update_boot_splash);
        let splash = app
            .world_mut()
            .spawn((BootSplash, Visibility::Visible))
            .id();
        // While pipelines are still compiling, audio_fade stays 0 and splash stays visible
        for _ in 0..12 {
            app.update();
        }
        let b = app.world().resource::<VisualBootState>();
        assert!(!b.ready);
        assert_eq!(b.audio_fade, 0.0);
        assert_eq!(
            *app.world().get::<Visibility>(splash).unwrap(),
            Visibility::Visible
        );

        // Once waiting pipelines hit 0 for 4 stable frames, splash hides & audio fades in
        prep.waiting.store(0, Ordering::Release);
        for _ in 0..6 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(50));
            app.update();
        }
        let b = app.world().resource::<VisualBootState>();
        assert!(b.ready);
        assert!(b.audio_fade > 0.0);
        assert_eq!(
            *app.world().get::<Visibility>(splash).unwrap(),
            Visibility::Hidden
        );
    }
}
