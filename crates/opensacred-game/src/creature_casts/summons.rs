//! The creatures' summons and raisings (docs/re/ai.md, "The creatures' spells"; #1869, #1856):
//! the summon's place and creature ([`summon_place`], [`call`], [`Summoning`], [`summon`]), the
//! summoned and the hired ([`Summoned`], [`Hired`], [`dismiss`]) and the raising of the nearest
//! dead ([`raise_nearest`], [`raise`]).

use super::*;

/// Where a creature at `here` on `level` that summons at its target at `target` makes its
/// creature (the order's place, `0x4D3B4A`): on the circle about it through its target, the first
/// point of a cell that may be walked on on its own level ([`casts::summon_point`], its start a
/// roll of `rng`; docs/decisions/ai.md, "The summon's place tested on the caster's floor"); none
/// where none is.
pub(crate) fn summon_place(
    (here, target): (Vec3, Vec3),
    level: Level,
    heights: &Heights,
    rng: &mut impl opensacred_rules::spawning::Dice,
) -> Option<Vec3> {
    let radius = (target - here).xz().length().round();
    let start = u16::try_from(rng.below(361)).unwrap_or(0);
    let stands = |(x, z): (f32, f32)| heights.walkable_on(crate::paths::cell_of(x, z), level);
    casts::summon_point((here.x, here.z), radius, start, stands)
        .map(|(x, z)| Vec3::new(x, here.y, z))
}

/// A magician's summon as its cast acts ([`Summoning`]).
pub(super) fn call(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, dice, .. } = acts;
    let Caster {
        entity,
        cast,
        mind,
        way,
        ..
    } = *caster;
    let Spelled { here, .. } = *spelled;
    // At the order's place, which its decision found ([`summon_place`]); some 1.5 s
    // later its type's creature stands there (#1869).
    let (x, z) = (cast.point.x, cast.point.z);
    let creature = casts::summoned(mind.creature, dice.0.below(2));
    crate::followers::summoning_sound(commands, Vec3::new(x, here.y, z));
    crate::summon_looks::spawn(commands, Vec3::new(x, here.y, z), entity);
    commands.spawn((
        Summoning {
            caster: entity,
            creature,
            level: mind.level,
            side: mind.side,
            floor: way.level,
            left: SUMMONS,
            hired: false,
        },
        Transform::from_xyz(x, here.y, z),
        DespawnOnExit(AppState::InGame),
    ));
}

/// A black magician's raising as its cast acts ([`raise`]).
pub(super) fn raise_nearest(acts: &mut Acts, caster: &Caster, spelled: &Spelled) {
    let Acts { commands, .. } = acts;
    let Caster { entity, mind, .. } = *caster;
    let Spelled { here, .. } = *spelled;
    // The nearest dead monster of its sector that it may raise stands up whole
    // (`0x523220`; docs/decisions/ai.md, "The raising's nearest dead").
    let caster = mind.creature;
    commands.queue(move |world: &mut World| raise(world, entity, caster, here));
}

/// Raises the nearest dead creature of the caster's sector that it may raise (`0x523220`; #1856;
/// docs/decisions/ai.md, "The raising's nearest dead"): it stands up on its cell as itself
/// ([`raising`]), its flags' [`casts::RAISED`] set, with a ring about it (`FX_REANIMATE`, 924,
/// `reanimations`).
pub(super) fn raise(world: &mut World, caster: Entity, kind: u32, here: Vec3) {
    let Some((corpse, remade)) = raising(world, kind, here) else {
        debug!("creature_casts: {caster} finds no dead to raise");
        return;
    };
    let creature = remade.request.creature;
    for raised in remade.make(world) {
        let Ok(mut risen) = world.get_entity_mut(raised) else {
            continue;
        };
        if let Some(mut mind) = risen.get_mut::<Mind>() {
            mind.flags |= casts::RAISED;
        }
        info!("creature_casts: {caster} raises {corpse}, a {creature}, as {raised}");
        if let Some(at) = risen.get::<Transform>().map(|at| at.translation) {
            crate::reanimations::ring_in(world, at);
        }
    }
}

/// The dead creature nearest `here` in its sector that a caster of the type `kind` may raise
/// (`casts::raisable`), and what it stands up as: the same creature of its type, level and rank,
/// whole, hostile as it was, its flags word, mark and items its own (`0x523220`,
/// `undead::remake`'s same object).
pub(super) fn raising(
    world: &mut World,
    kind: u32,
    here: Vec3,
) -> Option<(Entity, crate::undead::Remade)> {
    let sector = crate::music::sector_of(here.x, here.z);
    let mut corpses = world.query::<(Entity, &crate::npcs::Corpse, &Transform)>();
    let (corpse, dead) = corpses
        .iter(world)
        .filter(|(_, corpse, at)| {
            crate::music::sector_of(at.translation.x, at.translation.z) == sector
                && casts::raisable(
                    kind,
                    (corpse.creature, corpse.class),
                    corpse.hostile,
                    corpse.spell,
                )
        })
        .min_by(|a, b| {
            let d = |at: &Transform| (at.translation - here).xz().length();
            d(a.2).total_cmp(&d(b.2))
        })
        .map(|(entity, corpse, _)| (entity, *corpse))?;
    let level = world.get::<crate::fight::Health>(corpse)?.level;
    let remade = crate::undead::Remade::of(
        world,
        corpse,
        (dead.creature, level, dead.hostile),
        (dead.level, true),
    )?;
    Some((corpse, remade))
}

/// A creature's summoning (the object 777, `FX_BIGSUMMON`, of the spell 3): its caster, the
/// creature it makes, of the caster's level and side, on the caster's level, and the time until
/// it makes it (seen in the original, #1869: the black magician 264 of level 30 and the side 14
/// summoned a 567 of level 30 and the side 14, hostile, not hired; the level the caster's is a
/// **hypothesis** of that one case); or the goblin mages' ball's ring's (`0x5A7531`), whose
/// creature its caster hires ([`Hired`]). One whose sector leaves the 3 × 3 about the hero first
/// makes none, as the original's 777 ends there (`sectors::EndsIdle`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "CreatureSummoning")]
#[require(crate::sectors::EndsIdle)]
pub struct Summoning {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) creature: u32,
    pub(super) level: u32,
    pub(super) side: u8,
    pub(super) floor: Level,
    pub(super) left: f32,
    pub(super) hired: bool,
}

/// How long a summoning takes to make its creature: its phase, at 2 a second, passing 3.0, as the
/// heroes' (`followers`).
pub(super) const SUMMONS: f32 = 1.5;

/// A creature that a creature's summon made, its caster's while it lives: a magician with one
/// summons none (`casts::mage_spell`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Summoned(#[serde(with = "crate::names::required")] pub Entity);

impl bevy::ecs::entity::MapEntities for Summoned {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.0 = mapper.get_mapped(self.0);
    }
}

/// A summoned creature's summoner, which a save keeps by its name (#3766).
impl crate::doings::Saves for Summoned {
    type Saved = Summoned;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self(crate::names::found(Some(saved.0))?))
    }
}

/// A creature that a creature hired, the goblin mages' ball's ring's (`sdk_HIRE`'s branch of a
/// creature master, `0x54CF70`): of its master's side, its flags word 1, in its master's list and
/// so in no follower's ways (no master at `+0x251`, no flag `0x100`), it fights as any creature
/// of its side; its master dismisses it as it dies ([`dismiss`], #3224).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hired;

impl bevy::ecs::entity::MapEntities for Hired {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A creature hired by its summoner, which a save keeps (#3766).
impl crate::doings::Saves for Hired {
    type Saved = Hired;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// How far from its home a dismissed creature's home moves to it (`0x54D380`).
pub(super) const DISMISSED_HOME: f32 = 600.0;

/// Dismisses each creature that a creature hired as its master dies or goes (`0x54D380`): out of
/// its master's list, stopped where it does not fight, and its home moved to its place where that
/// lies farther than 600 from it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn dismiss(
    mut commands: Commands,
    mut hired: Query<(Entity, &Summoned, &mut Mind, &Transform), (With<Hired>, Without<Dies>)>,
    masters: Query<(), Without<Dies>>,
) {
    for (entity, summoned, mut mind, at) in &mut hired {
        if masters.contains(summoned.0) {
            continue;
        }
        debug!(
            "creature_casts: {entity} is dismissed by its master {}",
            summoned.0
        );
        let mut dismissed = commands.entity(entity);
        dismissed.remove::<(Summoned, Hired)>();
        if !mind.fighting() {
            dismissed.remove::<crate::npcs::Walk>();
        }
        let here = opensacred_rules::minds::Spot::new(at.translation.x, at.translation.z);
        let (dx, dy) = (here.x - mind.home.x, here.y - mind.home.y);
        if dx.hypot(dy) > DISMISSED_HOME {
            mind.home = here;
        }
    }
}

/// Makes the creature of each summoning whose time is up.
pub(super) fn summon(
    mut commands: Commands,
    time: Res<Time>,
    mut summonings: Query<(Entity, &mut Summoning, &Transform)>,
) {
    for (entity, mut summoning, at) in &mut summonings {
        summoning.left -= time.delta_secs();
        if summoning.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let (summoning, at) = (*summoning, at.translation);
        commands.queue(move |world: &mut World| make_summoned(world, summoning, at));
    }
}

/// Makes `summoning`'s creature at `at`, hostile, of its caster's level and side, a common one;
/// the goblin god's child of a ring with its wand in its right hand
/// (`GoblinLanding::summoned_wand`).
pub(super) fn make_summoned(world: &mut World, summoning: Summoning, at: Vec3) {
    let floor = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.floor(summoning.floor))
        .map_or(0, |(_, floor)| i32::from(floor));
    let (x, y) = crate::paths::cell_of(at.x, at.z);
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let (request, wand) = summoned(&summoning, (x, y), floor);
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("creature_casts: no {} is summoned: {e}", summoning.creature);
            return;
        }
        Err(e) => {
            warn!("creature_casts: no {} is summoned: {e}", summoning.creature);
            return;
        }
    };
    for entity in made {
        info!(
            "creature_casts: {} summons {entity}, a {} of level {}",
            summoning.caster, summoning.creature, summoning.level
        );
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut mind) = creature.get_mut::<Mind>() {
            mind.side = summoning.side;
        }
        creature.insert(Summoned(summoning.caster));
        if summoning.hired {
            creature.insert(Hired);
        }
        if let Some(wand) = wand {
            creature.insert(crate::npcs::Rearms::right(wand));
        }
    }
}

/// The request that makes `summoning`'s creature in the global cell `cell` on the floor `floor`,
/// and the item it then takes into its right hand.
pub(super) fn summoned(
    summoning: &Summoning,
    cell: (u32, u32),
    floor: i32,
) -> (crate::npcs::Spawn, Option<u32>) {
    let wand = summoning
        .hired
        .then(|| GoblinLanding::summoned_wand(summoning.creature))
        .flatten();
    let request = crate::npcs::Spawn {
        creature: summoning.creature,
        cells: vec![cell],
        floor,
        level: Some(summoning.level),
        // The god's child's boss's bit its caster's hire clears at once (`sdk_HIRE` at
        // `0x5B4680`).
        rank: crate::fight::Rank::Common,
        hostile: Some(true),
        immortal: false,
        roams: false,
        heading: None,
        items: Vec::new(),
    };
    (request, wand)
}
