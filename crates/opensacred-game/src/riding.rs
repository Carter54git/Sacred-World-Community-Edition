//! The hero on horseback (#2299; docs/re/horses.md, "Mounting", "Getting off and being thrown
//! off", "The control and the gait"): a click on a horse sends the hero to the point by it that
//! it mounts from (`0x59A3E0`), where it plays its mount and sits on the horse's `horse_bone`;
//! riding, the hero goes at its horse's speeds, the horse under it playing its walk or run, by no
//! stair, teleport or entrance (`hero::run`); Shift with a click on its horse, or its horse gone,
//! gets it off at the point by the horse. A horse mounted is the hero's own (#2301): the
//! portraits' column shows its button and its health's bar, whose click mounts it within 250
//! and calls it from farther.
//!
//! A horse's slot 0 holds its bridle ([`Bridle`], #2316): a bridle of the backpack used with the
//! right button goes onto the hero's own horse, the one there before back into its cell
//! (`0x6C0D96`); the button's right click takes it back into the backpack where it fits
//! (`0x6D6EDB`); the ridden horse's counts among its rider's items (`0x552660`,
//! `equipment::refit`); and a horse let go as the hero takes another throws it down ([`own`],
//! #2910). A stable's horse holds its gear in its slot 1
//! (`EquipNPC`, `0x54ACC0`), which neither reads.
//!
//! Beside them: the horse's description ([`description`], `0x55C9F0`, #2301, #2401), which the
//! mount's bar shows (`bar_tips`), and from the saddle the slot of an art that may not be made on
//! horseback (`tooltip`); the rider's most health raised by the horse under it ([`Saddle`],
//! #2302); the rider thrown off by a knock-down ([`throw_off`], #2311) and its horse felled in
//! its place by a lethal blow ([`fell`]); the Seraphim's bolts' effects ended on a rider
//! ([`unbolt`], #3134); a loaded save's rider seated again ([`seat_again`], #3743); the line of a
//! hero that may not ride and the call's whistles (#1180); and the command `ride` ([`ride`]).

use std::time::Duration;

use bevy::prelude::*;
use opensacred_rules::horses;

use crate::ai::Mind;
use crate::attack::{self, Aim};
use crate::controls::{Action, Keys};
use crate::crowd::InTheWay;
use crate::fight::Health;
use crate::frame::Step;
use crate::game::AppState;
use crate::hero::{self, Body, Clips, GameSpeed, Hero};
use crate::npcs::{Dies, Npcs, Steered, Walk};

/// A horse, a creature of `Creature.pak` class 4, of its class 1 to 9 (`+0x400`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Horse {
    pub class: u8,
}

/// Marker on boat `1879` (`opensacred_rules::horses::BOAT`), which mounts like a horse and enters
/// water cells of low nibble 2 (`0x4EBCA0`; docs/re/horses.md, "The types and the links").
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Boat;

/// The item of a horse's slot 0, its bridle (`TYPE_HORSEBIT_*`, the category 29).
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Bridle(pub opensacred_rules::drops::Dropped);

/// The category of the bridles.
pub const BRIDLES: u8 = 29;

/// The bridle of the hero's own horse, as a save keeps it.
pub fn bridle_of(world: &World) -> Option<opensacred_rules::drops::Dropped> {
    let horse = world.get_resource::<Owned>()?.0?;
    Some(world.get::<Bridle>(horse)?.0.clone())
}

/// Puts a loaded save's bridle back on the hero's own horse, made again just before.
pub fn bridle_again(world: &mut World, bridle: Option<opensacred_rules::drops::Dropped>) {
    let (Some(dropped), Some(horse)) = (bridle, world.get_resource::<Owned>().and_then(|o| o.0))
    else {
        return;
    };
    if let Ok(mut entity) = world.get_entity_mut(horse) {
        entity.insert(Bridle(dropped));
    }
}

/// A bridle of the backpack used with the right button, its key in the grid, for the hero's own
/// horse (the items' page, `0x6C0D96`).
#[derive(Message, Clone, Copy, Debug)]
pub struct PutBridle(pub u32);

/// The hero's own horse, the owners linked both ways at the mount's end (`+0x570`, `0x55C640`):
/// the portraits' column shows its button and the mount's bar while the hero owns it, ridden or
/// not (`0x6D7A5C`); its death under the hero loses it (`0x5375C0`), one left alone keeps the
/// link. No sector keeps it: it stays in the world wherever it is left, as the original's
/// object does (#2301).
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owned(pub Option<Entity>);

/// What a horse's description tells (`0x55C9F0`, #2301; docs/decisions/horses.md, "Horse tooltips
/// show actual price and omit hero resistances"): the horse's class, level, displayed price
/// (`horses::asking` for unowned horses, `horses::paid_for` or `0` when dead for the hero's owned
/// horse) and computed pace (`0x585070`, stats `+0x40`), its row of the horse data and the
/// balance's `HorseOverrideTime`, the local hero's level and riding skill (22), and, while the
/// horse holds the effect 24, the trample's seconds left and what is left of its damage in all
/// (the effect's `+0x18` and `+0x4`).
pub(crate) struct Described<'a> {
    pub horse: (u8, u32),
    pub price: u32,
    pub pace: u32,
    pub data: (&'a horses::Row, f32),
    pub hero: (u32, u32),
    pub running: Option<(f32, f32)>,
}

/// The horse's description (`0x55C9F0`, the format `0x95692C`): its class's name (the text
/// `9069 + class`), its price (buy asking or sell payout; docs/decisions/horses.md, "Horse
/// tooltips show actual price and omit hero resistances"), its level, its computed pace (the
/// stats' `+0x40`, `0x585070`), the trample's seconds, damage and regeneration of the hero on it
/// ([`horses::trample`]), the health bonus ([`horses::health_bonus`]), and the riding skill it
/// needs, each number truncated. While the horse tramples (it holds the effect 24), the other
/// format (`0x956A24`) tells after the trample's seconds those left, rounded, and after its
/// damage what is left of it, in brackets (#2401).
pub(crate) fn description(
    texts: Option<&crate::lines::Texts>,
    described: &Described,
) -> Vec<crate::tooltip::Line> {
    use crate::tooltip::{Line, WHITE};
    let text = |name: &str| {
        texts
            .and_then(|texts| texts.named(name))
            .unwrap_or(name)
            .to_owned()
    };
    let Described {
        horse: (class, level),
        price,
        pace,
        data: (row, time),
        hero: (hero_level, skill),
        running,
    } = *described;
    let trample = horses::trample(row, (level, hero_level, skill), time);
    let bonus = horses::health_bonus(row, level, hero_level);
    let class_name = text(&(CLASS_NAMES + u32::from(class)).to_string());
    // The seconds left rounded (`_ftol` of `+0x18` plus 0.5), the damage left whole (`+0x4`).
    let (seconds_left, damage_left) = running.map_or((String::new(), String::new()), |(s, d)| {
        (
            format!(" ({}s)", truncated(s + 0.5)),
            format!(" ({})", truncated(d)),
        )
    });
    [
        format!("{}: {class_name}", text(CLASS_LABEL)),
        format!("{}: {price}", text(PRICE_LABEL)),
        format!("{}: {level}", text(LEVEL_LABEL)),
        format!("{}: {pace}", text(PACE_LABEL)),
        format!(
            "{}: {}s{seconds_left}",
            text("UI_TT_OVERRIDETIME"),
            truncated(trample.seconds)
        ),
        format!(
            "{}: {}{damage_left}",
            text("UI_TT_OVERRIDEDAMAGE"),
            truncated(trample.damage)
        ),
        format!(
            "{}: {}s",
            text("UI_TT_OVERRIDEREGENERATION"),
            truncated(trample.regeneration)
        ),
        format!("{}: {bonus}%", text("UI_TT_OVERRIDEHPBONUS")),
        format!("{}: {}", text(RIDING_LABEL), row.riding),
    ]
    .into_iter()
    .map(|line| Line::of(line, WHITE))
    .collect()
}

/// What the horse's description reads ([`description`]): the horses, the horse data, the
/// balance's prices and trample's time, the owned horse, and the hero's level, riding and trading
/// skills, seat and what it holds.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct HorseSheet<'w, 's> {
    npcs: Option<Res<'w, Npcs>>,
    data: Option<Res<'w, crate::game::Data>>,
    arts: Option<Res<'w, crate::arts::HeroArts>>,
    owned: Option<Res<'w, Owned>>,
    experience: Res<'w, crate::fight::Experience>,
    horses: Query<'w, 's, SheetHorse>,
    heroes: Query<'w, 's, SheetHero, With<Body>>,
}

/// What the description reads of a horse: its class, live or stashed mind, death flag, computed
/// combat values, and active trample state.
type SheetHorse = (
    &'static Horse,
    Option<&'static crate::ai::Mind>,
    Option<&'static crate::npcs::Stashed>,
    Has<Dies>,
    Option<&'static crate::fight::Combat>,
    Option<&'static crate::trample::Trampling>,
);

/// What the description reads of the hero: its seat and what it holds.
type SheetHero = (
    Option<&'static Seat>,
    Option<&'static crate::fight::Holding>,
);

impl HorseSheet<'_, '_> {
    /// The horse that the hero rides, and whether it holds a bow or a crossbow ([`riding_with`]).
    pub(crate) fn ridden(&self) -> Option<(Entity, bool)> {
        let (seat, holding) = self.heroes.iter().next()?;
        let bow = riding_with(seat, holding)?;
        Some((seat?.ridden()?, bow))
    }

    /// The description of the horse `horse` for the hero, of the texts `texts` (`0x55C9F0`;
    /// docs/decisions/horses.md, "Horse tooltips show actual price and omit hero resistances"):
    /// its class, level and Trading-adjusted buy or sell price (0 for a dead owned horse), the
    /// horse data's row and the balance's prices and trample's time, and the hero's level and
    /// riding skill.
    pub(crate) fn lines(
        &self,
        horse: Entity,
        texts: Option<&crate::lines::Texts>,
    ) -> Option<Vec<crate::tooltip::Line>> {
        let (kind, mind, stashed, dead, combat, trampling) = self.horses.get(horse).ok()?;
        let level = mind
            .map(|mind| mind.level)
            .or_else(|| stashed.map(|stashed| stashed.mind.level))?;
        let row = self
            .npcs
            .as_deref()
            .map(|npcs| npcs.horse_row(kind.class))
            .unwrap_or_default();
        let pace = combat.map_or(row.pace, |combat| truncated(combat.0.pace));
        let balance = self
            .data
            .as_deref()
            .and_then(|data| data.0.tables.balance().ok());
        let prices = horses::Prices::of(balance);
        let time = crate::trample::override_time(self.data.as_deref());
        let skill_of = |id: u8| {
            self.arts
                .as_deref()
                .and_then(|arts| arts.skills.iter().find(|&&(skill, _)| skill == id))
                .map_or(0, |&(_, level)| level)
        };
        let skill = skill_of(RIDING_SKILL);
        let trading = skill_of(TRADING_SKILL);
        let asking = horses::asking(prices.price(kind.class, level), trading);
        let owned = self.owned.as_deref().and_then(|owned| owned.0) == Some(horse);
        let price = if owned {
            if dead { 0 } else { horses::paid_for(asking) }
        } else {
            asking
        };
        Some(description(
            texts,
            &Described {
                horse: (kind.class, level),
                price,
                pace,
                data: (&row, time),
                hero: (self.experience.0.level, skill),
                running: trampling.map(|trampling| (trampling.left, trampling.value)),
            },
        ))
    }
}

/// The trading and riding skills.
const TRADING_SKILL: u8 = 21;
const RIDING_SKILL: u8 = 22;

/// Who owns a horse, as the cursor tells it (`0x55C630`, the creature of the id `+0x570`): no one,
/// the hero, a horse trader (`+0x200` bit `0x4000000`) or another NPC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    None,
    Hero,
    Trader,
    Another,
}

/// What the cursor asks of a horse (#2936): its owner, its stable's trader where it has one
/// (`stables::Stabled`), and whether the hero may ride it (`0x4267D0`).
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct HorseOwners<'w, 's> {
    horses: Query<
        'w,
        's,
        (
            &'static Horse,
            Option<&'static crate::stables::Stabled>,
            Option<&'static crate::ai::Mind>,
        ),
    >,
    names: Query<
        'w,
        's,
        (
            &'static crate::npcs::ScriptName,
            Option<&'static crate::npcs::Trades>,
        ),
    >,
    owned: Res<'w, Owned>,
    hero: Option<Res<'w, Hero>>,
    arts: Option<Res<'w, crate::arts::HeroArts>>,
    npcs: Option<Res<'w, Npcs>>,
}

impl HorseOwners<'_, '_> {
    /// The owner of the horse `horse` and whether the hero may ride it; none for no horse.
    pub(crate) fn of(&self, horse: Entity) -> Option<(Owner, bool)> {
        let (kind, stabled, mind) = self.horses.get(horse).ok()?;
        let owner = if self.owned.0 == Some(horse) {
            Owner::Hero
        } else if let Some(stabled) = stabled {
            // Matches `stables::opened` (`0x6BE6E0`; docs/decisions/interface.md,
            // "Horse window of its own state"): a stabled horse whose owner is not in the
            // world, or is a horse trader, is for sale; only a spawned non-trader owner is another
            // NPC's horse to steal or refuse.
            let another = self
                .names
                .iter()
                .find(|(name, _)| name.0.eq_ignore_ascii_case(&stabled.trader))
                .is_some_and(|(_, trades)| {
                    trades.is_none_or(|trades| trades.0 & opensacred_rules::quests::TRADER == 0)
                });
            if another {
                Owner::Another
            } else {
                Owner::Trader
            }
        } else {
            Owner::None
        };
        let hero = self.hero.as_deref()?;
        let (kind_of_hero, riding) = rider(hero, self.arts.as_deref());
        let row = self
            .npcs
            .as_deref()
            .map(|npcs| npcs.horse_row(kind.class))
            .unwrap_or_default();
        let barred = mind.is_some_and(|mind| mind.flags & MOUNT_BARRED_FLAGS != 0);
        Some((owner, !barred && horses::rides(kind_of_hero, riding, &row)))
    }
}

/// The description's texts: the class's label and the class names from `9069 + 1`, the price's,
/// the level's, the pace's and the riding's labels (`0x236D`, `0x236B`, `0x42E`, `0x44A`,
/// `0x24CD`).
const CLASS_NAMES: u32 = 9069;
const CLASS_LABEL: &str = "9069";
const PRICE_LABEL: &str = "9067";
const LEVEL_LABEL: &str = "1070";
const PACE_LABEL: &str = "1098";
const RIDING_LABEL: &str = "9421";

/// `x` truncated toward 0 as the original's `_ftol`, at least 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a value of a description, whole and within a u32"
)]
pub(crate) fn truncated(x: f32) -> u32 {
    x.max(0.0) as u32
}

/// The mark of the hero's own horse ([`Owned`]), by which a save keeps it apart from its
/// sector's creatures, as a follower (`npcs::mount_of`).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnHorse;

/// Removes the bridle from `horse`'s slot 0 and throws it on the ground wherever it wears one
/// (`0x55C640`, `0x4E9900(0)`; docs/decisions/horses.md,
/// "The old horse's bridle thrown by its own slot").
pub(crate) fn throw_bridle(world: &mut World, horse: Entity) {
    let Ok(mut entity) = world.get_entity_mut(horse) else {
        return;
    };
    let thrown = entity.take::<Bridle>();
    let place = entity
        .get::<GlobalTransform>()
        .map(GlobalTransform::translation)
        .or_else(|| entity.get::<Transform>().map(|at| at.translation));
    let floor = entity
        .get::<crate::crowd::InTheWay>()
        .and_then(|way| way.level);
    if let (Some(Bridle(bridle)), Some(at)) = (thrown, place) {
        info!(
            "riding: {horse}, let go, throws down its bridle {}",
            bridle.item
        );
        if let Err(error) =
            world.run_system_cached_with(crate::drops::throw_down, (bridle, (at, floor)))
        {
            warn!("riding: the bridle is not thrown down: {error}");
        }
    }
}

/// Makes `horse` the hero's own (the owners linked both ways, `0x55C640`): no sector keeps it
/// any longer, no stable's any longer, and it goes with the game alone. A horse owned before is no
/// longer, returns to its sector's streamer, and throws down its bridle, its slot 0's, wherever it
/// wears one ([`throw_bridle`]; docs/decisions/horses.md,
/// "The old horse's bridle thrown by its own slot").
pub fn own(world: &mut World, horse: Entity) {
    let before = world.get_resource::<Owned>().and_then(|owned| owned.0);
    if let Some(before) = before.filter(|&before| before != horse)
        && world.get_entity(before).is_ok()
    {
        if let Ok(mut entity) = world.get_entity_mut(before) {
            entity.remove::<OwnHorse>();
        }
        throw_bridle(world, before);
        let at = world
            .get::<GlobalTransform>(before)
            .map(GlobalTransform::translation)
            .or_else(|| world.get::<Transform>(before).map(|at| at.translation));
        if let Some(at) = at
            && world.contains_resource::<crate::sectors::Streamer>()
        {
            let sector = crate::music::sector_of(at.x, at.z);
            world.resource_scope(|world, mut streamer: Mut<crate::sectors::Streamer>| {
                let mut commands = world.commands();
                streamer.adopt(&mut commands, sector, before);
            });
            world.flush();
        }
    }
    world.insert_resource(Owned(Some(horse)));
    if let Some(mut streamer) = world.get_resource_mut::<crate::sectors::Streamer>() {
        streamer.disown(horse);
    }
    if let Ok(mut entity) = world.get_entity_mut(horse) {
        entity
            .remove::<crate::stables::Stabled>()
            .insert((OwnHorse, DespawnOnExit(AppState::InGame)));
    }
}

/// The horse under the riding hero, by which its most health rises while it rides (`0x5658F0`
/// at `0x565D05`, #2302): its row of the horse data and its level.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Saddle {
    pub row: horses::Row,
    pub level: u32,
}

impl Saddle {
    /// The most health `most` of a hero of the level `rider` raised by the horse under it, if
    /// any ([`horses::raised_health`]).
    pub fn raise(saddle: Option<&Self>, most: u32, rider: u32) -> u32 {
        saddle.map_or(most, |saddle| {
            horses::raised_health(&saddle.row, saddle.level, rider, most)
        })
    }
}

/// Ends the Seraphim's bolts' effects, the BFG's 16 and the railgun's 17, on a hero that rides,
/// as the stats' update ends them on a creature of `+0x14` bit 2 (`0x562DA1`; docs/re/arts.md,
/// "The effects", #3134): her bolts are no rider's, nor are 1018 and 1019 made on horseback.
fn unbolt(mut riders: Query<(&Seat, &mut crate::effects::Effects)>) {
    use opensacred_rules::arts::{BFG, RAILGUN};
    for (seat, mut effects) in &mut riders {
        if seat.ridden().is_some() && (effects.holds(BFG) || effects.holds(RAILGUN)) {
            debug!("riding: the rider's bolts end");
            effects.remove(BFG);
            effects.remove(RAILGUN);
        }
    }
}

/// The hero's seat on a horse, from its walk to the horse to its getting off.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum Seat {
    /// Walking to the point by its horse that it mounts from, its heading there, and how many
    /// stuck approach tries have elapsed without the point moving (`0x53A170` sub-state 4).
    Approaching {
        horse: Entity,
        point: Vec3,
        heading: Vec3,
        tries: u8,
    },
    /// Playing its mount at the point, for `left` seconds still.
    Mounting { horse: Entity, left: f32 },
    /// On its horse, at its speeds (`0x4F75F0`), its model shifted by `offset` onto the horse's
    /// bone, in its own units.
    Riding {
        horse: Entity,
        speeds: [f32; 2],
        offset: Vec3,
    },
    /// Playing its dismount at the point by the horse, for `left` seconds still.
    Dismounting { left: f32 },
}

/// The hero's seat as a save keeps it (#3763): its walk to a horse or its mount, the horse by
/// its name, or its dismount; the ride itself the save's world keeps (#3743).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SavedSeat {
    Approaching {
        #[serde(with = "crate::names::required")]
        horse: Entity,
        point: Vec3,
        heading: Vec3,
    },
    Mounting {
        #[serde(with = "crate::names::required")]
        horse: Entity,
        left: f32,
    },
    Dismounting {
        left: f32,
    },
}

impl bevy::ecs::entity::MapEntities for SavedSeat {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        match self {
            Self::Approaching { horse, .. } | Self::Mounting { horse, .. } => {
                *horse = mapper.get_mapped(*horse);
            }
            Self::Dismounting { .. } => {}
        }
    }
}

impl crate::doings::Saves for Seat {
    type Saved = SavedSeat;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedSeat> {
        match *self {
            Self::Approaching {
                horse,
                point,
                heading,
                ..
            } => Some(SavedSeat::Approaching {
                horse,
                point,
                heading,
            }),
            Self::Mounting { horse, left } => Some(SavedSeat::Mounting { horse, left }),
            Self::Dismounting { left } => Some(SavedSeat::Dismounting { left }),
            Self::Riding { .. } => None,
        }
    }

    fn again(saved: SavedSeat, _: &crate::doings::Moment) -> Option<Self> {
        let found = |horse| crate::names::found(Some(horse));
        Some(match saved {
            SavedSeat::Approaching {
                horse,
                point,
                heading,
            } => Self::Approaching {
                horse: found(horse)?,
                point,
                heading,
                tries: 0,
            },
            SavedSeat::Mounting { horse, left } => Self::Mounting {
                horse: found(horse)?,
                left,
            },
            SavedSeat::Dismounting { left } => Self::Dismounting { left },
        })
    }
}

impl Seat {
    /// Whether its clip plays, the hero going nowhere: mounting or getting off.
    pub fn busy(&self) -> bool {
        matches!(self, Self::Mounting { .. } | Self::Dismounting { .. })
    }

    /// Its speeds riding, walking and running.
    pub fn speeds(&self) -> Option<[f32; 2]> {
        match self {
            Self::Riding { speeds, .. } => Some(*speeds),
            _ => None,
        }
    }

    /// The horse it rides.
    pub fn ridden(&self) -> Option<Entity> {
        match self {
            Self::Riding { horse, .. } => Some(*horse),
            _ => None,
        }
    }
}

/// The facing of a rider of the creature type `rider`, and of the mount of the type `mount` it
/// sits on, as `turn` turns the pair to `direction` (docs/re/horses.md, "The mount's turns"): the
/// line turned by the turn's angle, a positive one clockwise on the screen
/// (`opensacred_rules::horses::mount_angle`); none for a line of no length, which leaves the pair
/// facing as it faced (docs/decisions/arts.md, "Self-made arts keep the maker's facing").
pub(crate) fn mount_facing(
    direction: Vec3,
    turn: opensacred_rules::horses::MountTurn,
    (rider, mount): (u32, u32),
) -> Option<Quat> {
    let direction = direction.with_y(0.0);
    if direction.length_squared() < f32::EPSILON {
        return None;
    }
    let angle = opensacred_rules::horses::mount_angle(turn, rider, mount);
    Some(Quat::from_rotation_y(-angle) * crate::hero::facing(direction))
}

/// A horse that the hero rides, its place in the way kept aside: it stands under the hero, and a
/// hit that reaches it strikes its rider once (docs/decisions/fight.md, "A ridden horse's hit
/// strikes its rider once").
#[derive(Component, Clone, Debug)]
pub struct Ridden {
    pub rider: Entity,
    way: Option<InTheWay>,
}

impl Ridden {
    /// A horse ridden by `rider`, its place in the way `way` kept aside.
    pub(crate) fn by(rider: Entity, way: Option<InTheWay>) -> Self {
        Self { rider, way }
    }

    /// Its place in the way, kept aside while it is ridden.
    pub(crate) fn way(&self) -> Option<&InTheWay> {
        self.way.as_ref()
    }
}

pub struct RidingPlugin;

impl Plugin for RidingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Owned>()
            .add_message::<PutBridle>()
            .add_systems(OnEnter(AppState::InGame), |mut commands: Commands| {
                commands.insert_resource(Owned::default());
            })
            .add_systems(
                Update,
                (press_horse, unbridle)
                    .before(hero::steer)
                    .in_set(crate::frame::Unpaused)
                    .run_if(crate::cinema::free),
            )
            .add_systems(
                Update,
                bridle
                    .after(Step::Models)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                pick.before(hero::steer)
                    .before(crate::talk::pick)
                    .after(attack::aim)
                    .in_set(crate::frame::Unpaused),
            )
            .add_systems(
                Update,
                (
                    approach,
                    mount,
                    dismount,
                    // A rider's death takes its clip as a rider's before it is thrown off.
                    carry.after(hero::fall),
                    saddle,
                    unbolt,
                )
                    .chain()
                    .after(hero::run)
                    .in_set(Step::HeroMove),
            )
            .add_systems(
                PostUpdate,
                seat.after(bevy::app::AnimationSystems)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// The hero's values made again as it mounts a horse and as it leaves it, by whatever way
/// (`0x5796A0`, docs/re/horses.md): its most health raised by the horse under it
/// ([`Saddle`]), or no longer, its health kept and held at the most (**seen** in the original:
/// the Seraphim of the level 30 at 403 of 992 mounted a horse of the level 1 and kept her
/// health below the most of 1,005; at 401 of 1,005 she got off and kept it below 992).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn saddle(
    mut commands: Commands,
    (experience, rules, npcs): (
        Res<crate::fight::Experience>,
        Res<crate::fight::Rules>,
        Option<Res<Npcs>>,
    ),
    mut heroes: Query<
        (
            Entity,
            Option<&Seat>,
            Option<&Saddle>,
            &crate::fight::Base,
            Option<&crate::fight::Holding>,
            &mut crate::fight::Health,
        ),
        With<Body>,
    >,
    horses: Query<(&Horse, &crate::ai::Mind)>,
) {
    for (hero, seat, saddle, base, holding, mut health) in &mut heroes {
        let under = seat
            .and_then(Seat::ridden)
            .and_then(|horse| horses.get(horse).ok())
            .map(|(horse, mind)| Saddle {
                row: npcs
                    .as_deref()
                    .map(|npcs| npcs.horse_row(horse.class))
                    .unwrap_or_default(),
                level: mind.level,
            });
        if under.as_ref() == saddle {
            continue;
        }
        match under {
            Some(under) => commands.entity(hero).insert(under),
            None => commands.entity(hero).remove::<Saddle>(),
        };
        let level = experience.level;
        let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
        let skills = opensacred_rules::fight::hero_skills(base, level, &holds);
        let most = Saddle::raise(
            under.as_ref(),
            opensacred_rules::fight::hero_health_held(base, level, &holds, &skills, &rules),
            level,
        );
        debug!(
            "riding: the hero's most health {} becomes {most}",
            health.most
        );
        health.most = most;
        health.current = health.current.min(most);
    }
}

/// Whether the hero rides, and holds a ranged weapon where it does (a bow, a crossbow or a gun:
/// `equipment::RANGED`, `0x54A2A0`), for the arts' test of horseback (`0x54FC20`, `0x52FEEB`);
/// none on foot.
pub fn riding_with(seat: Option<&Seat>, holding: Option<&crate::fight::Holding>) -> Option<bool> {
    seat.and_then(Seat::ridden)
        .map(|_| holding.is_some_and(|holding| holding.0.ranged))
}

/// The rider's type and skill 22, by which it may ride a horse (`0x4267D0`).
fn rider(hero: &Hero, arts: Option<&crate::arts::HeroArts>) -> (u32, u32) {
    let riding = arts
        .and_then(|arts| arts.skills.iter().find(|&&(skill, _)| skill == 22))
        .map_or(0, |&(_, level)| level);
    (hero.creature, riding)
}

/// The line of the hero of the type `hero` that may not ride a horse (`0x67C246`, by the table
/// `0x684C34`): its class's `SOUND_FX_NOTMYHORSE01_*`, the Vampiress's in both her forms.
fn refused(hero: u32) -> Option<&'static str> {
    Some(match hero {
        1 => "SOUND_FX_NOTMYHORSE01_SERA",
        2 => "SOUND_FX_NOTMYHORSE01_GLAD",
        3 => "SOUND_FX_NOTMYHORSE01_MAGE",
        4 => "SOUND_FX_NOTMYHORSE01_DELF",
        5 => "SOUND_FX_NOTMYHORSE01_HELF",
        6 | 7 => "SOUND_FX_NOTMYHORSE01_VAMP",
        8 => "SOUND_FX_NOTMYHORSE01_DWARF",
        9 => "SOUND_FX_NOTMYHORSE01_DEMON",
        _ => return None,
    })
}

/// The hero `me` of the type `hero` refused a horse: its class's line ([`refused`], the sound
/// event (9, `0x26`), `0x67C246`) at it, at its sample's rate.
fn refusal(sfx: Option<&crate::sfx::Sfx>, hero: u32, me: Entity) -> Option<crate::sfx::Play> {
    let (id, _) = sfx?.named(refused(hero)?)?;
    Some(crate::sfx::Play {
        sound: crate::sfx::Of::Id(id),
        at: Some(me),
        rate: (0.5, crate::sfx::Roll::None),
    })
}

/// The call's whistles, one at random (the sound event (9, `0x25`), `0x67C1B0`: `rand() % 3`).
const WHISTLES: u32 = 7012;
const WHISTLE_COUNT: u32 = 3;

/// Horse `+0x1F4` flag bits that bar mounting (`0x53A170` sub-state 0; docs/re/horses.md,
/// "Mounting").
const MOUNT_BARRED_FLAGS: u32 = 0xF0;

/// Stuck approach tries before nudging the horse aside (`0x53A170` sub-state 4; docs/re/horses.md,
/// "Mounting"): a nudge triggers once tries exceed this bound.
const APPROACH_NUDGE_AFTER: u8 = 3;

/// Half-extent in world units within which a stuck mount approach nudges the horse aside
/// (`0x53A170` sub-state 4; docs/re/horses.md, "Mounting").
const NUDGE_RADIUS: f32 = 50.0;

/// Whether a mount point (`0x59A3E0`) lies on a cell of low nibble 3 or 5 to 10 (teleports,
/// stairs, entrances, exits; `0x53A170` sub-state 0, docs/re/horses.md, "Mounting").
fn mount_point_barred(
    heights: Option<&crate::terrain::Heights>,
    point: Vec3,
    level: crate::terrain::Level,
) -> bool {
    heights
        .and_then(|heights| heights.nibble(crate::paths::cell_of(point.x, point.z), level))
        .is_some_and(|nibble| matches!(nibble, 3 | 5..=10))
}

/// Picks a walkable non-barred target within `±NUDGE_RADIUS` of `at` (distinct from the horse's
/// own cell) to nudge a horse aside when an approach is stuck (`0x53A170` sub-state 4).
fn nudge_target(
    at: Vec3,
    level: crate::terrain::Level,
    heights: &crate::terrain::Heights,
    dice: Option<&mut crate::drops::Dice>,
) -> Option<Vec3> {
    let origin = crate::paths::cell_of(at.x, at.z);
    let check = |dx: f32, dz: f32| -> Option<Vec3> {
        let candidate = Vec3::new(at.x + dx, at.y, at.z + dz);
        let cell = crate::paths::cell_of(candidate.x, candidate.z);
        (cell != origin
            && heights.walkable_on(cell, level)
            && !heights.barred_to_riders(cell, level))
        .then_some(candidate)
    };
    if let Some(dice) = dice {
        let span = 2 * i32::from(50_u8) + 1;
        for _ in 0..8 {
            let rx = i16::try_from(dice.0.below(u32::try_from(span).unwrap_or(101))).unwrap_or(50);
            let rz = i16::try_from(dice.0.below(u32::try_from(span).unwrap_or(101))).unwrap_or(50);
            let dx = f32::from(rx - 50);
            let dz = f32::from(rz - 50);
            if let Some(target) = check(dx, dz) {
                return Some(target);
            }
        }
    }
    const OFFSETS: [(f32, f32); 8] = [
        (NUDGE_RADIUS, 0.0),
        (-NUDGE_RADIUS, 0.0),
        (0.0, NUDGE_RADIUS),
        (0.0, -NUDGE_RADIUS),
        (35.0, 35.0),
        (-35.0, 35.0),
        (35.0, -35.0),
        (-35.0, -35.0),
    ];
    OFFSETS.into_iter().find_map(|(dx, dz)| check(dx, dz))
}

/// A click on a horse (`0x6172C0`, the creature event 7): on foot, the hero goes to mount it where
/// it may ride it (`0x53A170`'s sub-state 0); riding, Shift with a click on its own horse gets it
/// off (the event `0x101`). A horse of another rider, dead or lying beyond 1,879 takes no click.
/// A [`crate::hero::Deaf`] hero loses the press, its last order kept.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn pick(
    mut commands: Commands,
    (buttons, keys): (Res<ButtonInput<MouseButton>>, Keys),
    (pointer, under): (
        Res<crate::hud::Pointer>,
        Res<crate::under_cursor::UnderCursor>,
    ),
    mut aim: ResMut<Aim>,
    (hero, npcs, arts, heights): (
        Res<Hero>,
        Option<Res<Npcs>>,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::terrain::Heights>>,
    ),
    horses: Query<
        (
            Entity,
            &GlobalTransform,
            &Horse,
            &Health,
            Option<&Ridden>,
            Option<&Mind>,
        ),
        (Without<Dies>, Without<crate::stables::Stabled>),
    >,
    bones: (Query<&Children>, Query<(&Name, &GlobalTransform)>),
    mut heroes: Query<
        (
            Entity,
            &Transform,
            &mut Body,
            Option<&Seat>,
            (
                Option<&crate::hero_defence::Defending>,
                Option<&crate::npcs::ScriptClip>,
                Option<&crate::pickup::Picking>,
            ),
        ),
        (Without<Dies>, Without<crate::hero::Deaf>),
    >,
    (sfx, mut sounds): (
        Option<Res<crate::sfx::Sfx>>,
        MessageWriter<crate::sfx::Play>,
    ),
) {
    if !buttons.just_pressed(MouseButton::Left) || aim.0 {
        return;
    }
    if pointer.0.is_none() {
        return;
    }
    let Some((horse, at, class, ridden, flags)) = under.0.and_then(|entity| {
        let (_, at, horse, health, ridden, mind) = horses.get(entity).ok()?;
        (health.current > 0).then(|| {
            (
                entity,
                at.translation(),
                horse.class,
                ridden.map(|r| r.rider),
                mind.map_or(0, |mind| mind.flags),
            )
        })
    }) else {
        return;
    };
    for (me, transform, mut body, seat, (defending, script_clip, picking)) in &mut heroes {
        match seat {
            // Riding: Shift and a click on its own standing horse gets it off unless a one-shot
            // clip (`+0x152 >= 100`) is playing (`0x6172C0`, `0x53A170`).
            Some(Seat::Riding { horse: own, .. }) if *own == horse => {
                aim.0 = true;
                if keys.pressed(Action::Walk)
                    && body.moving().is_none()
                    && !in_one_shot_clip(defending, script_clip, picking)
                {
                    debug!("riding: the hero gets off {horse}");
                    commands.queue(move |world: &mut World| get_off(world, me, (true, true)));
                }
            }
            // Riding: clicking another horse consumes the click without steering the mount
            // (`0x6172C0`, `0x53A170`).
            Some(seat) if seat.ridden().is_some() => {
                aim.0 = true;
            }
            Some(seat) if seat.busy() => {}
            _ => {
                if ridden.is_some_and(|rider| rider != me)
                    || (at - transform.translation).xz().length() > horses::MOUNTS_FROM
                {
                    continue;
                }
                aim.0 = true;
                let (kind, riding) = rider(&hero, arts.as_deref());
                let row = npcs
                    .as_deref()
                    .map(|npcs| npcs.horse_row(class))
                    .unwrap_or_default();
                if !horses::rides(kind, riding, &row) || flags & MOUNT_BARRED_FLAGS != 0 {
                    debug!("riding: the hero may not ride {horse}");
                    if let Some(play) = refusal(sfx.as_deref(), kind, me) {
                        sounds.write(play);
                    }
                    continue;
                }
                let Ok((_, horse_at, ..)) = horses.get(horse) else {
                    continue;
                };
                let (point, heading) = place_by(&hero, horse, horse_at, &bones, false);
                if mount_point_barred(heights.as_deref(), point, body.level()) {
                    debug!("riding: mount point for {horse} lies on a blocked cell");
                    continue;
                }
                debug!("riding: the hero goes to mount {horse}");
                body.send_onto(point, None);
                commands.entity(me).insert(Seat::Approaching {
                    horse,
                    point,
                    heading,
                    tries: 0,
                });
            }
        }
    }
}

/// Whether a rider currently plays a `+0x152 >= 100` one-shot clip (parry/dodge, scripted
/// one-shot, or pickup) that blocks dismounting (`0x53A170`).
fn in_one_shot_clip(
    defending: Option<&crate::hero_defence::Defending>,
    script_clip: Option<&crate::npcs::ScriptClip>,
    picking: Option<&crate::pickup::Picking>,
) -> bool {
    defending.is_some_and(crate::hero_defence::Defending::plays)
        || script_clip.is_some()
        || picking.is_some()
}

/// The point by the horse `horse` at `at` that the hero mounts from, or gets `off` at, and the
/// heading it turns to there (`0x59A3E0`): its start bone's when mounting and the horse's own
/// centre when dismounting for the riders of [`horses::by_start_bone`],
/// else by the hero's model (`opensacred_rules::horses::place_by`), the heading the horse's facing
/// turned by 90°.
fn place_by(
    hero: &Hero,
    horse: Entity,
    at: &GlobalTransform,
    (children, names): &(Query<&Children>, Query<(&Name, &GlobalTransform)>),
    off: bool,
) -> (Vec3, Vec3) {
    let facing = (at.rotation() * Vec3::X).with_y(0.0).normalize_or(Vec3::X);
    let centre = at.translation();
    let (offsets, bone) = if horses::by_start_bone(hero.creature) {
        let bone = (!off)
            .then(|| {
                children
                    .iter_descendants(horse)
                    .find_map(|e| {
                        names
                            .get(e)
                            .ok()
                            .filter(|(n, _)| n.as_str() == horses::START_BONE)
                    })
                    .map(|(_, t)| t.translation())
            })
            .flatten();
        ([0.0, 0.0], bone)
    } else {
        (
            horses::place_by(hero.creature, &model_name(hero), off),
            None,
        )
    };
    let ([x, z], [hx, hz]) = horses::point_by([centre.x, centre.z], [facing.x, facing.z], offsets);
    let point = match bone {
        Some(bone) => Vec3::new(bone.x, centre.y, bone.z),
        None => Vec3::new(x, centre.y, z),
    };
    (point, Vec3::new(hx, 0.0, hz))
}

/// Mounts a hero that has come to its point (within 25, `0x53A170`'s sub-state 4): it stands on
/// the point, turns to its heading and plays its mount at the rate 1.0. The point goes with the
/// horse, the hero sent after it where the horse moved; when stopped short without the horse
/// moving, after more than [`APPROACH_NUDGE_AFTER`] tries it nudges the horse aside within
/// `±NUDGE_RADIUS` so the mount point clears; a hero sent elsewhere, or whose horse went or was
/// taken, goes on foot.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn approach(
    mut commands: Commands,
    (clips, hero, speed, settings, factors): (
        Option<Res<Clips>>,
        Res<Hero>,
        Res<GameSpeed>,
        Option<Res<crate::settings::Settings>>,
        Option<Res<crate::motions::Factors>>,
    ),
    (heights, mut dice): (
        Option<Res<crate::terrain::Heights>>,
        Option<ResMut<crate::drops::Dice>>,
    ),
    horses: Query<
        (
            &GlobalTransform,
            Option<&Mind>,
            Option<&InTheWay>,
            Has<Walk>,
        ),
        (With<Horse>, Without<Dies>, Without<Ridden>),
    >,
    bones: (Query<&Children>, Query<(&Name, &GlobalTransform)>),
    mut heroes: Query<(Entity, &mut Transform, &mut Body, &mut Seat)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    clip_assets: Res<Assets<AnimationClip>>,
) {
    for (me, mut transform, mut body, mut seat) in &mut heroes {
        let Seat::Approaching {
            horse,
            point,
            tries,
            ..
        } = *seat
        else {
            continue;
        };
        let Ok((at, horse_mind, horse_way, horse_walking)) = horses.get(horse) else {
            commands.entity(me).remove::<Seat>();
            continue;
        };
        if body.ordered() {
            continue;
        }
        let (now, heading) = place_by(&hero, horse, at, &bones, false);
        let elsewhere = body
            .target()
            .is_some_and(|target| (target - point).xz().length() > FOLLOWS_BY);
        let stopped = body.target().is_none() && body.moving().is_none();
        let near = (transform.translation - now).xz().length() <= horses::MOUNTS_WITHIN;
        if elsewhere {
            commands.entity(me).remove::<Seat>();
            continue;
        }
        if !near {
            if (now - point).xz().length() > FOLLOWS_BY {
                // The horse moved: the hero goes after its new point and resets stuck tries.
                body.send_onto(now, None);
                *seat = Seat::Approaching {
                    horse,
                    point: now,
                    heading,
                    tries: 0,
                };
            } else if stopped && !horse_walking {
                let next_tries = tries.saturating_add(1);
                if next_tries <= APPROACH_NUDGE_AFTER {
                    body.send_onto(now, None);
                    *seat = Seat::Approaching {
                        horse,
                        point: now,
                        heading,
                        tries: next_tries,
                    };
                } else {
                    let horse_level = horse_way.and_then(|way| way.level);
                    if let Some(target) = heights.as_deref().and_then(|heights| {
                        nudge_target(at.translation(), horse_level, heights, dice.as_deref_mut())
                    }) {
                        let walk_speed = horse_mind.map_or(70.0, |mind| mind.speed).max(1.0);
                        debug!("riding: approach stuck; nudging {horse} aside to {target:?}");
                        commands
                            .entity(horse)
                            .insert(Walk::to(target, horse_level, walk_speed));
                        *seat = Seat::Approaching {
                            horse,
                            point: now,
                            heading,
                            tries: 0,
                        };
                    } else {
                        commands.entity(me).remove::<Seat>();
                    }
                }
            }
            continue;
        }
        body.stop();
        transform.translation.x = now.x;
        transform.translation.z = now.z;
        transform.rotation = hero::facing(heading);
        // No clip without the options' atmospheric animation: the mount ends at once
        // (`PICKUPANIM`, docs/re/horses.md).
        let mount = clips
            .as_ref()
            .filter(|_| crate::pickup::animated(settings.as_deref()))
            .and_then(|clips| clips.riding[0].clone());
        let mount_rate = |clip: &Handle<AnimationClip>| {
            speed.0 * factors.as_deref().map_or(1.0, |factors| factors.of(clip))
        };
        let left = mount.as_ref().map_or(0.0, |(_, clip)| {
            clip_assets.get(clip).map_or(0.0, AnimationClip::duration)
                / mount_rate(clip).max(f32::EPSILON)
        });
        if let (Some((node, clip)), Some(clips)) = (mount, clips.as_ref())
            && let Some((mut player, mut transitions)) =
                clips.player.and_then(|p| players.get_mut(p).ok())
        {
            transitions
                .play(&mut player, node, Duration::ZERO)
                .set_speed(mount_rate(&clip));
        }
        debug!("riding: the hero mounts {horse} for {left:.2} s");
        *seat = Seat::Mounting { horse, left };
        // The horse stands for its rider from the clip's start (both take `+0x200` bit `0x10`):
        // its walk ends and it leaves the way.
        commands.queue(move |world: &mut World| hold(world, horse, me));
    }
}

/// How far a horse's point may move before the hero walking to it is sent after it anew.
const FOLLOWS_BY: f32 = 10.0;

/// Seats a hero whose mount has played on its horse (`0x53A170` sub-state 4): the hero takes the horse's place
/// and heading, the horse, held out of the way since the clip's start ([`hold`]), becomes the
/// hero's own ([`own`]), and the hero goes at the horse's live speeds (`hero::run`), playing its
/// ride (`0x5467A0`).
fn mount(
    mut commands: Commands,
    time: Res<Time>,
    (npcs, speed): (Option<Res<Npcs>>, Res<GameSpeed>),
    (clips, factors): (Option<Res<Clips>>, Option<Res<crate::motions::Factors>>),
    mut heroes: Query<(Entity, &mut Transform, &mut Seat), Without<Horse>>,
    horses: Query<(&Transform, &Horse, &Mind, Option<&crate::fight::Combat>), Without<Dies>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let Some(npcs) = npcs else {
        return;
    };
    for (me, mut transform, mut seat) in &mut heroes {
        let Seat::Mounting { horse, left } = *seat else {
            continue;
        };
        let left = left - time.delta_secs();
        if left > 0.0 {
            *seat = Seat::Mounting { horse, left };
            continue;
        }
        let Ok((at, class, mind, combat)) = horses.get(horse) else {
            commands.entity(me).remove::<Seat>();
            continue;
        };
        let speeds = if combat.is_some() || mind.speed > 0.0 || mind.run > 0.0 {
            [mind.speed, mind.run]
        } else {
            let pace = npcs.horse_row(class.class).pace_factor();
            npcs.speeds_of(mind.creature).map(|s| f32::from(s) * pace)
        };
        transform.translation = at.translation;
        transform.rotation = at.rotation;
        *seat = Seat::Riding {
            horse,
            speeds,
            offset: Vec3::ZERO,
        };
        // The owners linked both ways (`0x55C640`): the hero's own horse, which no sector keeps.
        commands.entity(horse).insert(Steered(None));
        commands.queue(move |world: &mut World| own(world, horse));
        if let Some(clips) = clips.as_ref()
            && let Some((node, clip)) = &clips.riding[1]
            && let Some((mut player, mut transitions)) =
                clips.player.and_then(|p| players.get_mut(p).ok())
        {
            let factor = factors.as_deref().map_or(1.0, |factors| factors.of(clip));
            transitions
                .play(&mut player, *node, Duration::ZERO)
                .repeat()
                .set_speed(speed.0 * factor);
        }
        info!("riding: the hero rides {horse}, at {speeds:?}");
    }
}

/// A hero that gets off: its dismount plays at the point by the horse, then it stands there.
fn dismount(mut commands: Commands, time: Res<Time>, mut heroes: Query<(Entity, &mut Seat)>) {
    for (me, mut seat) in &mut heroes {
        let Seat::Dismounting { left } = *seat else {
            continue;
        };
        let left = left - time.delta_secs();
        if left > 0.0 {
            *seat = Seat::Dismounting { left };
        } else {
            commands.entity(me).remove::<Seat>();
        }
    }
}

/// Marks a mounted hero teleporting via `EE_USEPORTAL` (`portals::travel`, `0x54DBAC`–`0x54DC34`)
/// so [`carry`] keeps the rider seated and moves the mount to the outdoor destination instead of
/// dismounting.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct CarryMount;

/// Carries each ridden horse under its rider, its walk or run playing as the rider moves
/// (docs/decisions/movement.md, "Riding hero steers its horse"; `0x5941A0` copies the horse's
/// place into its rider, here the rider's into its horse); a rider whose horse is dead or gone,
/// or who dies, is thrown off at once (`0x53ECA0`, `0x5375C0`), one who dies playing its death on
/// horseback (`hero::fall`).
/// A rider that a script's `Teleport` puts somewhere (`hero::Body::landing`) gets off at once and
/// lands there on foot, its horse left where it stood (docs/decisions/netscript.md, "Mounted hero
/// dismounted by a teleport", #2798); a quick-travel portal (`EE_USEPORTAL`, [`CarryMount`])
/// carries the mount with its rider onto the outdoor destination instead (`0x54DBAC`–`0x54DC34`;
/// docs/re/netscript.md, "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn carry(
    mut commands: Commands,
    mut owned: ResMut<Owned>,
    heroes: Query<(Entity, &Transform, &Body, &Seat, Has<Dies>, Has<CarryMount>), Without<Horse>>,
    mut horses: Query<(&mut Transform, &mut Steered, Has<Dies>), With<Horse>>,
) {
    for (me, transform, body, seat, dying, carry_mount) in &heroes {
        let Some(horse) = seat.ridden() else {
            continue;
        };
        if body.landing() && !carry_mount {
            info!("riding: the hero is put elsewhere and leaves {horse} where it stands");
            commands.queue(move |world: &mut World| leave(world, me));
            continue;
        }
        if carry_mount && !body.landing() {
            commands.entity(me).remove::<CarryMount>();
        }
        match horses.get_mut(horse) {
            Ok((mut at, mut steered, false)) if !dying => {
                at.translation = transform.translation;
                at.rotation = transform.rotation;
                let gait = body.moving().map(|gait| gait == hero::Gait::Run);
                if steered.0 != gait {
                    steered.0 = gait;
                }
            }
            found => {
                // A ridden horse dead or gone is lost, its owner's link with it (`0x5375C0`); the
                // hero's own death keeps it (`0x552050`).
                if !matches!(found, Ok((_, _, false))) && owned.0 == Some(horse) {
                    owned.0 = None;
                    commands.entity(horse).try_remove::<OwnHorse>();
                    info!("riding: the hero loses {horse}");
                }
                debug!("riding: the hero is thrown off {horse}");
                commands.queue(move |world: &mut World| get_off(world, me, (false, true)));
            }
        }
    }
}

/// Fells the horse `horse` in its rider's place, as a lethal blow on the rider fells it
/// (`0x56F8DB`, the horse's action set to the dying one, 6): it dies with no killer, giving
/// nobody experience, dropping nothing and counted in no kills, its region's nor the scripts'
/// (#2829), its dying clip rolled as it starts to die (`crate::npcs::die`), and its death throws
/// its rider off ([`carry`]; docs/decisions/fight.md, "A ridden horse's hit strikes its rider
/// once").
pub(crate) fn fell(world: &mut World, horse: Entity) {
    let Ok(mut entity) = world.get_entity_mut(horse) else {
        return;
    };
    if entity.contains::<Dies>() {
        return;
    }
    if let Some(mut health) = entity.get_mut::<Health>() {
        health.current = 0;
    }
    entity.insert(Dies::unkilled());
    info!("riding: a lethal blow on its rider fells {horse}");
}

/// Where the hero's call brings its horse, as [`press_horse`] takes it.
#[derive(Debug, PartialEq)]
enum Called {
    /// It walks from where it stands to this point.
    Walks(Vec3),
    /// It is put at this point, and walks from there to the second where one is given.
    Put(Vec3, Option<Vec3>),
}

/// Where the call (`0x530D68`) brings the horse at `horse` to the hero standing on the ground by
/// `hero`, of the camera's zoom `zoom`: within 1,200 with a way to him (`0x4F7710`) it walks to
/// his place and `about`; else it is put near him at [`crate::followers::near_master`]'s point
/// and walks from there to his place, or with none put on his place (`0x4EBF20` at `0x530EB1`;
/// docs/re/horses.md, "The horse's button, the call and the horse left alone").
fn called(
    horse: (Vec3, crate::terrain::Level),
    hero: &Transform,
    about: Vec3,
    zoom: f32,
    heights: &crate::terrain::Heights,
) -> Called {
    let here = hero.translation;
    let (horse, level) = horse;
    if (horse - here).xz().length() <= horses::CALLED_WALKS_WITHIN
        && crate::ai::way_to(horse, level, crate::followers::spot(here), heights)
    {
        return Called::Walks(here + about);
    }
    let heading = crate::followers::heading(hero);
    match crate::followers::near_master(
        here,
        heading,
        (0, 0),
        opensacred_rules::minds::put_radius(zoom, None),
        heights,
    ) {
        Some((at, _)) => Called::Put(at, Some(here)),
        None => Called::Put(here, None),
    }
}

/// Whether the horse's button calls the hero's own horse `far` from him (`0x530D68`): from
/// farther than [`horses::BUTTON_MOUNTS_WITHIN`], the hero not `riding`, on the ground (not
/// `upstairs`) and outside a dungeon (the places of `0x63D260`, **hypothesis**: the dungeons;
/// docs/re/horses.md, "The horse's button, the call and the horse left alone").
fn calls(far: f32, riding: bool, upstairs: bool, in_dungeon: bool) -> bool {
    far > horses::BUTTON_MOUNTS_WITHIN && !riding && !upstairs && !in_dungeon
}

/// A left click on the horse's button of the portraits' column (`0x6D6C70`): within 250 of the
/// hero's own horse the ride order (the creature event 7), as a click on the horse gives it,
/// which gets a rider off; farther the call (the event `0x116`, `0x530D68`): a living horse,
/// the hero on foot on the ground outside a dungeon, comes to him ([`called`], [`calls`]), and
/// the hero goes to mount it, with one of its whistles (#1180).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources, queries and system params as arguments"
)]
fn press_horse(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows, images): (
        Res<crate::hud::Pointer>,
        Res<UiScale>,
        Query<&Window>,
        Res<crate::bar::UiImages>,
    ),
    (owned, mut dice): (Res<Owned>, ResMut<crate::drops::Dice>),
    (modals, cinema): (crate::inventory::Modals, Option<Res<crate::cinema::Look>>),
    (heroes, mut horses): (
        Query<(Entity, &Transform, &Body, Option<&Seat>), (Without<Horse>, Without<Dies>)>,
        Query<
            (
                &mut Transform,
                Option<&mut GlobalTransform>,
                &Mind,
                &mut InTheWay,
                &mut crate::buildings::Layered,
            ),
            (With<Horse>, Without<Dies>),
        >,
    ),
    (heights, cameras, dungeons): (
        Res<crate::terrain::Heights>,
        Query<&Projection, crate::iso::Eye>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if modals.blocks()
        || cinema.is_some_and(|cinema| cinema.shown())
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let Some(horse) = owned.0 else {
        return;
    };
    let (button_image, corner) = crate::bar::HORSE_BUTTON;
    let size = images.size(button_image);
    if !crate::bar::column_point(&pointer, &ui_scale, &windows)
        .is_some_and(|at| Rect::from_corners(corner, corner + size).contains(at))
    {
        return;
    }
    let Ok((me, hero, body, seat)) = heroes.single() else {
        return;
    };
    // Do not disturb an in-progress mount or dismount clip (`Seat::busy`).
    if seat.is_some_and(|seat| seat.busy()) {
        return;
    }
    let riding = seat.is_some_and(|seat| seat.ridden().is_some());
    if riding {
        commands.queue(move |world: &mut World| match ride(world, Some(horse)) {
            Ok(line) | Err(line) => debug!("riding: the horse's button: {line}"),
        });
        return;
    }
    let here = hero.translation;
    let in_dungeon = dungeons
        .as_deref()
        .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
    let Ok((mut at, mut global, mind, mut way, mut layered)) = horses.get_mut(horse) else {
        return;
    };
    let far = (at.translation - here).xz().length();
    if far <= horses::BUTTON_MOUNTS_WITHIN {
        commands.queue(move |world: &mut World| match ride(world, Some(horse)) {
            Ok(line) | Err(line) => debug!("riding: the horse's button: {line}"),
        });
        return;
    }
    if !calls(far, false, body.level().is_some(), in_dungeon) {
        return;
    }
    let mut about = || {
        let roll = dice.0.below(horses::CALLED_ABOUT + 1);
        f32::from(u16::try_from(roll).unwrap_or(0))
    };
    let about = Vec3::new(about(), 0.0, about());
    let zoom = crate::followers::view_zoom(&cameras);
    match called((at.translation, way.level), hero, about, zoom, &heights) {
        Called::Walks(to) => {
            commands
                .entity(horse)
                .insert(Walk::to(to, way.level, mind.speed));
        }
        // Put at once, as `sdk_ENGINE_TP` moves it before the hero goes to mount it.
        Called::Put(put, then) => {
            crate::npcs::put_now(&heights, (&mut at, &mut way, &mut layered), put, None);
            if let Some(global) = global.as_deref_mut() {
                *global = GlobalTransform::from(*at);
            }
            let mut entity = commands.entity(horse);
            entity.remove::<Walk>().insert(crate::npcs::JustPlaced);
            if let Some(to) = then {
                entity.insert(Walk::to(to, None, mind.speed).within(horses::PUT_WALKS_WITHIN));
            }
        }
    }
    info!("riding: the hero calls {horse} from {far:.0}");
    // Its whistle (the sound event (9, `0x25`)).
    sounds.write(crate::sfx::Play {
        sound: crate::sfx::Of::Id(WHISTLES + dice.0.below(WHISTLE_COUNT)),
        at: Some(me),
        rate: (0.5, crate::sfx::Roll::None),
    });
    commands.queue(move |world: &mut World| match ride(world, Some(horse)) {
        Ok(line) | Err(line) => debug!("riding: the horse's button: {line}"),
    });
}

/// Puts each bridle used from the backpack on the hero's own horse (`0x6C0D96`;
/// docs/re/horses.md, "The bridle"): the bridle out of the grid (`0x5DA630`), the one in the
/// horse's slot 0 before into the cell it left, else at its first fit, and nothing moving where
/// it finds no room; works while the owned horse's body remains in the world, alive or dead, and
/// does nothing without an own horse. The hero's leave to use it the equipment's click asks first
/// (`0x54ABE0`).
fn bridle(
    mut commands: Commands,
    mut used: MessageReader<PutBridle>,
    owned: Res<Owned>,
    mut pack: ResMut<crate::pickup::Pack>,
    tables: Option<Res<crate::drops::Tables>>,
    horses: Query<Option<&Bridle>, With<Horse>>,
) {
    let Some(tables) = tables else {
        used.clear();
        return;
    };
    for &PutBridle(key) in used.read() {
        let Some(horse) = owned.0 else {
            continue;
        };
        let Ok(before) = horses.get(horse) else {
            continue;
        };
        let Some((placed, dropped)) = pack.take_out(key) else {
            continue;
        };
        if let Some(Bridle(old)) = before {
            let size = tables.size(old.item);
            if !pack.put(old.clone(), placed.at, size) && !pack.take(old.clone(), size) {
                pack.put(dropped, placed.at, placed.size);
                continue;
            }
        }
        info!("riding: {} on {horse}'s slot 0", dropped.item);
        commands.entity(horse).insert(Bridle(dropped));
    }
}

/// A right click on the horse's button of the portraits' column (`0x6D6EDB`): the item of the
/// hero's own horse's slot 0 into the backpack at its first fit (`0x5DABA0`), out of the slot
/// (`0x556A30`); nothing where the slot is empty or the backpack has no room.
fn unbridle(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows, images): (
        Res<crate::hud::Pointer>,
        Res<UiScale>,
        Query<&Window>,
        Res<crate::bar::UiImages>,
    ),
    (owned, modals, cinema): (
        Res<Owned>,
        crate::inventory::Modals,
        Option<Res<crate::cinema::Look>>,
    ),
    (mut pack, tables): (
        ResMut<crate::pickup::Pack>,
        Option<Res<crate::drops::Tables>>,
    ),
    horses: Query<&Bridle, With<Horse>>,
) {
    if modals.blocks()
        || cinema.is_some_and(|cinema| cinema.shown())
        || !buttons.just_pressed(MouseButton::Right)
    {
        return;
    }
    let (Some(horse), Some(tables)) = (owned.0, tables) else {
        return;
    };
    let (button_image, corner) = crate::bar::HORSE_BUTTON;
    let size = images.size(button_image);
    if !crate::bar::column_point(&pointer, &ui_scale, &windows)
        .is_some_and(|at| Rect::from_corners(corner, corner + size).contains(at))
    {
        return;
    }
    let Ok(Bridle(dropped)) = horses.get(horse) else {
        return;
    };
    if pack.take(dropped.clone(), tables.size(dropped.item)) {
        info!(
            "riding: {} off {horse}'s slot 0 into the backpack",
            dropped.item
        );
        commands.entity(horse).remove::<Bridle>();
    }
}

/// Throws the hero `me` off its horse at once, without its dismount's clip, as a knock-down
/// throws a rider off (`0x56E462`, #2311).
pub(crate) fn throw_off(world: &mut World, me: Entity) {
    get_off(world, me, (false, true));
}

/// Gets the hero `me` off its horse at once where it stands, without its dismount's clip, as a
/// script's `Teleport` puts it elsewhere on foot (docs/decisions/netscript.md, "Mounted hero
/// dismounted by a teleport", #2798).
fn leave(world: &mut World, me: Entity) {
    get_off(world, me, (false, false));
}

/// Gets the hero `me` off its horse (the sub-state 5, `0x551E40`, which the horse's death takes
/// too, `0x53ECA0`): its model off the horse's bone, the horse back in the way, standing; the
/// hero stands at the point by the horse where `by_horse`, else where it is, and plays its
/// dismount where `clip`; a horse gone leaves it where it is.
pub(crate) fn get_off(world: &mut World, me: Entity, (clip, by_horse): (bool, bool)) {
    let Some(Seat::Riding { horse, .. }) = world.get::<Seat>(me).copied() else {
        return;
    };
    if let Ok(mut horse_entity) = world.get_entity_mut(horse) {
        let way = horse_entity.get::<Ridden>().and_then(|ridden| ridden.way);
        horse_entity.remove::<(Ridden, Steered)>();
        if let Some(way) = way {
            horse_entity.insert(way);
        }
    }
    let speed = world.get_resource::<GameSpeed>().map_or(1.0, |s| s.0);
    let placed = by_horse.then(|| place(world, horse, true)).flatten();
    // Nor without the options' atmospheric animation (`PICKUPANIM`).
    let clip = clip && crate::pickup::animated(world.get_resource::<crate::settings::Settings>());
    let dismount = clip
        .then(|| {
            world
                .get_resource::<Clips>()
                .and_then(|clips| clips.riding[2].clone())
        })
        .flatten();
    let dismount_rate = speed
        * dismount.as_ref().map_or(1.0, |(_, handle)| {
            world
                .get_resource::<crate::motions::Factors>()
                .map_or(1.0, |factors| factors.of(handle))
        });
    let left = dismount.as_ref().map_or(0.0, |(_, handle)| {
        world
            .get_resource::<Assets<AnimationClip>>()
            .and_then(|assets| assets.get(handle))
            .map_or(0.0, AnimationClip::duration)
            / dismount_rate.max(f32::EPSILON)
    });
    if let Some((point, heading)) = placed {
        let level = world.get::<Body>(me).and_then(Body::level);
        // `0x551E40`: put the rider down at `0x59A3E0`'s point beside the horse only where that
        // cell is walkable; otherwise leave the rider at its own place (the horse's centre).
        let walkable = world
            .get_resource::<crate::terrain::Heights>()
            .is_none_or(|heights| {
                heights.walkable_on(crate::paths::cell_of(point.x, point.z), level)
            });
        if let Some(mut transform) = world.get_mut::<Transform>(me) {
            if walkable {
                transform.translation.x = point.x;
                transform.translation.z = point.z;
            }
            transform.rotation = hero::facing(heading);
        }
    }
    if by_horse && let Some(mut body) = world.get_mut::<Body>(me) {
        body.stop();
    }
    let player = world.get_resource::<Clips>().and_then(|clips| clips.player);
    if let (Some((node, _)), Some(player)) = (dismount, player)
        && let Ok(mut entity) = world.get_entity_mut(player)
        && let Some(mut transitions) = entity.take::<AnimationTransitions>()
    {
        if let Some(mut animation) = entity.get_mut::<AnimationPlayer>() {
            transitions
                .play(&mut animation, node, Duration::ZERO)
                .set_speed(dismount_rate);
        }
        entity.insert(transitions);
    }
    if left > 0.0 {
        world.entity_mut(me).insert(Seat::Dismounting { left });
    } else {
        world.entity_mut(me).remove::<Seat>();
    }
    info!("riding: the hero gets off {horse}");
}

/// The point by the horse `horse` that the hero mounts from, or gets `off` at, and the heading it
/// turns to there, as [`place_by`] finds them, of the world.
fn place(world: &World, horse: Entity, off: bool) -> Option<(Vec3, Vec3)> {
    let hero = world.get_resource::<Hero>()?;
    // Prefer `Transform` so a horse teleported synchronously in the same frame (e.g. `press_horse`
    // calling `put_now`) never computes a mount point from a stale `GlobalTransform`.
    let (centre, rotation, delta) = if let Some(at) = world.get::<Transform>(horse) {
        let delta = world
            .get::<GlobalTransform>(horse)
            .map_or(Vec3::ZERO, |global| at.translation - global.translation());
        (at.translation, at.rotation, delta)
    } else {
        let at = world.get::<GlobalTransform>(horse)?;
        (at.translation(), at.rotation(), Vec3::ZERO)
    };
    let facing = (rotation * Vec3::X).with_y(0.0).normalize_or(Vec3::X);
    let point = if horses::by_start_bone(hero.creature) {
        if off {
            centre
        } else {
            let bone =
                bone_of(world, horse, horses::START_BONE).map_or(centre, |bone| bone + delta);
            Vec3::new(bone.x, centre.y, bone.z)
        }
    } else {
        let ([x, z], _) = horses::point_by(
            [centre.x, centre.z],
            [facing.x, facing.z],
            horses::place_by(hero.creature, &model_name(hero), off),
        );
        Vec3::new(x, centre.y, z)
    };
    Some((point, Vec3::new(-facing.z, 0.0, facing.x)))
}

/// The command `ride`: riding, the hero gets off; else it goes to mount the horse `id`, or the
/// nearest within 1,879, as a click on it sends it, where it may ride it; a line of what it does.
pub fn ride(world: &mut World, id: Option<Entity>) -> Result<String, String> {
    let mut heroes =
        world.query_filtered::<(Entity, &Transform, &Body, Option<&Seat>), With<Body>>();
    let (me, at, moving, hero_level, seat) = heroes
        .iter(world)
        .next()
        .map(|(me, at, body, seat)| {
            (
                me,
                at.translation,
                body.moving().is_some(),
                body.level(),
                seat.copied(),
            )
        })
        .ok_or("the hero is not in the world yet")?;
    if seat.is_some_and(|seat| seat.busy()) {
        return Err("the hero is already mounting or dismounting".into());
    }
    if let Some(Seat::Riding { horse, .. }) = seat {
        if moving
            || in_one_shot_clip(
                world.get::<crate::hero_defence::Defending>(me),
                world.get::<crate::npcs::ScriptClip>(me),
                world.get::<crate::pickup::Picking>(me),
            )
        {
            return Err("the hero cannot dismount while moving or playing a clip".into());
        }
        get_off(world, me, (true, true));
        return Ok(format!("the hero gets off {horse}"));
    }
    let mut horses = world
        .query_filtered::<(Entity, &Transform, &Horse, &Health), (Without<Dies>, Without<Ridden>)>(
        );
    let (horse, class) = horses
        .iter(world)
        .filter(|(entity, .., health)| health.current > 0 && id.is_none_or(|id| id == *entity))
        .map(|(entity, t, horse, _)| (entity, horse.class, (t.translation - at).xz().length()))
        .filter(|&(.., distance)| distance <= horses::MOUNTS_FROM)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(entity, class, _)| (entity, class))
        .ok_or("no horse within 1,879")?;
    let hero = world.get_resource::<Hero>().ok_or("no hero")?;
    let (kind, riding) = rider(hero, world.get_resource::<crate::arts::HeroArts>());
    let row = world
        .get_resource::<Npcs>()
        .map(|npcs| npcs.horse_row(class))
        .unwrap_or_default();
    let horse_flags = world.get::<Mind>(horse).map_or(0, |mind| mind.flags);
    if !horses::rides(kind, riding, &row) || horse_flags & MOUNT_BARRED_FLAGS != 0 {
        let play = refusal(world.get_resource::<crate::sfx::Sfx>(), kind, me);
        if let Some(play) = play {
            world.write_message(play);
        }
        return Err(format!(
            "the hero may not ride {horse}: it needs riding {}",
            row.riding
        ));
    }
    let (point, heading) = place(world, horse, false).ok_or("the horse has no place yet")?;
    if mount_point_barred(
        world.get_resource::<crate::terrain::Heights>(),
        point,
        hero_level,
    ) {
        return Err(format!(
            "the mount point for {horse} lies on a blocked cell"
        ));
    }
    if let Some(mut body) = world.get_mut::<Body>(me) {
        body.send_onto(point, None);
    }
    world.entity_mut(me).insert(Seat::Approaching {
        horse,
        point,
        heading,
        tries: 0,
    });
    Ok(format!("the hero goes to mount {horse} of class {class}"))
}

/// Whether the hero rides its own horse, which a save keeps (#3743).
pub fn rides_own(world: &mut World) -> bool {
    let own = world.get_resource::<Owned>().and_then(|owned| owned.0);
    let mut seats = world.query_filtered::<&Seat, With<Body>>();
    let ridden = seats.iter(world).next().and_then(Seat::ridden);
    own.is_some() && ridden == own
}

/// Seats the hero `me` on its own horse `horse` again at once, as a loaded save that rode puts it
/// back on its horse (#3743; docs/re/saves.md, "What a load puts back"): the horse brought under
/// the hero and held for it, its mount over, which [`mount`] ends at the next frame.
pub fn seat_again(world: &mut World, me: Entity, horse: Entity) {
    let Some(at) = world.get::<Transform>(me).copied() else {
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(horse) {
        transform.translation = at.translation;
        transform.rotation = at.rotation;
    }
    hold(world, horse, me);
    if let Ok(mut entity) = world.get_entity_mut(me) {
        entity.insert(Seat::Mounting { horse, left: 0.0 });
    }
    info!("riding: the hero rides {horse} again");
}

/// Holds the horse `horse` for its rider `me`: its walk ended, its place in the way kept aside.
fn hold(world: &mut World, horse: Entity, me: Entity) {
    let Ok(mut entity) = world.get_entity_mut(horse) else {
        return;
    };
    let way = entity.take::<InTheWay>();
    entity.remove::<Walk>().insert(Ridden { rider: me, way });
}

/// The global place of the bone `wanted` among the descendants of `root`.
fn bone_of(world: &World, root: Entity, wanted: &str) -> Option<Vec3> {
    let mut queue = vec![root];
    while let Some(entity) = queue.pop() {
        if world
            .get::<Name>(entity)
            .is_some_and(|name| name.as_str() == wanted)
        {
            return world
                .get::<GlobalTransform>(entity)
                .map(GlobalTransform::translation);
        }
        if let Some(children) = world.get::<Children>(entity) {
            queue.extend(children.iter());
        }
    }
    None
}

/// The hero's model's name as the original's file: `0661-seraphim.glb` is `seraphim.grn`.
fn model_name(hero: &Hero) -> String {
    grn_name(&hero.model)
}

/// The original's file name of the converted model `model`, its `.grn` (`opensacred_rules::horses::place_by`).
pub(crate) fn grn_name(model: &str) -> String {
    let file = model.rsplit('/').next().unwrap_or(model);
    let name = file.split_once('-').map_or(file, |(_, name)| name);
    name.replace(".glb", ".grn")
}

/// Seats the rider on its horse's bone (`0x555300(18)`: Granny's `AttachSequence` of its `Bip01`
/// to the horse's `horse_bone`): its model's root (`__Root`), which its clips set at every frame,
/// shifted after them by where its `Bip01` stood from the horse's bone, the shift kept and
/// bettered from frame to frame.
fn seat(
    mut heroes: Query<(Entity, &mut Seat)>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    globals: Query<&GlobalTransform>,
    mut transforms: Query<&mut Transform>,
) {
    for (me, mut seat) in &mut heroes {
        let Seat::Riding { horse, offset, .. } = &mut *seat else {
            continue;
        };
        let named = |root: Entity, wanted: &str| {
            children
                .iter_descendants(root)
                .find(|&e| names.get(e).is_ok_and(|name| name.as_str() == wanted))
        };
        let Some(root) = named(me, MODEL_ROOT) else {
            continue;
        };
        let space = parents
            .get(root)
            .ok()
            .and_then(|parent| globals.get(parent.parent()).ok())
            .map(|parent| parent.affine().inverse());
        if let (Some(saddle), Some(pelvis), Some(space)) = (
            named(*horse, horses::HORSE_BONE).and_then(|e| globals.get(e).ok()),
            named(me, horses::RIDER_BONE).and_then(|e| globals.get(e).ok()),
            space,
        ) {
            *offset += space.transform_vector3(saddle.translation() - pelvis.translation());
        }
        if let Ok(mut transform) = transforms.get_mut(root) {
            transform.translation += *offset;
        }
    }
}

/// The root node of the models' scenes, which their clips move (`__Root`).
const MODEL_ROOT: &str = "__Root";

#[cfg(test)]
mod tests {
    use super::*;

    /// The sector (0, 0) walkable whole.
    fn open() -> crate::terrain::Heights {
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
        let mut heights = crate::terrain::Heights::default();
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

    #[test]
    fn the_horses_button_calls_it_from_afar_to_a_hero_on_foot_on_the_ground_outside_a_dungeon() {
        // docs/re/horses.md, "The horse's button, the call and the horse left alone" (`0x530D68`).
        let far = horses::BUTTON_MOUNTS_WITHIN + 1.0;
        assert!(calls(far, false, false, false));
        assert!(!calls(horses::BUTTON_MOUNTS_WITHIN, false, false, false));
        assert!(!calls(far, true, false, false));
        assert!(!calls(far, false, true, false));
        assert!(!calls(far, false, false, true));
    }

    #[test]
    fn a_horse_called_from_afar_is_put_behind_the_hero_and_walks_to_him() {
        // docs/re/horses.md, "The horse's button, the call and the horse left alone"; docs/re/ai.md,
        // "Put near the master": within 1,200 with a way it walks to his place and its roll,
        // farther it is put at the ring's first point that serves and walks to his place, and
        // with none it is put on his place.
        let heights = open();
        let middle =
            f32::from(u16::try_from(opensacred_data::world::SIDE / 2).unwrap()) * crate::iso::CELL;
        let hero = Transform::from_translation(Vec3::new(middle, 0.0, middle));
        let here = hero.translation;
        let about = Vec3::new(20.0, 0.0, 30.0);
        let near = here + Vec3::new(900.0, 0.0, 0.0);
        assert_eq!(
            called((near, None), &hero, about, 1.0, &heights),
            Called::Walks(here + about)
        );
        // From 1,500 off, at the zoom 2: 512 behind the hero, who heads along x.
        let far = here + Vec3::new(1_500.0, 0.0, 0.0);
        let Called::Put(put, then) = called((far, None), &hero, about, 2.0, &heights) else {
            panic!("put");
        };
        assert!((put - (here - Vec3::X * 512.0)).length() < 1e-2, "{put}");
        assert_eq!(then, Some(here));
        // Where no point near him may be stood on, on his place, walking nowhere.
        assert_eq!(
            called(
                (far, None),
                &hero,
                about,
                1.0,
                &crate::terrain::Heights::default()
            ),
            Called::Put(here, None)
        );
    }

    #[test]
    fn a_strike_turns_the_horse_off_its_target_to_the_riders_hand() {
        use opensacred_rules::horses::MountTurn;
        let yaw = |facing: Quat| facing.to_euler(EulerRot::YXZ).0;
        // A target down the screen to its right, at +x: the Dark Elf's horse heads 45°
        // anticlockwise of it on the screen, the Vampiress's 45° clockwise, a shot's 85°
        // clockwise, a cast's straight (seen, #4045).
        let at = Vec3::X;
        let facing = |turn, rider| mount_facing(at, turn, (rider, 551)).map(yaw);
        let near = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 1e-5);
        assert!(near(facing(MountTurn::Strike, 4), 0.79));
        assert!(near(facing(MountTurn::Strike, 6), -0.79));
        assert!(near(facing(MountTurn::Shot, 5), -1.479));
        assert!(near(facing(MountTurn::Straight, 3), 0.0));
        // A line of no length leaves the pair as it faced.
        assert!(mount_facing(Vec3::ZERO, MountTurn::Strike, (4, 551)).is_none());
    }

    #[test]
    fn a_rider_loses_the_seraphims_bolts_and_one_on_foot_keeps_them() {
        use opensacred_rules::arts::{BFG, RAILGUN};
        use opensacred_rules::fight::Effect;
        let mut app = App::new();
        app.add_systems(Update, unbolt);
        let bolts = || {
            let mut effects = crate::effects::Effects::default();
            effects.add(Effect::new(BFG, 1.0), 60.0);
            effects.add(Effect::new(RAILGUN, 1.0), 60.0);
            effects.add(Effect::new(1, 0.5), 60.0);
            effects
        };
        let horse = app.world_mut().spawn_empty().id();
        let rider = app
            .world_mut()
            .spawn((
                Seat::Riding {
                    horse,
                    speeds: [70.0, 140.0],
                    offset: Vec3::ZERO,
                },
                bolts(),
            ))
            .id();
        let mounting = app
            .world_mut()
            .spawn((Seat::Mounting { horse, left: 0.5 }, bolts()))
            .id();
        app.update();
        let effects = app.world().get::<crate::effects::Effects>(rider).unwrap();
        assert!(!effects.holds(BFG) && !effects.holds(RAILGUN) && effects.holds(1));
        let effects = app
            .world()
            .get::<crate::effects::Effects>(mounting)
            .unwrap();
        assert!(effects.holds(BFG) && effects.holds(RAILGUN));
    }
    use crate::tooltip::{Line, Piece};

    /// The texts of a line, its images left out.
    fn text(line: &Line) -> String {
        line.0
            .iter()
            .filter_map(|piece| match piece {
                Piece::Text(text, _) => Some(text.as_str()),
                Piece::Image(..) => None,
            })
            .collect()
    }

    #[test]
    fn a_horse_let_go_throws_its_bridle_down_whatever_the_hero_wears() {
        use opensacred_rules::drops::{Dropped, Kind};
        let item = |item| Dropped {
            kind: Kind::Armour,
            item,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let let_go = |helmet: bool| {
            let mut world = World::new();
            let mut pack = crate::pickup::Pack::default();
            if helmet {
                pack.worn[0] = Some((1, item(2088)));
            }
            world.insert_resource(pack);
            let old = world
                .spawn((GlobalTransform::default(), OwnHorse, Bridle(item(3197))))
                .id();
            world.insert_resource(Owned(Some(old)));
            let new = world.spawn(Transform::default()).id();
            own(&mut world, new);
            assert!(world.get::<OwnHorse>(old).is_none());
            assert!(world.get::<OwnHorse>(new).is_some());
            world.get::<Bridle>(old).is_some()
        };
        // Helmeted or bareheaded, the bridle goes off the horse let go (docs/decisions/horses.md,
        // "The old horse's bridle thrown by its own slot").
        assert!(!let_go(true));
        assert!(!let_go(false));
    }

    #[test]
    fn a_horse_felled_under_its_rider_dies_with_no_killer() {
        let mut world = World::new();
        let horse = world
            .spawn(Health {
                current: 40,
                most: 300,
                level: 5,
            })
            .id();
        fell(&mut world, horse);
        let dies = world.get::<Dies>(horse).unwrap();
        // No kill to count, its region's nor the scripts' (#2829), and no drops.
        assert!(!dies.killed && dies.by_creature && !dies.by_follower);
        assert_eq!(world.get::<Health>(horse).unwrap().current, 0);
    }

    #[test]
    fn a_rider_put_elsewhere_by_a_teleport_gets_off_there_and_leaves_its_horse() {
        let mut world = World::new();
        world.init_resource::<Owned>();
        let stable = Vec3::new(100.0, 0.0, 100.0);
        let horse = world
            .spawn((
                Transform::from_translation(stable),
                Horse { class: 1 },
                Steered::default(),
            ))
            .id();
        let me = world
            .spawn((
                Transform::from_translation(stable),
                Body::standing(),
                Seat::Riding {
                    horse,
                    speeds: [200.0, 400.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world.entity_mut(horse).insert(Ridden::by(me, None));
        // Riding about, the horse goes under it.
        world
            .entity_mut(me)
            .get_mut::<Transform>()
            .unwrap()
            .translation = Vec3::new(120.0, 0.0, 100.0);
        world.run_system_cached(carry).unwrap();
        world.flush();
        assert_eq!(
            world.get::<Transform>(horse).unwrap().translation,
            Vec3::new(120.0, 0.0, 100.0)
        );
        // A script's `Teleport` puts it far away: it gets off there, the horse left behind.
        let far = Vec3::new(5_000.0, 0.0, 3_000.0);
        let mut hero = world.entity_mut(me);
        let mut transform = *hero.get::<Transform>().unwrap();
        hero.get_mut::<Body>()
            .unwrap()
            .put(&mut transform, far, hero::Arrival::On(Some(0)));
        hero.insert(transform);
        world.run_system_cached(carry).unwrap();
        world.flush();
        assert!(world.get::<Seat>(me).is_none());
        assert_eq!(
            world.get::<Transform>(me).unwrap().translation.xz(),
            far.xz()
        );
        assert_eq!(
            world.get::<Transform>(horse).unwrap().translation,
            Vec3::new(120.0, 0.0, 100.0)
        );
        assert!(world.get::<Ridden>(horse).is_none());
        assert!(world.get::<Body>(me).unwrap().landing());
    }

    #[test]
    fn a_rider_travelling_by_portal_keeps_its_horse() {
        let mut world = World::new();
        world.init_resource::<Owned>();
        let start = Vec3::new(100.0, 0.0, 100.0);
        let horse = world
            .spawn((
                Transform::from_translation(start),
                Horse { class: 1 },
                Steered::default(),
            ))
            .id();
        let me = world
            .spawn((
                Transform::from_translation(start),
                Body::standing(),
                Seat::Riding {
                    horse,
                    speeds: [200.0, 400.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        world.entity_mut(horse).insert(Ridden::by(me, None));
        let dest = Vec3::new(9_000.0, 0.0, 4_000.0);
        let mut hero = world.entity_mut(me);
        let mut transform = *hero.get::<Transform>().unwrap();
        hero.get_mut::<Body>()
            .unwrap()
            .put(&mut transform, dest, hero::Arrival::On(Some(0)));
        hero.insert((transform, CarryMount));
        world.run_system_cached(carry).unwrap();
        world.flush();
        assert!(matches!(world.get::<Seat>(me), Some(Seat::Riding { .. })));
        assert!(world.get::<Ridden>(horse).is_some());
        assert_eq!(world.get::<Transform>(horse).unwrap().translation, dest);
        assert!(world.get::<CarryMount>(me).is_some());
    }

    #[test]
    fn a_trampling_horses_description_tells_the_seconds_and_the_damage_left() {
        let row = horses::Row {
            pace: 140,
            most: 10,
            damage: 20,
            bonus: [0, 0],
            regeneration: 30,
            riding: 0,
        };
        let described = |running| Described {
            horse: (1, 1),
            price: horses::Prices::default().price(1, 1),
            pace: row.pace,
            data: (&row, crate::trample::OVERRIDE_TIME),
            hero: (1, 0),
            running,
        };
        // Standing, the one format (`0x95692C`), without misleading hero resistances.
        let still = description(None, &described(None));
        assert!(!text(&still[4]).contains('('));
        assert!(!text(&still[5]).contains('('));
        assert!(
            still
                .iter()
                .all(|line| !text(line).contains("UI_TT_RESISTANCES"))
        );
        // Trampling, the other (`0x956A24`): the seconds left rounded, the damage left whole.
        let running = description(None, &described(Some((3.6, 7.0))));
        assert!(
            text(&running[4]).ends_with("s (4s)"),
            "{}",
            text(&running[4])
        );
        assert!(text(&running[5]).ends_with(" (7)"), "{}", text(&running[5]));
        let ending = description(None, &described(Some((0.4, 0.0))));
        assert!(text(&ending[4]).ends_with("s (0s)"), "{}", text(&ending[4]));
    }

    #[test]
    fn horse_sheet_uses_buy_price_for_unowned_and_sell_payout_for_owned_horses() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<crate::fight::Experience>();
        world.insert_resource(Owned::default());
        let arts = crate::arts::HeroArts::new_game(
            &crate::tables::Tables::new(std::path::Path::new("")),
            1,
            &[],
            vec![(TRADING_SKILL, 50)],
            None,
        );
        world.insert_resource(arts);
        let horse = world
            .spawn((
                Horse { class: 5 },
                Mind::new(
                    Vec3::ZERO,
                    1,
                    (false, false),
                    None,
                    [140.0, 280.0],
                    (550, 4),
                ),
            ))
            .id();
        let base = horses::Prices::default().price(5, 1);
        let asking = horses::asking(base, 50);
        let paid = horses::paid_for(asking);

        // Unowned horse shows Trading-discounted asking price.
        let unowned = world
            .run_system_once(move |sheet: HorseSheet| sheet.lines(horse, None))
            .unwrap()
            .unwrap();
        assert_eq!(text(&unowned[1]), format!("{PRICE_LABEL}: {asking}"));
        assert!(
            unowned
                .iter()
                .all(|l| !text(l).contains("UI_TT_RESISTANCES"))
        );

        // Owned living horse shows exact sell payout (`horses::paid_for`).
        world.insert_resource(Owned(Some(horse)));
        let owned = world
            .run_system_once(move |sheet: HorseSheet| sheet.lines(horse, None))
            .unwrap()
            .unwrap();
        assert_eq!(text(&owned[1]), format!("{PRICE_LABEL}: {paid}"));

        // Dead owned horse (with `Mind` stashed) shows 0 sell payout.
        let mind = world.entity_mut(horse).take::<Mind>().unwrap();
        world.entity_mut(horse).insert((
            Dies::fallen(),
            crate::npcs::Stashed {
                mind,
                way: InTheWay::of(0, 0, None),
                lain: 0.0,
            },
        ));
        let dead = world
            .run_system_once(move |sheet: HorseSheet| sheet.lines(horse, None))
            .unwrap()
            .unwrap();
        assert_eq!(text(&dead[1]), format!("{PRICE_LABEL}: 0"));
    }

    #[test]
    fn owning_a_stabled_horse_removes_stabled() {
        let mut world = World::new();
        let horse = world
            .spawn((
                Horse { class: 1 },
                crate::stables::Stabled {
                    trader: "res:17136".into(),
                },
            ))
            .id();
        own(&mut world, horse);
        assert_eq!(world.resource::<Owned>().0, Some(horse));
        assert!(world.get::<OwnHorse>(horse).is_some());
        assert!(world.get::<crate::stables::Stabled>(horse).is_none());
    }

    #[test]
    fn own_readopts_abandoned_horse_into_streamer() {
        let streamer =
            crate::sectors::Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
                assets: std::path::PathBuf::new(),
                world: opensacred_data::world::World {
                    sectors: Vec::new(),
                    sheets: Vec::new(),
                    atlases: Vec::new(),
                    assembled_from: Vec::new(),
                },
                sprites: opensacred_data::world::Sprites {
                    sprites: Vec::new(),
                },
                tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                shadows: None,
            }));
        let mut world = World::new();
        world.insert_resource(streamer);
        let old = world
            .spawn((
                Transform::from_xyz(100.0, 0.0, 200.0),
                GlobalTransform::from_xyz(100.0, 0.0, 200.0),
                OwnHorse,
            ))
            .id();
        world.insert_resource(Owned(Some(old)));
        let new = world.spawn(Transform::default()).id();
        own(&mut world, new);
        assert!(world.get::<OwnHorse>(old).is_none());
        assert!(world.get::<crate::sectors::InSector>(old).is_some());
    }

    #[test]
    fn horse_owners_treats_unspawned_trader_as_trader_matching_stables() {
        let mut world = World::new();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 2;
        world.insert_resource(hero);
        world.init_resource::<Owned>();
        let horse = world
            .spawn((
                Horse { class: 1 },
                crate::stables::Stabled {
                    trader: "res:17317".into(),
                },
            ))
            .id();
        let owner_of = |world: &mut World| {
            world
                .run_system_cached_with(
                    |In(horse): In<Entity>, owners: HorseOwners| owners.of(horse),
                    horse,
                )
                .unwrap()
        };
        // Trader not spawned yet: matches `stables::opened` (`State::Buy` -> `Owner::Trader`).
        assert_eq!(owner_of(&mut world), Some((Owner::Trader, true)));
        // Spawned non-trader NPC owner: `Owner::Another`.
        let npc = world
            .spawn(crate::npcs::ScriptName("res:17317".into()))
            .id();
        assert_eq!(owner_of(&mut world), Some((Owner::Another, true)));
        // Spawned horse trader (`TRADER` flag): `Owner::Trader`.
        world
            .entity_mut(npc)
            .insert(crate::npcs::Trades(opensacred_rules::quests::TRADER));
        assert_eq!(owner_of(&mut world), Some((Owner::Trader, true)));
    }

    #[test]
    fn horse_owners_checks_mount_barred_flags() {
        let mut world = World::new();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 2;
        world.insert_resource(hero);
        world.init_resource::<Owned>();
        let owner_of = |world: &mut World, horse: Entity| {
            world
                .run_system_cached_with(
                    |In(horse): In<Entity>, owners: HorseOwners| owners.of(horse),
                    horse,
                )
                .unwrap()
        };
        let spawn_horse = |world: &mut World, flags: u32| {
            let mut mind =
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4));
            mind.flags = flags;
            world.spawn((Horse { class: 1 }, mind)).id()
        };
        let free = spawn_horse(&mut world, 0);
        let barred_10 = spawn_horse(&mut world, 0x10);
        let barred_80 = spawn_horse(&mut world, 0x80);
        let npc = world
            .spawn(crate::npcs::ScriptName("res:owner".into()))
            .id();
        let _ = npc;
        let stolen_barred = spawn_horse(&mut world, 0x40);
        world
            .entity_mut(stolen_barred)
            .insert(crate::stables::Stabled {
                trader: "res:owner".into(),
            });
        assert_eq!(owner_of(&mut world, free), Some((Owner::None, true)));
        assert_eq!(owner_of(&mut world, barred_10), Some((Owner::None, false)));
        assert_eq!(owner_of(&mut world, barred_80), Some((Owner::None, false)));
        assert_eq!(
            owner_of(&mut world, stolen_barred),
            Some((Owner::Another, false))
        );
    }

    #[test]
    fn get_off_keeps_hero_at_horse_centre_when_dismount_cell_is_unwalkable() {
        use opensacred_data::world::{Cell, SIDE, Sector};
        let walkable_cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let blocked_cell = Cell {
            ground: 0x41,
            ..walkable_cell.clone()
        };
        // Horse stands near the western edge of cell (2, 2); default dismount offset is (-5, 0),
        // landing in cell (1, 2) when facing +X (`cell_of(x, z)` uses `crate::iso::CELL`).
        let mut cells = vec![walkable_cell.clone(); SIDE * SIDE];
        cells[2 * SIDE + 1] = blocked_cell;
        let mut heights = crate::terrain::Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        let horse_at = Vec3::new(
            2.0 * crate::iso::CELL + 1.0,
            0.0,
            2.0 * crate::iso::CELL + 32.0,
        );
        assert!(heights.walkable_on(crate::paths::cell_of(horse_at.x, horse_at.z), None));
        assert!(!heights.walkable_on(crate::paths::cell_of(horse_at.x - 5.0, horse_at.z), None));
        let run = |heights: crate::terrain::Heights| {
            let mut world = World::new();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 2; // Gladiator: non-start_bone, dismounts at (-8, -1) / (-5, 0)
            world.insert_resource(hero);
            world.insert_resource(heights);
            let horse = world
                .spawn((
                    Transform::from_translation(horse_at),
                    GlobalTransform::from_translation(horse_at),
                    Horse { class: 1 },
                ))
                .id();
            let me = world
                .spawn((
                    Transform::from_translation(horse_at),
                    Body::standing(),
                    Seat::Riding {
                        horse,
                        speeds: [100.0, 200.0],
                        offset: Vec3::ZERO,
                    },
                ))
                .id();
            world.entity_mut(horse).insert(Ridden::by(me, None));
            get_off(&mut world, me, (false, true));
            world.get::<Transform>(me).unwrap().translation
        };
        // Blocked dismount cell: hero stays at the horse's own centre (`0x551E40`).
        let stayed = run(heights);
        assert!((stayed - horse_at).xz().length() < 1e-4, "{stayed:?}");
        // Walkable dismount cell: hero is placed at `0x59A3E0`'s dismount point.
        let moved = run(open());
        assert!(
            (moved - (horse_at + Vec3::new(-5.0, 0.0, 0.0)))
                .xz()
                .length()
                < 1e-4,
            "{moved:?}"
        );
    }

    #[test]
    fn start_bone_rider_mounts_at_start_bone_and_dismounts_at_horse_centre() {
        let mut world = World::new();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 1; // Seraphim (`by_start_bone(1) == true`)
        world.insert_resource(hero);
        let centre = Vec3::new(100.0, 0.0, 200.0);
        let bone_pos = Vec3::new(130.0, 0.0, 240.0);
        let horse = world
            .spawn((
                Transform::from_translation(centre),
                GlobalTransform::from_translation(centre),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Name::new(horses::START_BONE),
                    GlobalTransform::from_translation(bone_pos),
                ));
            })
            .id();
        let (mount_pt, _) = place(&world, horse, false).unwrap();
        let (dismount_pt, _) = place(&world, horse, true).unwrap();
        assert!((mount_pt - bone_pos).length() < 1e-4, "{mount_pt:?}");
        assert!((dismount_pt - centre).length() < 1e-4, "{dismount_pt:?}");

        let (mount_by, dismount_by) = world
            .run_system_cached_with(
                |In(horse): In<Entity>,
                 hero: Res<Hero>,
                 horses: Query<&GlobalTransform>,
                 children: Query<&Children>,
                 names: Query<(&Name, &GlobalTransform)>| {
                    let at = horses.get(horse).unwrap();
                    let bones = (children, names);
                    (
                        place_by(&hero, horse, at, &bones, false).0,
                        place_by(&hero, horse, at, &bones, true).0,
                    )
                },
                horse,
            )
            .unwrap();
        assert!((mount_by - bone_pos).length() < 1e-4, "{mount_by:?}");
        assert!((dismount_by - centre).length() < 1e-4, "{dismount_by:?}");
    }

    #[test]
    fn pick_and_ride_refuse_dismount_while_moving_or_in_one_shot_clip_and_consume_other_horse_click()
     {
        let setup = |body: Body,
                     defending: Option<crate::hero_defence::Defending>,
                     script_clip: Option<crate::npcs::ScriptClip>,
                     click_other: bool| {
            let mut app = App::new();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 2;
            app.add_plugins(MinimalPlugins)
                .insert_resource(hero)
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<crate::controls::Controls>()
                .init_resource::<crate::hud::Pointer>()
                .init_resource::<crate::under_cursor::UnderCursor>()
                .init_resource::<Aim>()
                .add_message::<crate::sfx::Play>()
                .add_systems(Update, pick);
            let world = app.world_mut();
            let own_horse = world
                .spawn((
                    Transform::default(),
                    GlobalTransform::default(),
                    Horse { class: 1 },
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            let other_horse = world
                .spawn((
                    Transform::from_xyz(80.0, 0.0, 0.0),
                    GlobalTransform::from_xyz(80.0, 0.0, 0.0),
                    Horse { class: 1 },
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            let mut me_cmd = world.spawn((
                Transform::default(),
                body,
                Seat::Riding {
                    horse: own_horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ));
            if let Some(defending) = defending {
                me_cmd.insert(defending);
            }
            if let Some(script_clip) = script_clip {
                me_cmd.insert(script_clip);
            }
            let me = me_cmd.id();
            world.entity_mut(own_horse).insert(Ridden::by(me, None));
            world.resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::ZERO);
            world.resource_mut::<crate::under_cursor::UnderCursor>().0 =
                Some(if click_other { other_horse } else { own_horse });
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            if !click_other {
                world
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::ShiftLeft);
            }
            app.update();
            (app, me, own_horse)
        };

        // 1a. Moving mounted hero: Shift+click and `ride` both refuse dismount.
        let (mut app, me, own_horse) = setup(Body::moving_with(hero::Gait::Run), None, None, false);
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Riding { .. })
        ));
        assert!(ride(app.world_mut(), Some(own_horse)).is_err());
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Riding { .. })
        ));

        // 1b. Standing hero with active `Defending` or `ScriptClip`: both refuse dismount.
        let (mut app, me, own_horse) = setup(
            Body::standing(),
            Some(crate::hero_defence::Defending::playing(true)),
            None,
            false,
        );
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Riding { .. })
        ));
        assert!(ride(app.world_mut(), Some(own_horse)).is_err());

        let (mut app, me, own_horse) = setup(
            Body::standing(),
            None,
            Some(crate::npcs::ScriptClip::dismount()),
            false,
        );
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Riding { .. })
        ));
        assert!(ride(app.world_mut(), Some(own_horse)).is_err());

        // 2. Clicking another unridden horse while riding consumes the click (`aim.0 == true`).
        let (app, me, _) = setup(Body::standing(), None, None, true);
        assert!(app.world().resource::<Aim>().0);
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Riding { .. })
        ));
    }

    #[test]
    fn press_horse_respects_busy_approaching_in_dungeon_and_fresh_transform_after_put() {
        let press_app = |heights: crate::terrain::Heights,
                         dungeons: Option<crate::daynight::Dungeons>,
                         hero_at: Vec3,
                         horse_at: Vec3,
                         seat: Option<Seat>| {
            let mut app = App::new();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 2;
            app.add_plugins(MinimalPlugins)
                .insert_resource(hero)
                .insert_resource(heights)
                .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                    0, 0, 1,
                )))
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<crate::hud::Pointer>()
                .init_resource::<UiScale>()
                .insert_resource(crate::bar::UiImages::for_test_entry(
                    usize::try_from(crate::bar::HORSE_BUTTON.0).unwrap(),
                    [34, 34],
                ))
                .add_message::<crate::sfx::Play>()
                .add_systems(Update, press_horse);
            if let Some(dungeons) = dungeons {
                app.insert_resource(dungeons);
            }
            let world = app.world_mut();
            world.spawn(Window {
                resolution: (1024, 768).into(),
                ..Default::default()
            });
            let horse = world
                .spawn((
                    Transform::from_translation(horse_at),
                    GlobalTransform::from_translation(horse_at),
                    Horse { class: 1 },
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                    Mind::new(horse_at, 0, (true, false), None, [70.0, 180.0], (551, 4)),
                    InTheWay::of(0, 0, None),
                    crate::buildings::Layered {
                        building: None,
                        layer: 0,
                        open: false,
                    },
                ))
                .id();
            world.insert_resource(Owned(Some(horse)));
            let mut me_cmd = world.spawn((Transform::from_translation(hero_at), Body::standing()));
            if let Some(seat) = seat {
                me_cmd.insert(seat);
            }
            let me = me_cmd.id();
            let button = crate::bar::HORSE_BUTTON.1 + Vec2::splat(17.0);
            world.resource_mut::<crate::hud::Pointer>().0 = Some(button);
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            (app, me, horse)
        };

        // 1. `Seat::Mounting` / `Seat::Dismounting`: clicking horse button leaves `Seat` intact.
        let (app, me, _) = press_app(
            open(),
            None,
            Vec3::new(200.0, 0.0, 200.0),
            Vec3::new(260.0, 0.0, 200.0),
            Some(Seat::Dismounting { left: 0.4 }),
        );
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Dismounting { .. })
        ));

        // 2. Horse > 250 away while hero is in a dungeon: does not call or queue `ride`.
        let hero_at = Vec3::new(200.0, 0.0, 200.0);
        let far_at = Vec3::new(1_000.0, 0.0, 200.0);
        let (app, me, _) = press_app(
            open(),
            Some(crate::daynight::Dungeons::with_sectors([
                crate::music::sector_of(hero_at.x, hero_at.z),
            ])),
            hero_at,
            far_at,
            None,
        );
        assert!(app.world().get::<Seat>(me).is_none());

        // 3. `Seat::Approaching` is not treated as riding: calling a far (> 1,200) horse teleports
        //    it via `Called::Put` and computes the new `Seat::Approaching.point` from the fresh
        //    post-teleport `Transform` rather than the stale `GlobalTransform`.
        let very_far = Vec3::new(5_000.0, 0.0, 5_000.0);
        let (app, me, horse) = press_app(
            open(),
            None,
            hero_at,
            very_far,
            Some(Seat::Approaching {
                horse: Entity::PLACEHOLDER,
                point: very_far,
                heading: Vec3::X,
                tries: 0,
            }),
        );
        let placed_horse = app.world().get::<Transform>(horse).unwrap().translation;
        assert!(
            (placed_horse - hero_at).xz().length() < 1_500.0,
            "horse should be teleported near hero: {placed_horse:?}"
        );
        let Some(Seat::Approaching { point, .. }) = app.world().get::<Seat>(me) else {
            panic!("expected Seat::Approaching after call");
        };
        assert!(
            (*point - placed_horse).xz().length() < 100.0,
            "mount point {point:?} must use fresh post-teleport transform {placed_horse:?}, not stale {very_far:?}"
        );
    }

    #[test]
    fn ridden_horse_live_pace_and_game_speed_drive_hero_run_description_and_stable_sheet() {
        // docs/re/horses.md, "The price and the horse data", "The horse window",
        // "The control and the gait" (`0x579A31`, `0x585070`, `0x4F75F0`, `0x6BD3F0`).
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_rules::fight::{Base, Combat, Effect, Holds, Rules, effects};

        let rules = Rules::default();
        let base = Base {
            id: 550,
            attributes: [15; 6],
            horse_pace: Some(200),
            ..Base::default()
        };
        let fast_combat = opensacred_rules::fight::combat(&base, 1, Holds::default(), &[], &rules);
        assert_eq!(fast_combat.pace, 200.0);
        let slow_combat = opensacred_rules::fight::combat_with(
            &base,
            1,
            Holds::default(),
            &[],
            &[Effect {
                id: effects::SLOWS,
                whole: 60,
                value: 0.0,
                art: 0,
                level: 0,
            }],
            &rules,
        );
        assert_eq!(slow_combat.pace, 140.0);

        let step_distance = |combat: Combat, game_speed: f32| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(100));
            world.insert_resource(time);
            world.init_resource::<crate::frame::WorldTick>();
            world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
            world.insert_resource(crate::terrain::Heights::row(&[0x40; 16]));
            world.init_resource::<crate::crowd::Crowd>();
            world.init_resource::<crate::crowd::Nearest>();
            world.insert_resource(GameSpeed(game_speed));
            world.init_resource::<crate::doors::ClosedDoors>();
            let mut horse_mind = Mind::new(
                Vec3::ZERO,
                1,
                (false, false),
                None,
                [100.0 * combat.pace_factor(), 200.0 * combat.pace_factor()],
                (550, 4),
            );
            horse_mind.speed = 100.0 * combat.pace_factor();
            horse_mind.run = 200.0 * combat.pace_factor();
            let horse = world
                .spawn((Horse { class: 5 }, horse_mind, crate::fight::Combat(combat)))
                .id();
            let mut body = Body::standing();
            body.send_onto(crate::iso::ground(14.5, 0.5), None);
            let start = crate::iso::ground(1.5, 0.5);
            let me = world
                .spawn((
                    Transform::from_translation(start),
                    body,
                    Seat::Riding {
                        horse,
                        speeds: [999.0, 999.0],
                        offset: Vec3::ZERO,
                    },
                ))
                .id();
            world.run_system_once(hero::run).unwrap();
            (world.get::<Transform>(me).unwrap().translation - start)
                .xz()
                .length()
        };

        // Live horse pace (200 -> 140) and live `GameSpeed` (1.0 -> 2.0) drive `hero::run`.
        let normal = step_distance(fast_combat, 1.0);
        let double_speed = step_distance(fast_combat, 2.0);
        let slowed = step_distance(slow_combat, 1.0);
        assert!(
            (double_speed - normal * 2.0).abs() < 1e-2,
            "normal={normal} double_speed={double_speed}"
        );
        assert!(
            (slowed - normal * (140.0 / 200.0)).abs() < 1e-2,
            "normal={normal} slowed={slowed}"
        );

        // Both `HorseSheet::lines` (`0x55C9F0`) and `stables::opened` (`0x6BD3F0`) show the
        // horse's live computed `Combat.pace` (`140`), not static `row.pace` (`200`).
        let mut world = World::new();
        world.init_resource::<crate::fight::Experience>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        world.insert_resource(crate::pickup::Pack::default());
        world.insert_resource(Owned::default());
        let horse = world
            .spawn((
                Transform::default(),
                Horse { class: 5 },
                Mind::new(
                    Vec3::ZERO,
                    1,
                    (false, false),
                    None,
                    [140.0, 280.0],
                    (550, 4),
                ),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                crate::fight::Combat(slow_combat),
            ))
            .id();
        let lines = world
            .run_system_once(move |sheet: HorseSheet| sheet.lines(horse, None))
            .unwrap()
            .unwrap();
        assert_eq!(text(&lines[3]), format!("{PACE_LABEL}: 140"));
        let window = crate::stables::opened(&mut world, Some(horse), None);
        assert_eq!(window.sheet_pace(), Some(140));
    }

    #[test]
    fn bridle_swaps_onto_dead_owned_horse_when_backpack_is_full() {
        // docs/re/horses.md, "The bridle" (`0x6C0D96`, `0x54ABE0`): putting or swapping a bridle
        // works on a dead owned horse while its body remains in the world, letting the player
        // recover its bridle even with a full backpack.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<PutBridle>()
            .insert_resource(crate::drops::Tables::of_items(&[
                (3197, 16, 0),
                (3198, 16, 0),
            ]))
            .add_systems(Update, bridle);
        let dropped = |item, key| opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Armour,
            item,
            level: 1,
            key,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let bridle_a = dropped(3197, 1);
        let bridle_b = dropped(3198, 2);
        let mut pack = crate::pickup::Pack::default();
        assert!(pack.put(bridle_b.clone(), (0, 0), (1, 1)));
        let key_b = pack.items[0].0;
        // Fill every remaining cell so the backpack has no free slot and must swap in place.
        let filler = dropped(3199, 3);
        while pack.take(filler.clone(), (1, 1)) {}
        let horse = app
            .world_mut()
            .spawn((Horse { class: 1 }, Dies::fallen(), Bridle(bridle_a.clone())))
            .id();
        app.world_mut().insert_resource(Owned(Some(horse)));
        app.world_mut().insert_resource(pack);
        app.world_mut().write_message(PutBridle(key_b));
        app.update();

        assert_eq!(app.world().get::<Bridle>(horse), Some(&Bridle(bridle_b)));
        let swapped: Vec<u32> = app
            .world()
            .resource::<crate::pickup::Pack>()
            .items
            .iter()
            .filter_map(|(_, item)| (item.item == 3197 || item.item == 3198).then_some(item.item))
            .collect();
        assert_eq!(swapped, vec![3197]);
    }

    #[test]
    fn press_horse_and_unbridle_hit_test_using_ui_images_horse_button_size() {
        // Custom image 365 size `[52, 46]` (beyond old hardcoded `34x34`) accepts click at `+45, +40`.
        let custom_images = || {
            crate::bar::UiImages::for_test_entry(
                usize::try_from(crate::bar::HORSE_BUTTON.0).unwrap(),
                [52, 46],
            )
        };
        let hit_point = crate::bar::HORSE_BUTTON.1 + Vec2::new(45.0, 40.0);

        // 1. `press_horse` triggers call/mount on click at `+45, +40` with `[52, 46]` table.
        let mut app = App::new();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 2;
        app.add_plugins(MinimalPlugins)
            .insert_resource(hero)
            .insert_resource(open())
            .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 1,
            )))
            .insert_resource(custom_images())
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<crate::hud::Pointer>()
            .init_resource::<UiScale>()
            .add_message::<crate::sfx::Play>()
            .add_systems(Update, press_horse);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Default::default()
        });
        let at = Vec3::new(200.0, 0.0, 200.0);
        let horse = app
            .world_mut()
            .spawn((
                Transform::from_translation(at + Vec3::new(60.0, 0.0, 0.0)),
                GlobalTransform::from_translation(at + Vec3::new(60.0, 0.0, 0.0)),
                Horse { class: 1 },
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Mind::new(at, 0, (false, false), None, [70.0, 180.0], (551, 4)),
                InTheWay::of(0, 0, None),
                crate::buildings::Layered {
                    building: None,
                    layer: 0,
                    open: false,
                },
            ))
            .id();
        app.world_mut().insert_resource(Owned(Some(horse)));
        let me = app
            .world_mut()
            .spawn((Transform::from_translation(at), Body::standing()))
            .id();
        app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(hit_point);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Approaching { horse: h, .. }) if *h == horse
        ));

        // 2. `unbridle` removes bridle on right-click at `+45, +40` with `[52, 46]` table.
        let mut unbridle_app = App::new();
        unbridle_app
            .add_plugins(MinimalPlugins)
            .insert_resource(custom_images())
            .insert_resource(crate::drops::Tables::of_items(&[(3197, 16, 0)]))
            .insert_resource(crate::pickup::Pack::default())
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<crate::hud::Pointer>()
            .init_resource::<UiScale>()
            .add_systems(Update, unbridle);
        unbridle_app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Default::default()
        });
        let bridle = opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Armour,
            item: 3197,
            level: 1,
            key: 1,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let horse2 = unbridle_app
            .world_mut()
            .spawn((Horse { class: 1 }, Bridle(bridle)))
            .id();
        unbridle_app
            .world_mut()
            .insert_resource(Owned(Some(horse2)));
        unbridle_app
            .world_mut()
            .resource_mut::<crate::hud::Pointer>()
            .0 = Some(hit_point);
        unbridle_app
            .world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        unbridle_app.update();
        assert!(unbridle_app.world().get::<Bridle>(horse2).is_none());
        assert_eq!(
            unbridle_app
                .world()
                .resource::<crate::pickup::Pack>()
                .items
                .len(),
            1
        );
    }

    #[test]
    fn boat_1879_spawns_with_horse_mounts_and_enters_water_nibble_2_while_horses_stay_barred() {
        // docs/re/horses.md, "The types and the links" (`0x4EBCA0`, `0x54FC20`): boat 1879 is
        // mounted and controlled as a horse and is allowed onto water nibble-2 (`0x92`, `0xA2`)
        // cells while normal horses remain barred.
        use bevy::asset::AssetApp;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Gltf>()
            .init_asset::<bevy::gltf::GltfNode>()
            .init_asset::<WorldAsset>()
            .init_asset::<Image>();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 2;
        app.insert_resource(hero)
            .insert_resource(Npcs::bare(&[]))
            .insert_resource(crate::terrain::Heights::row(&[0x40, 0x92, 0xA2, 0x42]))
            .insert_resource(crate::buildings::Buildings::default())
            .add_message::<crate::sfx::Play>();

        let boat = crate::npcs::spawn_creature_for_test(app.world_mut(), horses::BOAT, 0);
        assert!(
            app.world().get::<Horse>(boat).is_some(),
            "boat 1879 must spawn with Horse component"
        );
        let boat_at = *app.world().get::<Transform>(boat).unwrap();
        let me = app.world_mut().spawn((boat_at, Body::standing())).id();
        assert!(
            ride(app.world_mut(), Some(boat)).is_ok(),
            "hero must be able to mount boat 1879"
        );
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Approaching { horse, .. }) if *horse == boat
        ));

        // While riding boat 1879, `HeroPass::open` allows water nibble-2 (`0x92`, `0xA2`) but
        // rejects non-water nibble-2 (`0x42`); a normal horse stays barred from `0x92` and `0xA2`.
        app.world_mut().entity_mut(me).insert(Seat::Riding {
            horse: boat,
            speeds: [100.0, 200.0],
            offset: Vec3::ZERO,
        });
        let heights = app.world().resource::<crate::terrain::Heights>();
        let boat_pass = hero::HeroPass::from_world(app.world(), me);
        assert!(boat_pass.boat);
        assert!(boat_pass.open(heights, (0, 0), None));
        assert!(
            boat_pass.open(heights, (1, 0), None),
            "0x92 allowed for boat"
        );
        assert!(
            boat_pass.open(heights, (2, 0), None),
            "0xA2 allowed for boat"
        );
        assert!(
            !boat_pass.open(heights, (3, 0), None),
            "non-water nibble 2 (0x42) stays barred for boat"
        );

        let horse = app
            .world_mut()
            .spawn((
                boat_at,
                Horse { class: 1 },
                Mind::new(
                    Vec3::ZERO,
                    0,
                    (false, false),
                    None,
                    [100.0, 200.0],
                    (550, 4),
                ),
            ))
            .id();
        app.world_mut().entity_mut(me).insert(Seat::Riding {
            horse,
            speeds: [100.0, 200.0],
            offset: Vec3::ZERO,
        });
        let heights = app.world().resource::<crate::terrain::Heights>();
        let horse_pass = hero::HeroPass::from_world(app.world(), me);
        assert!(!horse_pass.boat);
        assert!(
            !horse_pass.open(heights, (1, 0), None),
            "0x92 barred for horse"
        );
        assert!(
            !horse_pass.open(heights, (2, 0), None),
            "0xA2 barred for horse"
        );
    }

    #[test]
    fn mounting_refuses_flagged_horse_with_refusal_sound_and_blocked_mount_point_nibbles() {
        // docs/re/horses.md, "Mounting" (`0x53A170` sub-state 0, `0x59A3E0`): reject horses with
        // `+0x1F4 & 0xF0` (playing refusal sound `(9, 0x26)`) and reject mount points on nibbles
        // 3 or 5..=10.
        let sfx = || {
            crate::sfx::Sfx::new(&opensacred_data::sound::Sound {
                samples: vec![77],
                profiles: Vec::new(),
                music: Vec::new(),
                names: vec![opensacred_data::sound::SoundName {
                    id: 77,
                    name: "SOUND_FX_NOTMYHORSE01_GLAD".into(),
                }],
            })
        };
        let filled_heights = |ground: u8| {
            use opensacred_data::world::{Cell, SIDE, Sector};
            let cell = Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground,
            };
            let mut heights = crate::terrain::Heights::default();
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
        };
        let setup_pick = |flags: u32, ground: u8| {
            let mut app = App::new();
            let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero.creature = 2;
            app.add_plugins(MinimalPlugins)
                .insert_resource(hero)
                .insert_resource(sfx())
                .insert_resource(filled_heights(ground))
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<crate::controls::Controls>()
                .init_resource::<crate::hud::Pointer>()
                .init_resource::<crate::under_cursor::UnderCursor>()
                .init_resource::<Aim>()
                .add_message::<crate::sfx::Play>()
                .add_systems(Update, pick);
            let at = crate::iso::ground(10.5, 10.5);
            let horse = app
                .world_mut()
                .spawn((
                    Transform::from_translation(at),
                    GlobalTransform::from_translation(at),
                    Horse { class: 1 },
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                    Mind::new(at, flags, (false, false), None, [100.0, 200.0], (550, 4)),
                ))
                .id();
            let me = app
                .world_mut()
                .spawn((Transform::from_translation(at), Body::standing()))
                .id();
            app.world_mut().resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::ZERO);
            app.world_mut()
                .resource_mut::<crate::under_cursor::UnderCursor>()
                .0 = Some(horse);
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            let plays: Vec<u32> = app
                .world_mut()
                .resource_mut::<Messages<crate::sfx::Play>>()
                .drain()
                .filter_map(|play| match play.sound {
                    crate::sfx::Of::Id(id) => Some(id),
                    _ => None,
                })
                .collect();
            (app, me, horse, plays)
        };

        // 1. Horse with `+0x1F4 & 0xF0` (`0x20`): refused with refusal sound `(9, 0x26)` in both
        //    `pick` and `ride`.
        let (mut app, me, horse, plays) = setup_pick(0x20, 0x40);
        assert!(app.world().get::<Seat>(me).is_none());
        assert_eq!(plays, vec![77]);
        assert!(ride(app.world_mut(), Some(horse)).is_err());
        let ride_plays: Vec<u32> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(ride_plays, vec![77]);

        // 2. Mount point on nibbles 3 or 5..=10: refused in both `pick` and `ride`.
        for nibble in [3_u8, 5, 6, 7, 8, 9, 10] {
            let (mut app, me, horse, _) = setup_pick(0, 0x40 | nibble);
            assert!(
                app.world().get::<Seat>(me).is_none(),
                "pick must refuse mount point nibble {nibble}"
            );
            assert!(
                ride(app.world_mut(), Some(horse)).is_err(),
                "ride must refuse mount point nibble {nibble}"
            );
        }

        // 3. Clean horse (`flags == 0`) on open nibble `0`: accepted.
        let (app, me, horse, plays) = setup_pick(0, 0x40);
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Approaching { horse: h, .. }) if *h == horse
        ));
        assert!(plays.is_empty());
    }

    #[test]
    fn approach_tolerates_initial_stops_and_nudges_horse_aside_within_50_after_3_tries() {
        // docs/re/horses.md, "Mounting" (`0x53A170` sub-state 4): tolerate up to 3 stuck approach
        // tries without cancelling `Seat`, then nudge the horse aside within ±50.
        let mut app = App::new();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 2;
        app.add_plugins(MinimalPlugins)
            .insert_resource(hero)
            .insert_resource(GameSpeed(1.0))
            .insert_resource(open())
            .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 1,
            )))
            .init_resource::<Assets<AnimationClip>>()
            .add_systems(Update, approach);

        let horse_at = crate::iso::ground(10.5, 10.5);
        let horse = app
            .world_mut()
            .spawn((
                Transform::from_translation(horse_at),
                GlobalTransform::from_translation(horse_at),
                Horse { class: 1 },
                Mind::new(horse_at, 0, (false, false), None, [100.0, 200.0], (550, 4)),
                InTheWay::of(0, 0, None),
            ))
            .id();
        let (mount_point, heading) = place(app.world(), horse, false).expect("mount point");
        let far_hero = horse_at + Vec3::new(120.0, 0.0, 0.0);
        let me = app
            .world_mut()
            .spawn((
                Transform::from_translation(far_hero),
                Body::standing(),
                Seat::Approaching {
                    horse,
                    point: mount_point,
                    heading,
                    tries: 0,
                },
            ))
            .id();

        // Tries 1, 2, 3: hero stops short, `Seat::Approaching` stays intact and horse stays put.
        for expected_tries in 1..=APPROACH_NUDGE_AFTER {
            app.world_mut().get_mut::<Body>(me).unwrap().stop();
            app.update();
            assert!(
                matches!(
                    app.world().get::<Seat>(me),
                    Some(Seat::Approaching { tries, .. }) if *tries == expected_tries
                ),
                "try {expected_tries}: expected Seat::Approaching with tries={expected_tries}, got {:?}",
                app.world().get::<Seat>(me)
            );
            assert!(
                app.world().get::<Walk>(horse).is_none(),
                "horse must not be nudged on try {expected_tries}"
            );
        }

        // Try 4 (> 3): horse receives a `Walk` nudge within ±50 while `Seat::Approaching` remains.
        app.world_mut().get_mut::<Body>(me).unwrap().stop();
        app.update();
        let walk = app
            .world()
            .get::<Walk>(horse)
            .expect("horse must receive Walk nudge after > 3 stuck tries");
        let delta = walk.target() - horse_at;
        assert!(
            delta.x.abs() <= NUDGE_RADIUS && delta.z.abs() <= NUDGE_RADIUS,
            "nudge target must lie within ±{NUDGE_RADIUS}: delta={delta:?}"
        );
        assert!(
            delta.xz().length() > 1.0,
            "nudge target must move off the horse's cell: delta={delta:?}"
        );
        assert!(matches!(
            app.world().get::<Seat>(me),
            Some(Seat::Approaching { tries: 0, .. })
        ));
    }

    #[test]
    fn horse_button_press_and_unbridle_block_under_modals_and_cinema() {
        type Case = (&'static str, fn(&mut World));
        let cases: [Case; 5] = [
            ("portals", |w| {
                w.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("purchase", |w| {
                w.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 10,
                });
            }),
            ("stables", |w| {
                w.insert_resource(crate::stables::Opened::for_test(
                    Entity::PLACEHOLDER,
                    Entity::PLACEHOLDER,
                ));
            }),
            ("exporting", |w| {
                w.insert_resource(State::new(crate::pause::Exporting::Shown));
            }),
            ("cinema", |w| {
                w.insert_resource(crate::cinema::Look::for_test_shown());
            }),
        ];

        let (btn_idx, btn_corner) = crate::bar::HORSE_BUTTON;
        let run_left = |setup: fn(&mut World)| -> bool {
            let mut app = App::new();
            let mut hero_res = Hero::new(String::new(), Default::default(), Vec3::ZERO);
            hero_res.creature = 2;
            app.add_plugins(MinimalPlugins)
                .add_message::<crate::sfx::Play>()
                .insert_resource(hero_res)
                .insert_resource(crate::bar::UiImages::for_test_entries(&[(
                    usize::try_from(btn_idx).unwrap(),
                    [0, 0, 34, 34],
                    [false; 2],
                )]))
                .insert_resource(open())
                .insert_resource(crate::drops::Dice(crate::spawning::Rng::of(1, 2, 3)))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::hud::Pointer(Some(
                    btn_corner + Vec2::new(10.0, 10.0),
                )))
                .add_systems(Update, press_horse);
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            let at = Vec3::new(200.0, 0.0, 200.0);
            let me = app
                .world_mut()
                .spawn((Transform::from_translation(at), Body::standing()))
                .id();
            let horse = app
                .world_mut()
                .spawn((
                    Horse { class: 1 },
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                    Transform::from_translation(at + Vec3::new(60.0, 0.0, 0.0)),
                    GlobalTransform::from_translation(at + Vec3::new(60.0, 0.0, 0.0)),
                    Mind::new(at, 0, (false, false), None, [70.0, 180.0], (551, 4)),
                    InTheWay::of(0, 0, None),
                    crate::buildings::Layered {
                        building: None,
                        layer: 0,
                        open: false,
                    },
                ))
                .id();
            app.insert_resource(Owned(Some(horse)));
            setup(app.world_mut());
            app.update();
            app.world().get::<Seat>(me).is_some()
        };

        let run_right = |setup: fn(&mut World)| -> bool {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(crate::bar::UiImages::for_test_entries(&[(
                    usize::try_from(btn_idx).unwrap(),
                    [0, 0, 34, 34],
                    [false; 2],
                )]))
                .insert_resource(crate::pickup::Pack::default())
                .insert_resource(crate::drops::Tables::of_items(&[(5500, 14, 0)]))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::hud::Pointer(Some(
                    btn_corner + Vec2::new(10.0, 10.0),
                )))
                .add_systems(Update, unbridle);
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Right);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            let horse = app
                .world_mut()
                .spawn((
                    Horse { class: 0 },
                    Bridle(opensacred_rules::drops::Dropped {
                        kind: opensacred_rules::drops::Kind::Other,
                        item: 5500,
                        level: 1,
                        key: 16,
                        quality: 0,
                        amount: 1,
                        values: None,
                        named: None,
                        socketed: Vec::new(),
                        name_key: 0,
                        script: None,
                    }),
                ))
                .id();
            app.insert_resource(Owned(Some(horse)));
            setup(app.world_mut());
            app.update();
            app.world().get::<Bridle>(horse).is_none()
        };

        for (name, setup) in cases {
            assert!(!run_left(setup), "{name} must block press_horse");
            assert!(!run_right(setup), "{name} must block unbridle");
        }
        assert!(run_left(|_| {}));
        assert!(run_right(|_| {}));
    }
}
