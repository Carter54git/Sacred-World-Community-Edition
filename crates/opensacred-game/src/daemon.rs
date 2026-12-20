//! The Daemon's form of 1094 as its effect 50 holds it (#918; docs/re/arts.md, "The effects",
//! 50): in it she wades where the ground is low (`hero::run`), and her steps sound as wings
//! (`sound`); a building's footprint's cell takes it off her; a number counts its last
//! seconds down over her; and as it ends where she may not stand she is put on the ground she may
//! about her, or, with none, drowns until she stands where she may or dies. Set 55 keeps her in her
//! form 1097 ([`set_form`]).

use bevy::prelude::*;
use opensacred_rules::arts::{self as rules, DAEMON_FORM, DROWNS, FORM, FORMED};
use opensacred_rules::fight::Effect;
use opensacred_rules::set_bonuses::{self, KEPT_FORM, KEPT_FORM_HELD};
use opensacred_rules::spawning::Rng;

use crate::effects::{Effects, Wears};
use crate::fight::{Health, Hit};
use crate::frame::{Step, WorldTick};
use crate::hero::Body;
use crate::lines::Says;
use crate::npcs::Dies;
use crate::paths;
use crate::terrain::Heights;

/// The dice of where her form's end puts her.
#[derive(Resource)]
struct Dice(Rng);

/// A building's footprint's cell takes her form off the Daemon: on a cell of the ground's
/// flag bit 0 (`0x635240`) every effect keyed by 1094 and [`DAEMON_FORM`] ends, its seconds set to
/// 0 (`0x5888F0`), so that [`ends`] puts her where she may stand, but while she makes an art
/// (`0x594C42` in `0x5941A0`, her action not 15); the inside layers' cells have no such flag.
fn towns(
    heights: Res<Heights>,
    mut heroes: Query<(&Transform, &Body, &mut Effects), Without<crate::making::Playing>>,
) {
    for (transform, body, mut effects) in &mut heroes {
        if body.level().is_some() || !effects.holds_any(&[FORM]) {
            continue;
        }
        let at = transform.translation;
        let cell = paths::cell_of(at.x, at.z);
        if heights
            .flags(cell)
            .is_some_and(|flags| flags & crate::buildings::BUILDING_CELL != 0)
        {
            debug!("daemon: the cell {cell:?} takes her form off");
            effects.end(&[u32::from(FORM), DAEMON_FORM]);
        }
    }
}

/// Set 55 at ten pieces keeps the Daemon in her form [`KEPT_FORM`] while she holds no other
/// (`0x563C29` to `0x563E95`; docs/re/sets.md, "Set 55's form"): at a tick that she makes no art
/// and holds no effect keyed by [`DAEMON_FORM`], the form's effects at her level of it in play, 1
/// where she lacks it ([`set_bonuses::kept_form`]), and its look ([`crate::demon_forms::Form`]); a
/// piece taken off takes the set's form off at once, a cast one left to run its time
/// (`0x57C1B3` to `0x57C265`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn set_form(
    mut commands: Commands,
    (arts, experience): (
        Option<Res<crate::arts::HeroArts>>,
        Res<crate::fight::Experience>,
    ),
    mut heroes: Query<
        (
            Entity,
            &crate::fight::Holding,
            Option<&mut Effects>,
            Has<crate::making::Playing>,
        ),
        With<Body>,
    >,
) {
    let Some(arts) = arts else {
        return;
    };
    for (hero, holding, mut effects, making) in &mut heroes {
        if !holding.0.sets.keeps_form() {
            if let Some(effects) = effects.as_deref_mut()
                && effects
                    .timed()
                    .iter()
                    .any(|timed| set_bonuses::kept_form_mark(&timed.effect))
            {
                info!("daemon: set 55's form ends with a piece taken off");
                effects.take_off(&[u32::from(KEPT_FORM), DAEMON_FORM]);
            }
            continue;
        }
        let formed = effects.as_deref().is_some_and(|effects| {
            effects
                .timed()
                .iter()
                .any(|timed| timed.effect.art == DAEMON_FORM)
        });
        let Some(record) = arts.tables.weapon_arts.iter().find(|a| a.id == KEPT_FORM) else {
            continue;
        };
        if making || formed {
            continue;
        }
        let level = arts
            .arts
            .level_in_play(
                KEPT_FORM,
                opensacred_rules::arts::Creature {
                    kind: arts.kind,
                    level: experience.level,
                    player: true,
                },
            )
            .unwrap_or(0)
            .max(1);
        info!("daemon: set 55 keeps her in the form {KEPT_FORM} at the level {level}");
        let mut given = Effects::default();
        let to = match effects.as_deref_mut() {
            Some(effects) => effects,
            None => &mut given,
        };
        for (effect, seconds) in set_bonuses::kept_form(record, level) {
            to.add(effect, seconds);
        }
        if effects.is_none() {
            commands.entity(hero).insert(given);
        }
        commands.spawn((
            crate::demon_forms::Form {
                bearer: hero,
                art: KEPT_FORM,
                seconds: KEPT_FORM_HELD,
            },
            DespawnOnExit(crate::game::AppState::InGame),
        ));
    }
}

/// The colour of an ARGB word.
fn argb(colour: u32) -> Color {
    let [alpha, red, green, blue] = colour.to_be_bytes();
    Color::srgba_u8(red, green, blue, alpha)
}

/// The form's end, at each tick before the effects wear (`0x5635BB`, its taker `0x5881A0`): a
/// number over her counts its last seconds down ([`rules::countdown`]); as it goes where she may
/// walk the drowning goes with it; where she may not, she is put on the first ring about her that
/// holds a cell she may ([`rules::landing`]); with none, the form holds 1 s more and gives her,
/// unless one holds, the drowning's effect 55 ([`rules::drowning`]), which holds while the form
/// does (**hypothesis**: what ends it is not read). At her death both go.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn ends(
    mut commands: Commands,
    tick: Res<WorldTick>,
    heights: Res<Heights>,
    mut dice: ResMut<Dice>,
    mut heroes: Query<(
        Entity,
        &mut Transform,
        &mut Body,
        &mut Effects,
        &Health,
        Has<Dies>,
    )>,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (hero, mut transform, mut body, mut effects, health, dead) in &mut heroes {
        let Some(left) = effects.left(FORMED) else {
            continue;
        };
        if dead {
            effects.remove(DROWNS);
            effects.remove(FORMED);
            continue;
        }
        let at = transform.translation;
        let cell = paths::cell_of(at.x, at.z);
        let walkable = heights.walkable_on(cell, body.level());
        let after = left - seconds;
        if let Some((number, colour)) = rules::countdown(left, after, walkable) {
            commands
                .entity(hero)
                .insert(Says::own(number.to_string(), argb(colour)));
        }
        // The drowning holds while the form does, 5 s more each time while she lives.
        if effects
            .left(DROWNS)
            .is_some_and(|drowns| drowns - seconds <= 0.0)
        {
            effects.prolong(DROWNS, rules::DROWNING_SECONDS);
        }
        if after > 0.0 {
            continue;
        }
        if walkable {
            effects.remove(DROWNS);
            continue;
        }
        if let Some(dry) = rules::landing(cell, |next| heights.walkable_on(next, None), &mut dice.0)
        {
            debug!("daemon: her form ends off the ground, she is put on {dry:?}");
            let centre = paths::centre(dry);
            body.teleport(&mut transform, Vec3::new(centre.x, at.y, centre.y));
            effects.remove(DROWNS);
            continue;
        }
        effects.prolong(FORMED, 1.0);
        if !effects.holds(DROWNS) {
            let whole = rules::drowning(health.current);
            debug!("daemon: her form ends off the ground, none about her, she drowns by {whole}");
            effects.add(
                Effect {
                    id: DROWNS,
                    whole: i32::try_from(whole).unwrap_or(i32::MAX),
                    value: 0.0,
                    art: DAEMON_FORM,
                    level: 0,
                },
                rules::DROWNING_SECONDS,
            );
        }
    }
}

/// The drowning's strikes: every 0.5 s while its effect 55 holds, [`drowning`] from herself.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn drown(
    tick: Res<WorldTick>,
    mut hits: MessageWriter<Hit>,
    mut since: Local<f32>,
    heroes: Query<(Entity, &Effects), (With<Body>, Without<Dies>)>,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (hero, effects) in &heroes {
        let Some(whole) = effects
            .timed()
            .iter()
            .find(|timed| timed.effect.id == DROWNS)
            .map(|timed| timed.effect.whole)
        else {
            *since = 0.0;
            continue;
        };
        *since += seconds;
        while *since >= rules::DROWNING_EVERY {
            *since -= rules::DROWNING_EVERY;
            debug!("daemon: she drowns, {whole}");
            hits.write(drowning(hero, whole));
        }
    }
}

/// A drowning's strike at `hero` from herself of the effect 55's whole value `whole`, with no roll
/// of the hit (`0x5881A0`, the event 5 of the hit's kind `0x11`; **hypothesis**: physical
/// damage), of the second word 17, an effect's tick (`0x562730` at `0x56357A`): it meets neither
/// her resistance nor her defence, and leeches nothing.
fn drowning(hero: Entity, whole: i32) -> Hit {
    Hit {
        attacker: hero,
        target: hero,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([
            f32::from(u16::try_from(whole).unwrap_or(u16::MAX)),
            0.0,
            0.0,
            0.0,
        ]),
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::Tick,
        ward: false,
        object: false,
    }
}

/// The Daemon's form.
pub struct DaemonPlugin;

impl Plugin for DaemonPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(crate::seed::dice(11)))
            .add_systems(
                Update,
                (set_form, towns, ends, drown)
                    .chain()
                    .run_if(crate::frame::ticked)
                    .before(Wears)
                    .in_set(crate::frame::Unpaused)
                    .in_set(Step::Crowd),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drowning_strikes_as_an_effects_tick_of_its_whole_value() {
        let hero = Entity::from_raw_u32(3).unwrap();
        let hit = drowning(hero, 12);
        assert_eq!((hit.attacker, hit.target), (hero, hero));
        assert_eq!(hit.fixed, Some([12.0, 0.0, 0.0, 0.0]));
        // The second word 17: it meets no resistance and leeches nothing (`Hit::ticks`).
        assert_eq!(hit.word, crate::fight::Word::Tick);
        assert!(hit.ticks());
    }

    /// A Daemon of the level 1 who has not learnt 1097, wearing the pieces of set 55's flag
    /// `flags`, with `effects`.
    fn wearer(flags: u32, effects: Effects) -> (World, Entity) {
        let form = opensacred_data::tables::WeaponArt {
            id: KEPT_FORM,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [0.0; 2],
            distance: 0,
            launch: 2,
            factor: [44.0, 1.0],
            value_58: [10.0, 20.0],
            value_60: [15, 5],
            value_68: [15, 5],
            classes: 0,
            flags: 0,
        };
        let mut world = World::new();
        world.insert_resource(crate::arts::HeroArts {
            kind: 9,
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: Vec::new(),
                weapon_arts: vec![form],
            }),
            ..default()
        });
        world.init_resource::<crate::fight::Experience>();
        let holding = crate::fight::Holding(opensacred_rules::fight::Holds {
            sets: set_bonuses::Stats { flags, ..default() },
            ..default()
        });
        let hero = world.spawn((Body::standing(), holding, effects)).id();
        (world, hero)
    }

    fn held(world: &World, hero: Entity) -> Vec<(u32, u32, f32)> {
        world.get::<Effects>(hero).map_or_else(Vec::new, |effects| {
            effects
                .timed()
                .iter()
                .map(|timed| (timed.effect.id, timed.effect.art, timed.left))
                .collect()
        })
    }

    #[test]
    fn set_55_keeps_the_daemon_in_his_form_1097_until_a_piece_is_taken_off() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut world, hero) = wearer(set_bonuses::KEEPS_FORM, Effects::default());
        world.run_system_once(set_form).unwrap();
        // At the level 1, lacking it: its effects 3 and 1 keyed by `0x4321` and 7 keyed by 1097.
        let kept = vec![
            (3, DAEMON_FORM, KEPT_FORM_HELD),
            (1, DAEMON_FORM, KEPT_FORM_HELD),
            (7, 1097, KEPT_FORM_HELD),
        ];
        assert_eq!(held(&world, hero), kept);
        let mut looks = world.query::<&crate::demon_forms::Form>();
        let look = looks.single(&world).unwrap();
        assert_eq!((look.bearer, look.art), (hero, KEPT_FORM));
        // Given no second time while it holds.
        world.run_system_once(set_form).unwrap();
        assert_eq!(held(&world, hero), kept);
        assert_eq!(looks.iter(&world).count(), 1);
        // A piece taken off takes it off at once.
        world
            .get_mut::<crate::fight::Holding>(hero)
            .unwrap()
            .0
            .sets
            .flags = 0;
        world.run_system_once(set_form).unwrap();
        assert_eq!(held(&world, hero), []);
    }

    #[test]
    fn set_55_gives_no_form_beside_a_cast_one_and_leaves_it_as_a_piece_is_taken_off() {
        use bevy::ecs::system::RunSystemOnce;
        let fire = |id, art| Effect {
            art,
            ..Effect::new(id, 90.0)
        };
        let mut cast = Effects::default();
        cast.add(fire(8, 1098), 48.0);
        cast.add(fire(60, DAEMON_FORM), 48.0);
        let (mut world, hero) = wearer(set_bonuses::KEEPS_FORM, cast);
        world.run_system_once(set_form).unwrap();
        let held_cast = vec![(8, 1098, 48.0), (60, DAEMON_FORM, 48.0)];
        assert_eq!(held(&world, hero), held_cast);
        // A cast 1097, unmarked, outlives the set.
        let mut cast = Effects::default();
        cast.add(fire(7, 1097), 45.0);
        cast.add(fire(60, DAEMON_FORM), 45.0);
        let (mut world, hero) = wearer(0, cast);
        world.run_system_once(set_form).unwrap();
        assert_eq!(
            held(&world, hero),
            [(7, 1097, 45.0), (60, DAEMON_FORM, 45.0)]
        );
    }
}
