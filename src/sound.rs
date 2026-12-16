use crate::campaign::Story;
use bevy::prelude::*;

#[derive(Component)]
struct Score;

pub fn install(app: &mut App) {
    app.add_systems(
        Startup,
        |mut commands: Commands, assets: Res<AssetServer>| {
            commands.spawn((
                Score,
                AudioPlayer::new(assets.load("bells.ogg")),
                PlaybackSettings::LOOP,
            ));
        },
    )
    .add_systems(Update, cues.after(crate::adventure::play));
}
fn cues(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    music: Query<&AudioSink, With<Score>>,
    assets: Res<AssetServer>,
    story: Res<Story>,
    mut previous: Local<(usize, f32)>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        for player in &music {
            player.toggle_playback();
        }
    }
    let cue = if previous.0 != story.stage {
        Some("gift.ogg")
    } else if previous.1 < story.cooldown {
        Some("pulse.ogg")
    } else {
        None
    };
    if let Some(name) = cue {
        commands.spawn((
            AudioPlayer::new(assets.load(name)),
            PlaybackSettings::DESPAWN,
        ));
    }
    *previous = (story.stage, story.cooldown);
}
