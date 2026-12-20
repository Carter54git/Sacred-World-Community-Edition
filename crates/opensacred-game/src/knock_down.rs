//! A player's hero knocked down by a heavy blow (#2311; docs/re/fight.md, "A knock-down"): the
//! strike's resolution marks it ([`crate::fight::Downed`], `0x56E366`–`0x56E8CC`); here it falls
//! by its slot 228 at the rate 1.0, its attack and its art ended and its near hostiles out of
//! their fight ([`fall`]), is thrown 150 back from its attacker where it may stand, and lies 5 s,
//! doing nothing else meanwhile (`hero::run`, `attack`, `making`); its marks clear while it
//! stands in a settlement at its whole health (`0x54808A`), and an undead's mark of a bonus
//! against the undead too (#3385).
//!
//! A player's hero knocked back by a creature's whirlwind (#2901, [`Pushed`]): it leaves what it
//! does, stands in its idle clip and slides away from the whirlwind's caster until it has gone the knock's
//! distance, which each new strike sets anew (the event of the kind 3, `0x531AF7`, which the
//! original's hero takes as a creature does; seen 2026-11-19).
//!
//! A player's hero knocked back by the type 56's dash ([`Knock`], #4133) or by a creature's
//! whirlwind slides so and is held 3 s from each knock ([`KnockHeld`], #4147, #4152): it takes no
//! step, its blows' damage is 0, they play no hit clip, and its foes stand off from it, the light
//! of the holds burning at it ([`hold`]). The dash's knock comes after the strike that sends it,
//! whose blow lands; a whirlwind's bolt's before its own strike, whose blow the hold makes 0.
//!
//! The fall's voice line of one that falls unconscious (`0x6770E0`, `0x6852B0`) is not spoken,
//! no hero's voice holding one (a companion's is `followers::faint`'s, #3087). Its butterflies are `knockouts`' (the
//! object 874, #3023). It lies turned to its attacker, and its terror fells no creature
//! meanwhile (`fight::terrify`, #3079).

use bevy::animation::RepeatAnimation;
use bevy::prelude::*;
use opensacred_rules::arts::KNOCKBACK_SPEED;
use opensacred_rules::fight::KNOCKED_BACK;

use crate::fight::{Downed, Health, KnockMarks, Pushed};
use crate::frame::{Unpaused, WorldTick};
use crate::hero::{Body, Clips, GameSpeed};
use crate::terrain::Heights;

/// The ground's flag of a settlement (`+0x1E` bit 1, docs/02 §5.2), where a hero's marks clear.
const SETTLEMENT: u8 = 2;
/// How the fall blends in.
const BLEND: std::time::Duration = std::time::Duration::from_millis(200);

pub struct KnockDownPlugin;

impl Plugin for KnockDownPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .add_message::<Knock>()
            .add_systems(
                Update,
                (knocks, fall, lie, pushed, slide, unhold, clear)
                    .chain()
                    .after(crate::fight::resolve)
                    .after(crate::hero::run)
                    .in_set(Unpaused),
            );
    }
}

/// The hero knocked down falls by its fall's clip at the rate 1.0, turned to its attacker at once
/// (`0x56E366`–`0x56E8CC`; **hypothesis** that it turns at once), stopped: its walk, its attack
/// and its art end (`0x54E6D0(1, 1)`); and each of its near hostiles leaves its fight and stands
/// (`0x54E6D0(1, 0)` on each of `0xAD3CE0`, `opensacred_rules::minds::Mind::hero_falls`).
fn fall(
    mut commands: Commands,
    clips: Option<Res<Clips>>,
    speed: Res<GameSpeed>,
    nearest: Res<crate::crowd::Nearest>,
    mut heroes: Query<(Entity, &mut Body, &mut Transform, &Downed), Added<Downed>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut minds: Query<&mut crate::ai::Mind>,
) {
    for (hero, mut body, mut transform, downed) in &mut heroes {
        body.stop();
        commands.entity(hero).try_remove::<(
            crate::attack::Attack,
            crate::attack::Striking,
            crate::making::Making,
            crate::making::Playing,
        )>();
        let toward = (downed.from - transform.translation).with_y(0.0);
        if toward != Vec3::ZERO {
            transform.rotation = crate::hero::facing(toward);
        }
        if let Some((node, _)) = clips.as_deref().and_then(|clips| clips.knocked.clone())
            && let Some(player) = clips.as_deref().and_then(|clips| clips.player)
            && let Ok((mut player, mut transitions)) = players.get_mut(player)
        {
            transitions
                .play(&mut player, node, BLEND)
                .set_speed(speed.0);
        }
        for &creature in &nearest.hostiles {
            commands
                .entity(creature)
                .try_remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
            if let Ok(mut mind) = minds.get_mut(creature) {
                mind.hero_falls();
            }
        }
    }
}

/// How long a knock-back holds the player's hero: its timer's 3 s, as a creature's (the event of
/// the kind 3, `+0x208`, the float 3.0 at `0x890768`; #4147).
pub const KNOCK_HOLD: f32 = 3.0;

/// The player's hero held by a knock-back (`+0x200` bit `0x40000`): the seconds left of its hold.
/// It takes no step (`hero::run`), every blow's damage is 0 and plays no hit clip, its terror
/// fells nothing, and its foes stand off from it (`fight`, `hit_clips`, `ai`; docs/re/ai.md, "The
/// player's hero held", #4147). A save keeps it not.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct KnockHeld(pub f32);

/// A player's hero knocked back `left` from `from` (the event of the kind 3, `0x531AF7`), taken
/// after the strikes are resolved, so that the strike that sends it lands first (the type 56's
/// dash, `0x4E166B`–`0x4E1641`, #4133).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Knock {
    pub hero: Entity,
    pub from: Vec3,
    pub left: f32,
}

/// The knocks' dice, of set 55's refusal.
#[derive(Resource)]
struct Dice(crate::spawning::Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x4147))
    }
}

/// Knocks the player's hero back `left` from `from` and holds it [`KNOCK_HOLD`], each knock anew,
/// its slide's distance and its hold set again rather than added to, burning in the light of the
/// holds (`0x531AF7`, `0x531BB6`; docs/re/ai.md, "The player's hero held").
pub(crate) fn hold(commands: &mut Commands, hero: Entity, from: Vec3, left: f32) {
    info!("knock_down: the hero is knocked back {left:.0} and held");
    commands
        .entity(hero)
        .insert((Pushed { from, left }, KnockHeld(KNOCK_HOLD)));
    crate::holding_sights::burn(commands, hero, opensacred_rules::particles::BURNING_KNOCKED);
}

/// Whether a hero holding `holding`, of the attributes `attributes`, refuses a knock-back
/// (`0x531AE8`'s query `0x50`, `0x55D260`): its set 55 in two cases of three (docs/re/sets.md
/// §5, #3437), else its items' stonewall by its roll and the balance's parameters `params`
/// ([`opensacred_rules::fight::stands_firm`]).
pub(crate) fn refuses(
    holding: Option<&crate::fight::Holding>,
    (attributes, params): ([f32; 6], [f32; 3]),
    dice: &mut impl opensacred_rules::spawning::Dice,
) -> bool {
    let Some(holding) = holding else {
        return false;
    };
    if holding.0.sets.refuses_knock(dice.below(32_768)) {
        debug!("knock_down: the hero's set refuses a knock-back");
        return true;
    }
    let value = opensacred_rules::fight::item_effect(
        &holding.0.items,
        opensacred_rules::fight::STONEWALL,
        attributes,
        None,
    );
    let firm = opensacred_rules::fight::stands_firm(value, params, || {
        dice.below(opensacred_rules::fight::STONEWALL_FACES)
    });
    if firm {
        debug!("knock_down: the hero's stonewall of {value} refuses a knock-back");
    }
    firm
}

/// Knocks each hero sent a [`Knock`] back and holds it ([`hold`]), unless it refuses the
/// knock-back ([`refuses`]).
fn knocks(
    mut commands: Commands,
    mut knocks: MessageReader<Knock>,
    holdings: Query<
        (
            Option<&crate::fight::Holding>,
            Option<&crate::fight::Combat>,
        ),
        With<Body>,
    >,
    rules: Option<Res<crate::fight::Rules>>,
    mut dice: ResMut<Dice>,
) {
    let params = rules.map_or(opensacred_rules::fight::RARE, |rules| {
        rules.rare(opensacred_rules::fight::STONEWALL)
    });
    for knock in knocks.read() {
        let Ok((holding, combat)) = holdings.get(knock.hero) else {
            continue;
        };
        let attributes = combat.map_or([0.0; 6], |combat| combat.attributes);
        if refuses(holding, (attributes, params), &mut dice.0) {
            continue;
        }
        hold(&mut commands, knock.hero, knock.from, knock.left);
    }
}

/// Counts the hero's knock-back hold down and ends it (its timer's firing, `0x53952A`).
fn unhold(mut commands: Commands, time: Res<Time>, mut heroes: Query<(Entity, &mut KnockHeld)>) {
    for (hero, mut held) in &mut heroes {
        held.0 -= time.delta_secs();
        if held.0 <= 0.0 {
            commands.entity(hero).remove::<KnockHeld>();
        }
    }
}

/// The hero knocked back by a whirlwind (#2901) leaves what it does as it is first knocked, its
/// walk, its attack and its art, and stands in its idle clip (`0x54E6D0(0, 1)`).
fn pushed(
    mut commands: Commands,
    clips: Option<Res<Clips>>,
    speed: Res<GameSpeed>,
    mut heroes: Query<(Entity, &mut Body), Added<Pushed>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (hero, mut body) in &mut heroes {
        body.stop();
        commands.entity(hero).try_remove::<(
            crate::attack::Attack,
            crate::attack::Striking,
            crate::making::Making,
            crate::making::Playing,
        )>();
        if let Some(clips) = clips.as_deref()
            && let Some(player) = clips.player
            && let Ok((mut player, mut transitions)) = players.get_mut(player)
        {
            transitions
                .play(&mut player, clips.idle(), BLEND)
                .set_repeat(RepeatAnimation::Count(crate::hero::STOP_LOOPS))
                .set_speed(speed.0);
        }
    }
}

/// Slides the hero knocked back away from its whirlwind's caster (#3305), at the knocked
/// creatures' speed, until it has gone what is left (`0x594D12`, as `making::Knocked`), onto
/// where it may stand, a cell it may not enter ending it; then it is free.
fn slide(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut heroes: Query<(Entity, &mut Transform, &Body, &mut Pushed)>,
) {
    let seconds = time.delta_secs();
    for (hero, mut transform, body, mut pushed) in &mut heroes {
        let here = transform.translation;
        let away = (here - pushed.from).with_y(0.0).normalize_or_zero();
        let step = (KNOCKBACK_SPEED * seconds).min(pushed.left);
        let to = here + away * step;
        let level = body.level();
        if away == Vec3::ZERO || !heights.walkable_on(crate::paths::cell_of(to.x, to.z), level) {
            pushed.left = 0.0;
        } else {
            transform.translation.x = to.x;
            transform.translation.z = to.z;
            if let Some(y) = heights.standing(to.x, to.z, level) {
                transform.translation.y = y;
            }
            pushed.left -= step;
        }
        if pushed.left <= 0.0 {
            commands.entity(hero).remove::<Pushed>();
        }
    }
}

/// The hero knocked down is thrown back from its attacker at the knocked creatures' speed until
/// it has gone 150, onto where it may stand (`+0x24D` and `+0x200` bit `0x20000`, as a kick's
/// knock, `making::Knocked`), and gets up after its 5 s.
fn lie(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut heroes: Query<(Entity, &mut Transform, &Body, &mut Downed)>,
) {
    let seconds = time.delta_secs();
    for (hero, mut transform, body, mut downed) in &mut heroes {
        let here = transform.translation;
        let away = (here - downed.from).with_y(0.0).normalize_or_zero();
        if downed.thrown < KNOCKED_BACK && away != Vec3::ZERO {
            let step = (KNOCKBACK_SPEED * seconds).min(KNOCKED_BACK - downed.thrown);
            let to = here + away * step;
            let level = body.level();
            if heights.walkable_on(crate::paths::cell_of(to.x, to.z), level) {
                transform.translation.x = to.x;
                transform.translation.z = to.z;
                if let Some(y) = heights.standing(to.x, to.z, level) {
                    transform.translation.y = y;
                }
                downed.thrown += step;
            } else {
                downed.thrown = KNOCKED_BACK;
            }
        }
        downed.left -= seconds;
        if downed.left <= 0.0 {
            info!("knock_down: the hero gets up");
            commands.entity(hero).remove::<Downed>();
        }
    }
}

/// The sides for which `0x4D4DA0` answers on a settlement's cell, where the creature's home's cell
/// is no settlement's (docs/re/fight.md, "A knock-down").
const AWAY_IN_SETTLEMENTS: [u8; 9] = [2, 5, 6, 8, 9, 10, 11, 14, 15];

/// A hero's knock-down marks clear while it stands in a settlement at its whole health
/// (`0x54808A`, `0x4D4DA0`), at a tick of the world; so does the same bit of a creature, the mark
/// of a bonus against the undead (`undead::Marked`, #3385), where its side is one that
/// `0x4D4DA0` answers for on a settlement's cell away from a home that is none.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn clear(
    mut commands: Commands,
    tick: Res<WorldTick>,
    heights: Res<Heights>,
    heroes: Query<(Entity, &Transform, &Health), (With<KnockMarks>, With<Body>)>,
    marked: Query<(Entity, &Transform, &Health, &crate::ai::Mind), With<crate::undead::Marked>>,
) {
    if tick.seconds.is_none() {
        return;
    }
    let settled = |x: f32, z: f32| {
        heights
            .flags(crate::paths::cell_of(x, z))
            .is_some_and(|flags| flags & SETTLEMENT != 0)
    };
    for (hero, transform, health) in &heroes {
        let here = transform.translation;
        if settled(here.x, here.z) && health.current >= health.most {
            commands.entity(hero).remove::<KnockMarks>();
        }
    }
    for (creature, transform, health, mind) in &marked {
        let here = transform.translation;
        if AWAY_IN_SETTLEMENTS.contains(&mind.side)
            && settled(here.x, here.z)
            && !settled(mind.home.x, mind.home.y)
            && health.current >= health.most
        {
            debug!("knock_down: {creature}'s mark against the undead clears");
            commands.entity(creature).remove::<crate::undead::Marked>();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use opensacred_data::world::{Cell, SIDE, Sector};

    use super::*;

    /// Sector (0, 0) walkable whole.
    fn open() -> Heights {
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    #[test]
    fn a_hero_knocked_down_ends_its_attack_and_its_near_hostiles_leave_their_fight() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(GameSpeed(1.0))
            .init_resource::<crate::crowd::Nearest>()
            .add_systems(Update, fall);
        let world = app.world_mut();
        let fighting = || {
            let mut mind = crate::ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [70.0, 180.0],
                (76, 8),
            );
            assert!(mind.sent_at() && mind.fighting());
            mind
        };
        let walk = || crate::npcs::Walk::to(Vec3::X, None, 100.0);
        let near = world.spawn((fighting(), walk())).id();
        let far = world.spawn((fighting(), walk())).id();
        world.resource_mut::<crate::crowd::Nearest>().hostiles = vec![near];
        let hero = world
            .spawn((
                Transform::default(),
                Body::standing(),
                crate::attack::Attack::ordered(near),
                Downed {
                    left: 5.0,
                    from: Vec3::X,
                    thrown: 0.0,
                },
            ))
            .id();
        app.update();
        let world = app.world();
        assert!(world.get::<crate::attack::Attack>(hero).is_none());
        assert!(!world.get::<crate::ai::Mind>(near).unwrap().fighting());
        assert!(world.get::<crate::npcs::Walk>(near).is_none());
        assert!(world.get::<crate::ai::Mind>(far).unwrap().fighting());
        assert!(world.get::<crate::npcs::Walk>(far).is_some());
    }

    #[test]
    fn a_hero_knocked_back_slides_away_from_the_whirlwind_its_distance_and_is_free() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(open())
            .insert_resource(GameSpeed(1.0))
            .add_systems(Update, (pushed, slide).chain());
        let start = crate::iso::ground(20.5, 20.5);
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(start), Body::standing()))
            .id();
        app.update();
        app.world_mut().entity_mut(hero).insert(Pushed {
            from: start - Vec3::X * 10.0,
            left: 80.0,
        });
        for _ in 0..10 {
            app.update();
        }
        assert!(app.world().get::<Pushed>(hero).is_none());
        let moved = app.world().get::<Transform>(hero).unwrap().translation - start;
        assert!(
            (moved.x - 80.0).abs() < 0.01 && moved.z.abs() < 0.01,
            "{moved}"
        );
    }

    #[test]
    fn a_hero_knocked_back_by_a_knock_slides_and_is_held_3_s_from_each_knock() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(open())
            .insert_resource(GameSpeed(1.0))
            .init_resource::<Dice>()
            .add_message::<Knock>()
            .add_systems(Update, (knocks, pushed, slide, unhold).chain());
        let start = crate::iso::ground(20.5, 20.5);
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(start), Body::standing()))
            .id();
        app.update();
        let knock = Knock {
            hero,
            from: start - Vec3::X * 10.0,
            left: 60.0,
        };
        app.world_mut().write_message(knock);
        app.update();
        // It slides its 60 and is held on, then knocked again at 2 s, held 3 s from then.
        for _ in 0..39 {
            app.update();
        }
        assert!(app.world().get::<Pushed>(hero).is_none());
        assert!(app.world().get::<KnockHeld>(hero).is_some());
        app.world_mut().write_message(knock);
        for _ in 0..55 {
            app.update();
        }
        assert!(app.world().get::<KnockHeld>(hero).is_some());
        for _ in 0..10 {
            app.update();
        }
        assert!(app.world().get::<KnockHeld>(hero).is_none());
        let moved = app.world().get::<Transform>(hero).unwrap().translation - start;
        assert!(
            (moved.x - 120.0).abs() < 0.01 && moved.z.abs() < 0.01,
            "{moved}"
        );
    }

    #[test]
    fn a_heros_stonewall_refuses_a_knock_back_by_its_roll() {
        // docs/re/arts.md, "The kicks": the query `0x50` asks the bonus 861 where set 55 does
        // not refuse; a value of 1,000 of (100, 100, 98) holds below 91.4, most rolls refusing.
        let params = [100.0, 100.0, 98.0];
        let mut item = opensacred_rules::fight::ItemValues::default();
        item.bonuses[0] = opensacred_rules::fight::Bonus {
            condition: 0,
            effect: opensacred_rules::fight::STONEWALL,
            value: 1_000,
        };
        let holding = crate::fight::Holding(opensacred_rules::fight::Holds {
            items: vec![item],
            ..Default::default()
        });
        let mut dice = crate::spawning::Rng::of(0, 0, 0);
        let refused = (0..200)
            .filter(|_| refuses(Some(&holding), ([0.0; 6], params), &mut dice))
            .count();
        assert!((150..200).contains(&refused), "{refused}");
        // With no item of it, or no holding, none.
        let bare = crate::fight::Holding(opensacred_rules::fight::Holds::default());
        assert!((0..50).all(|_| !refuses(Some(&bare), ([0.0; 6], params), &mut dice)));
        assert!(!refuses(None, ([0.0; 6], params), &mut dice));
    }
}
