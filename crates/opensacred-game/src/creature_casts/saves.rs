//! The creatures' casts' objects as a save keeps them and makes them again (#3769):
//! [`SavedCastObject`], [`saved_objects`] and [`objects_again`].

use super::*;

/// A creature's cast's object as a save keeps it (#3769), as the original's save keeps its FX
/// object: its state, its references by their names, its place, and what its look is made of
/// (a homing fire's kind, a flame's spikes and whether it shows yet, a ball's variant); a load
/// makes it again there, its look anew, and leaves out one whose caster it finds not. A
/// summoning's sign and the terror sprinters' aura's look are left to their looks.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SavedCastObject {
    HomingFire {
        fire: HomingFire,
        at: Vec3,
        kind: Option<opensacred_rules::particles::HomingKind>,
        /// Its flames as they were (#3779).
        look: Option<crate::homing_fires::SavedLook>,
    },
    Flame {
        flame: Flame,
        at: Vec3,
        shows: bool,
        spikes: Option<crate::spikes::Raise>,
        /// Its spikes' look as it was (#3776).
        raised: Option<opensacred_rules::particles::Spikes>,
    },
    Summoning {
        summoning: Summoning,
        at: Vec3,
    },
    SprintersAura {
        aura: SprintersAura,
        at: Vec3,
    },
    Ball {
        ball: Ball,
        at: Vec3,
        thrown: Option<u16>,
        /// Its look as it was (#3779).
        look: Option<crate::trap_balls::SavedLook>,
    },
}

impl bevy::ecs::entity::MapEntities for SavedCastObject {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        match self {
            Self::HomingFire { fire, .. } => {
                fire.caster = mapper.get_mapped(fire.caster);
                fire.target = mapper.get_mapped(fire.target);
            }
            Self::Flame { flame, .. } => flame.caster = mapper.get_mapped(flame.caster),
            Self::Summoning { summoning, .. } => {
                summoning.caster = mapper.get_mapped(summoning.caster);
            }
            Self::SprintersAura { aura, .. } => aura.mage = mapper.get_mapped(aura.mage),
            Self::Ball { ball, .. } => ball.caster = mapper.get_mapped(ball.caster),
        }
    }
}

impl SavedCastObject {
    /// Its caster, whom the load must find.
    pub(super) fn caster(&self) -> Entity {
        match self {
            Self::HomingFire { fire, .. } => fire.caster,
            Self::Flame { flame, .. } => flame.caster,
            Self::Summoning { summoning, .. } => summoning.caster,
            Self::SprintersAura { aura, .. } => aura.mage,
            Self::Ball { ball, .. } => ball.caster,
        }
    }
}

/// The creatures' casts' objects in `world` as a save keeps them (#3769).
pub(crate) fn saved_objects(world: &mut World) -> Vec<SavedCastObject> {
    let mut objects = Vec::new();
    let mut fires = world.query::<(
        Entity,
        &HomingFire,
        &Transform,
        Option<&crate::homing_fires::Flames>,
    )>();
    objects.extend(fires.iter(world).map(|(entity, fire, at, flames)| {
        SavedCastObject::HomingFire {
            fire: fire.clone(),
            at: at.translation,
            kind: flames.map(|flames| flames.0),
            look: crate::homing_fires::saved_look(world, entity),
        }
    }));
    let mut flames = world.query::<(
        &Flame,
        &Transform,
        Option<&Visibility>,
        Option<&crate::spikes::Raise>,
    )>();
    objects.extend(
        flames
            .iter(world)
            .map(|(flame, at, shown, spikes)| SavedCastObject::Flame {
                flame: flame.clone(),
                at: at.translation,
                shows: shown.is_some_and(|shown| *shown != Visibility::Hidden),
                spikes: spikes.copied(),
                raised: spikes.and_then(|spikes| crate::spikes::saved_spikes(world, spikes.ground)),
            }),
    );
    let mut summonings = world.query::<(&Summoning, &Transform)>();
    objects.extend(
        summonings
            .iter(world)
            .map(|(summoning, at)| SavedCastObject::Summoning {
                summoning: *summoning,
                at: at.translation,
            }),
    );
    let mut auras = world.query::<(&SprintersAura, &Transform)>();
    objects.extend(
        auras
            .iter(world)
            .map(|(aura, at)| SavedCastObject::SprintersAura {
                aura: aura.clone(),
                at: at.translation,
            }),
    );
    let mut balls = world.query::<(
        Entity,
        &Ball,
        &Transform,
        Option<&crate::trap_balls::Thrown>,
    )>();
    objects.extend(
        balls
            .iter(world)
            .map(|(entity, ball, at, thrown)| SavedCastObject::Ball {
                ball: ball.clone(),
                at: at.translation,
                thrown: thrown.map(|thrown| thrown.0),
                look: crate::trap_balls::saved_look(world, entity),
            }),
    );
    objects
}

/// Makes a loaded save's casts' objects again where they were (#3769), each going on as it
/// went, its look anew.
pub(crate) fn objects_again(world: &mut World, objects: Vec<SavedCastObject>) {
    for object in objects {
        if crate::names::found(Some(object.caster())).is_none() {
            continue;
        }
        let gone = DespawnOnExit(AppState::InGame);
        match object {
            SavedCastObject::HomingFire {
                fire,
                at,
                kind,
                look,
            } => {
                let mut made = world.spawn((
                    fire,
                    Transform::from_translation(at),
                    Visibility::Inherited,
                    gone,
                ));
                if let Some(kind) = kind {
                    made.insert(crate::homing_fires::Flames(kind));
                }
                if let Some(look) = look {
                    made.insert(crate::fx::Resumes(look));
                }
            }
            SavedCastObject::Flame {
                flame,
                at,
                shows,
                spikes,
                raised,
            } => {
                let mut made = world.spawn((
                    flame,
                    Transform::from_translation(at),
                    if shows {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                    gone,
                ));
                if let Some(spikes) = spikes {
                    made.insert(spikes);
                }
                if let Some(raised) = raised {
                    made.insert(crate::fx::Resumes(raised));
                }
            }
            SavedCastObject::Summoning { summoning, at } => {
                world.spawn((summoning, Transform::from_translation(at), gone));
            }
            SavedCastObject::SprintersAura { aura, at } => {
                world.spawn((aura, Transform::from_translation(at), gone));
            }
            SavedCastObject::Ball {
                ball,
                at,
                thrown,
                look,
            } => {
                let mut made = world.spawn((
                    ball,
                    Transform::from_translation(at),
                    Visibility::Inherited,
                    gone,
                ));
                if let Some(thrown) = thrown {
                    made.insert(crate::trap_balls::Thrown(thrown));
                }
                if let Some(look) = look {
                    made.insert(crate::fx::Resumes(look));
                }
            }
        }
    }
}
