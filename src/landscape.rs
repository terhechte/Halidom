use super::*;
use bevy::{
    asset::RenderAssetUsages,
    render::mesh::{Indices, PrimitiveTopology},
};
use std::f32::consts::TAU;

fn hills(x: f32, z: f32) -> f32 {
    (x * 0.013 + z * 0.005).sin() * 0.55 + (z * 0.023).cos() * 0.32 + ((x - z) * 0.051).sin() * 0.13
}
// Broken shelves above the old town. Leave the north road, gate, fields
// and house foundations on level ground.
fn foothills(x: f32, z: f32) -> f32 {
    if !(-209.0..-68.).contains(&z) || x.abs() < 12. || x.abs() > 152. {
        return 0.;
    }
    let u = x + 6. * hills(x * 11., z * 8.);
    let v = z + 8. * hills(z * 6., x * 9.);
    let mass = (1. - ((u.abs() - 53.) / 97.).powi(2) - ((v + 131.) / 72.).powi(2)).max(0.);
    let feather = ((x.abs() - 12.) / 20.)
        .min((-68. - z) / 12.)
        .min((209. + z) / 12.)
        .min((152. - x.abs()) / 12.)
        .clamp(0., 1.);
    let cuts = 0.53 * hills(u * 4., v * 4.)
        + 0.29 * hills(u * 12., v * 14.)
        + 0.18 * hills(u * 29., v * 28.);
    let h = mass.sqrt() * (if x < 0. { 40. } else { 30. } + 18. * cuts);
    feather * (h + 0.65 * (h * 1.04).sin())
}

pub fn height(x: f32, z: f32) -> f32 {
    let r = x.hypot(z);
    let a = x.atan2(z);
    let rim = 2500. + 140. * (7. * a).sin() + 85. * (17. * a).sin();
    let spur = 56. * hills(x * 0.7, z * 0.7) + 18. * hills(x * 2., z * 2.);
    let ridge = (1. - ((r - rim + spur) / 580.).abs()).max(0.);
    let peak = 1. - (x * 0.93).hypot(z + 3030.) / 1120.;
    let pass = ((x.abs() - 48.) / 330.).clamp(0., 1.).sqrt();
    let mountain = if peak > 0. {
        peak * (1240. + 236. * hills(x * 0.42, z * 0.42))
            * pass
            * (1. - ((x.abs() - 390.) / 580.).clamp(0., 1.) * 0.68)
            + peak * 85.
    } else {
        (peak * 1800.).max(-360.)
    };
    let wall = ridge
        * (395.
            + 143. * hills(x * 0.49, z * 0.49)
            + 62. * hills(x * 1.4, z * 1.4)
            + 32. * hills(x * 4.1, z * 4.1))
        * if z < 0. { pass } else { 1. };
    let warped_x = x + 60. * (z * 0.009).cos() + 39. * (x * 0.005 + z * 0.006).sin();
    let warped_z = z + 65. * (x * 0.006).sin();
    let land = 9.
        + foothills(x, z)
        + ((r - 245.) / 380.).clamp(0., 1.)
            * (50. + 38. * hills(warped_x, warped_z) + 8. * hills(x * 2., z * 2.));
    let bank = ((x + 440.).hypot(z - 120.) - 377.) * 0.23;
    let village = ((x + 64.) / 17.).clamp(0., 1.) * ((51. - z) / 16.).clamp(0., 1.);
    let lake = bank + (9. - bank).max(0.) * village;
    let coast = 60. - (r - rim - 390.).max(0.) * 0.67;
    let pass_floor = 64. + (z + 2290.) * (-0.036);
    let trail = ((78. - x.abs()) / 46.).clamp(0., 1.)
        * ((-z - 2110.) / 100.).clamp(0., 1.)
        * ((2660. + z) / 110.).clamp(0., 1.);
    let natural = (land.min(lake).min(coast) + wall).max(mountain).max(-360.);
    natural + (pass_floor - natural) * trail
}
pub fn homes() -> impl Iterator<Item = (f32, f32)> {
    (-3i32..=4).flat_map(|i| {
        (-4i32..=2).filter_map(move |j| {
            let x = i as f32 * 14.;
            let z = j as f32 * 15.;
            (i != 0 && (j.abs() > 1 || i.abs() > 1) && (i.abs() > 1 || j > 0)).then_some((x, z))
        })
    })
}
pub fn open(x: f32, z: f32) -> bool {
    let r = x.hypot(z);
    (r < 2680. || x.hypot(z + 3000.) < 950.)
        && height(x, z) > 0.7
        && (x - 27.).hypot(z - 61.) > 4.5
        && (x + 19.).hypot(z) > 1.65
        && !(x.abs() < 6. && (z + 193.).abs() < 2.)
        && !(x.abs() < 10. && (z + 27.).abs() < 11.)
        && !homes().any(|(a, b)| (x - a).abs() < 4.6 && (z - b).abs() < 4.6)
}
pub fn walkable(p: Vec3) -> bool {
    if p.y > -40. {
        return open(p.x, p.z);
    }
    let along = -p.z - 190.;
    (p.x.abs() < 5. && (-5.0..81.).contains(&along))
        || ((along - 42.).abs() < 3.35 && p.x.abs() < 30.)
}
pub fn floor(p: Vec3) -> f32 {
    if p.y < -40. { -80. } else { height(p.x, p.z) }
}
// Shared indexed grid for the caldera, rippled lake and luminous sky dome.
fn grid(n: u32, sample: impl Fn(f32, f32) -> (Vec3, Vec3)) -> Mesh {
    let mut points = vec![];
    let mut colors = vec![];
    let mut idx = vec![];
    for j in 0..=n {
        for i in 0..=n {
            let (p, c) = sample(i as f32 / n as f32, j as f32 / n as f32);
            points.push(p.to_array());
            colors.push(c.extend(1.).to_array());
            if i < n && j < n {
                let k = j * (n + 1) + i;
                let b = k + n + 1;
                idx.extend([k, b, k + 1, k + 1, b, b + 1]);
            }
        }
    }
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(idx));
    m.compute_smooth_normals();
    m
}
pub fn build(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    let coord = |u: f32| {
        let a = u * 2. - 1.;
        a * 170. + a.powi(3) * 4400.
    };
    use bevy::image::{
        ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
    };
    let ground = assets.load_with_settings("meadow.png", |s: &mut ImageLoaderSettings| {
        s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::MirrorRepeat,
            address_mode_v: ImageAddressMode::MirrorRepeat,
            ..ImageSamplerDescriptor::linear()
        });
    });
    let mut land = grid(448, |u, v| {
        let x = coord(u);
        let z = coord(v);
        let y = height(x, z);
        let slope = if y > 11. {
            ((height(x + 1.5, z) - y).hypot(height(x, z + 1.5) - y) / 1.5).clamp(0., 1.)
        } else {
            0.
        };
        let grass = Vec3::new(0.95, 1.05, 0.71) * (0.94 + 0.29 * hills(x * 25., z * 25.));
        let mut col = grass.lerp(
            Vec3::new(0.69, 0.65, 0.87) * (0.87 + 0.38 * hills(x * 19., z * 21.)),
            ((y - 65.) / 120.).clamp(0., 1.).max(slope * slope),
        );
        if y < 5.
            || x.abs() < 3. && z.abs() < 130.
            || z.abs() < 3. && x.abs() < 85.
            || x.hypot(z) < 14.
        {
            col = Vec3::new(1.34, 0.84, 0.64);
        }
        if (-196.0..-40.).contains(&z) {
            let path = (2.65 - (x - 1.4 * (z * 0.095).sin()).abs()
                + 0.41 * hills(x * 30., z * 33.))
            .clamp(0., 1.);
            col = col.lerp(Vec3::new(1.38, 0.86, 0.69), path);
        }
        (
            Vec3::new(x, y, z),
            col.lerp(Vec3::splat(3.2), ((y - 880.) / 120.).clamp(0., 1.)),
        )
    });
    let uv: Vec<_> = (0..=448)
        .flat_map(|j| {
            (0..=448).map(move |i| {
                let x = coord(i as f32 / 448.);
                let z = coord(j as f32 / 448.);
                [
                    (x + 1.4 * hills(x * 6., z * 7.)) / 12.,
                    (z + 1.4 * hills(z * 6., x * 7.)) / 12.,
                ]
            })
        })
        .collect();
    land.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    c.spawn((
        Mesh3d(meshes.add(land)),
        MeshMaterial3d(mats.add(StandardMaterial {
            base_color_texture: Some(ground),
            perceptual_roughness: 0.97,
            ..default()
        })),
    ));
    let lake = grid(240, |u, v| {
        let x = u * 800. - 840.;
        let z = v * 800. - 280.;
        (
            Vec3::new(
                x,
                0.17 * (x * 0.27 + z * 0.83).sin() + 0.1 * hills(x * 14., z * 31.),
                z,
            ),
            Vec3::new(0.019, 0.086, 0.13) * (0.88 + 0.46 * hills(x * 8., z * 17.)),
        )
    });
    let blue = mats.add(StandardMaterial {
        perceptual_roughness: 0.17,
        reflectance: 0.85,
        ..default()
    });
    c.spawn((
        Water,
        Mesh3d(meshes.add(lake)),
        MeshMaterial3d(blue.clone()),
    ));
    c.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(18000., 18000.))),
        MeshMaterial3d(blue),
        Transform::from_xyz(0., -295., 0.),
    ));
    let mut sky = grid(200, |u, v| {
        let a = (u - 0.5) * TAU + 0.431;
        let t = (v - 0.5) * TAU * 0.5;
        let d = Vec3::new(a.sin() * t.cos(), t.sin(), -a.cos() * t.cos());
        let dot = d.dot(Vec3::new(0.46, 0.27, -1.).normalize()).max(0.);
        let glow = dot.powi(32) * 1.3 + dot.powi(3000) * 14.;
        (
            d * 12200.,
            Vec3::splat(1.05) + Vec3::new(1., 0.88, 0.7) * glow,
        )
    });
    let uv: Vec<_> = (0..=200)
        .flat_map(|j| {
            (0..=200).map(move |i| {
                let elevation = (j as f32 / 200. - 0.5) * TAU * 0.5;
                [
                    i as f32 / 200.,
                    (0.76 - (elevation - 0.24) * 0.94).clamp(0., 1.),
                ]
            })
        })
        .collect();
    sky.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    c.spawn((
        Sky,
        Mesh3d(meshes.add(sky)),
        MeshMaterial3d(mats.add(StandardMaterial {
            unlit: true,
            base_color_texture: Some(assets.load("sky.png")),
            fog_enabled: false,
            cull_mode: None,
            ..default()
        })),
        bevy::pbr::NotShadowCaster,
    ));
    let model = |name: &str| SceneRoot(assets.load(format!("{name}.glb#Scene0")));
    c.spawn((model("laboratory"), Transform::from_xyz(0., -80., -190.)));
    let neon = mats.add(StandardMaterial {
        emissive: LinearRgba::rgb(0.13, 3., 5.),
        ..default()
    });
    let strip = meshes.add(Cuboid::new(0.12, 0.12, 3.8));
    for i in 0..21 {
        let z = -190. - 4. * i as f32;
        for side in [-1., 1.] {
            c.spawn((
                Mesh3d(strip.clone()),
                MeshMaterial3d(neon.clone()),
                Transform::from_xyz(side * 2.2, -79.95, z),
            ));
        }
        if i % 4 == 0 {
            c.spawn((
                PointLight {
                    color: Color::srgb(0.23, 0.78, 1.),
                    intensity: 21000.,
                    range: 13.,
                    ..default()
                },
                Transform::from_xyz(0., -74., z),
            ));
        }
    }
    for side in [-1., 1.] {
        c.spawn((
            PointLight {
                color: Color::srgb(0.35, 1., 0.9),
                intensity: 24500.,
                range: 20.,
                ..default()
            },
            Transform::from_xyz(side * 20., -76., -232.),
        ));
    }
    let mut slab = Plane3d::default().mesh().size(5., 5.).build();
    slab.generate_tangents().unwrap();
    let pavers = meshes.add(slab);
    let paving = mats.add(StandardMaterial {
        base_color_texture: Some(assets.load("stone.png")),
        perceptual_roughness: 0.44,
        ..default()
    });
    for i in -7i32..=12 {
        for j in -3i32..=17 {
            if i == 0 || j == 0 || (i.abs() <= 2 && j.abs() <= 2) {
                let (x, z) = (i as f32 * 5., j as f32 * 5.);
                c.spawn((
                    Mesh3d(pavers.clone()),
                    MeshMaterial3d(paving.clone()),
                    Transform::from_xyz(x, 9.025, z)
                        .with_rotation(Quat::from_rotation_y((i + j) as f32 * TAU / 4.)),
                ));
            }
        }
    }
    for i in 0..27 {
        let z = -2240. - 9. * i as f32;
        for side in [-1., 1.] {
            let x = side * (15. + 8. * (i as f32 * 3.5 + side).sin().abs());
            c.spawn((
                model("grove"),
                Woodland,
                Transform::from_xyz(x, height(x, z) - 1., z)
                    .with_rotation(Quat::from_rotation_y(z))
                    .with_scale(Vec3::splat(1.3 + 0.38 * (z + side).sin())),
            ));
        }
    }
    for (x, z) in [
        (-7., 50.),
        (-10., 39.),
        (8., 59.),
        (-15., -20.),
        (16., -21.),
        (-7., 19.),
        (16., 45.),
        (-9., 9.),
        (12., -8.),
        (29., -9.),
        (-32., 23.),
    ] {
        c.spawn((
            model("oak"),
            Transform::from_xyz(x, 8.85, z)
                .with_rotation(Quat::from_rotation_y(z))
                .with_scale(Vec3::splat(1.1 + 0.18 * f32::sin(x))),
        ));
    }
    for i in 0..110 {
        let a = i as f32 * 2.39996;
        let z = -45. - (i / 2) as f32 * 2.58;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let x = side * (5.6 + 1.6 * a.cos()) + 1.4 * (z * 0.095).sin();
        c.spawn((
            Woodland,
            GroundCover,
            model("bracken"),
            Transform::from_xyz(x, 9., z)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(Vec3::splat(1. + 0.34 * a.sin())),
        ));
        let base = side * (9.6 + 2.7 * a.sin());
        let scale = 0.13 + 0.27 * (a * 0.4).cos().abs();
        c.spawn((
            Woodland,
            model("basalt"),
            Transform::from_xyz(base, 8.85 - scale * 3.1, z)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(Vec3::new(scale * 1.36, scale * 0.86, scale)),
        ));
        if i % 6 == 0 {
            c.spawn((
                Woodland,
                model("oak"),
                Transform::from_xyz(base, 8.85, z)
                    .with_rotation(Quat::from_rotation_y(a))
                    .with_scale(Vec3::splat(0.61 + 0.15 * a.sin())),
            ));
        }
    }
    // Place rock faces into the slopes, using the same survey as collision.
    for i in 0..144 {
        let a = i as f32 * 2.39996;
        let x = if i % 2 == 0 { 1. } else { -1. } * (22. + (i % 31) as f32 * 2.7);
        let z = -131. + a.sin() * 53.;
        let y = height(x, z);
        if y < 15. {
            continue;
        }
        let rock = (height(x, z - 3.) - height(x, z + 3.)).abs() > 3. || i % 4 == 0;
        let scale = if rock {
            1.3 + 0.47 * a.cos()
        } else {
            0.65 + 0.2 * a.cos()
        };
        c.spawn((
            Woodland,
            model(if rock { "basalt" } else { "grove" }),
            Transform::from_xyz(x, y - if rock { 1.8 } else { 2.6 }, z)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(Vec3::splat(scale)),
        ));
    }
    for (x, z) in [
        (-3.55, 51.),
        (3.55, 48.),
        (-3.6, 32.),
        (3.6, 26.),
        (-4., -10.),
        (4., -10.),
    ] {
        c.spawn((model("lantern"), Transform::from_xyz(x, 9., z)));
        c.spawn((
            PointLight {
                color: Color::srgb(1., 0.53, 0.2),
                intensity: 95000.,
                range: 6.5,
                ..default()
            },
            Transform::from_xyz(x, 11.38, z),
        ));
    }
    for (index, (x, z)) in homes().enumerate() {
        c.spawn((
            model(&format!("house{}", (index + index / 5) % 4)),
            Transform::from_xyz(x, height(x, z), z)
                .with_rotation(Quat::from_rotation_y(if index % 3 == 0 {
                    0.
                } else {
                    -x.signum() * TAU / 4.
                }))
                .with_scale(Vec3::new(1., 1. + 0.26 * (x + z).sin(), 1.)),
        ));
    }
    for (name, x, z) in [
        ("temple", 0., -27.),
        ("mill", 27., 61.),
        ("gate", 0., -2290.),
        ("cave", 0., -193.),
        ("cave", 0., -2437.),
        ("farm", 38., 80.),
        ("farm", 61., 80.),
        ("farm", 38., 100.),
        ("farm", -41., 73.),
        ("verge", 0., 0.),
    ] {
        c.spawn((model(name), Transform::from_xyz(x, height(x, z), z)));
    }
    for i in 0..if cfg!(target_arch = "wasm32") {
        165
    } else {
        320
    } {
        let a = i as f32 * 2.39996;
        let r = if i < 60 {
            70. + i as f32 * 1.4
        } else {
            180. + (i - 60) as f32
                * if cfg!(target_arch = "wasm32") {
                    17.
                } else {
                    7.
                }
        };
        let (x, z) = (r * a.sin(), r * a.cos());
        let y = height(x, z);
        if y > 4. && foothills(x, z) == 0. && x.abs() > 16. && !(z > 48. && z < 115. && x < 90.) {
            c.spawn((
                model("grove"),
                Woodland,
                Transform::from_xyz(x, y - 1., z)
                    .with_scale(Vec3::splat((r / 120.).clamp(0.8, 3.)))
                    .with_rotation(Quat::from_rotation_y(a)),
            ));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basins_are_under_water() {
        assert!(height(-440., 120.) < -50.);
        assert!(height(4300., 500.) < -295.);
        assert!(height(0., 0.) > 0.);
    }
    #[test]
    fn foothill_road_and_terraces() {
        for z in -209..=-68 {
            assert_eq!(height(0., z as f32), 9.);
        }
        assert!(height(50., -130.) > 25.);
        for (x, z) in homes() {
            assert_eq!(height(x, z), 9.);
        }
    }
    #[test]
    fn routes() {
        for z in -180..=55 {
            assert!(open(0., z as f32) || (-37..=-17).contains(&z));
        }
        assert!(!open(-440., 120.) && !open(3300., 0.) && !open(14., 30.));
        assert!(height(380., -3000.) > 900.);
    }
}

pub fn finishes(
    added: Query<
        (
            &bevy::gltf::GltfMaterialName,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Added<bevy::gltf::GltfMaterialName>,
    >,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (name, handle) in &added {
        let Some(m) = materials.get_mut(&handle.0) else {
            continue;
        };
        m.metallic = 0.;
        m.perceptual_roughness = 0.88;
        m.reflectance = 0.26;
        match name.0.as_str() {
            "Basalt" => {
                m.base_color_texture = Some(server.load("stone.png"));
                m.perceptual_roughness = 0.78;
            }
            "Flame" => m.emissive = LinearRgba::rgb(10., 3.1, 0.47),
            "Gilt" => {
                m.metallic = 0.34;
                m.perceptual_roughness = 0.31;
                m.reflectance = 0.6;
            }
            "Masonry" => m.base_color_texture = Some(server.load("surfaces.png")),
            "Foliage" => {
                m.base_color_texture = Some(server.load("leaves.png"));
                m.alpha_mode = AlphaMode::Mask(0.47);
                m.double_sided = true;
                m.cull_mode = None;
            }
            "Glazing" => m.emissive = LinearRgba::rgb(1.7, 0.54, 0.11),
            "Grass" => {
                m.double_sided = true;
                m.cull_mode = None;
            }
            _ => {}
        }
    }
}

// Approximate local relief from dark joints in the paving. Sample both
// short and long baselines for a broken specular highlight across stones.
pub fn paving_relief(
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    server: Res<AssetServer>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    let Some(stone) = server.get_handle::<Image>("stone.png") else {
        return;
    };
    let Some(source) = images.get(&stone) else {
        return;
    };
    let Some(data) = source.data.as_ref() else {
        return;
    };
    let w = source.width() as usize;
    let h = source.height() as usize;
    if data.len() != 4 * w * h {
        return;
    }
    let mut pixels = Vec::with_capacity(data.len());
    for y in 0..h {
        for x in 0..w {
            let at =
                |dx: usize, dy: usize| data[4 * (((y + dy) % h) * w + (x + dx) % w) + 1] as f32;
            let v = Vec3::new(
                at(w - 2, 0) - at(2, 0) + at(w - 6, 0) - at(6, 0),
                at(0, 2) - at(0, h - 2) + at(0, 6) - at(0, h - 6),
                245.,
            )
            .normalize();
            pixels.extend_from_slice(&[
                (127.5 + 127.5 * v.x) as u8,
                (127.5 + 127.5 * v.y) as u8,
                (127.5 + 127.5 * v.z) as u8,
                255,
            ]);
        }
    }
    use bevy::render::render_resource::{TextureDimension, TextureFormat};
    let size = source.texture_descriptor.size;
    let normal = images.add(Image::new(
        size,
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        default(),
    ));
    for (_, m) in materials.iter_mut() {
        if m.base_color_texture.as_ref() == Some(&stone) {
            m.normal_map_texture = Some(normal.clone());
        }
    }
    *done = true;
}

#[derive(Component)]
pub struct Woodland;

#[derive(Component)]
pub struct GroundCover;

// Hide whole scene roots so the renderer can skip their descendant meshes
// and shadow passes when far away or inside the buried facility.
pub fn woodland_range(
    camera: Single<&Transform, With<Camera3d>>,
    mut clusters: Query<(&Transform, &mut Visibility, Has<GroundCover>), With<Woodland>>,
) {
    let limit: f32 = if cfg!(target_arch = "wasm32") {
        550.
    } else {
        1250.
    };
    for (t, mut visibility, understory) in &mut clusters {
        let limit = if understory { 48. } else { limit };
        let visible = camera.translation.y > -40.
            && t.translation.distance_squared(camera.translation) < limit * limit;
        visibility.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
