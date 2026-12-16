use bevy::{
    core_pipeline::{bloom::Bloom, tonemapping::Tonemapping},
    input::mouse::AccumulatedMouseMotion,
    pbr::CascadeShadowConfigBuilder,
    prelude::*,
};
mod adventure;
mod atlas;
mod campaign;
mod fall;
mod landscape;
mod optics;
#[cfg(feature = "sound")]
mod sound;
#[derive(Component)]
struct Hero;
#[derive(Component)]
struct Sky;
#[derive(Component)]
struct Water;
#[derive(Resource, Default)]
struct View {
    yaw: f32,
    pitch: f32,
    stride: f32,
}
fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Halidom".into(),
                    resolution: (960., 540.).into(),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(optics::PostProcessPlugin)
    .add_systems(Update, adventure::foot_shadows)
    .add_systems(
        PostUpdate,
        landscape::woodland_range
            .before(bevy::render::view::VisibilitySystems::VisibilityPropagate),
    )
    .add_systems(Update, (landscape::finishes, landscape::paving_relief))
    .init_resource::<View>()
    .init_resource::<fall::Opening>()
    .init_resource::<atlas::Atlas>()
    .init_resource::<campaign::Story>()
    .add_systems(
        Startup,
        (
            lighting,
            landscape::build,
            adventure::setup,
            atlas::setup,
            fall::setup,
        ),
    )
    .add_systems(
        Update,
        fall::fall.run_if(fall::active).before(atlas::toggle),
    )
    .add_systems(
        Update,
        (
            atlas::toggle,
            travel,
            stride,
            adventure::play,
            adventure::ambience,
        )
            .chain()
            .run_if(not(fall::active)),
    );
    #[cfg(feature = "sound")]
    sound::install(&mut app);
    app.run();
}
fn lighting(mut c: Commands) {
    #[cfg(target_arch = "wasm32")]
    c.insert_resource(bevy::pbr::DirectionalLightShadowMap { size: 1024 });
    c.insert_resource(AmbientLight {
        color: Color::srgb(0.67, 0.8, 1.),
        brightness: 650.,
        ..default()
    });
    c.spawn((
        DirectionalLight {
            illuminance: 17700.,
            color: Color::srgb(1., 0.76, 0.49),
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(0.46, 0.27, -1.).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            maximum_distance: 140.,
            num_cascades: if cfg!(target_arch = "wasm32") { 1 } else { 2 },
            ..default()
        }
        .build(),
    ));
    let mut cam = c.spawn((
        Camera3d::default(),
        if cfg!(target_arch = "wasm32") {
            Msaa::Off
        } else {
            Msaa::Sample4
        },
        optics::PostProcessSettings::default(),
        Camera {
            hdr: !cfg!(target_arch = "wasm32"),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            far: 16000.,
            fov: 0.91,
            ..default()
        }),
        Tonemapping::TonyMcMapface,
        DistanceFog {
            color: Color::srgb(0.69, 0.68, 0.72),
            directional_light_color: Color::srgba(1., 0.68, 0.38, 0.006),
            directional_light_exponent: 6.,
            falloff: FogFalloff::Exponential { density: 0.00049 },
            ..default()
        },
    ));
    if !cfg!(target_arch = "wasm32") {
        cam.insert(Bloom {
            intensity: 0.15,
            ..default()
        });
    }
}
fn travel(
    atlas: Res<atlas::Atlas>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut v: ResMut<View>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<Hero>)>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<Hero>, Without<Camera3d>)>,
    mut water: Single<
        &mut Transform,
        (With<Water>, Without<Sky>, Without<Hero>, Without<Camera3d>),
    >,
) {
    use KeyCode::*;
    if atlas.visible {
        return;
    }
    let axis = |a, b| keys.pressed(a) as i32 as f32 - keys.pressed(b) as i32 as f32;
    let dt = time.delta_secs().min(0.1);
    v.yaw += axis(ArrowLeft, ArrowRight) * dt * 1.8;
    if mouse.pressed(MouseButton::Left) {
        v.yaw -= motion.delta.x * 0.005;
        v.pitch = (v.pitch + motion.delta.y * 0.004).clamp(-0.45, 1.);
    }
    let turn = Quat::from_rotation_y(v.yaw);
    let dir = turn * Vec3::new(axis(KeyD, KeyA), 0., axis(KeyS, KeyW)).normalize_or_zero();
    let speed = if keys.pressed(ShiftLeft) {
        if hero.translation.y < -40. { 10. } else { 32. }
    } else {
        5.
    };
    let mut p = hero.translation;
    for d in [Vec3::X, Vec3::Z] {
        let q = p + d * dir * speed * dt;
        if landscape::walkable(q) {
            p = q;
        }
    }
    v.stride = if hero.translation.xz().distance_squared(p.xz()) > 0.000001 {
        (time.elapsed_secs() * 13.).sin()
    } else {
        0.
    };
    let h = landscape::floor(p);
    p.y = h + v.stride.abs() * 0.048;
    hero.translation = p;
    if dir != Vec3::ZERO {
        hero.look_to(dir, Vec3::Y);
    }
    let focus = p + Vec3::Y * (1.48 + h - p.y);
    let mut eye = focus
        + turn * Quat::from_rotation_x(-v.pitch + 0.042) * Vec3::Z * 4.55
        + turn * Vec3::X * 0.96;
    for i in 1..=16 {
        let sample = focus.lerp(eye, i as f32 / 16.);
        if !landscape::walkable(sample) {
            eye = focus.lerp(eye, (i - 1).max(2) as f32 / 16.);
            break;
        }
    }
    eye.y = eye.y.max(landscape::floor(eye) + 0.5);
    **camera = Transform::from_translation(eye).looking_at(focus + turn * Vec3::X * 0.97, Vec3::Y);
    sky.translation = eye;
    water.translation.y = time.elapsed_secs().sin() * 0.08;
}

fn stride(
    time: Res<Time>,
    view: Res<View>,
    parents: Query<&ChildOf>,
    citizens: Query<&adventure::Citizen>,
    mut parts: Query<(Entity, &Name, &mut Transform)>,
) {
    for (entity, name, mut t) in &mut parts {
        // Only moving townspeople swing their arms. Stationary quest
        // characters share the same costume and stay in the resting pose.
        let limb = name.as_str().split('.').next().unwrap();
        if matches!(limb, "Arm1" | "Arm-1" | "Thigh1" | "Thigh-1") {
            if let Some(person) = parents
                .iter_ancestors(entity)
                .find_map(|e| citizens.get(e).ok())
            {
                let phase = time.elapsed_secs() * 0.32 + person.1;
                let side = if limb.ends_with("-1") { -1. } else { 1. };
                let swing = if limb.starts_with("Arm") { -0.33 } else { 0.22 };
                t.rotation =
                    Quat::from_rotation_x(side * swing * (phase * 23.).sin() * phase.cos().abs());
            }
            continue;
        }
        let breeze = (time.elapsed_secs() * 2.9).sin();
        let walk = view.stride.abs();
        let multiplier = match name.as_str() {
            "Knee1" | "Knee-1" => {
                let sign = if name.as_str() == "Knee1" { -1. } else { 1. };
                t.rotation = Quat::from_rotation_x((sign * view.stride).max(0.) * 0.55);
                continue;
            }
            "Sash" | "Cloak" => {
                let scale = if name.as_str() == "Sash" { 1. } else { 0.42 };
                t.rotation = Quat::from_rotation_x(scale * (-0.09 - 0.085 * breeze - 0.65 * walk));
                continue;
            }
            "StrideLeg1" => 0.52,
            "StrideLeg-1" => -0.52,
            "StrideArm1" => -0.38,
            "StrideArm-1" => 0.38,
            _ => continue,
        };
        t.rotation = Quat::from_rotation_x(view.stride * multiplier);
    }
}
