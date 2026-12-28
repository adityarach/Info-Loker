//! Reproducible F10 camera for the desktop visual baseline. Only registered
//! in an explicit offline debug session. No screenshot I/O during timings.
use super::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

const SECONDS: f64 = 60.;
const RATE: usize = 20;
const RUNS: usize = 3;

// Seconds, east/south metres from the intersection, yaw clockwise from north.
// Follow the western carriageway of RS Fatmawati, then turn into Banjarsari IV.
const ROUTE: &[(f64, f64, f64, f32)] = &[
    (0., -11.7, 7., 1.9),
    (9., -10.6, -26.1, -0.5),
    (21., -11., -68.8, -3.),
    (29., -13., -97.9, -12.),
    (35., -12.7, -117.9, -24.),
    (40., -12.3, -136., -4.),
    (45., -11.9, -154.4, -15.),
    (46., -12., -158., -41.),
    (47., -14., -160.5, -68.),
    (49., -21., -161.1, -83.),
    (60., -61., -166., -83.),
];

pub(super) fn pose(seconds: f64) -> (DVec2, f32) {
    let i = ROUTE
        .partition_point(|p| p.0 < seconds)
        .clamp(1, ROUTE.len() - 1);
    let (t, x, y, yaw) = ROUTE[i - 1];
    let (end, u, v, heading) = ROUTE[i];
    let f = ((seconds - t) / (end - t)).clamp(0., 1.);
    let pos = DVec2::new(x, y).lerp(DVec2::new(u, v), f);
    let scale = CELL as f64 * 6.29194_f64.to_radians().cos();
    (
        project(106.79530, -6.29194) + pos / scale,
        (yaw + (heading - yaw) * f as f32).to_radians(),
    )
}

enum Mode {
    Timing,
    Movie(PathBuf),
    Still(PathBuf, (DVec2, f32, f32, f32)),
}

#[derive(Resource)]
struct Replay {
    mode: Mode,
    warm: Option<Instant>,
    start: Option<Instant>,
    previous: Option<Instant>,
    pass: usize,
    frames: usize,
    saved: usize,
    samples: Vec<(f64, f64, IVec2, usize, bool)>,
}

pub(super) fn plugin(app: &mut App) {
    let Ok(mode) = std::env::var("INFO_LOKER_REPLAY") else {
        return;
    };
    if std::env::var("INFO_LOKER_DEBUG").as_deref() != Ok("overworld_Jakarta")
        || std::env::var_os("INFO_LOKER_OFFLINE").is_none()
        || std::env::var_os("INFO_LOKER_CAPTURE").is_some()
    {
        return;
    }
    let output =
        || PathBuf::from(std::env::var_os("INFO_LOKER_FRAMES").expect("missing frame directory"));
    let mode = match mode.as_str() {
        "timing" => Mode::Timing,
        "movie" => {
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_secs_f64(1. / RATE as f64),
            ));
            Mode::Movie(output())
        }
        "still" => Mode::Still(
            output(),
            parse_view(&std::env::var("INFO_LOKER_VIEW").unwrap(), 1.74)
                .expect("invalid replay view"),
        ),
        _ => return,
    };
    app.insert_resource(Replay {
        mode,
        warm: None,
        start: None,
        previous: None,
        pass: 1,
        frames: 0,
        saved: 0,
        samples: Vec::with_capacity(12000),
    })
    .add_systems(
        Update,
        play.after(controls)
            .before(stream)
            .run_if(|a: Res<Atlas>| a.active),
    );
}

fn play(
    mut cmd: Commands,
    mut a: ResMut<Atlas>,
    mut replay: ResMut<Replay>,
    view: Query<&Projection, With<effects::MainView>>,
    window: Single<&Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let r = &mut *replay;
    let now = Instant::now();
    let t = match r.mode {
        Mode::Timing => r.start.map_or(0., |start| (now - start).as_secs_f64()),
        _ => r.frames as f64 / RATE as f64,
    };
    let (pos, yaw) = pose(t);
    let (pos, alt, yaw, pitch) = match r.mode {
        Mode::Still(_, v) => v,
        _ => (pos, 1.74, yaw, 3_f32.to_radians()),
    };
    a.pos = pos;
    a.alt = alt;
    a.yaw = yaw;
    a.pitch = pitch;
    a.walking = alt < 3.;
    a.velocity = Vec2::ZERO;
    let ready = a.index_mode
        && a.plan.center == Some(pos.as_ivec2())
        && a.plan.settled
        && a.visible.len() == 49
        && a.jobs.is_empty()
        && a.local.ready();
    if r.start.is_none() {
        if !ready {
            r.warm = None;
            return;
        }
        if (now - *r.warm.get_or_insert(now)).as_secs_f32() < 5. {
            return;
        }
        let Ok(Projection::Perspective(lens)) = view.single() else {
            return;
        };
        println!(
            "READY,{},{},{},{:.5},{:.7},{:.7},{:.2},{:.3},{:.3},{}",
            r.pass,
            window.physical_width(),
            window.physical_height(),
            lens.fov.to_degrees(),
            coord(pos).y,
            coord(pos).x,
            alt,
            yaw.to_degrees(),
            pitch.to_degrees(),
            a.walkable(pos)
        );
        r.start = Some(now);
    }
    match &r.mode {
        Mode::Timing => {
            // Attribute the elapsed interval to the pose submitted last frame.
            if let Some(prev) = r.previous.replace(now) {
                let dt = (now - prev).as_secs_f64();
                let last = (prev - r.start.unwrap()).as_secs_f64();
                r.samples.push((
                    last,
                    dt * 1000.,
                    a.plan.center.unwrap(),
                    a.visible.len(),
                    a.plan.settled,
                ));
            }
            if t >= SECONDS {
                let mut rows = String::new();
                use std::fmt::Write;
                for &(sec, ms, cell, visible, settled) in &r.samples {
                    writeln!(
                        rows,
                        "FRAME,{},{sec:.6},{ms:.5},{},{},{visible},{}",
                        r.pass, cell.x, cell.y, settled as u8
                    )
                    .unwrap();
                }
                print!("{rows}");
                if r.pass == RUNS {
                    exit.write(AppExit::Success);
                }
                r.samples.clear();
                r.previous = None;
                r.start = None;
                r.warm = None;
                r.pass += 1;
            }
        }
        Mode::Still(dir, _) | Mode::Movie(dir) => {
            let total = if matches!(r.mode, Mode::Still(..)) {
                1
            } else {
                RATE * SECONDS as usize
            };
            if r.frames < total {
                cmd.spawn(Screenshot::primary_window())
                    .observe(save_to_disk(dir.join(format!("{:04}.png", r.frames))))
                    .observe(|_: On<ScreenshotCaptured>, mut state: ResMut<Replay>| {
                        state.saved += 1
                    });
                r.frames += 1;
            }
            if r.saved == total {
                exit.write(AppExit::Success);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_path_is_continuous_and_crosses_one_cell_edge() {
        assert_eq!(ROUTE.last().unwrap().0, SECONDS);
        let start = pose(0.).0.as_ivec2();
        let mut last = pose(0.);
        let mut edges = 0;
        for i in 1..=RATE * SECONDS as usize {
            let cur = pose(i as f64 / RATE as f64);
            assert!(cur.0.distance(last.0) * (CELL as f64) < 0.20);
            assert!((cur.1 - last.1).abs().to_degrees() < 1.5);
            edges += usize::from(cur.0.as_ivec2() != last.0.as_ivec2());
            last = cur;
        }
        assert_eq!(edges, 1);
        assert_eq!(last.0.as_ivec2(), start - IVec2::Y);
        assert!(parse_view("-6.29194,106.79530 1.74 0 3", 1.74).is_some());
        assert!(debug_view("-6.29194,106.79530 1.74 0 3").is_none());
    }
}
