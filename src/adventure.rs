use super::*;
use crate::campaign::{self, Action, STEPS, Story};

#[derive(Component)]
pub struct Enemy(usize);
#[derive(Component)]
pub struct Beacon;
#[derive(Component)]
pub struct Panel;
#[derive(Component)]
pub struct Pulse;
#[derive(Component)]
pub struct Citizen(Vec3, pub(super) f32);

pub fn setup(
    mut c: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let model = |name: &str| SceneRoot(assets.load(format!("{name}.glb#Scene0")));
    c.spawn((Hero, model("hero"), Transform::from_xyz(0., 9., 55.)))
        .with_child((
            PointLight {
                color: Color::srgb(0.84, 0.88, 1.),
                intensity: 2650.,
                range: 7.,
                ..default()
            },
            Transform::from_xyz(-1.4, 2.37, 1.25),
        ));
    for (name, x, z) in [
        ("priest", 2., 44.),
        ("miller", 23., 55.),
        ("well", -19., 0.),
        ("priest", 0., -13.),
        ("miller", 40., 53.),
        ("warden", 2., -2280.),
    ] {
        c.spawn((
            model(name),
            Transform::from_xyz(x, landscape::height(x, z), z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }
    for i in 0..18 {
        let p = Vec3::new(
            (i % 7) as f32 * 10. - 30.,
            9.,
            if i < 7 {
                6.5
            } else if i < 14 {
                23.
            } else {
                38.
            },
        );
        c.spawn((
            Citizen(p, i as f32),
            model(if i % 3 == 0 { "priest" } else { "miller" }),
            Transform::from_translation(p),
        ));
    }
    for (i, s) in STEPS.iter().enumerate() {
        if matches!(s.action, Action::Battle(_)) {
            c.spawn((
                Enemy(i),
                model(if i == 15 { "brute" } else { "warden" }),
                Visibility::Hidden,
                Transform::default().with_scale(Vec3::splat(match i {
                    15 => 1.35,
                    21 => 3.,
                    _ => 1.75,
                })),
            ));
        }
    }
    let glow = |color| StandardMaterial {
        emissive: color,
        ..default()
    };
    c.spawn((
        Beacon,
        Mesh3d(meshes.add(Cuboid::new(0.32, 0.32, 0.32))),
        MeshMaterial3d(materials.add(glow(LinearRgba::rgb(4., 1.9, 0.2)))),
    ));
    c.spawn((
        Pulse,
        Visibility::Hidden,
        Mesh3d(meshes.add(Torus::new(0.93, 1.))),
        MeshMaterial3d(materials.add(glow(LinearRgba::rgb(0.13, 3., 6.)))),
    ));
    for (x, z) in [
        (-5., 37.),
        (5., 37.),
        (-5., 53.),
        (5., 53.),
        (0., -13.),
        (20., 57.),
        (40., 51.),
        (0., -187.),
        (0., -2280.),
        (0., -2427.),
        (0., 9.),
    ] {
        c.spawn((
            PointLight {
                intensity: 16500.,
                range: 10.,
                color: Color::srgb(1., 0.51, 0.19),
                ..default()
            },
            Transform::from_xyz(x, landscape::height(x, z) + 3., z),
        ));
    }
    c.spawn((
        Panel,
        BackgroundColor(Color::srgba(0.026, 0.043, 0.06, 0.87)),
        BorderColor(Color::srgb(0.86, 0.59, 0.22)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.),
            bottom: Val::Px(22.),
            max_width: Val::Percent(94.),
            border: UiRect::left(Val::Px(3.)),
            padding: UiRect::axes(Val::Px(16.), Val::Px(12.)),
            ..default()
        },
    ))
    .with_child((
        Text::default(),
        TextFont {
            font: assets.load("OpenSans-Semibold.ttf"),
            font_size: 16.,
            ..default()
        },
        TextColor(Color::srgb(1., 0.9, 0.72)),
    ));
}
pub fn ambience(
    time: Res<Time>,
    mut story: ResMut<Story>,
    mut ambient: ResMut<AmbientLight>,
    mut sun: Single<&mut DirectionalLight>,
    sky: Single<&MeshMaterial3d<StandardMaterial>, With<Sky>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fog: Single<&mut DistanceFog>,
    mut panel: Single<&mut Visibility, With<Panel>>,
    atlas: Res<atlas::Atlas>,
    mut citizens: Query<(&Citizen, &mut Transform)>,
) {
    **panel = if story.hidden && !atlas.visible {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    let night = matches!(story.stage,6..=12|15..=16|19..=22) as u8 as f32;
    story.night += (night - story.night) * time.delta_secs().min(0.2);
    let n = story.night;
    sun.illuminance = 24700. - n * 23500.;
    sun.color = Color::srgb(1. - n * 0.66, 0.72 - n * 0.28, 0.45 + n * 0.55);
    ambient.brightness = if campaign::below(story.stage) {
        290.
    } else {
        680. - n * 280.
    };
    if let Some(material) = materials.get_mut(&sky.0) {
        material.base_color = Color::linear_rgb(1. - 0.989 * n, 1. - 0.97 * n, 1. - 0.89 * n);
    }
    fog.color = Color::srgb(0.46 - 0.39 * n, 0.5 - 0.39 * n, 0.61 - 0.4 * n);
    for (citizen, mut t) in &mut citizens {
        let phase = time.elapsed_secs() * 0.32 + citizen.1;
        t.translation = citizen.0
            + Vec3::X * (phase.sin() * 6.)
            + Vec3::Y * (0.024 * (phase * 23.).sin().abs());
        t.rotation = Quat::from_rotation_y(-phase.cos().signum() * std::f32::consts::FRAC_PI_2);
    }
}
fn target(s: &Story) -> Vec3 {
    let step = &STEPS[s.stage];
    Vec3::new(
        step.x,
        if campaign::below(s.stage) {
            -80.
        } else {
            landscape::height(step.x, step.z)
        },
        step.z,
    )
}
fn combat(
    story: &mut Story,
    enemy: &mut Transform,
    hero: &mut Transform,
    attack: bool,
    dt: f32,
) -> bool {
    let delta = hero.translation - enemy.translation;
    let distance = delta.xz().length();
    let dir = Vec3::new(delta.x, 0., delta.z).normalize_or_zero();
    if distance > 0.01 {
        enemy.look_to(dir, Vec3::Y);
    }
    story.cooldown = (story.cooldown - dt).max(0.);
    story.rest = (story.rest - dt).max(0.);
    if story.strike > 0. {
        story.strike = (story.strike - dt).max(0.);
        if story.strike == 0. {
            if distance < 4.2 {
                story.hp = story.hp.saturating_sub(2);
            }
            story.rest = 1.2;
        }
    } else if distance < 3.6 && story.rest == 0. {
        story.strike = 0.85;
    } else if distance > 2.7 && distance < 25. {
        let q = enemy.translation + dir * dt * 3.1;
        if landscape::walkable(q) {
            enemy.translation = q;
            enemy.translation.y = landscape::floor(q);
        }
    }
    if story.hp == 0 {
        hero.translation = story.respawn;
        enemy.translation = target(story);
        story.reset_encounter();
        story.notice("You wake at the last checkpoint. Step back when the beast winds up.");
        return false;
    }
    if attack && story.cooldown == 0. {
        story.cooldown = 0.48;
        if distance < 5.4 {
            story.enemy_hp = story.enemy_hp.saturating_sub(1);
        }
    }
    story.enemy_hp == 0
}
pub fn play(
    atlas: Res<atlas::Atlas>,
    mut view: ResMut<View>,
    mut story: ResMut<Story>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut hero: Single<&mut Transform, With<Hero>>,
    mut beacon: Single<(&mut Transform, &mut Visibility), (With<Beacon>, Without<Hero>)>,
    mut pulse: Single<
        (&mut Transform, &mut Visibility),
        (With<Pulse>, Without<Beacon>, Without<Hero>),
    >,
    mut enemies: Query<
        (&Enemy, &mut Transform, &mut Visibility),
        (Without<Pulse>, Without<Beacon>, Without<Hero>),
    >,
    citizens: Query<
        (&Citizen, &Transform),
        (
            Without<Hero>,
            Without<Enemy>,
            Without<Beacon>,
            Without<Pulse>,
        ),
    >,
    mut text: Single<&mut Text>,
) {
    use KeyCode::*;
    if atlas.visible {
        text.0="HALIDOM    /    North up    |    White dot: you    |    Gold: destination\nTab closes the map. R switches between local and island views.".into();
        return;
    }
    let dt = time.delta_secs().min(0.15);
    if keys.just_pressed(KeyH) {
        story.hidden = !story.hidden;
    }
    if keys.just_pressed(KeyL) {
        if let Some(saved) = campaign::load() {
            *story = saved;
            hero.translation = story.respawn;
            view.yaw = 0.;
            story.notice("Checkpoint restored.");
            for (_, _, mut v) in &mut enemies {
                *v = Visibility::Hidden;
            }
        } else {
            story.notice("No checkpoint found.");
        }
    }
    story.message_time = (story.message_time - dt).max(0.);
    let mut goal = STEPS
        .get(story.stage)
        .map(|_| target(&story))
        .unwrap_or_default();
    let mut won = false;
    for (enemy, mut t, mut visible) in &mut enemies {
        if story.stage == enemy.0 {
            if *visible == Visibility::Hidden {
                t.translation = goal;
            }
            *visible = Visibility::Visible;
            won = combat(&mut story, &mut t, &mut hero, keys.just_pressed(Space), dt);
            goal = t.translation;
            t.rotation *= Quat::from_rotation_x(story.strike * 0.65);
        } else if enemy.0 == 7 && story.stage == 8 && *visible == Visibility::Visible {
            let p = &mut t.translation;
            p.z = (p.z - 18. * dt).max(-193.);
            p.x =
                15. * ((-p.z - 4.) / 12.).clamp(0., 1.) * (1. - ((-p.z - 45.) / 20.).clamp(0., 1.));
            p.y = landscape::height(p.x, p.z);
            if p.z <= -192. {
                *visible = Visibility::Hidden;
            }
        } else {
            *visible = Visibility::Hidden;
        }
    }
    *pulse.1 = if story.cooldown > 0.16 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    pulse.0.translation = hero.translation + Vec3::Y * 0.87;
    pulse.0.scale = Vec3::splat(((0.48 - story.cooldown) * 17.).max(0.02));
    let Some(step) = STEPS.get(story.stage) else {
        *beacon.1 = Visibility::Hidden;
        text.0 = if story.hidden {
            String::new()
        } else {
            "HALIDOM    /    OPEN SKY\nMira sets the first pump turning. The sea is still there. This time you choose.\nThe End    |    Explore freely    |    H hides this panel".into()
        };
        return;
    };
    let d = goal.xz() - hero.translation.xz();
    let range = d.length();
    let angle = (-d.x).atan2(-d.y) - view.yaw;
    let guide = if angle.cos() > 0.91 {
        "ahead"
    } else if angle.cos() < -0.91 {
        "behind"
    } else if angle.sin() > 0. {
        "left"
    } else {
        "right"
    };
    *beacon.1 = if story.hidden {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    beacon.0.translation = goal + Vec3::Y * (3.45 + 0.16 * (time.elapsed_secs() * 3.).sin());
    beacon.0.rotation =
        Quat::from_rotation_y(time.elapsed_secs() * 2.) * Quat::from_rotation_z(0.785);
    let battle = matches!(step.action, Action::Battle(_));
    let hint = if range < 4. && !battle {
        "[ E ]".to_owned()
    } else {
        format!("{range:.0} m  /  {guide}")
    };
    let neighbor = citizens
        .iter()
        .find(|(_, t)| t.translation.distance(hero.translation) < 3.);
    if let Some((person, _)) = neighbor {
        if keys.just_pressed(KeyF) {
            let gossip = [
                "The baker found sacks of flour in the temple. Every sack weighed the same.",
                "When the fever took my sister, someone left a baby on the altar.",
                "At school they teach us four laws. No one can tell me who wrote them.",
                "Last winter a smith built a clock. Iron came for him before the hour struck.",
                "I saw a star stop above the mill. I swear it was watching us.",
                "My grandfather called the sea a road. He only said it once.",
            ];
            let free = story.stage >= 23;
            story.notice(if free {
                "The bells are silent. Shall we see what lies beyond the rim?"
            } else {
                gossip[person.1 as usize % gossip.len()]
            });
        }
    }
    let help = if battle {
        format!(
            "Life {} / 6    Enemy {}    SPACE pulse    {}",
            story.hp,
            story.enemy_hp,
            if story.strike > 0. {
                "DODGE NOW"
            } else {
                "Stay within 5 m"
            }
        )
    } else if neighbor.is_some() {
        "[ F ]   Listen to a villager".into()
    } else if story.stage == 0 {
        "WASD move   Drag to look   Shift run   L load   H hide   Tab map".into()
    } else {
        "".into()
    };
    let line = if story.message_time > 0. {
        story.message.as_str()
    } else {
        step.line
    };
    text.0 = if story.hidden {
        String::new()
    } else {
        format!(
            "{}     /     {}\n{}\n{}     {}{}",
            campaign::chapter(story.stage),
            if story.night > 0.5 { "NIGHT" } else { "DAY" },
            line,
            step.goal,
            hint,
            if help.is_empty() {
                String::new()
            } else {
                format!("\n{help}")
            }
        )
    };
    if won || (!battle && range < 4. && keys.just_pressed(KeyE)) {
        if campaign::arrival(step.action).is_some() {
            view.yaw = if matches!(step.action, Action::Rise) {
                std::f32::consts::PI
            } else {
                0.
            };
        }
        story.advance(&mut hero);
        if !campaign::save(&story) {
            story.notice("Cannot write checkpoint. This session can continue.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    // Search a metre grid, using the same collision and layer selection as travel.
    fn approach(from: Vec3, to: Vec3) -> Vec3 {
        let mut queue = VecDeque::from([from.xz().round().as_ivec2()]);
        let mut seen = HashSet::new();
        while let Some(cell) = queue.pop_front() {
            if !seen.insert(cell) {
                continue;
            }
            let mut p = Vec3::new(cell.x as f32, from.y, cell.y as f32);
            if !landscape::walkable(p)
                || p.x.abs() > 90.
                || p.z > 90.
                || p.z < -2450.
                || (from.z > -500. && p.z < -300.)
            {
                continue;
            }
            if p.xz().distance(to.xz()) < 3.8 {
                p.y = landscape::floor(p);
                return p;
            }
            for delta in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                queue.push_back(cell + delta);
            }
        }
        panic!("no route from {from:?} to {to:?}");
    }
    #[test]
    fn every_objective_is_reachable_and_checkpoints_round_trip() {
        let mut s = Story::default();
        let mut hero = Transform::from_translation(s.respawn);
        for (i, step) in STEPS.iter().enumerate() {
            assert_eq!(i, s.stage);
            let destination = target(&s);
            hero.translation = approach(hero.translation, destination);
            if let Action::Battle(hp) = step.action {
                let mut enemy = Transform::from_translation(destination);
                assert_eq!(s.enemy_hp, hp);
                let mut won = false;
                for _ in 0..60 {
                    if combat(&mut s, &mut enemy, &mut hero, true, 0.1) {
                        won = true;
                        break;
                    }
                }
                assert!(won, "battle {i}");
            }
            s.advance(&mut hero);
            s = Story::decode(&s.encode()).expect("valid checkpoint");
            assert_eq!(campaign::below(s.stage), hero.translation.y < -40.);
        }
        assert_eq!(s.stage, 26);
        assert!(hero.translation.y > 0.);
    }
    #[test]
    fn cooldown_strike_and_recovery() {
        let mut s = Story {
            stage: 7,
            ..default()
        };
        s.reset_encounter();
        let mut hero = Transform::from_xyz(0., 9., 10.);
        let mut enemy = Transform::from_translation(target(&s));
        combat(&mut s, &mut enemy, &mut hero, true, 0.1);
        combat(&mut s, &mut enemy, &mut hero, true, 0.1);
        assert_eq!(s.enemy_hp, 3);
        hero.translation.z += 9.;
        for _ in 0..9 {
            combat(&mut s, &mut enemy, &mut hero, false, 0.1);
        }
        assert_eq!(s.hp, 6);
        hero.translation = enemy.translation + Vec3::Z;
        for _ in 0..80 {
            combat(&mut s, &mut enemy, &mut hero, false, 0.1);
        }
        assert_eq!(hero.translation, s.respawn);
        assert_eq!((s.enemy_hp, s.hp), (4, 6));
    }
    #[test]
    fn invalid_progress_is_rejected() {
        for value in [
            "H1 11 0 9 0",
            "H1 999 2 9 44",
            "H1 0 NaN 9 0",
            "H1 10 5 -80 20",
            "",
        ] {
            assert!(Story::decode(value).is_none());
        }
    }
}

// Contact occlusion under feet also reads in deep shade, where a directional
// shadow cannot darken the ground any further.
pub fn foot_shadows(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    people: Query<(Entity, &SceneRoot), Added<SceneRoot>>,
    mut shared: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
) {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    for (entity, scene) in &people {
        let Some(path) = scene.0.path() else { continue };
        if !matches!(
            path.path().to_str(),
            Some("hero.glb" | "miller.glb" | "priest.glb")
        ) {
            continue;
        }
        let (plane, material) = shared.get_or_insert_with(|| {
            let mut pixels = Vec::new();
            for y in 0..64 {
                for x in 0..64 {
                    let p = Vec2::new(x as f32 - 31.5, y as f32 - 31.5) / 32.;
                    let alpha = (1. - p.length_squared()).max(0.).powi(3);
                    pixels.extend_from_slice(&[21, 13, 16, (alpha * 185.) as u8]);
                }
            }
            let image = images.add(Image::new(
                Extent3d {
                    width: 64,
                    height: 64,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                pixels,
                TextureFormat::Rgba8UnormSrgb,
                default(),
            ));
            (
                meshes.add(Plane3d::default().mesh().size(1.05, 0.82)),
                materials.add(StandardMaterial {
                    base_color_texture: Some(image),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    ..default()
                }),
            )
        });
        commands.entity(entity).with_child((
            Mesh3d(plane.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0., 0.033, 0.),
            bevy::pbr::NotShadowCaster,
        ));
    }
}
