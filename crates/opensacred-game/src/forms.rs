//! The Vampiress's forms (#758; docs/re/arts.md, "The Vampiress's"): by day her type 6 and
//! `VLADY_D.GRN`, by night her type 7 and `VLADY_N.GRN`, its record's values and its claws' clips
//! (the class 0, whatever she holds). Her changeling 1022 gives her the night's form for the
//! effect 22's time, and 1023, or the effect's end, gives her the day's back (`0x50E6C0`, its
//! event of her change; seen: her values the other record's, her health's most made anew and its
//! current kept within it), and ends her raised dead (`followers::RaisedEnd`, #4047). By day in
//! the open the sun burns her night form every 4 s in a dark smoke (`sunburn`, #4954).

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use bevy::prelude::*;
use opensacred_rules::arts as rules;
use opensacred_rules::fight::{Effect, combat_with, hero_health_held, regeneration_with};

use crate::arts::HeroArts;
use crate::daynight::HeroLight;
use crate::effects::Effects;
use crate::fight::{self, Base, Combat, Experience, Health, Holding, Regenerates, Rules};
use crate::hero::{self, Body, GameSpeed, Hero};
use crate::sound::Footsteps;

/// The night's model, and the presets of its idle, walk and run where its slots cannot be read.
const NIGHT_MODEL: &str = "VLADY_N.GRN";
const NIGHT_CLIPS: [&str; 3] = ["VMPN_IDLE_BH", "VMPN_WALK_BH", "VMPN_RUN_BH"];
/// What the Vampiress fights with by night: her claws, the class 0 (docs/re/motions.md).
const CLAWS: u8 = 0;
/// The sound of her change's object 781 of the variant 2 (`cParticleSystem_puzzleSolved_v`,
/// `0x76D45B`'s case), played once at her as it starts (#1173).
const CHANGE_SOUND: u32 = 2085;

/// The clips of a hero's model for what it holds: its idle, walk and run, its fight stance, its
/// attacks with the fractions at which they hit, its arts' actions, its dying clips and its
/// pick-up.
#[derive(Clone, Debug, Default)]
pub struct Clips {
    pub moving: [String; 3],
    /// Whether `0x5467A0` fell back from walk to run (`[0]`) or run to walk (`[1]`) for this
    /// weapon class (`docs/re/motions.md`, "Where the model lacks the slot").
    pub gait_fallbacks: [bool; 2],
    pub stance: Option<String>,
    pub attacks: Vec<(String, [f32; 2])>,
    /// Whether `attacks` are an `0x4118B0` stand-in timed by `INVALID_MOTION` record 0 (factor
    /// `1.0`, never the stand-in clip's own factor; `0x413610`).
    pub attacks_stand_in: bool,
    /// The shots' clips of the bolts, the railgun's (slot 164) and the BFG's (145), with their
    /// hits' fractions (`0x4DCB80`, #1371).
    pub bolts: [Option<(String, [f32; 2])>; 2],
    pub arts: Vec<hero::ArtClipName>,
    pub dying: Vec<(u16, String)>,
    pub pickup: Option<String>,
    /// The rider's clips (`riding`, #2299): its mount, the slot 165, its ride, 169 else 166
    /// (`opensacred_rules::horses::ride_slot`), and its dismount, 167.
    pub riding: [Option<String>; 3],
    /// The rider's strike from the saddle and the fractions at which it hits (#2302).
    pub riding_attack: Option<(String, [f32; 2])>,
    /// The fall of a hero knocked down (`fight::KNOCKED_DOWN_SLOT`, #2311).
    pub knocked: Option<String>,
    /// The defending clip for what it holds, where the model has its slot
    /// (`motions::Slots::defend_slot`, `hero_defence`, #3392).
    pub defend: Option<String>,
    /// The hit clip, the slot 175, where the model has it (`hit_clips`, #3637).
    pub hit: Option<String>,
    /// The talk clip, the slot 177 (`*_TALK_A`, `0x52AB70`), where the model has it.
    pub talk: Option<String>,
    /// The Daemon's clips in the form of 1094, where the model has them (#3887).
    pub soaring: Option<Soaring>,
}

/// The Daemon's clips while an effect 50 lies in her list and she does not ride
/// (`opensacred_rules::arts::formed_slots`, `0x5467A0` at `0x5469F2`): standing and in her stance,
/// moving at either gait, and striking, with the fractions at which the strike hits.
#[derive(Clone, Debug)]
pub struct Soaring {
    pub stand: String,
    pub moving: String,
    pub strike: (String, [f32; 2]),
}

/// A form of the hero: its type, its model and clips, its record's values for its fight, its
/// record's walk and run speeds (`Creature.pak +0x26`, `+0x28`), its size, and whether its hands
/// show what it holds (by night the Vampiress fights with her claws, her weapons not drawn: seen).
#[derive(Clone, Debug)]
pub struct Form {
    pub creature: u32,
    pub model: String,
    pub clips: Clips,
    pub base: Base,
    pub speeds: [u16; 2],
    pub size: u32,
    pub armed: bool,
}

impl Form {
    /// The Vampiress's night's form: `VLADY_N.GRN` and its claws' clips, her type 7's record's
    /// base attributes and speeds, and her day's values (`day`) for the rest: her stats keep their
    /// type, 6, by which the recomputation takes the record's bonuses, the damping and the skills
    /// (`0x5796A0` at `0x5797FD`; seen: `+0x08` 6 by night, #792).
    pub fn night(
        shared: &crate::sectors::Shared,
        hits: &HashMap<String, [f32; 2]>,
        points: &HashMap<String, Vec<f32>>,
        day: &Base,
    ) -> Result<Self> {
        let assets = &shared.assets;
        let model = crate::npcs::model_files(assets)?
            .remove(NIGHT_MODEL)
            .ok_or_else(|| anyhow!("no model {NIGHT_MODEL} in {}", assets.display()))?;
        let record = crate::game::record(&shared.tables, rules::VAMPIRESS_BY_NIGHT)?;
        Ok(Self {
            creature: rules::VAMPIRESS_BY_NIGHT,
            clips: crate::game::clips_of(
                assets,
                &model,
                NIGHT_CLIPS,
                (rules::VAMPIRESS_BY_NIGHT, CLAWS, false),
                hits,
                points,
            ),
            model,
            base: Base(opensacred_rules::fight::Base {
                attributes: record.base,
                night: true,
                ..day.0
            }),
            speeds: record.speed,
            size: opensacred_rules::minds::size(rules::VAMPIRESS_BY_NIGHT, false),
            armed: false,
        })
    }
}

/// The hero's two forms, where its class has them: whether it wears its night's, and the footsteps
/// of the form it does not wear.
#[derive(Resource)]
pub struct Forms {
    day: Form,
    night: Form,
    by_night: bool,
    steps: Footsteps,
}

impl Forms {
    pub fn new(day: Form, night: Form, steps: Footsteps) -> Self {
        Self {
            day,
            night,
            by_night: false,
            steps,
        }
    }

    /// Whether the hero wears its night's form (`+0x14` bit `0x2000`).
    pub fn by_night(&self) -> bool {
        self.by_night
    }

    /// Normalises `base` back to the hero's day form (`0x6058A0` at `0x605B04`;
    /// docs/re/underworld.md, "What the hero's file carries"): her day record's base attributes
    /// and `night` false.
    pub fn normalize_day(&self, base: &mut opensacred_rules::fight::Base) {
        base.attributes = self.day.base.0.attributes;
        base.night = false;
    }

    /// The hero's night form's active-table base attributes (`Form::night`).
    pub fn night_attributes(&self) -> [u8; 6] {
        self.night.base.0.attributes
    }

    /// Minimal day/night [`Forms`] for unit tests that only inspect [`Self::by_night`].
    #[cfg(test)]
    pub(crate) fn for_test(by_night: bool) -> Self {
        Self {
            day: tests::form(rules::VAMPIRESS_BY_DAY),
            night: tests::form(rules::VAMPIRESS_BY_NIGHT),
            by_night,
            steps: Footsteps::silent(),
        }
    }

    /// Day/night [`Forms`] with distinct day and night base attributes for export/import tests.
    #[cfg(test)]
    pub(crate) fn for_test_bases(
        by_night: bool,
        day_attributes: [u8; 6],
        night_attributes: [u8; 6],
    ) -> Self {
        let mut day = tests::form(rules::VAMPIRESS_BY_DAY);
        day.base.0.attributes = day_attributes;
        day.base.0.night = false;
        let mut night = tests::form(rules::VAMPIRESS_BY_NIGHT);
        night.base.0.attributes = night_attributes;
        night.base.0.night = true;
        Self {
            day,
            night,
            by_night,
            steps: Footsteps::silent(),
        }
    }

    /// The form that the hero wears, its day's arms made anew as `day` (`arsenal::rearm`, #2532):
    /// its day's form takes them, which its change back by day puts on, and by night it keeps its
    /// night's, whose claws fight whatever it holds.
    pub fn rearmed(&mut self, day: Form) -> Form {
        self.day = day;
        if self.by_night {
            self.night.clone()
        } else {
            self.day.clone()
        }
    }
}

/// A change of the hero's form: into its night's for `seconds`, or back to its day's; `again`
/// for a load's, which puts back the form that the save kept with its effect 22 ([`wear_again`]):
/// the effect and the day's arts' waits as they are; `ring` for the end of the night's form by
/// its effect's time ([`wear_off`]), whose event alone makes the ring and plays its sound, not
/// the changes by 1022 and 1023 (the event `0x115`'s `+0x18`; docs/re/arts.md, "Her change's
/// event", #4249).
#[derive(Event, Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub night: bool,
    pub seconds: f32,
    pub again: bool,
    pub ring: bool,
}

/// Puts the night's form back on a loaded hero whose save kept her in it, its effect 22 holding
/// (#3768): her model, her values, her light and her bank of art slots.
pub(crate) fn wear_again(world: &mut World) {
    if world
        .get_resource::<Forms>()
        .is_none_or(|forms| forms.by_night)
    {
        return;
    }
    let mut heroes = world.query_filtered::<&Effects, With<Body>>();
    if heroes
        .iter(world)
        .any(|effects| effects.holds(rules::NIGHT_FORM))
    {
        world.trigger(Change {
            night: true,
            seconds: 0.0,
            again: true,
            ring: false,
        });
    }
}

/// The hero's change of form (`0x50E6C0`'s event of her change): its model and clips, its type
/// for its arts and its light, its record's values, its health's most made anew with its current
/// kept within it, its speeds by its pace; into the night's form with the effect 22 for its time,
/// back to the day's with every effect 22 taken off.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy observer takes its resources and queries as arguments, its queries with their \
              filters"
)]
fn change(
    change: On<Change>,
    mut commands: Commands,
    forms: Option<ResMut<Forms>>,
    mut hero: ResMut<Hero>,
    assets: Res<AssetServer>,
    (mut arts, mut light, mut footsteps, slots): (
        Option<ResMut<HeroArts>>,
        ResMut<HeroLight>,
        Option<ResMut<Footsteps>>,
        Option<ResMut<crate::art_slots::ArtSlots>>,
    ),
    (experience, rules, speed): (Res<Experience>, Res<Rules>, Res<GameSpeed>),
    mut bodies: Query<
        (
            Entity,
            &mut Base,
            &mut Health,
            &mut Combat,
            &mut Regenerates,
            &mut hero::Size,
            Option<&Holding>,
            Option<&mut Effects>,
            Option<&crate::riding::Saddle>,
        ),
        With<Body>,
    >,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    let Some(mut forms) = forms else {
        return;
    };
    if forms.by_night == change.night {
        return;
    }
    forms.by_night = change.night;
    // Her day's arts' waits whole (`0x557040`, #2995).
    if let Some(arts) = arts.as_mut()
        && !change.again
    {
        arts.wait_whole(&DAY_ARTS);
    }
    let form = if change.night {
        forms.night.clone()
    } else {
        forms.day.clone()
    };
    info!(
        "forms: the hero takes its {} form, type {}",
        if change.night { "night's" } else { "day's" },
        form.creature
    );
    hero.wear(&form, &assets);
    if let Some(arts) = arts.as_mut() {
        arts.kind = form.creature;
    }
    // Her bar's other bank of art slots, the same slot selected (`0x5D9240`, #2928).
    if let Some(mut slots) = slots {
        slots.turn(change.night);
    }
    // The Vampiress's light by night is doubled as the Wood Elf's (class 7, `0x54A7B0`).
    light.doubled = change.night;
    if let Some(footsteps) = footsteps.as_mut() {
        std::mem::swap(&mut **footsteps, &mut forms.steps);
    }
    for (
        body,
        mut base,
        mut health,
        mut combat,
        mut regenerates,
        mut size,
        holding,
        effects,
        saddle,
    ) in &mut bodies
    {
        // Without the night's flag the change's event ends her raised dead (`0x530972`, #4047).
        if !change.night && !change.again {
            commands.trigger(crate::followers::RaisedEnd(body));
        }
        // Vampiress form change clears per-vertex blood stains (`0x557AE8`, `0x402470`).
        commands.trigger(crate::blood_stains::Wash(body));
        // The change's event of the ring's flag (0x115's `+0x18`, at the night form's end, not
        // at 1022's `0x51285A` nor 1023's `0x512963`) makes the object 781 of the variant 2 at
        // her, riding with her: its ring (`puffs`), and its sound once (`0x5306A9`,
        // `0x76D545`, #4249).
        if change.ring {
            crate::puffs::spawn(
                &mut commands,
                opensacred_rules::particles::change_ring(),
                Vec3::ZERO,
                crate::puffs::On::Follows(body),
            );
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(CHANGE_SOUND),
                at: Some(body),
                rate: (0.5, crate::sfx::Roll::None),
            });
        }
        // The form's attributes, the points spent and the skills learnt kept (#1522).
        *base = Base(opensacred_rules::fight::Base {
            attributes: form.base.attributes,
            night: form.base.night,
            ..base.0
        });
        size.0 = form.size;
        let effect = Effect::new(rules::NIGHT_FORM, 0.0);
        let list = match effects {
            Some(mut effects) => {
                if !change.night {
                    effects.remove(rules::NIGHT_FORM);
                } else if !change.again {
                    effects.add(effect, change.seconds);
                }
                effects.list()
            }
            None => {
                let mut effects = Effects::default();
                if change.night {
                    effects.add(effect, change.seconds);
                }
                let list = effects.list();
                commands.entity(body).insert(effects);
                list
            }
        };
        let level = experience.level;
        let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
        let skills = fight::hero_skills(&base, level, &holds);
        *combat = Combat(combat_with(
            &base,
            level,
            holds.clone(),
            &skills,
            &list,
            &rules,
        ));
        regenerates.value = regeneration_with(&base, level, &skills, &list, &rules);
        let most = crate::riding::Saddle::raise(
            saddle,
            hero_health_held(&base, level, &holds, &skills, &rules),
            level,
        );
        *health = Health {
            current: health.current.min(most),
            most,
            level,
        };
        hero.set_speeds(
            form.speeds,
            speed.0,
            combat.pace_factor_for(base.id, &list, &rules),
        );
    }
}

/// The night's form ends with its effect (`0x50E6C0`: 1023 takes every effect 22 off her and
/// gives her back her day's form; seen: the effect's end does the same, 30 s after the change).
fn wear_off(
    mut commands: Commands,
    forms: Option<Res<Forms>>,
    heroes: Query<&Effects, (With<Body>, Changed<Effects>)>,
) {
    if !forms.is_some_and(|forms| forms.by_night) {
        return;
    }
    if heroes
        .iter()
        .any(|effects| !effects.holds(rules::NIGHT_FORM))
    {
        commands.trigger(Change {
            night: false,
            seconds: 0.0,
            again: false,
            ring: true,
        });
    }
}

/// The arts whose waits the Vampiress's change of form sets whole (`0x557040`): her changeling,
/// her domination, her wolf, her dash and her four class arts.
pub(crate) const DAY_ARTS: [u16; 8] = [1022, 1024, 1026, 1028, 1073, 1074, 1075, 1076];

/// The sun's burn of her night form (`0x560A16`–`0x560DAD`; docs/re/arts.md, "The Vampiress's",
/// "Her night form under the sun"): at each tick of the world each effect 22's gatherer gathers
/// ([`Effects::sun_marks`]); at each mark where she stands on the ground's layer (`+0x24` 0), by
/// day (`0x41BA60`), in no dungeon's sector (`0x63D260`), the health of [`rules::sunburn`] at her
/// level in play of [`rules::NIGHT_CHANGELING`] and her skill [`rules::SUN_SKILL`] is taken
/// straight off hers, no strike and never her death, shown over her as a strike's number
/// ([`fight::number_over`]), in the generic system's dark smoke at her figure
/// (`group_looks::dark_smoke`).
fn sunburn(
    mut commands: Commands,
    tick: Res<crate::frame::WorldTick>,
    (clock, dungeons): (
        Option<Res<crate::daynight::Clock>>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
    (arts, experience): (Option<Res<HeroArts>>, Res<Experience>),
    mut heroes: Query<(Entity, &GlobalTransform, &Body, &mut Effects, &mut Health)>,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (hero, place, body, mut effects, mut health) in &mut heroes {
        if !effects.holds(rules::NIGHT_FORM) {
            continue;
        }
        let marks = effects
            .bypass_change_detection()
            .sun_marks(seconds.min(crate::effects::STEP_AT_MOST));
        let at = place.translation();
        let by_day = clock.as_deref().is_some_and(crate::daynight::Clock::is_day);
        let dungeon = dungeons
            .as_ref()
            .is_some_and(|dungeons| dungeons.holds(at.x, at.z));
        if marks == 0 || body.level().is_some() || !by_day || dungeon {
            continue;
        }
        let level = arts.as_ref().and_then(|arts| {
            let creature = rules::Creature {
                kind: arts.kind,
                level: experience.level,
                player: true,
            };
            arts.arts.level_in_play(rules::NIGHT_CHANGELING, creature)
        });
        let skill = arts.as_ref().and_then(|arts| {
            arts.skills
                .iter()
                .find(|&&(skill, _)| skill == rules::SUN_SKILL)
                .map(|&(_, level)| level)
        });
        for _ in 0..marks {
            let Some(burn) = rules::sunburn(health.current, level.unwrap_or(0), skill.unwrap_or(0))
            else {
                continue;
            };
            health.current -= burn;
            debug!(
                "forms: the sun burns the night form for {burn}, health {}/{}",
                health.current, health.most
            );
            fight::number_over(&mut commands, at, burn, true);
            commands.queue(move |world: &mut World| crate::group_looks::dark_smoke(world, hero));
        }
    }
}

pub struct FormsPlugin;

impl Plugin for FormsPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(change)
            .add_systems(Update, wear_off.in_set(crate::frame::Step::HeroSpawn))
            .add_systems(
                Update,
                sunburn
                    .run_if(crate::frame::ticked)
                    .after(crate::effects::Wears)
                    .in_set(crate::frame::Unpaused)
                    .in_set(crate::frame::Step::Crowd),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_day_in_the_open_the_sun_burns_her_night_form_every_four_seconds_in_a_dark_smoke() {
        let mut tick = crate::frame::WorldTick::default();
        tick.seconds = Some(0.3);
        // 1022 at the level 1 and the skill 20 at 1: `f` 0.5.
        let changeling = rules::Entry {
            table: rules::Table::WeaponArts,
            art: rules::NIGHT_CHANGELING,
            level: 1,
            bonus: 0,
            flags: 0,
            time: 0.0,
            factor: 1.0,
            remaining: 0.0,
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::group_looks::GroupLooksPlugin))
            .insert_resource(tick)
            .insert_resource(crate::daynight::Clock::at(12, 0))
            .init_resource::<crate::daynight::Dungeons>()
            .insert_resource(HeroArts {
                arts: rules::Arts {
                    entries: vec![changeling],
                },
                kind: rules::VAMPIRESS_BY_NIGHT,
                skills: vec![(rules::SUN_SKILL, 1)],
                ..default()
            })
            .init_resource::<Experience>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
            .add_systems(Update, sunburn);
        let mut effects = Effects::default();
        effects.add(Effect::new(rules::NIGHT_FORM, 0.0), 600.0);
        let health = Health {
            current: 133,
            most: 140,
            level: 1,
        };
        let world = app.world_mut();
        let hero = world
            .spawn((
                GlobalTransform::default(),
                Body::standing(),
                effects,
                health,
            ))
            .id();
        let health = |app: &App| app.world().get::<Health>(hero).unwrap().current;
        let mut shown = app
            .world_mut()
            .query_filtered::<(), With<DespawnOnExit<crate::game::AppState>>>();
        let ticks = |app: &mut App, count| {
            for _ in 0..count {
                app.update();
            }
        };
        // 150 gathered a tick of 0.3 s: none at the thirteenth, the mark at the fourteenth, 6 of
        // her 133 taken off, its number and its smoke made.
        ticks(&mut app, 13);
        assert_eq!(health(&app), 133);
        ticks(&mut app, 1);
        assert_eq!(health(&app), 127);
        assert_eq!(shown.iter(app.world()).count(), 2);
        let mut smokes = app.world_mut().query::<&crate::puffs::Unmade>();
        let smoke = smokes.single(app.world()).unwrap().burst();
        assert_eq!(smoke.texture, opensacred_rules::particles::PARTICLE_CLOUD);
        // By night the marks come and burn nothing.
        app.insert_resource(crate::daynight::Clock::at(23, 13));
        ticks(&mut app, 14);
        assert_eq!(health(&app), 127);
        // Nor indoors by day.
        app.insert_resource(crate::daynight::Clock::at(12, 0));
        app.world_mut()
            .entity_mut(hero)
            .insert(Body::standing_on(Some((0, 0, 1))));
        ticks(&mut app, 14);
        assert_eq!(health(&app), 127);
        // On the ground again the next mark burns 6 of her 127.
        app.world_mut().entity_mut(hero).insert(Body::standing());
        ticks(&mut app, 14);
        assert_eq!(health(&app), 121);
        assert_eq!(shown.iter(app.world()).count(), 4);
    }

    /// A form of the type `creature`, of no model's file and no clip.
    pub(super) fn form(creature: u32) -> Form {
        Form {
            creature,
            model: "form.glb".to_owned(),
            clips: Clips::default(),
            base: Base::default(),
            speeds: [70, 180],
            size: 50,
            armed: creature == rules::VAMPIRESS_BY_DAY,
        }
    }

    /// A ring made: its burst and what it follows.
    type Ring = (opensacred_rules::particles::Burst, Option<Entity>);

    /// A sound played: its id and where.
    type Played = (u32, Option<Entity>);

    /// The rings made and the sounds played since the last call, the rings taken away.
    fn rung(app: &mut App) -> (Vec<Ring>, Vec<Played>) {
        let world = app.world_mut();
        world.flush();
        let made: Vec<_> = world
            .query::<(Entity, &crate::puffs::Unmade)>()
            .iter(world)
            .map(|(entity, unmade)| (entity, (unmade.burst().clone(), unmade.follows())))
            .collect();
        let mut rings = Vec::new();
        for (entity, ring) in made {
            world.despawn(entity);
            rings.push(ring);
        }
        let sounds = world
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some((id, play.at)),
                crate::sfx::Of::Profile(..) => None,
            })
            .collect();
        (rings, sounds)
    }

    #[test]
    fn her_night_forms_end_by_its_time_alone_rings_and_sounds_at_her() {
        // docs/re/arts.md, "The Vampiress's", her change's event: only the event of the ring's
        // flag, the effect 22's end's (`0x587ED0`), makes the 781 of the variant 2 at her,
        // following her (`0x5306A9`), whose start plays 2085 once (`0x76D545`); 1022's
        // (`0x51285A`) and 1023's (`0x512963`) neither.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::gltf::Gltf>()
            .add_message::<crate::sfx::Play>()
            .insert_resource(Forms::new(
                form(rules::VAMPIRESS_BY_DAY),
                form(rules::VAMPIRESS_BY_NIGHT),
                Footsteps::silent(),
            ))
            .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
            .init_resource::<HeroLight>()
            .init_resource::<Experience>()
            .init_resource::<Rules>()
            .init_resource::<GameSpeed>()
            .add_observer(change)
            .add_systems(Update, wear_off);
        let base = opensacred_rules::fight::Base::default();
        let combat = opensacred_rules::fight::combat(
            &base,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &opensacred_rules::fight::Rules::default(),
        );
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                Base(base),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
                Combat(combat),
                Regenerates::new(0.0),
                hero::Size(50),
                Effects::default(),
            ))
            .id();
        let by_night = |app: &App| app.world().resource::<Forms>().by_night();
        let change_to = |app: &mut App, night: bool| {
            app.world_mut().trigger(Change {
                night,
                seconds: 30.0,
                again: false,
                ring: false,
            });
        };
        // Her 1022: the night's form, no ring and no sound.
        change_to(&mut app, true);
        assert!(by_night(&app));
        assert_eq!(rung(&mut app), (Vec::new(), Vec::new()));
        app.update();
        assert!(by_night(&app));
        // Its effect 22 run out: her day's form, the ring at her following her, its sound once.
        app.world_mut()
            .get_mut::<Effects>(hero)
            .unwrap()
            .remove(rules::NIGHT_FORM);
        app.update();
        assert!(!by_night(&app));
        let (rings, sounds) = rung(&mut app);
        assert_eq!(
            rings,
            [(opensacred_rules::particles::change_ring(), Some(hero))]
        );
        assert_eq!(sounds, [(CHANGE_SOUND, Some(hero))]);
        // Her 1022 and her 1023: neither rings.
        change_to(&mut app, true);
        app.update();
        change_to(&mut app, false);
        app.update();
        assert!(!by_night(&app));
        assert_eq!(rung(&mut app), (Vec::new(), Vec::new()));
    }
}
