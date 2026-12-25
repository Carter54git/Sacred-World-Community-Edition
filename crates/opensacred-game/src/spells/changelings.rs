//! The Wood Elf's changeling: a creature changed into an animal ([`Changed`], [`change`]), its
//! animal standing in for it ([`Changeling`], [`StandsIn`], [`stand_in`]), its foes handed over
//! ([`hand_foes`]), its change back ([`changelings()`]) and its change as a save keeps it
//! ([`SavedChanged`], [`saved_changed`], [`change_again`]) (docs/re/arts.md, "The Wood Elf's
//! spells").

use super::*;

/// A creature that the Wood Elf's changeling changed into an animal (the effect 20's adder,
/// `0x5848A8`): hidden, its mind and its place in the way kept for its change back.
#[derive(Component, Clone, Debug)]
pub(crate) struct Changed {
    pub(super) mind: Box<ai::Mind>,
    pub(super) way: InTheWay,
}

impl Changed {
    /// Its place in the others' way, kept for its change back: the level it stands on.
    pub(crate) fn way(&self) -> &InTheWay {
        &self.way
    }
}

/// A creature changed into an animal as a save keeps it (#3767): its mind, kept for its change
/// back, its references by their names; its place where it stands hidden, which its sector keeps
/// (`npcs`), and its animal, which the save keeps apart (`npcs::SavedAnimal`).
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, bevy::ecs::entity::MapEntities,
)]
pub struct SavedChanged {
    #[entities]
    pub(super) mind: ai::SavedMind,
}

/// The change of `entity` as a save keeps it, if it is changed.
pub(crate) fn saved_changed(
    world: &World,
    entity: Entity,
    at: &crate::doings::Moment,
) -> Option<SavedChanged> {
    let changed = world.get::<Changed>(entity)?;
    let mind = <ai::Mind as crate::doings::Saves>::saved(&changed.mind, at)?;
    Some(SavedChanged { mind })
}

/// Changes the loaded creature `entity` again as `saved` keeps it (#3767), as [`change`] did:
/// hidden, its mind and its place in the way kept for its change back, its items gone; its
/// animal is the save's own, made again under its name (`npcs::animals_again`).
pub(crate) fn change_again(
    world: &mut World,
    entity: Entity,
    saved: SavedChanged,
    at: &crate::doings::Moment,
) {
    let Some(mind) = <ai::Mind as crate::doings::Saves>::again(saved.mind, at) else {
        return;
    };
    crate::npcs::strip(world, entity);
    let Ok(mut creature) = world.get_entity_mut(entity) else {
        return;
    };
    let Some(way) = creature.take::<InTheWay>() else {
        return;
    };
    creature.remove::<(ai::Mind, crate::npcs::Walk, crate::npcs::Strikes)>();
    creature.insert((
        Visibility::Hidden,
        Changed {
            mind: Box::new(mind),
            way,
        },
    ));
}

/// The animal that a changed creature, `original`, is for its time left (the effect 20 keyed by
/// 36, `0x795E20`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Changeling {
    #[serde(with = "crate::names::required")]
    pub(super) original: Entity,
    pub(super) left: f32,
}

impl bevy::ecs::entity::MapEntities for Changeling {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.original = mapper.get_mapped(self.original);
    }
}

/// The animal of a changed creature, which a save keeps with its creature by its name
/// (#3767): one whose creature the load finds not goes as its time is out, changing nothing
/// back.
impl crate::doings::Saves for Changeling {
    type Saved = Changeling;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A changeling's animal that stands in for its creature (the effect 20's adder, `0x5848A8`;
/// docs/re/arts.md, "The changed creature"), as [`stand_in`] made it: of its creature's side and
/// the loose farm animals' flags (`opensacred_rules::minds::Mind::changed`), and worth its
/// creature's experience, which the kill reads by the creature's stats; its own type's worth
/// kept for its drop, which reads the animal's type (`0x43AD80` at `0x559FAE`, `drops`).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct StandsIn {
    pub(crate) own: Option<fight::Worth>,
}

/// Makes each changeling's animal stand in for its creature ([`StandsIn`]) once both are there:
/// as the change makes it, and as a load makes it again with its change. So it is the hero's
/// foe by its creature's side, struck by her and her arts, and it strikes nothing: the hero's
/// look and its timer wake it to no fight, and a strike turns it not (`ai`; docs/decisions/arts.md,
/// "Changeling a stand-in for its creature").
pub(super) fn stand_in(
    mut commands: Commands,
    mut animals: Query<
        (Entity, &Changeling, &mut ai::Mind, Option<&fight::Worth>),
        Without<StandsIn>,
    >,
    creatures: Query<(&Changed, Option<&fight::Worth>)>,
) {
    for (animal, changeling, mut mind, own) in &mut animals {
        let Ok((changed, worth)) = creatures.get(changeling.original) else {
            continue;
        };
        mind.thinks.changed(changed.mind.side);
        let mut animal = commands.entity(animal);
        animal.insert(StandsIn { own: own.copied() });
        if let Some(&worth) = worth {
            animal.insert(worth);
        }
    }
}

/// `HELF_VERWANDLUNG_HIT`, which the changeling's object plays as it starts (845, `0x795E20`).
pub(super) const CHANGE_SOUND: u32 = 2064;

/// Hands the foe `from` of every creature, and the hero's target, to `to`: to the changeling's
/// animal as it stands in for its creature, and back to the creature as it changes back. The
/// original's change keeps the creature's own object, so that a target held by it still names it,
/// and its followers and the creatures that fought it fight it on (the effect 20's adder,
/// `0x5848A8`; docs/re/arts.md, "The changed creature", #4089).
pub(super) fn hand_foes(world: &mut World, from: Entity, to: Entity) {
    let mut minds = world.query::<&mut ai::Mind>();
    for mut mind in minds.iter_mut(world) {
        mind.hand_foe(from, to);
    }
    let mut attacks = world.query::<&mut crate::attack::Attack>();
    for mut attack in attacks.iter_mut(world) {
        attack.hand_target(from, to);
    }
}

/// Changes `original` into an `animal` for `seconds` (the effect 20's adder, `0x5848A8`): an
/// animal of its level and health where it stands, made peaceful and then standing in for it
/// ([`stand_in`]), it hidden, its mind and its place in the way kept, the foes it was and the
/// hero's target handed to the animal ([`hand_foes`]), with the changeling's sound there
/// ([`CHANGE_SOUND`]).
pub(super) fn change(world: &mut World, original: Entity, animal: u32, seconds: f32) {
    let (Some(at), Some(mind), Some(way), Some(health)) = (
        world.get::<Transform>(original).map(|at| at.translation),
        world.get::<ai::Mind>(original).cloned(),
        world.get::<InTheWay>(original).copied(),
        world.get::<Health>(original).copied(),
    ) else {
        return;
    };
    let Some(heights) = world.get_resource::<crate::terrain::Heights>() else {
        return;
    };
    let floor = heights
        .floor(way.level)
        .map_or(0, |(_, floor)| i32::from(floor));
    let (x, y) = crate::paths::cell_of(at.x, at.z);
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let request = crate::npcs::Spawn {
        creature: animal,
        cells: vec![(x, y)],
        floor,
        level: Some(health.level),
        rank: fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: None,
        items: Vec::new(),
    };
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("spells: {original} is not changed: {e}");
            return;
        }
        Err(e) => {
            warn!("spells: {original} is not changed: {e}");
            return;
        }
    };
    let Some(&made) = made.first() else {
        return;
    };
    info!("spells: {original} changes into {made}, a {animal}, for {seconds} s");
    // Its items are destroyed, so that it comes back without them (`0x5848A8`, #3146).
    crate::npcs::strip(world, original);
    // Its figure bursts into the changeling's sparks, falling (845, `change_sparks`).
    if let Err(e) = world.run_system_cached_with(crate::change_sparks::burst, (original, false)) {
        warn!("spells: no sparks of {original}'s change: {e}");
    }
    // The changeling's object's sound as it starts, where the creature stands
    // (`cParticleSystem_changeling`, 845, `0x795E20`: `HELF_VERWANDLUNG_HIT`).
    world.write_message(crate::sfx::PlayAt {
        sound: crate::sfx::Of::Id(CHANGE_SOUND),
        point: at,
        rate: (0.5, crate::sfx::Roll::None),
        factor: 1.0,
    });
    world.entity_mut(made).insert((
        health,
        Changeling {
            original,
            left: seconds,
        },
    ));
    hand_foes(world, original, made);
    // Effect 20 changeling clears per-vertex blood stains on the original creature (`0x5848B3`).
    world.trigger(crate::blood_stains::Wash(original));
    world
        .entity_mut(original)
        .remove::<(ai::Mind, InTheWay, crate::npcs::Walk, crate::npcs::Strikes)>()
        .insert((
            Visibility::Hidden,
            Changed {
                mind: Box::new(mind),
                way,
            },
        ));
}

/// Changes each changeling's creature back once its time is out, where the animal stands with
/// the animal's health, the animal gone and the foes it was handed back ([`hand_foes`]; the
/// effect 20's taker, `0x587F6A`). One whose animal died dies there unseen and goes, its death's
/// function run: the animal's death was its kill, its drop and its body, as the original's
/// creature dies as the animal (docs/re/arts.md, "The changed creature").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(super) fn changelings(
    mut commands: Commands,
    time: Res<Time>,
    mut animals: Query<
        (Entity, &mut Changeling, &Transform, &Health, Has<Dies>),
        Without<crate::sectors::OffTimer>,
    >,
) {
    let dt = time.delta_secs();
    for (animal, mut changeling, at, health, dead) in &mut animals {
        changeling.left -= dt;
        if !dead && changeling.left > 0.0 {
            continue;
        }
        let (original, place, health) = (changeling.original, at.translation, *health);
        commands.entity(animal).remove::<Changeling>();
        // The animal's figure bursts into the changeling's sparks, rising, before it goes
        // (845, `0x587F91`, `change_sparks`).
        commands.run_system_cached_with(crate::change_sparks::burst, (animal, true));
        if !dead {
            commands.entity(animal).despawn();
        }
        commands.queue(move |world: &mut World| {
            let Ok(mut entity) = world.get_entity_mut(original) else {
                return;
            };
            let Some(changed) = entity.take::<Changed>() else {
                return;
            };
            info!("spells: {original} changes back, dead {dead}");
            let level = changed.way.level;
            entity.insert((
                *changed.mind,
                changed.way,
                crate::npcs::PutAt { at: place, level },
            ));
            if let Some(mut kept) = entity.get_mut::<Health>() {
                kept.current = if dead {
                    0
                } else {
                    health.current.min(kept.most)
                };
            }
            if dead {
                // No one's kill, no drop, no line, no blood and no body.
                let mut dies = Dies::unkilled();
                dies.sudden = true;
                dies.vanishes = true;
                entity.insert((dies, crate::fight::Vanishes::default()));
            } else {
                entity.insert(Visibility::Inherited);
                hand_foes(world, animal, original);
                // Effect 20 changeling end clears per-vertex blood stains (`0x588039`).
                world.trigger(crate::blood_stains::Wash(original));
            }
        });
    }
}
