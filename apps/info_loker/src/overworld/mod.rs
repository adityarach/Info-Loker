//! National, player-centred desktop overworld. Coordinates are f64 in units
//! of eight cells per z14 Web Mercator tile until the final camera transform.
mod benchmark;
mod data;
mod effects;
mod geofabrik;
mod local_index;
use osm_baker::partition::{self, Cell, RADIUS};
mod materials;
mod mesh;
mod mvt;
use crate::{
    state::{GamePhase, GameSession},
    ui::UiFonts,
    world_view::FollowCamera,
};
use bevy::{
    camera::visibility::RenderLayers,
    input::{
        keyboard::KeyboardInput,
        mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    },
    math::DVec2,
    prelude::*,
    tasks::{AsyncComputeTaskPool, IoTaskPool, Task, block_on, poll_once},
    window::{CursorGrabMode, CursorOptions},
};
use std::{collections::HashMap, sync::Arc};

const TILE: f32 = 2445.9849;
const CELL: f32 = TILE / 8.;
const WORLD: f64 = partition::WORLD as f64;
const OFFSET: DVec2 = DVec2::new(97. * 1024., 61. * 1024.);
const SIZE: Vec2 = Vec2::new(4608., 2048.);
fn project(lon: f64, lat: f64) -> DVec2 {
    DVec2::from_array(partition::project(lon, lat))
}
fn coord(p: DVec2) -> DVec2 {
    DVec2::new(
        p.x * 360. / WORLD - 180.,
        (std::f64::consts::PI * (1. - p.y * 2. / WORLD))
            .sinh()
            .atan()
            .to_degrees(),
    )
}
fn local(p: DVec2, k: IVec2) -> Vec2 {
    (p - k.as_dvec2() * 8.).as_vec2() * CELL
}

#[derive(Component)]
struct National;
#[derive(Component)]
struct MapImage;
#[derive(Component)]
struct Dot(usize);
#[derive(Component)]
struct Header;
#[derive(Component)]
struct Hint;
#[derive(Component)]
struct Credit;
#[derive(Component)]
struct Reticle;

type TileTask = Task<Arc<data::Tile>>;
struct MeshJob {
    lod: mesh::Lod,
    task: Task<mesh::Chunk>,
}

#[derive(Default)]
struct StreamPlan {
    center: Option<IVec2>,
    anchor: IVec2,
    cells: Vec<IVec2>,
    settled: bool,
}

impl StreamPlan {
    fn update(&mut self, pos: DVec2) {
        let center = pos.as_ivec2();
        // Move the LOD bands only after crossing the boundary by ~30 m.
        // The data window always follows the player's actual cell.
        let mut anchor = self.anchor;
        for axis in 0..2 {
            if self.center.is_none() || (pos[axis] - (anchor[axis] as f64 + 0.5)).abs() > 0.6 {
                anchor[axis] = center[axis];
            }
        }
        if self.center != Some(center) || self.anchor != anchor {
            self.settled = false;
        }
        if self.center != Some(center) {
            let cell = Cell {
                x: center.x as u32,
                y: center.y as u32,
            };
            self.cells = cell
                .window(RADIUS)
                .unwrap_or_default()
                .into_iter()
                .map(|k| IVec2::new(k.x as i32, k.y as i32))
                .collect();
            self.center = Some(center);
        }
        self.anchor = anchor;
    }
}

struct Visible {
    lod: mesh::Lod,
    water: Vec<Vec<Vec2>>,
    water_level: Option<f32>,
    trunks: Vec<Vec2>,
    posts: Vec<Vec2>,
    entity: Entity,
    blocks: Vec<mesh::Footprint>,
    crossings: mesh::Crossings,
    streets: usize,
}
#[derive(Resource)]
pub struct Atlas {
    local: local_index::LocalIndex,
    index_mode: bool,
    active: bool,
    map: bool,
    places: Vec<(&'static str, &'static str, DVec2)>,
    index: usize,
    pos: DVec2,
    focus: DVec2,
    zoom: f32,
    entry: Option<String>,
    notice: String,
    tiles: HashMap<IVec2, Arc<data::Tile>>,
    loading: HashMap<IVec2, TileTask>,
    plan: StreamPlan,
    jobs: HashMap<IVec2, MeshJob>,
    visible: HashMap<IVec2, Visible>,
    material: Handle<StandardMaterial>,
    effects: effects::Effects,
    yaw: f32,
    pitch: f32,
    alt: f32,
    ground: Option<f32>,
    walking: bool,
    velocity: Vec2,
    debug: Option<String>,
}

impl Default for Atlas {
    fn default() -> Self {
        let places = data::places();
        let index = places.iter().position(|p| p.1 == "Jakarta").unwrap();
        Self {
            local: default(),
            index_mode: false,
            active: false,
            map: true,
            pos: places[index].2,
            places,
            index,
            focus: OFFSET + SIZE.as_dvec2() * 2.,
            zoom: 1.,
            entry: None,
            notice: String::new(),
            tiles: default(),
            loading: default(),
            plan: default(),
            jobs: default(),
            visible: default(),
            material: default(),
            effects: default(),
            yaw: 0.34,
            pitch: 0.43,
            alt: 154.,
            ground: None,
            walking: false,
            velocity: Vec2::ZERO,
            debug: std::env::var("INFO_LOKER_DEBUG")
                .ok()
                .filter(|s| s.starts_with("overworld")),
        }
    }
}

pub fn city(a: Res<Atlas>) -> bool {
    !a.active
}
pub fn plugin(app: &mut App) {
    effects::plugin(app);
    benchmark::plugin(app);
    app.init_resource::<Atlas>()
        .add_systems(PreUpdate, toggle.after(bevy::input::InputSystems))
        .add_systems(
            Update,
            (controls, stream, draw)
                .chain()
                .run_if(|a: Res<Atlas>| a.active),
        );
}

fn layer() -> RenderLayers {
    RenderLayers::layer(29)
}
fn absolute() -> Node {
    Node {
        position_type: PositionType::Absolute,
        ..default()
    }
}
fn font(f: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: f.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}
fn hud(commands: &mut Commands, cam: Entity, fonts: &UiFonts, assets: &AssetServer, places: usize) {
    let root = (
        National,
        UiTargetCamera(cam),
        GlobalZIndex(1000),
        Node {
            width: percent(100),
            height: percent(100),
            ..absolute()
        },
    );
    commands.spawn(root).with_children(|parent|{
        parent.spawn((MapImage,absolute(),ImageNode::new(assets.load("indonesia/atlas.png"))));
        for i in 0..places{
            parent.spawn((Dot(i),Node{border_radius:BorderRadius::all(px(20)),..absolute()},BackgroundColor(Color::WHITE)));
        }
        parent.spawn((Reticle,Node{border_radius:BorderRadius::all(px(20)),..absolute()},BackgroundColor(Color::NONE),BorderColor::all(Color::WHITE)));
        let bg=BackgroundColor(Color::srgba(0.018,0.068,0.099,0.94));
        parent.spawn((Header,Node{left:px(18),top:px(15),padding:UiRect::axes(px(18),px(9)),..absolute()},
            bg,Text::new(""),font(&fonts.bold,17.),TextColor(Color::srgb(1.,0.84,0.43))));
        parent.spawn((Hint,Node{left:px(18),bottom:px(35),padding:UiRect::axes(px(16),px(9)),..absolute()},
            bg,Text::new(""),font(&fonts.body,14.),TextColor(Color::WHITE)));
        parent.spawn((Credit,Node{left:px(18),bottom:px(6),padding:UiRect::axes(px(9),px(3)),..absolute()},bg,
            Text::new("© OpenStreetMap contributors   •   ODbL 1.0   •   www.openstreetmap.org/copyright     |     OpenFreeMap / OpenMapTiles     |     DEM Mapzen / USGS / NOAA"),
            font(&fonts.body,11.),TextColor(Color::srgb(0.75,0.88,0.90))));
    });
}

#[allow(clippy::too_many_arguments)]
fn toggle(
    mut commands: Commands,
    mut a: ResMut<Atlas>,
    session: Res<GameSession>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city_cam: Query<(Entity, &mut Camera), With<FollowCamera>>,
    entities: Query<Entity, With<National>>,
    mut cursor: Single<&mut CursorOptions>,
    fonts: Res<UiFonts>,
    assets: Res<AssetServer>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut ready: Local<bool>,
    mut actions: ResMut<crate::ui::PendingUiActions>,
) {
    if !*ready {
        *ready = true;
        return;
    }
    let debug = a.debug.take();
    let esc = keys.just_pressed(KeyCode::Escape);
    if debug.is_none()
        && !keys.just_pressed(KeyCode::F10)
        && !(a.active && a.map && a.entry.is_none() && esc)
    {
        return;
    }
    let Ok((old, mut camera)) = city_cam.single_mut() else {
        return;
    };
    if a.active {
        actions.0.clear();
        keys.clear_just_pressed(KeyCode::Escape);
        camera.is_active = true;
        commands.entity(old).remove::<IsDefaultUiCamera>();
        for id in &entities {
            commands.entity(id).despawn();
        }
        a.active = false;
        a.local = default();
        a.plan = default();
        a.visible.clear();
        a.jobs.clear();
        a.tiles.clear();
        a.loading.clear();
        a.entry = None;
        a.map = true;
        a.notice.clear();
        return;
    }
    if debug.is_none()
        && !matches!(
            session.phase,
            GamePhase::Playing
                | GamePhase::Menu
                | GamePhase::Pause
                | GamePhase::Map
                | GamePhase::Opening
        )
    {
        return;
    }
    a.active = true;
    if let Some(mode) = debug {
        a.map = mode == "overworld_map";
        if let Some(i) = mode
            .split_once('_')
            .and_then(|(_, s)| a.places.iter().position(|p| p.1.eq_ignore_ascii_case(s)))
        {
            a.index = i;
            a.pos = a.places[i].2;
        }
        // Repeatable visual QA from the same street without modifying saves.
        if let Ok(view) = std::env::var("INFO_LOKER_VIEW")
            && let Some((p, alt, yaw, pitch)) = debug_view(&view)
        {
            a.select(p);
            a.alt = alt;
            a.yaw = yaw;
            a.pitch = pitch;
        }
    }
    camera.is_active = false;
    commands.entity(old).insert(IsDefaultUiCamera);
    cursor.grab_mode = CursorGrabMode::None;
    cursor.visible = true;
    if a.material == Handle::default() {
        a.material = mats.add(materials::material(&mut images));
    }
    let cam = commands
        .spawn((
            National,
            Camera3d::default(),
            effects::MainView,
            layer(),
            Camera {
                clear_color: ClearColorConfig::Custom(Color::srgb(0.045, 0.145, 0.205)),
                ..default()
            },
            DistanceFog {
                color: Color::srgb(0.69, 0.82, 0.91),
                falloff: FogFalloff::Linear {
                    start: 340.,
                    end: 850.,
                },
                ..default()
            },
        ))
        .id();
    commands.spawn((
        National,
        layer(),
        DirectionalLight {
            illuminance: 5700.,
            shadow_maps_enabled: true,
            ..default()
        },
        bevy::light::CascadeShadowConfigBuilder {
            first_cascade_far_bound: 48.,
            maximum_distance: 685.,
            num_cascades: 4,
            ..default()
        }
        .build(),
        Transform::from_xyz(0.82, 0.79, 0.36).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    hud(&mut commands, cam, &fonts, &assets, a.places.len());
}

fn map_size(window: &Window) -> Vec2 {
    SIZE * ((window.width() - 36.) / SIZE.x)
        .min((window.height() - 160.) / SIZE.y)
        .max(0.01)
}
fn center(window: &Window) -> Vec2 {
    window.size() * 0.5 - Vec2::Y * 10.
}
impl Atlas {
    fn select(&mut self, p: DVec2) {
        if !data::inside(p) {
            self.notice = "Titik di luar batas Indonesia".into();
            return;
        }
        self.pos = p;
        self.notice.clear();
        self.velocity = Vec2::ZERO;
        self.index = self
            .places
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.2.distance_squared(p).total_cmp(&b.2.distance_squared(p)))
            .unwrap()
            .0;
        if self.zoom > 1. {
            self.focus = p
        }
    }
    fn scale(&self) -> f32 {
        coord(self.pos).y.to_radians().cos() as f32
    }
    fn walkable(&self, p: DVec2) -> bool {
        let k = p.as_ivec2();
        if !self.visible.contains_key(&k) || !self.tiles.get(&(k / 8)).is_some_and(|t| t.detailed) {
            return false;
        }
        let cell = &self.visible[&k];
        let pt = local(p, k / 8);
        if (!cell.crossings.footbridge(pt)
            && (mesh::submerged(&cell.water, pt) || cell.crossings.wet(pt)))
            || cell.crossings.obstructed(pt)
            || cell.posts.iter().any(|v| v.distance_squared(pt) < 0.13)
            || cell.trunks.iter().any(|v| v.distance_squared(pt) < 0.4)
        {
            return false;
        }
        !self.visible.iter().any(|(c, v)| {
            (*c - k).abs().max_element() <= 1 && mesh::blocked(&v.blocks, local(p, *c / 8))
        })
    }
    fn enter(&mut self) {
        self.map = false;
        self.ground = None;
        self.walking = false;
        self.alt = 154.;
        self.pitch = 0.43;
        self.velocity = Vec2::ZERO;
        self.notice.clear()
    }
}
fn debug_view(view: &str) -> Option<(DVec2, f32, f32, f32)> {
    parse_view(view, 3.)
}
fn parse_view(view: &str, min_altitude: f32) -> Option<(DVec2, f32, f32, f32)> {
    let mut fields = view.split_whitespace();
    let p = parse_point(fields.next()?)?;
    let altitude = fields.next()?.parse::<f32>().ok()?;
    let yaw = fields.next()?.parse::<f32>().ok()?.to_radians();
    let pitch = fields.next()?.parse::<f32>().ok()?.to_radians();
    (fields.next().is_none()
        && data::inside(p)
        && (min_altitude..=450.0).contains(&altitude)
        && yaw.is_finite()
        && (-0.9..=1.53).contains(&pitch))
    .then_some((p, altitude, yaw, pitch))
}

fn parse_point(s: &str) -> Option<DVec2> {
    let (lat, lon) = s.split_once(',')?;
    let lat: f64 = lat.trim().parse().ok()?;
    let lon: f64 = lon.trim().parse().ok()?;
    ((-90.0..90.0).contains(&lat) && (90.0..145.0).contains(&lon)).then(|| project(lon, lat))
}

#[allow(clippy::too_many_arguments)]
fn controls(
    mut a: ResMut<Atlas>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    mut input: MessageReader<KeyboardInput>,
    time: Res<Time>,
) {
    let hit = |k| keys.just_pressed(k);
    let axis = |p, m| keys.pressed(p) as i32 as f32 - keys.pressed(m) as i32 as f32;
    let dt = time.delta_secs().min(0.08);
    if let Some(text) = a.entry.as_mut() {
        for ev in input.read().filter(|e| e.state.is_pressed()) {
            if ev.key_code == KeyCode::Backspace {
                text.pop();
            }
            if let Some(chars) = &ev.text
                && text.len() < 35
            {
                text.extend(
                    chars
                        .chars()
                        .filter(|c| c.is_ascii_digit() || ".,- ".contains(*c)),
                )
            }
        }
        if hit(KeyCode::Escape) {
            a.entry = None
        } else if hit(KeyCode::Enter) {
            if let Some(p) = parse_point(text) {
                a.entry = None;
                a.select(p)
            } else {
                a.notice = "Format lintang, bujur salah".into()
            }
        }
        return;
    }
    input.clear();
    if a.map {
        if hit(KeyCode::KeyG) {
            a.entry = Some(String::new());
            a.notice.clear();
            return;
        }
        let d = hit(KeyCode::ArrowRight) as i32 - hit(KeyCode::ArrowLeft) as i32;
        if d != 0 {
            let idx = (a.index as i32 + d).rem_euclid(a.places.len() as i32);
            let p = a.places[idx as usize].2;
            a.select(p)
        }
        let size = map_size(&window);
        let cursor = window.cursor_position().map(|p| p - center(&window));
        if let Some(p) = cursor
            && p.abs().cmple(size * 0.5).all()
        {
            let point = a.focus + (p / size * SIZE * 4. / a.zoom).as_dvec2();
            if mouse.just_pressed(MouseButton::Left) {
                let near = a.places.iter().find(|e| {
                    ((e.2 - point).as_vec2() * size / SIZE * a.zoom * 0.25).length() < 7.
                });
                let dst = near.map_or(point, |e| e.2);
                a.select(dst)
            }
            if wheel.delta.y != 0. {
                a.zoom = (a.zoom * 2.0_f32.powf(wheel.delta.y.clamp(-1., 1.))).clamp(1., 32.);
                a.focus = point - (p / size * SIZE * 4. / a.zoom).as_dvec2();
            }
        }
        if mouse.pressed(MouseButton::Right) {
            let delta = (motion.delta / size * SIZE * 4. / a.zoom).as_dvec2();
            a.focus -= delta;
        }
        let half = (SIZE * 2. / a.zoom).as_dvec2();
        a.focus = a
            .focus
            .clamp(OFFSET + half, OFFSET + SIZE.as_dvec2() * 4. - half);
        if hit(KeyCode::Enter) && a.notice.is_empty() {
            a.enter()
        }
        return;
    }
    if hit(KeyCode::Escape) || hit(KeyCode::KeyM) {
        a.map = true;
        a.notice.clear();
        return;
    }
    if hit(KeyCode::KeyR) {
        a.tiles.retain(|_, t| t.detailed && t.precise);
        a.notice.clear();
    }
    if hit(KeyCode::KeyF) {
        if a.walking {
            a.walking = false;
            a.alt = 70.;
            a.pitch = 0.42;
            a.notice.clear()
        } else if a.walkable(a.pos) {
            a.velocity = Vec2::ZERO;
            a.walking = true;
            a.pitch = 0.;
            a.alt = 1.74;
            a.notice.clear()
        } else {
            a.notice = "Cari ruang terbuka untuk mendarat".into()
        }
    }
    let drag = if mouse.pressed(MouseButton::Right) {
        motion.delta * 0.003
    } else {
        Vec2::ZERO
    };
    a.yaw += drag.x + axis(KeyCode::ArrowRight, KeyCode::ArrowLeft) * dt * 1.65;
    a.pitch =
        (a.pitch + drag.y + axis(KeyCode::ArrowDown, KeyCode::ArrowUp) * dt).clamp(-0.9, 1.53);
    if !a.walking {
        a.alt = (a.alt + axis(KeyCode::KeyE, KeyCode::KeyQ) * dt * 72. + wheel.delta.y * 8.)
            .clamp(3., 450.)
    }
    let dir = Vec2::new(a.yaw.sin(), -a.yaw.cos());
    let v =
        dir * axis(KeyCode::KeyW, KeyCode::KeyS) + dir.perp() * axis(KeyCode::KeyD, KeyCode::KeyA);
    let speed = if a.walking { 2.1 } else { 44. }
        * if keys.pressed(KeyCode::ShiftLeft) {
            3.
        } else {
            1.
        };
    a.velocity = a
        .velocity
        .lerp(v.normalize_or_zero() * speed, 1. - (-12. * dt).exp());
    let step = (a.velocity * dt / (CELL * a.scale())).as_dvec2();
    for d in [DVec2::X * step.x, DVec2::Y * step.y] {
        let p = a.pos + d;
        if data::inside(p) && (!a.walking || a.walkable(p)) {
            a.pos = p
        }
    }
}

fn stream(
    mut a: ResMut<Atlas>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut transforms: Query<&mut Transform, (With<National>, With<Mesh3d>)>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if a.map {
        return;
    }
    let a = &mut *a;
    let here = a.pos.as_ivec2();
    a.plan.update(a.pos);
    let anchor = a.plan.anchor;
    let scale = a.scale();
    let near = |c: IVec2| (c - here).abs().max_element() <= RADIUS;
    a.visible.retain(|&c, v| {
        if near(c) && a.tiles.contains_key(&(c / 8)) {
            true
        } else {
            commands.entity(v.entity).despawn();
            false
        }
    });
    a.jobs.retain(|&c, job| {
        near(c) && a.tiles.contains_key(&(c / 8)) && job.lod == mesh::Lod::at(c, anchor)
    });
    let center = Cell {
        x: here.x as u32,
        y: here.y as u32,
    };
    a.local.update(center, keys.just_pressed(KeyCode::KeyI));
    let ready = a.local.ready();
    let indexed = a.local.active();
    if ready && (a.tiles.values().any(|t| t.indexed != indexed) || a.index_mode != indexed) {
        a.index_mode = indexed;
        a.tiles.clear();
        a.jobs.clear();
        a.loading.clear();
        for (_, v) in a.visible.drain() {
            commands.entity(v.entity).despawn();
        }
    }
    let min = (here - RADIUS) / 8;
    let max = (here + RADIUS) / 8;
    let wanted_tile = |k: IVec2| k.cmpge(min).all() && k.cmple(max).all();
    a.tiles.retain(|k, _| wanted_tile(*k));
    a.loading.retain(|k, task| {
        if !wanted_tile(*k) {
            return false;
        }
        if let Some(t) = block_on(poll_once(task)) {
            a.tiles.insert(*k, t);
            false
        } else {
            true
        }
    });
    let position = |c: IVec2| {
        let d = -local(a.pos, c / 8) * scale;
        Transform::from_xyz(d.x, 0., d.y).with_scale(Vec3::new(scale, 1., scale))
    };
    for (&c, v) in &a.visible {
        if let Ok(mut tr) = transforms.get_mut(v.entity) {
            *tr = position(c)
        }
    }
    let mut uploads = 0;
    let mut vertices = 0;
    a.jobs.retain(|&c, job| {
        // A dense cell gets a frame to itself. Always let the first one through.
        if uploads >= 2 || vertices >= 32768 {
            return true;
        }
        let Some(chunk) = block_on(poll_once(&mut job.task)) else {
            return true;
        };
        uploads += 1;
        vertices += chunk.mesh.count_vertices();
        if let Some(old) = a.visible.remove(&c) {
            commands.entity(old.entity).despawn();
        }
        let handle = meshes.add(chunk.mesh);
        let entity = commands
            .spawn((National, layer(), Mesh3d(handle.clone()), position(c)))
            .id();
        let water_level = chunk.extras.water_level;
        let posts = chunk
            .extras
            .bollards
            .iter()
            .map(|tr| tr.translation.xz())
            .collect();
        a.effects.attach(
            &mut commands,
            entity,
            &a.material,
            handle,
            chunk.extras,
            &mut meshes,
        );
        a.visible.insert(
            c,
            Visible {
                lod: job.lod,
                entity,
                blocks: chunk.blocks,
                crossings: chunk.crossings,
                water: chunk.water,
                water_level,
                trunks: chunk.trunks,
                posts,
                streets: chunk.streets,
            },
        );
        false
    });
    if !ready || (a.plan.settled && a.visible.len() == a.plan.cells.len()) {
        return;
    }
    for &c in &a.plan.cells {
        let key = c / 8;
        if !a.tiles.contains_key(&key) && !a.loading.contains_key(&key) && a.loading.len() < 4 {
            a.loading.insert(
                key,
                IoTaskPool::get()
                    .spawn(async move { Arc::new(data::Tile::load_for(key, indexed)) }),
            );
        }
    }
    // Keep the previous mesh and collision data until the replacement is ready.
    // Fill holes and promote nearby cells before spending workers on reductions.
    for downgrade in [false, true] {
        for &c in &a.plan.cells {
            if a.jobs.len() >= 3 {
                return;
            }
            let lod = mesh::Lod::at(c, anchor);
            let current = a.visible.get(&c).map(|v| v.lod);
            if current == Some(lod)
                || current.is_some_and(|old| old < lod) != downgrade
                || a.jobs.contains_key(&c)
            {
                continue;
            }
            let key = c / 8;
            let Some(t) = a.tiles.get(&key).cloned() else {
                continue;
            };
            let geometry = a.local.features(key);
            let task = AsyncComputeTaskPool::get().spawn(async move {
                mesh::make_lod(&t, c, geometry.as_deref().map(Vec::as_slice), lod)
            });
            a.jobs.insert(c, MeshJob { lod, task });
        }
    }
    a.plan.settled = a.jobs.is_empty() && a.visible.len() == a.plan.cells.len();
}
#[allow(clippy::type_complexity)]
fn draw(
    mut a: ResMut<Atlas>,
    window: Single<&Window>,
    time: Res<Time>,
    mut cam: Single<
        (
            &mut Transform,
            &mut Camera,
            &mut DistanceFog,
            &mut RenderLayers,
        ),
        With<National>,
    >,
    mut nodes: Query<
        (
            &mut Node,
            Option<&Dot>,
            Option<&mut ImageNode>,
            Option<&mut BackgroundColor>,
            Has<Reticle>,
        ),
        Or<(With<MapImage>, With<Dot>, With<Reticle>)>,
    >,
    mut titles: Query<(&mut Text, Has<Header>), Or<(With<Header>, With<Hint>)>>,
) {
    let pos = a.pos;
    let ll = coord(pos);
    let size = map_size(&window);
    let mid = center(&window);
    let screen = |p: DVec2| (p - a.focus).as_vec2() * (a.zoom / 4.) / SIZE * size;
    for (mut n, dot, img, bg, cross) in &mut nodes {
        n.display = if a.map { Display::Flex } else { Display::None };
        if !a.map {
            continue;
        }
        let (p, extent) = if let Some(mut img) = img {
            let half = SIZE * 0.5 / a.zoom;
            img.rect = Some(Rect::from_center_half_size(
                (a.focus - OFFSET).as_vec2() * 0.25,
                half,
            ));
            (mid, size)
        } else {
            let p = screen(dot.map_or(pos, |d| a.places[d.0].2));
            if p.abs().cmpgt(size * 0.5).any() {
                n.display = Display::None
            }
            if cross {
                n.border = UiRect::all(px(2))
            }
            if let Some(mut color) = bg
                && !cross
            {
                color.0 = if dot.is_some_and(|d| d.0 == a.index) {
                    Color::srgb(1., 0.69, 0.15)
                } else {
                    Color::srgb(0.94, 0.98, 0.95)
                };
            }
            (mid + p, Vec2::splat(if cross { 19. } else { 6. }))
        };
        n.left = px(p.x - extent.x * 0.5);
        n.top = px(p.y - extent.y * 0.5);
        n.width = px(extent.x);
        n.height = px(extent.y);
    }
    let (tr, camera, fog, layers) = &mut *cam;
    let wanted = if a.map { RenderLayers::none() } else { layer() };
    if **layers != wanted {
        **layers = wanted
    }
    let place = a.places[a.index];
    let label = if place.2.distance(pos) < 0.002 {
        format!("{}  /  {}", place.1, place.0)
    } else {
        format!("Titik bebas   •   Pusat terdekat  {}", place.1)
    };
    let (header, hint) = if a.map {
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.034, 0.106, 0.152));
        let footer = if let Some(text) = &a.entry {
            format!(
                "Lintang, bujur     {text}_      Enter  pilih     Esc  batal     Contoh   -6.1754, 106.8272"
            )
        } else {
            "Klik titik atau peta     Panah kiri/kanan  provinsi     G  koordinat     Gulir  zoom     Seret kanan  geser     Enter  masuk 3D     Esc  kembali".into()
        };
        (
            format!(
                "INDONESIA     /     38 PROVINSI       •       {label}       {:.5},  {:.5}",
                ll.y, ll.x
            ),
            format!(
                "{}{}",
                if a.notice.is_empty() {
                    String::new()
                } else {
                    format!("{}\n", a.notice)
                },
                footer
            ),
        )
    } else {
        let k = pos.as_ivec2() / 8;
        let sky = Color::srgb(0.55, 0.74, 0.84);
        fog.color = sky;
        camera.clear_color = ClearColorConfig::Custom(sky);
        fog.falloff = FogFalloff::Linear {
            start: 410. + a.alt,
            end: 888. + a.alt * 1.3,
        };
        let (h, status) = if let Some(t) = a.tiles.get(&k) {
            let tag = match (t.detailed, t.precise) {
                (_, true) if t.indexed => "Geofabrik + DEM",
                (_, false) if t.indexed => "Geofabrik + relief kasar",
                (true, true) => "OSM + DEM   [I] lokal",
                (true, false) => "OSM + relief kasar",
                (false, _) => "OSM tidak tersedia  •  R coba lagi",
            };
            (t.height(local(pos, k)), tag)
        } else {
            (0., "Memuat data ...")
        };
        let h = if a.walking {
            h + a
                .visible
                .get(&pos.as_ivec2())
                .map_or(0., |c| c.crossings.height(local(pos, k)))
        } else {
            h
        };
        let y = a
            .ground
            .unwrap_or(h)
            .lerp(h, 1. - (-18. * time.delta_secs()).exp());
        if a.tiles.contains_key(&k) {
            a.ground = Some(y)
        }
        let dir = Vec3::new(
            a.yaw.sin() * a.pitch.cos(),
            -a.pitch.sin(),
            -a.yaw.cos() * a.pitch.cos(),
        );
        let distance = (a.alt - 10.).clamp(0., 150.) * 1.72 * a.pitch.cos().max(0.);
        let origin = Vec3::new(-a.yaw.sin() * distance, y + a.alt, a.yaw.cos() * distance);
        **tr = Transform::from_translation(origin).looking_to(dir, Vec3::Y);
        let count: usize = a.visible.values().map(|c| c.blocks.len()).sum();
        let streets: usize = a.visible.values().map(|c| c.streets).sum();
        let mode = if a.walking { "Jalan kaki" } else { "Terbang" };
        let text = if a.notice.is_empty() {
            format!(
                "{} petak  /  {count} tapak  /  {streets} jalur & aliran   •   {status}",
                a.visible.len()
            )
        } else {
            a.notice.clone()
        };
        (
            format!(
                "{mode}    /    {label}     •     {:.5},  {:.5}     •     Tanah  {:.0} m",
                ll.y, ll.x, h
            ),
            format!(
                "{}{text}\nWASD  gerak     Shift  cepat     Tahan klik kanan  lihat     Q / E  turun / naik     F  jalan / terbang     M  atlas     F10  kembali",
                a.local.line
            ),
        )
    };
    for (mut text, head) in &mut titles {
        let next = if head { &header } else { &hint };
        if &text.0 != next {
            text.0.clone_from(next)
        }
    }
}
#[cfg(test)]
mod tests;
