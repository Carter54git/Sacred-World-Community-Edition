//! The pursuit of the awake hostile creatures, at each of the world's ticks ([`pursue`]): the
//! walks, strikes, shots, pushes, flights and returns home that the rules' pursuit
//! (`opensacred_rules::minds::Mind::pursue`) decides, a strike's chain ([`chain_goes_on`]) and
//! the dryad's leap, following docs/re/ai.md and docs/re/fight.md.

use super::*;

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
/// by the foe alone without places about it; it leaves the fight once its foe is dead or gone
/// (**hypothesis**).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
pub(super) fn pursue(
    mut commands: Commands,
    mut lines: MessageWriter<crate::voices::Speak>,
    mut minds: ResMut<Minds>,
    (heights, dungeons, crowd, groups): (
        Res<Heights>,
        Option<Res<crate::daynight::Dungeons>>,
        Res<Crowd>,
        Option<Res<crate::groups::Sights>>,
    ),
    nearest: Res<Nearest>,
    hero: Query<
        (
            Entity,
            &Transform,
            (Has<crate::attack::Striking>, Has<crate::making::Playing>),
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
            Without<crate::making::Knocked>,
            Without<crate::backbreaker::Flung>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    (real, experience, rules, difficulty, arts, mut pushes): (
        Res<Time<bevy::time::Real>>,
        Option<Res<crate::fight::Experience>>,
        Option<Res<crate::fight::Rules>>,
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::arts::HeroArts>>,
        MessageWriter<Push>,
    ),
    (clips, scripted, makers, arms): (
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
    ),
    (mut hits, mut passes, mut decisions): (
        MessageWriter<crate::fight::Hit>,
        MessageWriter<SwoopPassed>,
        MessageWriter<crate::fight::DecidesAtRange>,
    ),
) {
    let Some((
        the_hero,
        hero,
        (hero_strikes, hero_makes),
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
    let unseen = unseen_hero(
        kind.as_deref().map(|hero| hero.creature),
        (unseen, holding),
        attacking,
    );
    let hero = hero.translation;
    // The creature the hero attacks.
    let attacked = attack.and_then(crate::attack::Attack::target);
    // The creature the hero fights (`0x4EB890`): the one it attacks, or makes an art or a spell
    // at (its AI's states 11 and 6).
    let fought = |creature| {
        attacked == Some(creature) || making.is_some_and(|making| making.target == creature)
    };
    // Where the nearest of the hero's hostiles stands.
    let first = nearest
        .hostiles
        .first()
        .and_then(|&first| creatures.get(first).ok())
        .map(|(_, transform, ..)| spot(transform.translation));
    // Where each creature stands, whether it casts, the creature it fights, its size, its level
    // and whether it is the hero's follower, whether it fights and the level it stands on: the
    // foes.
    let foes: std::collections::HashMap<
        Entity,
        (Vec3, bool, Option<Entity>, u32, (u32, bool), bool, Level),
    > = creatures
        .iter()
        .map(
            |(entity, transform, way, mind, .., (_, casting, _, follower, ..))| {
                let led = follower.is_some_and(|follower| follower.master == the_hero);
                (
                    entity,
                    (
                        transform.translation,
                        casting,
                        mind.foe(),
                        mind.size(),
                        (mind.level, led),
                        mind.fighting(),
                        way.level,
                    ),
                )
            },
        )
        .collect();
    // The hero's hostiles alive, which a magician aids (#1854): each with its place, whether it
    // is wounded and whether it fights.
    let friends: Vec<(Entity, Vec3, bool, bool)> = creatures
        .iter()
        .filter(|(_, _, _, mind, _, _, health, ..)| {
            mind.hostile() && health.is_some_and(|health| health.current > 0)
        })
        .map(|(entity, transform, _, mind, _, _, health, ..)| {
            let wounded = health.is_some_and(|health| {
                opensacred_rules::casts::wounded(health.current, health.most)
            });
            (entity, transform.translation, wounded, mind.fighting())
        })
        .collect();
    // The creatures not hostile to the hero alive, with their places and their health: the
    // friends of a caster not hostile to him, the hero among them (Sharifa's heal, #1883).
    let allies: Vec<(Entity, Vec3, u32, u32)> = creatures
        .iter()
        .filter_map(|(entity, transform, _, mind, _, _, health, ..)| {
            let health = health.filter(|health| health.current > 0)?;
            (!mind.hostile()).then_some((
                entity,
                transform.translation,
                health.current,
                health.most,
            ))
        })
        .chain(hero_health.map(|(current, most)| (the_hero, hero, current, most)))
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
    // The hero's followers, which a magician's cast takes for the hero (#1869).
    let hero_followers: std::collections::HashSet<Entity> = creatures
        .iter()
        .filter(|(.., (_, _, _, follower, ..))| {
            follower.is_some_and(|follower| follower.master == the_hero)
        })
        .map(|(entity, ..)| entity)
        .collect();
    let now = real.elapsed_secs_f64();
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
    // and whether it strikes (#2565, #4666).
    let strikers: Vec<(Entity, u32, u32, Spot, bool)> = creatures
        .iter()
        .filter(|(other, _, _, _, _, strikes, ..)| *strikes || makers.contains(*other))
        .filter_map(|(other, transform, _, mind, _, strikes, ..)| {
            Some((
                other,
                mind.group?,
                mind.size(),
                spot(transform.translation),
                strikes,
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
            let roll = minds.rng.below(4);
            if mind.ends_strike(roll) {
                mind.chains = true;
            }
            commands.entity(entity).remove::<crate::npcs::StrikeEnded>();
        }
        // After its shot it stands dormant until its own timer or the hero's look through its
        // gate wakes it at a later tick (`Mind::think`), its idle handler takes it up in the
        // wake's own tick, and its decisions shoot again a tick later, two for one with no ranged
        // weapon in hand, which goes through the melee state first (`0x542B20`, `0x547070`,
        // `0x4E0300`, `0x4DBFC0`; docs/re/fight.md, "At range: the AI's state 8"; seen 0.20 to
        // 0.45 s and 0.30 to 0.67 s from a shot's end to the next, #3312, and tick by tick, #3572).
        if let Some(mut wait) = shot_ended {
            // By its hands, not by its fight at range, which the ice druid's bolts' effects give it
            // (#3571); its group's alarm that carries no target wakes it as the look does
            // (`ai::alarm`, #4370), and a fidget loses each wake.
            let fidgets = scripted
                .get(entity)
                .is_ok_and(crate::npcs::ScriptClip::fidgets);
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
        // Its target: its foe, a creature, or the hero. A foe dead or gone it leaves; the hero it
        // leaves alone while its sides are turned over (the effect 14); confused (the effect 13)
        // it strikes none, its melee stopped at each decision (`0x4E0509`, `0x4E05C5`, #3976).
        let foe = mind.foe();
        let confused =
            effects.is_some_and(|effects| effects.holds(opensacred_rules::arts::DOMINATED));
        if confused || (foe.is_none() && (mind.turned || unseen)) {
            continue;
        }
        // Whether its target makes an art or a spell, which refuses its flight: the hero's art
        // under way, a creature's cast (#2497).
        let (target, aimed, target_makes, listed, targeted, target_size, target_level) = match foe {
            Some(foe) => match foes.get(&foe) {
                Some(&(at, casts, its_foe, size, _, _, level)) => {
                    (at, foe, casts, None, its_foe == Some(entity), size, level)
                }
                _ => {
                    debug!("ai: {entity} leaves its fight with {foe}, dead or gone");
                    mind.loses_foe();
                    mind.foe = None;
                    continue;
                }
            },
            None => (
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
            ),
        };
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
                comes_on: walk.comes_on(),
                runs: walk.runs(),
            }),
            striking,
            health: health.map(|health| (health.current, health.most)),
            target_makes,
            listed,
            targeted,
            hero_size: target_size,
            // On the ground outside a dungeon, where a crow fleeing takes off (#2291).
            outdoors: way.level.is_none() && !dungeon,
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
                .map_or(hero_level, |&(_, _, _, _, (level, _), ..)| level),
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
            paths::straight(here.xz(), hero.xz(), |cell| {
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.walkable_on(cell, at)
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
        // The type 56's straight way at its target, which its dash's decision asks (`0x4FCC80`,
        // the flag 0, #4133).
        sight.way = mind.creature == minds::DASHER
            && {
                let d = (hero - here).xz().length().round();
                d > minds::DASH_FROM && d < minds::DASH_TO
            }
            && walked();
        let stares = opensacred_rules::casts::stare(mind.creature).is_some();
        let demon = opensacred_rules::casts::big_demon(mind.creature);
        // A magician's friends within its reach of them, the first wounded and the first that
        // fights (#1854).
        let near: Vec<&(Entity, Vec3, bool, bool)> = friends
            .iter()
            .filter(|(friend, at, ..)| {
                *friend != entity
                    && (*at - here).xz().length() <= opensacred_rules::casts::FRIENDS_WITHIN
            })
            .collect();
        let wounded_friend = near
            .iter()
            .find(|(.., wounded, _)| *wounded)
            .map(|f| (f.0, f.1));
        let fighting_friend = near.iter().find(|(.., fights)| *fights).map(|f| (f.0, f.1));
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
            let sight_of_cast = opensacred_rules::minds::CastSight {
                now,
                at_hero: foe.is_none(),
                target_level: foe
                    .and_then(|foe| foes.get(&foe))
                    .map_or(hero_level, |&(_, _, _, _, (level, _), ..)| level),
                held: hero_held,
                // The hero of set 52's six pieces, whose holds may be turned (#3437).
                uncaged: foe.is_none()
                    && holding.is_some_and(|holding| holding.0.sets.turns_holds()),
                // The hero with a bow or a crossbow in a hand (`0x54A2A0`), or the Mage (the
                // type 3), by which a creature of the mark 4 takes its special the more
                // (#3263); a creature fought, none.
                ranged_target: foe.is_none()
                    && (holding.is_some_and(|holding| holding.0.ranged)
                        || kind.as_deref().is_some_and(|hero| hero.creature == MAGE)),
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
                fetzer: fetzers
                    .iter()
                    .find(|&&other| other != entity)
                    .map(|&other| attacked == Some(other)),
                // Whether its right hand holds an item, a minimummy's dagger (#2575).
                armed: arms.get(entity).is_ok_and(|arms| arms.right().is_some()),
                // A dryad of `0x20E` near its target, the point it may leap to (#2566).
                leap: dryads_leap(
                    (entity, &mind),
                    (here, target, target_size),
                    (way.level, &heights, &crowd, dungeon),
                    &mut minds.rng,
                ),
                group_strike: mind.group.and_then(|group| {
                    strikers
                        .iter()
                        .filter(|&&(other, of, ..)| other != entity && of == group)
                        .nth(1)
                        .map(|&(_, _, size, ..)| size)
                }),
                striker: mind.group.and_then(|group| {
                    strikers
                        .iter()
                        .filter(|&&(other, of, .., strikes)| {
                            other != entity && of == group && strikes
                        })
                        .nth(1)
                        .map(|&(_, _, size, at, _)| (at, size))
                }),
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
                    .is_some_and(|&(.., (_, led), _, _)| led),
                target_idle: foe.map_or(attacked.is_none() && making.is_none(), |foe| {
                    foes.get(&foe).is_some_and(|&(.., fights, _)| !fights)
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
        // A minimummy's blink to a point it may not stand on answers as no special does, so that
        // its melee decides on (`0x4D5F37`; docs/re/ai.md, "The other marks").
        let cast = cast.map(|order| {
            order.filter(|order| match *order {
                Pursues::BlinksTo(to) => {
                    let at = point(to, here.y);
                    heights.standing(at.x, at.z, way.level).is_some()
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
                .and_then(|&(_, _, _, _, (level, led), ..)| led.then_some(level)),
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
            }
            Pursues::StruckDown => {
                // It stops what it does (`0x54E6D0(1, 0)`) and takes the hero's sure strike, the
                // event 5 that it sends itself from the hero (`0x4E1157`).
                debug!("ai: {entity} would flee, struck down by the hero's set 58");
                commands.entity(entity).remove::<(Walk, Strikes)>();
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
                });
            }
            Pursues::Flees(to) => {
                debug!("ai: {entity} {:?} the hero", Why::Flees);
                // A crow that took off flies its flight (`0x4E1336`, #2291).
                let walk = if mind.flying {
                    Walk::fly(point(to, here.y), way.level, mind.fly)
                } else {
                    Walk::run(point(to, here.y), way.level, mind.run)
                };
                commands.entity(entity).insert(walk);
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
                // (`0x4E48F1`, `0x4E4940`).
                if !mind.ranged && !walked() {
                    let reaches = |to: Spot| way_to(here, way.level, to, &heights);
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
                    .insert(come_on(&mind, hero, way, runs, within));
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
                    // Backwards, facing the hero (#3948).
                    let walk = if mind.steps_back_runs(&mut minds.rng) {
                        Walk::run(to, way.level, mind.run)
                    } else {
                        Walk::to(to, way.level, mind.speed)
                    };
                    commands.entity(entity).insert(walk.backwards());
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
            // In the band, turned to the hero, it strikes, its walk to its place ended.
            Pursues::Strikes(choice) | Pursues::Pushes { choice, .. } => {
                transform.rotation = crate::hero::facing(hero - here);
                if let Some(choice) = choice {
                    let chains = std::mem::take(&mut mind.chains);
                    // A parry (`opensacred_rules::minds::parry`, #2487), at a target that fights
                    // (the hero attacking, a creature fighting) along its walk's line: it plays
                    // its defending clip once in place of the strike, neither striking nor
                    // speaking.
                    let target_fights = match foe {
                        Some(foe) => foes.get(&foe).is_some_and(|&(.., fighting, _)| fighting),
                        None => attacking,
                    };
                    if let Some(slot) = opensacred_rules::minds::parry(
                        chains,
                        target_fights,
                        walked,
                        || minds.rng.below(4),
                        clips.get(entity).ok().and_then(|npc| npc.defend_slot()),
                    ) {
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
                        .insert(Strikes::at(aimed, choice).opening(!chains));
                }
            }
            // Its strike refused by the attack's start, nearer than its band (#4582): turned to
            // its target, it parries where the parry takes it, else stands, its walk ended, and
            // decides again at its next update; it does not speak.
            Pursues::Refused => {
                transform.rotation = crate::hero::facing(hero - here);
                let chains = std::mem::take(&mut mind.chains);
                let target_fights = match foe {
                    Some(foe) => foes.get(&foe).is_some_and(|&(.., fighting, _)| fighting),
                    None => attacking,
                };
                if let Some(slot) = opensacred_rules::minds::parry(
                    chains,
                    target_fights,
                    walked,
                    || minds.rng.below(4),
                    clips.get(entity).ok().and_then(|npc| npc.defend_slot()),
                ) {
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
            // It stops where it stands, turns to the hero and shoots.
            Pursues::Shoots { choice, chain } => {
                let d = (hero - here).xz().length();
                debug!("ai: {entity} shoots at {aimed} from {d:.0}, its chain {chain:.1}");
                transform.rotation = crate::hero::facing(hero - here);
                // A shot speaks (`0x4DF06C`, #711).
                lines.write(crate::voices::Speak {
                    speaker: entity,
                    group: crate::voices::ATTACK,
                });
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
                commands.entity(entity).remove::<Walk>().insert(
                    Strikes::shot(aimed, choice, chain)
                        .bolts(bolt)
                        .firing(fires),
                );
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
            // The terror sprinter mage's aura while its key holds it, refused (`0x51D840`).
            // On itself, a spell refused while its key holds the caster (`0x51D840`); the stone
            // and the cage at a hero above their bound of levels (`0x51D90D`, #3239); one on an
            // enemy, on the ground or on the dead at a target on another level than its own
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
                }) || ((spell == opensacred_rules::casts::SPRINTERS_AURA
                    || opensacred_rules::casts::on_itself(spell))
                    && opensacred_rules::casts::refused_while_keyed(spell)
                    && effects.is_some_and(|effects| effects.holds_any(&[spell])))
                    || rules.as_deref().is_some_and(|rules| {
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
                // A heal or a shield on its friend (#1854), else at its target; Sharifa's heal on
                // the friend of the least share of health within 700, herself first (#1883).
                let friend = if spell == opensacred_rules::casts::HEAL
                    && mind.creature == opensacred_rules::casts::SHARIFA
                {
                    let own = health.map(|health| (entity, here, health.current, health.most));
                    let candidates: Vec<((Entity, Vec3), u32, u32)> = own
                        .into_iter()
                        .chain(allies.iter().copied().filter(|&(ally, at, ..)| {
                            ally != entity
                                && (at - here).xz().length()
                                    < opensacred_rules::casts::FRIENDS_WITHIN
                        }))
                        .map(|(who, at, current, most)| ((who, at), current, most))
                        .collect();
                    opensacred_rules::casts::least_share(&candidates)
                } else if spell == opensacred_rules::casts::HEAL {
                    wounded_friend
                } else {
                    fighting_friend
                };
                let (aimed, hero) = if opensacred_rules::casts::on_a_friend(spell) {
                    friend.unwrap_or((entity, here))
                } else if opensacred_rules::casts::on_itself(spell) {
                    (entity, here)
                } else if opensacred_rules::casts::mark_8(mind.creature)
                    && hero_followers.contains(&aimed)
                    && opensacred_rules::casts::at_the_hero((heros_place - here).xz().length())
                {
                    // A follower of the hero within 750 of the hero: at the hero (`0x4D6939`).
                    (the_hero, heros_place)
                } else {
                    (aimed, hero)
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
                    foes.get(&aimed).map_or(way.level, |&(.., level)| level)
                };
                // It faces its target as it casts (docs/decisions/arts.md, "A creature's every
                // cast faces its target"), and keeps its facing for one on itself.
                if (hero - here).xz().length() > f32::EPSILON {
                    transform.rotation = crate::hero::facing(hero - here);
                }
                if opensacred_rules::casts::on_a_friend(spell)
                    && opensacred_rules::arts::launch_refused(
                        2,
                        way.level,
                        (aimed != entity).then_some(friend_level),
                    )
                {
                    debug!("ai: {entity} would cast {spell} at {aimed} on another level, refused");
                    refused(&mut commands, entity, &mut mind, true);
                } else {
                    let d = (hero - here).xz().length();
                    debug!("ai: {entity} casts {spell} at {aimed} from {d:.0}");
                    commands.entity(entity).remove::<Walk>().insert(
                        crate::creature_casts::Casting::new(spell, variant, aimed, hero),
                    );
                }
            }
            // A hold that the hero's set 52 turns (#3437): cast toward the hero still, at the
            // caster itself or at the hero's nearest hostile; with none listed it casts nothing
            // (**hypothesis**: the launch test refuses an order at no creature), and no level's
            // test (**hypothesis**: the launch test lets the caster through).
            Pursues::HoldsTurned { spell, onto } => {
                transform.rotation = crate::hero::facing(hero - here);
                mind.orders(spell, true);
                let aimed = match onto {
                    opensacred_rules::casts::Turned::Caster => Some(entity),
                    opensacred_rules::casts::Turned::Nearest => nearest.hostiles.first().copied(),
                };
                if let Some(aimed) = aimed {
                    debug!("ai: {entity} casts {spell} toward the hero, turned onto {aimed}");
                    commands
                        .entity(entity)
                        .remove::<Walk>()
                        .insert(crate::creature_casts::Casting::new(spell, 0, aimed, hero));
                } else {
                    debug!("ai: {entity}'s {spell} turned onto no hostile of the hero");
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
                });
                if aimed == the_hero {
                    commands.queue(move |world: &mut World| {
                        world.write_message(crate::knock_down::Knock {
                            hero: aimed,
                            from: here,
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
                let to = point(to, here.y);
                let walk = if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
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
                    mind.mummy_blinked(now);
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
                commands
                    .entity(entity)
                    .insert(crate::npcs::Rearms::dagger());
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
            Pursues::Hides { from } => {
                // The first of its points on the ground that it may stand on, out of the hero's
                // straight line, with a path to it (`0x4D98A4`); with none it decides again.
                let found =
                    opensacred_rules::minds::hiding_points(spot(here), from).find_map(|to| {
                        let at = point(to, here.y);
                        let height = heights.standing(at.x, at.z, None)?;
                        // The creatures on the line stop it but its target (`0x4D9995`, #3360).
                        let seen = paths::straight(hero.xz(), at.xz(), |cell| {
                            heights.walkable_on(cell, None)
                                && !crowd.stops_but(cell, None, (entity, false), aimed)
                        });
                        (!seen && way_to(here, way.level, to, &heights))
                            .then_some(Vec3::new(at.x, height, at.z))
                    });
                // Finding nowhere to hide, it decides again at its next tick.
                if let Some(to) = found {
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
                        heights.walkable_on(cell, level)
                            && !crowd.stops_but(cell, level, (entity, false), the_hero)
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
                mind.druid_blinked(now);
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
                    .remove::<Walk>()
                    .insert(Rearms::bow(bow));
            }
        }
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
        Some(
            Pursues::Strikes(Some(_))
                | Pursues::Pushes {
                    choice: Some(_),
                    ..
                }
        )
    )
}

/// The point a dryad of `0x20E` near its target at `target` may leap to (`0x4D86BC`, #2566), none
/// for another creature or where none fits: one it may stand on, to which its straight way runs
/// clear of all but the creatures (the order's test, `0x4FD0F0`, its flag 1), but whose straight
/// way back to it some creature blocks (`0x4FCC80`, its flag 0; the target and itself aside),
/// and from which a way leads to its target (`0x4F7710`); each point tested from where it
/// stands, in a dungeon's sector or not (docs/decisions/ai.md, "The dryads' leap's search").
fn dryads_leap(
    (entity, mind): (Entity, &Mind),
    (here, target, target_size): (Vec3, Vec3, u32),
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
    let target_cell = paths::cell_of(target.x, target.z);
    let open = |cell| heights.walkable_on(cell, level);
    // Its leap's line flown over the water and the fences, its way back walked (`0x4D87E8`,
    // #3358).
    let flown = |cell| heights.flown_onto(cell, level, dungeon);
    opensacred_rules::casts::leap_point(spot(here), rng, |to| {
        let at = Vec2::new(to.x, to.y);
        heights.standing(at.x, at.y, level).is_some()
            && paths::straight(here.xz(), at, flown)
            && !paths::straight(at, here.xz(), |cell| {
                open(cell) && (cell == target_cell || !crowd.stops(cell, level, entity, false))
            })
            && way_to(point(to, here.y), level, spot(target), heights)
    })
}

/// A walk or a run at the hero at `hero`, stopping within `within` of it, in the band.
fn come_on(mind: &Mind, hero: Vec3, way: &InTheWay, runs: bool, within: f32) -> Walk {
    let walk = if runs {
        Walk::run(hero, way.level, mind.run)
    } else {
        Walk::to(hero, way.level, mind.speed)
    };
    walk.within(within).coming_on()
}

/// How near its point a caster's run about its target ends (`0x4D51ED`, #1852).
const STROLL_WITHIN: f32 = 20.0;
