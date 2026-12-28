//! Only used by the F10 camera. The reflected layer uses ordinary PBR and
//! cannot sample the image currently being written by the second camera.
use super::*;
use bevy::{
    camera::RenderTarget,
    light::{FogVolume, VolumetricFog, VolumetricLight},
    pbr::{ExtendedMaterial, MaterialExtension, ScreenSpaceTransmission},
    post_process::{bloom::Bloom, motion_blur::MotionBlur},
    render::{
        render_resource::{AsBindGroup, TextureFormat},
        view::ColorGrading,
    },
    shader::ShaderRef,
};
const REFLECTED: usize = 28;

#[derive(Asset, Reflect, Clone, AsBindGroup)]
pub(super) struct Detail {
    #[texture(100)]
    #[sampler(101)]
    relief: Handle<Image>,
    #[texture(102)]
    #[sampler(103)]
    reflection: Option<Handle<Image>>,
    #[uniform(104)]
    params: Vec4,
}
impl MaterialExtension for Detail {
    fn fragment_shader() -> ShaderRef {
        "shaders/nusantara.wesl".into()
    }
}
#[derive(Asset, Reflect, Clone, AsBindGroup)]
pub(super) struct HotAir {
    #[uniform(100)]
    _padding: Vec4,
}
impl MaterialExtension for HotAir {
    fn fragment_shader() -> ShaderRef {
        "shaders/haze.wesl".into()
    }
}
type Detailed = ExtendedMaterial<StandardMaterial, Detail>;
type Haze = ExtendedMaterial<StandardMaterial, HotAir>;

#[derive(Component)]
pub(super) struct MainView;
#[derive(Component)]
pub(super) struct Mirror;
#[derive(Component)]
pub(super) struct Air;
#[derive(Default)]
pub(super) struct Effects {
    pub detail: Option<Handle<Detailed>>,
    pub haze: Option<Handle<Haze>>,
    target: Option<Handle<Image>>,
    markers: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
    lenses: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((
        MaterialPlugin::<Detailed>::default(),
        MaterialPlugin::<Haze>::default(),
    ))
    .add_systems(PreUpdate, configure.after(toggle))
    .add_systems(Update, follow.after(draw).run_if(|a: Res<Atlas>| a.active));
}

#[allow(clippy::too_many_arguments)]
fn configure(
    mut commands: Commands,
    mut atlas: ResMut<Atlas>,
    camera: Query<Entity, Added<MainView>>,
    lights: Query<Entity, (With<National>, With<DirectionalLight>)>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut detail: ResMut<Assets<Detailed>>,
    mut haze: ResMut<Assets<Haze>>,
) {
    let Ok(cam) = camera.single() else { return };
    let profile = std::env::var("INFO_LOKER_FX").unwrap_or_default();
    let high = profile == "tinggi";
    let basic = profile == "hemat";
    let a = &mut *atlas;
    let fx = &mut a.effects;
    if fx.markers.is_none() {
        let bollard = meshes.add(Cylinder::new(0.075, 0.8).mesh().resolution(8));
        let paint = mats.add(StandardMaterial {
            base_color: Color::srgb(0.97, 0.66, 0.12),
            metallic: 0.55,
            perceptual_roughness: 0.31,
            ..default()
        });
        fx.markers = Some((bollard, paint));
        let lens = meshes.add(Cuboid::new(0.65, 0.048, 0.29));
        let glow = mats.add(StandardMaterial {
            emissive: LinearRgba::rgb(18., 13.5, 7.),
            ..default()
        });
        fx.lenses = Some((lens, glow));
    }
    if basic {
        return;
    }
    if fx.detail.is_none() {
        let relief = images.add(materials::atlas(
            include_bytes!("detail.png"),
            TextureFormat::Rgba8Unorm,
        ));
        if high {
            fx.target = Some(images.add(Image::new_target_texture(
                512,
                288,
                TextureFormat::Bgra8UnormSrgb,
                None,
            )));
            fx.haze = Some(haze.add(ExtendedMaterial {
                base: StandardMaterial {
                    specular_transmission: 1.,
                    cull_mode: None,
                    ..default()
                },
                extension: HotAir {
                    _padding: Vec4::ZERO,
                },
            }));
        }
        let mut base = mats.get(&a.material).expect("overworld base").clone();
        base.clearcoat = 0.25;
        fx.detail = Some(detail.add(ExtendedMaterial {
            base,
            extension: Detail {
                relief,
                reflection: fx.target.clone(),
                params: Vec4::new(if high { 1. } else { 0. }, -10000., 0., 0.),
            },
        }));
    }
    let mut grade = ColorGrading::default();
    grade.global.post_saturation = 1.055;
    grade.global.temperature = 0.003;
    grade.midtones.contrast = 1.045;
    commands.entity(cam).insert((
        grade,
        Bloom {
            intensity: 0.055,
            max_mip_dimension: 384,
            ..Bloom::NATURAL
        },
    ));
    if let Some(target) = fx.target.clone() {
        commands.entity(cam).insert((
            Msaa::Off,
            ScreenSpaceTransmission::default(),
            MotionBlur {
                samples: 4,
                shutter_angle: 0.32,
            },
            VolumetricFog {
                ambient_intensity: 0.0,
                step_count: 24,
                ..default()
            },
        ));
        for entity in &lights {
            commands
                .entity(entity)
                .insert((VolumetricLight, layer().with(REFLECTED)));
        }
        commands.spawn((
            National,
            Air,
            layer(),
            FogVolume {
                density_factor: 0.0035,
                scattering_asymmetry: 0.68,
                ..default()
            },
            Transform::from_scale(Vec3::new(520., 150., 520.)),
        ));
        commands.spawn((
            National,
            Mirror,
            Camera3d::default(),
            Msaa::Off,
            RenderLayers::layer(REFLECTED),
            Camera {
                order: -1,
                invert_culling: true,
                is_active: false,
                clear_color: ClearColorConfig::Custom(Color::srgb(0.55, 0.74, 0.84)),
                ..default()
            },
            RenderTarget::Image(target.into()),
        ));
    }
}

impl Effects {
    pub fn attach(
        &self,
        cmd: &mut Commands,
        entity: Entity,
        base: &Handle<StandardMaterial>,
        mesh: Handle<Mesh>,
        extras: mesh::Extras,
        assets: &mut Assets<Mesh>,
    ) {
        if let Some(handle) = &self.detail {
            cmd.entity(entity).insert(MeshMaterial3d(handle.clone()));
        } else {
            cmd.entity(entity).insert(MeshMaterial3d(base.clone()));
        }
        if self.target.is_some() {
            cmd.spawn((
                ChildOf(entity),
                RenderLayers::layer(REFLECTED),
                Mesh3d(mesh),
                MeshMaterial3d(base.clone()),
                bevy::light::NotShadowCaster,
            ));
        }
        if let Some(haze) = &self.haze
            && !extras.heat.is_empty()
        {
            let heat = mesh::heat_mesh(extras.heat);
            cmd.spawn((
                ChildOf(entity),
                layer(),
                Mesh3d(assets.add(heat)),
                MeshMaterial3d(haze.clone()),
                bevy::light::NotShadowCaster,
            ));
        }
        for (transforms, handles) in [
            (extras.bollards, &self.markers),
            (extras.lamps, &self.lenses),
        ] {
            if let Some((shape, mat)) = handles {
                for tr in transforms {
                    cmd.spawn((
                        ChildOf(entity),
                        layer(),
                        Mesh3d(shape.clone()),
                        MeshMaterial3d(mat.clone()),
                        tr,
                    ));
                }
            }
        }
    }
}

fn reflected(
    view: &Transform,
    projection: &PerspectiveProjection,
    level: f32,
) -> (Transform, Projection) {
    let matrix = Mat4::from_translation(Vec3::Y * (level * 2.))
        * Mat4::from_scale(Vec3::new(1., -1., 1.))
        * view.to_matrix();
    let mirror = Transform::from_matrix(matrix);
    let normal = view.rotation.inverse() * Vec3::NEG_Y;
    let clip = normal.extend(level - view.translation.y - 0.035);
    (
        mirror,
        Projection::Perspective(PerspectiveProjection {
            near_clip_plane: clip,
            ..*projection
        }),
    )
}

#[allow(clippy::type_complexity)]
pub(super) fn follow(
    a: Res<Atlas>,
    main: Query<(&Transform, &Projection), With<MainView>>,
    mut mirror: Query<
        (&mut Transform, &mut Camera, &mut Projection),
        (With<Mirror>, Without<MainView>),
    >,
    mut volumes: Query<&mut Transform, (With<Air>, Without<Mirror>, Without<MainView>)>,
    mut mats: ResMut<Assets<Detailed>>,
) {
    let Ok((view, Projection::Perspective(projection))) = main.single() else {
        return;
    };
    let Ok((mut tr, mut cam, mut lens)) = mirror.single_mut() else {
        return;
    };
    for mut fog in &mut volumes {
        fog.translation = view.translation;
    }
    let here = a.pos.as_ivec2();
    let water = a
        .visible
        .iter()
        .filter(|(k, _)| (**k - here).abs().max_element() <= 1)
        .filter_map(|(k, v)| {
            v.water_level
                .map(|level| (((*k - here).length_squared(), k.x, k.y), level))
        })
        .min_by_key(|x| x.0)
        .map(|x| x.1);
    cam.is_active = !a.map && water.is_some_and(|y| view.translation.y > y + 0.15);
    let y = if cam.is_active {
        water.unwrap()
    } else {
        -10000.
    };
    if let Some(h) = &a.effects.detail
        && mats.get(h).is_some_and(|m| m.extension.params.y != y)
        && let Some(mut m) = mats.get_mut(h)
    {
        m.extension.params.y = y;
    }
    if cam.is_active {
        (*tr, *lens) = reflected(view, projection, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_uses_water_height_and_a_reflected_basis() {
        let view = Transform::from_xyz(8., 15., 12.).looking_at(Vec3::new(1., 3., 2.), Vec3::Y);
        let (mirror, lens) = reflected(&view, &default(), 4.);
        assert!(
            mirror
                .translation
                .abs_diff_eq(Vec3::new(8., -7., 12.), 0.0001)
        );
        let axis = view.to_matrix().transform_vector3(Vec3::NEG_Z);
        assert!(
            mirror
                .to_matrix()
                .transform_vector3(Vec3::NEG_Z)
                .abs_diff_eq(axis * Vec3::new(1., -1., 1.), 0.0001)
        );
        let Projection::Perspective(p) = lens else {
            panic!("perspective")
        };
        assert!((p.near_clip_plane.w + 11.035).abs() < 0.001);
    }

    #[test]
    fn relief_is_linear_and_the_paving_has_height_variation() {
        let image = materials::atlas(include_bytes!("detail.png"), TextureFormat::Rgba8Unorm);
        let data = image.data.unwrap();
        let mut heights = std::collections::HashSet::new();
        for i in 20..230 {
            let offset = ((512 + i) * 1024 + 45) * 4;
            heights.insert(data[offset + 3]);
            assert!(data[offset + 2] > 128);
        }
        assert!(heights.len() > 4);
    }
}
