//! The creatures that a strike turns on its attacker ([`turn_on_attackers`]): the event 5's
//! handler's tail (`0x535A72`–`0x535C45`; docs/re/ai.md, "Foes among the creatures"), and an
//! archer's shot that a strike of a mark's bit `0x80` turns (docs/re/fight.md, "The shots'
//! chain").

use super::*;

/// The mark's bit of an attacker whose strike turns a creature that plays its own strike or
/// shot (`0x535AC6`–`0x535B36`): no hero's.
const TURNS_STRIKERS: u16 = 0x80;

/// Turns each creature struck by an attacker it is hostile to on that attacker, where it is hostile
/// to the hero or the hero's follower, no horse ridden and alive (the event 5's handler's tail,
/// `0x535A72`–`0x535C45`; docs/re/ai.md, "Foes among the creatures", #3470, #3590): it takes the
/// flags' bit 0 (`minds::Mind::struck`), hostile to its attacker or not, the sides that either
/// has turned over turning the answer (`minds::Mind::hates`), and the hero no foe of her own
/// follower; and, hostile to it, the AI's state 4 or 8 against it, unless it is held or in a
/// throw's flight (#3622), a script's order waits for it, it makes a weapon art, or its own
/// strike or shot plays and the attacker's mark has no bit `0x80`. A cast, a script's wait, its
/// emergence or its talk with the hero, which hold its `+0x200` bit `0x10` (`0x534FB2`,
/// `minds::Mind::deaf`), spare it the bit and the turn alike. A shot that such an attacker
/// breaks into turns at it, its chain raised (`minds::Mind::struck_mid_shot`). A Fetzer that it
/// turns so from another state while it chooses takes its phase, `0x21B` by a roll of 0 of 3,
/// else `0x217` (`0x535C4B`–`0x535C78`, #3499); one that fights already keeps its choosing. One
/// turned from another state stands the ticks of the hit's entry ([`hit_entry`],
/// `minds::Mind::enters`), as the hit's tick runs after its fight. One turned aloft in its swoop is
/// marked for the fall that its blow's damage may make ([`super::TurnedAloft`]). A changeling's
/// animal is turned on none: it strikes nothing (`spells::StandsIn`; docs/decisions/arts.md,
/// "Changeling a stand-in for its creature").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn turn_on_attackers(
    mut commands: Commands,
    mut hits: MessageReader<crate::fight::Hit>,
    mut rolls: ResMut<Minds>,
    heroes: Query<Option<&crate::fight::Holding>, With<Body>>,
    mut minds: Query<
        (
            &mut Mind,
            (
                Has<crate::creature_casts::Casting>,
                Has<crate::creature_arts::Ordered>,
                Option<&crate::creature_arts::Makes>,
                Option<&crate::npcs::ScriptQueue>,
            ),
            Option<&mut crate::npcs::Strikes>,
            Option<&crate::followers::Follower>,
            (
                Option<&crate::making::Knocked>,
                Has<crate::backbreaker::Flung>,
                Has<crate::npcs::ShotEnded>,
                Option<&super::TurnedAloft>,
            ),
        ),
        (
            Without<crate::npcs::Dies>,
            Without<crate::riding::Ridden>,
            Without<crate::carried::Carried>,
            Without<crate::spells::Changeling>,
        ),
    >,
) {
    for hit in hits.read() {
        if hit.attacker == hit.target {
            continue;
        }
        let by_hero = heroes.contains(hit.attacker);
        let gun = heroes
            .get(hit.attacker)
            .is_ok_and(|holding| holding.is_some_and(|holding| holding.0.gun));
        let attacker = if by_hero {
            None
        } else {
            match minds.get(hit.attacker) {
                Ok((mind, ..)) => Some((mind.thinks.clone(), mind.mark())),
                Err(_) => continue,
            }
        };
        let Ok((
            mut mind,
            (casting, ordered, makes, queue),
            mut strikes,
            follower,
            (knocked, flung, shot_ended, aloft),
        )) = minds.get_mut(hit.target)
        else {
            continue;
        };
        // A holder of its `+0x200` bit `0x10` is spared the tail: the handler returns at its test
        // (`0x534FB2`; docs/re/fight.md, "A strike at a holder of the bit `0x10`").
        if casting
            || makes.is_some_and(crate::creature_arts::Makes::bars_walks)
            || mind.thinks.deaf()
        {
            continue;
        }
        // The hero's follower (`+0x251` the local player).
        let follows_hero = follower.is_some_and(|follower| heroes.contains(follower.master));
        if !mind.hostile() && !follows_hero {
            continue;
        }
        // The hero's own blows turn none but one hostile to the hero, her follower not.
        let hates = attacker
            .as_ref()
            .map_or(mind.hostile(), |(other, _)| mind.thinks.hates(other));
        if !hates {
            mind.thinks.struck();
            continue;
        }
        let busy = ordered || makes.is_some() || queue.is_some_and(|queue| !queue.is_empty());
        let breaks = attacker
            .as_ref()
            .is_some_and(|(_, mark)| mark & TURNS_STRIKERS != 0);
        let foe = (!by_hero).then_some(hit.attacker);
        // One standing after its shot is dormant, in the AI's state 0, as one not fighting.
        let calm = !mind.thinks.fighting() || mind.thinks.after_shot();
        // In a throw's flight: the Dwarf's 1083's or the backbreaker's (`+0x14` bit `0x100000`).
        let flying = flung || knocked.is_some_and(|knock| knock.throw.is_some());
        let striking = strikes.is_some();
        let turns = mind.turns_on(foe, busy, striking && !breaks, flying);
        // Turned aloft in its swoop, its blow's damage may fell it ([`super::swoop_falls`]).
        if turns && mind.swooping() {
            commands
                .entity(hit.target)
                .insert(super::TurnedAloft(hit.attacker));
        } else if aloft.is_some_and(|aloft| aloft.0 == hit.attacker) {
            commands.entity(hit.target).remove::<super::TurnedAloft>();
        }
        if turns {
            debug!(
                "ai: {} turns on {}, which struck it",
                hit.target, hit.attacker
            );
            // Its shot plays on, turned at its attacker, and the decision it is sent to raises its
            // chain (`0x4DC51A`–`0x4DC577`; docs/re/fight.md, "The shots' chain").
            if let Some(strikes) = strikes.as_deref_mut().filter(|strikes| strikes.is_shot())
                && breaks
            {
                strikes.retarget(hit.attacker);
                if mind.struck_mid_shot() {
                    debug!(
                        "ai: {} is struck in mid-shot, its chain {}",
                        hit.target,
                        mind.chain()
                    );
                }
            }
            if calm {
                mind.enters(hit_entry(hit, gun), false);
            }
            // Its wait after its shot over, it decides at its next update.
            if shot_ended {
                commands
                    .entity(hit.target)
                    .remove::<crate::npcs::ShotEnded>();
            }
            if calm && mind.mark() == opensacred_rules::casts::FETZER_CHOOSES {
                let roll = rolls.rng.below(3);
                mind.fetzer_struck(roll);
                debug!(
                    "ai: {} is struck and takes its phase {:#x}",
                    hit.target,
                    mind.mark()
                );
            }
        }
    }
}
