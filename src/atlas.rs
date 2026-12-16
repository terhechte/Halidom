// North is negative Z. Both atlas scales use the same height and collision
// functions as travel, so the plan stays aligned with the playable world.
use crate::{
    Hero,
    campaign::{STEPS, Story},
    landscape,
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Resource, Default)]
pub struct Atlas {
    pub visible: bool,
    wide: bool,
}
#[derive(Component)]
pub struct Sheet;
const N: u32 = 352;
pub fn setup(mut c: Commands, mut images: ResMut<Assets<Image>>) {
    let paper = Image::new_fill(
        Extent3d {
            width: N,
            height: N,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    c.spawn((
        Sheet,
        ImageNode::new(images.add(paper)),
        Visibility::Hidden,
        ZIndex(4),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(5.),
            right: Val::Percent(4.),
            width: Val::VMin(66.),
            height: Val::VMin(66.),
            border: UiRect::all(Val::Px(3.)),
            ..default()
        },
        BorderColor(Color::srgb(0.94, 0.78, 0.49)),
    ));
}
pub fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut atlas: ResMut<Atlas>,
    hero: Single<&Transform, With<Hero>>,
    story: Res<Story>,
    mut panel: Single<(&ImageNode, &mut Visibility), With<Sheet>>,
    mut images: ResMut<Assets<Image>>,
) {
    if keys.just_pressed(KeyCode::Tab) {
        atlas.visible = !atlas.visible;
        atlas.wide = false;
    } else if atlas.visible && keys.just_pressed(KeyCode::KeyR) {
        atlas.wide = !atlas.wide;
    } else {
        return;
    }
    *panel.1 = if atlas.visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if !atlas.visible {
        return;
    }
    let p = hero.translation;
    let lab = p.y < -40.;
    let (center, span) = if lab {
        (Vec2::new(0., -232.), 114.)
    } else if atlas.wide {
        (Vec2::new(0., -350.), 8200.)
    } else {
        (p.xz(), 310.)
    };
    let scale = span / N as f32;
    let marker = STEPS.get(story.stage).map(|s| Vec2::new(s.x, s.z));
    let Some(image) = images.get_mut(&panel.0.image) else {
        return;
    };
    for j in 0..N {
        for i in 0..N {
            let q = center + (Vec2::new(i as f32, j as f32) - Vec2::splat(N as f32 * 0.5)) * scale;
            let h = landscape::height(q.x, q.y);
            let mut rgb = if lab {
                if landscape::walkable(Vec3::new(q.x, -80., q.y)) {
                    [52, 140, 146]
                } else {
                    [14, 27, 42]
                }
            } else if h < 0. {
                [31, 76, 96]
            } else if !atlas.wide && !landscape::open(q.x, q.y) {
                [110, 65, 41]
            } else if q.x.abs() < 3. && q.y.abs() < 130. || q.y.abs() < 3. && q.x.abs() < 75. {
                [233, 203, 146]
            } else if h > 880. {
                [231, 226, 205]
            } else if h > 165. {
                [141, 112, 81]
            } else {
                [104, 132, 79]
            };
            if !lab && h > 0. {
                let relief = (1. + (landscape::height(q.x + scale, q.y + scale) - h) * 0.019)
                    .clamp(0.65, 1.34);
                for channel in &mut rgb {
                    *channel = (*channel as f32 * relief).min(255.) as u8;
                }
            }
            if marker.is_some_and(|m| (m - q).abs().element_sum() < scale * 10.) {
                rgb = [255, 185, 44];
            }
            let distance = p.xz().distance(q) / scale;
            if distance < 5. {
                rgb = [244, 252, 255];
            } else if distance < 7. {
                rgb = [18, 39, 47];
            }
            if (i as i32 - 23).abs() < 6
                && (16..36).contains(&j)
                && (i as i32 - 23).abs() * 3 < (j - 15) as i32
            {
                rgb = [255, 238, 202];
            }
            image.pixel_bytes_mut(UVec3::new(i, j, 0)).unwrap()[..3].copy_from_slice(&rgb);
        }
    }
}
