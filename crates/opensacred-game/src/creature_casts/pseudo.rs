//! The pseudo-spells of what a creature makes of its own (docs/re/ai.md, "The creatures'
//! spells"): the flowers' leap ([`leap`], [`flower_reach`], #2231), the lich's and the animated
//! conjurer's traps ([`trap`], #2731), the spit ([`spit`]), the medium spider's shot
//! ([`spider_shot`], [`ShotHeld`], #2067) and the dragons' breath of fire ([`dragon_fire`]).

use super::*;

/// How far a flower leaps at most, the eiterblume's and the spinneling's panther's leap
/// (`0x509F0F`): its reach at the creature's level of the art, by the art's record where the
/// tables hold it.
pub(super) fn flower_reach(
    arts: Option<&crate::arts::HeroArts>,
    rules: &crate::fight::Rules,
    (level, rank): (u32, Option<&crate::fight::Ranked>),
) -> u32 {
    let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
    let level = rules.0.creature_spell_level(level, rank);
    arts.and_then(|arts| {
        arts.tables
            .weapon_arts
            .iter()
            .find(|art| art.id == casts::FLOWER_LEAP)
    })
    .map_or(400 + 50 * level, |record| {
        opensacred_rules::arts::panther_reach(record, level)
    })
}

/// The flowers' panther's leap as its cast acts ([`casts::FLOWER_LEAP`]): the creature's leap
/// to its target's place, where it may stand.
pub(super) fn leap(acts: &mut Acts, caster: &Caster) {
    let Acts {
        commands,
        places,
        heights,
        sounds,
        animations,
        rules,
        ..
    } = acts;
    let Caster {
        entity,
        cast,
        at,
        mind,
        way,
        rank,
        clip,
        arts,
        ..
    } = *caster;
    // The flowers' panther's leap (`0x506770` at `0x507DC9`; #2231): to the target's
    // place, held to its reach at the creature's level of the art, where it may stand,
    // three times as high as the hero's, in half its clip's time at its rate by the
    // reach (#3160); its sound.
    let here = at.translation;
    let toward = places
        .get(cast.target)
        .map_or(cast.point, GlobalTransform::translation);
    let reach = flower_reach(arts, rules, (mind.level, rank));
    let [x, z] =
        opensacred_rules::arts::panther_point(here.xz().into(), toward.xz().into(), reach, false);
    let to = Vec3::new(x, here.y, z);
    if !heights.walkable_on(crate::paths::cell_of(to.x, to.z), way.level) {
        debug!("creature_casts: {entity} may not stand at its leap's point");
        return;
    }
    let seconds = clip.and_then(|clip| clip.length(animations)).unwrap_or(1.0)
        / opensacred_rules::arts::panther_rate(reach);
    let distance = (to - here).xz().length();
    commands.entity(entity).insert(crate::making::Leap {
        from: here,
        to,
        time: seconds * opensacred_rules::arts::PANTHER_FLIGHT,
        flown: 0.0,
        peak: opensacred_rules::arts::jump_height(distance, 0.5) * casts::FLOWER_LEAP_HIGHER,
        stops: opensacred_rules::arts::flight_stops(mind.thinks.creature),
    });
    sounds.write(crate::sfx::Play {
        sound: crate::sfx::Of::Id(casts::FLOWER_LEAP_SOUND),
        at: Some(entity),
        rate: (0.5, crate::sfx::Roll::None),
    });
    info!("creature_casts: {entity} leaps {distance:.0} to {to}");
}

/// A lich's or an animated conjurer's trap thrown as its cast acts ([`casts::throws_trap`]).
pub(super) fn trap(acts: &mut Acts, caster: &Caster) {
    let Acts {
        commands,
        children,
        bones,
        worn,
        rules,
        ..
    } = acts;
    let Caster {
        entity,
        cast,
        at,
        mind,
        way,
        rank,
        combat,
        arms,
        ..
    } = *caster;
    // The lich's venom or the animated conjurer's explosive charge (#2731): its ball from
    // its right hand (the bone 2, `0x5A55B2`) to the hero's place at the order, at the
    // creature's level of a spell, its strikes through its spells' factor (`0x5ABD80`).
    let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
    let level = rules.0.creature_spell_level(mind.level, rank);
    let factor = rules.0.creature_spell_damage(level);
    let multipliers = combat
        .map_or([1.0; 4], |combat| combat.spells)
        .map(|multiplier| scaled(multiplier, factor));
    let from = crate::making::bone(entity, &[BALL_HAND], children, (bones, worn))
        .unwrap_or(at.translation + Vec3::Y * crate::bolts::HEIGHT);
    // Its strikes' factor by its skills and its third attribute, with no points spent
    // (`0x5AC6E9`).
    let skills = arms.map(|arms| arms.skills(mind.level)).unwrap_or_default();
    let trap = rules.0.trap_factor(
        &skills,
        (combat.map_or(0.0, |combat| combat.attributes[2]), 0),
    );
    crate::spells::throw_trap(
        commands,
        entity,
        (cast.spell, level),
        (multipliers, trap),
        (from, cast.point, way.level),
    );
    info!(
        "creature_casts: {entity} throws the trap {} at {}",
        cast.spell, cast.point
    );
}

/// The spit of a giant spider, a crab queen or a flower sent as its cast acts
/// ([`casts::SPIT`]).
pub(super) fn spit(acts: &mut Acts, caster: &Caster) {
    let Acts { spat, .. } = acts;
    let Caster { entity, cast, .. } = *caster;
    // The giant spider's and the crab queen's spit (`0x4E5A2A`; `spits`), and the flowers',
    // which their own mark's decision sends the same way (#2226).
    spat.write(crate::spits::Spat {
        spitter: entity,
        target: cast.target,
    });
}

/// A medium spider's shot as its cast acts ([`casts::SPIDER_SHOT`]).
pub(super) fn spider_shot(acts: &mut Acts, caster: &Caster) {
    let Acts {
        commands,
        places,
        sounds,
        dice,
        launches,
        ..
    } = acts;
    let Caster {
        entity, cast, at, ..
    } = *caster;
    // The spider's shot (`0x4E369E`): the railgun's bolt from it toward its target, its
    // own strike (no record), and its sound in four cases of five.
    let here = at.translation;
    let toward = places
        .get(cast.target)
        .map_or(cast.point, GlobalTransform::translation);
    let direction = (toward - here)
        .xz()
        .try_normalize()
        .unwrap_or_else(|| (at.rotation * Vec3::X).xz().normalize_or(Vec2::X));
    // The medium spider's shot plays its own footsteps sound below, not Seraphim's
    // `SERA_PLASMASHOT` (`0x4DDE12`, `0x4E3513`).
    let mut course = crate::bolts::Course::of(opensacred_rules::arts::Bolt::Railgun);
    course.sounds.start = None;
    launches.write(crate::bolts::Launch {
        shooter: entity,
        direction,
        course,
        damages: [0.0; 4],
        wait: 0.0,
    });
    if let Some(sound) = casts::spider_shot_sound(dice.0.below(5)) {
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(sound),
            at: Some(entity),
            rate: (0.5, crate::sfx::Roll::None),
        });
    }
    info!("creature_casts: {entity} shoots a railgun's bolt at {toward}");
    commands.entity(entity).insert(ShotHeld::default());
}

/// A dragon's breath of fire as its cast acts ([`casts::DRAGON_FIRE`]).
pub(super) fn dragon_fire(acts: &mut Acts, caster: &Caster) {
    let Acts {
        commands, sounds, ..
    } = acts;
    let Caster {
        entity, at, mind, ..
    } = *caster;
    // The dragon's breath of fire (`0x4E3B30`) at its head, of its type's variant.
    let variant = opensacred_rules::particles::dragon_fire_variant(mind.creature);
    crate::dragon_fires::breathe(commands, sounds, (entity, at.translation), variant);
    info!("creature_casts: {entity} breathes fire");
}

/// A medium spider's shot that holds it in its attack (`npcs`' `hold_shots`, #3697): until a world
/// tick at which its standing clip's loop has less than 0.05 left
/// (`opensacred_rules::casts::shot_ends`), then the ticks after it that are left.
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub(crate) struct ShotHeld(pub(crate) Option<u8>);

impl bevy::ecs::entity::MapEntities for ShotHeld {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A medium spider's shot that holds it, which a save keeps (#3766).
impl crate::doings::Saves for ShotHeld {
    type Saved = ShotHeld;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A damage times a factor, a float as the strikes' damages are.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a spell's damage, far within the floats' range"
)]
pub(crate) fn scaled(damage: f32, factor: f64) -> f32 {
    (f64::from(damage) * factor) as f32
}
