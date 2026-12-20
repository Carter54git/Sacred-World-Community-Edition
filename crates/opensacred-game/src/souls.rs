//! The souls of the bodies that vanish, and the Dark Elf's soulcatcher 1044 (#757; docs/re/arts.md,
//! "The Dark Elf's"): each body that vanishes as it has lain its time (`bodies`, `0x541491`) makes
//! its soul (780 by the FX event `0xC`), which homes on the Dark Elf where his 1044 holds within 550
//! of it (the object 869, `0x5FF7C0`; [`catches`]), and else rises where it lay, homing on nothing (#3133;
//! the class 5, the fire ghoul and the bodies held lying never vanish so). A homing soul flies toward
//! him at `⌊10·t⌋` units a second, `t` its age, and as it
//! reaches him, nearer than his size and its own, heals him `10 + 30·L` up to his most health
//! with the effect 30 for 1 s (`opensacred_rules::arts::soul_speed`, `soul_heals`); a soul ends at
//! a cell that may not be walked on, without him, or unreached after 10 s. It flies from the
//! creature's feet to his neck (`0x44CBB0`), its look the creature's figure in sparks
//! (`soul_sparks`, #1092).
//! A soul that reaches him, or that a cell stops, fades and, once its particles are gone, signals
//! his soulcatcher's object, which plays `DELF_SOULCATCHER_ABSORP` (#1173; [`ABSORBED_AFTER`]).

use bevy::prelude::*;
use opensacred_rules::arts::{SOUL_REACH, SOUL_SIZE, SOULCATCHER, soul_heals, soul_speed};
use opensacred_rules::particles::SOUL_SECONDS;

use crate::arts::HeroArts;
use crate::effects::Effects;
use crate::fight::{Experience, Health};
use crate::frame::{Playing, Step};
use crate::game::AppState;
use crate::hero::Body;
use crate::terrain::{Heights, Level};
use crate::{arrows, paths};

/// The bones a soul flies to (`0x44CBB0` of the bone 3): his neck, else his root.
const NECK: [&str; 2] = [crate::making::NECK, "__Root"];

/// How long after a soul reaches him the soulcatcher's object plays its absorption, in seconds:
/// the soul's particles fade at 250 of their alpha's 255 a second (its state 2, `0x5AE42C`), and
/// once none is left it asks the object for its action 8 (`0x76CA78`, `0x5B5653`), which plays
/// `DELF_SOULCATCHER_ABSORP` once (`0x76A8F7`). **Hypothesis**: the request and the soul's end fall
/// in one update on another thread, so that the original may not always sound it.
const ABSORBED_AFTER: f32 = 255.0 / 250.0;
const ABSORBED: u32 = 2069;

/// Whether `effects` hold the Dark Elf's soulcatcher: the effect 35 that his 1044 gives him for
/// the life of its object 869, which the souls and the dying look for (`0x5FF7C0`), not the effect
/// 35 by which other spells lock themselves on their bearers (`opensacred_rules::spells::BORNE`,
/// keyed by those spells; #5392).
pub(crate) fn catches(effects: &Effects) -> bool {
    effects.holds_keyed(SOULCATCHER, 1044)
}

/// A soul on its way to the Dark Elf: his entity, its level, its age in seconds and the health it
/// gives him.
#[derive(Component)]
struct Soul {
    to: Entity,
    level: Level,
    age: f32,
    heals: u32,
}

/// A soul that reached the Dark Elf, or that a cell stopped, fading: his entity, and the seconds
/// until his soulcatcher absorbs it.
#[derive(Component)]
struct Fading {
    to: Entity,
    left: f32,
}

/// A soul on its way to the Dark Elf as a save keeps it (#3809, the epic #3753): its place, him
/// by his name, its level, its age, the health it gives him, and its look; a load sends it on
/// again from there.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedSoul {
    at: Vec3,
    #[serde(with = "crate::names::required")]
    to: Entity,
    level: Level,
    age: f32,
    heals: u32,
    look: Option<crate::soul_sparks::SavedLook>,
}

impl bevy::ecs::entity::MapEntities for SavedSoul {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.to = mapper.get_mapped(self.to);
    }
}

/// A soul fading as a save keeps it (#3809): him by his name, and the seconds until his
/// soulcatcher absorbs it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedFading {
    #[serde(with = "crate::names::required")]
    to: Entity,
    left: f32,
}

impl bevy::ecs::entity::MapEntities for SavedFading {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.to = mapper.get_mapped(self.to);
    }
}

/// The souls in `world` as a save keeps them (#3809): those on their way and those fading.
pub(crate) fn saved(world: &mut World) -> (Vec<SavedSoul>, Vec<SavedFading>) {
    let mut souls = world.query::<(Entity, &Soul, &Transform)>();
    let flying = souls
        .iter(world)
        .map(|(entity, soul, at)| SavedSoul {
            at: at.translation,
            to: soul.to,
            level: soul.level,
            age: soul.age,
            heals: soul.heals,
            look: crate::soul_sparks::saved_look(world, entity),
        })
        .collect();
    let mut fading = world.query::<&Fading>();
    let fading = fading
        .iter(world)
        .map(|soul| SavedFading {
            to: soul.to,
            left: soul.left,
        })
        .collect();
    (flying, fading)
}

/// Sends a loaded save's souls on again and fades its fading ones on (#3809); one whose Dark Elf
/// the load finds not is left out.
pub(crate) fn again(world: &mut World, (souls, fading): (Vec<SavedSoul>, Vec<SavedFading>)) {
    for saved in souls {
        if crate::names::found(Some(saved.to)).is_none() {
            continue;
        }
        let mut soul = world.spawn((
            Transform::from_translation(saved.at),
            Soul {
                to: saved.to,
                level: saved.level,
                age: saved.age,
                heals: saved.heals,
            },
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(look) = saved.look {
            crate::soul_sparks::look_again(&mut soul, look);
        }
    }
    for saved in fading {
        if crate::names::found(Some(saved.to)).is_none() {
            continue;
        }
        world.spawn((
            Fading {
                to: saved.to,
                left: saved.left,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// A body that vanishes as it has lain its time (`0x53ECA0`'s lying step, `0x541491`): the body,
/// whose figure its soul takes, where it lies and on which level.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Vanished {
    pub(crate) body: Entity,
    pub(crate) at: Vec3,
    pub(crate) level: Level,
}

/// Sends the soul of each body that vanishes: to the hero where his 1044 holds ([`catches`]) within
/// [`SOUL_REACH`] of it on its level (`0x5ABB20`, #4397), of the health that his 1044 at its level
/// in play gives, else rising where it lay, homing on nothing.
fn catch(
    mut commands: Commands,
    mut vanished: MessageReader<Vanished>,
    arts: Option<Res<HeroArts>>,
    experience: Res<Experience>,
    heroes: Query<(Entity, &Transform, &Body, &Effects)>,
) {
    let catcher = arts.as_deref().and_then(|arts| {
        let (hero, at, body, _) = heroes.iter().find(|(.., effects)| catches(effects))?;
        let level = arts.arts.level_in_play(
            1044,
            opensacred_rules::arts::Creature {
                kind: arts.kind,
                level: experience.level,
                player: true,
            },
        );
        let spell = arts.tables.spells.iter().find(|spell| spell.id == 47)?;
        let heals = soul_heals(spell, level.unwrap_or(1));
        Some((hero, at.translation, body.level(), heals))
    });
    for &Vanished {
        body: from,
        at,
        level: lies_on,
    } in vanished.read()
    {
        let home = catcher.filter(|&(_, to, level, _)| homes((at, lies_on), (to, level)));
        // It leaves the body's place at its height (`0x5A46B3`).
        let mut soul = commands.spawn((
            Transform::from_translation(at),
            crate::soul_sparks::Sparks {
                from,
                rising: home.is_none(),
            },
            DespawnOnExit(AppState::InGame),
        ));
        if let Some((hero, _, level, heals)) = home {
            debug!("souls: a soul for {hero} of {heals} from {at:?}");
            soul.insert(Soul {
                to: hero,
                level,
                age: 0.0,
                heals,
            });
        }
    }
}

/// Whether a soul that leaves `at` on `level` homes on a soulcatcher at `to` on `on`: within
/// [`SOUL_REACH`] of it on its own level (`0x5ABB20` through `0x5FF7C0`, #4397).
fn homes((at, level): (Vec3, Level), (to, on): (Vec3, Level)) -> bool {
    level == on && (at - to).xz().length() < SOUL_REACH
}

/// Flies each soul toward the hero's neck and heals him as it reaches him (`0x5A7BB2`,
/// `0x5ABD80`'s case `0x30C`); one that a cell stops fades without healing him (`0x5A7DA8`), and
/// one past [`SOUL_SECONDS`] ends unseen, neither healing him nor absorbed (`0x76C9D0`).
fn home(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    mut souls: Query<(Entity, &mut Soul, &mut Transform), Without<Body>>,
    mut heroes: Query<(&Transform, &mut Health, Option<&mut Effects>), With<Body>>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
) {
    let dt = time.delta_secs();
    for (entity, mut soul, mut transform) in &mut souls {
        let Ok((at, mut health, effects)) = heroes.get_mut(soul.to) else {
            commands.entity(entity).despawn();
            continue;
        };
        soul.age += dt;
        // Past its time it ends where it is, before its strike: no heal and no absorption.
        if soul.age > SOUL_SECONDS {
            debug!("souls: {entity} ends unreached after {SOUL_SECONDS} s");
            commands.entity(entity).despawn();
            continue;
        }
        let here = transform.translation.xz();
        let offset = at.translation.xz() - here;
        // He reaches it within his size and its own (the heroes' 50).
        if offset.length() < arrows::size(0) + SOUL_SIZE {
            health.current = (health.current + soul.heals).min(health.most);
            // Its effect 30 of the values 0 keyed by 100, a cure, adds nothing (#3139).
            if let Some(mut effects) = effects {
                effects.cure(crate::effects::HEAL_CURES);
            }
            debug!(
                "souls: {entity} heals {} by {}, health {}/{}",
                soul.to, soul.heals, health.current, health.most
            );
            commands.entity(entity).despawn();
            commands.spawn((
                Fading {
                    to: soul.to,
                    left: ABSORBED_AFTER,
                },
                DespawnOnExit(AppState::InGame),
            ));
            continue;
        }
        let neck = crate::making::bone(soul.to, &NECK, &children, (&bones, &worn))
            .unwrap_or(at.translation);
        let way = neck - transform.translation;
        let step = (soul_speed(soul.age) * dt).min(way.length());
        let next = transform.translation + way.normalize_or_zero() * step;
        if !heights.walkable_on(paths::cell_of(next.x, next.z), soul.level) {
            commands.entity(entity).despawn();
            commands.spawn((
                Fading {
                    to: soul.to,
                    left: ABSORBED_AFTER,
                },
                DespawnOnExit(AppState::InGame),
            ));
            continue;
        }
        transform.translation = next;
    }
}

/// The soulcatcher's absorption of each soul faded out, at the Dark Elf while his 1044 holds:
/// its sound, and its twirls' swelling (`soulcatchers`).
fn absorb(
    mut commands: Commands,
    time: Res<Time>,
    mut fading: Query<(Entity, &mut Fading)>,
    heroes: Query<&Effects, With<Body>>,
    (mut sounds, mut absorbed): (
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::soulcatchers::Absorbs>,
    ),
) {
    for (entity, mut soul) in &mut fading {
        soul.left -= time.delta_secs();
        if soul.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        if heroes.get(soul.to).is_ok_and(catches) {
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(ABSORBED),
                at: Some(soul.to),
                rate: (0.5, crate::sfx::Roll::None),
            });
            absorbed.write(crate::soulcatchers::Absorbs(soul.to));
        }
    }
}

/// The Dark Elf's souls.
pub struct SoulsPlugin;

impl Plugin for SoulsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Vanished>().add_systems(
            Update,
            (catch, home, absorb)
                .chain()
                .after(Step::Npcs)
                .in_set(Playing),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_soul_homes_on_a_soulcatcher_on_its_level_alone() {
        // `0x5ABB20` (#4397): within its reach on its own level, none upstairs.
        let at = Vec3::ZERO;
        let near = Vec3::new(SOUL_REACH - 1.0, 0.0, 0.0);
        assert!(homes((at, None), (near, None)));
        assert!(!homes((at, None), (near, Some((0, 0, 1)))));
        assert!(!homes((at, Some((0, 0, 1))), (near, None)));
        assert!(!homes((at, None), (Vec3::new(SOUL_REACH, 0.0, 0.0), None)));
    }

    #[test]
    fn the_souls_take_the_dark_elfs_1044_alone_for_a_soulcatcher() {
        use opensacred_rules::{fight::Effect, spells::BORNE};
        let effect = |art| Effect {
            id: SOULCATCHER,
            whole: 0,
            value: 0.0,
            art,
            level: 0,
        };
        // The Dwarf under the mines' sign 56, which locks it with its effect 35 (#5392).
        let mut dwarf = Effects::default();
        assert_eq!(BORNE, SOULCATCHER);
        dwarf.add(effect(56), 10_000.0);
        assert!(!catches(&dwarf));
        let mut elf = Effects::default();
        elf.add(effect(1044), 40.0);
        assert!(catches(&elf));
    }

    /// The sector (0, 0) of open ground, every cell walked on.
    fn open_ground() -> Heights {
        use opensacred_data::world::{Cell, SIDE, Sector};
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    /// A world of open ground and a frame's time, with a Dark Elf at `at` of 100 of 1,000 health,
    /// and a soul of 70 that left `from` for him: the world, him and the soul.
    fn flying(at: Vec3, from: Vec3) -> (World, Entity, Entity) {
        let mut world = World::new();
        world.insert_resource(open_ground());
        world.init_resource::<Time>();
        let elf = world
            .spawn((
                Body::standing(),
                Health {
                    current: 100,
                    most: 1000,
                    level: 10,
                },
                Transform::from_translation(at),
            ))
            .id();
        let soul = world
            .spawn((
                Soul {
                    to: elf,
                    level: None,
                    age: 0.0,
                    heals: 70,
                },
                Transform::from_translation(from),
            ))
            .id();
        (world, elf, soul)
    }

    /// Runs `home` a frame of `seconds` on: where the soul `soul` is then.
    fn flown(world: &mut World, soul: Entity, seconds: f32) -> Vec3 {
        use bevy::ecs::system::RunSystemOnce;
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(seconds));
        world.run_system_once(home).unwrap();
        world.get::<Transform>(soul).unwrap().translation
    }

    #[test]
    fn a_soul_flies_to_the_dark_elf_at_ten_units_a_second_for_each_second_of_its_age() {
        // `0x5A7BB2`, `0x76C9D0` (docs/re/effects.md, "The souls"): its speed `⌊10·t⌋`, its age
        // `t` taken after the frame's time; a frame of 0.25 s at the ages 0.25 to 2 goes
        // `⌊2.5⌋`, `⌊5⌋`, `⌊7.5⌋`, … times 0.25.
        let start = Vec3::new(100.0, 0.0, 100.0);
        let (mut world, _, soul) = flying(Vec3::new(100.0, 0.0, 3000.0), start);
        let mut at = start;
        for step in [0.5, 1.25, 1.75, 2.5, 3.0, 3.75, 4.25, 5.0] {
            let next = flown(&mut world, soul, 0.25);
            assert!(
                (next - at - Vec3::Z * step).length() < 1e-3,
                "{step}: {at} to {next}"
            );
            at = next;
        }
    }

    #[test]
    fn a_soul_flies_to_the_dark_elfs_neck_else_his_root() {
        // `0x44CBB0` of the bone 3 (docs/re/effects.md, "The souls"): `Bip01 Neck`, else the
        // bone 0 `__Root`.
        let start = Vec3::new(100.0, 0.0, 100.0);
        let at = Vec3::new(1000.0, 0.0, 100.0);
        let root = ("__Root", 20.0);
        let neck = (crate::making::NECK, 80.0);
        for (bones, height) in [(&[root][..], 20.0), (&[root, neck][..], 80.0)] {
            let (mut world, elf, soul) = flying(at, start);
            for &(name, rise) in bones {
                let bone = world
                    .spawn((
                        Name::new(name),
                        GlobalTransform::from_translation(at + Vec3::Y * rise),
                    ))
                    .id();
                world.entity_mut(elf).add_child(bone);
            }
            let way = (flown(&mut world, soul, 0.25) - start).normalize();
            let toward = (at + Vec3::Y * height - start).normalize();
            assert!((way - toward).length() < 1e-4, "{bones:?}");
        }
    }

    #[test]
    fn a_soul_out_of_reach_ends_past_its_time_healing_nothing() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(open_ground());
        world.init_resource::<Time>();
        let elf = world
            .spawn((
                Body::standing(),
                Health {
                    current: 100,
                    most: 1000,
                    level: 10,
                },
                Transform::from_xyz(3000.0, 0.0, 3000.0),
            ))
            .id();
        let soul = world
            .spawn((
                Soul {
                    to: elf,
                    level: None,
                    age: 0.0,
                    heals: 70,
                },
                Transform::from_xyz(100.0, 0.0, 100.0),
            ))
            .id();
        // Its 11 s in frames of 0.1 s: it flies on while its time lasts, then is gone.
        for frame in 0..110 {
            world
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(100));
            world.run_system_once(home).unwrap();
            assert_eq!(world.get_entity(soul).is_ok(), frame < 99, "{frame}");
        }
        assert_eq!(world.get::<Health>(elf).unwrap().current, 100);
        assert_eq!(world.query::<&Fading>().iter(&world).count(), 0);
    }

    #[test]
    fn a_soul_saved_goes_on_to_the_dark_elf_of_its_name_with_its_heals() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let elf = app.world_mut().spawn(Named(Id::Hero)).id();
        app.world_mut().spawn((
            Soul {
                to: elf,
                level: None,
                age: 1.5,
                heals: 70,
            },
            Transform::from_xyz(10.0, 2.0, 30.0),
        ));
        app.world_mut().spawn(Fading { to: elf, left: 0.4 });
        let mut refs = Refs::default();
        let (souls, fading) = saved(app.world_mut());
        let mut saving = Saving {
            world: app.world(),
            refs: &mut refs,
        };
        let kept = (mapped(souls, &mut saving), mapped(fading, &mut saving));
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, (Vec<SavedSoul>, Vec<SavedFading>)) =
            ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..3).map(|_| ()));
        let elf = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let mut loading = Loading {
            refs: &refs,
            names: loaded.world().resource::<Names>(),
            lost: 0,
        };
        let kept = (mapped(kept.0, &mut loading), mapped(kept.1, &mut loading));
        again(loaded.world_mut(), kept);
        let world = loaded.world_mut();
        let souls: Vec<(Entity, f32, u32, Vec3)> = world
            .query::<(&Soul, &Transform)>()
            .iter(world)
            .map(|(soul, at)| (soul.to, soul.age, soul.heals, at.translation))
            .collect();
        assert_eq!(souls, [(elf, 1.5, 70, Vec3::new(10.0, 2.0, 30.0))]);
        let fading: Vec<(Entity, f32)> = world
            .query::<&Fading>()
            .iter(world)
            .map(|soul| (soul.to, soul.left))
            .collect();
        assert_eq!(fading, [(elf, 0.4)]);
    }
}
