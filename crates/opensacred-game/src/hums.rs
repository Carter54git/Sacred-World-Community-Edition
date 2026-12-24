//! The loops that the spells' and arts' objects hold while they live (#1173; docs/re/sound.md,
//! "Spells and arts"): an object's particle system starts its loop as it starts (`0x6934E0`),
//! keeps its channel (`+0xB0`) and stops it as it ends; each at the object, at the place's factor 1
//! (a torch's 0.4, [`Loudness`]) and the sample's own rate (a rate rolled once, [`Rate`]). An
//! entity that carries a [`Hum`] loops its sound at its place, panned and fading by it, until it
//! goes or the hum is taken from it.

use bevy::prelude::*;

use crate::frame::Playing;
use crate::game::AppState;
use crate::hero::Body;

/// A loop, of a sound id, at its entity while it carries it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Hum(pub u32);

/// A hum's place's factor where it is not 1 (`playSFX`'s seventh argument, `sfx::placed_by`): the
/// torches' 0.4 (`torches`, `0x7753CB`, #3331), as loud as any sample at the torch and silent
/// from 360 pixels.
#[derive(Component, Clone, Copy, Debug)]
pub struct Loudness(pub f32);

/// A hum's rate where it is not its sample's own: `playSFX`'s rate's factor and its roll,
/// drawn once as the loop starts ([`crate::sfx::Sfx::rate`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct Rate(pub (f32, crate::sfx::Roll));

/// One active object hum: its source entity, audio handle, and last applied `(volume, pan)`.
type HumLoop = (
    Entity,
    Handle<bevy_kira_audio::AudioInstance>,
    Option<(f32, f32)>,
);

/// The loops that play, each at its entity with its last applied `(volume, pan)`.
#[derive(Resource, Default)]
struct Hums(Vec<HumLoop>);

/// Starts each new hum's loop, keeps each at its entity's place at every frame
/// (docs/decisions/sound.md, "Placed sounds placed again at every frame"), and stops a loop whose
/// entity goes or no longer carries it.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries, with their components, as arguments"
)]
fn hum(
    mut hums: ResMut<Hums>,
    humming: Query<(
        Entity,
        &Hum,
        &GlobalTransform,
        Option<&Loudness>,
        Option<&Rate>,
    )>,
    heroes: Query<&GlobalTransform, With<Body>>,
    mut sfx: ResMut<crate::sfx::Sfx>,
    heard: Res<crate::sfx::Listener>,
    assets: Res<AssetServer>,
    (audio, played): (Res<bevy_kira_audio::Audio>, Res<crate::events::Played>),
    mut instances: ResMut<Assets<bevy_kira_audio::AudioInstance>>,
) {
    use crate::events::PlayNoted;
    use bevy_kira_audio::prelude::AudioTween;
    hums.0.retain(|(entity, handle, _)| {
        let keep = humming.contains(*entity);
        if !keep && let Some(mut instance) = instances.get_mut(handle) {
            instance.stop(AudioTween::default());
        }
        keep
    });
    for (entity, &Hum(sound), _, _, rate) in &humming {
        if hums.0.iter().any(|(playing, ..)| *playing == entity) {
            continue;
        }
        let Some((id, file)) = sfx.with_id(sound) else {
            continue;
        };
        let rate = rate.map_or(1.0, |&Rate(rate)| sfx.rate(rate));
        let sample = sfx.sample(id, file, &assets);
        let handle = audio
            .play_noted(sample, &played)
            .looped()
            .with_volume(crate::sfx::decibels(0.0))
            .with_playback_rate(f64::from(rate))
            .handle();
        debug!("hums: {entity}'s loop {sound} starts");
        hums.0.push((entity, handle, None));
    }
    let hero = heroes.iter().next().map(GlobalTransform::translation);
    for (entity, handle, applied) in &mut hums.0 {
        let Ok((_, _, at, loudness, _)) = humming.get(*entity) else {
            continue;
        };
        let factor = loudness.map_or(1.0, |&Loudness(loudness)| loudness);
        let (volume, pan) = crate::sfx::placed_at_by(at.translation(), hero, *heard, factor);
        crate::sfx::update_miles(&mut instances, handle, applied, volume, pan);
    }
}

/// Stops the loops as the game ends.
fn hush(mut hums: ResMut<Hums>, mut instances: ResMut<Assets<bevy_kira_audio::AudioInstance>>) {
    for (_, handle, _) in hums.0.drain(..) {
        if let Some(mut instance) = instances.get_mut(&handle) {
            instance.stop(bevy_kira_audio::prelude::AudioTween::default());
        }
    }
}

/// The objects' loops.
pub struct HumsPlugin;

impl Plugin for HumsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.init_resource::<Hums>()
            .add_systems(OnExit(AppState::InGame), hush)
            .add_systems(
                Update,
                hum.in_set(Playing).run_if(in_state(AppState::InGame)),
            );
    }
}
