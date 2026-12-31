//! The health rings on the ground (#2486; docs/re/fight.md, "The health rings"): a creature's ring
//! shows while its timer runs (its `+0x20C`, `opensacred_rules::fight::RING_*`), the hero's while it
//! fights or a hostile creature is near and for 7 s after it strikes itself (its poison from
//! nobody, #3045), a hostile creature's for 7 s after the hero strikes it, while it is under the
//! cursor or, with Alt held, in view. The ring lies flat under the creature,
//! drawn before it (`cCreature_render` `0x599910`, `0x4080C0`): a fan of the texture
//! `UI_DISPLAY_GROUNDSYMBOL01` over its health's share of a turn from its near side, in a colour
//! by its level against the hero's (`opensacred_rules::fight::ring_colour`), and the frame
//! `UI_DISPLAY_GROUNDSYMBOL02` whole, red; the hero's in the balance's `Healthbar` and
//! `Healthborder`. Laid over the ground by their alpha, unlit, their depth tested and not
//! written, their alpha fading over the timer's last half second. Never for the dead, the horses,
//! a creature thrown through the air or the demon's horn 6114.
//!
//! The rings lie on the ground in the world's pass, in their own layer before the models' shadows
//! (`blended::Layer::Rings`): a shadow darkens a ring as the original's drawn after it does, and
//! the models' bodies cover them.
//! The night tints them as it tints the ground under them, where the original leaves them unlit
//! (docs/decisions/drawing.md, "The health rings on the ground of the world's pass").
//!
//! The champions' and the bosses' turning symbols (`UI_DISPLAY_GROUNDSYMBOL03` and `04`,
//! `0x4087E0`) are `rank_symbols`'.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use opensacred_rules::fight::{
    RING_FIGHTS, RING_NEAR, RING_STRUCK, ring_alpha, ring_colour, ring_half_side, ring_pie,
};

use crate::blended::Layer;
use crate::frame::{Playing, WorldTick};
use crate::fx::{Effect, Orders, Quads, empty, layered, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::hero::Body;
use crate::iso;
use crate::npcs::Dies;

/// The textures of the ring's fill and its frame (`texture.pak` 682 and 683).
const FILL: &str = "UI_DISPLAY_GROUNDSYMBOL01";
const FRAME: &str = "UI_DISPLAY_GROUNDSYMBOL02";
/// The hero's colours where the balance lacks them (`Healthbar`, `Healthborder`, docs/02 §6.3).
const HERO_FILL: u32 = 0xE0FF_8030;
const HERO_FRAME: u32 = 0xFFFF_8030;
/// The demon's horn, which shows no ring but the hero's (`0x5999A6`).
const DEMON_HORN: u32 = 6114;

/// A creature's ring's timer, in seconds of the world's ticks, and its look while it shows.
#[derive(Component, Default)]
pub(crate) struct Ring {
    timer: f32,
    look: Option<Entity>,
}

/// A ring's timer as a save keeps it with its creature's doing (#3780): its seconds left.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RingTimer(f32);

impl bevy::ecs::entity::MapEntities for RingTimer {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// A ring that shows, which a save keeps with its creature's doing (#3780): its look is made again
/// as it shows.
impl crate::doings::Saves for Ring {
    type Saved = RingTimer;

    fn saved(&self, _: &crate::doings::Moment) -> Option<RingTimer> {
        (self.timer > 0.0).then_some(RingTimer(self.timer))
    }

    fn again(saved: RingTimer, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            timer: saved.0,
            look: None,
        })
    }
}

impl Ring {
    /// Its timer at least `seconds`.
    fn at_least(&mut self, seconds: f32) {
        self.timer = self.timer.max(seconds);
    }
}

/// A ring's look: its fill's mesh and its frame's.
#[derive(Component)]
struct Look {
    fill: Handle<Mesh>,
    frame: Handle<Mesh>,
}

/// Despawns the look of a ring that its creature loses, loses with it, or has replaced: one
/// that goes while its ring shows, as an undead that falls and rises again is made anew
/// (`undead::remake`, #2540), and one whose ring a load puts back over the ring it had got in the
/// meantime (`doings`, #3833), leave no ring on the ground.
fn gone(replaced: On<Discard<Ring>>, rings: Query<&Ring>, mut commands: Commands) {
    if let Some(look) = rings.get(replaced.entity).ok().and_then(|ring| ring.look) {
        commands.entity(look).try_despawn();
    }
}

/// The rings' materials, made at the first ring; none where a texture is missing.
#[derive(Resource, Default)]
struct Materials(Option<Option<[Handle<Effect>; 2]>>);

/// Runs every ring's timer down by the world's tick (`0x537ECD`–`0x537F01`): held at 0, put back
/// to 0 above 100.
fn tick(world: Res<WorldTick>, mut rings: Query<&mut Ring>) {
    let Some(seconds) = world.seconds else {
        return;
    };
    for mut ring in &mut rings {
        ring.timer = if ring.timer > 100.0 {
            0.0
        } else {
            (ring.timer - seconds).max(0.0)
        };
    }
}

/// Sets the hero's ring at each tick: 4 s while it fights, an attack's target, a strike or an art
/// under way; else 1 s while it stands in the fight by its look (`hero::in_fight`, the client's
/// bit `0x8000`), or while the stance's bit of a shoo holds (`0x599A86`, `ai::Shoos`, #3150),
/// though it held more.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn hero(
    mut commands: Commands,
    world: Res<WorldTick>,
    nearest: Res<crate::crowd::Nearest>,
    mut heroes: Query<
        (
            Entity,
            Option<&mut Ring>,
            Option<&crate::attack::Attack>,
            (
                Has<crate::attack::Striking>,
                Has<crate::making::Playing>,
                Has<crate::ai::Shoos>,
            ),
            Option<&crate::fight::Holding>,
        ),
        (With<Body>, Without<Dies>),
    >,
) {
    if world.seconds.is_none() {
        return;
    }
    for (entity, ring, attack, (striking, making, shoos), holding) in &mut heroes {
        let fights = striking || making || attack.is_some_and(|attack| attack.target().is_some());
        let timer = if fights {
            Some(RING_FIGHTS)
        } else if crate::hero::in_stance(&nearest, holding, shoos) {
            Some(RING_NEAR)
        } else {
            None
        };
        match (ring, timer) {
            (Some(mut ring), Some(timer)) => ring.timer = timer,
            (None, Some(timer)) => {
                commands.entity(entity).insert(Ring { timer, look: None });
            }
            _ => {}
        }
    }
}

/// Whether a strike from `attacker` at `target` sets the target's ring for 7 s, `hero` the hero and
/// `creature` whether the target is a creature that lives (`0x56B604`…`0x56B610`): a strike of the
/// hero's, at a creature or at the hero itself, as a poison from nobody strikes it from itself
/// (#3045).
fn rings_struck(attacker: Entity, target: Entity, hero: Option<Entity>, creature: bool) -> bool {
    Some(attacker) == hero && (creature || Some(target) == hero)
}

/// Sets a creature's ring for 7 s at each strike of the hero's at it, hit or missed, and the
/// hero's own at its strike at itself (`0x56B610`); at least 1 s under the cursor (`0x61258A`);
/// and with Alt held, every hostile one's whose ring holds 1 s or less (`0x599ACC`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn mark(
    mut commands: Commands,
    mut hits: MessageReader<crate::fight::Hit>,
    heroes: Query<Entity, With<Body>>,
    mut rings: Query<&mut Ring>,
    hostiles: Query<(Entity, &crate::ai::Mind), (Without<Body>, Without<Dies>)>,
    (foe, keys): (Res<crate::cursors::Foe>, crate::controls::Keys),
) {
    let hero = heroes.iter().next();
    let mut set = |commands: &mut Commands, target: Entity, timer: f32, exact: bool| match rings
        .get_mut(target)
    {
        Ok(mut ring) if exact => ring.timer = timer,
        Ok(mut ring) => ring.at_least(timer),
        Err(_) => {
            commands.entity(target).insert(Ring { timer, look: None });
        }
    };
    for hit in hits.read() {
        if rings_struck(
            hit.attacker,
            hit.target,
            hero,
            hostiles.contains(hit.target),
        ) {
            set(&mut commands, hit.target, RING_STRUCK, true);
        }
    }
    if let Some(target) = foe.0.filter(|&target| hostiles.contains(target)) {
        set(&mut commands, target, RING_NEAR, false);
    }
    if crate::labels::held(&keys) {
        for (target, mind) in &hostiles {
            if mind.hostile() {
                set(&mut commands, target, RING_NEAR, false);
            }
        }
    }
}

/// Lays out each ring that runs, and takes away those that do not (`0x4080C0`): its fill's fan by
/// the health's share and its frame, in their colours at their fading alpha, flat under its
/// creature.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn draw(
    mut commands: Commands,
    mut rings: Query<(
        &mut Ring,
        &GlobalTransform,
        &crate::fight::Health,
        Option<&crate::ai::Mind>,
        Option<&crate::arrows::Size>,
        Option<&InheritedVisibility>,
        (
            Has<Body>,
            Has<Dies>,
            Has<crate::riding::Horse>,
            Has<crate::making::Knocked>,
        ),
    )>,
    mut looks: Query<&Look>,
    (data, assets, mut materials): (Option<Res<Data>>, Res<AssetServer>, ResMut<Materials>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
    (rules, experience): (Res<crate::fight::Rules>, Res<crate::fight::Experience>),
    orders: Orders,
) {
    let colours = data
        .as_deref()
        .and_then(|data| data.0.tables.balance().ok())
        .map(|balance| {
            let argb = |name, default: u32| {
                balance
                    .i32(name)
                    .map_or(default, |value| u32::from_ne_bytes(value.to_ne_bytes()))
            };
            (
                argb("Healthbar", HERO_FILL),
                argb("Healthborder", HERO_FRAME),
            )
        })
        .unwrap_or((HERO_FILL, HERO_FRAME));
    for (mut ring, at, health, mind, size, visibility, (hero, dying, horse, knocked)) in &mut rings
    {
        // `cCreature_render` (`0x599910`) draws health rings only for creatures drawn by
        // `0x62AE90`'s walk, skipping creatures on hidden building floors (docs/re/drawing.md,
        // "Buildings: masks and layers").
        let shows = ring.timer > 0.0
            && health.current > 0
            && !dying
            && !horse
            && !knocked
            && visibility.is_none_or(|visibility| visibility.get())
            && (hero || mind.is_some_and(|mind| mind.hostile() && mind.creature != DEMON_HORN));
        if !shows {
            if let Some(look) = ring.look.take() {
                commands.entity(look).despawn();
            }
            continue;
        }
        let look = match ring.look {
            Some(look) if looks.contains(look) => look,
            _ => {
                let Some([fill_material, frame_material]) = materials
                    .0
                    .get_or_insert_with(|| {
                        let image = |name: &str| {
                            data.as_deref()
                                .and_then(|data| particle_texture(&data.0.assets, &assets, name))
                        };
                        let (fill, frame) = (image(FILL), image(FRAME));
                        if fill.is_none() || frame.is_none() {
                            warn!("health rings: no texture {FILL} or {FRAME}; no ring is drawn");
                        }
                        let material = |image| {
                            layered(particle_material(image, AlphaMode::Blend), Layer::Rings)
                        };
                        Some([effects.add(material(fill?)), effects.add(material(frame?))])
                    })
                    .clone()
                else {
                    continue;
                };
                let (fill, frame) = (meshes.add(empty()), meshes.add(empty()));
                let look = commands
                    .spawn((
                        Look {
                            fill: fill.clone(),
                            frame: frame.clone(),
                        },
                        Transform::IDENTITY,
                        Visibility::default(),
                        DespawnOnExit(AppState::InGame),
                    ))
                    .with_children(|parts| {
                        for (mesh, material) in [(fill, fill_material), (frame, frame_material)] {
                            parts.spawn((
                                Mesh3d(mesh),
                                MeshMaterial3d(material),
                                Transform::IDENTITY,
                                NoFrustumCulling,
                            ));
                        }
                    })
                    .id();
                ring.look = Some(look);
                look
            }
        };
        let Ok(parts) = looks.get_mut(look) else {
            continue;
        };
        let alpha = f32::from(ring_alpha(ring.timer)) / 255.0;
        let (fill, frame) = if hero {
            (argb(colours.0, alpha), argb(colours.1, alpha))
        } else {
            let level = rules.on_bronze(mind.map_or(1, |mind| mind.level));
            let [r, g, b] = ring_colour(level, experience.0.level, &rules);
            let byte = |c: u8| f32::from(c) / 255.0;
            ([byte(r), byte(g), byte(b), alpha], [1.0, 0.0, 0.0, alpha])
        };
        // Its size, 50 where its type gives none (`arrows::Size`, `0x428CE0`).
        let size = size.map_or(opensacred_rules::arrows::size(0), |size| size.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a creature's size, a small whole number"
        )]
        let half = ring_half_side(size.max(0.0) as u32, hero);
        let r = f32::from(u16::try_from(half).unwrap_or(u16::MAX));
        // At its creature's place, a riding hero's its horse's (docs/decisions/fight.md, "The
        // riding hero's ring at the horse's place").
        let place = at.translation() + Vec3::Y * crate::iso::GROUND_LIFT;
        // In the models' units, as the ring lies in its creature's frame (seen: the Seraphim's
        // ring 140 pixels across at the original's 768 high).
        let (across, down) = iso::fx_axes();
        let point = |[x, y]: [f32; 2]| place + (across * x + down * y) * iso::MODEL_SCALE;
        let uv = |[x, y]: [f32; 2]| Vec2::new((x / r + 1.0) / 2.0, (1.0 - y / r) / 2.0);
        let share = if health.most == 0 {
            0.0
        } else {
            f32::from(u16::try_from(health.current.min(health.most)).unwrap_or(u16::MAX))
                / f32::from(u16::try_from(health.most).unwrap_or(u16::MAX))
        };
        let order = orders.at(at.translation());
        let mut quads = Quads::default();
        let fan = ring_pie(share, r);
        for pair in fan[1..].windows(2) {
            let [a, b] = [pair[0], pair[1]];
            quads.push_corners(
                [point(fan[0]), point(a), point(b), point(b)],
                [uv(fan[0]), uv(a), uv(b), uv(b)],
                fill,
            );
        }
        quads.in_order(order, Vec3::ZERO);
        if let Some(mut mesh) = meshes.get_mut(&parts.fill) {
            quads.into_mesh(&mut mesh);
        }
        let mut quads = Quads::default();
        let corners = [[-r, r], [r, r], [r, -r], [-r, -r]];
        quads.push_corners(corners.map(point), corners.map(uv), frame);
        quads.in_order(order, Vec3::ZERO);
        if let Some(mut mesh) = meshes.get_mut(&parts.frame) {
            quads.into_mesh(&mut mesh);
        }
    }
}

/// An ARGB word's colour, its alpha times `alpha`, as the vertices take it.
fn argb(colour: u32, alpha: f32) -> [f32; 4] {
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    [r, g, b, a * alpha]
}

/// The health rings.
pub struct HealthRingsPlugin;

impl Plugin for HealthRingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>()
            .add_observer(gone)
            .add_systems(
                OnExit(AppState::InGame),
                |mut materials: ResMut<Materials>| {
                    materials.0 = None;
                },
            )
            .add_systems(
                Update,
                (tick, hero, mark, draw)
                    .chain()
                    .after(crate::frame::Step::Models)
                    .in_set(Playing),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_that_shows_is_kept_with_its_timer_and_one_put_out_not() {
        use crate::doings::{Moment, Saves};
        let at = Moment::default();
        let shows = Ring {
            timer: 2.5,
            look: None,
        };
        let kept = shows.saved(&at).unwrap();
        let text = crate::saves::text_of(&kept).unwrap();
        let kept: RingTimer = ron::from_str(&text).unwrap();
        let again = Ring::again(kept, &at).unwrap();
        assert_eq!((again.timer, again.look), (2.5, None));
        assert_eq!(Ring::default().saved(&at), None);
    }

    #[test]
    fn the_heros_strike_sets_its_targets_ring_and_its_own_at_itself() {
        let mut world = World::new();
        let [hero, goblin, other] = [(); 3].map(|()| world.spawn_empty().id());
        assert!(rings_struck(hero, goblin, Some(hero), true));
        // Its poison from nobody strikes it from itself (#3045).
        assert!(rings_struck(hero, hero, Some(hero), false));
        // Another's strike, or the hero's at what is no creature, sets none.
        assert!(!rings_struck(other, goblin, Some(hero), true));
        assert!(!rings_struck(other, hero, Some(hero), false));
        assert!(!rings_struck(hero, other, Some(hero), false));
        assert!(!rings_struck(hero, hero, None, false));
    }

    #[test]
    fn a_creature_despawned_while_its_ring_shows_takes_the_rings_look_with_it() {
        let mut app = App::new();
        app.add_observer(gone);
        let look = app.world_mut().spawn_empty().id();
        let other = app.world_mut().spawn_empty().id();
        let fallen = app
            .world_mut()
            .spawn(Ring {
                timer: 7.0,
                look: Some(look),
            })
            .id();
        let standing = app
            .world_mut()
            .spawn(Ring {
                timer: 7.0,
                look: Some(other),
            })
            .id();
        app.world_mut().entity_mut(fallen).despawn();
        app.update();
        assert!(app.world().get_entity(look).is_err());
        assert!(app.world().get_entity(standing).is_ok());
        assert!(app.world().get_entity(other).is_ok());
    }

    #[test]
    fn a_ring_put_over_one_that_shows_takes_the_old_look_away() {
        let mut app = App::new();
        app.add_observer(gone);
        let look = app.world_mut().spawn_empty().id();
        let hero = app
            .world_mut()
            .spawn(Ring {
                timer: 7.0,
                look: Some(look),
            })
            .id();
        // A ring's timer set again keeps its look.
        app.world_mut().get_mut::<Ring>(hero).unwrap().timer = 3.0;
        app.update();
        assert!(app.world().get_entity(look).is_ok());
        // A load's ring put over it, its look to be made again, takes the old one away.
        app.world_mut().entity_mut(hero).insert(Ring {
            timer: 5.0,
            look: None,
        });
        app.update();
        assert!(app.world().get_entity(look).is_err());
        assert!(app.world().get::<Ring>(hero).is_some());
    }

    #[test]
    fn hidden_hostile_spawns_no_health_ring_and_despawns_existing_look() {
        // docs/re/drawing.md, "Buildings: masks and layers"; docs/re/fight.md, "The health rings"
        // (`0x599910`, `0x62AE90`): hidden creatures on closed building floors get no ring look,
        // and hiding a creature despawns its existing ring look.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Effect>()
            .init_asset::<Mesh>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<crate::models::Anchors>()
            .init_resource::<crate::fight::Rules>()
            .init_resource::<crate::fight::Experience>()
            .add_systems(Update, draw);
        let mats = {
            let mut effects = app.world_mut().resource_mut::<Assets<Effect>>();
            let m = effects.add(Effect::default());
            [m.clone(), m]
        };
        app.insert_resource(Materials(Some(Some(mats))));

        let hostile = |side: u8| {
            let mut mind =
                crate::ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
            mind.side = side;
            mind
        };
        let visible = app
            .world_mut()
            .spawn((
                Ring {
                    timer: 1.0,
                    look: None,
                },
                GlobalTransform::IDENTITY,
                crate::fight::Health {
                    current: 50,
                    most: 100,
                    level: 1,
                },
                hostile(2),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        let hidden = app
            .world_mut()
            .spawn((
                Ring {
                    timer: 1.0,
                    look: None,
                },
                GlobalTransform::IDENTITY,
                crate::fight::Health {
                    current: 50,
                    most: 100,
                    level: 1,
                },
                hostile(2),
                InheritedVisibility::HIDDEN,
            ))
            .id();

        app.update();
        let visible_look = app
            .world()
            .get::<Ring>(visible)
            .and_then(|ring| ring.look)
            .expect("visible hostile spawns a health ring look");
        assert!(app.world().get_entity(visible_look).is_ok());
        assert!(
            app.world()
                .get::<Ring>(hidden)
                .and_then(|r| r.look)
                .is_none()
        );

        // Hiding the visible hostile despawns its existing ring look.
        app.world_mut()
            .entity_mut(visible)
            .insert(InheritedVisibility::HIDDEN);
        app.update();
        assert!(
            app.world()
                .get::<Ring>(visible)
                .and_then(|r| r.look)
                .is_none()
        );
        assert!(app.world().get_entity(visible_look).is_err());
    }
}
