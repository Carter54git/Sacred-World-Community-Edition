//! Music: the peace stream of the region's music and the ambient loop in turns, as the client
//! plays them (docs/re/sound.md, "The region's music" and "The peace stream's alternation";
//! #1177). Each sector names its music by sound id (`sectors.keyx +0x2D8`: `MUSIC_WOOD01` at the
//! start, `MUSIC_DESERT01`, `MUSIC_KARIBIK`, …); by day the music and the ambient loop of the
//! place's nature (`atmosphere`) take the stream for 180 s each in turn
//! (`opensacred_rules::music::Stream`), the first by a roll, crossfading over 7 s, the tracks
//! looping. The dusk and the night ask for the ambient loop and hold the timer, so that the music
//! comes back 180 s into the dawn or the day; a sector without music keeps the region's music of
//! the last sector of one, as the original posts it no region's event (`0x626915`), and the
//! stream goes on with it; entering a sector of another music in the music's phase crossfades to
//! it. The spot loops of the cemetery and the arenas (`ATMOSPOT_*`) take the stream while the
//! hero stands in their sectors, the cycle held (docs/decisions/sound.md, "Peace stream's
//! ambient and spot loops"). Only the tracks playing are loaded: `bevy_kira_audio` decodes a
//! whole file into memory, some 85 MB for a track of four minutes, as it does not stream.
//!
//! The campaign's sieges and its world's change override a sector's music (`0x67A7A0`, #55,
//! [`music_of`]): the scripts' variables `RegionChange`, a bit for each sieged region, and
//! `Globalchange1`, whose bit 1 the evil's turn of the quest 45 sets, give the villages' and
//! Mascarell's music the military siege's, and any music of a sieged region the undead siege's.
//!
//! The fights' music and jingles (#1948, [`fight`]): the foes about the hero weighed once a
//! second play a jingle once over the stream, or cut in a fight's music on the music's
//! channel, which the fight's end gives back to the stream (`opensacred_rules::music::Fight`).
//!
//! The hero's death plays `MUSIC_DEATH` once over the stream, on a channel of its own
//! (`0x694FE0`, the once-stream `+0x60C`, #734), at once and unfaded, and turns the stream to the
//! ambient loop (`0x6853F7`).
//!
//! The scripts play on both (#1243, docs/re/sound.md, "Scripts and notices"): a `PlayMusic`
//! crossfades the stream to its music until the stream turns, the hero comes into a sector of
//! music or the scripts give the stream back; a `PlayJingle` plays once over it, turning the
//! music's phase to the ambient loop as the death does; `SetScriptSoundControle` takes the stream
//! from every other music for 300 s at most (`opensacred_rules::music::Stream::control`), the
//! death's music and the fanfares too; and the `ExitQuest` of a side quest sounds a fanfare, the
//! music not dipping under it (docs/decisions/sound.md, "Music kept under a fanfare").
//!
//! At a music's level of 0.001 or below (`volumes`, `opensacred_rules::music::SILENT`; #2348)
//! the stream keeps to the ambient loop: the level set there turns it to the loop, a region's
//! event at it does (unless a fight's music plays), the first phase is the loop, and the switch
//! of the ambient phase takes the loop again; the music played once, the fights' music and the
//! weighing of the foes engaged are refused, and the ambient loop replaces a running fight's
//! music while `fight.playing()` stays true until the fight ends or the level rises.

use crate::sfx::PlayMiles;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use bevy::log::debug;
use bevy::prelude::{
    Added, App, AssetServer, Assets, GlobalTransform, Handle, IntoScheduleConfigs, MessageReader,
    OnExit, Plugin, Query, Res, ResMut, Resource, Time, Transform, Update, With, Without,
    resource_exists,
};
use bevy_kira_audio::prelude::{
    AudioChannel, AudioControl, AudioInstance, AudioSource, AudioTween,
};
use opensacred_data::sound::Sound;
use opensacred_data::world::{SIDE, World};
use opensacred_rules::music::{CROSSFADE, Cue, Fight, Foe, Phase, Places, SILENT, Scene, Stream};
use opensacred_rules::spawning::Rng;

use crate::daynight::{self, Clock};
use crate::events::{PlayNoted, Played};
use crate::fixed_step::LoadTracked as _;
use crate::game::AppState;
use crate::npcs::Dies;
use crate::scripts::ScriptSound;
use crate::{frame, hero, iso};
use bevy_kira_audio::AudioApp;

/// `MUSIC_DEATH`, the music of the hero's death.
const DEATH: u32 = 0x1969;
/// `JINGLE_FANFARE01` and `02`, the fanfares of the side quests' ends, and the third, which none
/// plays (`0x67E3D5`).
const FANFARES: [u32; 3] = [0x198D, 0x198E, 0x198F];
/// `ATMOSPOT_ARENA_INDOOR`, whose sectors play nothing once (`0x694FE0`), and the Gladiator's
/// start sector that `0x6263B0` overrides to it.
const ARENA_INDOOR: u32 = 0x196C;
const ARENA_INDOOR_SECTOR: (u32, u32) = (59, 5);
/// `ATMOSPOT_ARENA_OUTDOOR` (`0x196D`), where a once-stream call with a listed type 689
/// (`TYPE_NPC_WARRIOR_BLOND`) cuts in `SOUND_FX_MUSIC_ARENA01` (`6538`) instead (`0x695080`–
/// `0x69523F`).
const ARENA_OUTDOOR: u32 = 0x196D;
const ARENA_BLOND: u32 = 689;
const ARENA_FIGHT: u32 = 6538;
/// The prefix of the sounds' names, which the scripts may leave out (`0x4ADAA0`).
const PREFIX: &str = "SOUND_FX_";
/// `MUSIC_VILLAGE01` and `MUSIC_MASCARELL`, and the sieges' music that takes their place,
/// `MUSIC_VILLAGE_SIEGE_MILITARY` and `MUSIC_VILLAGE_SIEGE_UNDEAD` (`0x67A7A0`).
const VILLAGE: u32 = 0x1996;
const MASCARELL: u32 = 0x1990;
const SIEGE_MILITARY: u32 = 0x1997;
const SIEGE_UNDEAD: u32 = 0x1998;
/// The spot loops that sectors name for their music: `ATMOSPOT_CEMETERY`,
/// `ATMOSPOT_ARENA_INDOOR` and `ATMOSPOT_ARENA_OUTDOOR` (`0x67A7A0`'s own ways for them).
const SPOTS: [u32; 3] = [0x1968, 0x196C, 0x196D];
/// The scripts' variables of the sieges and of the world's change, found case aside
/// (`0x6263B0`).
pub(crate) const SIEGES: &str = "RegionChange";
pub(crate) const CHANGES: &str = "Globalchange1";
/// The crossfade of the peace stream (`0x69C4BB`).
const FADE: Duration = Duration::from_secs(7);
/// The channel of the music, apart from the effects.
#[derive(Resource)]
pub struct Channel;

/// The channel of what plays once over the stream: the death's music, the jingles and the
/// fanfares (the once-stream `+0x60C`).
#[derive(Resource)]
pub struct Once;

#[derive(Resource)]
pub struct Music {
    /// Each sector's music, area and nature, by the sector, and the track of each music.
    sectors: HashMap<(u32, u32), (u32, u8, u8)>,
    tracks: HashMap<u32, String>,
    /// Each sound's id by its name, lower-cased, the ambient loops' ids (`ATMO…`), which play at
    /// the effects' volume, and the streams' factors other than 1 by their ids (`+0x6B4`).
    ids: HashMap<String, u32>,
    atmo: HashSet<u32>,
    factors: HashMap<u32, f32>,
    /// The peace stream's phase and timer.
    stream: Stream,
    /// Where the stream's tracks, the music's channel's and the ambient loops', were left in
    /// calm, made anew with the game (#3067).
    places: Places,
    /// Until when the stream's crossfade runs, in the game's time.
    fading: Duration,
    /// The phase of the day at the last frame, so both Dusk (`(3, 2)`) and Night (`(3, 3)`) ask
    /// for the ambient loop once on entry (`0x691310`).
    day_phase: Option<daynight::Phase>,
    /// Whether the hero stands in a sector of a spot loop.
    spot: bool,
    /// The sector the hero stood in at the last frame.
    sector: Option<(u32, u32)>,
    /// The music that the scripts' `PlayMusic` put on the stream, until the stream turns.
    scripted: Option<u32>,
    /// The rolls of the fanfares, of the peace stream's first phase and of the fights' music and
    /// jingles.
    dice: Rng,
    /// The track on the music's channel.
    playing: Option<Playing>,
    /// The music played once over the stream, held while it plays.
    once: Option<Handle<AudioSource>>,
    /// The music of the hero's sector, its overrides applied (`+0x692`), and its nature
    /// (`+0xA36`), the last sector's of music in a sector without.
    region: Option<u32>,
    nature: u8,
    /// The fights' weighing, the fight's music that takes the channel, and whether it cuts in
    /// at once.
    fight: Fight,
    fighting: Option<u32>,
    cut: bool,
    /// The groups of the jingles' profiles, `music` (1) and `jingle_extension` (2).
    jingles: HashMap<u32, Vec<Vec<u32>>>,
    /// Fallback `PEACE` track (`0x4261D0(1, 0)`, `0x697730`) picked when a fight ends by day in
    /// `Phase::Music` before any sector has set [`Self::region`].
    fallback: Option<u32>,
    /// The music's level as last set (`+0x7C`), none before the first frame, and whether it is
    /// [`SILENT`] or below.
    level: Option<f32>,
    silent: bool,
}

struct Playing {
    /// Its sound's id.
    id: u32,
    /// Held while the track plays, so that it stays loaded, and its length read.
    track: Handle<AudioSource>,
    instance: Handle<AudioInstance>,
    /// The track, relative to the asset directory.
    file: String,
}

impl Music {
    /// Takes the sectors' music from the world index `world` and the tracks from the sound index
    /// `sound`.
    pub fn new(world: &World, sound: &Sound) -> Self {
        let sectors = world
            .sectors
            .iter()
            .filter(|s| s.music != 0)
            .map(|s| ((s.x, s.y), (s.music, s.area, s.nature)))
            .collect();
        let tracks: HashMap<u32, String> = sound
            .music
            .iter()
            .filter_map(|m| Some((m.id?, crate::sound::music_file(m))))
            .collect();
        let ids = sound
            .names
            .iter()
            .map(|name| (name.name.to_ascii_lowercase(), name.id))
            .collect();
        let atmo = sound
            .names
            .iter()
            .filter(|name| {
                name.name
                    .strip_prefix(PREFIX)
                    .is_some_and(|rest| rest.starts_with("ATMO"))
            })
            .map(|name| name.id)
            .collect();
        let factors = sound
            .names
            .iter()
            .map(|name| (name.id, opensacred_rules::music::factor(&name.name)))
            .filter(|&(_, factor)| factor != 1.0)
            .collect();
        Self {
            sectors,
            tracks,
            ids,
            atmo,
            factors,
            stream: Stream::default(),
            places: Places::default(),
            fading: Duration::ZERO,
            day_phase: None,
            spot: false,
            sector: None,
            scripted: None,
            dice: crate::seed::dice(0x1243),
            playing: None,
            once: None,
            region: None,
            nature: 0,
            fight: Fight::default(),
            fighting: None,
            cut: false,
            jingles: sound
                .profiles
                .iter()
                .filter(|profile| matches!(profile.slot, 1 | 2))
                .map(|profile| (profile.slot, profile.groups.clone()))
                .collect(),
            fallback: None,
            level: None,
            silent: false,
        }
    }

    /// A music of no sector and no track, which plays nothing: a bare game's (`stage`).
    pub fn silent() -> Self {
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let sound = Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        };
        Self::new(&world, &sound)
    }

    /// The track `id` of the stream left as its fade-out begins (`0x69498E`): the place of its
    /// `instance` and its length, from its `source`, kept while the fights' calm holds
    /// ([`Places::keep`]).
    pub fn leave(
        &mut self,
        id: u32,
        (instance, source): (Option<&AudioInstance>, Option<&AudioSource>),
    ) {
        #[expect(
            clippy::disallowed_methods,
            reason = "the place in a track left, which the music alone reads"
        )]
        let heard = instance
            .and_then(|instance| instance.state().position())
            .zip(source.map(|source| source.sound.duration().as_secs_f64()));
        let calm = self.fight.calm();
        self.places.keep(id, heard, calm);
        debug!("music: {id} left at {heard:?}, calm {calm}");
    }

    /// Where a crossfade opens the track `id`: where it was left in calm, else none, from its
    /// beginning ([`Places::place`]).
    pub fn place(&self, id: u32) -> Option<f64> {
        self.places.place(id)
    }

    /// The factor of the stream `id`'s volume (`+0x6B4`, `opensacred_rules::music::factor`).
    pub fn factor(&self, id: u32) -> f32 {
        self.factors.get(&id).copied().unwrap_or(1.0)
    }

    /// Whether the music's channel plays an ambient or a spot loop (`ATMO…`), at the effects'
    /// volume (`volumes`).
    pub fn plays_atmo(&self) -> bool {
        self.playing
            .as_ref()
            .is_some_and(|playing| self.atmo.contains(&playing.id))
    }

    /// Whether the ambient loop of the place takes the stream now (`atmosphere`).
    pub fn ambient(&self) -> bool {
        !self.spot
            && self.scripted.is_none()
            && self.fighting.is_none()
            && self.stream.plays() == Some(Phase::Ambient)
    }

    /// Whether a fight's music is cutting in immediately on this frame (`atmosphere::choose`).
    pub fn cutting(&self) -> bool {
        self.cut && self.fighting.is_some()
    }

    /// The resolved region music (`+0x692`, siege overrides applied) of the hero's last sector of
    /// music (`ambience::idle`).
    pub fn region(&self) -> Option<u32> {
        self.region
    }

    /// Picks a variant of `profile`'s `group` at random over 8 slots (`0x4261D0`).
    fn pick_group(&mut self, profile: u32, group: u8) -> Option<u32> {
        let variants = self
            .jingles
            .get(&profile)
            .and_then(|groups| groups.get(usize::from(group)))
            .filter(|variants| !variants.is_empty())?;
        let slot = usize::try_from(self.dice.below(8)).unwrap_or(0);
        Some(variants[slot % variants.len()])
    }

    /// A jingle of the profile `profile`'s group `group` once on the once-stream: a slot of 8
    /// at random, the group's variants repeating over them (`0x4261D0`).
    fn jingle(
        &mut self,
        (profile, group): (u32, u8),
        arena_blond: bool,
        once: (&AudioChannel<Once>, &Played),
        assets: &AssetServer,
    ) {
        let Some(id) = self.pick_group(profile, group) else {
            return;
        };
        self.once(id, arena_blond, once, assets);
    }

    /// The hero in `sector`, whose music, its overrides applied, and nature are `here`, none for a
    /// sector without music. A sector of music come into gives the stream what its phase holds,
    /// unless the scripts hold it (the region's event, `0x6824AF`); a sector without music posts
    /// no region's event (`0x626915`), so that the region's music and the nature stay the last
    /// sector's of one; a music that changes there opens in the music's phase, in place of the
    /// ambient loop that the phase may hold. Whether it posted the region's event.
    fn stand(&mut self, sector: (u32, u32), here: Option<(u32, u8)>) -> bool {
        let event = self.sector != Some(sector) && here.is_some();
        if event && self.sector.is_some() && !self.stream.controlled() {
            self.scripted = None;
        }
        self.sector = Some(sector);
        if let Some((music, nature)) = here {
            if self.region != Some(music) {
                self.stream.music_opens();
            }
            self.region = Some(music);
            self.fallback = None;
            self.nature = nature;
        }
        self.spot = self.region.is_some_and(|id| SPOTS.contains(&id));
        event
    }

    /// The ambient loop that the place calls for, the dusk and the night's by `night`
    /// (`opensacred_rules::music::ambient_loop`): its id and its track, none where the original
    /// plays none, or before the first sector of music.
    pub fn place_loop(&self, night: bool) -> Option<(u32, &str)> {
        let id = opensacred_rules::music::ambient_loop(self.region?, self.nature, night)?;
        Some((id, self.tracks.get(&id)?.as_str()))
    }

    /// Whether the sound `id` is an ambient loop by its name (`ATMO…`), played at the effects'
    /// level rather than the music's (`0x69C4BB`).
    pub fn atmo(&self, id: u32) -> bool {
        self.atmo.contains(&id)
    }

    /// Whether the scripts hold the stream, so that the ambient loop does not change either.
    pub fn holds(&self) -> bool {
        self.stream.controlled()
    }

    /// The id of the sound that the scripts name `name`: `SOUND_FX_` put before it unless its
    /// first eight characters are `SOUND_FX`, found case aside (`0x4ADAA0`, `0x676170`); none for
    /// a name of no sound.
    fn id_of(&self, name: &str) -> Option<u32> {
        let named = name
            .get(..PREFIX.len() - 1)
            .is_some_and(|start| start.eq_ignore_ascii_case(&PREFIX[..PREFIX.len() - 1]));
        let full = if named {
            name.to_ascii_lowercase()
        } else {
            format!("{PREFIX}{name}").to_ascii_lowercase()
        };
        self.ids.get(&full).copied()
    }

    /// Plays the music `id` once on the once-stream, at once, stopping what plays there
    /// (`0x694FE0`): nothing in a sector of the indoor arena's music, at a silent music
    /// (`0x69520D`), nor for a music of no track. In [`ARENA_OUTDOOR`] with a first-list creature
    /// of type [`ARENA_BLOND`] (`arena_blond`, `0x695080`–`0x69523F`), cuts in [`ARENA_FIGHT`] as
    /// fight music (honoring `0x695E70`'s guards) instead of playing the once-stream.
    fn once(
        &mut self,
        id: u32,
        arena_blond: bool,
        (once, played): (&AudioChannel<Once>, &Played),
        assets: &AssetServer,
    ) {
        if self.region == Some(ARENA_OUTDOOR) && arena_blond {
            let refused =
                self.region == Some(ARENA_INDOOR) || self.stream.controlled() || self.silent;
            if !refused {
                debug!("music: outdoor arena near type {ARENA_BLOND} cuts in {ARENA_FIGHT}");
                self.scripted = None;
                self.fighting = Some(ARENA_FIGHT);
                self.cut = true;
                self.fight.start_playing();
            }
            return;
        }
        let refused = self.region == Some(ARENA_INDOOR) || self.silent;
        let Some(file) = self.tracks.get(&id).filter(|_| !refused).cloned() else {
            return;
        };
        debug!("music: {file} once");
        let track = assets.load_tracked(file);
        once.stop();
        once.play_noted(track.clone(), played)
            .miles(self.factor(id), 0.0);
        self.once = Some(track);
    }
}

/// Whether a first-list creature of type [`ARENA_BLOND`] stands within [`HEARD_WITHIN`] of `hero`
/// (`0x695080`–`0x6950BA`).
fn has_arena_blond<'a>(
    hero: Option<bevy::prelude::Vec3>,
    creatures: impl Iterator<Item = (&'a GlobalTransform, &'a crate::ai::Mind)>,
) -> bool {
    let Some(hero) = hero else {
        return false;
    };
    creatures.into_iter().any(|(place, mind)| {
        mind.hostile()
            && mind.creature == ARENA_BLOND
            && crate::sfx::screen_distance(place.translation(), hero) < HEARD_WITHIN
    })
}

/// The sector's raw music before `0x67A7A0`'s siege overrides (`0x6263B0`; docs/re/sound.md, "The
/// region's music"): sector `(59, 5)` (the Gladiator's start) overrides its `sectors.keyx` music
/// to [`ARENA_INDOOR`].
pub(crate) fn sector_music(sector: (u32, u32), id: u32) -> u32 {
    if sector == ARENA_INDOOR_SECTOR {
        ARENA_INDOOR
    } else {
        id
    }
}

/// The music that a sector of the music `id` in the area `area` plays while the scripts' sieges
/// are `sieges` and their world's change `changes` (`0x67A7A0`): the villages' and Mascarell's
/// the military siege's in the regions 8 to 10 and `0x6F`, and with the change's bit 1 in the
/// regions 2, 4 to 10, 12 to 17, `0x6E` and `0x6F`; any music the undead siege's in a region
/// whose bit the sieges hold, the bit 11 for the region `0x6E`.
pub(crate) fn music_of(id: u32, area: u8, sieges: u32, changes: u32) -> u32 {
    let region = opensacred_rules::quests::region(area);
    let mut music = id;
    if id == VILLAGE || id == MASCARELL {
        if matches!(region, 8..=10 | 0x6F) {
            music = SIEGE_MILITARY;
        }
        if changes & 2 != 0 && matches!(region, 2 | 4..=10 | 12..=17 | 0x6E | 0x6F) {
            music = SIEGE_MILITARY;
        }
    }
    let bit = if region == 0x6E { 11 } else { region };
    if sieges & (1 << (bit & 31)) != 0 {
        music = SIEGE_UNDEAD;
    }
    music
}

/// The sector of world `(x, z)`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the sector of a point in the world, a small non-negative whole number"
)]
pub fn sector_of(x: f32, z: f32) -> (u32, u32) {
    let side = SIDE as f32 * iso::CELL;
    ((x / side).max(0.0) as u32, (z / side).max(0.0) as u32)
}

/// What the music's channel plays where the hero stands: the scripts' music (`PlayMusic`
/// overrides running fight music until an uncontrolled fight transition clears it, `0x4ADAA0`),
/// else a fight's music cut in, else a sector's spot loop, held whatever the phase, else in the
/// music's phase the sector's music, none without one.
fn wanted(music: &Music, id: Option<u32>) -> Option<u32> {
    if music.scripted.is_some() {
        return music.scripted;
    }
    if music.fighting.is_some() {
        return music.fighting;
    }
    let id = id.or(music.fallback)?;
    let spot = SPOTS.contains(&id);
    if !spot && music.stream.plays() != Some(Phase::Music) {
        return None;
    }
    Some(id)
}

/// The music's level as the options set it (`volumes::Levels`, the setter `0x677750`): at
/// [`SILENT`] or below nothing plays once, and a level set there turns a stream begun to the
/// ambient loop where the place has one, unless a crossfade runs or the scripts hold the stream
/// (`0x694616`), the loop taking the place of a fight's music, which goes on unended (`0x697710`
/// returning at once at that level), and of the scripts' music.
pub fn level(
    mut music: ResMut<Music>,
    levels: Option<Res<crate::volumes::Levels>>,
    (time, clock): (Res<Time>, Res<Clock>),
) {
    let level = levels.map_or(1.0, |levels| levels.music);
    music.silent = level <= SILENT;
    if music.level == Some(level) {
        return;
    }
    music.level = Some(level);
    let dark = matches!(
        clock.phase(),
        daynight::Phase::Dusk | daynight::Phase::Night
    );
    if music.silent
        && !music.stream.controlled()
        && time.elapsed() >= music.fading
        && music.stream.phase().is_some()
        && music.place_loop(dark).is_some()
    {
        debug!("music: the music's level falls silent, the stream to the ambient loop");
        music.stream.hush();
        music.fighting = None;
        music.scripted = None;
    }
}

/// Carries out what the scripts play (`scripts::ScriptSound`, #1243): their control taken or
/// given back, the stream crossfading back to what its phase holds; their music put on the
/// stream; their jingles once over it, a jingle but the fanfares turning the music's phase to the
/// ambient loop (`0x6952B8`); and a side quest's fanfare, `JINGLE_FANFARE01` two times in three
/// and `02` the third (`0x67E3D5`), not while the scripts hold the stream. The control taken and a
/// jingle but the fanfares end a fight's music first, outside the indoor arena and while music is
/// audible ([`end_fight`]).
pub fn scripted(
    mut music: ResMut<Music>,
    mut sounds: MessageReader<ScriptSound>,
    heroes: Query<&Transform, With<hero::Body>>,
    creatures: Query<(&GlobalTransform, &crate::ai::Mind), Without<Dies>>,
    (once, assets, played): (Res<AudioChannel<Once>>, Res<AssetServer>, Res<Played>),
) {
    let arena_blond = has_arena_blond(
        heroes.iter().next().map(|hero| hero.translation),
        creatures.iter(),
    );
    for sound in sounds.read() {
        match sound {
            ScriptSound::Control(on) => {
                debug!(
                    "music: the scripts {} the stream",
                    if *on { "take" } else { "give back" }
                );
                if *on {
                    end_fight(&mut music);
                }
                music.stream.control(*on);
                if !on {
                    music.scripted = None;
                }
            }
            // A sound of no music file does not open, and the stream keeps its track (`0x6761C0`).
            ScriptSound::Music(name) => match music.id_of(name) {
                Some(id) if music.tracks.contains_key(&id) => {
                    debug!("music: the scripts play {name}");
                    music.scripted = Some(id);
                }
                _ => debug!("music: the scripts' music {name} is no music"),
            },
            ScriptSound::Jingle(name) => {
                let Some(id) = music.id_of(name) else {
                    debug!("music: the scripts' jingle {name} is no sound");
                    continue;
                };
                let outdoor_arena = music.region == Some(ARENA_OUTDOOR) && arena_blond;
                let refused = music.region == Some(ARENA_INDOOR) || music.silent || outdoor_arena;
                if !refused && !FANFARES.contains(&id) {
                    end_fight(&mut music);
                    music.stream.now();
                }
                music.once(id, arena_blond, (&once, &played), &assets);
            }
            ScriptSound::Fanfare => {
                if music.stream.controlled() {
                    continue;
                }
                let id = if music.dice.below(3) < 2 {
                    FANFARES[0]
                } else {
                    FANFARES[1]
                };
                music.once(id, arena_blond, (&once, &played), &assets);
            }
        }
    }
}

/// Ends a fight's music that plays, as the scripts' control taken, their jingles but the
/// fanfares, and the hero's death end it outside the indoor arena and while music is not silent
/// (`0x697710`, `0x697736`; docs/re/sound.md, "Scripts and notices", #2912): the stream's timer
/// as a fight's end leaves it, which the control's request for the ambient loop then sets; no
/// closing jingle (**hypothesis**: whether the original's plays under the control is not read).
fn end_fight(music: &mut Music) {
    if music.region == Some(ARENA_INDOOR) || music.silent || !music.fight.end() {
        return;
    }
    debug!("music: the scripts end the fight's music");
    music.fighting = None;
    music.stream.after_fight();
}

/// Turns the peace stream at each frame (`0x69B770`'s head): its first phase rolled on the first
/// sector with music (`0x6822E5`), the dusk and the night asking for the ambient loop, and so in
/// the music's phase the region's music that cannot open (none before the first sector of music),
/// the timer counting by day and dawn and switching past 180 s, held in a spot loop's sector; and
/// the hero's death playing its music once over it, ending fight music and asking for the ambient
/// loop (skipped at lowest sound quality, `0x6852E2`). At a silent music the first phase and a
/// region's event take the ambient loop (`0x6822CE`).
pub fn alternate(
    mut music: ResMut<Music>,
    (time, clock): (Res<Time>, Res<Clock>),
    bodies: Query<&Transform, With<hero::Body>>,
    falling: Query<(), (With<hero::Body>, Added<Dies>)>,
    creatures: Query<(&GlobalTransform, &crate::ai::Mind), Without<Dies>>,
    (once, assets, scripts): (
        Res<AudioChannel<Once>>,
        Res<AssetServer>,
        Option<Res<crate::scripts::ScriptState>>,
    ),
    (played, settings): (Res<Played>, Option<Res<crate::settings::Settings>>),
) {
    let Some(hero) = bodies.iter().next() else {
        return;
    };
    let now = time.elapsed();
    let bits = |name: &str| {
        let value = scripts.as_ref().map_or(0, |scripts| scripts.variable(name));
        u32::from_le_bytes(value.to_le_bytes())
    };
    let sector = sector_of(hero.translation.x, hero.translation.z);
    let here = music.sectors.get(&sector).map(|&(id, area, nature)| {
        let id = sector_music(sector, id);
        (music_of(id, area, bits(SIEGES), bits(CHANGES)), nature)
    });
    if music.stream.phase().is_none() && here.is_some() {
        // `rand() & 1` at the first region's event, of the run's rolls, unrolled at a silent
        // music, which takes the ambient loop (`0x6822FA`).
        let roll = if music.silent { 1 } else { music.dice.below(2) };
        let phase = music.stream.begin(roll);
        debug!("music: the peace stream begins with {phase:?}");
    }
    // The hero's death (`0x6852B0`, `0x6852E2`, `0x6853F2`, `0x694FE0(MUSIC_DEATH, 1, 0)`):
    // skipped at lowest sound quality; otherwise ends fight music and plays death music once
    // unless under script control, and always asks for the ambient loop.
    if !falling.is_empty() && !crate::settings::low_sound(settings.as_deref()) {
        let arena_blond = has_arena_blond(Some(hero.translation), creatures.iter());
        let outdoor_arena = music.region == Some(ARENA_OUTDOOR) && arena_blond;
        if !music.stream.controlled() {
            debug!("music: the hero's death");
            if !outdoor_arena {
                end_fight(&mut music);
            }
            music.once(DEATH, arena_blond, (&once, &played), &assets);
        }
        if !outdoor_arena {
            music.stream.now();
        }
    }
    // A region's event at a silent music takes the ambient phase, but under a fight's music
    // (`0x6822A2`).
    if music.stand(sector, here) && music.silent && !music.fight.playing() {
        music.stream.hush();
    }
    let day_phase = clock.phase();
    if music.stream.phase().is_none() {
        music.day_phase = Some(day_phase);
        return;
    }
    let has_music = !music.spot
        && music
            .region
            .is_some_and(|id| music.tracks.contains_key(&id));
    // The dusk's and the night's events ask for the ambient loop (`0x691310`), and a music that
    // cannot open does in its phase; where the place has no loop, the music plays on.
    let dark = matches!(day_phase, daynight::Phase::Dusk | daynight::Phase::Night);
    let has_loop = music.place_loop(dark).is_some();
    if (dark && music.day_phase != Some(day_phase)) || (!has_music && !music.spot) {
        music.stream.now();
    }
    music.day_phase = Some(day_phase);
    let crossfading = now < music.fading;
    let seconds = f64::from(time.delta_secs());
    // A fight's music holds the cycle, its timer counting on (`+0xAF28`).
    let holds = music.spot || music.fighting.is_some();
    let before = music.stream.plays();
    let silent = music.silent;
    if let Some(phase) = music.stream.frame(
        seconds,
        (!dark, holds),
        (crossfading, has_music, has_loop),
        silent,
    ) {
        debug!("music: the peace stream turns to {phase:?}");
        // The loop taken again plays on, uncrossfaded (`0x694510` leaving the same id alone).
        if music.stream.plays() != before {
            music.fading = now + FADE;
        }
        music.scripted = None;
    }
}

/// Channel operations needed by [`play`], abstracted so unit tests can observe queued-track
/// cancellation without an OS audio device.
trait MusicAudio {
    /// Stops all playing and queued tracks on the channel over `fade`.
    fn stop_channel(&self, fade: AudioTween);
    /// Starts `track` looping at `factor` (and `place` / `fade` when present), returning its
    /// instance handle.
    fn play_track(
        &self,
        track: Handle<AudioSource>,
        played: &Played,
        factor: f32,
        place: Option<f64>,
        fade: Option<AudioTween>,
    ) -> Handle<AudioInstance>;
}

impl MusicAudio for AudioChannel<Channel> {
    fn stop_channel(&self, fade: AudioTween) {
        self.stop().fade_out(fade);
    }

    fn play_track(
        &self,
        track: Handle<AudioSource>,
        played: &Played,
        factor: f32,
        place: Option<f64>,
        fade: Option<AudioTween>,
    ) -> Handle<AudioInstance> {
        let mut playing = self.play_noted(track, played);
        playing.looped().miles(factor, 0.0);
        if let Some(place) = place {
            playing.start_from(place);
        }
        if let Some(fade) = fade {
            playing.fade_in(fade);
        }
        playing.handle()
    }
}

/// Applies the track switch for [`play`] on `audio`, stopping the whole channel over `fade` so
/// still-decoding (`Queued`) tracks whose `AudioInstance` does not exist yet are cleared from
/// `bevy_kira_audio`'s retry queue instead of starting later as orphaned loops, and cut-ins stop
/// any still-fading track immediately.
fn play_on<A: MusicAudio>(
    music: &mut Music,
    (audio, played): (&A, &Played),
    (instances, sources): (&Assets<AudioInstance>, &Assets<AudioSource>),
    assets: &AssetServer,
    elapsed: Duration,
) {
    let want = wanted(music, music.region);
    if music.stream.controlled()
        && music.scripted.is_none()
        && !want.is_some_and(|id| SPOTS.contains(&id))
    {
        return;
    }
    let file = want.and_then(|id| music.tracks.get(&id).cloned());
    if music.playing.as_ref().map(|p| &p.file) == file.as_ref() {
        return;
    }
    // A fight's music cuts in at once, the track before stopped (`playMusic(id, 1, 0)`), clearing
    // any running crossfade.
    let cut = std::mem::take(&mut music.cut) && music.fighting.is_some();
    music.fading = if cut { Duration::ZERO } else { elapsed + FADE };
    let fade = if cut {
        AudioTween::default()
    } else {
        AudioTween::linear(Duration::from_secs_f32(CROSSFADE))
    };
    if let Some(playing) = music.playing.take() {
        music.leave(
            playing.id,
            (
                instances.get(&playing.instance),
                sources.get(&playing.track),
            ),
        );
    }
    audio.stop_channel(fade);
    let Some(file) = file else {
        return;
    };
    debug!("music: {file}");
    let track = assets.load_tracked(file.clone());
    // At its factor; an `ATMO` name, a spot loop or the scripts' loop, at the effects' volume as
    // the ambient loops, the others at the music's (`volumes`, `0x694510`).
    let id = want.unwrap_or_default();
    let place = music.place(id).filter(|_| !cut);
    if let Some(place) = place {
        debug!("music: {id} opens at {place:.1} s");
    }
    let instance = audio.play_track(
        track.clone(),
        played,
        music.factor(id),
        place,
        (!cut).then_some(fade),
    );
    music.playing = Some(Playing {
        id,
        track,
        instance,
        file,
    });
}

/// Plays on the music's channel what the stream asks of it ([`wanted`]): a track that changes
/// crossfades over 7 s using Kira's linear tween (docs/decisions/sound.md, "Music crossfades use
/// Kira's linear tween"), following sector crossings even during a running crossfade or jingle
/// (docs/decisions/sound.md, "Peace track follows sector crossings during crossfades and
/// jingles"), the one before falling as the new one rises, both linear, but a fight's
/// music, which cuts in at once; the tracks loop. The track left keeps its place in calm (spot
/// loops too, docs/decisions/sound.md, "Peace stream's ambient and spot loops"), and a crossfade
/// opens the new one where it was so left (`0x69498E`, `0x694F28`; #3067); a cut opens it at its
/// beginning. While the scripts hold the stream, only their music and the spot loops change it.
pub fn play(
    mut music: ResMut<Music>,
    (audio, played): (Res<AudioChannel<Channel>>, Res<Played>),
    instances: Res<Assets<AudioInstance>>,
    sources: Res<Assets<AudioSource>>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    bodies: Query<(), With<hero::Body>>,
) {
    if bodies.is_empty() {
        return;
    }
    play_on(
        &mut music,
        (&*audio, &played),
        (&instances, &sources),
        &assets,
        time.elapsed(),
    );
}

/// The foes that the fights' weighing hears, within the sound manager's first list's reach in
/// the place's pixels (`+0xB790`).
const HEARD_WITHIN: i32 = 1200;
/// The group of `PEACE` tracks in profile 1 (`0x4261D0(1, 0)`, `0x697730`).
const PEACE: u8 = 0;
/// The group of the fight's end's jingle, `JINGLE_FIGHT_OVER` (`0x697710`).
const FIGHT_OVER: u8 = 6;

/// Weighs the fight about the hero at each frame (`0x68BEA0`; docs/re/sound.md, "The fights'
/// music and jingles"; #1948) and carries out what it asks: a jingle once over the stream, a
/// fight's music cut in on the music's channel (`MUSIC_WRONGLEVEL` crossfaded), the stream's
/// timer, and the fight's end (`0x697710`), which gives the channel back to the stream, sets a
/// timer past 180 s to 120 s, and, unless the music's phase takes it back by day, plays the
/// end's jingle half of the time (**hypothesis**: the profile 0 that the other half rolls names
/// none). The hostile creatures alive within the first list's reach are the foes, their levels
/// and motions as `voices` keeps them, the foes engaged its count.
///
/// The fights' calm, by which a track left keeps its place (#3067; docs/re/sound.md, "The
/// calm"): each hit sent, a strike or a shot reaching its target (the creatures' event 5,
/// `0x531EE6`), marks the strikes for 5 s and takes the calm where the mark was clear, and each
/// look of the hero's fight stance with a hostile listed holds the mark (`0x613290`);
/// `fight::enters` filters hits for hostility and reach.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their \
              filters"
)]
pub fn fight(
    mut music: ResMut<Music>,
    (time, clock, difficulty, engaged): (
        Res<Time>,
        Res<Clock>,
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::voices::Engaged>>,
    ),
    heroes: Query<
        (
            &GlobalTransform,
            &crate::fight::Health,
            Option<&crate::fight::Holding>,
        ),
        With<hero::Body>,
    >,
    creatures: Query<
        (
            &GlobalTransform,
            &crate::ai::Mind,
            &crate::fight::Health,
            Option<&crate::voices::Motions>,
        ),
        (Without<hero::Body>, Without<Dies>),
    >,
    (once, assets, played): (Res<AudioChannel<Once>>, Res<AssetServer>, Res<Played>),
    (mut hits, nearest): (
        MessageReader<crate::fight::Hit>,
        Option<Res<crate::crowd::Nearest>>,
    ),
) {
    if hits.read().count() > 0 {
        music.fight.struck();
    }
    let Ok((at, health, holding)) = heroes.single() else {
        return;
    };
    // The hero's look in its fight stance (the client's bit `0x8000`, `0x547070`, as `hero`
    // stands it so).
    let ranged = holding.is_some_and(|holding| holding.0.ranged);
    if let Some(nearest) = nearest.as_deref()
        && nearest.looked
        && nearest.found
        && nearest.distance < opensacred_rules::fight::in_fight_within(ranged)
    {
        music.fight.stance();
    }
    let Some(phase) = music.stream.phase() else {
        return;
    };
    let hero_at = at.translation();
    let foes: Vec<Foe> = creatures
        .iter()
        .filter(|(_, mind, of, _)| mind.hostile() && of.current > 0)
        .map(|(place, _, of, motions)| {
            let [stands, walks, runs, strikes] =
                motions.map_or([0; 4], crate::voices::Motions::shares);
            Foe {
                distance: crate::sfx::screen_distance(place.translation(), hero_at),
                level: of.level,
                stands,
                walks,
                runs,
                strikes,
            }
        })
        .filter(|foe| foe.distance < HEARD_WITHIN)
        .collect();
    let engaged = engaged.map_or(0, |engaged| engaged.0);
    let calm = crate::remarks::calm(
        engaged,
        hero_at,
        creatures
            .iter()
            .map(|(place, mind, _, motions)| (place, mind, motions)),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the music's own scene, whose dice are the music's own"
    )]
    let scene = Scene {
        foes: &foes,
        hero: health.level,
        engaged,
        phase,
        once: once.is_playing_sound(),
        siege: music.region == Some(SIEGE_MILITARY),
        difficulty: difficulty.map_or(0, |difficulty| difficulty.0.index()),
        calm,
        silent: music.silent,
    };
    // A fight's music is refused in the indoor arena, under the scripts' control and at a
    // silent music (`0x695E70`).
    let arena_blond = has_arena_blond(
        Some(hero_at),
        creatures.iter().map(|(place, mind, ..)| (place, mind)),
    );
    let refused = music.region == Some(ARENA_INDOOR) || music.stream.controlled() || music.silent;
    let seconds = f64::from(time.delta_secs());
    let mut dice = music.dice.clone();
    let cues = music.fight.update(seconds, &scene, refused, &mut dice);
    music.dice = dice;
    for cue in cues {
        match cue {
            Cue::Jingle(jingle, profile) => {
                if !music.stream.controlled() {
                    debug!("music: the fight's jingle {jingle:?} of the profile {profile}");
                    music.jingle(
                        (u32::from(profile), jingle.group()),
                        arena_blond,
                        (&once, &played),
                        &assets,
                    );
                }
            }
            Cue::Fight(kind) => {
                let region = music.region.unwrap_or(0);
                let (roll6, roll9) = (music.dice.below(6), music.dice.below(9));
                let track = opensacred_rules::music::fight_track(kind, region, roll6, roll9);
                debug!("music: a fight's music of the kind {kind}, {track}");
                if !music.stream.controlled() {
                    music.scripted = None;
                }
                music.fighting = Some(track);
                music.fallback = None;
                music.cut = true;
            }
            Cue::WrongLevel => {
                debug!("music: the foes stand far above the hero");
                if !music.stream.controlled() {
                    music.scripted = None;
                }
                music.fighting = Some(opensacred_rules::music::WRONG_LEVEL_MUSIC);
                music.fallback = None;
                music.cut = false;
            }
            Cue::Now => music.stream.now(),
            Cue::Back => music.stream.back(),
            Cue::End => {
                debug!("music: the fight's music ends");
                music.fighting = None;
                if !music.stream.controlled() {
                    music.scripted = None;
                }
                music.stream.after_fight();
                // `0x697710` checks `+0xA34 != 2` (Night alone): at Dusk it restores region music
                // and entering Night later asks for the ambient loop (`(3, 3)`).
                let night = clock.phase() == daynight::Phase::Night;
                let back = music.stream.phase() == Some(Phase::Music) && !night;
                if back {
                    if music.region.is_none() && !music.stream.controlled() {
                        music.fallback = music.pick_group(1, PEACE);
                    }
                    music.stream.music_opens();
                } else if night && !music.stream.controlled() && music.place_loop(true).is_some() {
                    music.fallback = None;
                    music.stream.hush();
                }
                if !back && !music.stream.controlled() && music.dice.below(2) == 1 {
                    music.jingle((1, FIGHT_OVER), arena_blond, (&once, &played), &assets);
                }
            }
        }
    }
}

/// Stops the music of the game left, at once, so that a load starts it anew
/// (docs/decisions/sound.md, "Music started anew at a load").
pub fn leave(audio: Res<AudioChannel<Channel>>, once: Res<AudioChannel<Once>>) {
    audio.stop();
    once.stop();
}

/// The peace stream, the scripts' and the fights' music, the jingles and the death's music, in a
/// game whose music is on (`game`).
pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.add_audio_channel::<Channel>()
            .add_audio_channel::<Once>()
            .add_systems(
                Update,
                (level, scripted, alternate, fight, play)
                    .chain()
                    .in_set(frame::Playing)
                    .in_set(frame::Unpaused)
                    .run_if(resource_exists::<Music>),
            )
            .add_systems(OnExit(AppState::InGame), leave);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use opensacred_data::sound::{Music as Track, SoundName};

    /// The music of a sound index of the music `MUSIC_WOOD01`, the cemetery's loop and
    /// `ATMO_DUNGEON`.
    fn music() -> Music {
        let names = [
            (0x1980, "MUSIC_WOOD01"),
            (0x1968, "ATMOSPOT_CEMETERY"),
            (0x1954, "ATMO_DUNGEON"),
        ];
        let sound = Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: names
                .iter()
                .map(|&(id, name)| Track {
                    id: Some(id),
                    name: name.to_owned(),
                })
                .collect(),
            names: names
                .iter()
                .map(|&(id, name)| SoundName {
                    id,
                    name: format!("{PREFIX}{name}"),
                })
                .collect(),
        };
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        Music::new(&world, &sound)
    }

    #[test]
    fn the_music_channel_plays_the_music_in_its_phase_and_a_spot_loop_always() {
        let mut music = music();
        // Before the stream begins, nothing.
        assert_eq!(wanted(&music, Some(0x1980)), None);
        music.stream.begin(0);
        assert_eq!(wanted(&music, Some(0x1980)), Some(0x1980));
        assert_eq!(wanted(&music, None), None);
        // The ambient phase: the music silent, a spot loop playing.
        music.stream.begin(0);
        music.stream.now();
        music
            .stream
            .frame(0.0, (true, false), (false, true, true), false);
        assert!(music.ambient());
        assert_eq!(wanted(&music, Some(0x1980)), None);
        assert_eq!(wanted(&music, Some(0x1968)), Some(0x1968));
        assert!(music.atmo.contains(&0x1968) && !music.atmo.contains(&0x1980));
    }

    #[test]
    fn a_silent_music_keeps_the_loop_until_a_region_of_another_music() {
        let mut music = music();
        music.silent = true;
        music.stream.begin(1);
        assert!(music.stand((10, 10), Some((0x1980, 0))));
        assert!(!music.stand((10, 10), Some((0x1980, 0))));
        // The ambient phase's switch takes the loop again: the music's phase plays nothing.
        music
            .stream
            .frame(181.0, (true, false), (false, true, true), true);
        assert_eq!(music.stream.phase(), Some(Phase::Music));
        assert!(music.ambient());
        assert_eq!(wanted(&music, music.region), None);
        // The level risen, a sector of another music opens it.
        music.silent = false;
        assert!(music.stand((11, 10), Some((0x1968, 0))));
        assert!(!music.ambient());
        assert_eq!(wanted(&music, Some(0x1980)), Some(0x1980));
    }

    #[test]
    fn the_scripts_music_takes_the_stream_by_its_name_case_aside() {
        let mut music = music();
        assert_eq!(music.id_of("ATMO_Dungeon"), Some(0x1954));
        assert_eq!(music.id_of("sound_fx_MUSIC_WOOD01"), Some(0x1980));
        // A name that runs on after the prefix's eighth character is taken whole.
        assert_eq!(music.id_of("SOUND_FXMUSIC_WOOD01"), None);
        assert_eq!(music.id_of("MusicFightGiantSpider"), None);
        // In the ambient phase the scripts' loop takes the stream from the place's.
        music.stream.begin(1);
        music.scripted = music.id_of("ATMO_DUNGEON");
        assert!(!music.ambient());
        assert_eq!(wanted(&music, Some(0x1980)), Some(0x1954));
    }

    #[test]
    fn the_sieges_and_the_worlds_change_take_the_villages_music() {
        // The start's area 1 is the region 1; the area 8 the region 8, the area 24 `0x6E`.
        assert_eq!(music_of(0x1980, 1, 0, 0), 0x1980);
        assert_eq!(music_of(VILLAGE, 1, 0, 0), VILLAGE);
        assert_eq!(music_of(VILLAGE, 8, 0, 0), SIEGE_MILITARY);
        // The evil's turn: the villages of the region 2 too, but not of the region 1.
        assert_eq!(music_of(MASCARELL, 2, 0, 2), SIEGE_MILITARY);
        assert_eq!(music_of(VILLAGE, 1, 0, 2), VILLAGE);
        // A sieged region: any music, the region `0x6E` by the bit 11.
        assert_eq!(music_of(0x1980, 1, 1 << 1, 0), SIEGE_UNDEAD);
        assert_eq!(music_of(VILLAGE, 24, 1 << 11, 2), SIEGE_UNDEAD);
        assert_eq!(music_of(0x1980, 1, 1 << 2, 0), 0x1980);
    }

    #[test]
    fn a_sector_without_music_keeps_the_last_regions_music() {
        let mut music = music();
        music.stream.begin(0);
        // Before any sector of music, none: the ambient loop's.
        music.stand((53, 45), None);
        assert_eq!(music.region, None);
        music.stand((50, 39), Some((0x1980, 0x40)));
        assert_eq!(wanted(&music, music.region), Some(0x1980));
        // Into 53,45, of no music: the region's music, its nature and the scripts' music stay.
        music.scripted = Some(0x1954);
        music.stand((53, 45), None);
        assert_eq!(
            (music.region, music.nature, music.scripted, music.spot),
            (Some(0x1980), 0x40, Some(0x1954), false)
        );
        // The cemetery's spot loop holds there too.
        music.stand((50, 40), Some((0x1968, 0x30)));
        music.stand((53, 45), None);
        assert!(music.spot);
        assert_eq!(wanted(&music, music.region), Some(0x1968));
    }

    #[test]
    fn a_point_lies_in_the_sector_of_its_cell() {
        let start = iso::ground(50.0 * 64.0 + 36.5, 39.0 * 64.0 + 15.5);
        assert_eq!(sector_of(start.x, start.z), (50, 39));
        let corner = iso::ground(51.0 * 64.0, 40.0 * 64.0);
        assert_eq!(sector_of(corner.x + 0.01, corner.z + 0.01), (51, 40));
    }

    #[test]
    fn fight_ending_at_night_switches_from_music_phase_to_ambient_loop() {
        use bevy::asset::AssetApp;
        let mut music = music();
        // Sector (50, 39) with MUSIC_WOOD01 (0x1980) and nature 0x40 (has night ambient loop).
        music.sectors.insert((50, 39), (0x1980, 1, 0x40));
        music.tracks.insert(0x1980, "sound/music_wood01.ogg".into());
        music
            .tracks
            .insert(6515, "sound/atmo_wood_night.ogg".into());
        music.stream.begin(0);
        music.stand((50, 39), Some((0x1980, 0x40)));
        assert_eq!(music.stream.plays(), Some(Phase::Music));
        // Fight begins by day, then night falls while fighting, and the fight ends at night.
        music.fighting = Some(6530);
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Once>::default())
        .init_resource::<Played>()
        .insert_resource(music)
        .insert_resource(Clock::at(23, 0))
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, (alternate, fight).chain());
        let start = iso::ground(50.0 * 64.0 + 10.0, 39.0 * 64.0 + 10.0);
        app.world_mut().spawn((
            hero::Body::standing(),
            Transform::from_translation(start),
            GlobalTransform::from_translation(start),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        // Put Fight into playing state via 9 striking foes so calm ends it with Cue::End.
        {
            let mut m = app.world_mut().resource_mut::<Music>();
            let mut dice = opensacred_rules::spawning::Rng::of(0, 0, 1);
            let foes = [opensacred_rules::music::Foe {
                distance: 100,
                level: 1,
                strikes: 100,
                ..opensacred_rules::music::Foe::default()
            }; 9];
            let scene = opensacred_rules::music::Scene {
                foes: &foes,
                hero: 1,
                engaged: 9,
                phase: Phase::Music,
                once: false,
                siege: false,
                difficulty: 0,
                calm: false,
                silent: false,
            };
            let cues = m.fight.update(1.1, &scene, false, &mut dice);
            assert!(cues.iter().any(|c| matches!(c, Cue::Fight(..))), "{cues:?}");
            assert!(m.fight.playing());
        }
        // Advance at night with no foes: Cue::End fires and must switch stream to Phase::Ambient.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        app.update();
        assert_eq!(app.world().resource::<Music>().fighting, None);
        assert_eq!(
            app.world().resource::<Music>().stream.plays(),
            Some(Phase::Ambient)
        );
    }

    #[test]
    fn fight_ending_at_dusk_restores_music_and_entering_night_switches_to_ambient() {
        use bevy::asset::AssetApp;
        let mut music = music();
        music.sectors.insert((50, 39), (0x1980, 1, 0x40));
        music.tracks.insert(0x1980, "sound/music_wood01.ogg".into());
        music
            .tracks
            .insert(6515, "sound/atmo_wood_night.ogg".into());
        music.stream.begin(0);
        music.stand((50, 39), Some((0x1980, 0x40)));
        music.fighting = Some(6530);
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Once>::default())
        .init_resource::<Played>()
        .insert_resource(music)
        // 21:00 is Dusk (`daynight::Phase::Dusk`, 20:20–22:20).
        .insert_resource(Clock::at(21, 0))
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, (alternate, fight).chain());
        let start = iso::ground(50.0 * 64.0 + 10.0, 39.0 * 64.0 + 10.0);
        app.world_mut().spawn((
            hero::Body::standing(),
            Transform::from_translation(start),
            GlobalTransform::from_translation(start),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        {
            let mut m = app.world_mut().resource_mut::<Music>();
            let mut dice = opensacred_rules::spawning::Rng::of(0, 0, 1);
            let foes = [opensacred_rules::music::Foe {
                distance: 100,
                level: 1,
                strikes: 100,
                ..opensacred_rules::music::Foe::default()
            }; 9];
            let scene = opensacred_rules::music::Scene {
                foes: &foes,
                hero: 1,
                engaged: 9,
                phase: Phase::Music,
                once: false,
                siege: false,
                difficulty: 0,
                calm: false,
                silent: false,
            };
            let cues = m.fight.update(1.1, &scene, false, &mut dice);
            assert!(cues.iter().any(|c| matches!(c, Cue::Fight(..))));
        }
        // At Dusk, Cue::End restores Phase::Music (`0x697710`: `+0xA34 != 2`) and stays on music
        // across subsequent Dusk ticks until Night.
        assert_eq!(
            app.world().resource::<Clock>().phase(),
            crate::daynight::Phase::Dusk
        );
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        app.update();
        assert_eq!(app.world().resource::<Music>().fighting, None);
        assert_eq!(
            app.world().resource::<Music>().stream.plays(),
            Some(Phase::Music)
        );
        app.update();
        assert_eq!(
            app.world().resource::<Music>().stream.plays(),
            Some(Phase::Music)
        );
        // Entering Night from Dusk fires `stream.now()` (`(3, 3)`) and switches to Phase::Ambient.
        *app.world_mut().resource_mut::<Clock>() = Clock::at(23, 0);
        assert_eq!(
            app.world().resource::<Clock>().phase(),
            crate::daynight::Phase::Night
        );
        app.update();
        assert_eq!(
            app.world().resource::<Music>().stream.plays(),
            Some(Phase::Ambient)
        );
    }

    #[test]
    fn cut_in_clears_running_crossfade_while_non_cut_sets_fade() {
        use bevy::asset::AssetApp;
        let mut music = music();
        music.stream.begin(0);
        music.tracks.insert(6530, "sound/fight.ogg".into());
        music.tracks.insert(0x1980, "sound/music_wood01.ogg".into());
        music.fighting = Some(6530);
        music.cut = true;
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioInstance>()
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Channel>::default())
        .init_resource::<Played>()
        .insert_resource(music)
        .add_systems(Update, play);
        app.world_mut().spawn(hero::Body::standing());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(10));
        let now = app.world().resource::<Time>().elapsed();
        app.world_mut().resource_mut::<Music>().fading = now + FADE;
        // Cut-in cancels prior crossfade (`fading <= elapsed`).
        app.world_mut().run_system_cached(play).unwrap();
        assert!(app.world().resource::<Music>().fading <= now);
        // Non-cut track switch sets a 7 s crossfade from `elapsed`.
        {
            let mut m = app.world_mut().resource_mut::<Music>();
            m.fighting = None;
            m.region = Some(0x1980);
            m.cut = false;
        }
        app.world_mut().run_system_cached(play).unwrap();
        assert_eq!(app.world().resource::<Music>().fading, now + FADE);
    }

    #[test]
    fn script_control_and_silent_or_indoor_arena_guard_jingles_and_level() {
        use bevy::asset::AssetApp;
        let mut music = music();
        music
            .tracks
            .insert(6515, "sound/atmo_wood_night.ogg".into());
        music.tracks.insert(6530, "sound/fight.ogg".into());
        music.tracks.insert(0x198D, "sound/fanfare.ogg".into());
        music.tracks.insert(0x1981, "sound/jingle.ogg".into());
        music.ids.insert("sound_fx_jingle".into(), 0x1981);
        music.jingles.insert(1, vec![vec![]; 7]);
        music.jingles.get_mut(&1).unwrap()[6] = vec![0x1981];
        music.jingles.get_mut(&1).unwrap()[1] = vec![0x1981];
        music.jingles.insert(2, music.jingles[&1].clone());
        music.stream.begin(0);
        music.stand((50, 39), Some((0x1980, 0x40)));
        music.stream.control(true);
        music.scripted = Some(0x1954);
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Once>::default())
        .init_resource::<Played>()
        .insert_resource(music)
        .insert_resource(Clock::at(12, 0))
        .insert_resource(crate::volumes::Levels {
            music: 0.0,
            ..crate::volumes::Levels::default()
        })
        .add_message::<ScriptSound>()
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, (level, scripted, fight).chain());
        app.world_mut().spawn((
            hero::Body::standing(),
            GlobalTransform::default(),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        // `level(0.0)` under script control keeps `scripted` and phase intact.
        app.world_mut().run_system_cached(level).unwrap();
        assert_eq!(app.world().resource::<Music>().scripted, Some(0x1954));
        assert_eq!(
            app.world().resource::<Music>().stream.plays(),
            Some(Phase::Music)
        );
        // Fight jingle under script control plays nothing (`once.is_none()`).
        app.world_mut().resource_mut::<Music>().silent = false;
        {
            let mut m = app.world_mut().resource_mut::<Music>();
            let mut dice = opensacred_rules::spawning::Rng::of(0, 0, 1);
            let scene = opensacred_rules::music::Scene {
                foes: &[],
                hero: 1,
                engaged: 0,
                phase: Phase::Ambient,
                once: false,
                siege: false,
                difficulty: 0,
                calm: false,
                silent: false,
            };
            m.fight.update(61.0, &scene, false, &mut dice);
        }
        app.world_mut().insert_resource(crate::voices::Engaged(1));
        app.world_mut().run_system_cached(fight).unwrap();
        assert!(app.world().resource::<Music>().once.is_none());

        // `ScriptSound::Jingle` and `end_fight` under `silent` or `ARENA_INDOOR` leave `fighting`
        // and `stream.timer()` untouched.
        for (silent, region) in [(true, 0x1980), (false, ARENA_INDOOR)] {
            {
                let mut m = app.world_mut().resource_mut::<Music>();
                m.stream = Stream::default();
                m.stream.begin(0);
                m.region = Some(region);
                m.silent = silent;
                m.fighting = Some(6530);
                m.once = None;
                let mut dice = opensacred_rules::spawning::Rng::of(0, 0, 1);
                let foes = [opensacred_rules::music::Foe {
                    distance: 100,
                    level: 1,
                    strikes: 100,
                    ..opensacred_rules::music::Foe::default()
                }; 9];
                let scene = opensacred_rules::music::Scene {
                    foes: &foes,
                    hero: 1,
                    engaged: 9,
                    phase: Phase::Music,
                    once: false,
                    siege: false,
                    difficulty: 0,
                    calm: false,
                    silent: false,
                };
                m.fight.update(1.1, &scene, false, &mut dice);
                assert!(m.fight.playing());
            }
            app.world_mut()
                .write_message(ScriptSound::Jingle("jingle".into()));
            app.world_mut().run_system_cached(scripted).unwrap();
            let m = app.world().resource::<Music>();
            assert_eq!(m.fighting, Some(6530));
            assert_eq!(m.stream.timer(), 0.0);
            assert!(m.once.is_none());
        }
    }

    #[test]
    fn alternate_defers_stream_begin_until_entering_sector_with_music() {
        use bevy::asset::AssetApp;
        let mut music = music();
        music.sectors.insert((50, 39), (0x1980, 1, 0x40));
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Once>::default())
        .init_resource::<Played>()
        .insert_resource(music)
        .insert_resource(Clock::at(12, 0));
        // Sector (1, 1) has no music (`music == 0`).
        let no_music = iso::ground(64.0 + 10.0, 64.0 + 10.0);
        let hero = app
            .world_mut()
            .spawn((
                hero::Body::standing(),
                Transform::from_translation(no_music),
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(5));
        app.world_mut().run_system_cached(alternate).unwrap();
        assert_eq!(app.world().resource::<Music>().stream.phase(), None);
        assert_eq!(app.world().resource::<Music>().stream.timer(), 0.0);
        // Move into sector (50, 39) with music: stream begins.
        let with_music = iso::ground(50.0 * 64.0 + 10.0, 39.0 * 64.0 + 10.0);
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = with_music;
        app.world_mut().run_system_cached(alternate).unwrap();
        assert!(app.world().resource::<Music>().stream.phase().is_some());
    }

    #[test]
    fn play_music_overrides_fight_and_hero_death_respects_sound_quality() {
        use bevy::asset::AssetApp;
        // `wanted` prefers `scripted` over `fighting`.
        let mut m = music();
        m.stream.begin(0);
        m.fighting = Some(6530);
        m.scripted = Some(0x1954);
        assert_eq!(wanted(&m, Some(0x1980)), Some(0x1954));

        // Uncontrolled `Cue::Fight` clears prior unguarded `scripted` and plays fight music.
        let make_app = |quality: u8| {
            let mut music = music();
            music.sectors.insert((50, 39), (0x1980, 1, 0x40));
            music.tracks.insert(DEATH, "sound/death.ogg".into());
            music.tracks.insert(6530, "sound/fight.ogg".into());
            music.stream.begin(0);
            music.stand((50, 39), Some((0x1980, 0x40)));
            music.scripted = Some(0x1954);
            let mut settings = crate::settings::Settings::default();
            settings.sound.quality = quality;
            let mut app = App::new();
            app.add_plugins((
                bevy::prelude::MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
            ))
            .init_asset::<AudioSource>()
            .insert_resource(AudioChannel::<Once>::default())
            .init_resource::<Played>()
            .insert_resource(music)
            .insert_resource(settings)
            .insert_resource(Clock::at(12, 0))
            .add_message::<crate::fight::Hit>();
            let start = iso::ground(50.0 * 64.0 + 10.0, 39.0 * 64.0 + 10.0);
            let hero = app
                .world_mut()
                .spawn((
                    hero::Body::standing(),
                    Transform::from_translation(start),
                    GlobalTransform::from_translation(start),
                    crate::fight::Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            (app, hero)
        };

        // 1. Uncontrolled `Cue::Fight` clears `scripted`, then hero death at quality 1 ends fight,
        // plays `MUSIC_DEATH`, and turns the peace stream via `now()`.
        let (mut app, hero) = make_app(1);
        for _ in 0..9 {
            let start = iso::ground(50.0 * 64.0 + 10.0, 39.0 * 64.0 + 10.0);
            app.world_mut().spawn((
                GlobalTransform::from_translation(start),
                crate::ai::Mind::new(start, 0, (false, false), None, [100.0, 200.0], (33, 8)),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ));
        }
        app.world_mut().insert_resource(crate::voices::Engaged(9));
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(2));
        app.world_mut().run_system_cached(fight).unwrap();
        assert_eq!(app.world().resource::<Music>().scripted, None);
        assert!(app.world().resource::<Music>().fighting.is_some());
        assert!(app.world().resource::<Music>().fight.playing());
        // Hero dies: fight ends, death music plays, stream asks for ambient (`timer == 200.0`).
        app.world_mut().entity_mut(hero).insert(Dies::default());
        app.world_mut().run_system_cached(alternate).unwrap();
        let m = app.world().resource::<Music>();
        assert_eq!(m.fighting, None);
        assert!(!m.fight.playing());
        assert!(m.once.is_some());
        assert!(m.stream.timer() >= 199.0);

        // 2. Hero death at lowest sound quality (`sound.quality == 0`) skips death music, fight
        // end, and stream turn.
        let (mut app, hero) = make_app(0);
        {
            let mut m = app.world_mut().resource_mut::<Music>();
            m.fighting = Some(6530);
            let mut dice = opensacred_rules::spawning::Rng::of(0, 0, 1);
            let foes = [opensacred_rules::music::Foe {
                distance: 100,
                level: 1,
                strikes: 100,
                ..opensacred_rules::music::Foe::default()
            }; 9];
            let scene = opensacred_rules::music::Scene {
                foes: &foes,
                hero: 1,
                engaged: 9,
                phase: Phase::Music,
                once: false,
                siege: false,
                difficulty: 0,
                calm: false,
                silent: false,
            };
            m.fight.update(1.1, &scene, false, &mut dice);
        }
        app.world_mut().entity_mut(hero).insert(Dies::default());
        app.world_mut().run_system_cached(alternate).unwrap();
        let m = app.world().resource::<Music>();
        assert!(m.once.is_none());
        assert_eq!(m.fighting, Some(6530));
        assert_eq!(m.stream.timer(), 0.0);
    }

    #[test]
    fn sector_59_5_overrides_to_arena_indoor() {
        use bevy::asset::AssetApp;
        assert_eq!(sector_music((59, 5), SIEGE_MILITARY), ARENA_INDOOR);
        assert_eq!(sector_music((59, 6), SIEGE_MILITARY), SIEGE_MILITARY);

        let mut m = music();
        m.sectors.insert((59, 5), (SIEGE_MILITARY, 1, 0xB0));
        m.tracks.insert(DEATH, "sound/death.ogg".into());
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Once>::default())
        .init_resource::<Played>()
        .insert_resource(m)
        .insert_resource(Clock::at(12, 0));
        let start = iso::ground(59.0 * 64.0 + 10.0, 5.0 * 64.0 + 10.0);
        let hero = app
            .world_mut()
            .spawn((hero::Body::standing(), Transform::from_translation(start)))
            .id();
        app.world_mut().run_system_cached(alternate).unwrap();
        let m = app.world().resource::<Music>();
        assert_eq!(m.region, Some(ARENA_INDOOR));
        assert!(m.spot);
        // Once-stream (e.g. hero death) is refused inside ARENA_INDOOR (`0x694FE0`).
        app.world_mut().entity_mut(hero).insert(Dies::default());
        app.world_mut().run_system_cached(alternate).unwrap();
        assert!(app.world().resource::<Music>().once.is_none());
    }

    #[test]
    fn outdoor_arena_near_type_689_cuts_in_arena_music_instead_of_once_stream() {
        use bevy::asset::AssetApp;
        let run_case = |region: u32,
                        creature: Option<u32>,
                        controlled: bool,
                        silent: bool|
         -> (Option<u32>, bool, bool, bool) {
            let mut m = music();
            m.region = Some(region);
            m.silent = silent;
            m.stream.begin(0);
            m.stream.control(controlled);
            m.tracks.insert(FANFARES[0], "sound/fanfare.ogg".into());
            m.tracks.insert(DEATH, "sound/death.ogg".into());
            m.tracks.insert(ARENA_FIGHT, "sound/arena01.ogg".into());
            m.ids.insert("sound_fx_jingle".into(), FANFARES[0]);
            let mut app = App::new();
            app.add_plugins((
                bevy::prelude::MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
            ))
            .init_asset::<AudioSource>()
            .insert_resource(AudioChannel::<Once>::default())
            .init_resource::<Played>()
            .insert_resource(m)
            .add_message::<ScriptSound>();
            let start = bevy::prelude::Vec3::ZERO;
            app.world_mut()
                .spawn((hero::Body::standing(), Transform::from_translation(start)));
            if let Some(kind) = creature {
                app.world_mut().spawn((
                    GlobalTransform::from_translation(start),
                    crate::ai::Mind::new(start, 0, (false, false), None, [100.0, 200.0], (kind, 8)),
                ));
            }
            app.world_mut()
                .write_message(ScriptSound::Jingle("jingle".into()));
            app.world_mut().run_system_cached(scripted).unwrap();
            let m = app.world().resource::<Music>();
            (m.fighting, m.cut, m.fight.playing(), m.once.is_some())
        };

        // Positive: ARENA_OUTDOOR + listed type 689 cuts in ARENA_FIGHT, marks fight playing,
        // and leaves once-stream empty.
        assert_eq!(
            run_case(ARENA_OUTDOOR, Some(ARENA_BLOND), false, false),
            (Some(ARENA_FIGHT), true, true, false)
        );
        // Negative: no type 689 plays once-stream normally.
        assert_eq!(
            run_case(ARENA_OUTDOOR, Some(76), false, false),
            (None, false, false, true)
        );
        // Negative: other region plays once-stream normally.
        assert_eq!(
            run_case(0x1980, Some(ARENA_BLOND), false, false),
            (None, false, false, true)
        );
        // Negative: controlled or silent obeys 0x695E70's guards and plays neither.
        assert_eq!(
            run_case(ARENA_OUTDOOR, Some(ARENA_BLOND), true, false),
            (None, false, false, false)
        );
        assert_eq!(
            run_case(ARENA_OUTDOOR, Some(ARENA_BLOND), false, true),
            (None, false, false, false)
        );
    }

    #[test]
    fn fight_end_by_day_in_music_phase_without_region_falls_back_to_peace_variant() {
        use bevy::asset::AssetApp;
        let mut m = music();
        m.tracks.insert(6560, "music/wood01.mp3".into());
        m.tracks.insert(6561, "music/wood02.mp3".into());
        m.jingles.insert(
            1,
            vec![
                vec![6560, 6561],
                vec![],
                vec![],
                vec![],
                vec![],
                vec![],
                vec![],
            ],
        );
        // Enter Phase::Music (`begin(0)`) with no sector/region music, then start a fight.
        m.stream.begin(0);
        assert_eq!(m.stream.phase(), Some(Phase::Music));
        m.region = None;
        m.fighting = Some(6538);
        m.fight.start_playing();

        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>()
        .insert_resource(AudioChannel::<Once>::default())
        .init_resource::<Played>()
        .insert_resource(Clock::at(12, 0))
        .insert_resource(m)
        .add_message::<crate::fight::Hit>();
        app.world_mut().spawn((
            hero::Body::standing(),
            GlobalTransform::default(),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        // Advance time > 0 with no foes so `Fight::update` emits `Cue::End`.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.world_mut().run_system_cached(fight).unwrap();

        let m = app.world().resource::<Music>();
        assert_eq!(m.fighting, None);
        assert!(matches!(m.fallback, Some(6560 | 6561)), "{:?}", m.fallback);
        assert_eq!(wanted(m, m.region), m.fallback);
    }

    #[test]
    fn cancelling_queued_fight_track_before_load_clears_retry_queue() {
        use std::cell::RefCell;

        enum Cmd {
            Stop(AudioTween),
            Play(Handle<AudioSource>, Handle<AudioInstance>),
        }

        /// Mirrors `bevy_kira_audio`'s `AudioOutput::play_channel`: `Play` retries while its
        /// `AudioSource` is not loaded yet, and `Stop` both stops active instances and clears all
        /// pending retry commands.
        #[derive(Default)]
        struct TestAudio {
            commands: RefCell<std::collections::VecDeque<Cmd>>,
            active: RefCell<Vec<Handle<AudioSource>>>,
            stop_fades: RefCell<Vec<AudioTween>>,
        }

        impl TestAudio {
            fn flush(&self, loaded: &HashSet<bevy::asset::AssetId<AudioSource>>) {
                let mut commands = self.commands.borrow_mut();
                let len = commands.len();
                let mut retry = Vec::new();
                for _ in 0..len {
                    match commands.pop_back().unwrap() {
                        Cmd::Stop(fade) => {
                            self.stop_fades.borrow_mut().push(fade);
                            self.active.borrow_mut().clear();
                            retry.clear();
                        }
                        Cmd::Play(source, instance) => {
                            if loaded.contains(&source.id()) {
                                self.active.borrow_mut().push(source);
                            } else {
                                retry.push(Cmd::Play(source, instance));
                            }
                        }
                    }
                }
                for cmd in retry {
                    commands.push_front(cmd);
                }
            }
        }

        impl MusicAudio for TestAudio {
            fn stop_channel(&self, fade: AudioTween) {
                self.commands.borrow_mut().push_front(Cmd::Stop(fade));
            }

            fn play_track(
                &self,
                track: Handle<AudioSource>,
                played: &Played,
                _factor: f32,
                _place: Option<f64>,
                _fade: Option<AudioTween>,
            ) -> Handle<AudioInstance> {
                let _ = played;
                let instance =
                    Handle::Uuid(bevy::asset::uuid::Uuid::new_v4(), std::marker::PhantomData);
                self.commands
                    .borrow_mut()
                    .push_front(Cmd::Play(track, instance.clone()));
                instance
            }
        }

        use bevy::asset::AssetApp;
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AudioSource>();
        let assets = app.world().resource::<AssetServer>().clone();
        let instances = Assets::<AudioInstance>::default();
        let sources = Assets::<AudioSource>::default();
        let played = Played::default();

        // 1. Fight starts in Ambient phase while fight track is still decoding (`Queued`), then
        // ends before decoding completes: `Stop` clears the retry queue so finishing load never
        // starts an orphaned looped fight track.
        let mut m = music();
        m.tracks.insert(6530, "sound/fight01.opus".into());
        m.stream.begin(1);
        assert_eq!(m.stream.plays(), Some(Phase::Ambient));
        m.fighting = Some(6530);
        m.cut = true;

        let audio = TestAudio::default();
        let mut loaded = HashSet::new();
        play_on(
            &mut m,
            (&audio, &played),
            (&instances, &sources),
            &assets,
            Duration::from_secs(10),
        );
        let fight_source = m.playing.as_ref().unwrap().track.id();
        audio.flush(&loaded);
        assert!(audio.active.borrow().is_empty());

        // Fight ends while `fight01.opus` is still decoding.
        m.fighting = None;
        play_on(
            &mut m,
            (&audio, &played),
            (&instances, &sources),
            &assets,
            Duration::from_secs(11),
        );
        assert!(m.playing.is_none());
        audio.flush(&loaded);

        // Now `fight01.opus` finishes decoding: it must NOT start playing.
        loaded.insert(fight_source);
        audio.flush(&loaded);
        assert!(audio.active.borrow().is_empty());

        // 2. Same race in Music phase: switching back to region music clears queued fight track
        // and starts only the region track once both finish decoding.
        let mut m = music();
        m.tracks.insert(6530, "sound/fight01.opus".into());
        m.stream.begin(0);
        m.region = Some(0x1980);
        let audio = TestAudio::default();
        let mut loaded = HashSet::new();

        m.fighting = Some(6530);
        m.cut = true;
        play_on(
            &mut m,
            (&audio, &played),
            (&instances, &sources),
            &assets,
            Duration::from_secs(20),
        );
        let fight_source = m.playing.as_ref().unwrap().track.id();
        audio.flush(&loaded);

        m.fighting = None;
        play_on(
            &mut m,
            (&audio, &played),
            (&instances, &sources),
            &assets,
            Duration::from_secs(21),
        );
        let wood_source = m.playing.as_ref().unwrap().track.id();
        audio.flush(&loaded);

        loaded.insert(fight_source);
        loaded.insert(wood_source);
        audio.flush(&loaded);
        let active: Vec<_> = audio.active.borrow().iter().map(Handle::id).collect();
        assert_eq!(active, [wood_source]);

        // 3. Cut-in after `music.playing` became `None` (e.g. during a 7 s fade-out into Ambient)
        // still issues a channel stop with an immediate cut-in tween before playing fight music.
        let mut m = music();
        m.tracks.insert(6530, "sound/fight01.opus".into());
        m.stream.begin(1);
        let audio = TestAudio::default();
        m.fighting = Some(6530);
        m.cut = true;
        play_on(
            &mut m,
            (&audio, &played),
            (&instances, &sources),
            &assets,
            Duration::from_secs(30),
        );
        audio.flush(&HashSet::new());
        assert_eq!(audio.stop_fades.borrow().len(), 1);
    }
}
