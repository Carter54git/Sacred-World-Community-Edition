//! The jumps' flights and the knockbacks: a hero's or a creature's flight of its jump ([`Leap`],
//! [`leap`]), a creature that a kick knocks back, stops and holds ([`Knocked`], [`knock`],
//! [`stop`], [`held`]),
//! whether an art may knock one back ([`may_knock`], [`knocks_back`], [`is_boss`]), and the hit
//! clip that a knock plays ([`hit_clip`]).

use super::*;

/// Whether an art of the level in play `level` may knock back the creature of `mind`, a boss
/// where `boss` (its rank, [`is_boss`]), at all (`0x4FC9D0` above 0, `arts::knockback_chance`),
/// as the club arrow asks.
pub(crate) fn may_knock(level: u32, mind: &minds::Mind, boss: bool) -> bool {
    arts::knockback_chance(level, (mind.creature, mind.level), boss, mind.big) > 0.0
}

/// Whether a kick's roll of 0 to 99, an art's of the level in play `level`, knocks back the
/// creature of `mind`, a boss where `boss` (its rank, [`is_boss`]) (`0x4FC9D0`,
/// `arts::knockback_chance`).
pub(crate) fn knocks_back(dice: &mut Rng, level: u32, mind: &Mind, boss: bool) -> bool {
    arts::knocks_back(level, (mind.creature, mind.level), (boss, mind.big), dice)
}

/// Whether the creature `entity` is a boss (`+0x1F4` bit `0x80000`), by its rank.
pub(crate) fn is_boss(ranks: &Query<&fight::Ranked>, entity: Entity) -> bool {
    ranks
        .get(entity)
        .is_ok_and(|rank| rank.0 == fight::Rank::Boss)
}

/// A hero's or a creature's flight of its jump (`0x44DED0`, `0x44DFE0`; the flowers' leap,
/// `creature_casts`, #2231): from `from` to `to` on the ground in
/// `time` seconds, `flown` of them gone, its height on the arc of `arts::arc` of the height
/// `peak` at its middle above the ground under it; and whether it `stops` at a cell of its way
/// that it may not pass (`arts::flight_stops`, by the flier's type).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Leap {
    pub from: Vec3,
    pub to: Vec3,
    pub time: f32,
    pub flown: f32,
    pub peak: f32,
    pub stops: bool,
}

/// The art whose hit sparks a flight that a cell stops makes at its flier, the Dark Elf's
/// `Hardhit` (the event's `+0x3C` `0x42A`, `0x44E68D`).
pub(super) const FLIGHT_STOP_SPARKS: u16 = 1066;

/// Flies each hero and each creature in its jump (`0x44DFE0`): along the line to its landing in
/// its flight's time, on its arc, and lands it there; one that stops ends its flight at the first
/// of the parts of its way that it tests each step (`arts::flight_samples`) whose cell it may not
/// pass (`terrain::Heights::passes`, `0x636A60`), on the ground where the last it passed put it,
/// with the Dark Elf's yellow hit sparks at its neck whatever its class (864 by the FX event
/// `0x59` of the bone 3 and the art 1066, `0x44E662`; #3203).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their components"
)]
pub(crate) fn leap(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<crate::terrain::Heights>,
    mut leapers: Query<(
        Entity,
        &mut Transform,
        Option<&Body>,
        Option<&crate::crowd::InTheWay>,
        &mut Leap,
        Option<&mut crate::shadows::Plane>,
        Has<crate::flight::Aloft>,
    )>,
    mut sparks: MessageWriter<crate::hit_sparks::Spark>,
) {
    for (hero, mut transform, body, way, mut leap, plane, aloft) in &mut leapers {
        let level = body.map_or_else(|| way.and_then(|way| way.level), Body::level);
        leap.flown += time.delta_secs();
        let t = if leap.time > 0.0 {
            (leap.flown / leap.time).min(1.0)
        } else {
            1.0
        };
        if leap.stops && t < 1.0 {
            let mut passed = None;
            let stopped = arts::flight_samples(t).any(|part| {
                let at = leap.from.lerp(leap.to, part);
                let passes = heights.passes(crate::paths::cell_of(at.x, at.z), level);
                if passes {
                    passed = Some(at);
                }
                !passes
            });
            if stopped {
                let at = passed.unwrap_or(transform.translation);
                let y = heights.standing(at.x, at.z, level).unwrap_or(at.y);
                transform.translation = Vec3::new(at.x, y, at.z);
                commands.entity(hero).remove::<Leap>();
                if !aloft {
                    commands.entity(hero).remove::<crate::shadows::Plane>();
                }
                sparks.write(crate::hit_sparks::Spark {
                    art: FLIGHT_STOP_SPARKS,
                    by: hero,
                    on: hero,
                });
                debug!("making: {hero}'s flight ends at a cell it may not pass");
                continue;
            }
        }
        let ground = leap.from.lerp(leap.to, t);
        let y = heights
            .standing(ground.x, ground.z, level)
            .unwrap_or(ground.y);
        let up = crate::iso::height(arts::arc(leap.peak, t) * crate::iso::PIXELS_PER_MODEL_HEIGHT);
        transform.translation = Vec3::new(ground.x, y + up, ground.z);
        if t >= 1.0 {
            commands.entity(hero).remove::<Leap>();
            if !aloft {
                commands.entity(hero).remove::<crate::shadows::Plane>();
            }
            debug!("making: {hero}'s flight lands");
        } else if let Some(mut plane) = plane {
            plane.0 = y;
        } else {
            commands.entity(hero).insert(crate::shadows::Plane(y));
        }
    }
}

/// A creature that a kick knocks back (`0x594D12`, the flag `0x20000` of `+0x200`): it slides
/// away from its kicker `by`'s place of each step at `arts::KNOCKBACK_SPEED` until it has gone
/// `left` (`+0x24D`), its kicker is gone or is itself, doing nothing else; what it does is ended
/// as it is knocked ([`stop`]). One thrown (`throw`, the Dwarf's 1083) flies its flight instead,
/// striking what it meets, and is held as a stunned creature is.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Knocked {
    /// Its kicker, from whose place it slides.
    #[serde(with = "crate::names::required")]
    pub by: Entity,
    /// How far it has still to slide, in world units.
    pub left: f32,
    /// How long it is held at least beyond the event's own 3 s (the roar's,
    /// `opensacred_rules::minds::Mind::knocked`), 0 for the others; a thrown one's whole hold.
    pub held: f32,
    pub throw: Option<arts::Flight>,
    /// Whether it is held not at all, the cannon's (`opensacred_rules::minds::Mind::knocked_unheld`,
    /// #3430).
    pub unheld: bool,
}

impl bevy::ecs::entity::MapEntities for Leap {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A leap of an art in its flight, which a save keeps (#3764).
impl crate::doings::Saves for Leap {
    type Saved = Leap;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl bevy::ecs::entity::MapEntities for Knocked {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.by = mapper.get_mapped(self.by);
    }
}

/// A creature knocked back by an art, which a save keeps with its knocker by its name (#3764).
impl crate::doings::Saves for Knocked {
    type Saved = Knocked;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Plays the hit clip of the creature `entity` that a knock of `strength` reaches, its slot 175 at
/// three times the rate over its clip in play from the weight 0.25 whatever the creature, where
/// the strength is above 10 (`0x593770`; `opensacred_rules::arts::knock_plays_hit_clip`, #3141,
/// `hit_clips`, #3637): the kicks', the roar's, the cannon's and the blast's.
pub(crate) fn hit_clip(commands: &mut Commands, entity: Entity, strength: f32) {
    if arts::knock_plays_hit_clip(strength) {
        crate::hit_clips::ask_clip(commands, entity, arts::HIT_CLIP_WEIGHT);
    }
}

/// Slides each knocked-back creature away from its kicker at every frame (`0x594D12`): a step of
/// `arts::KNOCKBACK_SPEED` times the frame's time, at most `arts::KNOCKBACK_STEP` of it, taken
/// from what is left; the step moves it where it may stand on its level, else it stays; with
/// nothing left it is free again. A creature that dies knocked slides on dead, on the level it
/// died on, as the original's step runs on a corpse (`0x5941A0`, #4076). Its steps are in
/// fractions of a unit (docs/decisions/arts.md, "Knock-back's slide in fractions").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn knock(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<crate::terrain::Heights>,
    places: Query<&GlobalTransform>,
    mut knocked: Query<(
        Entity,
        &mut Transform,
        &mut Knocked,
        (
            Option<&crate::crowd::InTheWay>,
            Option<&crate::npcs::Corpse>,
        ),
        Option<&crate::arrows::Size>,
        Option<&mut crate::shadows::Plane>,
        Has<crate::flight::Aloft>,
    )>,
    others: Query<
        (
            Entity,
            &Transform,
            &Mind,
            &Health,
            Option<&crate::crowd::InTheWay>,
            Option<&crate::arrows::Size>,
        ),
        (Without<Knocked>, Without<Dies>),
    >,
    mut hits: MessageWriter<fight::Hit>,
) {
    let dt = time.delta_secs().min(arts::KNOCKBACK_STEP);
    for (entity, mut transform, mut knock, (way, corpse), size, plane, aloft) in &mut knocked {
        let Some(level) = way
            .map(|way| way.level)
            .or_else(|| corpse.map(|corpse| corpse.level))
        else {
            continue;
        };
        if let Some(mut flight) = knock.throw {
            // A thrown creature flies its flight; a cell it may not enter stops it, the ground
            // ends its flight (`0x44DFE0`).
            let ground = crate::backbreaker::fly(
                &mut transform,
                &mut flight,
                &heights,
                level,
                time.delta_secs(),
            );
            // The first creature it meets, alive, not big, not flying, on its floor, nearer than
            // the two sizes: struck by its thrower, his ordinary strike, which lands without a
            // roll as his art has ended (`0x56B130`), thrown on along its way, held 2 s; it keeps
            // 0.9 of its speed (`0x44DFE0`'s blows).
            let own = size.map_or(crate::arrows::size(0), |size| size.0);
            let here = transform.translation.xz();
            if let Some((other, at)) = others
                .iter()
                .filter(|&(e, at, mind, health, other_way, other_size)| {
                    let other_size = other_size.map_or(crate::arrows::size(0), |size| size.0);
                    e != entity
                        && e != knock.by
                        && other_way.and_then(|way| way.level) == level
                        && arts::thrown_meets(
                            (opensacred_rules::minds::Spot::new(here.x, here.y), own),
                            (crate::followers::spot(at.translation), other_size),
                            (mind.big, health.current > 0),
                        )
                })
                .map(|(e, at, ..)| (e, at.translation))
                .next()
            {
                let to_it = (at.xz() - here).into();
                debug!("making: {entity} thrown knocks {other} over");
                hits.write(fight::Hit {
                    attacker: knock.by,
                    target: other,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: None,
                    kind: fight::Kind::Flung,
                    word: fight::Word::None,
                    ward: false,
                    object: false,
                    weapon: None,
                });
                // Its dying clip at the rate 1.0 (`0x44DFE0`'s blows, #3141).
                commands.entity(other).queue(stop).insert((
                    Knocked {
                        by: knock.by,
                        left: 0.0,
                        held: arts::BOWL_HOLD,
                        throw: Some(arts::bowled(flight.velocity, to_it)),
                        unheld: false,
                    },
                    crate::npcs::ScriptClip::fall(arts::BOWLED_CLIP),
                ));
                // Its burning light for its hold's 2 s (the blows' object 816, #3142).
                crate::holding_sights::burn(&mut commands, other, arts::BOWL_HOLD);
                flight.velocity = flight.velocity.map(|v| v * arts::BOWL_KEEPS);
            }
            if flight.landed() {
                transform.translation.y = ground;
                commands.entity(entity).remove::<Knocked>();
                if !aloft {
                    commands.entity(entity).remove::<crate::shadows::Plane>();
                }
            } else {
                knock.throw = Some(flight);
                if let Some(mut plane) = plane {
                    plane.0 = ground;
                } else {
                    commands
                        .entity(entity)
                        .insert(crate::shadows::Plane(ground));
                }
            }
            continue;
        }
        // Its count run out, its kicker gone or itself, the slide ends (`0x594D12`–`0x594F12`).
        let from = places
            .get(knock.by)
            .ok()
            .filter(|_| knock.left > 0.0 && knock.by != entity);
        let Some(from) = from.map(GlobalTransform::translation) else {
            commands.entity(entity).remove::<Knocked>();
            continue;
        };
        let away = (transform.translation - from)
            .with_y(0.0)
            .normalize_or_zero();
        let step = arts::KNOCKBACK_SPEED * dt;
        knock.left -= step;
        let to = transform.translation + away * step;
        let cell = crate::paths::cell_of(to.x, to.z);
        if heights.walkable_on((cell.0, cell.1), level) {
            transform.translation.x = to.x;
            transform.translation.z = to.z;
        }
    }
}

/// The least health of a creature that the stop ends what it does at (`0x54E788`).
pub(crate) const STOPPED_FROM: u32 = 2;

/// Stops the creature `creature` as a knock does, before its [`Knocked`] (the event 3's stop
/// `0x54E6D0(0, 1)`; docs/re/arts.md, "The kicks"): its walk, its strikes, its art ordered or in
/// course and its cast end, the art's or the cast's clip with them, so that it strikes and casts
/// no more and takes its standing clip at once (`npcs::stance`); one in none of them, idle, it
/// leaves as it is, and so one of a health below [`STOPPED_FROM`].
pub(crate) fn stop(mut creature: EntityWorldMut) {
    if creature
        .get::<fight::Health>()
        .is_some_and(|health| health.current < STOPPED_FROM)
    {
        return;
    }
    let acting = creature.contains::<crate::creature_arts::Makes>()
        || creature.contains::<crate::creature_casts::Casting>();
    creature.remove::<(
        crate::npcs::Walk,
        crate::npcs::Strikes,
        crate::creature_arts::Ordered,
        crate::creature_arts::Makes,
        crate::creature_casts::Casting,
        crate::creature_casts::ShotHeld,
        crate::npcs::ClipActs,
    )>();
    if acting {
        creature.remove::<crate::npcs::ScriptClip>();
    }
}

/// Holds the creature `entity` for `seconds` as every hold but the bare-handed `Attacke`'s does
/// (docs/re/ai.md, "The holds that stop"): stopped first ([`stop`]), so that the art or the cast
/// it was making ends, then stunned where it stands (`opensacred_rules::minds::Mind::stunned`);
/// its commands, for what the hold gives it after.
pub(crate) fn stun<'a>(
    commands: &'a mut Commands,
    entity: Entity,
    seconds: f32,
) -> EntityCommands<'a> {
    let mut held = commands.entity(entity);
    held.queue(stop)
        .entry::<Mind>()
        .and_modify(move |mut mind| mind.stunned(seconds));
    held
}

/// A creature knocked back leaves its fight and is held until its timer fires with its slide
/// over (`0x531AF7`, `opensacred_rules::minds::Mind::knocked`), at each knockback.
pub(crate) fn held(knocked: On<Insert<Knocked>>, mut minds: Query<(&mut Mind, &Knocked)>) {
    if let Ok((mut mind, knock)) = minds.get_mut(knocked.entity) {
        if knock.throw.is_some() {
            mind.stunned(knock.held);
        } else if knock.unheld {
            mind.knocked_unheld();
        } else {
            mind.knocked(knock.held);
        }
    }
}
