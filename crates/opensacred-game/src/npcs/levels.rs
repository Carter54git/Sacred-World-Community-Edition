//! The creatures' levels and experience: the bosses and champions levelled at their first fight
//! ([`first_fight`]), a killer's experience ([`earn`], [`take_experience`], [`mount_earns`]), a
//! follower's, a raised creature's and a script's levels ([`level_follower`], [`raised_level`],
//! [`state_level`]), a `SetCV`'s values ([`set_values`]), and the values made anew at a level
//! ([`relevel`], [`refit`], [`repace`]).

use super::*;

/// Levels each boss, champion or creature of a champion's levelling still unfought
/// (`fight::Unfought`) at its first strike or hit, as the hit is sent and before it is resolved
/// (`0x56B130` for both sides, `0x550E50`, #630), or a boss's or champion's at its decision at
/// range by the hero whatever its target (`fight::DecidesAtRange`): its opponent's level, a
/// creature's or the hero's, plus `LevelUpBoss` or `LevelUpChamp`, held within the levels of the
/// sector it stands in, then through the difficulty's scaling with the survival counter and the
/// hero's sets' part where its opponent is the hero (`0x5510C5`, #1761;
/// `opensacred_rules::fight::Rank::level`); its health refilled to its new most, its items held
/// and worn made again at its new level, and its attack, defence, damage, resistances,
/// regeneration and pace made anew.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(super) fn first_fight(
    mut commands: Commands,
    (mut hits, mut decisions): (
        MessageReader<fight::Hit>,
        MessageReader<fight::DecidesAtRange>,
    ),
    npcs: Option<Res<Npcs>>,
    (experience, played): (Res<fight::Experience>, Option<Res<drops::Survival>>),
    heroes: Query<Option<&fight::Holding>, With<hero::Body>>,
    levels: Query<&fight::Health, Without<fight::Unfought>>,
    mut unfought: Query<(
        &fight::Unfought,
        &fight::Ranked,
        &Transform,
        &mut ai::Mind,
        &mut fight::Health,
        &mut fight::Combat,
        &mut Arms,
        &mut Npc,
        Option<&crate::effects::Effects>,
    )>,
) {
    let Some(npcs) = npcs else {
        return;
    };
    let mut levelled = HashSet::new();
    let fights: Vec<(Entity, Entity)> = hits
        .read()
        .flat_map(|hit| [(hit.attacker, hit.target), (hit.target, hit.attacker)])
        .chain(
            decisions
                .read()
                .map(|decision| (decision.creature, decision.hero)),
        )
        .collect();
    for (who, opponent) in fights {
        if levelled.contains(&who) || !unfought.contains(who) {
            continue;
        }
        // The survival counter counts against a player alone (`0x5510D1`).
        let opponent = if let Ok(holding) = heroes.get(opponent) {
            let time = played
                .as_deref()
                .map_or_else(fight::Played::default, |played| played.time(holding));
            (experience.level, time)
        } else if let Ok(health) = levels.get(opponent) {
            (health.level, fight::Played::default())
        } else if let Ok((.., health, _, _, _, _)) = unfought.get(opponent) {
            (health.level, fight::Played::default())
        } else {
            continue;
        };
        let Ok((
            unfought,
            rank,
            transform,
            mut mind,
            mut health,
            mut combat,
            mut arms,
            mut npc,
            effects,
        )) = unfought.get_mut(who)
        else {
            continue;
        };
        let here = transform.translation;
        let (x, y) = paths::cell_of(here.x, here.z);
        let side = i32::try_from(SIDE).unwrap_or(64);
        let at = (
            u32::try_from(x.div_euclid(side)).unwrap_or(0),
            u32::try_from(y.div_euclid(side)).unwrap_or(0),
        );
        let values = npcs.values.get(&at).copied().unwrap_or_default();
        let rules = &npcs.fight;
        let grade = rank.0.level(1, opponent, &values, unfought.big, rules);
        let creature = mind.creature;
        let mut dice = spawning::Rng::of(
            u32::try_from(x).unwrap_or(0),
            u32::try_from(y).unwrap_or(0),
            usize::try_from(creature).unwrap_or(0),
        );
        // Its items, held and worn, made again at the new level in the order its making made
        // them.
        for (held, values) in &mut arms.holding {
            *values = npcs
                .items
                .make_or_kept(held.item, grade, (rules.difficulty(), 0), &mut dice);
        }
        for (item, _, values) in &mut arms.worn {
            *values = npcs
                .items
                .make_or_kept(*item, grade, (rules.difficulty(), 0), &mut dice);
        }
        let regenerates = relevel(
            grade,
            rank.0,
            (&mut *mind, &mut *health, &mut *combat, &mut *npc),
            &arms,
            rules,
            &effects
                .map(crate::effects::Effects::list)
                .unwrap_or_default(),
        );
        // The level's setter starts its experience anew at its level (#690); the levelling
        // marks it as fled (`0x550E50`, #4365).
        mind.levelled();
        commands
            .entity(who)
            .remove::<(fight::Unfought, fight::Points)>()
            .insert(regenerates);
        levelled.insert(who);
        bevy::log::info!(
            "npcs: {who}, a {creature} of rank {:?}, levelled at its first fight to {grade} by \
             its opponent's {} and {} % of the survival counter, health {}",
            rank.0,
            opponent.0,
            opponent.1.per_cent(),
            health.most
        );
    }
}

/// Gives each creature that killed another the victim's experience (the event `0x10D`,
/// `0x5311F5`, #690) through `addExperience` (`0x57E160`): `0x57D860`'s experience of the victim
/// at the killer's level, twice or 1.5 times for a boss or a champion, which the killer takes
/// ([`take_experience`]); then the same, whole, to the creature its slot 18 (`+0x1EC`) links it
/// with, its mount where it rides, else a ridden horse's rider, the hero too (`0x5319B1`–`0x531A37`;
/// docs/re/fight.md, "The mount's and the rider's share", #4414), so that the trample's kill goes
/// to the horse and its rider alike (#4355). The hero's mount takes what the hero takes of its own
/// kills ([`mount_earns`], #3393); a follower of the hero earns nothing by a strike's kill, which
/// goes to the hero (`fight::resolve`, #3394), and its own by a sudden death's
/// (`fight::die_suddenly`); a blue potion's effect adds to the kill's experience (#1353). A
/// player's hero killed gives its fixed amount as it is (`Kill::fixed`, `0x533578`–`0x53359A`), and
/// an Underworld hunter's hunted one its own (`opensacred_rules::fight::hunters_experience`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(crate) fn earn(
    mut commands: Commands,
    mut kills: MessageReader<fight::Kill>,
    (npcs, mut experience): (Option<Res<Npcs>>, Option<ResMut<fight::Experience>>),
    (links, heroes, followed): (
        Query<(Option<&crate::riding::Seat>, Option<&crate::riding::Ridden>)>,
        Query<(), With<hero::Body>>,
        Query<(), With<crate::followers::Follower>>,
    ),
    mut takers: Query<Taker>,
) {
    let Some(npcs) = npcs else {
        return;
    };
    let rules = &npcs.fight;
    for kill in kills.read().filter(|kill| kill.earns) {
        let victim = takers
            .get(kill.victim)
            .ok()
            .map(|(_, _, _, mind, ..)| (mind.creature, mind.flags));
        let Ok((_, _, _, mind, health, _, _, _, effects, _)) = takers.get(kill.killer) else {
            continue;
        };
        // An Underworld hunter's kill of its hunted one, a fixed amount where both pass the
        // gates; the pair are foes whatever their sides (`minds::hostile`), the killer alive.
        let hunted = victim.and_then(|(creature, flags)| {
            opensacred_rules::fight::hunters_experience(
                (
                    mind.creature,
                    health.level,
                    mind.flags,
                    followed.contains(kill.killer),
                ),
                (creature, flags, followed.contains(kill.victim)),
                health.current > 0,
                rules.difficulty(),
            )
        });
        let earned = kill.fixed.or(hunted).unwrap_or_else(|| {
            // A blue potion's effect adds to it (#1353).
            let bonus = effects.map_or(0.0, |effects| {
                opensacred_rules::potions::mentored(&effects.list())
            });
            fight::experience_with(
                kill.worth.0,
                kill.level,
                health.level,
                rules,
                // A creature's count vector is the dummy: no set's share (`0x57DDE3`).
                (bonus, 0.0),
                kill.rank,
            )
        });
        take_experience(&mut commands, &mut takers, (kill.killer, earned), &npcs);
        let Some(linked) = links.get(kill.killer).ok().and_then(|(seat, ridden)| {
            seat.and_then(crate::riding::Seat::ridden)
                .or_else(|| ridden.map(|ridden| ridden.rider))
        }) else {
            continue;
        };
        if heroes.contains(linked) {
            if let Some(experience) = experience.as_deref_mut() {
                let grew = experience.add(u64::from(earned), rules);
                bevy::log::info!(
                    "npcs: the hero takes {earned} experience of its horse {}'s kill, {} in all",
                    kill.killer,
                    experience.points
                );
                if grew {
                    bevy::log::info!("npcs: the hero reaches level {}", experience.level);
                }
            }
        } else {
            take_experience(&mut commands, &mut takers, (linked, earned), &npcs);
        }
    }
}

/// What a creature that takes experience is made of ([`take_experience`]).
pub(super) type Taker = (
    Option<&'static mut fight::Points>,
    Option<&'static fight::Ranked>,
    &'static Transform,
    &'static mut ai::Mind,
    &'static mut fight::Health,
    &'static mut fight::Combat,
    &'static Arms,
    &'static mut Npc,
    Option<&'static crate::effects::Effects>,
    Has<crate::riding::Horse>,
);

/// Gives the creature `entity` the experience `amount` (`addExperience`, `0x57E160`): added to its
/// points, which start at its level's start (`fight::Points`). Once they pass its level's end, the
/// level's setter (`0x564D60`, with `a` 1 and `b` 0) gives it their level held at the sector it
/// stands in (`opensacred_rules::fight::Rank::held`), a horse's at 250 alone (`0x5654EB`,
/// `opensacred_rules::fight::held_level`), and makes its values anew with its health refilled, its
/// items as they are, even where the hold keeps its level, as the original's does at each such
/// kill, and bursts it into its sparks (`0x57F4FF`, `level_sparks`, #2762).
pub(super) fn take_experience(
    commands: &mut Commands,
    takers: &mut Query<Taker>,
    (entity, amount): (Entity, u32),
    npcs: &Npcs,
) {
    let Ok((
        points,
        ranked,
        transform,
        mut mind,
        mut health,
        mut combat,
        arms,
        mut npc,
        effects,
        horse,
    )) = takers.get_mut(entity)
    else {
        return;
    };
    let rules = &npcs.fight;
    let from = health.level;
    let mut sum = points
        .as_deref()
        .map_or_else(|| fight::level_start(from), |points| points.0);
    let reached = fight::creature_earns(&mut sum, from, u64::from(amount));
    match points {
        Some(mut points) => points.0 = sum,
        None => {
            commands.entity(entity).insert(fight::Points(sum));
        }
    }
    bevy::log::info!(
        "npcs: {entity}, a {} of level {from}, earns {amount} experience, {sum} in all",
        mind.creature
    );
    let Some(reached) = reached else {
        return;
    };
    let rank = ranked.map_or(fight::Rank::Common, |ranked| ranked.0);
    let grade = if horse {
        opensacred_rules::fight::held_level(reached, None, mind.creature, true, rules)
    } else {
        let values = npcs.values.get(&sector_of(transform.translation));
        rank.held(reached, values, mind.creature, mind.big, rules)
    };
    let regenerates = relevel(
        grade,
        rank,
        (&mut *mind, &mut *health, &mut *combat, &mut *npc),
        arms,
        rules,
        &effects
            .map(crate::effects::Effects::list)
            .unwrap_or_default(),
    );
    commands
        .entity(entity)
        .insert((regenerates, crate::level_sparks::Rises));
    bevy::log::info!(
        "npcs: {entity}, a {} of level {from}, reaches the level {reached} by its experience, \
         held at {grade}, health {}",
        mind.creature,
        health.most
    );
}

/// Gives the horse that the hero rides, where it rides one, the experience `amount` that the hero
/// took of a kill, whole, by the same `addExperience` (`0x5319B1`–`0x531A37`; docs/re/fight.md,
/// "The mount's and the rider's share", #3393): added to its points, and once they pass its
/// level's end the level of its points, held at 250 alone and not by its sector (`0x564D60` at
/// `0x5654EB`, `opensacred_rules::fight::held_level`), its values made anew and its health
/// refilled, with the level's sparks.
pub(crate) fn mount_earns(world: &mut bevy::prelude::World, amount: u32) {
    let horse = world
        .query_filtered::<&crate::riding::Seat, bevy::prelude::With<hero::Body>>()
        .iter(world)
        .next()
        .and_then(crate::riding::Seat::ridden);
    let Some(horse) = horse.filter(|_| world.contains_resource::<Npcs>()) else {
        return;
    };
    world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let rules = &npcs.fight;
        let mut horses = world.query::<(
            Option<&mut fight::Points>,
            (&mut ai::Mind, &mut fight::Health, &mut fight::Combat),
            (&Arms, &mut Npc),
            Option<&crate::effects::Effects>,
        )>();
        let Ok((points, (mut mind, mut health, mut combat), (arms, mut npc), effects)) =
            horses.get_mut(world, horse)
        else {
            return;
        };
        let from = health.level;
        let mut sum = points
            .as_deref()
            .map_or_else(|| fight::level_start(from), |points| points.0);
        let reached = fight::creature_earns(&mut sum, from, u64::from(amount));
        let had = points.is_some();
        if let Some(mut points) = points {
            points.0 = sum;
        }
        let creature = mind.creature;
        let raised = reached.map(|reached| {
            let grade =
                opensacred_rules::fight::held_level(reached, None, mind.creature, true, rules);
            let regenerates = relevel(
                grade,
                fight::Rank::Common,
                (&mut *mind, &mut *health, &mut *combat, &mut *npc),
                arms,
                rules,
                &effects
                    .map(crate::effects::Effects::list)
                    .unwrap_or_default(),
            );
            (grade, regenerates, health.most)
        });
        let mut entity = world.entity_mut(horse);
        if !had {
            entity.insert(fight::Points(sum));
        }
        bevy::log::info!(
            "npcs: the hero's horse {horse}, a {creature} of level {from}, earns {amount} \
             experience with its rider, {sum} in all"
        );
        if let Some((grade, regenerates, most)) = raised {
            entity.insert((regenerates, crate::level_sparks::Rises));
            bevy::log::info!(
                "npcs: the hero's horse {horse} reaches the level {grade}, health {most}"
            );
        }
    });
}

/// Sets the level of the follower `entity` as the hero of level `hero` sets it (#2896): at its
/// hire `always` (`sdk_HIRE`, `0x54D14C`), else only where it stands below the hero's level
/// scaled, as the hero's own setting of its level raises the followers it keeps (`0x564D60` at
/// its end): the level of [`opensacred_rules::fight::follower_level`], held by its own sector,
/// its values made anew at it as the level's setter makes them, its items as they are.
pub(crate) fn level_follower(
    world: &mut bevy::prelude::World,
    entity: Entity,
    hero: u32,
    always: bool,
) {
    world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let rules = &npcs.fight;
        let mut creatures = world.query::<(
            &Transform,
            (&mut ai::Mind, &mut fight::Health, &mut fight::Combat),
            (&Arms, &mut Npc),
            (Option<&fight::Ranked>, Option<&crate::effects::Effects>),
        )>();
        let Ok((transform, (mut mind, mut health, mut combat), (arms, mut npc), (ranked, effects))) =
            creatures.get_mut(world, entity)
        else {
            return;
        };
        if !always && health.level >= opensacred_rules::fight::scaled_level(hero, rules) {
            return;
        }
        let rank = ranked.map_or(fight::Rank::Common, |ranked| ranked.0);
        let values = npcs.values.get(&sector_of(transform.translation));
        let grade = opensacred_rules::fight::follower_level(
            hero,
            (rank, mind.creature, mind.big),
            values,
            rules,
        );
        let from = health.level;
        let regenerates = relevel(
            grade,
            rank,
            (&mut *mind, &mut *health, &mut *combat, &mut *npc),
            arms,
            rules,
            &effects
                .map(crate::effects::Effects::list)
                .unwrap_or_default(),
        );
        let creature = mind.creature;
        world.entity_mut(entity).insert(regenerates);
        bevy::log::info!(
            "npcs: the follower {entity}, a {creature} of level {from}, set to {grade} by the \
             hero's {hero}"
        );
    });
}

/// Sets the level of the creature `entity` that the Vampiress's awakening raises to `grade`
/// up to 250 (`0x564D60(…, 1, 1)` at `0x51114A`; docs/re/arts.md, "The Vampiress's", #3140): a
/// boss common, the hire's mask taking its bit (`+0x1F4` `0x80000`), a champion still one (its
/// `+0x2B8` bit `0x40` untouched); its values made anew at it as the level's setter makes them,
/// its health filled, its items as they are.
pub(crate) fn raised_level(world: &mut bevy::prelude::World, entity: Entity, grade: u32) {
    world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let rules = &npcs.fight;
        let mut creatures = world.query::<(
            (&mut ai::Mind, &mut fight::Health, &mut fight::Combat),
            (&Arms, &mut Npc),
            (Option<&mut fight::Ranked>, Option<&crate::effects::Effects>),
        )>();
        let Ok(((mut mind, mut health, mut combat), (arms, mut npc), (ranked, effects))) =
            creatures.get_mut(world, entity)
        else {
            return;
        };
        let mut rank = ranked
            .as_deref()
            .map_or(fight::Rank::Common, |ranked| ranked.0);
        if rank == fight::Rank::Boss {
            rank = fight::Rank::Common;
            if let Some(mut ranked) = ranked {
                ranked.0 = rank;
            }
        }
        let regenerates = relevel(
            grade.min(opensacred_rules::fight::MOST_LEVEL),
            rank,
            (&mut *mind, &mut *health, &mut *combat, &mut *npc),
            arms,
            rules,
            &effects
                .map(crate::effects::Effects::list)
                .unwrap_or_default(),
        );
        world.entity_mut(entity).insert(regenerates);
    });
}

/// Gives the creatures in the world of each name of `values` the base attribute of its index at
/// its value, as the play's `SetCV`s do (`0x48DF30`, [`Npcs::revalue`]; docs/re/netscript.md,
/// "`SetCV`"; #3873): their values made anew at their level from their base attributes, as the
/// level's setter makes them ([`relevel`]), and their health kept at its share of their new most
/// ([`kept_share`]).
pub(super) fn set_values(world: &mut bevy::prelude::World, values: &[(String, usize, u8)]) {
    world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let rules = &npcs.fight;
        let mut creatures = world.query_filtered::<(
            Entity,
            &ScriptName,
            &Transform,
            (&mut ai::Mind, &mut fight::Health, &mut fight::Combat),
            (&mut Arms, &mut Npc),
            (&fight::Ranked, Option<&crate::effects::Effects>),
        ), Without<Dies>>();
        let mut made = Vec::new();
        for (
            entity,
            named,
            transform,
            (mut mind, mut health, mut combat),
            (mut arms, mut npc),
            (ranked, effects),
        ) in creatures.iter_mut(world)
        {
            let mut set = false;
            for (_, attribute, value) in values.iter().filter(|(name, ..)| *name == named.0) {
                if let Some(slot) = arms.base.0.attributes.get_mut(*attribute) {
                    *slot = *value;
                    set = true;
                }
            }
            if !set {
                continue;
            }
            let (current, most) = (health.current, health.most);
            let horse = mind.class == opensacred_rules::horses::CLASS;
            let grade = if horse {
                opensacred_rules::fight::held_level(health.level, None, mind.creature, true, rules)
            } else {
                let values = npcs.values.get(&sector_of(transform.translation));
                ranked
                    .0
                    .held(health.level, values, mind.creature, mind.big, rules)
            };
            let regenerates = relevel(
                grade,
                ranked.0,
                (&mut mind, &mut health, &mut combat, &mut npc),
                &arms,
                rules,
                &effects
                    .map(crate::effects::Effects::list)
                    .unwrap_or_default(),
            );
            health.current = kept_share(current, most, health.most);
            bevy::log::info!(
                "npcs: the scripts set {}'s base attributes to {:?}, its health {}/{}",
                named.0,
                arms.base.0.attributes,
                health.current,
                health.most
            );
            made.push((entity, regenerates));
        }
        for (entity, regenerates) in made {
            world.entity_mut(entity).insert(regenerates);
        }
    });
}

/// Gives the creature `entity`, in the world, the level of a `SetNPCState`'s or a
/// `SetGroupState`'s `0x1F`, `tag`, as the original's records give it to one in the world
/// (`0x461540` at `0x46213D`; docs/re/spawning.md, "`SetNPCState`'s level"; #2894, #2966): 1000
/// makes it a boss of the marker level 1 (clearing `mind.fled`), levelled by the hero at once
/// with its items remade where it is hostile to the hero, as one made so is (`fight::Rank::level`,
/// docs/decisions/fight.md, "Bosses and champions levelled when made"), else waiting for its first
/// fight (`fight::Unfought`); any other level as the level's setter takes it for its current rank
/// and `big` flag (`opensacred_rules::fight::Rank::tagged`); its values made anew at it, its items
/// as they are.
pub(crate) fn state_level(world: &mut bevy::prelude::World, entity: Entity, tag: u32) {
    if tag == 0 {
        return;
    }
    let hero = world
        .get_resource::<fight::Experience>()
        .map_or(fight::HERO_LEVEL, |experience| experience.level);
    let mut heroes = world.query_filtered::<&fight::Holding, With<hero::Body>>();
    let time = {
        let world = &*world;
        let holding = heroes.iter(world).next();
        world
            .get_resource::<drops::Survival>()
            .map_or_else(fight::Played::default, |played| played.time(holding))
    };
    world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let rules = &npcs.fight;
        let mut creatures = world.query::<(
            &Transform,
            (
                Option<&mut ai::Mind>,
                Option<&mut Stashed>,
                Option<&mut Corpse>,
                Has<Dies>,
            ),
            (&mut fight::Health, &mut fight::Combat),
            (&mut Arms, &mut Npc),
            (&mut fight::Ranked, Option<&crate::effects::Effects>),
        )>();
        let Ok((
            transform,
            (mind, stashed, corpse, dead),
            (mut health, mut combat),
            (mut arms, mut npc),
            (mut ranked, effects),
        )) = creatures.get_mut(world, entity)
        else {
            return;
        };
        let Some(mind) = mind
            .map(bevy::prelude::Mut::into_inner)
            .or_else(|| stashed.map(|s| &mut s.into_inner().mind))
        else {
            return;
        };
        let sector_values = npcs.values.get(&sector_of(transform.translation)).copied();
        let boss = tag == fight::BOSS_TAG;
        let waits = boss && !minds::hostile_to_heroes(mind.side, mind.creature);
        let (rank, grade) = if boss {
            let rank = fight::Rank::Boss;
            let grade = if waits {
                mind.unlevelled();
                1
            } else {
                mind.levelled();
                let values = sector_values.unwrap_or_default();
                let grade = rank.level(1, (hero, time), &values, mind.big, rules);
                let here = transform.translation;
                let (x, y) = paths::cell_of(here.x, here.z);
                let mut dice = spawning::Rng::of(
                    u32::try_from(x).unwrap_or(0),
                    u32::try_from(y).unwrap_or(0),
                    usize::try_from(mind.creature).unwrap_or(0),
                );
                for (held, values) in &mut arms.holding {
                    *values = npcs.items.make_or_kept(
                        held.item,
                        grade,
                        (rules.difficulty(), 0),
                        &mut dice,
                    );
                }
                for (item, _, values) in &mut arms.worn {
                    *values =
                        npcs.items
                            .make_or_kept(*item, grade, (rules.difficulty(), 0), &mut dice);
                }
                grade
            };
            (rank, grade)
        } else {
            let horse = mind.class == HORSES_CLASS;
            let grade = ranked
                .0
                .tagged(
                    tag,
                    sector_values.as_ref(),
                    mind.creature,
                    (horse, mind.big),
                    rules,
                )
                .unwrap_or(health.level);
            (ranked.0, grade)
        };
        ranked.0 = rank;
        let from = health.level;
        let regenerates = relevel(
            grade,
            rank,
            (mind, &mut *health, &mut *combat, &mut *npc),
            &arms,
            rules,
            &effects
                .map(crate::effects::Effects::list)
                .unwrap_or_default(),
        );
        if dead {
            health.current = 0;
            if let Some(mut corpse) = corpse {
                corpse.flags = mind.flags;
            }
        }
        let (creature, big) = (mind.creature, mind.big);
        let mut made = world.entity_mut(entity);
        made.insert(regenerates);
        if waits {
            made.insert(fight::Unfought { big });
        } else if boss {
            made.remove::<(fight::Unfought, fight::Points)>();
        }
        bevy::log::info!(
            "npcs: the scripts set {entity}, a {creature} of level {from}, to {grade} as a \
             {rank:?} by its level {tag}"
        );
    });
}

/// The sector that the point `here` of the world stands in.
pub(super) fn sector_of(here: Vec3) -> (u32, u32) {
    let (x, y) = paths::cell_of(here.x, here.z);
    let side = i32::try_from(SIDE).unwrap_or(64);
    (
        u32::try_from(x.div_euclid(side)).unwrap_or(0),
        u32::try_from(y.div_euclid(side)).unwrap_or(0),
    )
}

/// Makes a creature's values anew at its level `grade` and of its rank `rank`, as the level's
/// setter does (`0x564D60` and its recomputation `0x5796A0`): its skills, its most health with its
/// health refilled to it, its attack, defence, damage, resistances and pace with its items as
/// they are and its effects `effects`, its hits' share, and its regeneration, which it returns.
pub(super) fn relevel(
    grade: u32,
    rank: fight::Rank,
    (mind, health, combat, npc): (
        &mut ai::Mind,
        &mut fight::Health,
        &mut fight::Combat,
        &mut Npc,
    ),
    arms: &Arms,
    rules: &fight::Rules,
    effects: &[Effect],
) -> fight::Regenerates {
    let factor = rank.health(mind.creature, mind.class, rules);
    let most = arms.most_health((grade, mind.class), factor, rules);
    *health = fight::Health {
        current: most,
        most,
        level: grade,
    };
    mind.level = grade;
    fight::Regenerates::new(refit(arms, grade, rules, effects, (mind, combat, npc)))
}

/// Gives an NPC the pace `pace` and effect 15 time factor `time`, scaling its walk, run and flight
/// speeds by `pace * time` (`0x4F75F0`, `0x537160`; docs/re/movement.md, "The speed"): a zero
/// effective scale keeps the speeds before it, from which a non-zero scale makes them anew
/// (#4113). `npc.pace` keeps `pace` alone so gait clips scaled by `npc.pace` are slowed only once
/// by `npc_time::slow` (#6120).
pub(crate) fn repace(mind: &mut ai::Mind, npc: &mut Npc, pace: f32, time: f32) {
    let old = npc.pace * npc.time;
    let new = pace * time;
    let (before, speeds) = match npc.stilled {
        Some(stilled) if old <= f32::EPSILON => stilled,
        _ => (old, [mind.speed, mind.run, mind.fly]),
    };
    if new <= f32::EPSILON {
        npc.stilled = Some((before, speeds));
        [mind.speed, mind.run, mind.fly] = [0.0; 3];
    } else {
        npc.stilled = None;
        let ratio = new / before.max(f32::EPSILON);
        [mind.speed, mind.run, mind.fly] = speeds.map(|speed| speed * ratio);
    }
    npc.pace = pace;
    npc.time = time;
}

/// Makes an NPC's attack, defence, damage, resistances and pace anew at its level `grade` with
/// its effects `effects` (#763), its walk and run by its new pace and time factor, as
/// [`rearm`] makes them with its weapons, and its hits' share; returns its regeneration's value
/// with them.
pub(crate) fn refit(
    arms: &Arms,
    grade: u32,
    rules: &fight::Rules,
    effects: &[Effect],
    (mind, combat, npc): (&mut ai::Mind, &mut fight::Combat, &mut Npc),
) -> f32 {
    let (values, hits) = arms.fight_with(grade, rules, effects);
    // Keep pure computed pace (`0x585070`) separate from effect 15's time factor (`0x537160`) so
    // `npc_time::slow` does not double-scale gait clips (#6120).
    let pace = values.0.pace_factor();
    let time = opensacred_rules::fight::time_factor(effects);
    repace(mind, npc, pace, time);
    npc.hits = hits;
    *combat = values;
    let skills = fight::skills(&arms.base, grade, arms.plain);
    opensacred_rules::fight::regeneration_with(&arms.base, grade, &skills, effects, rules)
}

/// Recomputes `entity`'s fight values, pace and regeneration at its current level (`0x5796A0` at
/// `0x462BA3` after a `SetNPCState` without a level tag).
pub(crate) fn refit_entity(world: &mut bevy::prelude::World, entity: Entity) {
    if !world.contains_resource::<Npcs>() {
        return;
    }
    let regeneration = world.resource_scope(|world, npcs: bevy::prelude::Mut<Npcs>| {
        let mut creatures = world.query::<(
            &fight::Health,
            &mut ai::Mind,
            &mut fight::Combat,
            &Arms,
            &mut Npc,
            Option<&crate::effects::Effects>,
        )>();
        let Ok((health, mut mind, mut combat, arms, mut npc, effects)) =
            creatures.get_mut(world, entity)
        else {
            return None;
        };
        let list = effects
            .map(crate::effects::Effects::list)
            .unwrap_or_default();
        Some(refit(
            arms,
            health.level,
            &npcs.fight,
            &list,
            (&mut *mind, &mut *combat, &mut *npc),
        ))
    });
    if let Some(regeneration) = regeneration
        && let Ok(mut creature) = world.get_entity_mut(entity)
    {
        creature.insert(fight::Regenerates::new(regeneration));
    }
}
