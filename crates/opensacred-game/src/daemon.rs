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
use crate::lines::{Says, UNWORDED_HIGHER};
use crate::npcs::Dies;
use crate::paths;
use crate::terrain::Heights;

/// The dice of where her form's end puts her.
#[derive(Resource)]
struct Dice(Rng);

/// A building's footprint's cell takes her form off the Daemon: on a cell of the ground's
/// flag bit 0 (`0x635240`) every effect keyed by 1094 and [`DAEMON_FORM`] ends, its seconds set to
/// 0 (`0x5888F0`), so that [`ends`] puts her where she may stand, but while she makes a weapon art
/// (`0x594C42`, `0x594C48` in `0x5941A0`, her action not 15; a spell's cast is action 4, so it
/// does not hold the take-off back); the inside layers' cells have no such flag.
fn towns(
    heights: Res<Heights>,
    mut heroes: Query<(
        &Transform,
        &Body,
        &mut Effects,
        Option<&crate::making::Playing>,
    )>,
) {
    for (transform, body, mut effects, playing) in &mut heroes {
        if body.level().is_some()
            || !effects.holds_any(&[FORM])
            || playing.is_some_and(|playing| !playing.is_cast())
        {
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
            Option<&crate::making::Playing>,
        ),
        With<Body>,
    >,
) {
    let Some(arts) = arts else {
        return;
    };
    for (hero, holding, mut effects, playing) in &mut heroes {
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
        if playing.is_some_and(|playing| !playing.is_cast()) || formed {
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
                .insert(Says::own(number.to_string(), argb(colour)).higher(UNWORDED_HIGHER));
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
            body.teleport_at(
                &mut transform,
                Vec3::new(centre.x, at.y, centre.y),
                None,
                &heights,
            );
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
        weapon: None,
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

    /// An effect `id` keyed by `art`.
    fn keyed(id: u32, art: u32) -> Effect {
        Effect {
            art,
            ..Effect::new(id, 1.0)
        }
    }

    /// The Daemon of the health 250 on the ground at the middle of the cell `cell` of `heights`,
    /// holding `given` (an effect and its seconds each), at a world's tick of 0.1 s.
    fn daemon_on(heights: Heights, cell: (i32, i32), given: &[(Effect, f32)]) -> (World, Entity) {
        let mut world = World::new();
        world.insert_resource(heights);
        world.insert_resource(Dice(Rng::of(0, 0, 11)));
        let mut tick = WorldTick::default();
        tick.seconds = Some(0.1);
        world.insert_resource(tick);
        let mut effects = Effects::default();
        for &(effect, seconds) in given {
            effects.add(effect, seconds);
        }
        let centre = paths::centre(cell);
        let health = Health {
            current: 250,
            most: 250,
            level: 1,
        };
        let hero = world
            .spawn((
                Transform::from_xyz(centre.x, 0.0, centre.y),
                Body::standing(),
                effects,
                health,
            ))
            .id();
        (world, hero)
    }

    /// The ids, keys and seconds of the effects the hero holds.
    fn timed(world: &World, hero: Entity) -> Vec<(u32, u32, f32)> {
        world.get::<Effects>(hero).map_or_else(Vec::new, |effects| {
            effects
                .timed()
                .iter()
                .map(|timed| (timed.effect.id, timed.effect.art, timed.left))
                .collect()
        })
    }

    /// The cell the hero stands on.
    fn cell(world: &World, hero: Entity) -> (i32, i32) {
        let at = world.get::<Transform>(hero).unwrap().translation;
        paths::cell_of(at.x, at.z)
    }

    /// The cells within `rings` of `centre` closed to her, but `open`, on the tests' grass.
    fn closed_about(centre: (i32, i32), rings: i32, open: &[(i32, i32)]) -> Heights {
        let mut heights = Heights::row(&[]);
        for y in centre.1 - rings..=centre.1 + rings {
            for x in centre.0 - rings..=centre.0 + rings {
                if !open.contains(&(x, y)) {
                    heights.occupy((x, y), None);
                }
            }
        }
        heights
    }

    /// The rage 1094: its effect 50 keyed by it, and its 2 and 52 keyed by [`DAEMON_FORM`].
    fn rage() -> [(Effect, f32); 3] {
        [
            (keyed(FORMED, u32::from(FORM)), 30.0),
            (keyed(2, DAEMON_FORM), 30.0),
            (keyed(52, DAEMON_FORM), 30.0),
        ]
    }

    #[test]
    fn a_buildings_footprint_ends_every_effect_of_her_rage_but_no_other() {
        use bevy::ecs::system::RunSystemOnce;
        // The tests' house's exits before its door are cells of a building's footprint.
        let footprint = (5, 7);
        let mut given = rage().to_vec();
        given.push((keyed(1, 1057), 30.0));
        let (mut world, hero) = daemon_on(Heights::house(), footprint, &given);
        world.run_system_once(towns).unwrap();
        // Their seconds set to 0, so that her form's end follows at the effects' wear.
        assert_eq!(
            timed(&world, hero),
            [
                (FORMED, u32::from(FORM), 0.0),
                (2, DAEMON_FORM, 0.0),
                (52, DAEMON_FORM, 0.0),
                (1, 1057, 30.0),
            ]
        );
        // Off the footprint nothing ends.
        let (mut world, hero) = daemon_on(Heights::house(), (2, 2), &rage());
        world.run_system_once(towns).unwrap();
        assert!(timed(&world, hero).iter().all(|&(_, _, left)| left == 30.0));
    }

    #[test]
    fn a_form_of_1097_to_1100_outlasts_a_town_and_so_does_the_rage_while_she_makes_an_art() {
        use bevy::ecs::system::RunSystemOnce;
        // A form gives no effect 50, so that the footprint's take-off does not run.
        let form = [
            (keyed(53, DAEMON_FORM), 45.0),
            (keyed(8, 1098), 45.0),
            (keyed(60, DAEMON_FORM), 45.0),
        ];
        let (mut world, hero) = daemon_on(Heights::house(), (5, 7), &form);
        world.run_system_once(towns).unwrap();
        assert!(timed(&world, hero).iter().all(|&(_, _, left)| left == 45.0));
        // Her arts' action, the original's 15, passes the take-off over.
        let (mut world, hero) = daemon_on(Heights::house(), (5, 7), &rage());
        world
            .entity_mut(hero)
            .insert(crate::making::Playing::stand_in(hero));
        world.run_system_once(towns).unwrap();
        assert!(timed(&world, hero).iter().all(|&(_, _, left)| left == 30.0));
    }

    #[test]
    fn her_forms_last_seconds_count_down_over_her() {
        use bevy::ecs::system::RunSystemOnce;
        // 3.02 s left, the tick of 0.1 s crosses the third second: a 3 over her, yellow on
        // ground she may walk on.
        let (mut world, hero) = daemon_on(
            Heights::row(&[]),
            (5, 5),
            &[(keyed(FORMED, u32::from(FORM)), 3.02)],
        );
        world.run_system_once(ends).unwrap();
        let says = world.get::<Says>(hero).expect("a number over her");
        let (number, colour) = rules::countdown(3.02, 2.92, true).unwrap();
        assert_eq!(
            says.shown(),
            [(number.to_string(), UNWORDED_HIGHER, argb(colour))]
        );
        assert_eq!(number, 3);
        // None between the whole seconds.
        let (mut world, hero) = daemon_on(
            Heights::row(&[]),
            (5, 5),
            &[(keyed(FORMED, u32::from(FORM)), 2.9)],
        );
        world.run_system_once(ends).unwrap();
        assert!(world.get::<Says>(hero).is_none());
    }

    #[test]
    fn her_form_ending_where_she_may_walk_leaves_her_there_and_takes_her_drowning() {
        use bevy::ecs::system::RunSystemOnce;
        let given = [
            (keyed(FORMED, u32::from(FORM)), 0.05),
            (keyed(DROWNS, DAEMON_FORM), 3.0),
        ];
        let (mut world, hero) = daemon_on(Heights::row(&[]), (5, 5), &given);
        world.run_system_once(ends).unwrap();
        assert_eq!(cell(&world, hero), (5, 5));
        assert_eq!(timed(&world, hero), [(FORMED, u32::from(FORM), 0.05)]);
    }

    #[test]
    fn her_form_ending_where_she_may_not_stand_puts_her_on_the_first_ring_that_holds_ground() {
        use bevy::ecs::system::RunSystemOnce;
        // Her cell and the first ring closed, the second open at one cell alone.
        let heights = closed_about((5, 5), 2, &[(7, 4)]);
        let given = [
            (keyed(FORMED, u32::from(FORM)), 0.05),
            (keyed(DROWNS, DAEMON_FORM), 3.0),
        ];
        let (mut world, hero) = daemon_on(heights, (5, 5), &given);
        world.run_system_once(ends).unwrap();
        assert_eq!(cell(&world, hero), (7, 4));
        assert_eq!(timed(&world, hero), [(FORMED, u32::from(FORM), 0.05)]);
    }

    #[test]
    fn with_no_ground_about_her_the_form_holds_a_second_more_and_she_drowns_till_it_ends() {
        use bevy::ecs::system::RunSystemOnce;
        let heights = closed_about((10, 10), rules::LANDS_WITHIN, &[]);
        let left = 0.05;
        let (mut world, hero) =
            daemon_on(heights, (10, 10), &[(keyed(FORMED, u32::from(FORM)), left)]);
        world.run_system_once(ends).unwrap();
        assert_eq!(cell(&world, hero), (10, 10));
        let drowning = (DROWNS, DAEMON_FORM, rules::DROWNING_SECONDS);
        assert_eq!(
            timed(&world, hero),
            [(FORMED, u32::from(FORM), left + 1.0), drowning]
        );
        let effects = world.get::<Effects>(hero).unwrap();
        let whole = effects.timed()[1].effect.whole;
        assert_eq!(whole, i32::try_from(rules::drowning(250)).unwrap());
        // At the form's next end the drowning that holds is given no second time.
        world
            .get_mut::<Effects>(hero)
            .unwrap()
            .keep_last(FORMED, u32::from(FORM), 1.0, 0.05);
        world.run_system_once(ends).unwrap();
        assert_eq!(timed(&world, hero).len(), 2);
        // While the form holds, a drowning at its end is given its seconds more.
        let given = [
            (keyed(FORMED, u32::from(FORM)), 10.0),
            (keyed(DROWNS, DAEMON_FORM), 0.05),
        ];
        let (mut world, hero) = daemon_on(Heights::row(&[]), (5, 5), &given);
        world.run_system_once(ends).unwrap();
        assert_eq!(
            timed(&world, hero)[1],
            (DROWNS, DAEMON_FORM, 0.05 + rules::DROWNING_SECONDS)
        );
        // At her death both go.
        world.entity_mut(hero).insert(crate::npcs::Dies::default());
        world.run_system_once(ends).unwrap();
        assert_eq!(timed(&world, hero), []);
    }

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

    #[test]
    fn a_buildings_cell_takes_the_daemons_rage_off_while_she_casts_a_spell_but_not_an_art() {
        // docs/re/arts.md, "The effects", 50 (`0x594C42`, `0x594C48`): a building's footprint cell
        // takes her rage off unless her action is 15 (a weapon art), so a spell's cast (action 4)
        // does not hold the take-off back.
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Cell, SIDE, Sector};
        let cell = |flags| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0, 0],
            flags,
            ground: 0x40,
        };
        let mut cells = vec![cell(0); SIDE * SIDE];
        cells[5 * SIDE + 5] = cell(crate::buildings::BUILDING_CELL);
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let make_heights = || {
            let mut heights = Heights::default();
            heights.add(&sector);
            heights
        };
        // Casting a spell: rage and DAEMON_FORM effects end at once.
        let (mut world, hero) = daemon_on(make_heights(), (5, 5), &rage());
        let mut cast = crate::making::Playing::stand_in(hero);
        cast.set_style(opensacred_rules::arts::Style::Cast(155));
        world.entity_mut(hero).insert(cast);
        world.run_system_once(towns).unwrap();
        assert_eq!(
            timed(&world, hero),
            [
                (FORMED, u32::from(FORM), 0.0),
                (2, DAEMON_FORM, 0.0),
                (52, DAEMON_FORM, 0.0),
            ]
        );
        // Making a weapon art: rage stays.
        let (mut world, hero) = daemon_on(make_heights(), (5, 5), &rage());
        world
            .entity_mut(hero)
            .insert(crate::making::Playing::stand_in(hero));
        world.run_system_once(towns).unwrap();
        assert_eq!(
            timed(&world, hero),
            [
                (FORMED, u32::from(FORM), 30.0),
                (2, DAEMON_FORM, 30.0),
                (52, DAEMON_FORM, 30.0),
            ]
        );
    }

    #[test]
    fn set_55_gives_form_during_spell_cast_but_not_during_weapon_art() {
        // `0x563C29`–`0x563E95` (docs/re/sets.md, "Set 55's form"): set 55's form 1097 is blocked
        // only during AI state 11 (weapon art), not during AI state 6 (spell cast).
        use bevy::ecs::system::RunSystemOnce;
        // Spell cast: grants form 1097.
        let (mut world, hero) = wearer(set_bonuses::KEEPS_FORM, Effects::default());
        let mut cast = crate::making::Playing::stand_in(hero);
        cast.set_style(opensacred_rules::arts::Style::Cast(155));
        world.entity_mut(hero).insert(cast);
        world.run_system_once(set_form).unwrap();
        assert_eq!(
            held(&world, hero),
            [
                (3, DAEMON_FORM, KEPT_FORM_HELD),
                (1, DAEMON_FORM, KEPT_FORM_HELD),
                (7, 1097, KEPT_FORM_HELD),
            ]
        );
        // Weapon art: does not grant form 1097.
        let (mut world, hero) = wearer(set_bonuses::KEEPS_FORM, Effects::default());
        world
            .entity_mut(hero)
            .insert(crate::making::Playing::stand_in(hero));
        world.run_system_once(set_form).unwrap();
        assert_eq!(held(&world, hero), []);
    }
}
