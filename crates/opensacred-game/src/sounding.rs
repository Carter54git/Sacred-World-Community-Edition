//! Whether a line that the game keeps to ask about later still sounds (#5784): the voices' lines,
//! idle noises and breaths, the remarks and the dialogues' voice-overs, each kept as it plays
//! ([`Sounding::keep`]) and asked through [`Sounding::sounds`]. The audio thread tells (Kira's
//! playback state), but under `--fixed-step` the game's clock does, from the time a line began,
//! its sample's length and its rate ([`reckon`]), so that what waits on a line falls on the same
//! steps in every run of a seed (docs/10 §5, "The fixed step").

use std::any::TypeId;
use std::collections::HashMap;

use bevy::prelude::{
    App, AssetId, AssetServer, Assets, Handle, Plugin, PreUpdate, Res, ResMut, Resource, Time,
};
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, PlaybackState,
};

/// The lines that the game asks about: under the fixed step, each that sounds by the game's clock;
/// else none, the audio thread telling.
#[derive(Resource, Default)]
pub struct Sounding {
    /// Whether the lines are reckoned by the game's clock (`--fixed-step`).
    fixed: bool,
    /// The lines that sound, by their instances.
    lines: HashMap<AssetId<AudioInstance>, Line>,
}

/// A line that sounds under the fixed step.
struct Line {
    /// Its sample, whose length it lasts.
    sample: Handle<AudioSource>,
    /// The rate it plays at, of its sample's.
    rate: f64,
    /// The game's time it began, in seconds.
    began: f64,
    /// The channel it plays on, which the audio thread keeps its state by.
    channel: TypeId,
}

/// What the game's clock knows of a line's sample.
enum Sample {
    /// Loaded, of that length in seconds at its own rate.
    Lasts(f64),
    /// Still loading: the line waits for it, and the load holds the steps.
    Loading,
    /// It failed to load, and the line never sounds.
    Failed,
}

impl Sounding {
    /// The register, the lines reckoned by the game's clock where `fixed`.
    pub fn new(fixed: bool) -> Self {
        Self {
            fixed,
            lines: HashMap::new(),
        }
    }

    /// Keeps the line `instance` of `sample`, which plays on the channel `T` at `rate` of its
    /// sample's from the game's time `now`, in seconds; nothing without the fixed step.
    pub fn keep<T: Resource>(
        &mut self,
        instance: &Handle<AudioInstance>,
        sample: &Handle<AudioSource>,
        rate: f64,
        now: f64,
    ) {
        if !self.fixed {
            return;
        }
        self.lines.insert(
            instance.id(),
            Line {
                sample: sample.clone(),
                rate,
                began: now,
                channel: TypeId::of::<T>(),
            },
        );
    }

    /// The line `instance`, which the game stops, sounds no longer: under the fixed step at once,
    /// where the audio thread tells it a frame or two later.
    pub fn stop(&mut self, instance: &Handle<AudioInstance>) {
        self.lines.remove(&instance.id());
    }

    /// Whether the line `instance` sounds on `channel`: playing or waiting to play there by the
    /// audio thread; under the fixed step, kept on that channel and neither stopped nor ended.
    pub fn sounds<T: Resource>(
        &self,
        instance: &Handle<AudioInstance>,
        channel: &AudioChannel<T>,
    ) -> bool {
        if !self.fixed {
            #[expect(
                clippy::disallowed_methods,
                reason = "the one read of a kept line's state, which the fixed step replaces"
            )]
            let state = channel.state(instance);
            return matches!(state, PlaybackState::Playing { .. } | PlaybackState::Queued);
        }
        self.lines
            .get(&instance.id())
            .is_some_and(|line| line.channel == TypeId::of::<T>())
    }

    /// The playback rate kept for `instance` under the fixed step, for tests.
    #[cfg(test)]
    pub(crate) fn rate_of(&self, instance: &Handle<AudioInstance>) -> Option<f64> {
        self.lines.get(&instance.id()).map(|line| line.rate)
    }

    /// Forgets the lines that ended by the game's time `now`, `began + length / rate` (seconds),
    /// and those whose sample failed to load, each sample told by `sample`.
    fn forget_ended(&mut self, now: f64, sample: impl Fn(&Handle<AudioSource>) -> Sample) {
        self.lines.retain(|_, line| match sample(&line.sample) {
            Sample::Lasts(length) => now < line.began + length / line.rate,
            Sample::Loading => true,
            Sample::Failed => false,
        });
    }
}

/// Under the fixed step, forgets the lines that ended by the game's clock, their samples' lengths
/// read once loaded.
fn reckon(
    mut sounding: ResMut<Sounding>,
    sources: Option<Res<Assets<AudioSource>>>,
    server: Option<Res<AssetServer>>,
    time: Res<Time>,
) {
    let (Some(sources), Some(server)) = (sources, server) else {
        return;
    };
    if !sounding.fixed || sounding.lines.is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    sounding.forget_ended(now, |sample| match sources.get(sample) {
        Some(source) => Sample::Lasts(source.sound.duration().as_secs_f64()),
        None if server.load_state(sample).is_failed() => Sample::Failed,
        None => Sample::Loading,
    });
}

/// The register of the lines kept, reckoned by the game's clock under `--fixed-step`.
pub struct SoundingPlugin;

impl Plugin for SoundingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sounding>()
            .add_systems(PreUpdate, reckon);
    }

    fn finish(&self, app: &mut App) {
        let fixed = app.world().contains_resource::<crate::fixed_step::Fixed>();
        app.insert_resource(Sounding::new(fixed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::volumes::Speech;
    use bevy_kira_audio::MainTrack;

    fn instance(n: u128) -> Handle<AudioInstance> {
        Handle::Uuid(
            bevy::asset::uuid::Uuid::from_u128(n),
            std::marker::PhantomData,
        )
    }

    fn sample(n: u128) -> Handle<AudioSource> {
        Handle::Uuid(
            bevy::asset::uuid::Uuid::from_u128(n),
            std::marker::PhantomData,
        )
    }

    #[test]
    fn under_the_fixed_step_a_line_sounds_by_the_games_clock_its_length_over_its_rate() {
        let mut sounding = Sounding::new(true);
        let (line, of) = (instance(1), sample(10));
        sounding.keep::<MainTrack>(&line, &of, 2.0, 5.0);
        let main = AudioChannel::<MainTrack>::default();
        assert!(sounding.sounds(&line, &main));
        // Its sample still loading, it waits, whatever the time.
        sounding.forget_ended(100.0, |_| Sample::Loading);
        assert!(sounding.sounds(&line, &main));
        // A sample of 3 s at twice its rate ends 1.5 s after it began.
        sounding.forget_ended(6.49, |_| Sample::Lasts(3.0));
        assert!(sounding.sounds(&line, &main));
        sounding.forget_ended(6.5, |_| Sample::Lasts(3.0));
        assert!(!sounding.sounds(&line, &main));
    }

    #[test]
    fn under_the_fixed_step_a_stop_a_failed_load_and_another_channel_sound_not() {
        let mut sounding = Sounding::new(true);
        let (stopped, failed, spoken) = (instance(1), instance(2), instance(3));
        for line in [&stopped, &failed] {
            sounding.keep::<MainTrack>(line, &sample(10), 1.0, 0.0);
        }
        sounding.keep::<Speech>(&spoken, &sample(11), 1.0, 0.0);
        sounding.stop(&stopped);
        let (main, speech) = (
            AudioChannel::<MainTrack>::default(),
            AudioChannel::<Speech>::default(),
        );
        assert!(!sounding.sounds(&stopped, &main));
        // The audio thread keeps a line's state by its channel alone.
        assert!(sounding.sounds(&spoken, &speech));
        assert!(!sounding.sounds(&spoken, &main));
        let ten = sample(10);
        sounding.forget_ended(0.0, |of| {
            if *of == ten {
                Sample::Failed
            } else {
                Sample::Lasts(1.0)
            }
        });
        assert!(!sounding.sounds(&failed, &main));
        assert!(sounding.sounds(&spoken, &speech));
    }

    #[test]
    fn without_the_fixed_step_the_audio_thread_tells_and_nothing_is_kept() {
        let mut sounding = Sounding::new(false);
        let main = AudioChannel::<MainTrack>::default();
        let queued = main.play(sample(10)).handle();
        sounding.keep::<MainTrack>(&queued, &sample(10), 1.0, 0.0);
        assert!(sounding.lines.is_empty());
        // Waiting on its channel to play, it sounds; on another, not.
        assert!(sounding.sounds(&queued, &main));
        assert!(!sounding.sounds(&queued, &AudioChannel::<Speech>::default()));
        assert!(!sounding.sounds(&instance(2), &main));
    }
}
