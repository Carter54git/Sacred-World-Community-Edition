//! The sets' boons that act as spells: set 43's kept rings ([`set_boon`], [`RingsKept`], [`boon`]),
//! set 61's fireballs ([`set_fireballs`]), set 64's bolts ([`set_bolts`]) and set 32's mana spring
//! ([`set_spring`], [`SpringKept`]) (docs/re/sets.md, "Set 43's 1015", "The blows' fireball and
//! bolts", "Set 32's spring").

use super::*;

/// The hero under whom set 43's boon keeps 1015's rings ([`set_boon`]); not saved, so that a load
/// makes them again.
#[derive(Component)]
pub(super) struct RingsKept;

/// Set 43 at six pieces keeps the Gladiator's 1015's bonus to `A`'s and `D`'s multipliers for as
/// long as he wears them (`+0x148` bit `0x20000`; `0x57B010`–`0x57B085`, `0x586EC5`;
/// docs/re/sets.md, "Set 43's 1015"): an effect 40 keyed by 1015 whose value is the bonus at his
/// level of the art in play (`opensacred_rules::set_bonuses::kept_boon`), held and kept to that
/// level at every frame; 1015's rings under him while it holds (`glad_rings::keep`), made again
/// after a load ([`RingsKept`]); taking a piece off ends both.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn set_boon(
    mut commands: Commands,
    (arts, experience): (Option<Res<crate::arts::HeroArts>>, Res<fight::Experience>),
    mut heroes: Query<
        (
            Entity,
            &fight::Holding,
            Option<&mut Effects>,
            Has<RingsKept>,
        ),
        With<Body>,
    >,
) {
    use opensacred_rules::fight::effects::KEPT;
    use opensacred_rules::set_bonuses::{KEPT_ART, KEPT_HELD, keeps_boon, kept_boon};
    let Some(arts) = arts else {
        return;
    };
    for (entity, holding, mut effects, ringed) in &mut heroes {
        if !keeps_boon(arts.kind, holding.0.sets.flags) {
            if let Some(effects) = effects.as_deref_mut()
                && effects.holds_keyed(KEPT, KEPT_ART)
            {
                info!("spells: set 43's boon ends with a piece taken off");
                effects.remove_last(KEPT, KEPT_ART);
            }
            if ringed {
                commands.entity(entity).remove::<RingsKept>();
            }
            continue;
        }
        if !ringed {
            crate::glad_rings::keep(&mut commands, entity);
            commands.entity(entity).insert(RingsKept);
        }
        let Some(record) = arts
            .tables
            .weapon_arts
            .iter()
            .find(|record| u32::from(record.id) == KEPT_ART)
        else {
            continue;
        };
        let level = u16::try_from(KEPT_ART).ok().and_then(|art| {
            arts.arts.level_in_play(
                art,
                opensacred_rules::arts::Creature {
                    kind: arts.kind,
                    level: experience.level,
                    player: true,
                },
            )
        });
        let value = kept_boon(record, level);
        match effects.as_deref_mut() {
            Some(effects) => {
                if !effects.keep_last(KEPT, KEPT_ART, value, KEPT_HELD) {
                    info!("spells: set 43 keeps the Gladiator's 1015 at {value}");
                    effects.add(boon(value), KEPT_HELD);
                }
            }
            None => {
                let mut given = Effects::default();
                given.add(boon(value), KEPT_HELD);
                commands.entity(entity).insert(given);
            }
        }
    }
}

/// Set 61's fireballs (`0x53533D`–`0x535555`; docs/re/sets.md, "The blows' fireball and bolts"):
/// on [`Stats::blows_chance`](opensacred_rules::set_bonuses::Stats::blows_chance) of 100 blows of
/// the hero's that their struck one lives through ([`fight::SetBlow`]), a fireball of the spell 5
/// from his hand at it, at the level that the struck one's gives
/// ([`opensacred_rules::set_bonuses::blows_level`]) and by the struck one's spells' damage
/// multipliers.
pub(super) fn set_fireballs(
    mut blows: MessageReader<fight::SetBlow>,
    (heroes, places): (
        Query<(&fight::Holding, &GlobalTransform)>,
        Query<&GlobalTransform>,
    ),
    (arts, mut dice): (Option<Res<crate::arts::HeroArts>>, ResMut<Dice>),
    mut launches: MessageWriter<crate::bolts::Launch>,
) {
    use opensacred_rules::set_bonuses::{FIREBALLS, blows_level};
    for blow in blows.read() {
        let Ok((holding, at)) = heroes.get(blow.attacker) else {
            continue;
        };
        let sets = &holding.0.sets;
        if sets.flags & FIREBALLS == 0 || !sets.fireball_on_blow(dice.0.below(100)) {
            continue;
        }
        let Some(record) = arts
            .as_ref()
            .and_then(|arts| arts.tables.spells.iter().find(|s| s.id == FIREBALL))
        else {
            continue;
        };
        let level = blows_level(blow.level);
        let damages = bolt_damages(record, i32::try_from(level).unwrap_or(1), blow.multipliers);
        let here = at.translation();
        let toward = places
            .get(blow.target)
            .map_or(here, GlobalTransform::translation);
        let direction = (toward - here)
            .xz()
            .try_normalize()
            .unwrap_or_else(|| (at.rotation() * Vec3::X).xz().normalize_or(Vec2::X));
        info!(
            "spells: set 61's fireball at {} with {damages:?}",
            blow.target
        );
        launches.write(crate::bolts::Launch {
            shooter: blow.attacker,
            direction,
            course: crate::bolts::Course::fireball(level, true),
            damages,
            wait: 0.0,
        });
    }
}

/// Set 64's bolts (`0x535560`–`0x535883`; docs/re/sets.md, "The blows' fireball and bolts"): on
/// [`Stats::bolts_on_blow`](opensacred_rules::set_bonuses::Stats::bolts_on_blow), a roll of its
/// own after the fireball's, for a blow of the hero's that its struck one lives through
/// ([`fight::SetBlow`]), `2n + 1` bolts of the Daemon's 1103 from her right hand fanned at the
/// struck one as her 1103 fans them at its target ([`opensacred_rules::arts::fan`]), `n` its
/// count on each side at the level that the struck one's gives
/// ([`opensacred_rules::arts::daemon_ratio`], [`opensacred_rules::set_bonuses::blows_level`]),
/// each striking the first creature it finds with 1103's damages at that level. The original's
/// stay at the hand, and the strike of an effect's object, these bolts' own among them, makes
/// none, by which bolts that strike would make bolts without end (docs/decisions/arts.md, "Set
/// 64's bolts fly at the struck creature").
pub(super) fn set_bolts(
    mut blows: MessageReader<fight::SetBlow>,
    (heroes, places): (
        Query<(&fight::Holding, &GlobalTransform)>,
        Query<&GlobalTransform>,
    ),
    (arts, mut dice): (Option<Res<crate::arts::HeroArts>>, ResMut<Dice>),
    mut launches: MessageWriter<crate::bolts::Launch>,
) {
    use opensacred_rules::arts::{daemon_ratio, fan, fan_magic, ring_poison};
    use opensacred_rules::set_bonuses::{BOLTS, BOLTS_ART, blows_level};
    for blow in blows.read() {
        let Ok((holding, at)) = heroes.get(blow.attacker) else {
            continue;
        };
        let sets = &holding.0.sets;
        if blow.object || sets.flags & BOLTS == 0 || !sets.bolts_on_blow(dice.0.below(100)) {
            continue;
        }
        let Some(record) = arts
            .as_ref()
            .and_then(|arts| arts.tables.weapon_arts.iter().find(|a| a.id == BOLTS_ART))
        else {
            continue;
        };
        let level = blows_level(blow.level);
        let n = daemon_ratio(record, level);
        // `0x4D22E0` answers 1.0 for every creature (including the Daemon); `0x4D22B0` answers
        // the struck creature's weapon magic multiplier when it is a type-9 Daemon, else 1.0.
        let physical = ring_poison(record, level, 1.0);
        let magic = fan_magic(record, level, blow.daemon_magic);
        // The line to the struck one with its height, the bolts' directions brought to the
        // ground, as 1103's (`0x51AF2B`); along the hero's facing where it stands on her place.
        let here = at.translation();
        let line = places
            .get(blow.target)
            .map(|to| to.translation() - here)
            .ok()
            .filter(|line| line.xz() != Vec2::ZERO)
            .unwrap_or_else(|| {
                let facing = (at.rotation() * Vec3::X).xz().normalize_or(Vec2::X);
                Vec3::new(facing.x, 0.0, facing.y)
            });
        let ground = line.xz().normalize_or(Vec2::X);
        let directions = fan(crate::iso::in_flight_3d(line), n);
        info!(
            "spells: set 64's {} bolts at {} of {magic} magic",
            directions.len(),
            blow.target
        );
        for direction in directions {
            launches.write(crate::bolts::Launch {
                shooter: blow.attacker,
                direction: crate::iso::flight(direction).xz().normalize_or(ground),
                course: crate::bolts::Course::emperor(),
                damages: [physical, 0.0, magic, 0.0],
                wait: 0.0,
            });
        }
    }
}

/// Set 43's kept boon of the value `value` ([`set_boon`]).
pub(super) fn boon(value: f32) -> Effect {
    Effect {
        art: opensacred_rules::set_bonuses::KEPT_ART,
        ..Effect::new(opensacred_rules::fight::effects::KEPT, value)
    }
}

/// The hero whose set 32 keeps his spring going, its sight shown about him and its loop the
/// entity at him that holds it ([`set_spring`]).
#[derive(Component)]
pub(super) struct SpringKept(Entity);

/// Set 32 at seven pieces keeps its Mage's mana spring going for as long as he wears them
/// (`+0x1FC` bit 8; `0x57AF1E`, `0x586EAF`; docs/re/sets.md, "Set 32's spring", #3634): as the set
/// is whole, the spring's sight 835 about him with its loop ([`object_sound`]) and, where he holds
/// no marker, the marker 40 and the
/// spring's effect 11 at his level of the spell 31 in play, both keyed by it, or, where a spring
/// cast before the set was whole runs, that spring kept going instead, one spring at a time
/// (docs/decisions/arts.md, "Set 32's spring not doubled by a cast's", #3723); then, at every
/// frame, the marker held at a second and the spring's effect 11 at 10 s; taking a piece off ends
/// the sight, its loop, the marker and the spring at once. The spring's cast is refused meanwhile, as
/// effects keyed by it hold (`making::may_make`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn set_spring(
    mut commands: Commands,
    (arts, experience): (Option<Res<crate::arts::HeroArts>>, Res<fight::Experience>),
    mut heroes: Query<
        (
            Entity,
            &fight::Holding,
            Option<&mut Effects>,
            Option<&SpringKept>,
        ),
        With<Body>,
    >,
) {
    use opensacred_rules::set_bonuses::{
        SPRING as KEY, SPRING_HELD, SPRING_MARK, SPRING_MARK_HELD, keeps_spring,
    };
    let Some(arts) = arts else {
        return;
    };
    for (entity, holding, effects, kept) in &mut heroes {
        let keeps = keeps_spring(arts.kind, holding.0.sets.creature_flags);
        let mut effects = effects;
        let marked = effects
            .as_deref()
            .is_some_and(|effects| effects.holds_keyed(SPRING_MARK, KEY));
        if keeps && kept.is_none() {
            // The sight's loop for as long as the set is whole, as a cast's for its time.
            let mut hum = commands.spawn((ChildOf(entity), Transform::default()));
            if let Some((sound, true)) = object_sound(SPRING) {
                hum.insert(crate::hums::Hum(sound));
            }
            let hum = hum.id();
            commands.entity(entity).insert(SpringKept(hum));
            crate::shields::show(
                &mut commands,
                crate::shields::Kind::Regen(Regen::Mana),
                entity,
                f32::MAX,
            );
            if marked {
                continue;
            }
            // Both `0x58370E`–`0x58373F` and `0x58703D`–`0x58705E` clamp `0x580A10(31)` to
            // `1..=100`, giving an unlearnt Mage level 1 (docs/re/sets.md, "Set 32's spring").
            let level = arts
                .arts
                .level_in_play(
                    SPRING,
                    opensacred_rules::arts::Creature {
                        kind: arts.kind,
                        level: experience.level,
                        player: true,
                    },
                )
                .unwrap_or(0)
                .clamp(1, 100);
            let spring = arts
                .tables
                .spells
                .iter()
                .find(|s| s.id == SPRING)
                .map(|record| spells::effects(record, level))
                .unwrap_or_default()
                .into_iter()
                .filter(|(effect, _)| effect.id == 11);
            info!("spells: set 32 keeps the Mage's spring going at the level {level}");
            let mark = Effect {
                art: KEY,
                ..Effect::new(SPRING_MARK, 0.0)
            };
            let mut given = Effects::default();
            let to = match effects.as_deref_mut() {
                Some(effects) => effects,
                None => &mut given,
            };
            to.add(mark, SPRING_MARK_HELD);
            // A spring cast before the set is whole is kept going for it, where the original adds
            // the set's own beside it (#3723).
            if !to.hold_last(11, KEY, SPRING_HELD) {
                for (effect, _) in spring {
                    to.add(effect, SPRING_HELD);
                }
            }
            if effects.is_none() {
                commands.entity(entity).insert(given);
            }
        } else if keeps {
            if let Some(effects) = effects.as_deref_mut() {
                effects.hold_last(SPRING_MARK, KEY, SPRING_MARK_HELD);
                effects.hold_last(11, KEY, SPRING_HELD);
            }
        } else if kept.is_some() || marked {
            info!("spells: set 32's spring ends with a piece taken off");
            if let Some(&SpringKept(hum)) = kept {
                commands.entity(hum).try_despawn();
            }
            commands.entity(entity).remove::<SpringKept>();
            crate::shields::show(
                &mut commands,
                crate::shields::Kind::Regen(Regen::Mana),
                entity,
                0.0,
            );
            if let Some(effects) = effects.as_deref_mut()
                && marked
            {
                effects.remove_last(SPRING_MARK, KEY);
                effects.remove_last(11, KEY);
            }
        }
    }
}
