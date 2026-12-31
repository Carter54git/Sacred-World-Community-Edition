//! What a save keeps of the creatures, and puts back at a load (docs/re/saves.md): the sectors' kept
//! creatures ([`Creatures`], [`creatures`]), the hero's followers ([`Following`], [`following`],
//! [`follow_again`]), the dead's bodies ([`SavedBody`], [`bodies`], [`lay_again`]), the
//! changelings' animals ([`SavedAnimal`], [`animals`]), the hero's own horse ([`mount_of`],
//! [`mount_again`]) and the objects that their sectors place no more ([`place_again`]).

use super::*;

/// What the sectors keep of their creatures as a save keeps it (#1959; the original's object
/// manager keeps every creature, alive and dead, `0x602300`; docs/decisions/spawning.md,
/// "Sectors' fills kept through a save"): [`Kept`] with the creatures of the
/// sectors in the world gone as [`keep`] notes them going with their sectors, so that a load puts
/// them back as their sectors come in, but for the hero's followers, which go with the hero
/// ([`Following`]), the bodies that their dialogues hold lying where they fell (#2457); and the
/// placements of the living and lying kept ones as the play left them (a weapon chosen anew, the
/// death's functions left, a `RegionChange`'s type), by index; the queues of the kept ones that
/// the scripts' anim mode gave steps to take, in the world or away from it (#2890, #5300), and
/// what the kept ones away or beyond the sectors that a load brings in did ([`Left`], #5293),
/// which they take again as their sectors bring them back.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Creatures {
    pub(super) kept: Kept,
    #[serde(with = "crate::saves::fixed::pairs")]
    pub(super) placements: Vec<(usize, Placement)>,
    #[serde(with = "crate::saves::fixed::pairs")]
    pub(super) queues: Vec<(usize, SavedQueue)>,
    #[serde(default, with = "crate::saves::fixed::pairs")]
    pub(super) left: Vec<(usize, Left)>,
    /// The `Enter` creatures of the sectors in the world, by their placements: where each stood,
    /// or none where it was killed (#3761), as the original's sectors of the bit `0x800` run no
    /// `Enter` at a load and their creatures come back from the save as they stood (docs/re/
    /// saves.md, "The file").
    #[serde(with = "crate::saves::fixed::pairs")]
    pub(super) entered: Vec<(usize, Option<Stood>)>,
}

/// The creatures as a save keeps them ([`Creatures`]); none without the NPCs.
pub fn creatures(world: &mut bevy::prelude::World) -> Option<Creatures> {
    let entered = entered_of(world);
    let hero = crate::doings::hero_at(world);
    let mut standing = world.query_filtered::<(
        Entity,
        &Placed,
        (
            &Transform,
            Option<&crowd::InTheWay>,
            Option<&crate::riding::Ridden>,
            Option<&Corpse>,
            Option<&crate::spells::Changed>,
        ),
        Option<&fight::Health>,
        (Has<Dies>, Has<Talk>),
        (Option<&OnDeath>, Option<&ScriptQueue>),
        (
            Has<crate::followers::Follower>,
            Has<crate::riding::OwnHorse>,
            Has<RisesAgain>,
            Has<crate::undead::Marked>,
        ),
    ), Without<Remade>>();
    let world = &*world;
    let npcs = world.get_resource::<Npcs>()?;
    let heights = world.get_resource::<Heights>();
    let now = world
        .get_resource::<Time<bevy::time::Real>>()
        .map_or(0.0, Time::<bevy::time::Real>::elapsed_secs_f64);
    let mut placements: HashMap<usize, Placement> = HashMap::new();
    let mut queues = Vec::new();
    let mut left = Vec::new();
    let mut gone = Vec::new();
    for (
        entity,
        placed,
        (at, way, ridden, corpse, changed),
        health,
        (dying, talk),
        (on_death, queue),
        (follows, owned, rises, marked),
    ) in standing.iter(world)
    {
        let way = way.or_else(|| changed.map(crate::spells::Changed::way));
        let Some(level) = level_of(way, ridden, corpse) else {
            continue;
        };
        let stood = stood_of(
            (at, level),
            health,
            (dying, body_held(talk, corpse)),
            heights,
        )
        .map(|stood| Stood { marked, ..stood });
        // A kept one leaves the death's functions it still has, as [`keep`] notes them, and the
        // scripts' mark to rise again as a hero's strike may have cleared it or Sharifa taken it
        // (`fight::marked_after`, #3294).
        if let Source::Kept(index) = placed.source
            && let Some(placement) = npcs.placements.get(index)
            && stood.is_some()
        {
            let on_death = on_death.map(|on_death| on_death.0.clone());
            let placement = Placement {
                on_death: on_death.unwrap_or_default(),
                rises,
                ..placement.clone()
            };
            placements.insert(index, placement);
        }
        // A living follower goes with the hero ([`following`]), and so does its own horse
        // ([`mount_of`], #2301), its placement kept out; a follower's body lies where it fell,
        // as quest 61's Shareefa (#2457).
        if (follows || owned) && stood.is_some_and(|stood| !stood.lies()) {
            continue;
        }
        // Its queue's steps, which it takes again as it comes back (#2890), and what it does
        // where the load's sectors do not bring it back, which a load's resume gives it else
        // (`doings::gather`, #5293).
        if let (Source::Kept(index), Some(stood)) = (&placed.source, stood) {
            let saved = queue.map(|queue| queue.saved(now));
            if let Some(saved) = saved.filter(|saved| !saved.is_empty()) {
                queues.push((*index, saved));
            }
            if !stood.lies()
                && !crate::doings::brought_back(world, entity, (hero, Some(at)))
                && let Some(doing) = left_of(world, entity)
            {
                left.push((*index, doing));
            }
        }
        gone.push((placed, stood));
    }
    let mut kept = npcs.kept.with_gone(gone);
    // And the queues of those away, left as they went or a loaded save's still to take up, of
    // each that lives or lies away.
    let world_queues: HashSet<usize> = queues.iter().map(|&(index, _)| index).collect();
    for (&index, queue) in &npcs.queues {
        if !world_queues.contains(&index) && matches!(kept.went.get(&index), Some(Some(_))) {
            queues.push((index, queue.clone()));
        }
    }
    queues.sort_by_key(|&(index, _)| index);
    let world_left: HashSet<usize> = left.iter().map(|&(index, _)| index).collect();
    for (&index, doing) in &npcs.left {
        if !world_left.contains(&index) && matches!(kept.went.get(&index), Some(Some(_))) {
            left.push((index, doing.clone()));
        }
    }
    left.sort_by_key(|&(index, _)| index);
    if let Some(streamer) = world.get_resource::<Streamer>() {
        kept.standing = streamer.sectors().collect();
    }
    // The placements of those that went living or lying before; a killed one's comes back no
    // more.
    for (&index, went) in &kept.went {
        if let (Some(_), Some(placement)) = (went, npcs.placements.get(index)) {
            placements.entry(index).or_insert_with(|| placement.clone());
        }
    }
    let mut placements: Vec<(usize, Placement)> = placements.into_iter().collect();
    placements.sort_by_key(|&(index, _)| index);
    Some(Creatures {
        kept,
        placements,
        queues,
        left,
        entered,
    })
}

/// The `Enter` creatures of the sectors in `world`, by their placements, as a save keeps them
/// (#3761): where each living one stands, or its body lies that its dialogue or `undead::LIES_ON`
/// holds ([`body_held`]), and none for each that is not in the world, killed; a follower goes
/// with the hero.
pub(super) fn entered_of(world: &mut bevy::prelude::World) -> Vec<(usize, Option<Stood>)> {
    let mut made = world.query_filtered::<(
        &PlacementIndex,
        (
            &Transform,
            Option<&crowd::InTheWay>,
            Option<&crate::riding::Ridden>,
            Option<&Corpse>,
            Option<&crate::spells::Changed>,
        ),
        Option<&fight::Health>,
        (Has<Dies>, Has<Talk>, Has<crate::undead::Marked>),
    ), (Without<Placed>, Without<crate::followers::Follower>)>();
    let world = &*world;
    let (Some(npcs), Some(streamer)) = (
        world.get_resource::<Npcs>(),
        world.get_resource::<Streamer>(),
    ) else {
        return Vec::new();
    };
    let heights = world.get_resource::<Heights>();
    let standing: HashMap<usize, Option<Stood>> = made
        .iter(world)
        .filter(|(index, ..)| {
            npcs.placements
                .get(index.0)
                .is_some_and(|placement| placement.made.0 && !placement.object)
        })
        .map(
            |(index, (at, way, ridden, corpse, changed), health, (dying, talk, marked))| {
                let way = way.or_else(|| changed.map(crate::spells::Changed::way));
                let stood = level_of(way, ridden, corpse)
                    .and_then(|level| {
                        stood_of(
                            (at, level),
                            health,
                            (dying, body_held(talk, corpse)),
                            heights,
                        )
                    })
                    .map(|stood| Stood { marked, ..stood });
                (index.0, stood)
            },
        )
        .collect();
    let mut entered: Vec<(usize, Option<Stood>)> = streamer
        .sectors()
        .flat_map(|at| npcs.by_sector.get(&at).into_iter().flatten().copied())
        .filter(|&index| {
            npcs.placements
                .get(index)
                .is_some_and(|placement| placement.made.0 && !placement.object)
        })
        .map(|index| (index, standing.get(&index).copied().flatten()))
        .collect();
    entered.sort_by_key(|&(index, _)| index);
    entered.dedup_by_key(|&mut (index, _)| index);
    entered
}

/// What becomes of the `Enter` creature of the placement `index` as its sector comes in, a
/// loaded save's first coming taking where it stood or that it was killed, once (#3761).
pub(super) fn entered_again(entered: &mut HashMap<usize, Option<Stood>>, index: usize) -> Again {
    match entered.remove(&index) {
        None => Again::Anew,
        Some(Some(stood)) => Again::AtStood(stood),
        Some(None) => Again::Not,
    }
}

/// A saved follower's dialogue (`Talk`, #5903): absent in saves older than version 141
/// ([`Self::Placement`], keeping its placement's), else the dialogue it bore or none where the
/// scripts cleared it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum SavedTalk {
    /// No dialogue recorded (older saves, or non-followers spawned through [`respawn_following`]):
    /// keep the placement's.
    #[default]
    Placement,
    /// Explicitly no dialogue (`Talk` cleared).
    None,
    /// The dialogue named by the string.
    Line(String),
}

/// A follower of the hero as a save keeps it (#1959): what it is made of, where it stands on which
/// floor with its health, its flags word, side and stand in the others' way as its hiring and its
/// summoning left them, whether it is of the flag 4, its hands' items with their values, the items
/// the hero gave it and its own that came off (`mercenaries`), its effects, whether the scripts
/// keep it to rise again ([`RisesAgain`]), where it lies dead to rise, how long it has lain (its
/// health its most, #2947), the steps of its queue under the scripts' anim mode (#2890), and its
/// current dialogue ([`SavedTalk`], #5903).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, MapEntities)]
pub struct Following {
    pub(super) made: Made,
    pub(super) stood: Stood,
    pub(super) flags: u32,
    pub(super) side: u8,
    pub(super) stands: ways::InTheWay,
    pub(super) escorted: bool,
    pub(super) listed: bool,
    pub(super) hands: Vec<(u32, Hand, Option<fight::ItemValues>)>,
    pub(super) given: Option<crate::mercenaries::Given>,
    /// Its own items of its hands that came off it (`mercenaries::Own`, #5557).
    pub(super) own: Option<crate::mercenaries::Own>,
    /// Its effects, their sources by their names (#3755).
    #[entities]
    pub(super) effects: Option<crate::effects::Effects>,
    pub(super) rises: bool,
    pub(super) lain: Option<f32>,
    pub(super) queue: SavedQueue,
    /// Its current dialogue, as the scripts or `DelDlg` left it (#5903).
    #[serde(default)]
    pub(super) talk: SavedTalk,
}

impl Following {
    /// The follower's saved active effects, if any.
    pub(crate) fn effects(&self) -> Option<&crate::effects::Effects> {
        self.effects.as_ref()
    }

    /// Takes the sources of its effects that a load found no creature for for none
    /// (`effects::Effects::forget_lost`).
    pub fn forget_lost(&mut self) {
        if let Some(effects) = &mut self.effects {
            effects.forget_lost();
        }
    }
}

/// What a saved follower is made of: a kept placement of its sector, a fill's placement of its
/// sector, or a creature of its type and rank that no sector keeps (a summoned, called or raised
/// one, `followers`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Made {
    Kept(
        (u32, u32),
        #[serde(with = "crate::saves::fixed::index")] usize,
    ),
    Filled((u32, u32), Box<Placement>),
    RegionFilled((u32, u32), Box<Placement>),
    Roams {
        creature: u32,
        rank: fight::Rank,
        /// Its serial (`names::Id::Born`, #3755).
        born: Option<u32>,
    },
}

/// What a save keeps of a follower beside its place, mind and stand ([`Following`]): its
/// placement, its rank, its arms, the items the hero gave it and its own that came off, its
/// effects, whether it rises again, how long it has lain dead to rise, and its current dialogue.
pub(super) type FollowerParts<'a> = (
    (Option<&'a Placed>, Option<&'a Named>),
    Option<&'a fight::Ranked>,
    &'a Arms,
    (
        (
            Option<&'a crate::mercenaries::Given>,
            Option<&'a crate::mercenaries::Own>,
        ),
        Option<&'a crate::effects::Effects>,
    ),
    bool,
    Option<f32>,
    Option<&'a Talk>,
);

/// A follower as a save keeps it: of the flag 4 where `escorted`, with an entry in the column
/// where `listed`, standing `stood`, of the mind `mind` and the stand `stands`, and what
/// [`FollowerParts`] adds.
pub(super) fn followed(
    (escorted, listed): (bool, bool),
    stood: Stood,
    (mind, stands): (&ai::Mind, ways::InTheWay),
    (placed, ranked, arms, ((given, own), effects), rises, lain, talk): FollowerParts<'_>,
) -> Following {
    Following {
        made: made_of(placed, mind, ranked),
        stood,
        flags: mind.flags,
        side: mind.side,
        stands,
        escorted,
        listed,
        hands: arms
            .holding
            .iter()
            .map(|(held, values)| (held.item, held.hand, *values))
            .collect(),
        given: given.cloned(),
        own: own.cloned(),
        effects: effects.cloned(),
        rises,
        lain,
        queue: SavedQueue::default(),
        talk: match talk {
            Some(Talk(line)) => SavedTalk::Line(line.clone()),
            None => SavedTalk::None,
        },
    }
}

/// The hero's followers as a save keeps them ([`Following`]), in the order of their entries in
/// the portraits' column: the living, and those that lie dead to rise again with how long they
/// have lain (#2947).
pub fn following(world: &mut bevy::prelude::World) -> Vec<Following> {
    let mut heroes = world.query_filtered::<Entity, With<hero::Body>>();
    let Some(hero) = heroes.iter(world).next() else {
        return Vec::new();
    };
    let mut followers = world.query_filtered::<(
        (
            Entity,
            &crate::followers::Follower,
            (Option<&Placed>, Option<&Named>),
        ),
        (&Transform, &crowd::InTheWay, Option<&fight::Health>),
        (&ai::Mind, &Arms, Option<&fight::Ranked>),
        (
            (
                Option<&crate::mercenaries::Given>,
                Option<&crate::mercenaries::Own>,
            ),
            Option<&crate::effects::Effects>,
        ),
        (Has<RisesAgain>, Option<&ScriptQueue>, Option<&Talk>),
    ), Without<Dies>>();
    let mut lying = world.query_filtered::<(
        (
            Entity,
            &crate::followers::Follower,
            (Option<&Placed>, Option<&Named>),
        ),
        (&Transform, &Stashed, Option<&fight::Health>),
        (&Arms, Option<&fight::Ranked>),
        (
            (
                Option<&crate::mercenaries::Given>,
                Option<&crate::mercenaries::Own>,
            ),
            Option<&crate::effects::Effects>,
        ),
        Option<&Talk>,
    ), (With<Dies>, With<RisesAgain>)>();
    let world = &*world;
    let heights = world.get_resource::<Heights>();
    let now = world
        .get_resource::<Time<bevy::time::Real>>()
        .map_or(0.0, Time::<bevy::time::Real>::elapsed_secs_f64);
    let order = world
        .get_resource::<crate::followers::List>()
        .map(|list| list.0.clone())
        .unwrap_or_default();
    let entry = |entity: Entity| {
        order
            .iter()
            .position(|&shown| shown == entity)
            .unwrap_or(usize::MAX)
    };
    let living = followers
        .iter(world)
        .filter(|((_, follower, _), ..)| follower.master == hero)
        .filter_map(
            |(
                (entity, follower, placed),
                (transform, way, health),
                (mind, arms, ranked),
                extra,
                (rises, queue, talk),
            )| {
                let stood = stood_of((transform, way.level), health, (false, false), heights)?;
                let kept = (placed, ranked, arms, extra, rises, None, talk);
                let mut following = followed(
                    (follower.escorted(), follower.listed()),
                    stood,
                    (mind, way.stands),
                    kept,
                );
                if let Some(queue) = queue {
                    following.queue = queue.saved(now);
                }
                Some((entry(entity), following))
            },
        );
    // A dead one kept to rise, at its most health, the time it has lain beside it.
    let dead = lying
        .iter(world)
        .filter(|((_, follower, _), ..)| follower.master == hero)
        .filter_map(
            |(
                (entity, follower, placed),
                (transform, stashed, health),
                (arms, ranked),
                extra,
                talk,
            )| {
                let most = health.map(|health| fight::Health {
                    current: health.most,
                    ..*health
                });
                let level = stashed.way.level;
                let stood = stood_of((transform, level), most.as_ref(), (false, false), heights)?;
                let kept = (placed, ranked, arms, extra, true, Some(stashed.lain), talk);
                let mind = (&stashed.mind, stashed.way.stands);
                Some((
                    entry(entity),
                    followed((follower.escorted(), follower.listed()), stood, mind, kept),
                ))
            },
        );
    let mut kept: Vec<(usize, Following)> = living.chain(dead).collect();
    kept.sort_by_key(|&(entry, _)| entry);
    kept.into_iter().map(|(_, following)| following).collect()
}

/// A dead creature's body as a save keeps it (#3762): what it is made of, where it lies with its
/// heading and level, what it was, how it died, how long it has lain and lies on before it
/// vanishes and is destroyed (`bodies`), and an undead's rising or burning (`undead`); a load
/// lays it where it lay at once, its fall not played again, its times going on
/// (docs/decisions/fight.md, "Bodies lie at a load as they lay").
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedBody {
    pub(super) made: Made,
    pub(super) stood: Stood,
    pub(super) corpse: Corpse,
    pub(super) choice: u32,
    pub(super) by_creature: bool,
    pub(super) by_follower: bool,
    pub(super) killed: bool,
    pub(super) rises: bool,
    pub(super) lies: Option<crate::bodies::SavedLies>,
    pub(super) undead: Option<crate::undead::SavedUndead>,
    /// Its blood fountains' part and the bone that one spurted from, over which its puddle lies
    /// (#5098).
    pub(super) blood: Option<crate::blood_fountains::SavedBlood>,
}

/// The dead creatures' bodies in `world` as a save keeps them (#3762): every named one that lies
/// or dies, but a follower's, which goes with the hero ([`following`]), and a kept placement's
/// held by its dialogue or `undead::LIES_ON` ([`body_held`]), which its sector keeps ([`Kept`],
/// #2457); a dying one lies as its fall will end.
pub fn bodies(world: &mut bevy::prelude::World) -> Vec<SavedBody> {
    let mut dead = world.query_filtered::<(
        Entity,
        (Option<&Placed>, Option<&crate::names::Named>),
        (&Transform, Option<&Corpse>, Option<&Stashed>),
        (&Dies, Option<&fight::Health>, Option<&fight::Ranked>),
        (Option<&ai::Mind>, Option<&crowd::InTheWay>, Has<Talk>),
    ), Without<crate::followers::Follower>>();
    let world = &*world;
    let heights = world.get_resource::<Heights>();
    let mut saved = Vec::new();
    for (
        entity,
        (placed, named),
        (at, corpse, stashed),
        (dies, health, ranked),
        (mind, way, talk),
    ) in dead.iter(world)
    {
        if named.is_none() || (body_held(talk, corpse) && placed.is_some_and(Placed::persistent)) {
            continue;
        }
        let Some(mind) = stashed.map(|stashed| &stashed.mind).or(mind) else {
            continue;
        };
        let level = corpse
            .map(|corpse| corpse.level)
            .or_else(|| stashed.map(|stashed| stashed.way.level))
            .or_else(|| way.map(|way| way.level))
            .unwrap_or_default();
        let health = health.map(|health| fight::Health {
            current: 0,
            ..*health
        });
        let Some(stood) = stood_of((at, level), health.as_ref(), (true, true), heights) else {
            continue;
        };
        let corpse = corpse.copied().unwrap_or(Corpse {
            creature: mind.creature,
            class: mind.class,
            dialogue: mind.dialogue,
            level,
            hostile: mind.hostile(),
            flags: mind.flags,
            spell: mind.spell,
        });
        saved.push(SavedBody {
            made: made_of((placed, named), mind, ranked),
            stood,
            corpse,
            choice: dies.choice,
            by_creature: dies.by_creature,
            by_follower: dies.by_follower,
            killed: dies.killed,
            rises: dies.rises,
            lies: crate::bodies::saved_lies(world, entity),
            undead: crate::undead::saved(world, entity),
            blood: crate::blood_fountains::blood_of(world, entity),
        });
    }
    saved
}

/// Lays a loaded save's bodies again where they lay (#3762), each made as it was, its fall not
/// played again, its times of lying and its undead's state going on.
pub fn lay_again(world: &mut bevy::prelude::World, bodies: Vec<SavedBody>) {
    let count = bodies.len();
    for body in bodies {
        let following = Following {
            made: body.made,
            stood: body.stood,
            flags: body.corpse.flags,
            side: 0,
            stands: ways::InTheWay::object(),
            escorted: false,
            listed: false,
            hands: Vec::new(),
            given: None,
            own: None,
            effects: None,
            rises: false,
            lain: None,
            queue: SavedQueue::default(),
            talk: SavedTalk::Placement,
        };
        let entity = match world.run_system_cached_with(respawn_following, following) {
            Ok(Ok(entity)) => entity,
            Ok(Err(e)) => {
                bevy::log::warn!("npcs: a saved body is not made: {e}");
                continue;
            }
            Err(e) => {
                bevy::log::warn!("npcs: a saved body is not made: {e}");
                continue;
            }
        };
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            continue;
        };
        creature.insert(Dies {
            choice: body.choice,
            by_creature: body.by_creature,
            by_follower: body.by_follower,
            killed: body.killed,
            rises: body.rises,
            ..Dies::fallen()
        });
        if let Some(lies) = body.lies {
            creature.insert(crate::bodies::Resumed(lies));
        }
        if let Some(undead) = body.undead {
            crate::undead::again(&mut creature, undead);
        }
        crate::blood_fountains::blood_again(&mut creature, body.blood);
    }
    bevy::log::info!("npcs: the save's {count} bodies lie again");
}

/// A changeling's animal as a save keeps it (#3767): its type, rank and serial
/// (`names::Id::Born`), where it stands with its health; no sector keeps it, and a load makes it
/// again under its name once the hero's sectors are in, before the doings, which give it back
/// its change (`spells::Changeling`) with its creature by its name.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedAnimal {
    pub(super) made: Made,
    pub(super) stood: Stood,
}

/// The changelings' animals in `world` as a save keeps them (#3767).
pub fn animals(world: &mut bevy::prelude::World) -> Vec<SavedAnimal> {
    let mut animals = world.query_filtered::<(
        (&Named, &ai::Mind, Option<&fight::Ranked>),
        (&Transform, &crowd::InTheWay, Option<&fight::Health>),
    ), (With<crate::spells::Changeling>, Without<Dies>)>();
    let world = &*world;
    let heights = world.get_resource::<Heights>();
    animals
        .iter(world)
        .filter_map(|((named, mind, ranked), (at, way, health))| {
            let stood = stood_of((at, way.level), health, (false, false), heights)?;
            Some(SavedAnimal {
                made: made_of((None, Some(named)), mind, ranked),
                stood,
            })
        })
        .collect()
}

/// Makes a loaded save's changelings' animals again where they stood, each under its name
/// (#3767).
pub fn animals_again(world: &mut bevy::prelude::World, animals: Vec<SavedAnimal>) {
    let count = animals.len();
    for animal in animals {
        let following = Following {
            made: animal.made,
            stood: animal.stood,
            flags: 0,
            side: 0,
            stands: ways::InTheWay::object(),
            escorted: false,
            listed: false,
            hands: Vec::new(),
            given: None,
            own: None,
            effects: None,
            rises: false,
            lain: None,
            queue: SavedQueue::default(),
            talk: SavedTalk::Placement,
        };
        match world.run_system_cached_with(respawn_following, following) {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => bevy::log::warn!("npcs: a saved changeling's animal is not made: {e}"),
            Err(e) => bevy::log::warn!("npcs: a saved changeling's animal is not made: {e}"),
        }
    }
    bevy::log::info!("npcs: the save's {count} changelings' animals stand again");
}

/// What a saved creature is made of ([`Made`]) by its placement `placed`, else its type, rank and
/// serial of its name `named`.
pub(super) fn made_of(
    (placed, named): (Option<&Placed>, Option<&Named>),
    mind: &ai::Mind,
    ranked: Option<&fight::Ranked>,
) -> Made {
    match placed {
        Some(Placed {
            at,
            source: Source::Kept(index),
        }) => Made::Kept(*at, *index),
        Some(Placed {
            at,
            source: Source::Filled(placement),
        }) => Made::Filled(*at, placement.clone()),
        Some(Placed {
            at,
            source: Source::RegionFilled(placement),
        }) => Made::RegionFilled(*at, placement.clone()),
        None => Made::Roams {
            creature: mind.creature,
            rank: ranked.map_or(fight::Rank::Common, |ranked| ranked.0),
            born: named.and_then(|named| match named.0 {
                Id::Born(serial) => Some(serial),
                _ => None,
            }),
        },
    }
}

/// The hero's own horse as a save keeps it (#2301; the original's save keeps it with its
/// objects, `0x602300`): as a follower ([`Following`]), what it is made of and where it stands
/// with its health and effects, under its rider where the hero rides it, its place in the way
/// kept aside (#3743); none where the hero owns none, or one dead.
pub fn mount_of(world: &mut bevy::prelude::World) -> Option<Following> {
    let mut horses = world.query_filtered::<(
        (Option<&Placed>, Option<&Named>),
        (
            &Transform,
            Option<&crowd::InTheWay>,
            Option<&crate::riding::Ridden>,
            Option<&fight::Health>,
        ),
        (&ai::Mind, Option<&fight::Ranked>, Option<&Arms>),
        Option<&crate::effects::Effects>,
    ), (With<crate::riding::OwnHorse>, Without<Dies>)>();
    let world = &*world;
    let heights = world.get_resource::<Heights>();
    let (placed, (transform, way, ridden, health), (mind, ranked, arms), effects) =
        horses.iter(world).next()?;
    let way = way.or_else(|| ridden.and_then(crate::riding::Ridden::way))?;
    let stood = stood_of((transform, way.level), health, (false, false), heights)?;
    bevy::log::debug!("npcs: the hero's horse saved standing {stood:?}");
    Some(Following {
        made: made_of(placed, mind, ranked),
        stood,
        flags: mind.flags,
        side: mind.side,
        stands: way.stands,
        escorted: false,
        listed: false,
        hands: arms.map_or_else(Vec::new, |arms| {
            arms.holding
                .iter()
                .map(|(held, values)| (held.item, held.hand, *values))
                .collect()
        }),
        given: None,
        own: None,
        effects: effects.cloned(),
        rises: false,
        lain: None,
        queue: SavedQueue::default(),
        talk: SavedTalk::Placement,
    })
}

/// Puts the saved own horse `horse` back where it stood and links it to the hero again: the
/// horse made again, which a hero that rode it mounts again once it has landed (`saves`, #3743),
/// as the original's load of a game keeps both creatures' records and their link (docs/re/saves.md,
/// "What a load puts back").
pub fn mount_again(world: &mut bevy::prelude::World, horse: Following) -> Option<Entity> {
    let (flags, side, stands) = (horse.flags, horse.side, horse.stands);
    let entity = match world.run_system_cached_with(respawn_following, horse) {
        Ok(Ok(entity)) => entity,
        Ok(Err(e)) => {
            bevy::log::warn!("npcs: the saved horse is not made: {e}");
            return None;
        }
        Err(e) => {
            bevy::log::warn!("npcs: the saved horse is not made: {e}");
            return None;
        }
    };
    if let Some(mut mind) = world.get_mut::<ai::Mind>(entity) {
        mind.flags = flags;
        mind.side = side;
    }
    if let Some(mut way) = world.get_mut::<crowd::InTheWay>(entity) {
        way.stands = stands;
    }
    crate::riding::own(world, entity);
    let at = world
        .get::<Transform>(entity)
        .map(|t| paths::cell_of(t.translation.x, t.translation.z));
    bevy::log::info!("npcs: the save's horse {entity} back at {at:?}, the hero's own");
    Some(entity)
}

/// The hero's living own horse and equipped bridle for a hero export (`0x604C85`–`0x604D06`;
/// docs/re/horses.md, "Saves, loads and teleports"); none if the hero owns no living horse.
pub fn exported_horse(world: &mut bevy::prelude::World) -> Option<crate::saves::ExportedHorse> {
    let mut horses = world.query_filtered::<(
        &ai::Mind,
        &crate::riding::Horse,
        Option<&fight::Health>,
        Option<&Called>,
        Option<&crate::riding::Bridle>,
    ), (With<crate::riding::OwnHorse>, Without<Dies>)>();
    let (mind, horse, health, called, bridle) = horses.iter(world).next()?;
    Some(crate::saves::ExportedHorse {
        creature: mind.creature,
        class: horse.class,
        level: mind.level,
        health: health.map_or(0, |health| health.current),
        name: called.map(|called| called.0),
        bridle: bridle.map(|bridle| bridle.0.clone()),
    })
}

/// Spawns an exported hero's own horse unmounted beside the imported hero and links it as the
/// hero's own with its bridle (`0x6058A0`; docs/re/horses.md, "Saves, loads and teleports").
pub fn spawn_exported_horse(
    world: &mut bevy::prelude::World,
    exported: &crate::saves::ExportedHorse,
    (hero_at, heading, level): (Vec3, f32, crate::terrain::Level),
) -> Option<Entity> {
    let assets_dir = world
        .get_resource::<crate::game::Data>()
        .map(|data| data.0.assets.clone());
    let mut placement = world.resource_scope(|_, mut npcs: bevy::prelude::Mut<Npcs>| {
        if !npcs.templates.contains_key(&exported.creature)
            && let Some(dir) = assets_dir.as_deref()
        {
            let _ = npcs.template(exported.creature, dir);
        }
        npcs.templates.get(&exported.creature).cloned()
    })?;
    placement.class = HORSES_CLASS;
    placement.horse_class = opensacred_rules::horses::class(exported.class);
    placement.called = exported.name;
    placement.side = 4;
    let spot = world
        .get_resource::<Heights>()
        .and_then(|heights| {
            crate::followers::near_master(hero_at, heading, (0, 0), 200.0, heights)
                .map(|(at, _)| at)
        })
        .unwrap_or(hero_at);
    let (cx, cy) = paths::cell_of(spot.x, spot.z);
    placement.cell = (
        u32::try_from(cx).unwrap_or(0),
        u32::try_from(cy).unwrap_or(0),
    );
    placement.layer = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.floor(level))
        .map_or(0, |(_, floor)| i32::from(floor));
    placement.heading = 0.0;
    let horse_level = exported.level.max(1);
    let entity = world
        .run_system_cached_with(spawn_exported_horse_system, (placement, horse_level))
        .ok()?;
    let serial = world.resource_mut::<Npcs>().kept.mint();
    if let Ok(mut entity_mut) = world.get_entity_mut(entity) {
        entity_mut.insert((
            Named(Id::Born(serial)),
            bevy::prelude::DespawnOnExit(crate::game::AppState::InGame),
        ));
    }
    if exported.health > 0
        && let Some(mut health) = world.get_mut::<fight::Health>(entity)
    {
        health.most = health.most.max(exported.health);
        health.current = exported.health;
    }
    crate::riding::own(world, entity);
    crate::riding::bridle_again(world, exported.bridle.clone());
    bevy::log::info!(
        "npcs: exported horse {entity} (type {}, class {}, level {}) restored unmounted",
        exported.creature,
        exported.class,
        exported.level,
    );
    Some(entity)
}

/// Spawns an exported horse's entity from `placement` at `level` via [`spawn`].
fn spawn_exported_horse_system(
    In((placement, level)): In<(Placement, u32)>,
    mut commands: Commands,
    (npcs, heights, states, assets): (
        Res<Npcs>,
        Res<Heights>,
        Res<buildings::Buildings>,
        Res<AssetServer>,
    ),
) -> Entity {
    spawn(
        &mut commands,
        &placement,
        &heights,
        &states,
        &assets,
        (
            level,
            &npcs.fight,
            (&npcs.items, &npcs.sockets),
            &npcs.horses,
        ),
    )
}

/// What a follower made of a placement whose hands hold `made` changes to hold `hands` again
/// (#1959): each hand whose item differs emptied, and the item it held taken with its values;
/// none where they are the same.
pub(super) fn rearms_for(
    hands: &[(u32, Hand, Option<fight::ItemValues>)],
    made: &[InHand],
) -> Option<Rearms> {
    let mut rearms = Rearms::default();
    for hand in [Hand::Left, Hand::Right] {
        let held = hands.iter().find(|&&(_, held, _)| held == hand);
        let item = made
            .iter()
            .find(|held| held.hand == hand)
            .map(|held| held.item);
        if held.map(|&(item, ..)| item) == item {
            continue;
        }
        rearms.away.push(hand);
        rearms.takes.extend(held.copied());
    }
    (!rearms.away.is_empty()).then_some(rearms)
}

/// Spawns a saved follower where it stood ([`follow_again`]), as a sector puts a creature back
/// ([`respawn`]): of its kept placement, its fill's or its type's, with its hands' items, the
/// items given, its own that came off and its effects, going with the game alone as a hired one
/// does.
pub(super) fn respawn_following(
    In(following): In<Following>,
    mut commands: Commands,
    mut npcs: ResMut<Npcs>,
    heights: Res<Heights>,
    states: Res<buildings::Buildings>,
    assets: Res<AssetServer>,
    data: Res<crate::game::Data>,
) -> Result<Entity, String> {
    let npcs = &mut *npcs;
    let Following {
        made,
        stood,
        hands,
        given,
        own,
        effects,
        talk,
        ..
    } = following;
    let mut roams = None;
    let (placement, placed) = match made {
        Made::Kept(at, index) => {
            let placement = npcs
                .placements
                .get(index)
                .cloned()
                .ok_or_else(|| format!("no placement {index}"))?;
            let source = Source::Kept(index);
            (placement, Some(Placed { at, source }))
        }
        Made::Filled(at, placement) => {
            let made = (*placement).clone();
            let source = Source::Filled(placement);
            (made, Some(Placed { at, source }))
        }
        Made::RegionFilled(at, placement) => {
            let made = (*placement).clone();
            let source = Source::RegionFilled(placement);
            (made, Some(Placed { at, source }))
        }
        Made::Roams {
            creature,
            rank,
            born,
        } => {
            roams = born;
            let request = Spawn {
                creature,
                cells: Vec::new(),
                floor: stood.layer,
                level: None,
                rank,
                hostile: Some(false),
                immortal: false,
                roams: true,
                heading: None,
                items: Vec::new(),
            };
            (npcs.requested(&request, &data.0.assets)?, None)
        }
    };
    let entity = respawn(
        &mut commands,
        &placement,
        stood,
        (&heights, &states, &assets),
        (&npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
    );
    let mut creature = commands.entity(entity);
    creature.insert(bevy::prelude::DespawnOnExit(crate::game::AppState::InGame));
    if let Some(rearms) = rearms_for(&hands, &placement.holding) {
        creature.insert(rearms);
    }
    if let Some(given) = given {
        creature.insert(given);
    }
    if let Some(own) = own {
        creature.insert(own);
    }
    if let Some(effects) = effects {
        creature.insert(effects);
    }
    if let Some(placed) = placed {
        npcs.kept.spawned(&placed);
        creature.insert(placed);
    }
    if let Some(serial) = roams {
        creature.insert(Named(Id::Born(serial)));
    }
    match talk {
        SavedTalk::Placement => {}
        SavedTalk::None => {
            creature.remove::<Talk>();
            creature.entry::<ai::Mind>().and_modify(|mut mind| {
                mind.dialogue = false;
            });
        }
        SavedTalk::Line(line) => {
            creature.insert(Talk(line));
            creature.entry::<ai::Mind>().and_modify(|mut mind| {
                mind.dialogue = true;
            });
        }
    }
    Ok(entity)
}

/// Places the object of the placement `index` again at `at` (#3768): a loaded save's object
/// that its sector places no more, a slave of Shaddar's or the big demon's illusion, under its
/// name and its script's, with its sector.
pub fn place_again(
    In((index, at)): In<(u32, Vec3)>,
    mut commands: Commands,
    (npcs, heights, states, assets): (
        Res<Npcs>,
        Res<Heights>,
        Res<buildings::Buildings>,
        Res<AssetServer>,
    ),
    mut streamer: ResMut<Streamer>,
) -> Result<Entity, String> {
    let placement = usize::try_from(index)
        .ok()
        .and_then(|index| npcs.placements.get(index))
        .ok_or_else(|| format!("no placement {index}"))?;
    let entity = spawn(
        &mut commands,
        placement,
        &heights,
        &states,
        &assets,
        (0, &npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
    );
    let mut made = commands.entity(entity);
    made.insert(Named(Id::Placed(index)));
    made.entry::<Transform>()
        .and_modify(move |mut transform| transform.translation = at);
    if let Some(name) = &placement.name {
        made.insert(ObjectName(name.clone()));
    }
    let side = u32::try_from(SIDE).unwrap_or(64);
    streamer.adopt(
        &mut commands,
        (placement.cell.0 / side, placement.cell.1 / side),
        entity,
    );
    Ok(entity)
}

/// Names a placed creature as it is placed (#3755): a kept placement's by its index, a fill's or
/// a summoned one's by the serial its placement carries, one given here where it carries none
/// yet, which the placement keeps as its sector keeps it.
pub(super) fn named(
    added: On<bevy::prelude::Add<Placed>>,
    mut commands: Commands,
    mut placed: Query<&mut Placed>,
    npcs: Option<ResMut<Npcs>>,
) {
    let (Ok(mut placed), Some(mut npcs)) = (placed.get_mut(added.entity), npcs) else {
        return;
    };
    let id = match &mut placed.source {
        Source::Kept(index) => match u32::try_from(*index) {
            Ok(index) => Id::Placed(index),
            Err(_) => return,
        },
        Source::Filled(placement) | Source::RegionFilled(placement) => {
            Id::Born(*placement.born.get_or_insert_with(|| npcs.kept.mint()))
        }
    };
    commands.entity(added.entity).insert(Named(id));
}

/// Puts a loaded save's followers back beside the hero once it stands (#1959): each made as it was
/// ([`Following`]) where it stood, hired by the hero again with the flags word, side and stand in
/// the others' way that its hiring left it, not by its placement's hire again
/// (`followers::take_hires`); its kept placement stays out of its sector ([`Npcs::remember`]).
/// One kept to rise again keeps it ([`RisesAgain`]), and one that lay dead to rise lies down again
/// at once, to rise once it has lain its whole time (`followers::rise_again`, #2947).
pub fn follow_again(
    world: &mut bevy::prelude::World,
    followers: Vec<Following>,
) -> Vec<Option<Entity>> {
    let mut heroes = world.query_filtered::<Entity, With<hero::Body>>();
    let Some(master) = heroes.iter(world).next() else {
        return Vec::new();
    };
    let count = followers.len();
    let mut hired = Vec::new();
    let mut spawned = Vec::with_capacity(count);
    for following in followers {
        let (flags, side, stands, escorted, listed) = (
            following.flags,
            following.side,
            following.stands,
            following.escorted,
            following.listed,
        );
        let (rises, lain, queue) = (following.rises, following.lain, following.queue.clone());
        let entity = match world.run_system_cached_with(respawn_following, following) {
            Ok(Ok(entity)) => entity,
            Ok(Err(e)) => {
                bevy::log::warn!("npcs: a saved follower is not made: {e}");
                spawned.push(None);
                continue;
            }
            Err(e) => {
                bevy::log::warn!("npcs: a saved follower is not made: {e}");
                spawned.push(None);
                continue;
            }
        };
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            spawned.push(None);
            continue;
        };
        spawned.push(Some(entity));
        creature.remove::<(crate::followers::Hired, fight::Unfought)>();
        crate::followers::rehire(world, entity, master, (escorted, listed));
        hired.push(entity);
        if let Some(mut mind) = world.get_mut::<ai::Mind>(entity) {
            // The party's load clears the follower's flag for one of the flag 4 (`0x60BB41`).
            mind.flags = if escorted {
                (flags & !minds::FOLLOWS) | minds::ESCORTED
            } else {
                flags
            };
            mind.side = side;
        }
        if let Some(mut way) = world.get_mut::<crowd::InTheWay>(entity) {
            way.stands = stands;
        }
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            continue;
        };
        if rises {
            creature.insert(RisesAgain);
        } else {
            creature.remove::<RisesAgain>();
        }
        if let Some(lain) = lain {
            if let Some(mut health) = creature.get_mut::<fight::Health>() {
                health.current = 0;
            }
            creature.insert(Dies::lying(lain));
            bevy::log::info!("npcs: a saved follower lies again, {lain:.1} s lain");
        }
        queue.give_now(world, entity);
    }
    // The hero's list in the save's order (`followers::List`, #3102).
    if let Some(mut list) = world.get_resource_mut::<crate::followers::List>() {
        list.0 = hired;
    }
    bevy::log::info!("npcs: the save's {count} followers back beside the hero");
    spawned
}
