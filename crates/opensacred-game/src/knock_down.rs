//! A player's hero knocked down by a heavy blow (#2311; docs/re/fight.md, "A knock-down"): the
//! strike's resolution marks it ([`crate::fight::Downed`], `0x56E366`–`0x56E8CC`); here it falls
//! by its slot 228 at the rate 1.0, its attack and its art ended and its near hostiles out of
//! their fight ([`fall`]), is thrown 150 back from its attacker where it may stand, and lies 5 s,
//! doing nothing else meanwhile (`hero::run`, `attack`, `making`); its marks clear while it
//! stands in a settlement at its whole health (`0x54808A`), and an undead's mark of a bonus
//! against the undead too (#3385).
//!
//! A player's hero knocked back by a creature's whirlwind (#2901, [`Pushed`]): it leaves what it
//! does, lays its standing clip at once and slides away from the whirlwind's caster until it has
//! gone the knock's distance, which each new strike sets anew (the event of the kind 3,
//! `0x531AF7`, which the original's hero takes as a creature does; seen 2026-11-19).
//!
//! A player's hero knocked back by the type 56's dash ([`Knock`], #4133) or by a creature's
//! whirlwind slides so and is held 3 s from each knock ([`KnockHeld`], #4147, #4152): it takes no
//! step, its blows' damage is 0, they play no hit clip, and its foes stand off from it, the light
//! of the holds burning at it ([`hold`]). The dash's knock comes after the strike that sends it,
//! whose blow lands; a whirlwind's bolt's before its own strike, whose blow the hold makes 0.
//!
//! The fall's voice line of one that falls unconscious (`0x6770E0`, `0x6852B0`) is not spoken,
//! no hero's voice holding one (docs/decisions/fight.md, "A knock-down's unconscious line and
//! +0x2B7 bit 8"; a companion's is `followers::faint`'s, #3087). Its butterflies are `knockouts`'
//! (the object 874, #3023). It lies turned to its attacker, and its terror fells no creature
//! meanwhile (`fight::terrify`, #3079).

use bevy::prelude::*;
use opensacred_rules::arts::{KNOCKBACK_SPEED, KNOCKBACK_STEP};
use opensacred_rules::fight::KNOCKED_BACK;

use crate::fight::{Downed, Health, KnockMarks, Pushed};
use crate::frame::{Unpaused, WorldTick};
use crate::hero::{Body, Clips, GameSpeed};
use crate::terrain::Heights;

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
                    .before(crate::frame::Step::Sectors)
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
    (clips, speed, factors): (
        Option<Res<Clips>>,
        Res<GameSpeed>,
        Option<Res<crate::motions::Factors>>,
    ),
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
        if let Some((node, clip)) = clips.as_deref().and_then(|clips| clips.knocked.clone())
            && let Some(player) = clips.as_deref().and_then(|clips| clips.player)
            && let Ok((mut player, mut transitions)) = players.get_mut(player)
        {
            let factor = factors.as_deref().map_or(1.0, |factors| factors.of(&clip));
            transitions
                .play(&mut player, node, BLEND)
                .set_speed(speed.0 * factor);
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

/// A player's hero knocked back `left` from `by` (the event of the kind 3, `0x531AF7`), taken
/// after the strikes are resolved, so that the strike that sends it lands first (the type 56's
/// dash, `0x4E166B`–`0x4E1641`, #4133).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Knock {
    /// The hero knocked back.
    pub hero: Entity,
    /// The sender from whose place the hero slides.
    pub by: Entity,
    /// How far the hero slides, in world units.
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

/// Knocks the player's hero back `left` from `by` and holds it [`KNOCK_HOLD`], each knock anew,
/// its slide's distance and its hold set again rather than added to, burning in the light of the
/// holds (`0x531AF7`, `0x531BB6`; docs/re/ai.md, "The player's hero held").
pub(crate) fn hold(commands: &mut Commands, hero: Entity, by: Entity, left: f32) {
    info!("knock_down: the hero is knocked back {left:.0} and held");
    commands
        .entity(hero)
        .insert((Pushed { by, left }, KnockHeld(KNOCK_HOLD)));
    crate::holding_sights::burn(commands, hero, opensacred_rules::particles::BURNING_KNOCKED);
}

/// Whether a hero holding `holding`, of the attributes `attributes`, refuses a knock-back
/// (`0x531AE8`'s query `0x50`, `0x55D260`): its set 55 in two cases of three (docs/re/sets.md
/// §5, #3437), else its items' stonewall by its roll and the balance's parameters `params`
/// ([`opensacred_rules::fight::stands_firm`]).
pub(crate) fn refuses(
    holder: u32,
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
        holder,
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
#[expect(
    clippy::type_complexity,
    reason = "Bevy query tuple of the hero's optional combat components"
)]
fn knocks(
    mut commands: Commands,
    mut knocks: MessageReader<Knock>,
    holdings: Query<
        (
            Option<&crate::fight::Base>,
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
        let Ok((base, holding, combat)) = holdings.get(knock.hero) else {
            continue;
        };
        let attributes = combat.map_or([0.0; 6], |combat| combat.attributes);
        if refuses(
            base.map_or(0, |b| b.id),
            holding,
            (attributes, params),
            &mut dice.0,
        ) {
            continue;
        }
        hold(&mut commands, knock.hero, knock.by, knock.left);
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
/// walk, its attack and its art, and lays its standing clip at once, looped (`0x54E6D0(0, 1)`):
/// nothing where it already stands idle or its health is below 2, nor a new transition where its
/// standing clip already plays or blends in.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries the hero's optional components"
)]
fn pushed(
    mut commands: Commands,
    clips: Option<Res<Clips>>,
    speed: Res<GameSpeed>,
    (graphs, factors): (
        Option<Res<Assets<AnimationGraph>>>,
        Option<Res<crate::motions::Factors>>,
    ),
    nearest: Option<Res<crate::crowd::Nearest>>,
    mut heroes: Query<
        (
            Entity,
            &mut Body,
            Option<&Health>,
            Option<&crate::fight::Holding>,
            Option<&crate::riding::Seat>,
            Option<&crate::effects::Effects>,
            Has<crate::ai::Shoos>,
            (
                Has<crate::attack::Attack>,
                Has<crate::attack::Striking>,
                Has<crate::making::Making>,
                Has<crate::making::Playing>,
            ),
        ),
        Added<Pushed>,
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let empty_nearest = crate::crowd::Nearest::default();
    let nearest = nearest.as_deref().unwrap_or(&empty_nearest);
    for (
        hero,
        mut body,
        health,
        holding,
        seat,
        effects,
        shooed,
        (attack, striking, making, playing),
    ) in &mut heroes
    {
        let idle = body.moving().is_none()
            && !body.ordered()
            && body.target().is_none()
            && !(attack || striking || making || playing);
        if idle || health.is_some_and(|health| health.current < 2) {
            continue;
        }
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
            let riding = seat.and_then(crate::riding::Seat::ridden).is_some();
            let standing = clips.standing(nearest, holding, (riding, effects, shooed));
            if transitions.get_main_animation() != Some(standing) {
                let factor = factors.as_deref().map_or(1.0, |factors| {
                    factors.of_node(graphs.as_deref(), clips.graph(), standing)
                });
                // Unblended knock-stop exception (docs/decisions/motions.md, "Gaits' and stances'
                // clips blended over 0.15 s").
                transitions
                    .play(&mut player, standing, std::time::Duration::ZERO)
                    .repeat()
                    .set_speed(speed.0 * factor);
            }
        }
    }
}

/// Slides the hero knocked back away from its sender's place of each step, at [`KNOCKBACK_SPEED`]
/// over at most [`KNOCKBACK_STEP`] of the frame, until it has gone what is left, its sender is
/// gone or is itself (`0x594D12`, as `making::Knocked`); a cell it may not enter leaves it
/// standing while its count runs out.
fn slide(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    places: Query<&GlobalTransform>,
    mut heroes: Query<(Entity, &mut Transform, &Body, &mut Pushed)>,
) {
    let dt = time.delta_secs().min(KNOCKBACK_STEP);
    for (hero, mut transform, body, mut pushed) in &mut heroes {
        let from = places
            .get(pushed.by)
            .ok()
            .filter(|_| pushed.left > 0.0 && pushed.by != hero);
        let Some(from) = from.map(GlobalTransform::translation) else {
            commands.entity(hero).remove::<Pushed>();
            continue;
        };
        let here = transform.translation;
        let away = (here - from).with_y(0.0).normalize_or_zero();
        let step = KNOCKBACK_SPEED * dt;
        pushed.left -= step;
        let to = here + away * step;
        let level = body.level();
        if away != Vec3::ZERO && heights.walkable_on(crate::paths::cell_of(to.x, to.z), level) {
            transform.translation.x = to.x;
            transform.translation.z = to.z;
            if let Some(y) = heights.standing(to.x, to.z, level) {
                transform.translation.y = y;
            }
        }
        if pushed.left <= 0.0 {
            commands.entity(hero).remove::<Pushed>();
        }
    }
}

/// The hero knocked down is thrown back from its attacker at [`KNOCKBACK_SPEED`] over at most
/// [`KNOCKBACK_STEP`] of each frame until it has gone 150, onto where it may stand (`+0x24D` and
/// `+0x200` bit `0x20000`, as a kick's knock, `making::Knocked`), and gets up after its 5 s.
fn lie(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut heroes: Query<(Entity, &mut Transform, &Body, &mut Downed)>,
) {
    let seconds = time.delta_secs();
    let slide_dt = seconds.min(KNOCKBACK_STEP);
    for (hero, mut transform, body, mut downed) in &mut heroes {
        let here = transform.translation;
        let away = (here - downed.from).with_y(0.0).normalize_or_zero();
        if downed.thrown < KNOCKED_BACK && away != Vec3::ZERO {
            let step = (KNOCKBACK_SPEED * slide_dt).min(KNOCKED_BACK - downed.thrown);
            let to = here + away * step;
            let level = body.level();
            if heights.walkable_on(crate::paths::cell_of(to.x, to.z), level) {
                transform.translation.x = to.x;
                transform.translation.z = to.z;
                if let Some(y) = heights.standing(to.x, to.z, level) {
                    transform.translation.y = y;
                }
            }
            downed.thrown += step;
        }
        downed.left -= seconds;
        if downed.left <= 0.0 {
            info!("knock_down: the hero gets up");
            commands.entity(hero).remove::<Downed>();
        }
    }
}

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
    let settled = |x: f32, z: f32| crate::ai::settled(&heights, (x, z));
    for (hero, transform, health) in &heroes {
        let here = transform.translation;
        if settled(here.x, here.z) && health.current >= health.most {
            commands.entity(hero).remove::<KnockMarks>();
        }
    }
    for (creature, transform, health, mind) in &marked {
        let here = transform.translation;
        if opensacred_rules::minds::in_settlement(
            mind.side,
            (settled(here.x, here.z), settled(mind.home.x, mind.home.y)),
        ) && health.current >= health.most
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
        let sender = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(start - Vec3::X * 10.0))
            .id();
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(start), Body::standing()))
            .id();
        app.update();
        app.world_mut().entity_mut(hero).insert(Pushed {
            by: sender,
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
    fn a_push_lays_the_standing_clip_at_once_when_acting_and_leaves_an_idle_hero() {
        // docs/re/arts.md, "The kicks" (`0x54E6D0(0, 1)`): a walking hero pushed lays its standing
        // clip with no blend, looped; an idle hero in its standing clip starts no new transition;
        // a hero of health below 2 is not stopped.
        use bevy::animation::RepeatAnimation;
        let run = |moving: bool, health: u32, start_node: AnimationNodeIndex| {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    10,
                )))
                .insert_resource(GameSpeed(1.0))
                .add_systems(
                    Update,
                    (
                        pushed,
                        bevy::animation::transition::advance_transitions,
                        bevy::animation::transition::expire_completed_transitions,
                    )
                        .chain(),
                );
            app.update();
            let mut anim_player = AnimationPlayer::default();
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut anim_player, start_node, Duration::ZERO)
                .repeat()
                .seek_to(0.25);
            let player = app.world_mut().spawn((anim_player, transitions)).id();
            let clips = Clips::played_by(player);
            let idle = clips.standing(
                &crate::crowd::Nearest::default(),
                None,
                (false, None, false),
            );
            app.insert_resource(clips);
            let mut body = Body::standing();
            if moving {
                body.send(Vec3::X * 200.0);
            }
            let hero = app
                .world_mut()
                .spawn((
                    body,
                    Health {
                        current: health,
                        most: 100,
                        level: 1,
                    },
                    Pushed {
                        by: Entity::PLACEHOLDER,
                        left: 60.0,
                    },
                ))
                .id();
            app.update();
            let world = app.world();
            let ap = world.get::<AnimationPlayer>(player).unwrap();
            let tr = world.get::<AnimationTransitions>(player).unwrap();
            let ordered = world.get::<Body>(hero).unwrap().ordered();
            (
                idle,
                ordered,
                tr.get_main_animation(),
                ap.animation(idle).map(|a| (a.repeat_mode(), a.seek_time())),
                ap.animation(start_node).is_some(),
            )
        };
        let walk = AnimationNodeIndex::new(1);
        // Walking hero pushed: stops, plays standing at once (no blend leaving walk active), looped.
        let (idle, ordered, main, idle_state, walk_active) = run(true, 100, walk);
        assert!(!ordered);
        assert_eq!(main, Some(idle));
        assert_eq!(idle_state, Some((RepeatAnimation::Forever, 0.0)));
        assert!(!walk_active);
        // Idle hero already in standing clip: no new transition (seek_time kept at 0.25).
        let (idle, _, main, idle_state, _) = run(false, 100, AnimationNodeIndex::new(0));
        assert_eq!(main, Some(idle));
        assert_eq!(idle_state, Some((RepeatAnimation::Forever, 0.25)));
        // Health below 2: not stopped, walk kept.
        let (_, ordered, main, idle_state, walk_active) = run(true, 1, walk);
        assert!(ordered);
        assert_eq!(main, Some(walk));
        assert_eq!(idle_state, None);
        assert!(walk_active);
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
        let sender = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(start - Vec3::X * 10.0))
            .id();
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(start), Body::standing()))
            .id();
        app.update();
        let knock = Knock {
            hero,
            by: sender,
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
            .filter(|_| refuses(1, Some(&holding), ([0.0; 6], params), &mut dice))
            .count();
        assert!((150..200).contains(&refused), "{refused}");
        // With no item of it, or no holding, none.
        let bare = crate::fight::Holding(opensacred_rules::fight::Holds::default());
        assert!((0..50).all(|_| !refuses(1, Some(&bare), ([0.0; 6], params), &mut dice)));
        assert!(!refuses(1, None, ([0.0; 6], params), &mut dice));
    }

    #[test]
    fn a_heros_slide_caps_each_step_holds_at_a_barred_cell_and_tracks_its_sender() {
        // docs/re/arts.md, "The kicks": at most 0.3 s of the frame a step; a barred cell leaves
        // him standing while the count runs out; the way runs from the sender's current place and
        // ends when the sender is gone.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                500,
            )))
            .insert_resource(open())
            .add_systems(Update, (slide, lie));
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .set_max_delta(Duration::from_secs(1));
        let start = crate::iso::ground(20.5, 20.5);
        let sender = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(start - Vec3::X * 10.0))
            .id();
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(start), Body::standing()))
            .id();
        app.update();

        // A 0.5 s frame caps the step at 0.3 s (120 units at 400/s) for both `slide` and `lie`.
        app.world_mut().entity_mut(hero).insert(Pushed {
            by: sender,
            left: 200.0,
        });
        app.update();
        let moved = app.world().get::<Transform>(hero).unwrap().translation - start;
        assert!((moved.x - 120.0).abs() < 0.01, "{moved}");
        let left = app.world().get::<Pushed>(hero).unwrap().left;
        assert!((left - 80.0).abs() < 0.01, "{left}");

        let downed = app
            .world_mut()
            .spawn((
                Transform::from_translation(start),
                Body::standing(),
                Downed {
                    left: 5.0,
                    from: start - Vec3::X * 10.0,
                    thrown: 0.0,
                },
            ))
            .id();
        app.update();
        let thrown = app.world().get::<Downed>(downed).unwrap().thrown;
        assert!((thrown - 120.0).abs() < 0.01, "{thrown}");
        app.world_mut().despawn(downed);

        // Moving the sender mid-slide turns the next step away from its new place.
        let at = app.world().get::<Transform>(hero).unwrap().translation;
        app.world_mut().entity_mut(hero).insert(Pushed {
            by: sender,
            left: 200.0,
        });
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
        app.world_mut()
            .entity_mut(sender)
            .insert(GlobalTransform::from_translation(at - Vec3::Z * 10.0));
        app.update();
        let moved = app.world().get::<Transform>(hero).unwrap().translation - at;
        assert!(
            moved.x.abs() < 0.01 && (moved.z - 40.0).abs() < 0.01,
            "{moved}"
        );

        // Despawning the sender ends the slide immediately.
        app.world_mut().despawn(sender);
        app.update();
        assert!(app.world().get::<Pushed>(hero).is_none());

        // A barred cell leaves the hero standing while `left` counts down to zero.
        let edge = crate::iso::ground(63.5, 20.5);
        let wall_sender = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(edge - Vec3::X * 10.0))
            .id();
        app.world_mut().entity_mut(hero).insert((
            Transform::from_translation(edge),
            Pushed {
                by: wall_sender,
                left: 160.0,
            },
        ));
        // Step 1 (0.1 s = 40 units): next cell (64, 20) is outside sector (0, 0), so unwalkable.
        app.update();
        assert_eq!(
            app.world().get::<Transform>(hero).unwrap().translation,
            edge
        );
        let left = app
            .world()
            .get::<Pushed>(hero)
            .expect("still counting")
            .left;
        assert!((left - 120.0).abs() < 0.01, "{left}");
        // Three more 0.1 s steps exhaust the remaining 120 units and end `Pushed`.
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().get::<Pushed>(hero).is_none());
        assert_eq!(
            app.world().get::<Transform>(hero).unwrap().translation,
            edge
        );
    }

    #[test]
    fn pushed_uses_seat_ridden_not_approaching_and_forwards_shooed_to_standing() {
        // `0x5467A0` plays the riding clip only while mounted (`Seat::ridden`, #6762) and
        // respects `+0x200` bit `0x8000` (`ai::Shoos`, #6763).
        let run = |seat: Option<crate::riding::Seat>, shooed: bool| -> Option<AnimationNodeIndex> {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(crate::hero::GameSpeed(1.0))
                .init_resource::<crate::crowd::Nearest>()
                .add_systems(Update, pushed);
            let mut player = AnimationPlayer::default();
            let mut transitions = AnimationTransitions::new();
            let walk_node = AnimationNodeIndex::new(9);
            transitions.play(&mut player, walk_node, Duration::ZERO);
            let player_entity = app.world_mut().spawn((player, transitions)).id();
            let (stance, ride) = (AnimationNodeIndex::new(2), AnimationNodeIndex::new(3));
            let clips = crate::hero::Clips::played_by(player_entity)
                .with_stance(stance, Handle::default())
                .with_riding(ride, Handle::default());
            app.insert_resource(clips);

            let sender = app.world_mut().spawn_empty().id();
            let mut body = Body::standing();
            body.send(Vec3::new(100.0, 0.0, 0.0));
            let mut entity = app.world_mut().spawn((
                body,
                Pushed {
                    by: sender,
                    left: 100.0,
                },
            ));
            if let Some(seat) = seat {
                entity.insert(seat);
            }
            if shooed {
                entity.insert(crate::ai::Shoos { toward: Vec3::X });
            }
            app.update();
            app.world()
                .get::<AnimationTransitions>(player_entity)
                .and_then(AnimationTransitions::get_main_animation)
        };

        let horse = Entity::from_bits(42);
        let approaching = crate::riding::Seat::Approaching {
            horse,
            point: Vec3::ZERO,
            heading: Vec3::X,
            tries: 0,
        };
        let riding = crate::riding::Seat::Riding {
            horse,
            speeds: [100.0, 200.0],
            offset: Vec3::ZERO,
        };
        assert_eq!(
            run(Some(approaching), false),
            Some(AnimationNodeIndex::new(0))
        );
        assert_eq!(
            run(Some(approaching), true),
            Some(AnimationNodeIndex::new(2))
        );
        assert_eq!(run(Some(riding), false), Some(AnimationNodeIndex::new(3)));
    }
}
