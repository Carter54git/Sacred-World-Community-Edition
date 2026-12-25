//! The spells' objects as a save keeps them: [`SavedSpellObject`], their states ([`SpellObject`])
//! and looks ([`SpellLook`]), kept by [`saved_objects`] and made again by [`objects_again`].

use super::*;

/// A spell's object as a save keeps it (#3770, the epic #3753), as the original's save keeps
/// its FX object (docs/re/saves.md, "What a load gives back of the doings"): its state with its
/// references by their names, its place where it has one, whether it is hidden yet, and its
/// loop; a load makes it again there once the creatures are back, and leaves out one whose
/// caster it finds not. Its look is its looks' to give back (#3774–#3779).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedSpellObject {
    pub(super) object: SpellObject,
    pub(super) at: Option<Vec3>,
    pub(super) hidden: bool,
    pub(super) hum: Option<u32>,
    /// Its look, which a load gives it again (#3775).
    pub(super) look: Option<SpellLook>,
}

/// The look of a spell's object as a save keeps it with the object (#3775): each module's own.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SpellLook {
    HolyLight(crate::holy_lights::SavedLook),
    LightBlades(crate::light_blades::SavedLook),
    MagicLight(crate::magic_lights::SavedLook),
    Choir(crate::choirs::SavedLook),
    Iceberg(crate::icebergs::SavedLook),
    /// The Wood Elf's, the Dark Elf's and the Vampiress's objects' looks (#3776), and the Dwarf's
    /// mines' and the Daemon's tentacles'.
    KillerPlant(opensacred_rules::particles::KillerPlant),
    Tentacle(opensacred_rules::particles::Tentacle),
    TentacleAura(opensacred_rules::particles::TentacleAura),
    Mine(opensacred_rules::particles::DwarfMine),
    MineSign(opensacred_rules::particles::MineSign),
    LostSoul(crate::lost_souls::SavedLook),
    /// The Daemon's objects' and the fire skins' looks (#3777).
    DemonFire(opensacred_rules::particles::DemonFire),
    // Its last none: a save of the version 127 or older keeps there the place before, which
    // nothing reads.
    HellDisk(opensacred_rules::particles::HellDisk, Vec3, Option<Vec3>),
    HellScream(crate::hell_screams::SavedLook),
    Purgatory(crate::purgatories::SavedLook),
    FireSkin(crate::fire_skins::SavedLook),
    /// The Dark Elf's traps' balls' and landings' looks (#3779).
    TrapBall(crate::trap_balls::SavedLook),
    Landing(crate::trap_landings::SavedLook),
}

impl bevy::ecs::entity::MapEntities for SpellLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        match self {
            Self::HolyLight(look) => look.map_entities(mapper),
            Self::LightBlades(look) => look.map_entities(mapper),
            Self::MagicLight(look) => look.map_entities(mapper),
            Self::Choir(look) => look.map_entities(mapper),
            Self::Iceberg(look) => look.map_entities(mapper),
            Self::KillerPlant(_)
            | Self::Tentacle(_)
            | Self::TentacleAura(_)
            | Self::Mine(_)
            | Self::MineSign(_)
            | Self::LostSoul(_)
            | Self::DemonFire(_)
            | Self::HellDisk(..)
            | Self::HellScream(_)
            | Self::Purgatory(_)
            | Self::TrapBall(_)
            | Self::Landing(_) => {}
            Self::FireSkin(look) => look.map_entities(mapper),
        }
    }
}

/// The look of the spell's object `object` as a save keeps it, if it has one.
pub(super) fn look_of(world: &World, object: Entity) -> Option<SpellLook> {
    crate::holy_lights::saved_look(world, object)
        .map(SpellLook::HolyLight)
        .or_else(|| crate::light_blades::saved_look(world, object).map(SpellLook::LightBlades))
        .or_else(|| crate::magic_lights::saved_look(world, object).map(SpellLook::MagicLight))
        .or_else(|| crate::choirs::saved_look(world, object).map(SpellLook::Choir))
        .or_else(|| crate::icebergs::saved_look(world, object).map(SpellLook::Iceberg))
        .or_else(|| crate::killer_plants::saved_look(world, object).map(SpellLook::KillerPlant))
        .or_else(|| crate::tentacles::saved_tentacle(world, object).map(SpellLook::Tentacle))
        .or_else(|| crate::tentacles::saved_aura(world, object).map(SpellLook::TentacleAura))
        .or_else(|| crate::mines::saved_mine(world, object).map(SpellLook::Mine))
        .or_else(|| crate::mines::saved_sign(world, object).map(SpellLook::MineSign))
        .or_else(|| crate::lost_souls::saved_look(world, object).map(SpellLook::LostSoul))
        .or_else(|| crate::demon_fires::saved_look(world, object).map(SpellLook::DemonFire))
        .or_else(|| {
            crate::hell_disks::saved_look(world, object)
                .map(|(look, place)| SpellLook::HellDisk(look, place, None))
        })
        .or_else(|| crate::hell_screams::saved_look(world, object).map(SpellLook::HellScream))
        .or_else(|| crate::purgatories::saved_look(world, object).map(SpellLook::Purgatory))
        .or_else(|| crate::fire_skins::saved_look(world, object).map(SpellLook::FireSkin))
        .or_else(|| crate::trap_balls::saved_look(world, object).map(SpellLook::TrapBall))
        .or_else(|| crate::trap_landings::saved_look(world, object).map(SpellLook::Landing))
}

/// Gives the loaded object `object` its look as the save kept it.
pub(super) fn look_again(object: &mut EntityWorldMut<'_>, look: SpellLook) {
    match look {
        SpellLook::HolyLight(look) => crate::holy_lights::look_again(object, look),
        SpellLook::LightBlades(look) => crate::light_blades::look_again(object, look),
        SpellLook::MagicLight(look) => crate::magic_lights::look_again(object, look),
        SpellLook::Choir(look) => crate::choirs::look_again(object, look),
        SpellLook::Iceberg(look) => crate::icebergs::look_again(object, look),
        SpellLook::KillerPlant(look) => crate::killer_plants::look_again(object, look),
        SpellLook::LostSoul(look) => crate::lost_souls::look_again(object, look),
        SpellLook::Tentacle(look) => {
            object.insert(crate::fx::Resumes(look));
        }
        SpellLook::TentacleAura(look) => {
            object.insert(crate::fx::Resumes(look));
        }
        SpellLook::Mine(look) => {
            object.insert(crate::fx::Resumes(look));
        }
        SpellLook::MineSign(look) => {
            object.insert(crate::fx::Resumes(look));
        }
        SpellLook::DemonFire(look) => {
            object.insert(crate::fx::Resumes(look));
        }
        SpellLook::HellDisk(look, place, _) => {
            object.insert(crate::fx::Resumes((look, place)));
        }
        SpellLook::HellScream(look) => crate::hell_screams::look_again(object, look),
        SpellLook::Purgatory(look) => crate::purgatories::look_again(object, look),
        SpellLook::FireSkin(look) => crate::fire_skins::look_again(object, look),
        SpellLook::TrapBall(look) => {
            object.insert(crate::fx::Resumes(look));
        }
        SpellLook::Landing(look) => crate::trap_landings::look_again(object, look),
    }
}

/// The spells' objects that a save keeps ([`SavedSpellObject`]).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum SpellObject {
    /// An aura, its classes by its key where its area gives them, with its trap's factor, its
    /// gust's disarming, its thorn and its tentacle.
    Aura {
        aura: Aura,
        area: bool,
        trap_factor: Option<f32>,
        disarms: Option<u32>,
        thorn: Option<Thorn>,
        tentacle: Option<Tentacle>,
    },
    /// A disk, and whether it is the Daemon's hell disk.
    Disk {
        disk: Disk,
        hell_disk: bool,
    },
    Frosting(Frosting),
    Meteor(Meteor),
    Chain(Chain),
    Flame(Flame),
    /// The banishing circle's zone, the Dark Elf's trap's ball in flight and the traps that it
    /// lays: the pentagram, the confusion and the fog (#3771).
    Banishing(Banishing),
    Ball(Ball),
    Pentagram(Pentagram),
    Confusion(Confusion),
    Fog(Fog),
    /// The Daemon's tentacles' aura and her demon fire with its fading, and the Dwarf's sign of
    /// his mines and the mines it laid (#3772).
    TentacleAura(TentacleAura),
    DemonFire {
        fire: DemonFire,
        fades: Option<f32>,
    },
    MineSign(MineSign),
    Mine(Mine),
    /// A mine's or a bomb trap's blast yet to strike.
    Blast(Blast),
}

impl bevy::ecs::entity::MapEntities for SavedSpellObject {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        if let Some(look) = &mut self.look {
            look.map_entities(mapper);
        }
        let mut map = |entity: &mut Entity| *entity = mapper.get_mapped(*entity);
        match &mut self.object {
            SpellObject::Aura { aura, .. } => {
                map(&mut aura.caster);
                aura.follows.iter_mut().for_each(&mut map);
            }
            SpellObject::Disk { disk, .. } => {
                map(&mut disk.caster);
                disk.target.iter_mut().for_each(&mut map);
                disk.last.iter_mut().for_each(&mut map);
            }
            SpellObject::Frosting(_) => {}
            SpellObject::Meteor(meteor) => map(&mut meteor.caster),
            SpellObject::Chain(chain) => {
                map(&mut chain.caster);
                map(&mut chain.last);
                chain.first.iter_mut().for_each(&mut map);
            }
            SpellObject::Flame(flame) => map(&mut flame.caster),
            SpellObject::Ball(ball) => map(&mut ball.caster),
            SpellObject::Pentagram(pentagram) => map(&mut pentagram.caster),
            SpellObject::TentacleAura(aura) => map(&mut aura.bearer),
            SpellObject::MineSign(sign) => map(&mut sign.caster),
            SpellObject::Mine(mine) => map(&mut mine.caster),
            SpellObject::Blast(blast) => map(&mut blast.caster),
            SpellObject::Banishing(_)
            | SpellObject::Confusion(_)
            | SpellObject::Fog(_)
            | SpellObject::DemonFire { .. } => {}
        }
    }
}

impl SpellObject {
    /// Its caster, whom the load must find; none for a zone, which has none.
    pub(super) fn caster(&self) -> Option<Entity> {
        match self {
            Self::Aura { aura, .. } => Some(aura.caster),
            Self::Disk { disk, .. } => Some(disk.caster),
            Self::Frosting(_) => None,
            Self::Meteor(meteor) => Some(meteor.caster),
            Self::Chain(chain) => Some(chain.caster),
            Self::Flame(flame) => Some(flame.caster),
            Self::Ball(ball) => Some(ball.caster),
            Self::Pentagram(pentagram) => Some(pentagram.caster),
            Self::TentacleAura(aura) => Some(aura.bearer),
            Self::MineSign(sign) => Some(sign.caster),
            Self::Mine(mine) => Some(mine.caster),
            Self::Blast(blast) => Some(blast.caster),
            Self::Banishing(_) | Self::Confusion(_) | Self::Fog(_) | Self::DemonFire { .. } => None,
        }
    }
}

/// The parts of a spell's object beside its state: its place, whether it is hidden, its loop.
pub(super) type ObjectParts<'a> = (
    Option<&'a Transform>,
    Option<&'a Visibility>,
    Option<&'a crate::hums::Hum>,
);

/// A spell's object as a save keeps it, of its state `object` and its parts, including its sound
/// loop (docs/decisions/saves.md, "Effect loops sound again after a load").
pub(super) fn kept(object: SpellObject, (at, shown, hum): ObjectParts<'_>) -> SavedSpellObject {
    SavedSpellObject {
        object,
        at: at.map(|at| at.translation),
        hidden: shown.is_some_and(|shown| *shown == Visibility::Hidden),
        hum: hum.map(|hum| hum.0),
        look: None,
    }
}

/// The spells' objects in `world` as a save keeps them (#3770).
pub(crate) fn saved_objects(world: &mut World) -> Vec<SavedSpellObject> {
    let mut objects = Vec::new();
    let mut auras = world.query::<(
        Entity,
        &Aura,
        (
            Option<&TrapFactor>,
            Option<&Disarms>,
            Option<&Thorn>,
            Option<&Tentacle>,
        ),
        (
            Option<&Transform>,
            Option<&Visibility>,
            Option<&crate::hums::Hum>,
        ),
    )>();
    objects.extend(auras.iter(world).map(
        |(entity, aura, (factor, disarms, thorn, tentacle), parts)| {
            let mut saved = kept(
                SpellObject::Aura {
                    aura: aura.clone(),
                    area: !aura.classes.is_empty(),
                    trap_factor: factor.map(|factor| factor.0),
                    disarms: disarms.map(|disarms| disarms.0),
                    thorn: thorn.copied(),
                    tentacle: tentacle.copied(),
                },
                parts,
            );
            saved.look = look_of(world, entity);
            saved
        },
    ));
    macro_rules! each {
        ($kind:ident) => {
            let mut found = world.query::<(
                Entity,
                &$kind,
                (
                    Option<&Transform>,
                    Option<&Visibility>,
                    Option<&crate::hums::Hum>,
                ),
            )>();
            objects.extend(found.iter(world).map(|(entity, object, parts)| {
                let mut saved = kept(SpellObject::$kind(object.clone()), parts);
                saved.look = look_of(world, entity);
                saved
            }));
        };
    }
    let mut disks = world.query::<(
        Entity,
        &Disk,
        Has<HellDisk>,
        (
            Option<&Transform>,
            Option<&Visibility>,
            Option<&crate::hums::Hum>,
        ),
    )>();
    objects.extend(disks.iter(world).map(|(entity, disk, hell_disk, parts)| {
        let mut saved = kept(
            SpellObject::Disk {
                disk: disk.clone(),
                hell_disk,
            },
            parts,
        );
        saved.look = look_of(world, entity);
        saved
    }));
    let mut fires = world.query::<(
        Entity,
        &DemonFire,
        Option<&Fades>,
        (
            Option<&Transform>,
            Option<&Visibility>,
            Option<&crate::hums::Hum>,
        ),
    )>();
    objects.extend(fires.iter(world).map(|(entity, fire, fades, parts)| {
        let mut saved = kept(
            SpellObject::DemonFire {
                fire: *fire,
                fades: fades.map(|fades| fades.0),
            },
            parts,
        );
        saved.look = look_of(world, entity);
        saved
    }));
    each!(Frosting);
    each!(Meteor);
    each!(Chain);
    each!(Flame);
    each!(Banishing);
    each!(Ball);
    each!(Pentagram);
    each!(Confusion);
    each!(Fog);
    each!(TentacleAura);
    each!(MineSign);
    each!(Mine);
    each!(Blast);
    objects
}

/// Makes a loaded save's spells' objects again (#3770), each going on as it went.
pub(crate) fn objects_again(world: &mut World, objects: Vec<SavedSpellObject>) {
    for saved in objects {
        if saved
            .object
            .caster()
            .is_some_and(|caster| crate::names::found(Some(caster)).is_none())
        {
            continue;
        }
        let mut made = world.spawn(DespawnOnExit(AppState::InGame));
        if let Some(at) = saved.at {
            made.insert((
                Transform::from_translation(at),
                if saved.hidden {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
            ));
        }
        // docs/decisions/saves.md, "Effect loops sound again after a load".
        if let Some(sound) = saved.hum {
            made.insert(crate::hums::Hum(sound));
        }
        if let Some(look) = saved.look {
            look_again(&mut made, look);
        }
        match saved.object {
            SpellObject::Aura {
                mut aura,
                area,
                trap_factor,
                disarms,
                thorn,
                tentacle,
            } => {
                if area {
                    aura.classes = spells::area(aura.key).map_or(&[], |area| area.classes);
                }
                made.insert(aura);
                if let Some(factor) = trap_factor {
                    made.insert(TrapFactor(factor));
                }
                if let Some(level) = disarms {
                    made.insert(Disarms(level));
                }
                if let Some(thorn) = thorn {
                    made.insert(thorn);
                }
                if let Some(tentacle) = tentacle {
                    made.insert(tentacle);
                }
            }
            SpellObject::Disk { disk, hell_disk } => {
                made.insert(disk);
                if hell_disk {
                    made.insert(HellDisk);
                }
            }
            SpellObject::Frosting(frosting) => {
                made.insert(frosting);
            }
            SpellObject::Meteor(meteor) => {
                made.insert(meteor);
            }
            SpellObject::Chain(chain) => {
                made.insert(chain);
            }
            SpellObject::Flame(flame) => {
                made.insert(flame);
            }
            SpellObject::Banishing(zone) => {
                made.insert(zone);
            }
            SpellObject::Ball(ball) => {
                // Its look's variant, as it was thrown (`throw_trap`).
                made.insert((crate::trap_balls::Thrown(ball.art), ball));
            }
            SpellObject::Pentagram(pentagram) => {
                made.insert(pentagram);
            }
            SpellObject::Confusion(confusion) => {
                made.insert(confusion);
            }
            SpellObject::Fog(fog) => {
                made.insert(fog);
            }
            SpellObject::TentacleAura(aura) => {
                made.insert(aura);
            }
            SpellObject::DemonFire { fire, fades } => {
                made.insert(fire);
                if let Some(left) = fades {
                    made.insert(Fades(left));
                }
            }
            SpellObject::MineSign(sign) => {
                made.insert(sign);
            }
            SpellObject::Mine(mine) => {
                made.insert(mine);
            }
            SpellObject::Blast(blast) => {
                made.insert(blast);
            }
        }
    }
}
