//! The townsfolk's partners as their followers find them ([`Partner`]), the gait the creatures
//! keep standing ([`Ran`], [`gaits`]), a follower's walk re-aimed at its partner ([`reaim`]), its
//! step-off's reach ([`reaches`]) and its meeting with its partner ([`meets`]), following
//! docs/re/ai.md, "Partners".

use super::*;

/// A creature whose last walk ran: the gait `+0x1F8` that a creature standing keeps and that its
/// follower's step-off copies (docs/re/ai.md, "Partners", "The gait").
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize,
)]
pub struct Ran;

impl bevy::ecs::entity::MapEntities for Ran {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Ran {
    type Saved = Ran;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Each creature's [`Ran`] kept by the walk it goes, as each order of a walk writes its gait and
/// a walk's end clears nothing (docs/re/ai.md, "Partners", "The gait").
pub(super) fn gaits(mut commands: Commands, walkers: Query<(Entity, &Walk, Has<Ran>), With<Mind>>) {
    for (entity, walk, ran) in &walkers {
        if walk.runs() && !ran {
            commands.entity(entity).insert(Ran);
        } else if !walk.runs() && ran {
            commands.entity(entity).remove::<Ran>();
        }
    }
}

/// The trade bits that end a townsperson's meeting (`+0x200 & 0x7000`: smiths, merchants and
/// wizards, not the horse trader's `0x4000000`; `0x4FC5AC`; docs/re/ai.md, "Partners", "The
/// meeting").
const MEETING_TRADES: u32 = opensacred_rules::quests::SMITH
    | opensacred_rules::quests::MERCHANT
    | opensacred_rules::quests::WIZARD;
/// The highest unsigned talk icon value that ends a meeting for a follower with a dialogue of its
/// own (`0x4FC588`–`0x4FC5A6`: `0..=50` ends it; `> 50` and negative values pass; docs/re/ai.md,
/// "Partners", "The meeting").
const MEETING_ICON_MAX: i32 = 50;

/// Read-only partner queries used by [`super::behave`] to assemble [`Partner`] snapshots without
/// overflowing the system parameter limit.
#[derive(SystemParam)]
#[expect(
    clippy::type_complexity,
    reason = "a Bevy SystemParam carries its component queries"
)]
pub(super) struct PartnerInfo<'w, 's> {
    trades: Query<'w, 's, &'static crate::npcs::Trades>,
    talks: Query<'w, 's, &'static crate::npcs::Talk>,
    stabled: Query<'w, 's, (), With<crate::stables::Stabled>>,
    listens: Query<'w, 's, (), With<crate::talk::Listens>>,
    seats: Query<'w, 's, (), With<crate::riding::Seat>>,
    acting: Query<
        'w,
        's,
        (),
        Or<(
            With<Strikes>,
            With<crate::creature_casts::Casting>,
            With<crate::creature_arts::Ordered>,
            With<crate::creature_arts::Makes>,
        )>,
    >,
}

impl PartnerInfo<'_, '_> {
    /// Builds a [`Partner`] snapshot for the creature `partner` at `at` on `level`.
    pub(super) fn creature(
        &self,
        partner: Entity,
        (at, level): (Vec3, Level),
        (mind, walk): (&Mind, Option<&Walk>),
        (ran, once): (bool, bool),
        npcs: Option<&Npcs>,
    ) -> Partner {
        let trades = self.trades.get(partner).map_or(0, |trades| trades.0);
        let stabled = self.stabled.contains(partner);
        let talk_icon = if stabled || trades & opensacred_rules::quests::TRADER != 0 {
            opensacred_rules::quests::icon(opensacred_rules::quests::TRADER_TALK, 0, None)
        } else {
            let entry = crate::talk::dialogue_of(self.talks.get(partner).ok(), mind, npcs)
                .and_then(|name| npcs?.icon(&name));
            opensacred_rules::quests::icon(0, 0, entry)
        };
        Partner::creature(
            (at, level),
            mind,
            walk,
            (
                ran,
                once,
                trades,
                self.acting.contains(partner),
                self.listens.contains(partner),
                self.seats.contains(partner),
            ),
            talk_icon,
        )
    }
}

/// A partner as its follower finds it at a tick: the hero ([`Partner::hero`]) or a creature
/// ([`Partner::creature`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Partner {
    /// Its place.
    pub(super) at: Vec3,
    /// Its floor (`+0x24`, `0x4EF6E4`–`0x4EF724`).
    pub(super) level: Level,
    /// Whether it is the hero, a player.
    pub(super) player: bool,
    /// Whether it walks.
    pub(super) walks: bool,
    /// Whether its gait is a run: its walk's, else its last walk's ([`Ran`]).
    pub(super) runs: bool,
    /// Whether it fights: AI state 4 or 8, action 3 or 5, or AI state 6 or 11 (`0x4EF373`–
    /// `0x4EF455`), which puts its follower in danger (`minds::in_danger`).
    pub(super) fights: bool,
    /// Whether it plays a clip once, a talk, a fidget or a script's clip, its action's sub-state
    /// at 100 or more, which a meeting finds not idle (`0x4FC57A`).
    pub(super) once: bool,
    /// Whether it trades by `+0x200 & 0x7000` (smith, merchant or wizard), which ends a meeting
    /// (`0x4FC5AC`).
    pub(super) trades: bool,
    /// Whether it holds `+0x200` bit `0x10` ([`minds::Mind::deaf`]) or `0x80` (`talk::Listens`),
    /// so that a meeting neither turns nor stops it (`0x4FC5CB`).
    pub(super) deaf: bool,
    /// Whether it rides a mount (`+0x14 & 2`, `riding::Seat`), so that a meeting neither turns
    /// nor stops it (`0x4FC5BB`–`0x4FC613`).
    pub(super) riding: bool,
    /// Whether it takes its behaviour, the AI's state 2, out of which a meeting's stop takes it
    /// (`0x54E6D0`).
    pub(super) active: bool,
    /// Its talk's icon (`0x499E90(0x549920(), NULL)`, `0x4FC588`–`0x4FC5A6`): `0..=50` ends a
    /// meeting for a follower with a dialogue of its own.
    pub(super) talk_icon: i32,
}

impl Partner {
    /// The hero at `at` on `level`, its gait a run where `runs`, fighting where `fights`.
    pub(super) fn hero(at: Vec3, level: Level, runs: bool, fights: bool) -> Self {
        Self {
            at,
            level,
            player: true,
            walks: false,
            runs,
            fights,
            once: false,
            trades: false,
            deaf: false,
            riding: false,
            active: false,
            talk_icon: 0,
        }
    }

    /// A creature at `at` on `level` of the mind `mind` and the walk `walk`, with its kept run
    /// (`ran`), one-shot clip (`once`), trade bits (`trades`), acting combat state (`acting`),
    /// active dialogue (`listens`), mount seat (`riding`), and talk icon (`talk_icon`).
    pub(super) fn creature(
        (at, level): (Vec3, Level),
        mind: &Mind,
        walk: Option<&Walk>,
        (ran, once, trades, acting, listens, riding): (bool, bool, u32, bool, bool, bool),
        talk_icon: i32,
    ) -> Self {
        Self {
            at,
            level,
            player: false,
            walks: walk.is_some(),
            runs: walk.map_or(ran, Walk::runs),
            fights: mind.fighting() || acting,
            once,
            trades: trades & MEETING_TRADES != 0,
            deaf: mind.thinks.deaf() || listens,
            riding,
            active: mind.active,
            talk_icon,
        }
    }

    /// Whether its follower runs after it: at its gait where it walks or is the hero, else at a
    /// walk, as the moving action's start takes the gait for a walk of the mode 0
    /// (`0x4F51C6`–`0x4F524D`).
    pub(super) fn run_after(&self) -> bool {
        self.runs && (self.walks || self.player)
    }
}

/// Each walking townsperson that follows its partner re-aimed at the partner's place and floor
/// at each of the world's ticks, to stop within [`minds::FOLLOWER_STOPS`] of it, where the rules
/// re-aim it ([`minds::partner_reaimed`], `0x4F4C57`–`0x4F4F60`), and taking its partner's gait
/// again at each new search of its walk (`0x4F6073`–`0x4F61D9`): one that neither steps off
/// ([`Walk::steps_off`]), fights (the AI's states 4 and 8), comes on nor rides, its partner
/// found (docs/decisions/ai.md, "A townsperson forgets a gone, dead or off-timer partner"); so
/// that it stops by where its partner then stands, for its next run's meeting (docs/re/ai.md,
/// "Partners", "The walk", "The gait"). Also enforces the moving action's linked-partner stop
/// (`0x4F5CFF`–`0x4F5E62`; docs/re/movement.md, "Searching again (`0x4F4770`)"): when a riding
/// partner is nearer than `+0x176` to the walker's point, the walk ends and stops that partner
/// unless its AI state is 1, 4, 8 or 12; when non-riding, the walk ends nearer than `+0x176` to
/// the partner on its target floor unless the walker is in AI sub-state 2 or 3. The hero's
/// followers keep by their master (`followers`), and one whose script's queue runs walks by its
/// queue.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(super) fn reaim(
    mut commands: Commands,
    nearest: Res<Nearest>,
    mut hero: Query<(
        Entity,
        &Transform,
        &mut Body,
        Option<&crate::riding::Seat>,
        (
            Has<crate::doors::Opens>,
            Has<crate::containers::Opens>,
            Has<crate::pickup::Collects>,
            Option<&crate::attack::Attack>,
        ),
    )>,
    mut queries: ParamSet<(
        Query<
            (
                &Transform,
                &InTheWay,
                &Mind,
                Option<&Walk>,
                Has<Ran>,
                Option<&crate::riding::Seat>,
            ),
            (
                Without<Body>,
                Without<crate::npcs::Dies>,
                Without<crate::sectors::OffTimer>,
            ),
        >,
        Query<
            (Entity, &Transform, &Mind, &mut Walk),
            (
                Without<Body>,
                Without<crate::followers::Follower>,
                Without<crate::npcs::ScriptQueue>,
                Without<crate::riding::Seat>,
            ),
        >,
        Query<&mut Mind, Without<Body>>,
    )>,
) {
    let hero_info = hero.iter().next().map(
        |(entity, at, body, seat, (door, container, collects, attack))| {
            let riding = seat.is_some_and(|seat| seat.ridden().is_some());
            // AI states 1 (door/container), 4 or 8 (attack with target), 12 (collects).
            let spared =
                door || container || collects || attack.is_some_and(|a| a.target().is_some());
            (
                entity,
                at.translation,
                body.level(),
                body.gait() == Some(crate::hero::Gait::Run),
                riding,
                spared,
            )
        },
    );
    let nearest_hostile = (!nearest.hostiles.is_empty()).then_some(nearest.distance);
    let wanted: Vec<Entity> = queries
        .p1()
        .iter()
        .filter_map(|(_, _, mind, _)| {
            let partner = mind.partner?;
            if hero_info.is_some_and(|(the_hero, ..)| the_hero == partner) {
                return None;
            }
            Some(partner)
        })
        .collect();
    let looked: std::collections::HashMap<Entity, (Vec3, Level, bool, bool, bool)> = {
        let partners = queries.p0();
        wanted
            .into_iter()
            .filter_map(|partner| {
                let (at, way, pmind, pwalk, ran, seat) = partners.get(partner).ok()?;
                let runs = pwalk.map_or(ran, Walk::runs);
                let riding = seat.is_some_and(|seat| seat.ridden().is_some());
                let spared = pmind.is_opening_door() || pmind.fighting();
                Some((
                    partner,
                    (
                        at.translation,
                        way.level,
                        runs && pwalk.is_some(),
                        riding,
                        spared,
                    ),
                ))
            })
            .collect()
    };
    let mut stop_hero = false;
    let mut stop_npcs: Vec<Entity> = Vec::new();
    for (entity, transform, mind, mut walk) in &mut queries.p1() {
        let Some(partner) = mind.partner else {
            continue;
        };
        let found = match hero_info {
            Some((the_hero, at, level, runs, riding, spared)) if the_hero == partner => {
                Some((at, level, true, runs, riding, spared))
            }
            _ => looked
                .get(&partner)
                .map(|&(at, level, run_after, riding, spared)| {
                    (at, level, false, run_after, riding, spared)
                }),
        };
        let Some((at, level, player, run_after, riding, spared)) = found else {
            continue;
        };
        // `0x4F5CFF`–`0x4F5E62`: linked-partner stop in any AI state when `+0x176` (`within`)
        // is non-zero.
        let within = walk.stop_within();
        if within > 0.0 {
            if riding {
                if (walk.target() - transform.translation).xz().length() < within {
                    commands.entity(entity).remove::<Walk>();
                    if !spared {
                        if player {
                            stop_hero = true;
                        } else {
                            stop_npcs.push(partner);
                        }
                    }
                    continue;
                }
            } else if !mind.in_door_substate()
                && !mind.thinks.melee_substate_2_or_3()
                && (at - transform.translation).xz().length() < within
                && walk.onto_level().is_none_or(|onto| onto == walk.level())
            {
                commands.entity(entity).remove::<Walk>();
                continue;
            }
        }
        if walk.steps_off() || walk.comes_on() || mind.fighting() {
            continue;
        }
        let searched = walk.take_searched();
        let aim = minds::partner_reaimed(
            spot(transform.translation),
            spot(at),
            player,
            nearest_hostile,
        );
        if aim {
            walk.aim(at, level, minds::FOLLOWER_STOPS);
        }
        if aim || searched {
            let speed = if run_after { mind.run } else { mind.speed };
            walk.set_gait(run_after, speed);
        }
    }
    if stop_hero && let Some((_, _, mut body, ..)) = hero.iter_mut().next() {
        body.stop();
    }
    if !stop_npcs.is_empty() {
        let mut minds = queries.p2();
        for partner in stop_npcs {
            commands.entity(partner).remove::<Walk>();
            if let Ok(mut pmind) = minds.get_mut(partner) {
                pmind.stop();
            }
        }
    }
}

/// Whether a follower at `here` on `level` reaches its step-off's point `to`
/// (`0x4EF5CC`–`0x4EF613`): a straight way asked with its own id and the flag 0, a walk's line
/// of cells that skips creatures while still stopping at unpatched category-4 objects (`0x4F7E10`,
/// `0x4F823D`–`0x4F824D`), the point's own cell passing closed (`0x4FCC80`).
pub(super) fn reaches(
    here: Vec3,
    level: Level,
    to: Spot,
    heights: &Heights,
    crowd: Option<&Crowd>,
) -> bool {
    let floor = heights.floor_number(level);
    paths::straight(here.xz(), Vec2::new(to.x, to.y), |cell| {
        line_passes(heights, floor, cell, |cell, at| {
            heights.walkable_on(cell, at) && crowd.is_none_or(|crowd| !crowd.stops_object(cell, at))
        })
    })
}

/// How a follower talks at its meeting ([`meets`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Talk {
    /// It does not talk.
    Silent,
    /// It plays its talk once ([`Talks`]).
    Talks,
    /// It plays its attack's clip once in place of its talk (#2251).
    Slaps,
}

/// What a meeting does to others than the follower: the creatures turned and to where, the
/// doings written, and the partners stopped.
pub(super) type Meeting<'a> = (
    &'a mut Vec<(Entity, Vec3)>,
    &'a mut Vec<(Entity, u16)>,
    &'a mut Vec<Entity>,
);

/// The meeting of the follower `entity` at `here` with its partner `id` as found (`0x4FC490`;
/// docs/re/ai.md, "Partners", "The meeting"): it forgets its partner, and an adult, in one case
/// of two, turns to it; a partner that plays a clip once, one whose talk icon is 50 or less
/// unsigned when the follower has a dialogue of its own (`0x4FC588`–`0x4FC5A6`), or one that
/// trades by `+0x200 & 0x7000` ends the meeting there; one neither deaf (`+0x200 & 0x490`) nor
/// riding (`+0x14 & 2`) is turned back to it, and stopped where it walks, takes its behaviour or
/// fights (`0x54E6D0`); then the follower takes its doing and its partner listens, and it talks,
/// or a woman slaps where she may (`slaps`; [`minds::Mind::slaps`]).
pub(super) fn meets(
    (entity, here): (Entity, Vec3),
    (id, partner): (Entity, &Partner),
    (mind, slaps): (&mut Mind, bool),
    rng: &mut Rng,
    (turns, doings, stops): Meeting,
) -> Talk {
    mind.last = Some(id);
    mind.partner = None;
    mind.activity = activity::NONE;
    if !mind.talks_at_meeting(rng) {
        return Talk::Silent;
    }
    turns.push((entity, partner.at));
    if partner.once {
        return Talk::Silent;
    }
    if mind.dialogue && (0..=MEETING_ICON_MAX).contains(&partner.talk_icon) {
        return Talk::Silent;
    }
    if partner.trades {
        return Talk::Silent;
    }
    if !partner.deaf && !partner.riding {
        turns.push((id, here));
        if partner.walks || partner.active || partner.fights {
            stops.push(id);
        }
    }
    mind.activity = mind.talks_of(rng);
    doings.push((id, activity::LISTENS));
    let distance = (partner.at - here).xz().length();
    if slaps && mind.slaps(distance, rng) {
        mind.activity = activity::SLAPS;
        doings.push((id, activity::SLAPPED));
        Talk::Slaps
    } else {
        Talk::Talks
    }
}
