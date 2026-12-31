//! The hero's defence under Shift (#3392; docs/re/fight.md, "The hero's defence"): standing with
//! no order, in its fight stance (its look's or a shoo's, `hero::in_stance`), Shift held (the
//! walk's key) and no mouse button held, the hero is ordered to defend at a world's tick and
//! plays its defending clip of what it holds (`motions::Slots::defend_slot`) from the next tick,
//! blended in over its rate, again and again while that holds, each clip ending at a tick 0.2 s
//! before its end ([`Defending`]). While its defending slot is the one in play, from the clip's
//! blend's end until the standing clip after it has blended in, a strike meets the hero's `D`
//! eight times and its four resistances twice (`fight::resolve`). A class whose model lacks the
//! slot does not defend: the Dwarf and the Daemon, the Wood Elf with her bow.

use std::time::Duration;

use bevy::prelude::*;

use crate::frame::{Step, Unpaused, WorldTick};
use crate::hero::{self, Body, Clips, GameSpeed};

/// The defending clip's blend in, over its rate (`0x593320` at `0x544C34`).
const BLEND: f32 = 0.25;
/// How much of the defending clip is left as it ends (`0x545204`).
const ENDS_LEFT: f32 = 0.2;
/// The standing clip's blend that the defending clip's end starts (`0x545234`–`0x545258`),
/// for which the defending slot stays in play.
const STANDS_BLEND: f32 = 0.15;
/// The standing clip's blend where the defending clip's end had passed as it ended
/// (`0x544F06`–`0x544F37`).
const PASSED_BLEND: f32 = 0.05;

/// The hero's defence under way, the standing action's sub-states `0x65` and `0x66`
/// (`0x544890`): ordered, its clip playing, or its clip ended with its slot still in play.
#[derive(Component, Debug)]
pub struct Defending {
    /// Whether a strike meets its defence: its defending slot is the one in play (`+0x64`).
    pub on: bool,
    /// Where it stands.
    stage: Stage,
    /// The seconds for which its defending slot stays in play after its clip's end, the
    /// standing clip blending in.
    held: f32,
}

/// Where the hero's defence stands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Ordered at a tick (`0x546452`), its clip to start at the next (`0x544C34`).
    Ordered,
    /// Its clip playing, blending in over `blend` seconds, until whose end the slot in play is
    /// the standing one (`0x544C62`–`0x544C88`).
    Plays { blend: f32 },
    /// Its clip ended at a tick (`0x545204`–`0x545230`): `stance` whether the standing clip
    /// that the end started is the stance's, and `left` the seconds of the defending clip left.
    Ended { stance: bool, left: f32 },
}

/// What [`defend`] does next with the hero's defence.
#[derive(Debug, PartialEq)]
enum Next {
    /// It goes on as it stands.
    Holds,
    /// Its clip starts.
    Starts,
    /// It is over.
    Ends,
}

impl Defending {
    /// Ordered at this tick, its slot not in play.
    fn ordered() -> Self {
        Self {
            on: false,
            stage: Stage::Ordered,
            held: 0.0,
        }
    }

    /// Its clip playing, a strike meeting its defence where `on`, for the tests.
    #[cfg(test)]
    pub(crate) fn playing(on: bool) -> Self {
        Self {
            on,
            stage: Stage::Plays { blend: 0.0 },
            held: 0.0,
        }
    }

    /// Whether its clip plays, which the hero's standing clip and its hit clips leave alone.
    pub fn plays(&self) -> bool {
        matches!(self.stage, Stage::Plays { .. })
    }

    /// Its clip started, blending in over `blend` seconds.
    fn start(&mut self, blend: f32) {
        self.stage = Stage::Plays { blend };
        self.held = 0.0;
        self.on = false;
    }

    /// A frame of `dt` seconds, a world's tick in it where `ticked`: `played` the seconds of its
    /// clip left at its rate and the seconds it has played, none where another clip has taken
    /// its place; `stance` whether the hero stands in its stance and `ordered` whether the
    /// standing action's test orders the defence now (docs/re/fight.md, "The slot in play").
    /// Ordered, its clip starts at the next tick; playing, it ends at the first tick with less
    /// than [`ENDS_LEFT`] of it left, its slot in play for the standing clip's blend after it; at
    /// the tick after, the test orders it again, or the standing clip is cut in at once where the
    /// defending clip's end lies behind or the stance has changed (`0x546610`–`0x54665C`).
    fn step(
        &mut self,
        (dt, ticked): (f32, bool),
        played: Option<(f32, f32)>,
        (stance, ordered): (bool, bool),
    ) -> Next {
        self.held = (self.held - dt).max(0.0);
        match self.stage {
            Stage::Ordered => {
                self.on = self.held > 0.0;
                if ticked { Next::Starts } else { Next::Holds }
            }
            Stage::Plays { blend } => {
                let Some((left, elapsed)) = played else {
                    return Next::Ends;
                };
                self.on = elapsed >= blend;
                if ticked && left < ENDS_LEFT {
                    self.held = match (self.on, left > 0.0) {
                        (false, _) => 0.0,
                        (true, true) => STANDS_BLEND,
                        (true, false) => PASSED_BLEND,
                    };
                    self.stage = Stage::Ended { stance, left };
                }
                Next::Holds
            }
            Stage::Ended {
                stance: started,
                left,
            } => {
                let left = left - dt;
                if ticked && (left <= 0.0 || stance != started) {
                    self.held = 0.0;
                }
                self.on = self.held > 0.0;
                if ticked && ordered {
                    self.stage = Stage::Ordered;
                    return Next::Holds;
                }
                self.stage = Stage::Ended {
                    stance: started,
                    left,
                };
                if self.on { Next::Holds } else { Next::Ends }
            }
        }
    }
}

/// Orders, starts and ends the hero's defence (docs/decisions/fight.md, "Hero Shift defence
/// requires a defending slot (53–65)").
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn defend(
    mut commands: Commands,
    (time, tick): (Res<Time>, Res<WorldTick>),
    keys: crate::controls::Keys,
    buttons: Res<ButtonInput<MouseButton>>,
    nearest: Res<crate::crowd::Nearest>,
    (clips, speed, animations, the_hero, rules, factors): (
        Option<Res<Clips>>,
        Res<GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<crate::hero::Hero>>,
        Option<Res<crate::fight::Rules>>,
        Option<Res<crate::motions::Factors>>,
    ),
    mut heroes: Query<
        (
            Entity,
            &Body,
            Option<&mut Defending>,
            (
                Option<&crate::fight::Holding>,
                Option<&crate::fight::Combat>,
                Option<&crate::fight::Frenzy>,
                Option<&crate::effects::Effects>,
            ),
            (
                Has<crate::attack::Attack>,
                Has<crate::attack::Striking>,
                Has<crate::making::Playing>,
                Has<crate::npcs::Dies>,
                Has<crate::fight::Downed>,
            ),
            (Has<crate::ai::Shoos>, Option<&crate::riding::Seat>),
        ),
        With<Body>,
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let Some(clips) = clips else {
        return;
    };
    let Some((node, clip)) = clips.defend.clone() else {
        return;
    };
    let Some((mut player, mut transitions)) = clips.player.and_then(|e| players.get_mut(e).ok())
    else {
        return;
    };
    let length = animations
        .get(&clip)
        .map_or(0.0, AnimationClip::duration)
        .max(0.01);
    let ticked = tick.seconds.is_some();
    let button = buttons.any_pressed([MouseButton::Left, MouseButton::Right, MouseButton::Middle]);
    for (
        hero,
        body,
        defending,
        (holding, combat, frenzy, effects),
        (attack, striking, making, dies, downed),
        (shooed, seat),
    ) in &mut heroes
    {
        // An order, a walk, mounting/riding or a fall ends it at once (`0x5467A0(5)` returns
        // 169/166 rather than 53..=65 while mounted).
        let mounted = seat.is_some_and(|seat| seat.ridden().is_some() || seat.busy());
        let busy =
            attack || striking || making || dies || downed || mounted || body.moving().is_some();
        let stance = hero::in_stance(&nearest, holding, shooed);
        let ordered =
            !busy && stance && !button && keys.pressed(crate::controls::Action::Walk) && ticked;
        let Some(mut defending) = defending else {
            if ordered {
                commands.entity(hero).insert(Defending::ordered());
                debug!("hero defence: {hero} defends");
            }
            continue;
        };
        if busy {
            commands.entity(hero).remove::<Defending>();
            continue;
        }
        let played = player
            .animation(node)
            .filter(|_| transitions.get_main_animation() == Some(node))
            .map(|active| {
                (
                    (length - active.seek_time()).max(0.0) / active.speed().max(0.001),
                    active.elapsed(),
                )
            });
        match defending.step((time.delta_secs(), ticked), played, (stance, ordered)) {
            Next::Holds => {}
            Next::Starts => {
                // At its attack speed over 100, quickened by the frenzy and braked by
                // `Kampfdaemonbremse` (`0x584FE0`).
                let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
                let rate =
                    crate::fight::attack_speed(combat, frenzy, (kind, effects, rules.as_deref()))
                        / 100.0;
                let blend = opensacred_rules::arts::clip_blend(BLEND, rate);
                let factor = factors.as_deref().map_or(1.0, |factors| factors.of(&clip));
                transitions
                    .play(&mut player, node, Duration::from_secs_f32(blend))
                    .set_speed(speed.0 * rate * factor);
                defending.start(blend);
            }
            Next::Ends => {
                commands.entity(hero).remove::<Defending>();
            }
        }
    }
}

/// The hero's defence under Shift.
pub struct HeroDefencePlugin;

impl Plugin for HeroDefencePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            defend
                .after(hero::run)
                .in_set(Unpaused)
                .in_set(Step::HeroMove),
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// The seconds of the defending clip in the tests.
    const LENGTH: f32 = 1.6;

    /// A hero of the attack speed `speed` that stands in its stance, its nearest hostile 200
    /// away, Shift held and no button, its model's defending clip of [`LENGTH`] at the node 5,
    /// and its model's player, each frame a tenth of a second: the app, the hero and the player.
    fn standing(speed: f32) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<WorldTick>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Assets<AnimationClip>>()
            .insert_resource(GameSpeed(1.25))
            .add_systems(Update, defend);
        let world = app.world_mut();
        let mut clip = AnimationClip::default();
        clip.set_duration(LENGTH);
        let clip = world.resource_mut::<Assets<AnimationClip>>().add(clip);
        let player = world
            .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
            .id();
        let mut clips = Clips::played_by(player);
        clips.defend = Some((AnimationNodeIndex::new(5), clip));
        world.insert_resource(clips);
        let mut nearest = crate::crowd::Nearest::default();
        nearest.found = true;
        nearest.distance = 200.0;
        world.insert_resource(nearest);
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        let hero = world
            .spawn((
                Body::standing(),
                crate::fight::Combat(opensacred_rules::fight::Combat {
                    attack: 100.0,
                    defence: 100.0,
                    damage: [[0.0; 2]; 4],
                    resistance: [0.0; 4],
                    damping: [0; 4],
                    speed,
                    pace: 100.0,
                    multipliers: [1.0; 4],
                    resistance_factors: [1.0; 4],
                    spells: [1.0; 4],
                    cast: opensacred_rules::fight::CAST_SPEED,
                    attributes: [0.0; 6],
                    attribute_blue: 0,
                    attack_factor: 1.0,
                    defence_factor: 1.0,
                    attack_base: 100.0,
                    defence_base: 100.0,
                }),
            ))
            .id();
        (app, hero, player)
    }

    /// One frame of `app`, a tick of the world's in it where `ticked`.
    fn frame(app: &mut App, ticked: bool) {
        app.world_mut().resource_mut::<WorldTick>().seconds = ticked.then_some(0.1);
        app.update();
    }

    /// The rate of the defending clip that the hero plays after two frames at a tick, the hero
    /// of [`standing`] changed by `change`; none where it does not defend.
    fn defends_at(speed: f32, change: impl FnOnce(&mut World, Entity)) -> Option<f32> {
        let (mut app, hero, player) = standing(speed);
        change(app.world_mut(), hero);
        frame(&mut app, true);
        frame(&mut app, true);
        let world = app.world();
        world.get::<Defending>(hero)?;
        world
            .get::<AnimationPlayer>(player)?
            .animation(AnimationNodeIndex::new(5))
            .map(|active| active.speed())
    }

    #[test]
    fn the_hero_defends_standing_in_its_stance_with_shift_held_and_no_button_at_a_tick() {
        // docs/re/fight.md, "The hero's defence", "When" and "The clip": ordered at a tick, its
        // clip starts at the next, at the rate of its attack speed over 100, held at 220, times
        // the game's speed, blended in over 0.25 s over that rate, at most 0.2 s.
        let node = AnimationNodeIndex::new(5);
        let (mut app, hero, player) = standing(154.0);
        frame(&mut app, true);
        assert!(app.world().get::<Defending>(hero).is_some());
        assert!(
            app.world()
                .get::<AnimationPlayer>(player)
                .unwrap()
                .animation(node)
                .is_none()
        );
        frame(&mut app, false);
        assert!(
            app.world()
                .get::<AnimationPlayer>(player)
                .unwrap()
                .animation(node)
                .is_none()
        );
        frame(&mut app, true);
        let defending = app.world().get::<Defending>(hero).unwrap();
        let Stage::Plays { blend } = defending.stage else {
            panic!("{:?}", defending.stage);
        };
        assert!((blend - 0.25 / 1.54).abs() < 1e-5, "{blend}");
        assert!(!defending.on);
        let rate = app.world().get::<AnimationPlayer>(player).unwrap();
        let rate = rate.animation(node).unwrap().speed();
        assert!((rate - 1.25 * 1.54).abs() < 1e-5, "{rate}");
        let held = defends_at(300.0, |_, _| {}).expect("it defends");
        assert!((held - 1.25 * 2.2).abs() < 1e-5, "{held}");
        // Quickened by the frenzy or the bloodlust, the sum truncated (`arts::quickened`).
        let truncated = defends_at(154.6, |_, _| {}).expect("it defends");
        assert!((truncated - 1.25 * 1.54).abs() < 1e-5, "{truncated}");
        let quickened = defends_at(154.6, |world, hero| {
            world.entity_mut(hero).insert(crate::fight::Frenzy(20.7));
        })
        .expect("it defends");
        assert!((quickened - 1.25 * 1.75).abs() < 1e-5, "{quickened}");
        let (mut app, hero, _) = standing(100.0);
        frame(&mut app, true);
        frame(&mut app, true);
        let defending = app.world().get::<Defending>(hero).unwrap();
        assert_eq!(defending.stage, Stage::Plays { blend: 0.2 });
        // Between the world's ticks, nothing is ordered.
        let (mut app, hero, _) = standing(154.0);
        frame(&mut app, false);
        assert!(app.world().get::<Defending>(hero).is_none());
        // Shift not held, or a mouse button held: no defence.
        let released = defends_at(154.0, |world, _| {
            world
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(KeyCode::ShiftLeft);
        });
        assert_eq!(released, None);
        for button in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            let pressed = defends_at(154.0, |world, _| {
                world
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(button);
            });
            assert_eq!(pressed, None, "{button:?}");
        }
        // Out of its stance: its nearest hostile at 350 or beyond, or none found; 1,000 with a
        // ranged weapon in hand.
        let at = |distance: f32, found: bool, ranged: bool| {
            defends_at(154.0, |world, hero| {
                let mut nearest = world.resource_mut::<crate::crowd::Nearest>();
                nearest.distance = distance;
                nearest.found = found;
                world
                    .entity_mut(hero)
                    .insert(crate::fight::Holding(crate::fight::Holds {
                        ranged,
                        ..Default::default()
                    }));
            })
            .is_some()
        };
        assert!(at(349.0, true, false));
        assert!(!at(350.0, true, false));
        assert!(!at(200.0, false, false));
        assert!(at(999.0, true, true));
        assert!(!at(1_000.0, true, true));
        // An order under way, a fall or a death: none.
        let ordered = defends_at(154.0, |world, hero| {
            let foe = world.spawn_empty().id();
            world
                .entity_mut(hero)
                .insert(crate::attack::Attack::ordered(foe));
        });
        assert_eq!(ordered, None);
        let downed = defends_at(154.0, |world, hero| {
            world.entity_mut(hero).insert(crate::fight::Downed {
                left: 5.0,
                from: Vec3::ZERO,
                thrown: 0.0,
            });
        });
        assert_eq!(downed, None);
        let dying = defends_at(154.0, |world, hero| {
            world.entity_mut(hero).insert(crate::npcs::Dies::default());
        });
        assert_eq!(dying, None);
        // A model without the defending slot: the Dwarf, the Daemon, the Wood Elf with her bow.
        let lacking = defends_at(154.0, |world, _| {
            world.resource_mut::<Clips>().defend = None;
        });
        assert_eq!(lacking, None);
    }

    #[test]
    fn a_shoo_puts_the_hero_in_its_stance_with_no_foe_near_and_its_clip_plays_out() {
        // docs/re/fight.md, "The hero's defence", "With no foe near": the shoo's bit, set until
        // the hero's next look, takes the defence with Shift held.
        let shoo = crate::ai::Shoos { toward: Vec3::X };
        let shooed = |shoos: bool| {
            defends_at(154.0, |world, hero| {
                world.resource_mut::<crate::crowd::Nearest>().found = false;
                if shoos {
                    world.entity_mut(hero).insert(shoo);
                }
            })
            .is_some()
        };
        assert!(shooed(true));
        assert!(!shooed(false));
        // The look clears the bit: the clip plays out, and no tick orders it again.
        let node = AnimationNodeIndex::new(5);
        let (mut app, hero, player) = standing(154.0);
        app.world_mut()
            .resource_mut::<crate::crowd::Nearest>()
            .found = false;
        app.world_mut().entity_mut(hero).insert(shoo);
        frame(&mut app, true);
        frame(&mut app, true);
        assert!(app.world().get::<Defending>(hero).unwrap().plays());
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::ai::Shoos>();
        frame(&mut app, true);
        assert!(app.world().get::<Defending>(hero).unwrap().plays());
        app.world_mut()
            .get_mut::<AnimationPlayer>(player)
            .unwrap()
            .animation_mut(node)
            .unwrap()
            .seek_to(LENGTH - 0.15 * 1.25 * 1.54);
        for _ in 0..3 {
            frame(&mut app, true);
        }
        assert!(app.world().get::<Defending>(hero).is_none());
    }

    #[test]
    fn the_defending_clip_ends_at_a_tick_0_2_s_before_its_end_and_at_an_order_and_starts_again() {
        // docs/re/fight.md, "The hero's defence", "The clip": it ends at the first tick that
        // finds less than 0.2 s of it left, the test orders it again at the next tick, Shift still
        // held, and it starts at the one after.
        let node = AnimationNodeIndex::new(5);
        let (mut app, hero, player) = standing(154.0);
        frame(&mut app, true);
        frame(&mut app, true);
        let rate = 1.25 * 1.54;
        let seek = |app: &mut App, left: f32| {
            let mut played = app.world_mut().get_mut::<AnimationPlayer>(player).unwrap();
            played
                .animation_mut(node)
                .unwrap()
                .seek_to(LENGTH - left * rate);
        };
        let stage = |app: &App| app.world().get::<Defending>(hero).map(|d| d.stage);
        // 0.15 s of its clip left between the ticks: it plays on until the tick.
        seek(&mut app, 0.15);
        frame(&mut app, false);
        assert!(app.world().get::<Defending>(hero).unwrap().plays());
        frame(&mut app, true);
        assert!(matches!(
            stage(&app),
            Some(Stage::Ended { stance: true, .. })
        ));
        frame(&mut app, true);
        assert_eq!(stage(&app), Some(Stage::Ordered));
        frame(&mut app, true);
        assert!(app.world().get::<Defending>(hero).unwrap().plays());
        let played = app.world().get::<AnimationPlayer>(player).unwrap();
        assert!(played.animation(node).unwrap().seek_time() < 0.01);
        // An order ends it at once.
        let foe = app.world_mut().spawn_empty().id();
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::attack::Attack::ordered(foe));
        frame(&mut app, false);
        assert!(app.world().get::<Defending>(hero).is_none());
    }

    /// A frame of [`Defending::step`]: its seconds, whether a tick falls in it, the seconds of
    /// the clip left and played, and the stance and the order.
    type Frame = (f32, bool, Option<(f32, f32)>, (bool, bool));

    /// The hero's defence after the frames `frames`, its clip starting with a blend of 0.16 s:
    /// whether it is `on` at each, and what comes next.
    fn stepped(defending: &mut Defending, frames: &[Frame]) -> Vec<(bool, Next)> {
        frames
            .iter()
            .map(|&(dt, ticked, played, test)| {
                let next = defending.step((dt, ticked), played, test);
                if next == Next::Starts {
                    defending.start(0.16);
                }
                (defending.on, next)
            })
            .collect()
    }

    #[test]
    fn the_defending_slot_is_in_play_from_its_blends_end_until_the_standing_clips_after_it() {
        // docs/re/fight.md, "The hero's defence", "The slot in play" and "Seen": ticks 0.1 s
        // apart, the end at `E`, the order at `E + t`, the start at `E + 2t`, the blend 0.16 s.
        let mut defending = Defending::playing(false);
        defending.stage = Stage::Plays { blend: 0.16 };
        let test = (true, true);
        let at = stepped(
            &mut defending,
            &[
                // Playing past its blend, then ending at the tick with 0.15 s left.
                (0.1, true, Some((0.3, 0.9)), test),
                (0.1, true, Some((0.15, 1.0)), test),
                // Its slot in play 0.15 s more: the order's tick meets the defence.
                (0.05, false, None, test),
                (0.05, true, None, test),
                // The stance's blend over: plain through the start and its own blend.
                (0.06, false, None, test),
                (0.04, true, None, test),
                (0.1, true, Some((1.5, 0.1)), test),
                (0.06, false, Some((1.4, 0.16)), test),
            ],
        );
        assert_eq!(
            at,
            [
                (true, Next::Holds),
                (true, Next::Holds),
                (true, Next::Holds),
                (true, Next::Holds),
                (false, Next::Holds),
                (false, Next::Starts),
                (false, Next::Holds),
                (true, Next::Holds),
            ]
        );
    }

    #[test]
    fn the_standing_clip_is_cut_in_where_the_clips_end_lies_behind_or_the_stance_changed() {
        // docs/re/fight.md, "The hero's defence", "The slot in play" and "Where the test fails".
        let ended = |left: f32| {
            let mut defending = Defending::playing(true);
            defending.stage = Stage::Plays { blend: 0.16 };
            defending.step((0.1, true), Some((left, 1.0)), (true, true));
            defending
        };
        // 0.05 s of the clip left at its end: its end lies behind at the next tick.
        let mut defending = ended(0.05);
        assert_eq!(defending.step((0.1, true), None, (true, true)), Next::Holds);
        assert!(!defending.on && defending.stage == Stage::Ordered);
        // The look has cleared the bit: the idle cut in, nothing ordered.
        let mut defending = ended(0.15);
        assert_eq!(
            defending.step((0.1, true), None, (false, false)),
            Next::Ends
        );
        // Shift let go, the bit still set: the slot in play until the stance's blend ends.
        let mut defending = ended(0.15);
        assert_eq!(
            defending.step((0.1, true), None, (true, false)),
            Next::Holds
        );
        assert!(defending.on);
        assert_eq!(defending.step((0.1, true), None, (true, false)), Next::Ends);
        assert!(!defending.on);
        // Its end already passed as it ended: the slot in play for the blend 0.05 alone.
        let mut defending = ended(0.0);
        assert!(defending.on);
        assert_eq!(
            defending.step((0.06, false), None, (true, false)),
            Next::Ends
        );
        // Ended before its blend was over: never in play.
        let mut defending = Defending::playing(false);
        defending.stage = Stage::Plays { blend: 0.16 };
        defending.step((0.1, true), Some((0.15, 0.1)), (true, true));
        assert!(!defending.on);
        // Another clip in its place ends it.
        let mut defending = Defending::playing(true);
        assert_eq!(defending.step((0.1, false), None, (true, true)), Next::Ends);
    }

    #[test]
    fn hero_shift_defence_is_blocked_while_mounted_or_mounting_and_allowed_while_approaching() {
        let horse = Entity::from_raw_u32(99).unwrap();
        let blocked = [
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
            crate::riding::Seat::Mounting { horse, left: 0.5 },
            crate::riding::Seat::Dismounting { left: 0.5 },
        ];
        for seat in blocked {
            let (mut app, hero, player) = standing(154.0);
            app.world_mut().entity_mut(hero).insert(seat);
            frame(&mut app, true);
            frame(&mut app, true);
            assert!(app.world().get::<Defending>(hero).is_none());
            assert!(
                app.world()
                    .get::<AnimationTransitions>(player)
                    .unwrap()
                    .get_main_animation()
                    .is_none()
            );
        }
        // Still on foot while approaching a horse: Shift defence remains allowed.
        let (mut app, hero, player) = standing(154.0);
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::riding::Seat::Approaching {
                horse,
                point: Vec3::X * 50.0,
                heading: Vec3::X,
                tries: 0,
            });
        frame(&mut app, true);
        frame(&mut app, true);
        assert!(app.world().get::<Defending>(hero).unwrap().plays());
        assert_eq!(
            app.world()
                .get::<AnimationTransitions>(player)
                .unwrap()
                .get_main_animation(),
            Some(AnimationNodeIndex::new(5))
        );
    }

    #[test]
    fn defend_scales_clip_speed_by_motions_factors() {
        // `0x413610` (#6764): defending clip speed is `GameSpeed * rate * factor`.
        let node = AnimationNodeIndex::new(5);
        let (mut app, _hero, player) = standing(154.0);
        let clip_id = app
            .world()
            .resource::<Clips>()
            .defend
            .as_ref()
            .unwrap()
            .1
            .id();
        let mut factors = crate::motions::Factors::default();
        factors.insert_for_test(clip_id, 1.5);
        app.insert_resource(factors);
        frame(&mut app, true);
        frame(&mut app, true);
        let speed = app
            .world()
            .get::<AnimationPlayer>(player)
            .unwrap()
            .animation(node)
            .unwrap()
            .speed();
        assert!(
            (speed - 1.25 * 1.54 * 1.5).abs() < 1e-4,
            "expected {}, got {speed}",
            1.25 * 1.54 * 1.5
        );
    }
}
