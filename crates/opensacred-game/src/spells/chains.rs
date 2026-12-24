//! The chain lightning: started ([`chain_lightning()`], [`Chain`]) and its strikes from target to
//! target, [`chain`] (docs/re/effects.md, "The chain lightning").

use super::*;

/// A chain lightning, the Mage's or a creature's: its caster, the one it struck last (its caster
/// before its first strike), the target of its first strike until it is made, the strikes left,
/// its damages, its level, how long until it leaps on, and where its last bolt ended.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "ChainLightning")]
pub(super) struct Chain {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    #[serde(with = "crate::names::required")]
    pub(super) last: Entity,
    #[serde(with = "crate::names::optional")]
    pub(super) first: Option<Entity>,
    pub(super) left: u32,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    pub(super) leaps: f32,
    /// Where its last bolt ended, its impact at the one it struck last, from which the next leaps
    /// (`0x7CBF00`): none before its first strike, nor in a save that kept none,
    /// where it leaps from that one's neck.
    #[serde(default)]
    pub(super) impact: Option<Vec3>,
}

/// Starts the chain lightning of `caster`, the hero's or a creature's (#2900), at `target`: its
/// first strike as its bolt reaches it ([`chain`]), and its leaps after it, `strikes` in all with
/// the first, of `damages`, on the level `level` (`0x526CAA`).
pub(crate) fn chain_lightning(
    commands: &mut Commands,
    (caster, target): (Entity, Entity),
    strikes: u32,
    damages: [f32; 4],
    level: Level,
) {
    commands.spawn((
        Chain {
            caster,
            last: caster,
            first: Some(target),
            left: strikes,
            damages,
            level,
            leaps: 0.0,
            impact: None,
        },
        DespawnOnExit(AppState::InGame),
    ));
}

/// Strikes each chain lightning's target, its first at once and then, after each wait, the
/// nearest of its caster's foes within its look of the last it struck, the last aside, while
/// strikes are left (`0x526CAA`, `0x5B46CA`): the hero's, the creatures hostile to the hero; a
/// creature's, the creatures hostile to it and the hero where it is hostile to the hero
/// (`0x548F30`, #2900), so that it may come back to the hero from a follower of hers; a
/// creature's whose caster is gone ends. The first strike's bolt (`chain_bolts`) runs from the
/// caster's left hand, each leap's from the last strike's impact where it was made, to the
/// target's neck (`chain_bolts::Ends`), each of its segments' starts tested on the chain's level
/// (`particles::ChainBolt::laid`, `0x636A60`): at the first that may not be passed it ends, laid
/// up to there, with no strike and no leap on (#3158), and so where its line is longer than its
/// segments at most, the first bolt's 19 and a leap's 20, laid.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn chain(
    mut commands: Commands,
    (time, heights): (Res<Time>, Res<crate::terrain::Heights>),
    mut chains: Query<(Entity, &mut Chain)>,
    creatures: Query<
        (Entity, &GlobalTransform, &InTheWay, &ai::Mind, &Health),
        (Without<Body>, Without<Dies>),
    >,
    heroes: Query<(Entity, &GlobalTransform, &Body, &Health)>,
    (minds, places, ends): (
        Query<&ai::Mind>,
        Query<&GlobalTransform>,
        crate::chain_bolts::Ends,
    ),
    mut hits: MessageWriter<fight::Hit>,
) {
    let dt = time.delta_secs();
    for (entity, mut chain) in &mut chains {
        chain.leaps -= dt;
        if chain.leaps > 0.0 {
            continue;
        }
        let first = chain.first.take();
        let Ok(from) = places.get(chain.last).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        // Its leaps end with its segments, which their sector's leaving the 3 × 3 about the hero
        // destroys, of no system flags (799, 872; docs/re/spawning.md, "The sectors' functions").
        let hero_at = heroes.iter().next().map(|(_, at, ..)| at.translation());
        if hero_at
            .is_some_and(|hero| !crate::sectors::brought_in(hero, chain.impact.unwrap_or(from)))
        {
            debug!("spells: {entity}'s chain ends with its sector");
            commands.entity(entity).despawn();
            continue;
        }
        let by_hero = heroes.contains(chain.caster);
        let caster = minds.get(chain.caster).ok();
        if !by_hero && caster.is_none() {
            commands.entity(entity).despawn();
            continue;
        }
        let distance = |at: &GlobalTransform| (at.translation() - from).xz().length();
        let foes = creatures
            .iter()
            .filter(|(target, _, way, mind, health)| {
                *target != chain.last
                    && *target != chain.caster
                    && way.creature
                    && way.level == chain.level
                    && health.current > 0
                    && caster.map_or_else(|| mind.hostile(), |caster| caster.hostile_to(mind))
            })
            .map(|(target, at, ..)| (target, distance(at)));
        let hero = heroes
            .iter()
            .filter(|(hero, _, body, health)| {
                *hero != chain.last
                    && caster.is_some_and(|caster| caster.hostile())
                    && body.level() == chain.level
                    && health.current > 0
            })
            .map(|(hero, at, ..)| (hero, distance(at)));
        let next = match first {
            Some(first) => places.contains(first).then_some(first),
            None => spells::chain_next(chain.left, foes.chain(hero)),
        };
        let Some(target) = next.filter(|_| chain.left > 0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let start = match chain.impact {
            Some(impact) => Some(impact),
            None if chain.last == chain.caster => ends.hand(chain.caster),
            None => ends.aim(chain.last),
        };
        let (Some(start), Some(end)) = (start, ends.aim(target)) else {
            commands.entity(entity).despawn();
            continue;
        };
        let s = crate::iso::MODEL_SCALE;
        let along = (end - start).normalize_or(Vec3::X);
        let most = if chain.last == chain.caster {
            CHAIN_SEGMENTS
        } else {
            CHAIN_LEAP_SEGMENTS
        };
        let laid = ChainBolt::laid((end - start).length() / s, most, |at| {
            let at = start + along * at * s;
            heights.passes(crate::paths::cell_of(at.x, at.z), chain.level)
        });
        crate::chain_bolts::bolt(&mut commands, (start, end), laid);
        if let Some(kept) = laid {
            debug!("spells: the chain lightning to {target} ends at a cell after {kept} segments");
            commands.entity(entity).despawn();
            continue;
        }
        debug!("spells: the chain lightning strikes {target}");
        hits.write(fight::Hit {
            attacker: chain.caster,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some(chain.damages),
            kind: fight::Kind::Plain,
            word: fight::Word::None,
            ward: true,
            object: true,
            weapon: None,
        });
        chain.last = target;
        chain.impact = Some(end);
        chain.left -= 1;
        chain.leaps = spells::CHAIN_LEAPS;
    }
}
