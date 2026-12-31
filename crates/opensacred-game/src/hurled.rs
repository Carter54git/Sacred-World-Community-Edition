//! The Gladiator's hurled weapon (1013, #755; docs/re/arts.md, "The Gladiator's"). As below 0.6 of
//! the art's clip is left (`making`), the item in his left hand, whatever it is, else the one in
//! his right, leaves it (`0x556A30`): the item itself goes out of the selected weapon set's half,
//! his hand then empty and his arms made anew without it (`sets`, #4029), and flies on an arc from
//! him to 200 beyond his target along the line to it (`0x501D39`), 80 high, for the ground distance
//! to the target over 1,000 seconds (`0x44DFE0`'s arc branch). It strikes the first creature that
//! it touches by the sum of their sizes, alive and not the hero (`0x600340`), once, with its own
//! damages and its bonus slots' by his attributes (#3372), those against the struck one's class
//! among them (#3383), times `1 + c(s₂)/100 + (e0 + a0)/BalanceGeschick`, each rolled between its
//! least and most, in the place of his attack record's, so without the survival's raise (#3382),
//! and the art's factor (`0x56B130` at `0x56BCE2`); its hit takes the arts' roll while his action
//! is still the art's, its clip playing and no walk or attack ordered since, and lands without one
//! after (`0x56BC81`, #3381), and bursts the Dark Elf's hit sparks there (the object 864,
//! `0x44E570`, `hit_sparks`, #3129); then it falls there, or at its end, the item lying on the
//! ground as any other, which the hero picks up as he does any (`pickup`): into his hand where both
//! are empty.

use bevy::prelude::*;
use opensacred_rules::arts;
use opensacred_rules::drops::Dropped;

use crate::arts::HeroArts;
use crate::drops::{Lying, Tables};
use crate::fight::{self, Combat, Health};
use crate::frame::{Playing, Step, Unpaused};
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::{Dies, Npcs, Retexture};
use crate::sets::WeaponSets;
use crate::spawning::Rng;
use crate::terrain::{Heights, Level};
use crate::{iso, models};

/// The hero's throw of its weapon, as the art's clip reaches it (`making`): where its target
/// stood, the art's level in play and its factor, and the seconds its clip still plays, through
/// which the hero's action stays the art's (`0x4FF0B0`; docs/re/arts.md, "The Gladiator's").
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hurls {
    pub at: Vec3,
    pub level: u32,
    pub factor: f32,
    pub clip_left: f32,
}

impl bevy::ecs::entity::MapEntities for Hurls {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The hero's hurling, which a save keeps (#3765).
impl crate::doings::Saves for Hurls {
    type Saved = Hurls;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// A weapon in flight: the item, its arc's ends on the ground, its height, its time and the time
/// flown, the level it flies on, its thrower, the art's level and factor, the seconds the art's
/// clip played on after the throw, and its size.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "HurledFlying")]
pub struct Flying {
    item: Dropped,
    from: Vec2,
    to: Vec2,
    height: f32,
    time: f32,
    flown: f32,
    level: Level,
    #[serde(with = "crate::names::required")]
    thrower: Entity,
    art: (u32, f32),
    clip_left: f32,
    size: f32,
}

impl bevy::ecs::entity::MapEntities for Flying {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.thrower = mapper.get_mapped(self.thrower);
    }
}

/// A hurled weapon in flight as a save keeps it (#3769): its item and flight, its thrower by his
/// name, and where it is; a load makes it again there, flying on.
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, bevy::ecs::entity::MapEntities,
)]
pub struct SavedHurled {
    #[entities]
    flying: Flying,
    at: Vec3,
}

/// The hurled weapons in flight in `world` as a save keeps them (#3769).
pub(crate) fn saved(world: &mut World) -> Vec<SavedHurled> {
    let mut flying = world.query::<(&Flying, &Transform)>();
    flying
        .iter(world)
        .map(|(flying, at)| SavedHurled {
            flying: flying.clone(),
            at: at.translation,
        })
        .collect()
}

/// Sends a loaded save's hurled weapons on their flights again (#3769), each in its item's look.
pub(crate) fn again(world: &mut World, hurled: Vec<SavedHurled>) {
    let assets = world.resource::<AssetServer>().clone();
    for saved in hurled {
        let item = saved.flying.item.item;
        let look = world
            .get_resource::<Npcs>()
            .and_then(|npcs| look(npcs, item));
        let layered = world.get_resource::<Heights>().map(|heights| {
            crate::buildings::Layered::at(heights, saved.at.x, saved.at.z, saved.flying.level)
        });
        let visibility = layered.map_or(Visibility::Inherited, |layered| {
            world
                .get_resource::<crate::buildings::Buildings>()
                .map_or(Visibility::Inherited, |buildings| {
                    layered.visibility(buildings)
                })
        });
        let entity = world
            .spawn((
                Transform::from_translation(saved.at).with_scale(Vec3::splat(iso::MODEL_SCALE)),
                visibility,
                saved.flying,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        if let Some(layered) = layered {
            world.entity_mut(entity).insert(layered);
        }
        dress(&mut world.commands(), entity, &assets, item, look);
    }
    world.flush();
}

/// The model and the texture of the item of the type `item` in a hand, if it has a model.
fn look(npcs: &Npcs, item: u32) -> Option<(String, Option<String>)> {
    npcs.held_model(item)
        .map(|(model, texture, _)| (model.to_owned(), texture.map(str::to_owned)))
}

/// Gives the hurled weapon `entity` its item's look `look`, its model drawn among the sprites.
fn dress(
    commands: &mut Commands,
    entity: Entity,
    assets: &AssetServer,
    item: u32,
    look: Option<(String, Option<String>)>,
) {
    let Some((model, texture)) = look else {
        return;
    };
    let mut entity = commands.entity(entity);
    entity.insert((
        models::scene(assets, &model),
        crate::model_effects::ItemType(item),
        models::Ordered::default(),
    ));
    if let Some(texture) = texture {
        entity.insert(Retexture::load(assets, &texture));
    }
}

/// Whether the hurled weapon's thrower is still in the art's action at its hit, by which the hit
/// takes the arts' roll (`0x56BC81`, #3381): its clip still playing, `flown` seconds after the
/// throw of `clip_left` seconds left, the thrower `alive` and `left` nothing for another action:
/// a walk (whose click sets the action 1 at the next tick, `0x4EE289`), an attack (whose order
/// sets it 0, `0x4E06DD`), a knock (the event 3, `0x54E6D0`). Another art ordered while the clip
/// plays leaves the action as it is.
fn in_the_art(flown: f32, clip_left: f32, alive: bool, left: bool) -> bool {
    flown < clip_left && alive && !left
}

/// The art of the hurled weapon, whose hit sparks its strike bursts.
const HURLED: u16 = 1013;

/// The dice of the hurled weapons' damages.
#[derive(Resource)]
struct Dice(Rng);

/// The creature that a hurled item strikes, against which its slots of a class of opponents count
/// (`fight::HurledAt`, #3383): its side, whether it holds a ranged weapon or is of the type's
/// mark 8, and whether it rides a horse or is one ridden; the thrower of the hero's type
/// `thrower`.
fn struck_at(
    thrower: u32,
    mind: Option<&crate::ai::Mind>,
    arms: Option<&crate::npcs::Arms>,
    ridden: bool,
) -> opensacred_rules::fight::HurledAt {
    opensacred_rules::fight::HurledAt {
        thrower,
        side: mind.map_or(0, |mind| mind.side),
        ranged: arms.is_some_and(crate::npcs::Arms::ranged)
            || mind.is_some_and(|mind| mind.mark() & 0xFFF == MAGICIANS),
        mounted: ridden || mind.is_some_and(|mind| mind.rides),
    }
}

/// Whether the hurled item of the values `item` marks the creature it strikes, `struck`, before
/// its hit (`+0x2B7` bit `0x80`; `0x56ACD0` at `0x56AE38`, #3385; docs/re/fight.md, "The undead
/// that rise again"): one of the undead's side whose slot against them admits the thrower's type
/// (`opensacred_rules::fight::marks_undead`).
fn marks_undead(struck: opensacred_rules::fight::HurledAt, item: &fight::ItemValues) -> bool {
    struck.side == opensacred_rules::undead::CLASS
        && opensacred_rules::fight::marks_undead(std::slice::from_ref(item), struck.thrower)
}

/// The mark of the type's magicians (`+0x25F`'s low 12 bits), whom the slots against the ranged
/// count against with those that hold a ranged weapon (`0x80`, docs/re/arts.md, "The art lines
/// by id").
const MAGICIANS: u16 = 8;

/// World units of a height of `height` units of the models' height, as a drop's (`drops`).
fn up(height: f32) -> f32 {
    iso::height(height * iso::PIXELS_PER_MODEL_HEIGHT)
}

/// The item category of weapons (`items.pak +0x2E`), taken when tables are absent.
const WEAPON_CATEGORY: u8 = 5;

/// The right hand's socket bones that a hurled item leaves from by its category (`0x501EA5`,
/// `0x401AE0`; docs/re/arts.md, "The Gladiator's"): the right hand for categories 5 and 7, the
/// right forearm for a shield (13).
fn throw_bone(category: u8) -> &'static [&'static str] {
    match category {
        5 | 7 => &["Bip01 R Hand"],
        13 => &["Bip01 R Forearm"],
        _ => &[],
    }
}

/// The hero's item leaves its hand as its throw comes: out of the selected weapon set's half, its
/// arms made anew without it (`sets`), and the item in flight from its right-hand socket at its
/// bone's height toward the end of the arc (`0x501D39`, `0x501EA5`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn throw(
    mut commands: Commands,
    mut sets: Option<ResMut<WeaponSets>>,
    (npcs, tables): (Option<Res<Npcs>>, Option<Res<Tables>>),
    (heights, buildings): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    mut emptied: MessageWriter<crate::sets::Hurled>,
    assets: Option<Res<AssetServer>>,
    heroes: Query<(Entity, &Transform, &Body, &Hurls)>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
) {
    for (hero, transform, body, hurls) in &heroes {
        commands.entity(hero).remove::<Hurls>();
        let Some(item) = sets.as_deref_mut().and_then(WeaponSets::hurl) else {
            continue;
        };
        emptied.write(crate::sets::Hurled);
        let category = tables
            .as_deref()
            .map_or(WEAPON_CATEGORY, |tables| tables.category(item.item));
        let start = crate::making::bone(hero, throw_bone(category), &children, (&bones, &worn))
            .unwrap_or(transform.translation);
        let from = start.xz();
        let (to, d) = arts::throw_end(from.into(), hurls.at.xz().into(), true);
        info!(
            "hurled: the hero hurls {} toward {:.0},{:.0}",
            item.item, to[0], to[1]
        );
        let item_id = item.item;
        let look = npcs.as_deref().and_then(|npcs| look(npcs, item_id));
        let level = body.level();
        let layered = heights
            .as_deref()
            .map(|heights| crate::buildings::Layered::at(heights, start.x, start.z, level));
        let visibility = layered.map_or(Visibility::Inherited, |layered| {
            buildings
                .as_deref()
                .map_or(Visibility::Inherited, |b| layered.visibility(b))
        });
        let mut spawned = commands.spawn((
            Transform::from_translation(start).with_scale(Vec3::splat(iso::MODEL_SCALE)),
            visibility,
            Flying {
                item,
                from,
                to: to.into(),
                height: arts::throw_height(true),
                time: arts::throw_time(d),
                flown: 0.0,
                level,
                thrower: hero,
                art: (hurls.level, hurls.factor),
                clip_left: hurls.clip_left,
                size: crate::arrows::size(0),
            },
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(layered) = layered {
            spawned.insert(layered);
        }
        let entity = spawned.id();
        if let Some(assets) = assets.as_deref() {
            dress(&mut commands, entity, assets, item_id, look);
        }
    }
}

/// Flies each hurled weapon on its arc a frame on: it strikes the first creature it touches, and
/// falls there or at its arc's end, an item lying on the ground.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    (heights, buildings): (Res<Heights>, Option<Res<crate::buildings::Buildings>>),
    rules: Res<fight::Rules>,
    arts: Option<Res<HeroArts>>,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    (mut hits, mut sparks): (
        MessageWriter<fight::Hit>,
        MessageWriter<crate::hit_sparks::Spark>,
    ),
    mut flying: Query<(Entity, &mut Transform, &mut Flying)>,
    throwers: Query<(
        &Combat,
        Option<&crate::fight::Base>,
        Option<&Health>,
        Option<&Body>,
        (
            Has<crate::attack::Attack>,
            Has<fight::Pushed>,
            Has<fight::Downed>,
        ),
    )>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &Health,
            Option<&crate::arrows::Size>,
            (
                Option<&crate::ai::Mind>,
                Option<&crate::npcs::Arms>,
                Has<crate::riding::Ridden>,
            ),
        ),
        (Without<Dies>, Without<Body>, Without<Flying>),
    >,
) {
    for (entity, mut transform, mut flight) in &mut flying {
        flight.flown += time.delta_secs();
        let share = flight.flown / flight.time.max(f32::EPSILON);
        let (at, rise) =
            arts::throw_point(flight.from.into(), flight.to.into(), share, flight.height);
        let at = Vec2::from(at);
        let ground = heights
            .standing(at.x, at.y, flight.level)
            .unwrap_or(transform.translation.y);
        transform.translation = Vec3::new(at.x, ground + up(rise), at.y);
        // Walks the arc from the start at six samples (`t/15` to about `1.07·t`, `0x44DFE0`'s
        // arc branch, `arts::flight_samples`), striking the first living creature any sample
        // touches by the sum of their sizes (`0x600340`), in the world's order
        // (docs/decisions/arts.md, "Hurled blade strikes the nearest creature it touches").
        let thrower_type = arts.as_deref().map_or(0, |arts| arts.kind);
        let sampled = share.min(1.0);
        let samples: Vec<f32> = if sampled > 0.0 {
            arts::flight_samples(sampled).collect()
        } else {
            vec![0.0]
        };
        let struck = samples.into_iter().find_map(|part| {
            let (point, _) =
                arts::throw_point(flight.from.into(), flight.to.into(), part, flight.height);
            let point = Vec2::from(point);
            creatures
                .iter()
                .filter(|(_, _, health, ..)| health.current > 0)
                .find(|(_, place, _, size, _)| {
                    let size = size.map_or(crate::arrows::size(0), |size| size.0);
                    arts::blade_touches(
                        (place.translation().xz() - point).length(),
                        size,
                        flight.size,
                    )
                })
                .map(|(target, _, _, _, (mind, arms, ridden))| {
                    (target, struck_at(thrower_type, mind, arms, ridden), point)
                })
        });
        if let (Some((target, struck_at, _)), Some(tables)) = (struck, tables.as_deref()) {
            let item = tables.own_values(&flight.item);
            // Its own damages and its slots' by the thrower's attributes (#3372), those against
            // the struck one's class among them (#3383), times
            // `1 + c(s₂)/100 + (a0 + e0)/BalanceGeschick`, `e0` the points spent on `a0`, which
            // `a0` holds already (`0x56ACD0`, the stats' byte `+0x1C`, #3135), each rolled at the
            // hundredth between its least and most.
            let thrower = throwers.get(flight.thrower).ok();
            let attributes = thrower.map_or([0.0; 6], |(combat, ..)| combat.attributes);
            let strength = thrower.map_or(0.0, |(combat, base, ..)| {
                combat.attributes[0] + base.map_or(0.0, |base| f32::from(base.extras[0]))
            });
            let in_art =
                thrower.is_some_and(|(_, _, health, body, (attacking, pushed, downed))| {
                    let alive = health.is_none_or(|health| health.current > 0);
                    let walking = body.is_some_and(|body| body.moving().is_some());
                    let left = walking || attacking || pushed || downed;
                    in_the_art(flight.flown, flight.clip_left, alive, left)
                });
            let skills = arts
                .as_deref()
                .map(|arts| arts.skills.clone())
                .unwrap_or_default();
            let times = rules.glance_factor(&skills, strength);
            let fixed = arts::thrown_damage(
                &item.hurled_damage(attributes, Some(struck_at)),
                times,
                &mut dice.0,
            );
            info!(
                "hurled: the hurled weapon strikes {target}, {:?}, {}",
                fixed.map(|d| d.round()),
                if in_art { "the arts' roll" } else { "no roll" }
            );
            if marks_undead(struck_at, &item) {
                commands.entity(target).insert(crate::undead::Marked);
            }
            hits.write(fight::Hit {
                attacker: flight.thrower,
                target,
                share: flight.art.1,
                ranged: false,
                // The arts' roll by the thrower's `A` of what he holds now, the weapon out of his
                // hand, while his action is the art's; none after (the kind 3 never takes the
                // plain one).
                art: in_art.then_some(flight.art.0),
                fixed: None,
                kind: fight::Kind::Hurled(fixed),
                word: fight::Word::None,
                ward: false,
                object: false,
                weapon: Some(flight.item.item),
            });
            // The object 864 made at it, its light there (`0x44E56A`).
            sparks.write(crate::hit_sparks::Spark::at_struck(HURLED, target));
        }
        if struck.is_none() && share < 1.0 {
            continue;
        }
        // It falls where it struck, or at its arc's end, the item on the ground.
        let land = struck.map_or(at, |(_, _, hit_at)| hit_at);
        let ground_y = heights
            .standing(land.x, land.y, flight.level)
            .unwrap_or(ground);
        transform.translation = Vec3::new(land.x, ground_y, land.y);
        let layered = crate::buildings::Layered::at(&heights, land.x, land.y, flight.level);
        let visibility = buildings
            .as_deref()
            .map_or(Visibility::Inherited, |b| layered.visibility(b));
        commands.entity(entity).remove::<Flying>().insert((
            Lying {
                dropped: flight.item.clone(),
                resting: true,
                level: flight.level,
            },
            models::Sinks,
            layered,
            visibility,
        ));
    }
}

/// The hurled weapons.
pub struct HurledPlugin;

impl Plugin for HurledPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(crate::seed::dice(1013)))
            .add_systems(
                Update,
                (throw, fly)
                    .chain()
                    .after(Step::Models)
                    .in_set(Playing)
                    .in_set(Unpaused),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hit_takes_the_arts_roll_while_the_throwers_clip_plays_and_no_order_came() {
        // Within the clip's last seconds the action is the art's; after its end, none.
        assert!(in_the_art(0.1, 0.3, true, false));
        assert!(!in_the_art(0.3, 0.3, true, false));
        assert!(!in_the_art(0.5, 0.3, true, false));
        // Another action, or the thrower's death, ends it at once.
        assert!(!in_the_art(0.1, 0.3, true, true));
        assert!(!in_the_art(0.1, 0.3, false, false));
    }

    #[test]
    fn a_hurled_item_of_a_slot_against_the_undead_marks_an_undead_that_it_strikes() {
        // docs/re/fight.md, "The undead that rise again", "The mark": a slot whose condition's
        // low byte is the undead's class, 5, whose bits 8 to 11 admit the thrower's type (0 any),
        // against an opponent of that side, whatever the slot's effect.
        let item = |condition: u16| {
            let mut item = fight::ItemValues::default();
            item.bonuses[3] = opensacred_rules::fight::Bonus {
                condition,
                effect: opensacred_rules::fight::CRITICAL,
                value: 1,
            };
            item
        };
        let mind = |side: u8| {
            let mut mind = crate::ai::Mind::new(
                Vec3::ZERO,
                1,
                (false, false),
                None,
                [70.0, 180.0],
                (48, opensacred_rules::undead::CLASS),
            );
            mind.side = side;
            mind
        };
        // The Gladiator, the type 1, throws.
        let at = |side: u8| struck_at(1, Some(&mind(side)), None, false);
        assert!(marks_undead(at(5), &item(5)));
        assert!(marks_undead(at(5), &item(0x0105)));
        // Of the side 5 alone, whatever its class; a slot of another class or of another
        // holder's type marks nothing.
        assert!(!marks_undead(at(8), &item(5)));
        assert!(!marks_undead(at(5), &item(8)));
        assert!(!marks_undead(at(5), &item(0x0205)));
        assert!(!marks_undead(at(5), &fight::ItemValues::default()));
        // A creature of no mind is of the side 0.
        assert!(!marks_undead(struck_at(1, None, None, false), &item(5)));
    }

    #[test]
    fn a_hurled_weapon_uses_strict_less_than_for_touch_distance() {
        // docs/re/arts.md, "The Gladiator's" (`0x600340`, #5884): exact equality `distance ==
        // size + blade` does not touch, whereas strictly smaller distance hits.
        let run = |creature_x: f32| -> usize {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(Heights::row(&[0x40; 4]))
                .init_resource::<fight::Rules>()
                .insert_resource(Tables::of_items(&[]))
                .insert_resource(Dice(crate::seed::dice(1)))
                .add_message::<fight::Hit>()
                .add_message::<crate::hit_sparks::Spark>()
                .add_systems(Update, fly);
            let world = app.world_mut();
            let thrower = world.spawn_empty().id();
            world.spawn((
                GlobalTransform::from_translation(Vec3::new(creature_x, 0.0, 0.0)),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
                crate::arrows::Size(10.0),
            ));
            world.spawn((
                Transform::default(),
                Flying {
                    item: Dropped {
                        kind: opensacred_rules::drops::Kind::Other,
                        item: 1,
                        level: 1,
                        key: 0,
                        quality: 0,
                        amount: 1,
                        values: None,
                        named: None,
                        socketed: Vec::new(),
                        name_key: 0,
                        script: None,
                    },
                    from: Vec2::ZERO,
                    to: Vec2::new(100.0, 0.0),
                    height: 10.0,
                    time: 10.0,
                    flown: 0.0,
                    level: None,
                    thrower,
                    art: (1, 1.0),
                    clip_left: 1.0,
                    size: 5.0,
                },
            ));
            app.update();
            app.world()
                .resource::<Messages<fight::Hit>>()
                .iter_current_update_messages()
                .count()
        };
        assert_eq!(run(15.0), 0);
        assert_eq!(run(14.9), 1);
    }

    #[test]
    fn a_hurled_weapon_leaves_from_its_right_hand_socket_at_its_bones_height() {
        // docs/re/arts.md, "The Gladiator's" (`0x501D39`, `0x501EA5`, `0x401AE0`): the item
        // leaves from the right hand's bone (or forearm for a shield) at that bone's height.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::sets::Hurled>()
            .add_systems(Update, throw);
        let mut sets = WeaponSets::default();
        sets.halves[0][1] = Some(Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item: 7900,
            level: 1,
            key: 0,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        });
        app.insert_resource(sets);
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0.0, 0.0, 0.0),
                Body::standing(),
                Hurls {
                    at: Vec3::new(100.0, 0.0, 0.0),
                    level: 1,
                    factor: 3.0,
                    clip_left: 0.5,
                },
            ))
            .id();
        let hand = Vec3::new(12.0, 48.0, 7.0);
        app.world_mut().spawn((
            Name::new("Bip01 R Hand"),
            GlobalTransform::from_translation(hand),
            ChildOf(hero),
        ));
        app.update();
        let mut flying = app.world_mut().query::<(&Transform, &Flying)>();
        let (transform, flight) = flying.single(app.world()).unwrap();
        assert_eq!(transform.translation, hand);
        assert_eq!(flight.from, hand.xz());
        // A shield (category 13) uses the right forearm socket.
        assert_eq!(throw_bone(13), &["Bip01 R Forearm"]);
    }

    #[test]
    fn a_hurled_weapon_tests_six_samples_a_frame_and_strikes_a_creature_behind_it() {
        // docs/re/arts.md, "The Gladiator's" (`0x44DFE0`'s arc branch): six samples from `t/15`
        // to about `1.07·t` walk the flown arc again each frame, so a creature that steps onto the
        // flown part behind the item is struck.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::row(&[0x40; 4]))
            .init_resource::<fight::Rules>()
            .insert_resource(Tables::of_items(&[]))
            .insert_resource(Dice(crate::seed::dice(1)))
            .add_message::<fight::Hit>()
            .add_message::<crate::hit_sparks::Spark>()
            .add_systems(Update, fly);
        let world = app.world_mut();
        let thrower = world.spawn_empty().id();
        // Item has flown to share = 0.8 (x = 800); its six samples lie at 53.3, 213.3, 373.3,
        // 533.3, 693.3 and 853.3. A creature stepping onto x = 215 (far behind x = 800) is struck.
        let target = world
            .spawn((
                GlobalTransform::from_translation(Vec3::new(215.0, 0.0, 0.0)),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
                crate::arrows::Size(10.0),
            ))
            .id();
        let item = world
            .spawn((
                Transform::default(),
                Flying {
                    item: Dropped {
                        kind: opensacred_rules::drops::Kind::Other,
                        item: 1,
                        level: 1,
                        key: 0,
                        quality: 0,
                        amount: 1,
                        values: None,
                        named: None,
                        socketed: Vec::new(),
                        name_key: 0,
                        script: None,
                    },
                    from: Vec2::ZERO,
                    to: Vec2::new(1000.0, 0.0),
                    height: 80.0,
                    time: 1.0,
                    flown: 0.8,
                    level: None,
                    thrower,
                    art: (1, 3.0),
                    clip_left: 1.0,
                    size: 5.0,
                },
            ))
            .id();
        app.update();
        let hits: Vec<Entity> = app
            .world()
            .resource::<Messages<fight::Hit>>()
            .iter_current_update_messages()
            .map(|hit| hit.target)
            .collect();
        assert_eq!(hits, [target]);
        assert!(app.world().get::<Flying>(item).is_none());
        assert!(app.world().get::<Lying>(item).is_some());
    }

    #[test]
    fn hurled_weapon_on_building_floor_carries_layered_and_toggles_visibility() {
        // docs/re/drawing.md, "Buildings: masks and layers" (`0x62AE90`, `0x5FBA40`, `0x5FCCB0`):
        // a hurled weapon thrown and landed on floor 1 carries `Layered` and `Visibility`, hiding
        // when the building is closed (`OUTSIDE`) and showing when entered (`INSIDE`).
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::built_house())
            .init_resource::<crate::buildings::Buildings>()
            .init_resource::<fight::Rules>()
            .insert_resource(Tables::of_items(&[]))
            .insert_resource(Dice(crate::seed::dice(1)))
            .add_message::<crate::sets::Hurled>()
            .add_message::<fight::Hit>()
            .add_message::<crate::hit_sparks::Spark>()
            .add_systems(Update, (throw, fly, crate::buildings::enter).chain());

        let floor1 = app
            .world()
            .resource::<Heights>()
            .on_floor((5, 5), 1)
            .expect("built_house has floor 1 at (5, 5)");
        let at = iso::ground(5.5, 5.5);
        let mut sets = WeaponSets::default();
        sets.halves[0][1] = Some(Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item: 7900,
            level: 1,
            key: 0,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        });
        app.insert_resource(sets);
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(at),
                Body::standing_on(Some(floor1)),
                Hurls {
                    at,
                    level: 1,
                    factor: 3.0,
                    clip_left: 0.5,
                },
            ))
            .id();

        app.update();
        let hurled = app
            .world_mut()
            .query_filtered::<Entity, With<Flying>>()
            .single(app.world())
            .expect("hurled weapon spawned in flight");
        let layered = app
            .world()
            .get::<crate::buildings::Layered>(hurled)
            .copied()
            .expect("flying hurled weapon has Layered");
        assert_eq!(layered.building, Some((4, 4)));
        assert_eq!(layered.layer, 1);
        assert_eq!(
            app.world().get::<Visibility>(hurled).copied(),
            Some(Visibility::Inherited)
        );

        // Hero leaves the building; hurled weapon lands at (5, 5) on floor 1 and hides.
        app.world_mut().entity_mut(hero).insert((
            Transform::from_translation(iso::ground(1.5, 1.5)),
            Body::standing(),
        ));
        {
            let mut flying = app.world_mut().get_mut::<Flying>(hurled).unwrap();
            flying.to = at.xz();
            flying.flown = flying.time + 1.0;
        }
        app.update();
        assert!(app.world().get::<Lying>(hurled).is_some());
        assert_eq!(
            app.world()
                .get::<crate::buildings::Layered>(hurled)
                .copied(),
            Some(layered)
        );
        assert_eq!(
            app.world().get::<Visibility>(hurled).copied(),
            Some(Visibility::Hidden)
        );

        // Hero re-enters floor 1: landed weapon shows again.
        app.world_mut().entity_mut(hero).insert((
            Transform::from_translation(at),
            Body::standing_on(Some(floor1)),
        ));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(hurled).copied(),
            Some(Visibility::Inherited)
        );
    }
}
