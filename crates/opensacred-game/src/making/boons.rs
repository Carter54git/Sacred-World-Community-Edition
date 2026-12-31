//! The boons once they play ([`boon`]: the boons, the frenzy, the bolts, the glance, the wards
//! and the forms; docs/re/arts.md, "The special weapon arts"), a function that [`make`] calls
//! by the art's style.

use super::*;

/// Alpha fade duration (`255 / 800 = 0.31875 s`) of Dark Elf object 864 past the boon's seconds,
/// during which `DELF_ADRENALIN_LOOP` continues looping (`0x7946A0`, `0x761A20`, `0x794CE0`).
const ADRENALINE_FADE: f32 = 255.0 / 800.0;

/// A boon, the frenzy, the bolts, the glance, a ward or a form: its effects on the hero at its
/// point, and its regeneration (`0x506770`).
pub(super) fn boon(around: &mut Around, parts: &mut Parts, act: &mut Act) {
    let end = parts.end();
    let due = act.due();
    let Around {
        commands,
        speed,
        rules,
        factors,
        graphs,
        creatures,
        points,
        ..
    } = around;
    let Parts {
        hero,
        making,
        combat,
        flight_times,
        clips,
        ref mut transform,
        ref mut player,
        ref mut transitions,
        ref mut arts,
        ..
    } = *parts;
    let Act {
        done,
        finished,
        ref mut playing,
        ..
    } = *act;
    // Its effects on the hero at its point (`0x506770`), and its regeneration; its
    // act, after which it plays on (docs/re/arts.md, "Which arts end at their act").
    if playing.struck == 0
        && playing
            .points
            .first()
            .is_some_and(|&point| due(point, done))
    {
        playing.struck = 1;
        playing.act();
        for &id in crate::art_sounds::objects(making.art).1 {
            points.write(crate::sfx::PlayAt {
                sound: crate::sfx::Of::Id(id),
                point: transform.translation,
                rate: (0.5, crate::sfx::Roll::None),
                factor: 1.0,
            });
        }
        let boon = arts
            .tables
            .weapon_arts
            .iter()
            .find(|a| a.id == making.art)
            .and_then(|record| {
                // The Gladiator's 1016 by his skill 2 and his `a0`.
                let glance = rules.glance_factor(
                    &arts.skills,
                    combat.map_or(0.0, |combat| combat.attributes[0]),
                );
                boon_of(arts, record, playing.level, (glance, flight_times))
            });
        // The Daemon's 1094 cuts its clip as it gives its effects.
        let ends = boon.as_ref().is_some_and(|boon| boon.ends);
        let bearer = bearer(
            launch(arts, making.art),
            making.art,
            (hero, playing.target),
            creatures.contains(playing.target),
        );
        if let Some(boon) = boon {
            info!("making: {} gives {bearer} {:?}", making.art, boon.effects);
            // The soulcatcher's object 869 hangs at him for its effect's time,
            // looping `DELF_SOULCATCHER_LOOP` from its start (`0x76AC5F`), its
            // twirls over his neck (`soulcatchers`).
            if let Some(&(_, seconds)) = boon
                .effects
                .iter()
                .find(|(effect, _)| effect.id == opensacred_rules::spells::BORNE)
            {
                commands.entity(hero).with_child((
                    crate::hums::Hum(SOULCATCHER_LOOP),
                    crate::spells::Fades(seconds),
                    crate::soulcatchers::Catcher,
                    Transform::default(),
                ));
            }
            // The Daemon's forms' object 1014 at her head for the form's time
            // (`0x51A47B`; `demon_forms`).
            if (1097..=1100).contains(&making.art)
                && let Some(&(_, seconds)) = boon.effects.first()
            {
                commands.spawn((
                    crate::demon_forms::Form {
                        bearer: hero,
                        art: making.art,
                        seconds,
                    },
                    DespawnOnExit(crate::game::AppState::InGame),
                ));
            }
            // The Dwarf's war cry's sign 1150 on him for the boon's seconds
            // (`0x51630A`; `war_cry_signs`), and its effects of half the second value
            // each on each of his followers, the sign on those within 500 (#3431).
            if making.art == arts::WAR_CRY
                && let Some(&(_, seconds)) = boon.effects.first()
            {
                crate::war_cry_signs::show(commands, hero, seconds);
                let effects = boon.effects.clone();
                let at = transform.translation;
                commands.queue(move |world: &mut World| {
                    crate::war_cry_signs::share(world, (hero, at), &effects);
                });
            }
            // The Seraphim's energy bolts' two objects 844 at her hands for the
            // effect's seconds (`0x504B96`, `0x504C4F`; `sera_sights`).
            if making.art == 1019
                && let Some(&(_, seconds)) = boon.effects.first()
            {
                crate::sera_sights::bolts(commands, hero, seconds);
            }
            // The heroic courage's and the dagger stare's object 842 at their
            // bearer for their effects' seconds, made with them (`0x500030`,
            // `0x5002B5`; `glad_rings`, #4074).
            if matches!(making.art, 1015 | 1016)
                && let Some(&(_, seconds)) = boon.effects.first()
            {
                commands.spawn((
                    crate::glad_rings::Rings {
                        bearer,
                        art: making.art,
                        seconds,
                        kept: false,
                    },
                    DespawnOnExit(crate::game::AppState::InGame),
                ));
            }
            // The arrowproof's object 883 and the spellproof's 870 about him for
            // their effects' seconds, made with them (`0x5085DE`, `0x50894B`;
            // `dark_wards`).
            if matches!(making.art, 1045 | 1046)
                && let Some(&(_, seconds)) = boon.effects.first()
            {
                commands.spawn((
                    crate::dark_wards::Ward {
                        bearer,
                        arrows: making.art == 1045,
                        seconds,
                    },
                    DespawnOnExit(crate::game::AppState::InGame),
                ));
            }
            // The testosterone's and the adrenaline's two objects 864 at his hands'
            // bones 21 and 22, made with their effects (`0x5080F0`, `0x5081CB`;
            // `0x508396`, `0x508471`), each living the effects' time (the event's
            // `+0x2C`), crackling red or yellow (`dark_sights`) and looping its sound.
            if ADRENALINE.contains(&making.art)
                && let Some(&(_, seconds)) = boon.effects.first()
            {
                for hand in ["Bip01 L Finger3", "Bip01 R Finger3"] {
                    commands.entity(hero).with_child((
                        crate::hums::Hum(ADRENALINE_LOOP),
                        crate::spells::Fades(seconds + ADRENALINE_FADE),
                        Transform::default(),
                    ));
                    commands.spawn(crate::dark_sights::sight(crate::dark_sights::Sight {
                        bearer: hero,
                        kind: DarkSightKind::Crackle {
                            red: making.art == ADRENALINE[0],
                        },
                        seconds,
                        bone: Some(hand),
                        follows: true,
                    }));
                }
            }
            // The frenzy's object 1019 at him, made with its effect 47 (`0x5160AA`),
            // for the effect's time (its event's `+0x30`) and a second's fades.
            if making.art == FRENZY
                && let Some(&(effect, seconds)) = boon
                    .effects
                    .iter()
                    .find(|(effect, _)| effect.id == FRENZY_EFFECT)
            {
                // Its ribbons over his head (`dwarf_berserks`).
                let whole = f32::from(i16::try_from(effect.whole).unwrap_or(i16::MAX));
                crate::dwarf_berserks::show(commands, hero, seconds, whole);
                commands.entity(hero).with_child((
                    crate::hums::Hum(FRENZY_LOOP),
                    crate::spells::Fades(seconds + 1.0),
                    Transform::default(),
                ));
            }
            commands
                .entity(bearer)
                .entry::<crate::effects::Effects>()
                .or_default()
                .and_modify(move |mut effects| {
                    effects.take_off(&boon.replaces);
                    for (effect, seconds) in boon.effects {
                        effects.add(effect, seconds);
                    }
                });
        }
        arts.start(making.art);
        if ends {
            // The Daemon's 1094 cuts its clip at its point with her form's stance,
            // blended in over its blend at the rate 1.0, so 0.2 s (its second run's
            // `0x593320`; seen, #3907), and ends two ticks after
            // (`arts::stance_at_act`).
            if making.art == arts::FORM
                && let Some(node) = clips.soaring_stand()
            {
                let blend = arts::clip_blend(FORM_BLEND, 1.0);
                let factor = factors.of_node(Some(&**graphs), clips.graph(), node);
                transitions
                    .play(player, node, Duration::from_secs_f32(blend))
                    .repeat()
                    .set_speed(speed.0 * factor);
            }
            playing.stance = arts::stance_at_act(making.art).or(Some(0));
        }
    }
    if finished {
        end(commands);
    }
}

/// Who takes the effects and the sights of the boon `art`, of the launch type `launch`, that
/// `hero` makes on `target`: a creature (`on_creature`) that an art of the launch type 2 is made
/// on, his friend (`0x5490B0`; 1015's target, the wards' objects at it; #3124), else the hero; the
/// Daemon's forms change their maker's form whatever creature they are made on, as no other hero
/// is there to take it (`0x51A3D8`).
pub(super) fn bearer(
    launch: Option<u8>,
    art: u16,
    (hero, target): (Entity, Entity),
    on_creature: bool,
) -> Entity {
    if launch == Some(2) && !arts::forms(art) && on_creature {
        target
    } else {
        hero
    }
}
