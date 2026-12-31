//! The pursuit of the awake hostile creatures, at each of the world's ticks ([`pursue`]): the
//! walks, strikes, shots, pushes, flights and returns home that the rules' pursuit
//! (`opensacred_rules::minds::Mind::pursue`) decides, a strike's chain ([`chain_goes_on`]) and
//! the dryad's leap, following docs/re/ai.md and docs/re/fight.md.

use super::*;

/// Snapshot of a creature's combat state for [`pursue`] target resolution, hostility checks,
/// and group checks.
#[derive(Clone, Copy)]
struct FoeInfo {
    /// Current world position.
    at: Vec3,
    /// Whether the creature is currently casting a spell.
    casts: bool,
    /// Current non-hero foe target, if fighting another creature.
    foe: Option<Entity>,
    /// Type size used for reach (`0x4DBC60`).
    size: u32,
    /// Combat level.
    level: u32,
    /// Whether it is a follower of the local hero.
    led: bool,
    /// Whether it is currently fighting (AI state 4 or 8).
    fighting: bool,
    /// Building floor level, or `None` on the ground.
    layer: Level,
    /// Side byte (`+0x1F0`).
    side: u8,
    /// `Creature.pak` type id.
    creature: u32,
    /// Whether its sides are turned over by effect 14 (`+0x1F4` bit `0x40000`).
    turned: bool,
    /// Script or fill group number (`+0x249`).
    group: Option<u32>,
    /// Whether its health is above 0 (`0x549080`).
    alive: bool,
}

impl FoeInfo {
    /// Whether `attacker` is hostile to this creature (`0x549000` / `0x548F60`).
    fn hated_by(&self, attacker: &Mind) -> bool {
        minds::hostile(attacker.side, attacker.creature, self.side, self.creature)
            != (attacker.turned || self.turned)
    }

    /// Whether this creature is hostile to `attacker` (`0x4DB8ED`, `0x4DB8A0`).
    fn hates(&self, attacker: &Mind) -> bool {
        minds::hostile(self.side, self.creature, attacker.side, attacker.creature)
            != (attacker.turned || self.turned)
    }
}

/// Each creature that fights the hero keeps the band of its reach, flees wounded and goes home
/// from too far, as the rules decide (`opensacred_rules::minds::Mind::pursue`, `0x4E0300`): it
/// comes on, after the hero as it moves, steps back, flees and goes home at its walk or run, and
/// in the band stands turned to the hero, where it strikes (#280). The second to the fourth of the
/// hero's list of hostiles (`crowd::Nearest`), deciding near the first, walk to their places
/// about the hero for a tick (`0x4E224E`). One that comes on in melee without a straight line of
/// walkable cells to the hero, and without a way to it, goes for the door in its way, or gives
/// up (`opensacred_rules::minds::Mind::blocked`). One with a ranged weapon keeps 300 to 800 from
/// the hero (`0x4DBFC0`, #391): it backs off, comes on, goes round where no straight line leads to
/// the hero, and shoots, standing turned to the hero. As a strike in melee ends, its next chains,
/// or it stands for the tick of the strike's end and that of its decision and acts at the one
/// after, as the rules decide (`Mind::ends_strike`, #466, #4308).
/// One that fights a creature, its foe (#630), fights it so, in melee or at range (#670), steered
/// by the foe alone without places about it; any creature leaves the fight once its target is
/// dead, gone, or no longer hostile to it (`0x4E0A06`, `0x4DC3D3`, `0x4E7B50`, `0x4E8505`;
/// `0x54E6D0(1, 0)`).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub(super) fn pursue(
    mut commands: Commands,
    mut lines: MessageWriter<crate::voices::Speak>,
    mut minds: ResMut<Minds>,
    (heights, dungeons, crowd, groups, lists): (
        Res<Heights>,
        Option<Res<crate::daynight::Dungeons>>,
        Res<Crowd>,
        Option<Res<crate::groups::Sights>>,
        Option<Res<crate::groups::Lists>>,
    ),
    nearest: Res<Nearest>,
    hero: Query<
        (
            Entity,
            &Transform,
            (
                Has<crate::attack::Striking>,
                Has<crate::making::Playing>,
                Option<&crate::talk::Talking>,
            ),
            (
                Option<&crate::attack::Attack>,
                Option<&crate::making::Making>,
            ),
            Option<&crate::hero::Size>,
            Option<&crate::spells::Unseen>,
            Option<&crate::fight::Holding>,
            Has<crate::hero_held::HeroHeld>,
            Option<&crate::fight::Health>,
            &Body,
            Has<crate::knock_down::KnockHeld>,
            Has<crate::fight::Downed>,
        ),
        (Without<crate::npcs::Dies>,),
    >,
    kind: Option<Res<crate::hero::Hero>>,
    mut creatures: Query<
        (
            Entity,
            &mut Transform,
            &InTheWay,
            &mut Mind,
            Option<&Walk>,
            Has<Strikes>,
            Option<&crate::fight::Health>,
            Has<crate::npcs::StrikeEnded>,
            Option<&crate::effects::Effects>,
            (
                Option<&crate::fight::Ranked>,
                Has<crate::creature_casts::Casting>,
                Option<&crate::creature_casts::Summoned>,
                Option<&crate::followers::Follower>,
                Option<&mut crate::npcs::ShotEnded>,
                Option<&crate::bolt_hands::BoltHands>,
                Option<&crate::spider_leaps::Hops>,
            ),
        ),
        (
            With<Layered>,
            Without<Body>,
            Without<crate::npcs::Dies>,
            Without<crate::making::Knocked>,
            Without<crate::backbreaker::Flung>,
            Without<crate::sectors::OffTimer>,
            Without<RecoveringWeapon>,
        ),
    >,
    (real, experience, rules, difficulty, arts, npcs, mut pushes): (
        Res<Time<bevy::time::Real>>,
        Option<Res<crate::fight::Experience>>,
        Option<Res<crate::fight::Rules>>,
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::npcs::Npcs>>,
        MessageWriter<Push>,
    ),
    (clips, scripted, makers, arms, bearers, seats): (
        Query<&crate::npcs::Npc>,
        Query<&crate::npcs::ScriptClip>,
        Query<
            (),
            Or<(
                With<crate::creature_arts::Makes>,
                With<crate::creature_arts::Ordered>,
                With<crate::creature_arts::Volley>,
                With<crate::creature_arts::Leaps>,
            )>,
        >,
        Query<&crate::npcs::Arms>,
        Query<&crate::effects::Effects>,
        Query<&crate::riding::Seat>,
    ),
    (mut hits, mut passes, mut decisions, mut blows): (
        MessageWriter<crate::fight::Hit>,
        MessageWriter<SwoopPassed>,
        MessageWriter<crate::fight::DecidesAtRange>,
        MessageWriter<crate::sfx::Blow>,
    ),
) {
    let Some((
        the_hero,
        hero,
        (hero_strikes, hero_makes, hero_talking),
        (attack, making),
        size,
        unseen,
        holding,
        hero_held,
        hero_health,
        body,
        knock_held,
        downed,
    )) = hero.iter().next()
    else {
        return;
    };
    // The chance in 1,000 at a tick that a creature stands off from the hero held by a knock-back
    // or lying knocked down (#4147, #4373).
    let stands_off = rules.as_deref().map_or(
        opensacred_rules::fight::Rules::default().stands_off(),
        |rules| rules.0.stands_off(),
    );
    // The level the hero stands on, against which a creature in melee strikes it (#3852).
    let hero_layer = body.level();
    let hero_health = hero_health.map(|health| (health.current, health.most));
    let attacking = hero_strikes || attack.and_then(crate::attack::Attack::target).is_some();
    let activity = hero_activity(hero_strikes, attack, making, hero_makes, hero_talking);
    let unseen = unseen_hero(
        kind.as_deref().map(|hero| hero.creature),
        (unseen, holding),
        activity,
    );
    let hero = hero.translation;
    // The creature the hero attacks.
    let attacked = attack.and_then(crate::attack::Attack::target);
    // The creature the hero fights (`0x4EB890`): the one it attacks, or makes an art or a spell
    // at (its AI's states 11 and 6).
    let fought = |creature| {
        attacked == Some(creature) || making.is_some_and(|making| making.target == creature)
    };
    // Where the nearest of the hero's hostiles stands, and its fields for set 52's turned holds
    // (`0x51D840`, docs/re/sets.md, "The holds turned by set 52").
    let turned_nearest = nearest.hostiles.first().and_then(|&first| {
        let (_, transform, way, mind, _, _, health, _, _, (rank, ..)) =
            creatures.get(first).ok()?;
        Some((
            first,
            transform.translation,
            health.is_none_or(|health| health.current > 0),
            mind.level,
            rank.is_some_and(|rank| rank.0 == crate::fight::Rank::Boss),
            way.level,
        ))
    });
    let first = turned_nearest.map(|(_, at, ..)| spot(at));
    // The horse currently ridden by the local hero (`0x42381F`–`0x423846`): hostility tests
    // against a ridden horse take its rider's side.
    let hero_horse = seats
        .get(the_hero)
        .ok()
        .and_then(crate::riding::Seat::ridden);
    // Snapshot of every creature for target lookup, hostility checks, and group checks.
    let foes: std::collections::HashMap<Entity, FoeInfo> = creatures
        .iter()
        .map(
            |(entity, transform, way, mind, _, _, health, _, _, (_, casting, _, follower, ..))| {
                let led = follower.is_some_and(|follower| follower.master == the_hero);
                (
                    entity,
                    FoeInfo {
                        at: transform.translation,
                        casts: casting,
                        foe: mind.foe(),
                        size: mind.size(),
                        level: mind.level,
                        led,
                        fighting: mind.fighting(),
                        layer: way.level,
                        side: mind.side,
                        creature: mind.creature,
                        turned: mind.turned,
                        group: mind.group,
                        alive: health.is_none_or(|h| h.current > 0),
                    },
                )
            },
        )
        .collect();
    let hates_foe = |attacker: &Mind, foe: Entity, info: &FoeInfo| {
        if Some(foe) == hero_horse {
            attacker.hostile()
        } else {
            info.hated_by(attacker)
        }
    };
    // The hero's list of hostiles alive, in its order, of which a magician aids its friends
    // (#1854, `0xAD3CE0`).
    let friends: Vec<Friend> = nearest
        .hostiles
        .iter()
        .filter_map(|&friend| {
            let (_, transform, _, mind, _, _, health, ..) = creatures.get(friend).ok()?;
            let health = health.filter(|health| health.current > 0)?;
            Some(Friend {
                entity: friend,
                at: transform.translation,
                side: mind.side,
                creature: mind.creature,
                health: (health.current, health.most),
                fights: mind.fighting(),
            })
        })
        .collect();
    let hero_size = size.map_or(opensacred_rules::minds::SIZE, |size| size.0);
    // The living creatures that each caster's summons made (#1869).
    let mut summoned: std::collections::HashMap<Entity, u32> = std::collections::HashMap::new();
    for (.., health, _, _, (_, _, by, ..)) in &creatures {
        if let Some(by) = by
            && health.is_some_and(|health| health.current > 0)
        {
            *summoned.entry(by.0).or_default() += 1;
        }
    }
    // The creatures that are a ranged target, at which a creature of the mark 4 takes its special
    // the more (#5545).
    let ranged: std::collections::HashSet<Entity> = creatures
        .iter()
        .filter(|(_, _, _, mind, ..)| ranged_creature(mind))
        .map(|(entity, ..)| entity)
        .collect();
    // The hero's followers, which a magician's cast takes for the hero (#1869).
    let hero_followers: std::collections::HashSet<Entity> = creatures
        .iter()
        .filter(|(.., (_, _, _, follower, ..))| {
            follower.is_some_and(|follower| follower.master == the_hero)
        })
        .map(|(entity, ..)| entity)
        .collect();
    let real_now = real.elapsed_secs_f64();
    let hero_level = experience
        .as_deref()
        .map_or(1, |experience| experience.level);
    // The hornets alive in the hero's list (#2562): each one's type and whether it strikes.
    let hornets: Vec<(Entity, u32, bool)> = nearest
        .hostiles
        .iter()
        .filter_map(|&other| {
            let (_, _, _, mind, _, strikes, health, ..) = creatures.get(other).ok()?;
            let alive = health.is_none_or(|health| health.current > 0);
            (alive && opensacred_rules::casts::HORNETS.contains(&mind.creature)).then_some((
                other,
                mind.creature,
                strikes,
            ))
        })
        .collect();
    // The creatures of a group that strike or make an art, each its group, its size, its place
    // and whether it strikes (#2565, #4666), keyed by entity so `second_striker` walks
    // `groups::Lists` in joining order (`0x4EB8E0`).
    let strikers: std::collections::HashMap<Entity, (u32, u32, Spot, bool)> = creatures
        .iter()
        .filter(|(other, _, _, _, _, strikes, ..)| *strikes || makers.contains(*other))
        .filter_map(|(other, transform, _, mind, _, strikes, ..)| {
            Some((
                other,
                (
                    mind.group?,
                    mind.size(),
                    spot(transform.translation),
                    strikes,
                ),
            ))
        })
        .collect();
    // The Fetzers of the hero's list that fight the hero (#2568).
    let fetzers: Vec<Entity> = nearest
        .hostiles
        .iter()
        .copied()
        .filter(|&other| {
            creatures.get(other).is_ok_and(|(_, _, _, mind, ..)| {
                matches!(mind.creature, 202 | 344) && mind.fighting() && mind.foe().is_none()
            })
        })
        .collect();
    // Creature type ids for resolving a mounted attacker's mount type (`mount_facing`).
    let mount_types: std::collections::HashMap<Entity, u32> = creatures
        .iter()
        .map(|(entity, _, _, mind, ..)| (entity, mind.creature))
        .collect();
    // The hero's hostiles of the marks 8 and `0x200` themselves that fight hand to hand (the AI's
    // state 4: fighting with no ranged weapon), which a caster's deadline and its holds' roll
    // count (`0x4D4670`, #2944).
    let hand_to_hand = u32::try_from(
        nearest
            .hostiles
            .iter()
            .filter(|&&other| {
                creatures.get(other).is_ok_and(|(_, _, _, mind, ..)| {
                    matches!(mind.mark(), 8 | 0x200) && mind.fighting() && !mind.ranged
                })
            })
            .count(),
    )
    .unwrap_or(u32::MAX);
    // The hero of set 58's six pieces, who strikes down a creature that would flee it (#2547).
    let strikes_fleeing = holding.is_some_and(|holding| holding.0.sets.strikes_fleeing());
    let difficulty = difficulty.map_or_else(Default::default, |difficulty| difficulty.0);
    for (
        entity,
        mut transform,
        way,
        mut mind,
        walk,
        striking,
        health,
        ended,
        effects,
        (rank, casting, _, follower, shot_ended, hands, hops),
    ) in &mut creatures
    {
        mind.begins_update(walk.is_some());
        // A spider in its leap decides nothing until it strikes (`spider_leaps`).
        if hops.is_some_and(crate::spider_leaps::Hops::waits) {
            continue;
        }
        // Its own timer's or the hero's look's wake at its thought of this tick, as it stood
        // dormant after its shot, which a wake while the shot still plays loses.
        let woken = mind.woken_after_shot();
        if ended {
            let floor = heights.floor_number(way.level);
            let straight_to = |to: Vec3| {
                paths::straight(transform.translation.xz(), to.xz(), |cell| {
                    line_passes(&heights, floor, cell, |cell, at| {
                        heights.walkable_on(cell, at)
                    })
                })
            };
            // `0x4DB8A0` tests alive, target hostility (`0x4DB8ED`), and straight walkable way
            // (`0x4DB946`), or else any living hostile member of the target's group (`+0x249`,
            // `0x4DBA7C`); `0x4E7B50` also requires attacker hostility.
            let straight_way = match mind.foe() {
                Some(foe) => foes.get(&foe).is_some_and(|info| {
                    hates_foe(&mind, foe, info)
                        && ((info.alive && info.hates(&mind) && straight_to(info.at))
                            || info
                                .group
                                .zip(lists.as_deref())
                                .is_some_and(|(group, lists)| {
                                    lists.members(group).iter().any(|&member| {
                                        member != entity
                                            && foes.get(&member).is_some_and(|mate| {
                                                mate.alive
                                                    && mate.hates(&mind)
                                                    && straight_to(mate.at)
                                            })
                                    })
                                }))
                }),
                None => !unseen && mind.hostile() && straight_to(hero),
            };
            if mind.ends_strike(straight_way, &mut minds.rng) {
                mind.chains = true;
            }
            commands.entity(entity).remove::<crate::npcs::StrikeEnded>();
        }
        if !mind.fighting() {
            if shot_ended.is_some() {
                commands.entity(entity).remove::<crate::npcs::ShotEnded>();
            }
            continue;
        }
        // Its target: its foe, a creature, or the hero. A target dead, gone, or no longer hostile
        // stops the creature out of its fight (`0x4E0A06`, `0x4DC3D3`, `0x4E8505`;
        // `0x54E6D0(1, 0)`), clearing walk, strike, and post-shot wait.
        let foe = mind.foe();
        let (target, aimed, target_makes, listed, targeted, target_size, target_level) = match foe {
            Some(foe) => match foes.get(&foe) {
                Some(info) if info.alive && hates_foe(&mind, foe, info) => (
                    info.at,
                    foe,
                    info.casts,
                    None,
                    info.foe == Some(entity),
                    info.size,
                    info.layer,
                ),
                Some(info) if info.alive => {
                    debug!("ai: {entity} leaves its fight with {foe}, no longer hostile");
                    mind.stop();
                    commands
                        .entity(entity)
                        .remove::<(Walk, Strikes, crate::npcs::ShotEnded)>();
                    continue;
                }
                _ => {
                    debug!("ai: {entity} leaves its fight with {foe}, dead or gone");
                    mind.stop();
                    commands
                        .entity(entity)
                        .remove::<(Walk, Strikes, crate::npcs::ShotEnded)>();
                    continue;
                }
            },
            None => {
                if !mind.hostile() {
                    debug!("ai: {entity} leaves its fight with the hero, no longer hostile");
                    mind.stop();
                    commands
                        .entity(entity)
                        .remove::<(Walk, Strikes, crate::npcs::ShotEnded)>();
                    continue;
                }
                (
                    hero,
                    the_hero,
                    hero_makes,
                    nearest
                        .hostiles
                        .iter()
                        .position(|&hostile| hostile == entity)
                        .zip(first),
                    fought(entity),
                    hero_size,
                    hero_layer,
                )
            }
        };
        // After its shot it stands dormant until its own timer or the hero's look through its
        // gate wakes it at a later tick (`Mind::think`), its idle handler takes it up in the
        // wake's own tick, and its decisions shoot again a tick later, two for one with no ranged
        // weapon in hand, which goes through the melee state first (`0x542B20`, `0x547070`,
        // `0x4E0300`, `0x4DBFC0`; docs/re/fight.md, "At range: the AI's state 8"; seen 0.20 to
        // 0.45 s and 0.30 to 0.67 s from a shot's end to the next, #3312, and tick by tick, #3572).
        if let Some(mut wait) = shot_ended {
            // By its hands, not by its fight at range, which the ice druid's bolts' effects give it
            // (#3571); its group's alarm that carries no target wakes it as the look does
            // (`ai::raise_alarms`, #4370), and a fidget loses each wake.
            let fidgets = scripted.contains(entity);
            let wakes = minds::ShotWakes {
                woken,
                held: mind.foe().is_none() && (knock_held || downed),
                rides: mind.rides,
                roused: wait.roused,
                fidgets,
            };
            if fidgets && wait.roused {
                wait.roused = false;
            }
            let holds_ranged = arms.get(entity).is_ok_and(crate::npcs::Arms::ranged);
            let step = minds::after_shot(wait.woken, wakes, holds_ranged);
            if wait.woken != step.woken {
                wait.woken = step.woken;
            }
            if step.searches {
                commands.entity(entity).insert(crate::npcs::SearchesWay);
            }
            if !step.decides {
                continue;
            }
            commands.entity(entity).remove::<crate::npcs::ShotEnded>();
        }
        // A parry plays to its end before its creature decides again (the action 0's sub-state
        // `0x65`, #2487).
        // So an art it makes (#2564).
        if scripted
            .get(entity)
            .is_ok_and(crate::npcs::ScriptClip::parries)
            || makers.contains(entity)
        {
            continue;
        }
        let here = transform.translation;
        // Confused (the effect 13) it strikes none, its melee stopped at each decision
        // (`0x4E0509`, `0x4E05C5`, #3976); an unseen hero it leaves alone (`0x4E0A18`).
        let confused =
            effects.is_some_and(|effects| effects.holds(opensacred_rules::arts::DOMINATED));
        if confused || (foe.is_none() && unseen) {
            continue;
        }
        // Gone into its fight at this tick or the ones before, it stands until its fight's first
        // decision acts, a walk it began before going on until its melee decides (`0x542B20`,
        // `0x4E0300`, #4289, #4300); so after a strike that did not chain, after its switch
        // from a bow and after a walk its melee let run on ended, until its melee's next
        // decision acts (`0x4E09D7`, #4308, #4361).
        mind.walk_goes_on(walk.is_some());
        match mind.takes_up() {
            TakeUp::Acts => {}
            TakeUp::Waits => continue,
            TakeUp::Decides => {
                commands.entity(entity).remove::<Walk>();
                continue;
            }
        }
        // A walk begun outside the fight (an idle step, a walk home) it ends as it fights in melee:
        // the original's sub-state 1 points its move at the target at once (`0x4E2066`–`0x4E20FA`,
        // #2489); the fight's own walks run on (#387). At range it walks on until its fight's
        // move takes it over or waits for its end, or its shot cuts it (`0x4DC5FC`, #4306).
        let walk = match walk {
            Some(walk) if walk.is_idle() && mind.fighting() && !mind.ranged => {
                commands.entity(entity).remove::<Walk>();
                None
            }
            walk => walk,
        };
        let dungeon = dungeons
            .as_deref()
            .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
        let mut sight = Pursuit {
            here: spot(here),
            hero: spot(target),
            walk: walk.map(|walk| Walking {
                target: spot(walk.target()),
                next: spot(walk.next_point()),
                comes_on: walk.comes_on(),
                runs: walk.runs(),
            }),
            striking,
            health: health.map(|health| (health.current, health.most)),
            target_makes,
            listed,
            targeted,
            hero_size: target_size,
            // On the ground outside a dungeon, where a non-ghost creature with slot 179 takes wing
            // on a wounded flight or a dodge (`0x4E1336`, `0x4E0E83`).
            outdoors: way.level.is_none() && !dungeon,
            fly_slot: clips.get(entity).is_ok_and(crate::npcs::Npc::has_fly_slot),
            ghost: npcs.as_deref().is_some_and(|npcs| {
                npcs.table_flags(mind.creature) & opensacred_rules::undead::GHOST_FLAG != 0
            }),
            ground: way.level.is_none(),
            // Its level on bronze's scale against the hero's (`0x4E1061`).
            strikes_down: strikes_fleeing
                && aimed == the_hero
                && rules.as_deref().is_some_and(|rules| {
                    minds::struck_down(hero_level, difficulty, rules.on_bronze(mind.level))
                }),
            levels_meet: target_level == way.level,
            way: false,
            // The hero held, by a knock-back or lying knocked down (`+0x200` bit `0x40000`,
            // #4147, #4373).
            held: (foe.is_none() && (knock_held || downed)).then_some(stands_off),
            hired: follower.is_some(),
            boss: rank.is_some_and(|rank| rank.0 == crate::fight::Rank::Boss),
            target_level: foe
                .and_then(|foe| foes.get(&foe))
                .map_or(hero_level, |info| info.level),
            time: effects.map_or(1.0, |effects| {
                opensacred_rules::fight::time_factor(&effects.list())
            }),
        };
        // The hero itself, which a magician casts at in place of its follower (#1869).
        let heros_place = hero;
        let hero = target;
        // A straight line of walkable cells to its target, asked again below (`0x4FCC80`), and a
        // line of sight, the test with the flyer's flag, over the water and the fences: the fight
        // at range's (`0x4DC89C`) and the brain-footers' stare's (`0x4D9D7C`; #3358).
        // Each on its floor of the building at each cell (#3852).
        let floor = heights.floor_number(way.level);
        let clear = || {
            // Own-id `0x4FCC80` for NPCs (`id > 16`) skips creatures while still stopping at
            // unpatched category-4 objects (`0x4F7E10`, `0x4F823D`–`0x4F824D`).
            paths::straight(here.xz(), hero.xz(), |cell| {
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.walkable_on(cell, at) && !crowd.stops_object(cell, at)
                })
            })
        };
        let sighted = || {
            paths::straight(here.xz(), hero.xz(), |cell| {
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.flown_onto(cell, at, dungeon)
                })
            })
        };
        // And a walk's line that the creatures on it stop but its target (`0x4FCC80` with the
        // target's id): the melee's beyond its band (`0x4E4887`) and the big demon's standing
        // cast (`0x4D5E0B`; #3360).
        let walked = || {
            paths::straight(here.xz(), hero.xz(), |cell| {
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.walkable_on(cell, at)
                        && !crowd.stops_but(cell, at, (entity, false), aimed)
                })
            })
        };
        // The type 56's straight way at its target, which its dash's decision asks (`0x4D5B20`,
        // `0x4FCC80` with own id and flag 0: terrain/triggers only, skipping creatures, #4133).
        sight.way = mind.creature == minds::DASHER
            && {
                let d = (hero - here).xz().length().round();
                d > minds::DASH_FROM && d < minds::DASH_TO
            }
            && clear();
        let stares = opensacred_rules::casts::stare(mind.creature).is_some();
        let demon = opensacred_rules::casts::big_demon(mind.creature);
        // A magician's friends (#1854), the one its aid would heal and the one it would shield.
        let near = friends_of(&friends, (entity, &mind), here);
        let wounded_friend = aided(opensacred_rules::casts::HEAL, &near);
        let fighting_friend = aided(opensacred_rules::casts::FIRE_SKIN, &near);
        // A caster's decision first (#1852), while it casts none; the casts the game follows.
        // A boss's or a champion's keep-back too, whatever its mark (#2563), and the goblins' run
        // round their group's striker (#4666).
        let elite = rank.is_some_and(|rank| rank.0 != crate::fight::Rank::Common);
        let special = crate::creature_casts::casts(mind.creature)
            || elite
            || mind.mark() == opensacred_rules::casts::GOBLINS_MARK;
        // Its melee's decision dodges and flees before the specials are asked.
        let first = if casting {
            None
        } else {
            mind.decides_first(&sight, &mut minds.rng)
        };
        let cast = (!casting && special && first.is_none()).then(|| {
            let now = minds.specials_clock(real_now);
            let (striker, group_non_striker) = mind.group.map_or((None, false), |group| {
                goblin_group(entity, group, lists.as_deref(), &strikers)
            });
            let sight_of_cast = opensacred_rules::minds::CastSight {
                now,
                at_hero: foe.is_none(),
                target_level: foe
                    .and_then(|foe| foes.get(&foe))
                    .map_or(hero_level, |info| info.level),
                held: hero_held,
                // The hero of set 52's six pieces, whose holds may be turned (#3437).
                uncaged: foe.is_none()
                    && holding.is_some_and(|holding| holding.0.sets.turns_holds()),
                // Its target with a bow or a crossbow in a hand (`0x54A2A0`), or the Mage (the
                // type 3), by which a creature of the mark 4 takes its special the more (#3263):
                // the hero by what he holds and his class, a creature fought by its own (#5545).
                ranged_target: foe.map_or(
                    holding.is_some_and(|holding| holding.0.ranged)
                        || kind.as_deref().is_some_and(|hero| hero.creature == MAGE),
                    |foe| ranged.contains(&foe),
                ),
                elite: rank.is_some_and(|rank| rank.0 != crate::fight::Rank::Common),
                hostiles: hand_to_hand,
                crowded: nearest.hostiles.len() > 1,
                nearest: nearest.hostiles.first() == Some(&entity),
                scripted: u16::from(mind.spell),
                hero_low: mind.creature == opensacred_rules::casts::SHARIFA
                    && hero_health.is_some_and(|(current, most)| {
                        opensacred_rules::casts::hero_low(current, most)
                    }),
                followers: summoned.get(&entity).copied().unwrap_or(0),
                friends: (wounded_friend.is_some(), fighting_friend.is_some()),
                id: stand_in_id(mind.home),
                hornets: {
                    let others = || {
                        hornets.iter().filter(|&&(other, creature, _)| {
                            other != entity && creature == opensacred_rules::casts::HORNET
                        })
                    };
                    (
                        u32::try_from(others().count()).unwrap_or(u32::MAX),
                        others().any(|&(.., strikes)| strikes),
                    )
                },
                hornet_lives: hornets.iter().any(|&(other, ..)| other != entity),
                listed: u32::try_from(nearest.hostiles.len()).unwrap_or(u32::MAX),
                difficulty,
                fetzer: fetzers.iter().any(|&other| other != entity),
                // Whether its right hand holds an item, a minimummy's dagger (#2575).
                armed: arms.get(entity).is_ok_and(|arms| arms.right().is_some()),
                // A dryad of `0x20E` near its target, the point it may leap to (#2566).
                leap: dryads_leap(
                    (entity, &mind),
                    (aimed, here, target, target_size),
                    (way.level, &heights, &crowd, dungeon),
                    &mut minds.rng,
                ),
                group_strike: mind.group.and_then(|group| {
                    second_striker(entity, group, lists.as_deref(), &strikers, false)
                        .map(|(_, size)| size)
                }),
                striker,
                group_non_striker,
                // A brain-footer's strength by its level on bronze's scale against the
                // hero's (#2567).
                stare: opensacred_rules::casts::stare(mind.creature)
                    .and(rules.as_deref())
                    .and_then(|rules| {
                        opensacred_rules::casts::stare_strength(
                            rules.on_bronze(mind.level),
                            hero_level,
                            rules.weighing_terms(),
                        )
                    }),
                group: groups
                    .as_deref()
                    .map(|groups| groups.of(entity))
                    .unwrap_or_default(),
                // Its foe a follower of the hero; its target fighting nothing (`0x4EB890`).
                target_led: foe
                    .and_then(|foe| foes.get(&foe))
                    .is_some_and(|info| info.led),
                target_idle: foe.map_or(attacked.is_none() && making.is_none(), |foe| {
                    foes.get(&foe).is_some_and(|info| !info.fighting)
                }),
            };
            let line = || {
                if stares {
                    sighted()
                } else if demon {
                    walked()
                } else {
                    clear()
                }
            };
            mind.cast(&sight, &sight_of_cast, line, &mut minds.rng)
        });
        // A minimummy's blink to a point it may not stand on, and a larva's hiding with nowhere
        // to hide, answer as no special does, so that its melee decides on (`0x4D5F37`;
        // docs/re/ai.md, "The other marks", "The hornets and the larvae").
        let mut hidden = None;
        let cast = cast.map(|order| {
            order.filter(|order| match *order {
                Pursues::BlinksTo(to) => {
                    let at = point(to, here.y);
                    heights.standing(at.x, at.z, way.level).is_some()
                }
                Pursues::Hides { from } => {
                    hidden = hiding_place(
                        (entity, here, way.level),
                        (aimed, hero),
                        from,
                        (&heights, &crowd),
                    );
                    hidden.is_some()
                }
                _ => true,
            })
        });
        if casting {
            continue;
        }
        // Fighting the hero or one the hero leads, a player's or one a player controls
        // (`0x4E4023`), far from home in another sector, it may go home (the leash, #2489,
        // #4377), weighing its target's level.
        let home_elsewhere = sector_of(point(mind.home, here.y)) != sector_of(here);
        let led = match foe {
            Some(foe) => foes
                .get(&foe)
                .and_then(|info| info.led.then_some(info.level)),
            None => Some(hero_level),
        };
        let leashed = first.is_none()
            && !striking
            && led.is_some_and(|level| {
                mind.leash(
                    spot(here),
                    ((target - here).xz().length(), level),
                    (home_elsewhere, follower.is_none()),
                    sight.health,
                )
            });
        let was_flying = mind.flying;
        let pursued = if first.is_some() {
            first
        } else if leashed {
            Some(Pursues::GoesBack)
        } else if let Some(order) = cast.flatten() {
            mind.decides_special();
            Some(order)
        } else {
            mind.pursue(&sight, sighted, &mut minds.rng)
        };
        if !chain_goes_on(pursued.as_ref()) {
            mind.chains = false;
        }
        // A boss's or a champion's decision at range, by which one still unfought takes the
        // hero's level (`npcs::first_fight`).
        if mind.decided_at_range()
            && rank.is_some_and(|rank| {
                matches!(
                    rank.0,
                    crate::fight::Rank::Boss | crate::fight::Rank::Champion
                )
            })
        {
            decisions.write(crate::fight::DecidesAtRange {
                creature: entity,
                hero: the_hero,
            });
        }
        let Some(pursues) = pursued else {
            continue;
        };
        // A magician's aid is cast as its other spells are, on the friend that the aid finds (#5541).
        let (pursues, aids) = match pursues {
            Pursues::Aids { spell } => (Pursues::Casts { spell, variant: 0 }, true),
            pursues => (pursues, false),
        };
        if !mind.fighting() {
            mind.foe = None;
        }
        // Of the heroes' class, coming on nearer than its band, it strikes at once and sends its
        // target an order to walk back to the band's lower bound ([`take_pushes`], #4156).
        if let Pursues::Pushes { to, .. } = pursues {
            debug!(
                "ai: {entity} walks into {aimed} and pushes it to {:.0},{:.0}",
                to.x, to.y
            );
            pushes.write(Push {
                creature: aimed,
                to: point(to, target.y),
            });
        }
        match pursues {
            Pursues::GivesUp => {
                let d = (hero - here).xz().length();
                debug!("ai: {entity} {:?} at {d:.0}", Why::GivesUp);
                if striking {
                    commands.entity(entity).remove::<Strikes>();
                }
            }
            Pursues::Idles => {
                // Stopped (`0x54E6D0(1, 0)`), its idle action at its next thought.
                debug!("ai: {entity} stops, its target fighting another, and idles");
                commands.entity(entity).remove::<Walk>();
            }
            Pursues::StruckDown => {
                // It stops what it does (`0x54E6D0(1, 0)`) and takes the hero's sure strike, the
                // event 5 that it sends itself from the hero (`0x4E1157`).
                debug!("ai: {entity} would flee, struck down by the hero's set 58");
                commands.entity(entity).remove::<(Walk, Strikes)>();
                blows.write(crate::sfx::Blow::Swing {
                    striker: the_hero,
                    air: None,
                });
                hits.write(crate::fight::Hit {
                    attacker: the_hero,
                    target: entity,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: Some(minds::STRUCK_DOWN),
                    kind: crate::fight::Kind::StruckDown,
                    word: crate::fight::Word::StruckDown,
                    ward: false,
                    object: false,
                    weapon: None,
                });
            }
            Pursues::Flees(to) => {
                debug!("ai: {entity} {:?} the hero", Why::Flees);
                // A crow that took off flies its flight (`0x4E1336`, #2291); a wounded flight
                // triggered in mid-strike cuts the strike into a walk (`0x4E1180`, #5909).
                let walk = if mind.flying {
                    Walk::fly(point(to, here.y), way.level, mind.fly)
                } else {
                    Walk::run(point(to, here.y), way.level, mind.run)
                };
                commands.entity(entity).remove::<Strikes>().insert(walk);
            }
            Pursues::Dodges { to, runs } => {
                debug!("ai: {entity} dodges its target, to {:.0},{:.0}", to.x, to.y);
                // A crow that took off flies its dodge (`0x4E0E83`).
                let to = point(to, here.y);
                let walk = if mind.flying {
                    Walk::fly(to, way.level, mind.fly)
                } else if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                };
                commands.entity(entity).insert(walk);
            }
            Pursues::ComesOn { runs, within } => {
                // In melee without a straight line: a way to the hero, or it gives up
                // (`0x4E48F1`, `0x4E4940`). Standing in action 0 leaves `+0x152` 1, bypassing
                // `0x4F7750`'s own-cell `0x4EBCA0` check (docs/re/movement.md, "Searching again
                // (`0x4F4770`)").
                if !mind.ranged && !walked() {
                    let radius = opensacred_rules::ways::radius(mind.creature);
                    let hero_follower = follower.is_some_and(|f| f.master == the_hero);
                    let gate = WayGate {
                        exempt_start: true,
                        hero_follower,
                        flags: mind.flags,
                    };
                    let probe_crowd = (!mind.flying).then_some((&*crowd, entity));
                    let reaches = |to: Spot| {
                        way_onto_gated(
                            here,
                            way.level,
                            (to, None),
                            radius,
                            gate,
                            &heights,
                            probe_crowd,
                        )
                    };
                    match mind.blocked(spot(hero), sight.walk.is_none(), reaches) {
                        Blocked::ComesOn => {}
                        Blocked::GivesUp => {
                            let (from, to) = (
                                paths::cell_of(here.x, here.z),
                                paths::cell_of(hero.x, hero.z),
                            );
                            debug!(
                                "ai: {entity} {:?}, no way from {from:?} on {:?} to the hero at \
                                 {to:?}",
                                Why::GivesUp,
                                way.level
                            );
                            continue;
                        }
                    }
                }
                commands
                    .entity(entity)
                    .insert(come_on(&mind, aimed, hero, way, runs, within));
            }
            Pursues::TakesPlace { to, runs, within } => {
                debug!(
                    "ai: {entity} takes its place about the hero at {:.0},{:.0}, running {runs}",
                    to.x, to.y
                );
                let to = point(to, here.y);
                let walk = if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                };
                commands.entity(entity).insert(walk.within(within));
            }
            Pursues::Charges { to, again } => {
                debug!("ai: {entity} charges the hero, again {again}");
                commands
                    .entity(entity)
                    .insert(Walk::run(point(to, here.y), way.level, mind.run).within(0.0));
                // Again, with the effect 24 on its horse for 10 s: its floops, its trample
                // striking nothing, no player riding (`0x4E33D5`).
                if again {
                    commands.queue(move |world: &mut World| {
                        crate::trample::charge(world, entity);
                    });
                }
            }
            Pursues::Passes { to } => {
                debug!("ai: {entity} strikes the hero in passing");
                // A plain strike with no clip, and the 842's sparks at its target, their light
                // there (`0x4E2FE6`–`0x4E308D`, [`PASS_SPARKS`]).
                commands.queue(move |world: &mut World| {
                    world.write_message(crate::sfx::Blow::Swing {
                        striker: entity,
                        air: None,
                    });
                    world.write_message(crate::fight::Hit {
                        attacker: entity,
                        target: aimed,
                        share: 1.0,
                        ranged: false,
                        art: None,
                        fixed: None,
                        kind: crate::fight::Kind::Plain,
                        word: crate::fight::Word::None,
                        ward: false,
                        object: false,
                        weapon: None,
                    });
                    world.write_message(crate::hit_sparks::Spark::at_struck(PASS_SPARKS, aimed));
                });
                commands
                    .entity(entity)
                    .insert(Walk::run(point(to, here.y), way.level, mind.run));
            }
            Pursues::Swoops { to, strikes } => {
                debug!(
                    "ai: {entity} swoops to {:.0},{:.0} from {:.0},{:.0}, {:.0} from {aimed},                      moving {}",
                    to.x,
                    to.y,
                    here.x,
                    here.z,
                    (hero - here).xz().length(),
                    walk.is_some()
                );
                // Its pass strikes its target once with no clip as it flies on beyond it
                // (`0x4EA3F0` at the sub-state 7, #3589); its flight at the gait 2, aloft.
                if strikes {
                    debug!("ai: {entity} swoops through {aimed}");
                    passes.write(SwoopPassed {
                        flyer: entity,
                        target: aimed,
                    });
                    // The 842's sparks at its target after each pass's strike, whatever the
                    // terror, their light there (`0x4E28A4`–`0x4E2948`, [`PASS_SPARKS`], #4104).
                    commands.queue(move |world: &mut World| {
                        world
                            .write_message(crate::hit_sparks::Spark::at_struck(PASS_SPARKS, aimed));
                    });
                    blows.write(crate::sfx::Blow::Swing {
                        striker: entity,
                        air: None,
                    });
                    hits.write(crate::fight::Hit {
                        attacker: entity,
                        target: aimed,
                        share: 1.0,
                        ranged: false,
                        art: None,
                        fixed: None,
                        kind: crate::fight::Kind::Plain,
                        word: crate::fight::Word::None,
                        ward: false,
                        object: false,
                        weapon: None,
                    });
                }
                commands
                    .entity(entity)
                    .remove::<Strikes>()
                    .insert(Walk::fly(point(to, here.y), way.level, mind.fly));
            }
            Pursues::RidesAway { to } => {
                commands
                    .entity(entity)
                    .insert(Walk::run(point(to, here.y), way.level, mind.run));
            }
            // At a run as it comes on (`Mind::steps_back_runs`, #2489, #4421).
            Pursues::StepsBack(to) => {
                let to = point(to, here.y);
                // A step back to where it stands, the mirror of the hero's own point as it moves
                // (`0x4E4677`), ends at once: it stands, and strikes as it decides next (#2513).
                if (to - here).xz().length() < crate::hero::ARRIVED {
                    debug!("ai: {entity} stands on the hero's point and steps nowhere");
                    commands.entity(entity).remove::<Walk>();
                } else {
                    // Backwards, facing the hero (#3948). A mirrored step-back (`walk.is_some()`,
                    // `0x4E4677`–`0x4E46BB`) preserves the prior walk's mode 15 tracked target
                    // and stop distance (`0x598915`); a fresh `step_off` (`walk.is_none()`)
                    // keeps no distance stop.
                    let mut next = if mind.steps_back_runs(&mut minds.rng) {
                        Walk::run(to, way.level, mind.run)
                    } else {
                        Walk::to(to, way.level, mind.speed)
                    }
                    .backwards();
                    if let Some((tracked, within)) =
                        walk.and_then(|prior| prior.tracks().map(|e| (e, prior.within_distance())))
                    {
                        next = next.within(within).tracking(tracked);
                    }
                    commands.entity(entity).insert(next);
                }
            }
            // Steered by the step's counters, at its gait, its walk stopping near the point
            // (#4401).
            Pursues::Steers {
                to,
                runs,
                backwards,
            } => {
                debug!(
                    "ai: {entity} is steered to {:.0},{:.0}, {:.0} from {aimed}",
                    to.x,
                    to.y,
                    (hero - here).xz().length()
                );
                let to = point(to, here.y);
                let walk = if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                }
                .within(minds::STEERED_WITHIN);
                commands
                    .entity(entity)
                    .insert(if backwards { walk.backwards() } else { walk });
            }
            Pursues::GoesBack => {
                debug!("ai: {entity} {:?} from the fight", Why::GoesBack);
                let home = point(mind.home, here.y);
                commands
                    .entity(entity)
                    .insert(Walk::to(home, way.level, mind.speed));
            }
            // In the band, turned to the hero (or by `mount_facing` while mounted, `0x4E50CC`),
            // it strikes, its walk to its place ended.
            Pursues::Strikes(starts) | Pursues::Pushes { starts, .. } => {
                let ridden = seats.get(entity).ok().and_then(crate::riding::Seat::ridden);
                let mounted = ridden.is_some() || mind.rides;
                transform.rotation = if mounted {
                    let mount = ridden
                        .and_then(|horse| {
                            mount_types.get(&horse).copied().or_else(|| {
                                arms.get(horse).ok().map(crate::npcs::Arms::creature_id)
                            })
                        })
                        .unwrap_or(0);
                    crate::riding::mount_facing(
                        hero - here,
                        opensacred_rules::horses::MountTurn::Strike,
                        (mind.creature, mount),
                    )
                    .unwrap_or_else(|| crate::hero::facing(hero - here))
                } else {
                    crate::hero::facing(hero - here)
                };
                if starts {
                    let chains = std::mem::take(&mut mind.chains);
                    // A parry (`opensacred_rules::minds::parry`, #2487), at a target that fights
                    // (the hero attacking, a creature fighting) along its walk's line: it plays
                    // its defending clip once in place of the strike, neither striking nor
                    // speaking.
                    let target_fights = match foe {
                        Some(foe) => foes.get(&foe).is_some_and(|info| info.fighting),
                        None => attacking,
                    };
                    if let Some(slot) = opensacred_rules::minds::parry(
                        chains,
                        target_fights,
                        walked,
                        || minds.rng.below(4),
                        parry_slot(clips.get(entity).ok(), mind.creature, mounted, was_flying),
                    ) {
                        // `0x4E4F85` returns before `0x4E4FE8` clears flight, keeping a flying
                        // creature aloft when parry triggers.
                        if was_flying {
                            mind.flying = true;
                            mind.descends = false;
                        }
                        debug!("ai: {entity} parries {aimed} by its slot {slot}");
                        commands
                            .entity(entity)
                            .remove::<Walk>()
                            .insert(crate::npcs::ScriptClip::parry(slot));
                        continue;
                    }
                    // A strike that does not chain speaks (`0x4E52D1`, #711).
                    if !chains {
                        lines.write(crate::voices::Speak {
                            speaker: entity,
                            group: crate::voices::ATTACK,
                        });
                    }
                    commands
                        .entity(entity)
                        .remove::<Walk>()
                        .insert(Strikes::at(aimed, 0).opening(!chains));
                }
            }
            // Its strike refused by the attack's start, nearer than its band (#4582): turned to
            // its target, it parries where the parry takes it, else stands, its walk ended, and
            // decides again at its next update; it does not speak.
            Pursues::Refused => {
                let ridden = seats.get(entity).ok().and_then(crate::riding::Seat::ridden);
                let mounted = ridden.is_some() || mind.rides;
                transform.rotation = if mounted {
                    let mount = ridden
                        .and_then(|horse| {
                            mount_types.get(&horse).copied().or_else(|| {
                                arms.get(horse).ok().map(crate::npcs::Arms::creature_id)
                            })
                        })
                        .unwrap_or(0);
                    crate::riding::mount_facing(
                        hero - here,
                        opensacred_rules::horses::MountTurn::Strike,
                        (mind.creature, mount),
                    )
                    .unwrap_or_else(|| crate::hero::facing(hero - here))
                } else {
                    crate::hero::facing(hero - here)
                };
                let chains = std::mem::take(&mut mind.chains);
                let target_fights = match foe {
                    Some(foe) => foes.get(&foe).is_some_and(|info| info.fighting),
                    None => attacking,
                };
                if let Some(slot) = opensacred_rules::minds::parry(
                    chains,
                    target_fights,
                    walked,
                    || minds.rng.below(4),
                    parry_slot(clips.get(entity).ok(), mind.creature, mounted, was_flying),
                ) {
                    if was_flying {
                        mind.flying = true;
                        mind.descends = false;
                    }
                    debug!("ai: {entity} parries {aimed} by its slot {slot}");
                    commands
                        .entity(entity)
                        .remove::<Walk>()
                        .insert(crate::npcs::ScriptClip::parry(slot));
                    continue;
                }
                debug!("ai: {entity}'s strike at {aimed} is refused, nearer than its band");
                commands.entity(entity).remove::<Walk>();
            }
            Pursues::BacksOff {
                to,
                runs,
                backwards,
            } => {
                let d = (hero - here).xz().length();
                debug!(
                    "ai: {entity} backs off from the hero at {d:.0}, running {runs}, backwards                      {backwards}"
                );
                let to = point(to, here.y);
                let walk = if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                };
                commands
                    .entity(entity)
                    .insert(if backwards { walk.backwards() } else { walk });
            }
            Pursues::GoesRound { to, runs, within } => {
                debug!("ai: {entity} goes round the hero, no straight line to it");
                let to = point(to, here.y);
                let walk = if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                };
                commands.entity(entity).insert(walk.within(within));
            }
            // It stops where it stands, turns to the hero (or by `mount_facing` while mounted,
            // `0x4DCF82`), and shoots.
            Pursues::Shoots { chain } => {
                let d = (hero - here).xz().length();
                debug!("ai: {entity} shoots at {aimed} from {d:.0}, its chain {chain:.1}");
                let ridden = seats.get(entity).ok().and_then(crate::riding::Seat::ridden);
                transform.rotation = if ridden.is_some() || mind.rides {
                    let mount = ridden
                        .and_then(|horse| {
                            mount_types.get(&horse).copied().or_else(|| {
                                arms.get(horse).ok().map(crate::npcs::Arms::creature_id)
                            })
                        })
                        .unwrap_or(0);
                    crate::riding::mount_facing(
                        hero - here,
                        opensacred_rules::horses::MountTurn::Shot,
                        (mind.creature, mount),
                    )
                    .unwrap_or_else(|| crate::hero::facing(hero - here))
                } else {
                    crate::hero::facing(hero - here)
                };
                // Its bolts under the Seraphim's effect 16, else 17, in place of its arrow
                // (`0x4DCB80`, #2899): the clip the effect 16's where it holds it, the bolts the
                // effect 17's where it holds it, else the effect 16's while its staff is in its
                // hand, else none (`0x4DCD70`, `0x4DD92F`, `0x4DE38C`; #3030).
                let holds = |effect| effects.is_some_and(|effects| effects.holds(effect));
                let (bfg, railgun) = (
                    holds(opensacred_rules::arts::BFG),
                    holds(opensacred_rules::arts::RAILGUN),
                );
                let bolt = opensacred_rules::arts::Bolt::of(bfg, railgun, None);
                let staff = hands.is_some_and(|hands| hands.staff);
                let fires = opensacred_rules::arts::Bolt::fired(bfg, railgun, staff);
                // Its start writes its arrows' or bolts' count into its dodge's word
                // (`0x4DD097`–`0x4DD367`).
                mind.counts(fires.map_or(1, opensacred_rules::arts::Bolt::count));
                commands
                    .entity(entity)
                    .remove::<Walk>()
                    .insert(Strikes::shot(aimed, 0, chain).bolts(bolt).firing(fires));
            }
            // It stops where it stands and changes its weapons (`npcs::rearm`).
            Pursues::ToMelee(weapon) => {
                let d = (hero - here).xz().length();
                debug!(
                    "ai: {entity} puts its bow away for melee, the hero at {d:.0}, taking \
                     {weapon:?}, to take a bow again {}",
                    mind.takes_bow()
                );
                commands
                    .entity(entity)
                    .remove::<Walk>()
                    .insert(Rearms::to_melee(weapon));
            }
            // A spell that no creature of the data casts (`creature_casts::follows`): it stands
            // facing its target.
            Pursues::Casts { spell, .. } if !crate::creature_casts::follows(spell) => {
                debug!("ai: {entity} would cast {spell}, not followed");
                transform.rotation = crate::hero::facing(hero - here);
                mind.orders(spell, true);
            }
            // The stone and the cage at a hero above their bound of levels (`0x51D90D`, #3239); one
            // on an enemy, on the ground or on the dead at a target on another level than its own
            // (`0x51D840` at `0x449930`, docs/re/fight.md, "Across a building's levels", #3852).
            Pursues::Casts { spell, .. }
                if arts.as_deref().is_some_and(|arts| {
                    arts.tables
                        .spells
                        .iter()
                        .find(|known| known.id == spell)
                        .is_some_and(|known| {
                            decision_refused(known.launch, way.level, target_level)
                        })
                }) || rules.as_deref().is_some_and(|rules| {
                    let rank = rank.map_or(crate::fight::Rank::Common, |rank| rank.0);
                    let level = rules.creature_spell_level(mind.level, rank);
                    !opensacred_rules::spells::level_admits(
                        spell,
                        (hero_level, false),
                        (mind.level, level),
                    )
                }) =>
            {
                // Refused, it stops facing its target and leaves its fight awake, its next thought
                // taking its target up again (#4381).
                debug!("ai: {entity} would cast {spell}, refused");
                transform.rotation = crate::hero::facing(hero - here);
                // Its cast's start wrote its count before its launch test refused it.
                mind.orders(spell, false);
                refused(&mut commands, entity, &mut mind, true);
            }
            Pursues::Casts { spell, variant } => {
                // Its cast's start writes its count, whether its launch test refuses it below, and
                // an art of its marks' (the flowers' leap) as its order first runs.
                mind.orders(spell, true);
                // A heal or a shield on its friend (#1854), else at its target: the aid's on the
                // friend it found, its type's own on the friend of the least share of health or of
                // the greatest, itself first, Sharifa's heal too, whom the hero never takes
                // (#5541).
                let (aimed, hero) = if opensacred_rules::casts::on_a_friend(spell) {
                    let own = health.map(|health| (entity, here, health.current, health.most));
                    let friend = if aids {
                        aided(spell, &near)
                    } else {
                        friend_by_share(spell, own, &near)
                    };
                    friend.unwrap_or((entity, here))
                } else if opensacred_rules::casts::on_itself(spell) {
                    (entity, here)
                } else {
                    at_a_foe(
                        mind.creature,
                        ((aimed, hero), hero_followers.contains(&aimed)),
                        (the_hero, heros_place),
                        here,
                    )
                };
                // A friend on another level the launch test refuses, the caster itself passing
                // (`0x51D840`; docs/re/fight.md, "A friend on another level", #3857): it casts
                // nothing, stops and leaves its fight awake, its next thought taking its target up
                // again (#4381).
                let friend_level = if aimed == entity {
                    way.level
                } else if aimed == the_hero {
                    hero_layer
                } else {
                    foes.get(&aimed).map_or(way.level, |info| info.layer)
                };
                // It faces its target as it casts (docs/decisions/arts.md, "A creature's every
                // cast faces its target"), and keeps its facing for one on itself.
                if (hero - here).xz().length() > f32::EPSILON {
                    transform.rotation = crate::hero::facing(hero - here);
                }
                let launch = arts.as_deref().and_then(|arts| {
                    arts.tables
                        .spells
                        .iter()
                        .find(|known| known.id == spell)
                        .and_then(|known| u8::try_from(known.launch).ok())
                });
                let locked = cast_locked(
                    (spell, launch),
                    (entity, effects),
                    (aimed, bearers.get(aimed).ok()),
                );
                if opensacred_rules::casts::on_a_friend(spell)
                    && opensacred_rules::arts::launch_refused(
                        2,
                        way.level,
                        (aimed != entity).then_some(friend_level),
                    )
                {
                    debug!("ai: {entity} would cast {spell} at {aimed} on another level, refused");
                    refused(&mut commands, entity, &mut mind, true);
                } else if locked {
                    // Refused while its own key holds, as the hero's.
                    debug!(
                        "ai: {entity} would cast {spell} at {aimed}, locked by its key, refused"
                    );
                    refused(&mut commands, entity, &mut mind, true);
                } else {
                    // A summon's place is found as it decides, about the caster through its
                    // target; with none it casts nothing and leaves its fight awake
                    // (docs/decisions/ai.md, "A summon with no place to stand casts nothing").
                    let point = if spell == opensacred_rules::casts::SUMMON {
                        crate::creature_casts::summon_place(
                            (here, hero),
                            way.level,
                            &heights,
                            &mut minds.rng,
                        )
                    } else {
                        Some(hero)
                    };
                    let d = (hero - here).xz().length();
                    if let Some(point) = point {
                        debug!("ai: {entity} casts {spell} at {aimed} from {d:.0}");
                        commands.entity(entity).remove::<Walk>().insert(
                            crate::creature_casts::Casting::new(spell, variant, aimed, point),
                        );
                    } else {
                        debug!("ai: {entity} finds no place to summon at {d:.0} from it");
                        refused(&mut commands, entity, &mut mind, true);
                    }
                }
            }
            // Made a cast above.
            Pursues::Aids { .. } => {}
            // A hold that the hero's set 52 turns (`0x4D53F9`, `0x51D840`; docs/re/sets.md, "The
            // holds turned by set 52"): cast toward the hero still, at the caster itself or at the
            // hero's nearest hostile, subject to `0x51D840`'s launch checks (alive, not already
            // held by the spell's key, same floor, level bound `target_eff <= 0.4·l + 5·L`, and
            // LOS or path); with none listed it casts nothing rather than reading a stale id
            // (docs/decisions/ai.md, "Set 52's turned hold reads current hostiles without stale
            // list entries").
            Pursues::HoldsTurned { spell, onto } => {
                transform.rotation = crate::hero::facing(hero - here);
                mind.orders(spell, true);
                let target = match onto {
                    opensacred_rules::casts::Turned::Caster => Some((
                        entity,
                        here,
                        true,
                        mind.level,
                        rank.is_some_and(|rank| rank.0 == crate::fight::Rank::Boss),
                        way.level,
                    )),
                    opensacred_rules::casts::Turned::Nearest => turned_nearest,
                };
                let launch = arts
                    .as_deref()
                    .and_then(|arts| {
                        arts.tables
                            .spells
                            .iter()
                            .find(|known| known.id == spell)
                            .and_then(|known| u8::try_from(known.launch).ok())
                    })
                    .or(Some(1));
                let admitted = target.filter(
                    |&(aimed, target_at, alive, target_level, target_boss, target_layer)| {
                        if !alive {
                            return false;
                        }
                        if cast_locked(
                            (spell, launch),
                            (entity, effects),
                            (aimed, bearers.get(aimed).ok()),
                        ) {
                            return false;
                        }
                        if aimed == entity {
                            return true;
                        }
                        if opensacred_rules::arts::launch_refused(1, way.level, Some(target_layer))
                        {
                            return false;
                        }
                        if rules.as_deref().is_some_and(|rules| {
                            let caster_rank = rank.map_or(crate::fight::Rank::Common, |r| r.0);
                            let cast_level = rules.creature_spell_level(mind.level, caster_rank);
                            !opensacred_rules::spells::level_admits(
                                spell,
                                (target_level, target_boss),
                                (mind.level, cast_level),
                            )
                        }) {
                            return false;
                        }
                        crate::making::enemy_reached(
                            (here, way.level),
                            target_at,
                            &heights,
                            dungeon,
                        )
                    },
                );
                if let Some((aimed, ..)) = admitted {
                    debug!("ai: {entity} casts {spell} toward the hero, turned onto {aimed}");
                    commands
                        .entity(entity)
                        .remove::<Walk>()
                        .insert(crate::creature_casts::Casting::new(spell, 0, aimed, hero));
                } else {
                    debug!("ai: {entity}'s turned {spell} refused");
                    refused(&mut commands, entity, &mut mind, true);
                }
            }
            // From the hero held by a knock-back it stands off, stopped out of its fight, its
            // strike and walk ended (`0x54E6D0(1, 0)`).
            Pursues::StandsOff => {
                debug!("ai: {entity} stands off from the held hero");
                commands.entity(entity).remove::<(Walk, Strikes)>();
            }
            // The type 56's dash: turned to its target, a figure of it in red sparks at each point
            // of the tick's line, and put on the last (`0x4E18CF`–`0x4E1A29`, `0x5FCCB0`, #4133).
            Pursues::Dashes => {
                transform.rotation = crate::hero::facing(hero - here);
                let line = minds::dash_line(spot(here), spot(hero));
                if let Some(&last) = line.last() {
                    let places: Vec<[f32; 2]> = line.iter().map(|p| [p.x, p.y]).collect();
                    commands.queue(move |world: &mut World| {
                        crate::group_looks::figures_at(
                            world,
                            entity,
                            &places,
                            opensacred_rules::arts::DASH_SPARKS,
                        );
                    });
                    let to = point(last, here.y);
                    let y = heights.standing(to.x, to.z, way.level).unwrap_or(here.y);
                    transform.translation = Vec3::new(to.x, y, to.z);
                }
                commands.entity(entity).remove::<(Walk, Strikes)>();
            }
            // Its dash reaches its target: a plain strike, whose reaction plays the target's hit
            // clip as any blow's, then the knock-back of 60 from where it stands ([`DashKnock`]),
            // and the 842's green sparks at its target, hit or miss (`0x4E166B`–`0x4E1716`,
            // [`PASS_SPARKS`], #4133).
            Pursues::DashStrikes => {
                transform.rotation = crate::hero::facing(hero - here);
                debug!("ai: {entity} dashes into {aimed}");
                blows.write(crate::sfx::Blow::Swing {
                    striker: entity,
                    air: None,
                });
                hits.write(crate::fight::Hit {
                    attacker: entity,
                    target: aimed,
                    share: 1.0,
                    ranged: false,
                    art: None,
                    fixed: None,
                    kind: crate::fight::Kind::Plain,
                    word: crate::fight::Word::None,
                    ward: false,
                    object: false,
                    weapon: None,
                });
                if aimed == the_hero {
                    commands.queue(move |world: &mut World| {
                        world.write_message(crate::knock_down::Knock {
                            hero: aimed,
                            by: entity,
                            left: minds::DASH_KNOCKBACK,
                        });
                    });
                } else {
                    commands
                        .entity(aimed)
                        .remove::<(Walk, Strikes)>()
                        .insert(DashKnock(crate::making::Knocked {
                            by: entity,
                            left: minds::DASH_KNOCKBACK,
                            held: 0.0,
                            throw: None,
                            unheld: false,
                        }));
                }
                commands.queue(move |world: &mut World| {
                    world.write_message(crate::hit_sparks::Spark::at_struck(PASS_SPARKS, aimed));
                });
                commands.entity(entity).remove::<Walk>();
            }
            Pursues::Faces => {
                if walk.is_none() {
                    transform.rotation = crate::hero::facing(hero - here);
                }
            }
            Pursues::Stays => {}
            Pursues::TurnsAs(facing) => {
                transform.rotation = crate::hero::facing(Vec3::new(facing.x, 0.0, facing.y));
            }
            // At a run near its target, else as it comes on (#2489).
            Pursues::KeepsBand(to) => {
                let d = (hero - here).xz().length();
                let to = point(to, here.y);
                commands
                    .entity(entity)
                    .insert(if mind.keeps_band_runs(d, &mut minds.rng) {
                        Walk::run(to, way.level, mind.run)
                    } else {
                        Walk::to(to, way.level, mind.speed)
                    });
            }
            Pursues::Strolls(to, runs) => {
                // Hornet 190's flank runs on the target's floor (`0x4D89F2`), and a prince's
                // guard walks to its place on its group's first member's floor (`0x4DA8AB`).
                let level = if mind.creature == opensacred_rules::casts::HORNET {
                    target_level
                } else if opensacred_rules::casts::own_mark(mind.creature)
                    == Some(opensacred_rules::casts::OwnMark::PrincesGuard)
                {
                    groups
                        .as_deref()
                        .and_then(|groups| groups.first_level(entity))
                        .unwrap_or(way.level)
                } else {
                    way.level
                };
                let to = point(to, here.y);
                let walk = if runs {
                    Walk::run(to, level, mind.run)
                } else {
                    Walk::to(to, level, mind.speed)
                };
                commands.entity(entity).insert(walk.within(STROLL_WITHIN));
            }
            Pursues::BlinksTo(to) => {
                // Where it may stand, which the special's answer above tested, with a battle fog
                // where it leaves and where it lands (`0x54D9D0`, `0x4D8F49`).
                let at = point(to, here.y);
                if let Some(height) = heights.standing(at.x, at.z, way.level) {
                    let to = Vec3::new(at.x, height, at.z);
                    let seconds = opensacred_rules::casts::blink_fog_seconds(mind.level);
                    debug!("ai: {entity} blinks from {here} to {to}");
                    crate::battle_fogs::rise(
                        &mut commands,
                        here,
                        seconds,
                        crate::battle_fogs::Variant::Leaves,
                    );
                    crate::battle_fogs::rise(
                        &mut commands,
                        to,
                        seconds,
                        crate::battle_fogs::Variant::Lands,
                    );
                    transform.translation = to;
                    teleported(&mut commands, entity, &mut mind);
                    mind.mummy_blinked(minds.specials_clock(real_now));
                }
            }
            Pursues::Leaps(to) => {
                let to = point(to, here.y);
                debug!("ai: {entity} leaps to {to}");
                commands
                    .entity(entity)
                    .remove::<(Walk, Strikes)>()
                    .insert(crate::creature_arts::Leaps::start(here, to));
            }
            Pursues::Hops { velocity, spin } => {
                debug!("ai: {entity} leaps at {aimed}");
                crate::spider_leaps::leap(&mut commands, entity, foe, (velocity, spin));
            }
            Pursues::TakesDagger => {
                debug!("ai: {entity} takes a dagger");
                // Minimummy dagger ninth argument `R(1, 4)` (`0x4D9444`).
                let kind = u8::try_from(minds.rng.below(4) + 1).unwrap_or(1);
                commands
                    .entity(entity)
                    .insert(crate::npcs::Rearms::dagger(kind));
            }
            Pursues::ThrowsDaggers { more } => {
                debug!("ai: {entity} throws its dagger at {aimed} and {more} more");
                transform.rotation = crate::hero::facing(target - here);
                commands
                    .entity(entity)
                    .remove::<(Walk, Strikes)>()
                    .insert(crate::creature_arts::Volley::new(aimed, more));
            }
            Pursues::Stares { strength } => {
                debug!("ai: {entity} stares at {aimed} of the strength {strength:.2}");
                commands.entity(entity).remove::<(Walk, Strikes)>();
                let creature = mind.creature;
                let roll = minds.rng.below(opensacred_rules::casts::STARE_BONES);
                commands.queue(move |world: &mut World| {
                    crate::creature_arts::stare(world, (entity, aimed), (creature, strength), roll);
                });
            }
            // A weapon art on an enemy, a point or the dead (the launch types 1, 3 and 4) at a
            // target on another level the launch test refuses, its creature stopping and leaving
            // its fight, dormant; one on itself is made (`0x51D840`, #3857, #4381).
            Pursues::MakesArt { art }
                if arts.as_deref().is_some_and(|arts| {
                    arts.tables
                        .weapon_arts
                        .iter()
                        .find(|known| known.id == art)
                        .is_some_and(|known| {
                            decision_refused(u16::from(known.launch), way.level, target_level)
                        })
                }) =>
            {
                debug!(
                    "ai: {entity} would make the art {art} at {aimed} on another level, refused"
                );
                refused(&mut commands, entity, &mut mind, false);
            }
            Pursues::MakesArt { art } => {
                debug!("ai: {entity} is ordered the art {art} at {aimed}");
                mind.orders(art, true);
                commands
                    .entity(entity)
                    .remove::<Walk>()
                    .insert(crate::creature_arts::Ordered { art, target: aimed });
            }
            // Its place found as its order was taken, above.
            Pursues::Hides { .. } => {
                if let Some(to) = hidden {
                    debug!("ai: {entity} hides from the hero at {to}");
                    commands
                        .entity(entity)
                        .insert(Walk::run(to, None, mind.run).within(STROLL_WITHIN));
                }
            }
            Pursues::Blinks => {
                // The first of its tries about it that a straight way reaches, each within ±500
                // along each axis (`0x4D722B`).
                let level = way.level;
                let found = (0..opensacred_rules::casts::BLINK_TRIES).find_map(|_| {
                    let (x, y) = (minds.rng.below(0x8000), minds.rng.below(0x8000));
                    let (dx, dz) = opensacred_rules::casts::blink_try(x, y);
                    let to = here.xz() + Vec2::new(dx, dz);
                    // The creatures on the line stop it but the hero (`0x4D72C3`, #3360).
                    let reaches = paths::straight(here.xz(), to, |cell| {
                        heights.straight_level(cell, level).is_some_and(|at| {
                            heights.walkable_on(cell, at)
                                && !crowd.stops_but(cell, at, (entity, false), the_hero)
                        })
                    });
                    let height = heights.standing(to.x, to.y, level)?;
                    reaches.then_some(Vec3::new(to.x, height, to.y))
                });
                if let Some(to) = found {
                    debug!("ai: {entity} blinks from {here} to {to}");
                    // The pale green sparks of its figure where it stood (`0x4D72E8`, #2898).
                    commands.queue(move |world: &mut World| {
                        crate::group_looks::flash(
                            world,
                            entity,
                            opensacred_rules::casts::BLINK_COLOUR,
                        );
                    });
                    transform.translation = to;
                    teleported(&mut commands, entity, &mut mind);
                }
            }
            Pursues::DruidBlinks { to, level } => {
                // The blink where it may stand there (`0x54D9D0`), else nothing.
                let at = point(to, here.y);
                let Some(height) = heights.standing(at.x, at.z, way.level) else {
                    continue;
                };
                let to = Vec3::new(at.x, height, at.z);
                debug!("ai: {entity} blinks from {here} to {to} and sets thorns at {hero}");
                transform.translation = to;
                transform.rotation = crate::hero::facing(hero - to);
                teleported(&mut commands, entity, &mut mind);
                mind.druid_blinked(minds.specials_clock(real_now));
                commands
                    .entity(entity)
                    .insert(crate::creature_casts::DruidThorns {
                        from: here,
                        to,
                        target: hero,
                        level,
                    });
            }
            Pursues::TakesBow(bow) => {
                let d = (hero - here).xz().length();
                debug!("ai: {entity} takes the bow {bow} again, the hero at {d:.0}");
                commands
                    .entity(entity)
                    .remove::<(Walk, Strikes)>()
                    .insert(Rearms::bow(bow));
            }
        }
    }
}

/// Whether a creature of `mind` is a ranged target, at which a creature of the mark 4 takes its
/// special the more (`0x4D5C8F`…`0x4D5CC7`): a ranged weapon in a hand (`0x54A2A0`) or the
/// Mage's type ([`MAGE`]).
pub(super) fn ranged_creature(mind: &Mind) -> bool {
    mind.ranged || mind.creature == MAGE
}

/// The parry slot that `0x5467A0(5)` returns for a creature starting an unchained strike
/// (`0x4E4CF0`, `0x4E4F21`–`0x4E4F85`; docs/re/fight.md, "The parry"): a mounted rider takes its
/// riding slot (`defend_slot`, 169 or 166), an aloft flyer other than the hornets takes slot 179
/// where its model fills it (else none, never on-foot 53), and any other creature takes its
/// `defend_slot`.
fn parry_slot(
    npc: Option<&crate::npcs::Npc>,
    creature: u32,
    mounted: bool,
    was_flying: bool,
) -> Option<u16> {
    let npc = npc?;
    if !mounted && was_flying && !opensacred_rules::casts::HORNETS.contains(&creature) {
        npc.has_fly_slot().then_some(crate::npcs::FLY)
    } else {
        npc.defend_slot()
    }
}

/// Whether a strike that chained goes on into the pursuit's order `pursued`: a strike ordered at
/// once, the attack action's sub-state 1 anew as its sub-state 2 ends (`0x4E4CF0`; docs/re/fight.md,
/// "The strike's end and its chain"). Any other order, a come-on, a flight, a give-up or the
/// leash, or none, ends the chain, so that the next bout's first strike opens anew: it may parry
/// and it speaks.
pub(super) fn chain_goes_on(pursued: Option<&Pursues>) -> bool {
    matches!(
        pursued,
        Some(Pursues::Strikes(true) | Pursues::Pushes { starts: true, .. })
    )
}

/// One of the hero's list of hostiles alive (`0xAD3CE0`), whom a magician may aid (#1854).
#[derive(Clone, Copy, Debug)]
pub(super) struct Friend {
    /// The creature.
    pub entity: Entity,
    /// Its place.
    pub at: Vec3,
    /// Its side and its type, by which the caster is hostile to it or not.
    pub side: u8,
    pub creature: u32,
    /// Its health and its most.
    pub health: (u32, u32),
    /// Whether it fights (the query `0x11`).
    pub fights: bool,
}

/// The friends of a magician, `caster` of its mind, at `here` (`0x4D3580`…`0x4D36CD`): those of
/// `friends`, in their order, but itself, to which it is not hostile (`0x549000`), near enough
/// ([`opensacred_rules::casts::friend_near`]).
pub(super) fn friends_of<'a>(
    friends: &'a [Friend],
    (caster, mind): (Entity, &Mind),
    here: Vec3,
) -> Vec<&'a Friend> {
    friends
        .iter()
        .filter(|friend| {
            friend.entity != caster
                && !minds::hostile(mind.side, mind.creature, friend.side, friend.creature)
                && opensacred_rules::casts::friend_near((friend.at - here).xz().length())
        })
        .collect()
}

/// Where the cast of a creature of the type `creature` at a foe goes: at its own target `aimed`
/// at `at`, the trap of a lich or an animated conjurer among them (docs/decisions/fight.md, "The
/// dark elves' and 701's arts at their own target"); but a magician's of the mark 8 that stands
/// at `here` within 750 of the hero `hero` at `heros_place` goes at the hero where its target is
/// a follower of his (`follows`, `0x4D6939`).
pub(super) fn at_a_foe(
    creature: u32,
    ((aimed, at), follows): ((Entity, Vec3), bool),
    (hero, heros_place): (Entity, Vec3),
    here: Vec3,
) -> (Entity, Vec3) {
    if opensacred_rules::casts::mark_8(creature)
        && follows
        && opensacred_rules::casts::at_the_hero((heros_place - here).xz().length())
    {
        (hero, heros_place)
    } else {
        (aimed, at)
    }
}

/// The friend of `near` whom a magician's aid ([`opensacred_rules::casts::aid`]) gives `spell`,
/// with its place (`0x4D36D5`–`0x4D37F7`): the heal the first wounded
/// ([`opensacred_rules::casts::wounded`]), a shield the last that fights; none without one.
pub(super) fn aided(spell: u16, near: &[&Friend]) -> Option<(Entity, Vec3)> {
    let found = if spell == opensacred_rules::casts::HEAL {
        near.iter()
            .find(|friend| opensacred_rules::casts::wounded(friend.health.0, friend.health.1))
    } else {
        near.iter().rev().find(|friend| friend.fights)
    };
    found.map(|friend| (friend.entity, friend.at))
}

/// Whether the launch test refuses the cast of `spell` of the launch type `launch` by `caster` of
/// the effects `own` at `aimed` of the effects `target` while an effect keyed by it holds, as it
/// refuses the hero's (`0x51D840` at `0x51DA76`, `0x582B00`, [`crate::making::lock_holder`]): on
/// its target where that is another creature and the lock reads it, else on the caster.
pub(super) fn cast_locked(
    (spell, launch): (u16, Option<u8>),
    (caster, own): (Entity, Option<&crate::effects::Effects>),
    (aimed, target): (Entity, Option<&crate::effects::Effects>),
) -> bool {
    // The terror sprinter mage's aura is locked on itself, its key's bearer (**hypothesis**: its
    // order's target is unread).
    let other = aimed != caster && spell != opensacred_rules::casts::SPRINTERS_AURA;
    crate::making::lock_holder((spell, launch), own, other.then_some(target))
        .is_some_and(|effects| effects.holds_any(opensacred_rules::arts::refused_while(spell)))
}

/// The friend of `near` or the caster, `own` of its place and its health, whom the heal or a
/// shield of a magician's type's choice goes to, with its place
/// ([`opensacred_rules::casts::by_share`]).
pub(super) fn friend_by_share(
    spell: u16,
    own: Option<(Entity, Vec3, u32, u32)>,
    near: &[&Friend],
) -> Option<(Entity, Vec3)> {
    let candidates: Vec<((Entity, Vec3), u32, u32)> = own
        .map(|(who, at, health, most)| ((who, at), health, most))
        .into_iter()
        .chain(
            near.iter()
                .map(|friend| ((friend.entity, friend.at), friend.health.0, friend.health.1)),
        )
        .collect();
    opensacred_rules::casts::by_share(spell, &candidates)
}

/// The second other member of `group` along its list (`groups::Lists`, `0x4EB8E0`) whose action is
/// the strike (3), and whether the walk of the list up to it met a member not striking
/// (`0x4DB4B7`–`0x4DB65A`, `0x4DB55C`).
pub(super) fn goblin_group(
    entity: Entity,
    group: u32,
    lists: Option<&crate::groups::Lists>,
    strikers: &std::collections::HashMap<Entity, (u32, u32, Spot, bool)>,
) -> (Option<(Spot, u32)>, bool) {
    let Some(lists) = lists else {
        return (second_striker(entity, group, None, strikers, true), false);
    };
    let mut count = 0u32;
    let mut non_striker = false;
    for &other in lists.members(group) {
        if other == entity {
            continue;
        }
        if let Some(&(of, size, at, strikes)) = strikers.get(&other)
            && of == group
            && strikes
        {
            count += 1;
            if count == 2 {
                return (Some((at, size)), non_striker);
            }
        } else {
            non_striker = true;
        }
    }
    (None, non_striker)
}

/// The second other member of `group` (index 1) along its list (`groups::Lists`, `0x4EB8E0`)
/// that strikes or makes an art, or strikes alone when `strikes_only`: its place and its size.
/// Falls back to `strikers`' iteration order when no `Lists` resource is present.
pub(super) fn second_striker(
    entity: Entity,
    group: u32,
    lists: Option<&crate::groups::Lists>,
    strikers: &std::collections::HashMap<Entity, (u32, u32, Spot, bool)>,
    strikes_only: bool,
) -> Option<(Spot, u32)> {
    let matches =
        |&(of, _, _, strikes): &(u32, u32, Spot, bool)| of == group && (!strikes_only || strikes);
    if let Some(lists) = lists {
        lists
            .members(group)
            .iter()
            .filter(|&&other| other != entity)
            .filter_map(|other| strikers.get(other))
            .filter(|info| matches(info))
            .nth(1)
            .map(|&(_, size, at, _)| (at, size))
    } else {
        strikers
            .iter()
            .filter(|&(&other, info)| other != entity && matches(info))
            .nth(1)
            .map(|(_, &(_, size, at, _))| (at, size))
    }
}

/// Where a creature `entity` at `here` on its level hides from its target `aimed` at `hero`
/// ([`Pursues::Hides`] from the angle `from`): the first of its points on the ground that it may
/// stand on, with no straight line from that point to `hero`, with a path to it (`0x4D98A4`); none
/// where it finds nowhere. Every other creature on the line stops it, sparing `entity` itself and
/// `aimed` (`0x4D9950`, `0x4D9995`, `0x4F823D`).
pub(super) fn hiding_place(
    (entity, here, level): (Entity, Vec3, Level),
    (aimed, hero): (Entity, Vec3),
    from: u32,
    (heights, crowd): (&Heights, &Crowd),
) -> Option<Vec3> {
    opensacred_rules::minds::hiding_points(spot(here), from).find_map(|to| {
        let at = point(to, here.y);
        let height = heights.standing(at.x, at.z, None)?;
        // From the hiding point to the target, every other creature stopping it, sparing the
        // larva itself and the target (`0x4D9950`, `0x4D9995`, `0x4F823D`).
        let seen = paths::straight(at.xz(), hero.xz(), |cell| {
            heights.walkable_on(cell, None) && !crowd.stops_but(cell, None, (entity, false), aimed)
        });
        (!seen && way_to(here, level, to, heights)).then_some(Vec3::new(at.x, height, at.z))
    })
}

/// The point a dryad of `0x20E` near its target at `target` may leap to (`0x4D86BC`, #2566), none
/// for another creature or where none fits: the search picks the first standing point whose
/// straight way back to it some creature blocks (`0x4FCC80`, its flag 0; the target and itself
/// aside) and from which a way leads to its target (`0x4F7710`), each tested from where it
/// stands, in a dungeon's sector or not (docs/decisions/ai.md, "The dryads' leap's search");
/// then the order's flown line tests that point alone (`0x4FD0F0`, its flag 1), refusing the leap
/// where blocked.
pub(super) fn dryads_leap(
    (entity, mind): (Entity, &Mind),
    (aimed, here, target, target_size): (Entity, Vec3, Vec3, u32),
    (level, heights, crowd, dungeon): (Level, &Heights, &Crowd, bool),
    rng: &mut Rng,
) -> Option<Spot> {
    let reach = minds::reach_f32(mind.size(), target_size).floor();
    if !matches!(mind.creature, 218 | 219)
        || mind.mark() == opensacred_rules::casts::DRYAD_LANDED
        || (target - here).xz().length().floor() >= 2.0 * reach
    {
        return None;
    }
    // Its leap's line flown over the water and the fences, its way back walked (`0x4D87E8`,
    // #3358); the flown line tests only the point the search picks (`0x4FD0F0` flag 1).
    let flown = |cell| {
        heights
            .straight_level(cell, level)
            .is_some_and(|at| heights.flown_onto(cell, at, dungeon))
    };
    opensacred_rules::casts::leap_point(spot(here), rng, |to| {
        let at = Vec2::new(to.x, to.y);
        heights.standing(at.x, at.y, level).is_some()
            && !paths::straight(at, here.xz(), |cell| {
                heights.straight_level(cell, level).is_some_and(|at_level| {
                    heights.walkable_on(cell, at_level)
                        && !crowd.stops_but(cell, at_level, (entity, false), aimed)
                })
            })
            && way_to(point(to, here.y), level, spot(target), heights)
    })
    .filter(|&to| paths::straight(here.xz(), Vec2::new(to.x, to.y), flown))
}

/// A walk or a run at `aimed` at `hero`, stopping within `within` of its live position, in the
/// band (mode 15, `0x5987E8`).
fn come_on(
    mind: &Mind,
    aimed: Entity,
    hero: Vec3,
    way: &InTheWay,
    runs: bool,
    within: f32,
) -> Walk {
    let walk = if runs {
        Walk::run(hero, way.level, mind.run)
    } else {
        Walk::to(hero, way.level, mind.speed)
    };
    walk.within(within).coming_on().tracking(aimed)
}

/// How near its point a caster's run about its target ends (`0x4D51ED`, #1852).
const STROLL_WITHIN: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_52_turned_holds_enforce_launch_tests() {
        use opensacred_rules::casts::CAGE;
        use opensacred_rules::set_bonuses::UNCAGED;

        #[derive(Clone, Copy)]
        struct Case {
            victim_level: u8,
            victim_boss: bool,
            victim_dead: bool,
            victim_locked: bool,
            victim_other_floor: bool,
            victim_blocked: bool,
            caster_locked: bool,
        }
        let plain = Case {
            victim_level: 10,
            victim_boss: false,
            victim_dead: false,
            victim_locked: false,
            victim_other_floor: false,
            victim_blocked: false,
            caster_locked: false,
        };
        let at_cell = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);

        let run = |seed: u32, case: Case| -> Option<Entity> {
            use opensacred_data::world::{Cell, SIDE, Sector};
            let mut app = App::new();
            let walkable = Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            let mut cells = vec![walkable.clone(); SIDE * SIDE];
            // When `victim_blocked`, build a full-sector wall down column 16 between caster
            // (cell 12, 0) and victim (cell 20, 0) while leaving hero (3, 0) -> caster (12, 0) open.
            if case.victim_blocked {
                let wall = Cell {
                    ground: 0x01,
                    ..walkable
                };
                for y in 0..SIDE {
                    cells[y * SIDE + 16] = wall.clone();
                }
            }
            let mut heights = Heights::default();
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
            app.add_plugins(MinimalPlugins)
                .add_message::<crate::voices::Speak>()
                .add_message::<Push>()
                .add_message::<crate::fight::Hit>()
                .add_message::<crate::sfx::Blow>()
                .add_message::<SwoopPassed>()
                .add_message::<crate::fight::DecidesAtRange>()
                .insert_resource(Minds {
                    rng: opensacred_rules::spawning::Rng::of(
                        seed,
                        seed.wrapping_add(1),
                        usize::try_from(seed.wrapping_mul(3).wrapping_add(7)).unwrap(),
                    ),
                    ..Minds::default()
                })
                .init_resource::<Crowd>()
                .init_resource::<Nearest>()
                .init_resource::<crate::fight::Rules>()
                .insert_resource(heights)
                .add_systems(Update, pursue);

            let hero_at = at_cell(3.0, 0.0);
            let caster_at = at_cell(12.0, 0.0);
            let victim_at = at_cell(20.0, 0.0);
            let layered = crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            };
            let mut holds = opensacred_rules::fight::Holds::default();
            holds.sets.flags = UNCAGED;
            app.world_mut().spawn((
                Transform::from_translation(hero_at),
                Body::standing(),
                crate::fight::Holding(holds),
            ));

            let mut victim_mind =
                Mind::new(victim_at, 0x1, (false, true), None, [70.0, 180.0], (5, 2));
            victim_mind.side = 5;
            victim_mind.level = u32::from(case.victim_level);
            let victim_layer = if case.victim_other_floor {
                Some((0, 0, 1))
            } else {
                None
            };
            let mut victim_entity = app.world_mut().spawn((
                victim_mind,
                Transform::from_translation(victim_at),
                InTheWay::of(0, 0, victim_layer),
                layered,
                crate::fight::Health {
                    current: if case.victim_dead { 0 } else { 100 },
                    most: 100,
                    level: u32::from(case.victim_level),
                },
            ));
            if case.victim_boss {
                victim_entity.insert(crate::fight::Ranked(crate::fight::Rank::Boss));
            }
            if case.victim_locked {
                let mut effects = crate::effects::Effects::default();
                effects.add(
                    opensacred_rules::fight::Effect {
                        art: u32::from(CAGE),
                        ..opensacred_rules::fight::Effect::new(opensacred_rules::fight::TIME, 0.0)
                    },
                    5.0,
                );
                victim_entity.insert(effects);
            }
            let victim = victim_entity.id();

            let mut caster_mind =
                Mind::new(caster_at, 0x1, (false, true), None, [70.0, 180.0], (266, 2));
            caster_mind.side = 5;
            caster_mind.level = 10;
            assert!(caster_mind.send_at_hero());
            let mut caster_entity = app.world_mut().spawn((
                caster_mind,
                Transform::from_translation(caster_at),
                InTheWay::of(0, 0, None),
                layered,
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 10,
                },
            ));
            if case.caster_locked {
                let mut effects = crate::effects::Effects::default();
                effects.add(
                    opensacred_rules::fight::Effect {
                        art: u32::from(CAGE),
                        ..opensacred_rules::fight::Effect::new(opensacred_rules::fight::TIME, 0.0)
                    },
                    5.0,
                );
                caster_entity.insert(effects);
            }
            let caster = caster_entity.id();

            app.world_mut().resource_mut::<Nearest>().hostiles = vec![victim];
            app.update();
            app.world()
                .get::<crate::creature_casts::Casting>(caster)
                .filter(|cast| cast.spell() == CAGE)
                .map(crate::creature_casts::Casting::target)
        };

        let (mut nearest_seed, mut caster_seed) = (None, None);
        for seed in 0..500 {
            if nearest_seed.is_some() && caster_seed.is_some() {
                break;
            }
            if let Some(target) = run(seed, plain) {
                if nearest_seed.is_none()
                    && run(
                        seed,
                        Case {
                            victim_dead: true,
                            ..plain
                        },
                    )
                    .is_none()
                {
                    let _ = target;
                    nearest_seed = Some(seed);
                } else if caster_seed.is_none()
                    && run(
                        seed,
                        Case {
                            caster_locked: true,
                            ..plain
                        },
                    )
                    .is_none()
                    && run(
                        seed,
                        Case {
                            victim_dead: true,
                            ..plain
                        },
                    )
                    .is_some()
                {
                    caster_seed = Some(seed);
                }
            }
        }
        let nearest_seed = nearest_seed.expect("seed triggering Turned::Nearest");
        let caster_seed = caster_seed.expect("seed triggering Turned::Caster");

        // Baseline succeeds for both Turned::Nearest and Turned::Caster.
        assert!(run(nearest_seed, plain).is_some());
        assert!(run(caster_seed, plain).is_some());
        // Turned::Nearest refused by level_admits (level 25 > 19), boss effective level
        // (⌊16*1.3⌋=20 > 19), dead target, already-held target (`cast_locked`), other floor,
        // and blocked LOS/path.
        assert!(
            run(
                nearest_seed,
                Case {
                    victim_level: 25,
                    ..plain
                }
            )
            .is_none()
        );
        assert!(
            run(
                nearest_seed,
                Case {
                    victim_level: 16,
                    victim_boss: true,
                    ..plain
                }
            )
            .is_none()
        );
        assert!(
            run(
                nearest_seed,
                Case {
                    victim_dead: true,
                    ..plain
                }
            )
            .is_none()
        );
        assert!(
            run(
                nearest_seed,
                Case {
                    victim_locked: true,
                    ..plain
                }
            )
            .is_none()
        );
        assert!(
            run(
                nearest_seed,
                Case {
                    victim_other_floor: true,
                    ..plain
                }
            )
            .is_none()
        );
        assert!(
            run(
                nearest_seed,
                Case {
                    victim_blocked: true,
                    ..plain
                }
            )
            .is_none()
        );
        // Turned::Caster refused when caster already holds CAGE (`0x51DA71`).
        assert!(
            run(
                caster_seed,
                Case {
                    caster_locked: true,
                    ..plain
                }
            )
            .is_none()
        );
    }

    #[test]
    fn standing_aggro_and_melee_pursuit_bypass_own_cell_gate_when_open_neighbour_exists() {
        // `0x4F7750`–`0x4F77E1`: standing path probes (`0x544217` in `think` and `0x4E48F1` in
        // `pursue`) run with `+0x152 == 1` and bypass the own-cell `0x4EBCA0` check, so a hostile
        // creature spawned on an unwalkable `0xD2` cell (flown over by `0x544138`, not walkable)
        // with a walkable neighbour wakes into combat and orders `Pursues::ComesOn`, while one
        // surrounded on all 8 sides by `0xD2` still fails `0x544217` and gives up at `0x4E48F1`.
        let at_cell = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
        let make_heights = || {
            const SIDE: usize = 64;
            let mut cells = vec![
                opensacred_data::world::Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                SIDE * SIDE
            ];
            // (10, 10): `0xD2` low obstacle (flown over so `think` reaches `0x544217`, not walkable).
            cells[10 * SIDE + 10].ground = 0xD2;
            // (15, 10): `0xD2` low obstacle (Bundin's cell type; `pursue`'s walk-line fails so `0x4E48F1` runs).
            cells[10 * SIDE + 15].ground = 0xD2;
            // (30, 10): `0xD2` surrounded on all 8 sides by `0xD2` (flown over, no walkable exit).
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let x = usize::try_from(30 + dx).unwrap();
                    let y = usize::try_from(10 + dy).unwrap();
                    cells[y * SIDE + x].ground = 0xD2;
                }
            }
            let mut heights = Heights::default();
            heights.add(&opensacred_data::world::Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0; 2],
                cells,
                statics: Vec::new(),
                layers: Vec::new(),
                buildings: Vec::new(),
            });
            heights
        };
        let layered = Layered {
            building: None,
            layer: 0,
            open: false,
        };

        // 1. Standing idle aggro (`think`, `0x544217`) from unwalkable `0xD2` cell (10, 10).
        let mut tick = crate::frame::WorldTick::default();
        tick.seconds = Some(0.2);
        let mut nearest = Nearest::default();
        nearest.looked = true;
        let mut think_app = App::new();
        think_app
            .add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(1),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .insert_resource(nearest)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(make_heights())
            .insert_resource(tick)
            .insert_resource(FightRules::default())
            .insert_resource(crate::fight::Experience::default())
            .add_systems(Update, think);
        let aggro_at = at_cell(10.0, 10.0);
        think_app.world_mut().spawn((
            Transform::from_translation(at_cell(10.0, 13.0)),
            Body::standing(),
        ));
        let mut aggro_mind = Mind::new(aggro_at, 0x1, (false, true), None, [70.0, 180.0], (670, 2));
        aggro_mind.side = 5;
        let aggro_npc = think_app
            .world_mut()
            .spawn((
                aggro_mind,
                Transform::from_translation(aggro_at),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id();
        for _ in 0..5 {
            think_app.update();
        }
        assert!(
            think_app.world().get::<Mind>(aggro_npc).unwrap().fighting(),
            "standing hostile on unwalkable 0xD2 cell with open neighbour should wake via 0x544217"
        );

        // 2. Melee pursuit (`pursue`, `0x4E48F1`) from `0xD2` (15, 10) vs boxed-in (30, 10).
        let mut pursue_app = App::new();
        pursue_app
            .add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(make_heights())
            .add_systems(Update, pursue);
        pursue_app.world_mut().spawn((
            Transform::from_translation(at_cell(15.0, 14.0)),
            Body::standing(),
        ));
        let bundin_at = at_cell(15.0, 10.0);
        let mut bundin_mind =
            Mind::new(bundin_at, 0x1, (false, true), None, [70.0, 180.0], (670, 2));
        bundin_mind.side = 5;
        assert!(bundin_mind.send_at_hero());
        let bundin = pursue_app
            .world_mut()
            .spawn((
                bundin_mind,
                Transform::from_translation(bundin_at),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id();
        let boxed_at = at_cell(30.0, 10.0);
        let mut boxed_mind = Mind::new(boxed_at, 0x1, (false, true), None, [70.0, 180.0], (670, 2));
        boxed_mind.side = 5;
        assert!(boxed_mind.send_at_hero());
        let boxed = pursue_app
            .world_mut()
            .spawn((
                boxed_mind,
                Transform::from_translation(boxed_at),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id();
        for _ in 0..5 {
            pursue_app.update();
        }
        assert!(
            pursue_app.world().get::<Walk>(bundin).is_some(),
            "melee creature on unwalkable 0xD2 cell with open neighbour should pursue via 0x4E48F1"
        );
        assert!(
            pursue_app.world().get::<Walk>(boxed).is_none(),
            "melee creature boxed in on all 8 sides should still give up at 0x4E48F1"
        );
    }

    #[test]
    fn aloft_flyers_parry_with_slot_179_never_on_foot_53_and_stay_flying() {
        // `0x5467A0(5)` returns slot 179 while `+0x1F4` bit `0x200000` is set for non-hornets,
        // and `0x4E4F21`–`0x4E4F85` runs before `0x4E4FE8` clears flight, playing 179 once with
        // no `2x D` (`#6771`).
        let run_seeds = |creature: u32,
                         slots: crate::motions::Slots,
                         make_heights: fn() -> Heights,
                         hero_at: Vec3,
                         level: crate::terrain::Level| {
            let mut parried = 0u32;
            let sample = Mind::new(
                hero_at,
                0x1,
                (false, false),
                None,
                [70.0, 180.0],
                (creature, 0),
            );
            let reach = minds::reach_f32(sample.thinks.size(), minds::SIZE);
            let npc_at = hero_at + Vec3::new(reach - 1.0, 0.0, 0.0);
            for seed in 0u32..32 {
                let mut app = App::new();
                app.add_plugins(MinimalPlugins)
                    .add_message::<crate::voices::Speak>()
                    .add_message::<Push>()
                    .add_message::<crate::fight::Hit>()
                    .add_message::<crate::sfx::Blow>()
                    .add_message::<SwoopPassed>()
                    .add_message::<crate::fight::DecidesAtRange>()
                    .insert_resource(Minds {
                        rng: crate::spawning::Rng::of(seed, 1, 2),
                        ..Default::default()
                    })
                    .init_resource::<Crowd>()
                    .init_resource::<Nearest>()
                    .insert_resource(make_heights())
                    .add_systems(Update, pursue);
                app.world_mut().spawn((
                    Transform::from_translation(hero_at),
                    Body::standing_on(level),
                    crate::attack::Striking::stand_in(),
                ));
                let mut mind = Mind::new(
                    npc_at,
                    0x1,
                    (false, true),
                    None,
                    [70.0, 180.0],
                    (creature, 0),
                );
                mind.side = 2;
                mind.flying = true;
                assert!(mind.send_at_hero());
                let flyer = app
                    .world_mut()
                    .spawn((
                        mind,
                        Transform::from_translation(npc_at),
                        InTheWay::of(0, 0, level),
                        crate::buildings::Layered {
                            building: level.map(|(x, y, _)| (x, y)),
                            layer: level.map_or(0, |(_, _, l)| i32::from(l)),
                            open: false,
                        },
                        crate::npcs::Npc::with_slots(&slots, 0, creature),
                    ))
                    .id();
                app.update();
                if let Some(clip) = app.world().get::<crate::npcs::ScriptClip>(flyer) {
                    assert_eq!(clip.slot(), crate::npcs::FLY);
                    assert!(!clip.defends());
                    let mind = app.world().get::<Mind>(flyer).unwrap();
                    assert!(mind.flying && !mind.descends);
                    parried += 1;
                }
            }
            parried
        };

        // 1. Bat 514 with slots 53 and 179 parries with 179 (never 53), no `2x D`, stays flying.
        let bat_slots = crate::motions::Slots::of([(53, "BATX_DEFEND_BH"), (179, "BATX_FLY_LOOP")]);
        assert!(
            run_seeds(
                514,
                bat_slots,
                crate::ai::tests::open_field,
                crate::iso::ground(10.0, 10.0),
                None,
            ) > 0
        );

        // 2. Aloft gargoyle 60 off the ground (`!ground`, floor 1) parries with 179, stays flying.
        let garg_slots =
            crate::motions::Slots::of([(53, "GARG_DEFEND_BH"), (179, "GARG_FLY_LOOP")]);
        assert!(
            run_seeds(
                60,
                garg_slots,
                Heights::built_house,
                crate::iso::ground(5.0, 5.0),
                Some((0, 0, 1)),
            ) > 0
        );

        // 3. Flying bat lacking slot 179 never falls back to on-foot slot 53.
        let no_fly_slots = crate::motions::Slots::of([(53, "BATX_DEFEND_BH")]);
        assert_eq!(
            run_seeds(
                514,
                no_fly_slots,
                crate::ai::tests::open_field,
                crate::iso::ground(10.0, 10.0),
                None,
            ),
            0
        );
    }
}
