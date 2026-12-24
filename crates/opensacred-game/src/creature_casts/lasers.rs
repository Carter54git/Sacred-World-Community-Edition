//! The big demons' eye lasers (docs/re/arts.md, "The creatures' own spells"; #2123): two beams
//! from their eyes ([`EYES`]) to the target, which land the demon's strike where either's line
//! reaches it ([`lasers_reach`], [`eye_lasers`]).

use super::*;

/// A big demon's eyes' bones, whence its lasers leave (`0x527392`, `0x52741C`), and their height
/// over its feet in the models' frame on a model without them (**estimate**).
pub(super) const EYES: [&[&str]; 2] = [&["Left_EyeBone_FX"], &["Right_EyeBone_FX"]];
pub(super) const EYES_HIGH: f32 = 165.0;

/// Whether a big demon's lasers from its eyes at `eyes` reach the target's place `to`: either
/// beam's line, each tested from its own eye in the cells that `passes` takes (`0x527392`,
/// `0x604030`).
pub(super) fn lasers_reach(
    eyes: impl IntoIterator<Item = Vec3>,
    to: Vec3,
    passes: impl Fn(crate::paths::Cell) -> bool,
) -> bool {
    eyes.into_iter()
        .any(|eye| crate::paths::laser_reaches(eye, to, &passes))
}

/// A big demon's eye lasers at the target's place as its cast acts.
pub(super) fn eye_lasers(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands,
        children,
        bones,
        worn,
        heights,
        hits,
        ..
    } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        damages,
        here,
        target,
        ..
    } = *spelled;
    // Its two beams to the target's place, which land the demon's own strike where
    // either's line reaches it (`0x527392`, `0x604030`, #2123).
    let Some(place) = target else {
        return;
    };
    let eyes =
        EYES.map(|eye| crate::making::bone(entity, eye, children, (bones, worn)).unwrap_or(here));
    let reaches = lasers_reach(eyes, place, |cell| heights.passes(cell, way.level));
    // A laser beam from each eye to the target's neck (`beams`, #2119).
    for eye in EYES {
        crate::beams::lay(
            commands,
            (
                crate::beams::End::Bone(entity, eye, EYES_HIGH),
                crate::beams::End::neck(cast.target),
            ),
            opensacred_rules::particles::LASER_BEAM,
        );
    }
    if reaches {
        hits.write(crate::fight::Hit {
            attacker: entity,
            target: cast.target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some(damages),
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: true,
            object: false,
            weapon: None,
        });
        // Its impact at the target, the object 909 (`0x7A68A0`, #3152).
        let on = cast.target;
        commands.queue(move |world: &mut World| {
            world.write_message(crate::laser_impacts::Impact { on });
        });
    }
}
