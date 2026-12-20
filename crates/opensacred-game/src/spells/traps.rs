//! The Dark Elf's traps: the ball thrown ([`throw_trap()`], [`Ball`], [`balls`]) and what it lands
//! as: the explosion ([`Blast`]), the pentagram ([`Pentagram`], [`pentagrams`]), the confusion
//! ([`Confusion`], [`confusions`]) and the fog ([`Fog`], [`fogs`]) (docs/re/effects.md, "The
//! traps' landings").

use super::*;

/// The Dark Elf's trap's ball (867, `cParticleSystem_ball`): its caster, its art and level in
/// play, its damages' multipliers and its strikes' factor (`fight::Rules::trap_factor`), where it
/// flies from and to, its level, the part of its course flown, and whether its throw has sounded.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "SpellTrapBall")]
pub(super) struct Ball {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) art: u16,
    pub(super) spell_level: u32,
    pub(super) multipliers: [f32; 4],
    pub(super) factor: f32,
    pub(super) from: Vec3,
    pub(super) to: Vec3,
    pub(super) level: Level,
    pub(super) s: f32,
    pub(super) shown: bool,
}

/// The pentagram 782 of the trap 1050 (`0x772C40`): its caster, its damages and its strike's
/// factor, its level, the time until it is armed and its life, and the level at or below which it
/// slays outright.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
// Named apart from the particles' pentagram (`opensacred_rules::particles::Pentagram`), which the
// saves' layouts trace by name (#4097); RON writes no names.
#[serde(rename = "TrapPentagram")]
pub(super) struct Pentagram {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) damages: [f32; 4],
    pub(super) factor: f32,
    pub(super) level: Level,
    pub(super) arms: f32,
    pub(super) left: f32,
    pub(super) slays: u32,
}

/// The confusion 871 of the trap 1051 (`0x778F40`): the trap's level in play, its caster's level,
/// its level, its life and its cooldown.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
pub(super) struct Confusion {
    pub(super) spell_level: u32,
    pub(super) caster_level: u32,
    pub(super) level: Level,
    pub(super) left: f32,
    pub(super) cooldown: f32,
}

/// The fog's zone of the trap 1053 (the kind 4, `0xAD2530`): its cell, its level, the trap's
/// level in play and its time left.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Fog {
    pub(super) cell: (i32, i32),
    pub(super) level: Level,
    pub(super) spell_level: u32,
    pub(super) left: f32,
}

/// Throws the trap `art` at the level in play `spell_level` of `caster` from `from` to `to` on
/// `level`, its damages' multipliers `multipliers` (`0x506770`): a ball that makes the trap
/// where it lands.
pub fn throw_trap(
    commands: &mut Commands,
    caster: Entity,
    (art, spell_level): (u16, u32),
    (multipliers, factor): ([f32; 4], f32),
    (from, to, level): (Vec3, Vec3, Level),
) {
    commands.spawn((
        Ball {
            caster,
            art,
            spell_level,
            multipliers,
            factor,
            from,
            to,
            level,
            s: 0.0,
            shown: false,
        },
        crate::trap_balls::Thrown(art),
        Transform::from_translation(from),
        Visibility::Inherited,
        DespawnOnExit(AppState::InGame),
    ));
}

/// The trap's ball's sounds (`cParticleSystem_ball`, 867): `DELF_WURFCAST` as it is thrown
/// (`0x79EA50`), and `DELF_SPRENGSATZ` where the explosive charge's lands (`0x79E730`, the art
/// 1049), each at the volume 1 and the sample's own rate.
pub(super) const THROW_SOUND: u32 = 2057;
pub(super) const EXPLOSION_SOUND: u32 = 2056;
/// The pentagram's sounds (`cParticleSystem_pentagrammKiller`, 782): `MAGE_PENTAGRAMM_CAST` as it
/// starts (`0x773790`), `MAGE_PENTAGRAMM_LOOP` once it is armed, 2 s on, until it goes, and
/// `MAGE_PENTAGRAMM_HIT` as it bursts (`0x772C40`).
pub(super) const PENTAGRAM_CAST: u32 = 2008;
pub(super) const PENTAGRAM_HIT: u32 = 2009;
pub(super) const PENTAGRAM_LOOP: u32 = 2010;
/// The other traps' objects: the confusion's `DELF_VERWIRRUNG_LOOP` and the ground poison's
/// `DELF_GIFTHAUCH_LOOP` from their starts while they live (`cParticleSystem_confusion`, 871,
/// `0x7792C0`; `cParticleSystem_groundPoison`, 792, `0x778D10`); each of the fog's four sights
/// sounds as its system (`battle_fogs`).
pub(super) const CONFUSION_LOOP: u32 = 2067;
pub(super) const POISON_LOOP: u32 = 2054;
/// Flies each trap's ball on its arc to its point in 2/3 s (`0x5A706C`), gone without a trap at
/// a cell it may not cross, and makes its trap where it lands, of its spell's record at the
/// trap's level (`0x79E730`, `0x5B2600`'s action 1): the explosion 794 ([`Blast`]) at the trap's
/// factor, the pentagram 782, the confusion 871, the ground's poison 792 striking within 80 once a
/// second, or the fog's zone with its four sights 868. The ball sounds as it is thrown, and the
/// explosion's where it lands ([`THROW_SOUND`], [`EXPLOSION_SOUND`]).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(super) fn balls(
    mut commands: Commands,
    time: Res<Time>,
    arts: Option<Res<crate::arts::HeroArts>>,
    heights: Res<crate::terrain::Heights>,
    experience: Res<fight::Experience>,
    (mut sounds, mut points): (
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::sfx::PlayAt>,
    ),
    mut flying: Query<(Entity, &mut Ball, &mut Transform)>,
    bodies: Query<(), (With<Body>, Without<Dies>)>,
) {
    let dt = time.delta_secs();
    for (entity, mut ball, mut transform) in &mut flying {
        if !ball.shown {
            ball.shown = true;
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(THROW_SOUND),
                at: Some(entity),
                rate: (0.5, crate::sfx::Roll::None),
            });
        }
        ball.s = (ball.s + opensacred_rules::arts::BALL_RATE * dt).min(1.0);
        let at = ball.from.lerp(ball.to, ball.s);
        let cell = crate::paths::cell_of(at.x, at.z);
        if !heights.passes(cell, ball.level) {
            debug!("spells: the trap's ball {entity} breaks at {cell:?}");
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation =
            at + Vec3::Y * opensacred_rules::arts::ball_rise(ball.s) * crate::iso::MODEL_SCALE;
        if ball.s < 1.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let spell = opensacred_rules::arts::trap_spell(ball.art);
        let Some(record) = arts
            .as_ref()
            .and_then(|arts| arts.tables.spells.iter().find(|s| s.id == spell))
        else {
            continue;
        };
        let level = i32::try_from(ball.spell_level).unwrap_or(1);
        let damages = bolt_damages(record, level, ball.multipliers);
        let seconds = fight_seconds(spells::value(record, 0, ball.spell_level));
        let here = ball.to;
        info!(
            "spells: the trap {} lands at {here} of the spell {spell}",
            ball.art
        );
        match ball.art {
            1049 => {
                points.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(EXPLOSION_SOUND),
                    point: here,
                    rate: (0.5, crate::sfx::Roll::None),
                    factor: 1.0,
                });
                commands.spawn((
                    Blast::new(ball.caster, damages, ball.factor, ball.level),
                    Transform::from_translation(here),
                    DespawnOnExit(AppState::InGame),
                ));
                // The bomb trap's blast's look (`explosions`).
                crate::explosions::blast(&mut commands, here, true);
            }
            1050 => {
                points.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(PENTAGRAM_CAST),
                    point: here,
                    rate: (0.5, crate::sfx::Roll::None),
                    factor: 1.0,
                });
                commands.spawn((
                    Pentagram {
                        caster: ball.caster,
                        damages,
                        factor: ball.factor,
                        level: ball.level,
                        arms: opensacred_rules::arts::PENTAGRAM_ARMS,
                        left: seconds,
                        slays: spells::value(record, 1, ball.spell_level),
                    },
                    crate::trap_landings::Landing::Pentagram(seconds),
                    Transform::from_translation(here),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
            }
            1051 => {
                commands.spawn((
                    Confusion {
                        spell_level: ball.spell_level,
                        caster_level: experience.level,
                        level: ball.level,
                        left: seconds,
                        cooldown: 0.0,
                    },
                    crate::trap_landings::Landing::Confusion,
                    Transform::from_translation(here),
                    Visibility::Inherited,
                    crate::hums::Hum(CONFUSION_LOOP),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            1052 => {
                commands.spawn((
                    Aura {
                        caster: ball.caster,
                        follows: None,
                        reach: opensacred_rules::arts::POISON_REACH,
                        classes: &[],
                        damages: Some(damages),
                        gives: Vec::new(),
                        key: ball.art,
                        level: ball.level,
                        left: seconds,
                        cooldown: 0.0,
                        strikes: Strikes::About,
                    },
                    crate::trap_landings::Landing::Poison {
                        by_hero: bodies.contains(ball.caster),
                    },
                    TrapFactor(ball.factor),
                    Transform::from_translation(here),
                    Visibility::Inherited,
                    crate::hums::Hum(POISON_LOOP),
                    DespawnOnExit(AppState::InGame),
                ));
            }
            _ => {
                commands.spawn((
                    Fog {
                        cell: crate::paths::cell_of(here.x, here.z),
                        level: ball.level,
                        spell_level: ball.spell_level,
                        left: seconds,
                    },
                    Transform::from_translation(here),
                    Visibility::Inherited,
                    DespawnOnExit(AppState::InGame),
                ));
                let from = opensacred_rules::arts::FOG_FROM;
                // Its four fogs look and sound as their system (`battle_fogs`).
                for (x, z) in [(from, from), (from, -from), (-from, from), (-from, -from)] {
                    crate::battle_fogs::rise(
                        &mut commands,
                        here + Vec3::new(x, 0.0, z),
                        seconds,
                        crate::battle_fogs::Variant::Plain,
                    );
                }
            }
        }
    }
}

/// Arms each pentagram 2 s after it is made, and bursts it on the first hostile creature within
/// 50 and its size, once (`0x772C40`, the hits `0x30E`): each hostile creature so near takes its
/// fire and poison, or one of a level at or below its value 1 dies suddenly at its caster's hands
/// (`fight::SuddenDeath`, #4044); past its life it goes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn pentagrams(
    mut commands: Commands,
    time: Res<Time>,
    (mut hits, mut deaths, mut sounds): (
        MessageWriter<fight::Hit>,
        MessageWriter<fight::SuddenDeath>,
        MessageWriter<crate::sfx::PlayAt>,
    ),
    mut pentagrams: Query<(Entity, &mut Pentagram, &Transform)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Dies>, Without<Pentagram>),
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut pentagram, at) in &mut pentagrams {
        let armed = pentagram.arms <= 0.0;
        pentagram.arms -= dt;
        pentagram.left -= dt;
        if pentagram.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if pentagram.arms > 0.0 {
            continue;
        }
        // Armed, it loops its sound until it goes (`0x772C40`'s state 1).
        if !armed {
            commands
                .entity(entity)
                .insert(crate::hums::Hum(PENTAGRAM_LOOP));
        }
        let here = at.translation;
        let near: Vec<(Entity, u32)> = creatures
            .iter()
            .filter(|(_, there, way, mind, health, size)| {
                let reach = opensacred_rules::arts::PENTAGRAM_REACH
                    + size.map_or(arrows::size(0), |size| size.0);
                way.creature
                    && way.level == pentagram.level
                    && mind.hostile()
                    && health.current > 0
                    && (there.translation - here).xz().length() < reach
            })
            .map(|(target, _, _, _, health, _)| (target, health.level))
            .collect();
        if near.is_empty() {
            continue;
        }
        debug!(
            "spells: the pentagram {entity} bursts on {} creatures",
            near.len()
        );
        sounds.write(crate::sfx::PlayAt {
            sound: crate::sfx::Of::Id(PENTAGRAM_HIT),
            point: here,
            rate: (0.5, crate::sfx::Roll::None),
            factor: 1.0,
        });
        for (target, level) in near {
            // One at or below its value 1 dies suddenly at its caster's hands, of no strike
            // (the event 9, `0x5AC80A`; `fight::SuddenDeath`, #4044); another takes the event
            // 5, its strike, at the trap's factor.
            if level <= pentagram.slays {
                deaths.write(fight::SuddenDeath {
                    killer: Some(pentagram.caster),
                    target,
                });
                continue;
            }
            hits.write(fight::Hit {
                attacker: pentagram.caster,
                target,
                share: pentagram.factor,
                ranged: false,
                art: None,
                fixed: Some(pentagram.damages),
                kind: fight::Kind::Plain,
                word: fight::Word::None,
                ward: false,
                object: true,
            });
        }
        commands.entity(entity).despawn();
    }
}

/// Once a second gives each hostile creature within 160 and its size of each confusion, no boss
/// and without the effect 13 or 14, by a coin the effect 14, which turns its sides over, or 13,
/// under which it leaves the hero alone, for `3·min(1, 5·L/M)` s, stopping it (`0x5AD8D0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn confusions(
    mut commands: Commands,
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    mut clouds: Query<(Entity, &mut Confusion, &Transform)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&fight::Ranked>,
            Option<&Effects>,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Dies>, Without<Confusion>),
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut cloud, at) in &mut clouds {
        cloud.left -= dt;
        cloud.cooldown -= dt;
        if cloud.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if cloud.cooldown > 0.0 {
            continue;
        }
        cloud.cooldown = BEAT;
        let here = at.translation;
        for (target, there, way, mind, health, rank, effects, size) in &creatures {
            let reach = opensacred_rules::arts::CONFUSION_REACH
                + size.map_or(arrows::size(0), |size| size.0);
            // No boss nor champion (`+0x2B8` bit `0x40`, #2826).
            let boss = proof(rank);
            let confused = effects.is_some_and(|effects| {
                effects.holds(opensacred_rules::arts::DOMINATED)
                    || effects.holds(opensacred_rules::spells::CONVERTED)
            });
            if !way.creature
                || way.level != cloud.level
                || !mind.hostile()
                || health.current == 0
                || boss
                || confused
                || (there.translation - here).xz().length() >= reach
            {
                continue;
            }
            let id = if dice.0.below(2) == 0 {
                opensacred_rules::spells::CONVERTED
            } else {
                opensacred_rules::arts::DOMINATED
            };
            let seconds =
                opensacred_rules::arts::confusion_seconds(cloud.spell_level, health.level);
            let effect = Effect {
                whole: i32::try_from(cloud.caster_level).unwrap_or(1),
                ..Effect::new(id, 0.0)
            };
            debug!("spells: the confusion gives {target} the effect {id} for {seconds} s");
            let mut confused = commands.entity(target);
            confused.remove::<(crate::npcs::Walk, crate::npcs::Strikes)>();
            confused
                .entry::<Effects>()
                .or_default()
                .and_modify(move |mut effects| effects.add(effect, seconds));
        }
    }
}

/// Counts each fog's zone down by the frame's time, apart from its look, and gives each hostile
/// creature on its level that stands in it, of no boss and a level up to `5·L + 3`, the effect 13
/// for 1 s, again while it stays, under which it leaves the hero alone (the zone's kind 4,
/// `0x59F960`, `0x5941A0`; docs/decisions/arts.md, "Spells' zones counted by the frame's time",
/// "Spells' zones' countdown without its double loss", "Spells' zones on their caster's floor").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn fogs(
    mut commands: Commands,
    time: Res<Time>,
    mut zones: Query<(Entity, &mut Fog)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&fight::Ranked>,
            Option<&Effects>,
        ),
        (Without<Body>, Without<Dies>),
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut zone) in &mut zones {
        zone.left -= dt;
        if zone.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // Not followed (#5415): a creature off the timer in an idle sector does not step, and
        // the zone acts on none there until the sector is back.
        for (creature, at, way, mind, health, rank, effects) in &creatures {
            let cell = crate::paths::cell_of(at.translation.x, at.translation.z);
            let inside = spells::in_zone(cell, zone.cell);
            // Given again before it goes, so that no tick sees it gone while the creature stays.
            let held = effects.is_some_and(|effects| {
                effects.timed().iter().any(|timed| {
                    timed.effect.id == opensacred_rules::arts::DOMINATED && timed.left > 0.5
                })
            });
            let boss = proof(rank);
            if !inside
                || held
                || way.level != zone.level
                || !mind.hostile()
                || !opensacred_rules::arts::fog_takes(zone.spell_level, health.level, boss)
            {
                continue;
            }
            let effect = Effect::new(opensacred_rules::arts::DOMINATED, 0.0);
            commands
                .entity(creature)
                .entry::<Effects>()
                .or_default()
                .and_modify(move |mut effects| effects.add(effect, 1.0));
        }
    }
}
