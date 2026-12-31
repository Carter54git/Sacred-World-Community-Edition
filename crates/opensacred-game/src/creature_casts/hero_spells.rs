//! The hero's spells as the creatures cast them (docs/re/ai.md, "The creatures' spells"), each
//! made as the hero's is (`spells`): the bolts ([`fireball`], [`fan`], [`bubble`]), the strikes
//! ([`lightning`], [`chain`], [`strikes_about`], [`meteors`]), the holds ([`hold`]), the heal, the
//! skins and the shield ([`heal`], [`skin`], [`holy_shield`]), the teleport, the fire spiral, the
//! purgatory and the thorns, and the dryad druid's thorns after its blink ([`DruidThorns`], #1883).

use super::*;

/// A fireball as a creature's cast acts: a bolt of fire toward its target's place.
pub(super) fn fireball(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { launches, .. } = acts;
    let Caster { entity, .. } = *caster;
    let Spelled {
        level,
        damages,
        direction,
        ..
    } = *spelled;
    launches.write(crate::bolts::Launch {
        shooter: entity,
        direction,
        course: crate::bolts::Course::fireball(level, false),
        damages,
        wait: 0.0,
    });
}

/// A whirlwind's or the ice splinters' fan of bolts along the line to the target as a
/// creature's cast acts.
pub(super) fn fan(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { launches, .. } = acts;
    let Caster {
        entity, cast, mind, ..
    } = *caster;
    let Spelled {
        record,
        level,
        damages,
        line,
        direction,
        ..
    } = *spelled;
    // The hero's fan (`0x524EA2`, `0x5258B5`), the whirlwind's knocking the hero back
    // at each strike as its own knock the creatures (`0x5AD135`, #2901).
    let course = if cast.spell == spells::WHIRLWIND {
        crate::bolts::Course {
            knocks: Some(spells::whirlwind_knocks(record, level, mind.level)),
            ..crate::bolts::Course::passing(spells::WHIRLWIND_COURSE, 4)
        }
    } else {
        crate::bolts::Course::passing(spells::SPLINTERS_COURSE, 5)
    };
    let distance = crate::spells::in_frame(line).length();
    for angle in spells::fan(cast.spell, spells::count(record, level), distance) {
        launches.write(crate::bolts::Launch {
            shooter: entity,
            direction: crate::spells::fanned(direction, angle),
            course,
            damages,
            wait: 0.0,
        });
    }
}

/// A lightning's strike on the target as a creature's cast acts, where the target has a place.
pub(super) fn lightning(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, hits, .. } = acts;
    let Caster { entity, cast, .. } = *caster;
    let Spelled {
        damages, target, ..
    } = *spelled;
    let Some(place) = target else {
        return;
    };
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
        object: true,
        weapon: None,
    });
    crate::lightning_strikes::strike(commands, cast.target, place, false);
}

/// The flesh to stone or the plant cage on the target as a creature's cast acts, unless one
/// holds it already or stone targets a big creature type (`0x52494F`, `0x426CB0`).
pub(super) fn hold(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands,
        held,
        target_minds,
        ..
    } = acts;
    let Caster {
        entity, cast, mind, ..
    } = *caster;
    let Spelled { record, level, .. } = *spelled;
    // The stone, or the plant cage about the hero (its objects 849, `0x52494F`): the
    // effect 15 keyed by its spell, refused on a hero held by it already, 3 s as a
    // creature casts it (`0x5B5CC8`).
    let Ok(effects) = held.get(cast.target) else {
        return;
    };
    if effects.is_some_and(|effects| effects.holds_any(&[cast.spell])) {
        return;
    }
    let target_big = if cast.target == entity {
        mind.big
    } else {
        target_minds.get(cast.target).is_ok_and(|target| target.big)
    };
    if cast.spell == spells::STONE && target_big {
        return;
    }
    let seconds = f32::from(u16::try_from(spells::holds(record, level, false)).unwrap_or(3));
    if cast.spell == spells::STONE {
        let effect = opensacred_rules::fight::Effect {
            id: opensacred_rules::fight::TIME,
            whole: 0,
            value: 0.0,
            art: u32::from(cast.spell),
            level: 0,
        };
        commands
            .entity(cast.target)
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| effects.add(effect, seconds));
        // The stone's sight and skin as long (822, `stones`); its effect 15 freezes
        // the hero (`hero_held`) or a creature that set 52 turned it onto
        // (`npc_time`) in what it does.
        crate::stones::stone(commands, cast.target, seconds);
    } else {
        // The cages about the hero (849, `plant_cages`), or about the creature that
        // set 52 turned them onto, which hold it as they have grown (#3166).
        let cages = spells::count(record, level);
        crate::plant_cages::cage(commands, cast.target, cages, (false, seconds));
    }
}

/// A creature's heal of its friend as its cast acts.
pub(super) fn heal(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands, healths, ..
    } = acts;
    let Caster { entity, cast, .. } = *caster;
    let Spelled { record, level, .. } = *spelled;
    // Its friend's health by the record's value 0 at its level (`0x5229EF`; no magic
    // lore for a creature, **hypothesis**).
    let health = spells::healing(record, level, 0.0);
    if let Ok(mut friend) = healths.get_mut(cast.target) {
        friend.current = friend.current.saturating_add(health).min(friend.most);
        info!(
            "creature_casts: {entity} heals {} by {health}, to {}",
            cast.target, friend.current
        );
        crate::healings::heal(commands, cast.target, false);
        crate::effects::heal_cures(commands, cast.target);
    }
}

/// A fire skin or a stone skin on the target as a creature's cast acts.
pub(super) fn skin(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster {
        entity,
        cast,
        way,
        combat,
        ..
    } = *caster;
    let Spelled {
        record,
        level,
        damages,
        ..
    } = *spelled;
    let rate = opensacred_rules::arts::cast_rate(
        combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast),
    );
    crate::spells::skin(
        commands,
        (record, level),
        (entity, cast.target, way.level),
        rate,
        damages,
    );
}

/// A creature's teleport along the line to its target as its cast acts.
pub(super) fn teleport(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands, heights, ..
    } = acts;
    let Caster {
        entity,
        way,
        combat,
        ..
    } = *caster;
    let Spelled {
        record,
        level,
        here,
        toward,
        ..
    } = *spelled;
    // Along the line to its target as far as the spell's value at its level, to the
    // last point where it may stand, as the hero's and a script's (`0x522742`).
    let rate = opensacred_rules::arts::cast_rate(
        combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| combat.cast),
    );
    crate::script_attacks::cast_teleport(
        commands,
        heights,
        entity,
        (here, toward, way.level),
        (spells::value(record, 0, level), rate),
    );
}

/// A fire spiral about its caster as a creature's cast acts.
pub(super) fn spiral(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster { entity, way, .. } = *caster;
    let Spelled {
        record,
        level,
        damages,
        here,
        ..
    } = *spelled;
    // Its flames about its place, striking its foes (`spells::spiral_flames`).
    crate::spells::spiral_flames(
        commands,
        false,
        (record, level),
        (entity, here, way.level),
        damages,
    );
}

/// A purgatory at the order's point as a creature's cast acts.
pub(super) fn purgatory(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        record,
        level,
        damages,
        ..
    } = *spelled;
    crate::spells::purgatory(
        commands,
        false,
        (record, level),
        (entity, way.level),
        cast.point,
        damages,
    );
}

/// The thorns about the target's place as a creature's cast acts.
pub(super) fn thorns(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts {
        commands,
        heights,
        dice,
        points,
        ..
    } = acts;
    let Caster { entity, way, .. } = *caster;
    let Spelled {
        record,
        level,
        damages,
        toward,
        ..
    } = *spelled;
    crate::spells::thorns(
        commands,
        (dice, heights),
        points,
        (record, level),
        (entity, way.level, false),
        (toward, crate::spells::THORNS_SCATTER),
        damages,
    );
}

/// A bubble of poison toward the target as a creature's cast acts.
pub(super) fn bubble(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { launches, .. } = acts;
    let Caster { entity, .. } = *caster;
    let Spelled {
        damages, direction, ..
    } = *spelled;
    let mut course = crate::bolts::Course::passing(spells::BUBBLE_COURSE, 6);
    course.beat = spells::BUBBLE_BEAT;
    course.bursts = Some(spells::BURST);
    launches.write(crate::bolts::Launch {
        shooter: entity,
        direction,
        course,
        damages,
        wait: 0.0,
    });
}

/// The holy light about its target's place, or the blades of light about their caster, as a
/// creature's cast acts.
pub(super) fn strikes_about(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        record,
        level,
        damages,
        here,
        toward,
        ..
    } = *spelled;
    // About the target's place, or about the caster it follows, striking the hero; the
    // blades' key on their caster for their time (`0x582B00`).
    let follows = (cast.spell == casts::BLADES).then_some(entity);
    crate::spells::strikes_about(
        commands,
        (record, level),
        (entity, follows, way.level),
        if follows.is_some() { here } else { toward },
        damages,
    );
    if follows.is_some() {
        let key = opensacred_rules::fight::Effect {
            id: spells::BORNE,
            whole: 0,
            value: 0.0,
            art: u32::from(cast.spell),
            level: 0,
        };
        let seconds = f32::from(u16::try_from(spells::value(record, 0, level)).unwrap_or(u16::MAX));
        commands
            .entity(entity)
            .entry::<crate::effects::Effects>()
            .or_default()
            .and_modify(move |mut effects| effects.add(key, seconds));
    }
}

/// `SERA_LICHTSCHILD_LOOP`, the holy shield's object loop (`0x785DE0`, `819`).
const HOLY_SHIELD_LOOP: u32 = 2040;

/// A holy shield on its caster as a creature's cast acts.
pub(super) fn holy_shield(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster { entity, .. } = *caster;
    let Spelled { record, level, .. } = *spelled;
    let (effect, seconds) = spells::holy_shield(record, level);
    commands.entity(entity).with_child((
        crate::hums::Hum(HOLY_SHIELD_LOOP),
        crate::spells::Fades(seconds),
        Transform::default(),
    ));
    crate::shields::show(commands, crate::shields::Kind::Holy, entity, seconds);
    commands
        .entity(entity)
        .entry::<crate::effects::Effects>()
        .or_default()
        .and_modify(move |mut effects| effects.add(effect, seconds));
}

/// A chain lightning from its caster to its target as a creature's cast acts, where the
/// target has a place.
pub(super) fn chain(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        record,
        level,
        damages,
        target,
        ..
    } = *spelled;
    // Its first strike on its target at once where its bolt reaches it, and its leaps
    // on to the creatures hostile to the caster and back to the hero (`0x526CAA`,
    // `0x5B46CA`; #2900, #3158), `min(2 + L, 8)` strikes in all.
    if target.is_none() {
        return;
    }
    crate::spells::chain_lightning(
        commands,
        (entity, cast.target),
        spells::value(record, 0, level),
        damages,
        way.level,
    );
}

/// The meteors about the order's point as a creature's cast acts.
pub(super) fn meteors(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, dice, .. } = acts;
    let Caster {
        entity, cast, way, ..
    } = *caster;
    let Spelled {
        record,
        level,
        damages,
        ..
    } = *spelled;
    crate::spells::meteors(
        commands,
        dice,
        (record, level),
        (entity, way.level),
        cast.point,
        damages,
    );
}

/// The dryad druid's blink just done (#1883): from where and to where it blinked, its target's
/// place and its level, by which it sets its thorns ([`druid_thorns`]).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DruidThorns {
    pub from: Vec3,
    pub to: Vec3,
    pub target: Vec3,
    pub level: u32,
}

/// The battle fog's sight (868, `battle_fogs`) at each end of the dryad druid's blink, its disc as
/// the fog's sights' for a second (its time not read, **estimate**).
pub(super) const BLINK_PUFF: f32 = 1.0;
/// Sets the dryad druid's thorns after its blink (`0x4D2E10`): a puff of the battle fog at each
/// end, then each group of `casts::druid_thorns` about its target's place, of the thorns'
/// record at the group's spell's level, their damage `MagieAll`'s share at that level (as its
/// casts', **hypothesis** for this path), scattered 0 to 100 beyond each centre where they may
/// stand, the thorns' sound at every fifth of a group (`0x4D3091`, `spells::thorns`).
pub(super) fn druid_thorns(
    mut commands: Commands,
    druids: Query<(
        Entity,
        &DruidThorns,
        &InTheWay,
        Option<&crate::fight::Combat>,
    )>,
    (heights, arts, rules, mut dice): (
        Res<Heights>,
        Option<Res<crate::arts::HeroArts>>,
        Res<crate::fight::Rules>,
        ResMut<crate::spells::Dice>,
    ),
    mut points: MessageWriter<crate::sfx::PlayAt>,
) {
    for (entity, blink, way, combat) in &druids {
        commands.entity(entity).remove::<DruidThorns>();
        for (at, variant) in [
            (blink.from, crate::battle_fogs::Variant::Leaves),
            (blink.to, crate::battle_fogs::Variant::Lands),
        ] {
            crate::battle_fogs::rise(&mut commands, at, BLINK_PUFF, variant);
        }
        let Some(record) = arts
            .as_ref()
            .and_then(|arts| arts.tables.spells.iter().find(|s| s.id == spells::THORNS))
        else {
            continue;
        };
        let multipliers = combat.map_or([1.0; 4], |combat| combat.spells);
        for ((x, y), level) in casts::druid_thorns(blink.level) {
            let factor = rules.0.creature_spell_damage(level);
            let damages = bolt_damages_by(
                record,
                i32::try_from(level).unwrap_or(1),
                multipliers,
                factor,
            );
            let centre = blink.target + Vec3::new(x, 0.0, y);
            crate::spells::thorns(
                &mut commands,
                (&mut dice, &heights),
                &mut points,
                (record, level),
                (entity, way.level, false),
                (centre, casts::DRUID_SCATTER),
                damages,
            );
        }
    }
}
