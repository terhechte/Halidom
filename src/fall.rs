use crate::{Hero, Sky};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct Opening {
    elapsed: f32,
    finished: bool,
}

#[derive(Component)]
pub struct Ember(Vec3);

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shard = meshes.add(Cuboid::new(0.024, 0.023, 0.29));
    for i in 0..5 {
        let color = [
            (8., 1., 0.4),
            (0.5, 2., 12.),
            (10., 6., 1.),
            (4., 0.3, 9.),
            (0.3, 7., 6.),
        ][i];
        let glow = materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(color.0, color.1, color.2),
            ..default()
        });
        for j in 0..22 {
            let a = (j * 5 + i) as f32 * 2.39996;
            let y = (j as f32 - 11.) / 11.;
            let speed = 8. + 7. * (a * 11.).cos();
            let v = Vec3::new(a.sin(), y, a.cos()).normalize() * speed;
            c.spawn((
                Ember(v),
                Mesh3d(shard.clone()),
                MeshMaterial3d(glow.clone()),
                Transform::from_xyz(0., 87., 55.),
            ));
        }
    }
}
pub fn active(o: Res<Opening>) -> bool {
    !o.finished
}
pub fn fall(
    mut commands: Commands,
    mut opening: ResMut<Opening>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut camera: Single<&mut Transform, (With<Camera3d>, Without<Hero>)>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<Hero>, Without<Camera3d>)>,
    mut embers: Query<
        (Entity, &Ember, &mut Transform),
        (Without<Hero>, Without<Camera3d>, Without<Sky>),
    >,
    mut text: Single<&mut Text>,
) {
    opening.elapsed += time.delta_secs().min(0.15);
    let t = opening.elapsed;
    if t >= 5.2 || keys.get_just_pressed().next().is_some() {
        for (entity, _, _) in &mut embers {
            commands.entity(entity).despawn();
        }
        **hero = Transform::from_xyz(0., 9., 55.);
        let eye = Vec3::new(0., 10.72, 60.9);
        **camera = Transform::from_translation(eye).looking_at(Vec3::new(0., 10.52, 55.), Vec3::Y);
        sky.translation = eye;
        opening.finished = true;
        return;
    }
    let origin = Vec3::new(0., 87., 55.);
    let f = (t / 4.).min(1.);
    hero.translation = origin - Vec3::Y * 78. * f * f;
    let roll = (1. - (t - 4.).clamp(0., 1.)) * 1.36;
    hero.rotation = Quat::from_rotation_x(roll) * Quat::from_rotation_z(f * std::f32::consts::TAU);
    for (_, ember, mut transform) in &mut embers {
        transform.translation = origin + ember.0 * t - Vec3::Y * 4.9 * t * t;
        transform.look_to(ember.0 - Vec3::Y * 9.8 * t, Vec3::Y);
        transform.scale = Vec3::splat((4. - t).max(0.));
    }
    let pan = (1. - t / 5.2).max(0.);
    let eye = hero.translation + Vec3::new(-8. * pan, 1.72 + 5. * pan, 5.9 + 10. * pan);
    **camera = Transform::from_translation(eye).looking_at(hero.translation + Vec3::Y, Vec3::Y);
    sky.translation = eye;
    text.0 =
        "H A L I D O M     /     Ten thousand years after the flood\nPress any key to skip".into();
}
