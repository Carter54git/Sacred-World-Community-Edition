//! The weapons' streaks in the arts (797, `cParticleSystem_magicfade`; #3454; docs/re/effects.md,
//! "The arts' streaks"): as an art that its executor streaks starts its clip, a ribbon of
//! `FADESTREAK` along each weapon in the hands it streaks, between the weapon's bones
//! `weapon_fx01` and `weapon_fx02`, a pair of points laid at each frame for the art's clip and
//! left where they lie, each fading within 0.255 s, so that the blade sweeps a band of light that
//! fades behind it; pale blue for most, green for the Wood Elf's, yellow for the Dark Elf's, red
//! for the Vampiress's, a creature Gladiator's by its weapon
//! (`opensacred_rules::particles::{WeaponStreak, streak_hands, streak_colour}`). Added by its
//! alpha, untinted by the night, drawn at its bearer's place in the order, each quad at its own
//! depth from the root, as the original draws the system after the creature it follows
//! (`fx::Orders::borne_by`, #3458). A shield, a cosmetic item and a weapon whose model lacks the
//! bones show none. A jump or a charge whose way fails, playing no clip of its own, streaks its
//! weapons for the clip in play (`making`, `opensacred_rules::particles::streak_seconds`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{
    STREAK_BONES, STREAK_TEXTURE, StreakHands, WeaponStreak, streak_colour, streak_hands,
};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Orders, Quads, empty, particle_material,
    particle_texture,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::npcs::{Npcs, Piece, Wielded};

/// How long an art's streak lasts: its clip's seconds at its speed, the hero's ([`Lasts::clip`]);
/// or while its creature makes the art (`creature_arts::Makes`), whose clip plays as long
/// (docs/decisions/drawing.md, "A creature's streak ends with its art").
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Lasts {
    Seconds(f32),
    WhileMaking,
}

impl Lasts {
    /// A hero's streak over the clip in play of `in_play` seconds at its speed, those seconds
    /// truncated and guarded as the original takes them
    /// ([`opensacred_rules::particles::streak_seconds`]).
    pub(crate) fn clip(in_play: f32) -> Self {
        Self::Seconds(opensacred_rules::particles::streak_seconds(in_play))
    }
}

/// An art's streaks to lay at its bearer (`lay`).
#[derive(Component)]
struct Unlaid {
    bearer: Entity,
    art: u16,
    executor: u32,
    player: bool,
    lasts: Lasts,
}

/// Lays the streaks of the art `art` that `bearer` starts, made through the executor of the hero's
/// type `executor` (`opensacred_rules::casts::executor`), a player's or not, for `lasts`; none for
/// an art that its executor does not streak.
pub(crate) fn lay(
    commands: &mut Commands,
    bearer: Entity,
    (art, executor, player): (u16, u32, bool),
    lasts: Lasts,
) {
    if streak_hands(executor, art).is_some() {
        commands.spawn((
            Unlaid {
                bearer,
                art,
                executor,
                player,
                lasts,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The streaks' material, `FADESTREAK` added by its alpha, made as the first asks; `None` where
/// the texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<Option<Handle<Effect>>>);

/// A weapon's streak: its bearer, its weapon, its look, its weapon's bones once found, how it
/// lasts and its mesh.
#[derive(Component)]
struct Streak {
    bearer: Entity,
    weapon: Entity,
    look: WeaponStreak,
    bones: Option<[Entity; 2]>,
    lasts: Lasts,
    mesh: Handle<Mesh>,
    /// The art, the executor's type and whether a player's, as its streaks were laid.
    art: u16,
    executor: u32,
    player: bool,
}

/// An art's streaks as a save keeps them (#3774): their bearer by its name, the art, its
/// executor's type, whether a player's, how they last, and each weapon's look in the order of
/// its hands; a load lays them again on the bearer's weapons, each going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedStreaks {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    art: u16,
    executor: u32,
    player: bool,
    lasts: Lasts,
    looks: Vec<WeaponStreak>,
}

impl bevy::ecs::entity::MapEntities for SavedStreaks {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The arts' streaks in `world` as a save keeps them (#3774), each art's of a bearer together.
pub(crate) fn saved(world: &mut World) -> Vec<SavedStreaks> {
    let mut streaks = world.query::<&Streak>();
    let mut saved: Vec<SavedStreaks> = Vec::new();
    for streak in streaks.iter(world) {
        match saved
            .iter_mut()
            .find(|kept| kept.bearer == streak.bearer && kept.art == streak.art)
        {
            Some(kept) => kept.looks.push(streak.look.clone()),
            None => saved.push(SavedStreaks {
                bearer: streak.bearer,
                art: streak.art,
                executor: streak.executor,
                player: streak.player,
                lasts: streak.lasts,
                looks: vec![streak.look.clone()],
            }),
        }
    }
    saved
}

/// Lays a loaded save's arts' streaks again (#3774); those of a bearer the load finds not are
/// left out.
pub(crate) fn again(world: &mut World, streaks: Vec<SavedStreaks>) {
    for saved in streaks {
        if crate::names::found(Some(saved.bearer)).is_none() {
            continue;
        }
        world.spawn((
            Unlaid {
                bearer: saved.bearer,
                art: saved.art,
                executor: saved.executor,
                player: saved.player,
                lasts: saved.lasts,
            },
            crate::fx::Resumes(saved.looks),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each art's streaks a look for each weapon in the hands it streaks: the right hand's
/// (the slot 13), else the left's, for the Gladiator's executor, each hand's for the others'; a
/// shield, a cosmetic item or an empty hand none.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn make(
    mut commands: Commands,
    unlaid: Query<(
        Entity,
        &Unlaid,
        Option<&crate::fx::Resumes<Vec<WeaponStreak>>>,
    )>,
    weapons: Query<(Entity, &crate::models::OrderedWith, &Wielded, &Piece)>,
    (places, arms): (Query<&GlobalTransform>, Query<&crate::npcs::Arms>),
    (npcs, data, assets, mut looks): (
        Option<Res<Npcs>>,
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unlaid, resumed) in &unlaid {
        commands.entity(entity).despawn();
        let (Ok(at), Some(hands), Some(npcs)) = (
            places.get(unlaid.bearer),
            streak_hands(unlaid.executor, unlaid.art),
            npcs.as_deref(),
        ) else {
            continue;
        };
        let material = looks
            .0
            .get_or_insert_with(|| {
                let image = data
                    .as_deref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, STREAK_TEXTURE));
                if image.is_none() {
                    warn!("weapon streaks: no texture {STREAK_TEXTURE}; they are not drawn");
                }
                image.map(|image| effects.add(particle_material(image, AlphaMode::Add)))
            })
            .clone();
        let Some(material) = material else {
            continue;
        };
        let mut held: Vec<(Entity, u8)> = weapons
            .iter()
            .filter(|(_, with, _, piece)| with.0 == unlaid.bearer && npcs.streaked(piece.item()))
            .map(|(weapon, _, wielded, _)| (weapon, wielded.slot()))
            .collect();
        held.sort_by_key(|&(_, slot)| std::cmp::Reverse(slot));
        if hands == StreakHands::One {
            held.truncate(1);
        }
        let seconds = match unlaid.lasts {
            Lasts::Seconds(seconds) => seconds,
            Lasts::WhileMaking => f32::INFINITY,
        };
        for (k, (weapon, slot)) in held.into_iter().enumerate() {
            // A creature Gladiator's colour by its weapon's most damages, each kind's two ends
            // put in order (`0x5BEB30(−1)`): the values of the item in its hand.
            let most = arms
                .get(unlaid.bearer)
                .ok()
                .and_then(|arms| arms.in_hand(slot))
                .and_then(|(_, values)| values)
                .map_or([0.0; 4], |values| values.damage.map(|[a, b]| a.max(b)));
            let colour = streak_colour(unlaid.executor, unlaid.player, most);
            let mesh = meshes.add(empty());
            // A loaded streak goes on as it went (#3774).
            let look = resumed
                .and_then(|crate::fx::Resumes(looks)| looks.get(k).cloned())
                .unwrap_or_else(|| WeaponStreak::new(seconds, colour));
            commands.spawn((
                Transform::from_translation(at.translation()),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
                Streak {
                    bearer: unlaid.bearer,
                    weapon,
                    look,
                    bones: None,
                    lasts: unlaid.lasts,
                    mesh: mesh.clone(),
                    art: unlaid.art,
                    executor: unlaid.executor,
                    player: unlaid.player,
                },
                children![(
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    BoneMesh,
                )],
            ));
            debug!(
                "weapon streaks: {} streaks {weapon} of its slot {slot} in {}",
                unlaid.bearer, unlaid.art
            );
        }
    }
}

/// Runs each streak a frame on (`0x77CA10`) and draws it (`0x77CA90`): a pair at its weapon's
/// bones while it lasts, its quads at its bearer's place; it goes with its last pair, or with its
/// bearer or its weapon.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut streaks: Query<(Entity, &mut Streak, (&mut Transform, &mut GlobalTransform)), LaidApart>,
    (places, children, bones, worn, making): (
        Query<&GlobalTransform, (Without<Streak>, Without<BoneMesh>)>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
        Query<(), With<crate::creature_arts::Makes>>,
    ),
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, Orders, BoneMeshes),
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut streak, (mut transform, mut global)) in &mut streaks {
        let streak = &mut *streak;
        let Ok(origin) = places.get(streak.bearer).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        crate::fx::lay(
            origin,
            (&mut transform, &mut global),
            children.get(entity).ok(),
            &mut laid,
        );
        if streak.lasts == Lasts::WhileMaking && !making.contains(streak.bearer) {
            streak.look.stop();
        }
        // A weapon that lacks either bone lays no streak (docs/decisions/drawing.md, "A torch's
        // streak not laid").
        if streak.bones.is_none() {
            let [first, second] = STREAK_BONES.map(|bone| {
                crate::making::bone_entity(streak.weapon, &[bone], &children, (&bones, &worn))
            });
            streak.bones = first.zip(second).map(|(a, b)| [a, b]);
        }
        // The pairs lie in the world where they are born, kept in the models' frame.
        let points = streak.bones.and_then(|[a, b]| {
            let (a, b) = (places.get(a).ok()?, places.get(b).ok()?);
            Some([models(a.translation()), models(b.translation())])
        });
        streak.look.update(dt, points);
        if streak.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let [r, g, b] = streak.look.colour;
        let mut quads = Quads::default();
        for quad in streak.look.quads() {
            quads.push_corners_shaded(
                quad.corners.map(|corner| world(corner) - origin),
                quad.uvs.map(Vec2::from),
                quad.alphas.map(|alpha| [r, g, b, alpha]),
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&streak.mesh) {
            quads.in_order(orders.borne_by(streak.bearer), origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The weapons' streaks in the arts.
pub struct WeaponStreaksPlugin;

impl Plugin for WeaponStreaksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(
                Update,
                make.in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heros_streak_takes_its_clips_seconds_truncated_and_guarded() {
        // docs/re/effects.md, "The arts' streaks": the clip's seconds times 1000 truncated, and
        // over 10 s, 1 s.
        assert_eq!(Lasts::clip(0.4567), Lasts::Seconds(0.456));
        assert_eq!(Lasts::clip(12.0), Lasts::Seconds(1.0));
    }

    #[test]
    fn an_arts_streaks_saved_go_on_by_their_bearers_name() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let bearer = app.world_mut().spawn(Named(Id::Hero)).id();
        let streak = |colour| Streak {
            bearer,
            weapon: Entity::PLACEHOLDER,
            look: WeaponStreak::new(1.5, colour),
            bones: None,
            lasts: Lasts::Seconds(1.5),
            mesh: Handle::default(),
            art: 1013,
            executor: 7,
            player: true,
        };
        app.world_mut().spawn(streak([1.0, 0.0, 0.0]));
        app.world_mut().spawn(streak([0.0, 1.0, 0.0]));
        let mut refs = Refs::default();
        let kept = mapped(
            saved(app.world_mut()),
            &mut Saving {
                world: app.world(),
                refs: &mut refs,
            },
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].looks.len(), 2);
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, Vec<SavedStreaks>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..2).map(|_| ()));
        let bearer = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let kept = mapped(
            kept,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        again(loaded.world_mut(), kept);
        let world = loaded.world_mut();
        let laid: Vec<(Entity, u16, usize)> = world
            .query::<(&Unlaid, &crate::fx::Resumes<Vec<WeaponStreak>>)>()
            .iter(world)
            .map(|(unlaid, looks)| (unlaid.bearer, unlaid.art, looks.0.len()))
            .collect();
        assert_eq!(laid, [(bearer, 1013, 2)]);
    }

    /// The tests' items' types, of no record: two swords, a shield, a cosmetic item of the
    /// weapons' category, whose values do not count, and a cannon.
    const SWORD: u32 = 101;
    const SECOND: u32 = 102;
    const SHIELD: u32 = 103;
    const COSMETIC: u32 = 104;
    const CANNON: u32 = 105;

    /// An app that makes the streaks, its streaks' material made, the NPCs' tables of the tests'
    /// items: the weapons' category 5, the shields' 13 and the cannons' 33.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<Mesh>>()
            .insert_resource(Looks(Some(Some(Handle::default()))))
            .insert_resource(Npcs::with_gear(&[
                (SWORD, 5, true),
                (SECOND, 5, true),
                (SHIELD, 13, true),
                (COSMETIC, 5, false),
                (CANNON, 33, true),
            ]));
        app
    }

    /// A bearer holding each of `held`, its item's type in its equipment's slot, in that order:
    /// the bearer and its items' models.
    fn bearer(app: &mut App, held: &[(u32, u8)]) -> (Entity, Vec<Entity>) {
        let world = app.world_mut();
        let bearer = world.spawn(GlobalTransform::from_xyz(10.0, 0.0, 20.0)).id();
        let models = held
            .iter()
            .map(|&(item, slot)| {
                world
                    .spawn((
                        crate::models::OrderedWith(bearer),
                        Wielded::in_slot(slot),
                        Piece::in_hand(item),
                    ))
                    .id()
            })
            .collect();
        (bearer, models)
    }

    /// The streaks of the art `art` that `bearer` makes through the executor `executor`, a
    /// player's or not, going on from `resumed`: each its weapon and its look, by the weapons'
    /// order; the streaks taken away.
    fn laid(
        app: &mut App,
        bearer: Entity,
        (art, executor, player): (u16, u32, bool),
        resumed: Option<Vec<WeaponStreak>>,
    ) -> Vec<(Entity, WeaponStreak)> {
        use bevy::ecs::system::RunSystemOnce;
        let world = app.world_mut();
        let mut unlaid = world.spawn(Unlaid {
            bearer,
            art,
            executor,
            player,
            lasts: Lasts::Seconds(1.5),
        });
        if let Some(looks) = resumed {
            unlaid.insert(crate::fx::Resumes(looks));
        }
        world.run_system_once(make).unwrap();
        let made: Vec<(Entity, Entity, WeaponStreak)> = world
            .query::<(Entity, &Streak)>()
            .iter(world)
            .map(|(entity, streak)| (entity, streak.weapon, streak.look.clone()))
            .collect();
        let mut streaks = Vec::new();
        for (entity, weapon, look) in made {
            world.despawn(entity);
            streaks.push((weapon, look));
        }
        streaks.sort_by_key(|&(weapon, _)| weapon);
        streaks
    }

    /// The weapons of `streaks`.
    fn weapons(streaks: &[(Entity, WeaponStreak)]) -> Vec<Entity> {
        streaks.iter().map(|&(weapon, _)| weapon).collect()
    }

    #[test]
    fn an_art_streaks_each_hands_weapon_but_the_gladiators_the_right_hands_else_the_lefts() {
        // docs/re/effects.md, "The arts' streaks": the slots 13 and 12 (`0x556F50`), none for a
        // cosmetic default item (`0x426550`) nor a shield (its `+0x34` does nothing), a weapon
        // or a cannon (`0x451300`) streaked; the Gladiator's executor the slot 13's item, else the
        // slot 12's, one streak (`0x5032BC`); the others' each hand's, the slot 13's first.
        let mut app = app();
        let seraphim = (1071, 1, true);
        let gladiator = (1059, 2, true);
        // Each spawned left hand first, so that the order is the slots'.
        let (both, models) = bearer(&mut app, &[(SECOND, 12), (SWORD, 13)]);
        let [left, right] = [models[0], models[1]];
        let mut pair = vec![left, right];
        pair.sort();
        assert_eq!(weapons(&laid(&mut app, both, seraphim, None)), pair);
        assert_eq!(weapons(&laid(&mut app, both, gladiator, None)), [right]);
        // A loaded art's looks go on in the hands' order, the right hand's first.
        let red = WeaponStreak::new(1.0, [1.0, 0.0, 0.0]);
        let green = WeaponStreak::new(1.0, [0.0, 1.0, 0.0]);
        let resumed = laid(
            &mut app,
            both,
            seraphim,
            Some(vec![red.clone(), green.clone()]),
        );
        let look_of = |weapon| {
            resumed
                .iter()
                .find(|&&(of, _)| of == weapon)
                .map(|(_, look)| look.clone())
        };
        assert_eq!((look_of(right), look_of(left)), (Some(red), Some(green)));
        // The Gladiator's left hand's weapon where his right holds none, or a cosmetic item.
        let (lone, models) = bearer(&mut app, &[(SECOND, 12)]);
        assert_eq!(weapons(&laid(&mut app, lone, gladiator, None)), models);
        let (belted, models) = bearer(&mut app, &[(SECOND, 12), (COSMETIC, 13)]);
        assert_eq!(
            weapons(&laid(&mut app, belted, gladiator, None)),
            [models[0]]
        );
        // A shield none, a cannon its streak.
        let (shielded, models) = bearer(&mut app, &[(SHIELD, 12), (SWORD, 13)]);
        assert_eq!(
            weapons(&laid(&mut app, shielded, seraphim, None)),
            [models[1]]
        );
        let (gunner, models) = bearer(&mut app, &[(CANNON, 13)]);
        assert_eq!(weapons(&laid(&mut app, gunner, seraphim, None)), models);
        // An art that its executor does not streak, his kick 1060, lays nothing.
        assert!(laid(&mut app, both, (1060, 2, true), None).is_empty());
    }

    #[test]
    fn a_creature_gladiators_streak_takes_its_weapons_colour() {
        // docs/re/effects.md, "The arts' streaks", its colour: for a Gladiator of no player's id,
        // its weapon's record, a poison's most damage `0x80FF80`, else a magic's `0x4040FF`, else
        // a fire's `0xFF8080`, else `0x808080`.
        let mut app = app();
        let colour = |rgb: u32| {
            let [_, r, g, b] = rgb.to_be_bytes();
            [r, g, b].map(|c| f32::from(c) / 255.0)
        };
        let mut streaked = |damage: Option<(usize, [f32; 2])>| {
            let (gladiator, _) = bearer(&mut app, &[(SWORD, 13)]);
            let mut values = opensacred_rules::fight::ItemValues {
                class: 5,
                ..default()
            };
            values.damage[0] = [4.0, 8.0];
            if let Some((kind, ends)) = damage {
                values.damage[kind] = ends;
            }
            app.world_mut()
                .entity_mut(gladiator)
                .insert(crate::npcs::Arms::holding_valued(SWORD, values));
            let streaks = laid(&mut app, gladiator, (1059, 2, false), None);
            assert_eq!(streaks.len(), 1);
            streaks[0].1.colour
        };
        // Its ends in either order.
        assert_eq!(streaked(Some((3, [10.0, 5.0]))), colour(0x80_FF80));
        assert_eq!(streaked(Some((2, [1.0, 2.0]))), colour(0x40_40FF));
        assert_eq!(streaked(Some((1, [3.0, 6.0]))), colour(0xFF_8080));
        assert_eq!(streaked(None), colour(0x80_8080));
    }

    #[test]
    fn a_hero_gladiators_streak_is_pale_blue_whatever_his_weapon() {
        // docs/re/effects.md, "The arts' streaks", its colour: `0x8080FF` for a hero Gladiator's
        // (an id up to 16), his weapon's record told for a creature's alone; the Dark Elf's
        // `0xFFFF80` (`0x50A5E8`).
        let mut app = app();
        let (hero, _) = bearer(&mut app, &[(SWORD, 13)]);
        let mut poisoned = opensacred_rules::fight::ItemValues {
            class: 5,
            ..default()
        };
        poisoned.damage[3] = [5.0, 10.0];
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::npcs::Arms::holding_valued(SWORD, poisoned));
        let colour = |rgb: u32| {
            let [_, r, g, b] = rgb.to_be_bytes();
            [r, g, b].map(|c| f32::from(c) / 255.0)
        };
        let streaks = laid(&mut app, hero, (1059, 2, true), None);
        assert_eq!(streaks.len(), 1);
        assert_eq!(streaks[0].1.colour, colour(0x80_80FF));
        let streaks = laid(&mut app, hero, (1065, 4, true), None);
        assert_eq!(streaks[0].1.colour, colour(0xFF_FF80));
    }
}
