//! The placements placed as their sectors come in: a fill's creature's template
//! ([`template`]), a `CreateNPC`'s level's dice ([`level_dice`]), the command `spawn`'s creatures
//! ([`Spawn`], [`spawn_creatures`]), a script's item lying ([`laid_item`]), each placement of a
//! sector placed, kept or spread about its place ([`place`], [`place_index`], [`spread_cell`]), and
//! the waters' crabs and fish ([`swimmers`]); docs/re/spawning.md.

use super::*;
use crate::fixed_step::LoadTracked as _;

/// What a creature type is made of for its template ([`template`]): its item's model, texture
/// and size (`items.pak`, by the type's slot), and its `Creature.pak` speeds, class, fight values
/// and flags, and whether it casts a shadow.
#[derive(Clone)]
pub(super) struct Kind {
    pub(super) model: String,
    pub(super) texture: Option<String>,
    pub(super) size: f32,
    pub(super) speed: [f32; 2],
    pub(super) class: u8,
    pub(super) base: fight::Base,
    pub(super) flags: u8,
    pub(super) casts: bool,
    /// Whether its `items.pak` name holds `_FEM` as written (`minds::Mind::woman`).
    pub(super) woman: bool,
}

/// What a fill's creature of type `creature`, of `kind`, whose model has the clips `slots`, is
/// placed as: its model standing with its hands empty, its shadow, and its flags word, to which a
/// hostile entry adds bit 0.
pub(super) fn template(creature: u32, kind: &Kind, slots: &motions::Slots) -> Placement {
    Placement {
        born: None,
        model: kind.model.clone(),
        horse_class: 0,
        stock: None,
        rides: false,
        bronze_arms: false,
        cell: (0, 0),
        drawn: None,
        home: None,
        home_layer: 0,
        walk: None,
        walk_floor: 0,
        walk_strolls: false,
        speed: kind.speed,
        class: kind.class,
        base: kind.base,
        held: held_class(&[]),
        ranged: false,
        size: kind.size,
        made: (true, false),
        started: false,
        region: None,
        ended: false,
        dialogue: false,
        trades: 0,
        kept: false,
        group: None,
        hire: None,
        heading: 0.0,
        object: false,
        casts: kind.casts,
        blocks: false,
        door: false,
        special: false,
        fx: None,
        fx_loop: None,
        fx_loop_height: 0.0,
        summon: None,
        pong: None,
        prison: None,
        dwarf_magic: None,
        forge: None,
        scripted: None,
        trigger: None,
        creature: (creature, kind.flags, 0),
        side: kind.class,
        rises: false,
        listed: false,
        hostility: None,
        emerges: false,
        sinks: false,
        vision: false,
        butterflies: None,
        called: None,
        texture: kind.texture.clone(),
        woman: kind.woman,
        layer: 0,
        spread: 0,
        by_rules: None,
        ruled: RuledItems::default(),
        items: Vec::new(),
        equipment: Vec::new(),
        holding: Vec::new(),
        worn: Vec::new(),
        rank: fight::Rank::Common,
        tag: 0,
        clips: ClipNames::of(slots, held_class(&[])),
        plain: false,
        name: None,
        health_share: None,
        talk: None,
        on_death: DeathFunctions::default(),
        quest: None,
        key: None,
        lies: false,
        to_pack: false,
        taking: None,
        raised: false,
        container: None,
        uses: None,
        spell: 0,
        unmarked: false,
        quest_weapon: None,
    }
}

/// The generator of the roll of the level of a `CreateNPC`'s creature on the global cell `cell`
/// in the game of the seed `game` (`rand() % 2`, docs/re/spawning.md, "`CreateNPC`'s level"):
/// its cell's, the game's seed mixed in, so that the game rolls it the same each time it makes a
/// creature there, a load of its save too, whose start runs on the saved game's seed, and a new
/// game anew, as the original's `rand()` seeded by the time (#3875).
pub(super) fn level_dice((x, y): (u32, u32), game: crate::seed::Game) -> spawning::Rng {
    spawning::Rng::of(x, y, LEVEL_ROLL).mixed(game.0)
}

/// The creatures that the command `spawn` makes (#524).
#[derive(Clone, Debug, PartialEq)]
pub struct Spawn {
    /// Their type, `creatures.ron`'s id.
    pub creature: u32,
    /// The global cells they stand on, a creature each, and their floor, 0 the ground.
    pub cells: Vec<(u32, u32)>,
    pub floor: i32,
    /// Their level, else the one `CreateNPC` gives them, by their sector's values about the
    /// hero's (`fight::scripted_level`).
    pub level: Option<u32>,
    pub rank: fight::Rank,
    /// Hostile or peaceful, else by their class's side: hostile where it is hostile to the heroes
    /// (`minds::hostile_to_heroes`), as the creature maker makes them for neither.
    pub hostile: Option<bool>,
    /// Whether they take no damage (`fight::Immortal`).
    pub immortal: bool,
    /// Whether no sector keeps them: they go with the game alone, as the hero's followers do
    /// (`followers`), wherever it takes them.
    pub roams: bool,
    /// The heading that they face, in a placement's degrees ([`heading`]), else their template's.
    pub heading: Option<f32>,
    /// The items that they hold and wear, by their types, as a `CreateNPC`'s items in its
    /// order (`0x54B130`, [`Makers::remade`]), none for their template's.
    pub items: Vec<u32>,
}

impl Npcs {
    /// What a creature of type `creature` is placed as: the fills' template, else one made of
    /// its kind, its model's clips read from `assets` once.
    pub(super) fn template(&mut self, creature: u32, assets: &Path) -> Result<Placement, String> {
        if let Some(template) = self.templates.get(&creature) {
            return Ok(template.clone());
        }
        let kind = self
            .types
            .get(&creature)
            .ok_or_else(|| format!("type {creature} has no model"))?
            .clone();
        if !self.slots.contains_key(&kind.model) {
            let slots =
                motions::Slots::read(&assets.join(&kind.model)).map_err(|e| format!("{e:#}"))?;
            self.slots.insert(kind.model.clone(), slots);
        }
        let made = template(creature, &kind, &self.slots[&kind.model]);
        self.templates.insert(creature, made.clone());
        Ok(made)
    }

    /// What a creature of `request` is placed as ([`spawn_creatures`]): its type's template
    /// ([`Self::template`]) as `CreateNPC` makes it, holding the request's items where it asks
    /// for some, on the request's floor, of its rank.
    pub(super) fn requested(
        &mut self,
        request: &Spawn,
        assets: &Path,
    ) -> Result<Placement, String> {
        let creature = request.creature;
        let mut placement = self.template(creature, assets)?;
        if !request.items.is_empty() {
            placement = self
                .makers
                .remade(&placement, creature, &request.items, &mut self.slots)
                .map_err(|e| format!("{e:#}"))?
                .ok_or_else(|| format!("type {creature} has no model"))?;
        }
        let critter = crowd::constructed(creature, placement.creature.1);
        // Hostile or peaceful by its class's side, as the creature maker makes it for neither
        // (`0x480D40`'s −1 asks `0x549000` whether it is hostile to the local hero, at
        // `0x480FD5`).
        let hostile = request
            .hostile
            .unwrap_or_else(|| minds::hostile_to_heroes(placement.class, creature));
        placement.made = (false, true);
        placement.layer = request.floor;
        placement.rank = request.rank;
        placement.creature.2 = critter
            | if hostile {
                crowd::HOSTILE
            } else {
                ai::of_type(creature)
            };
        placement.side = minds::made_side(placement.class, creature, hostile);
        Ok(placement)
    }

    /// The middle of the levels' range of the sector of global cell `cell`, where its record
    /// bounds them (`rewards`' quests' experience).
    pub fn middle(&self, (x, y): (u32, u32)) -> Option<u32> {
        let (lowest, highest) = self.level_range((x, y))?;
        Some((lowest + highest) / 2)
    }

    /// The levels' range `(lowest, highest)` of the sector of global cell `cell`, where its record
    /// bounds them (`0x63D010`'s `+0xD3` and `+0xD5`, `sdk_HIRE`'s level of a follower).
    pub fn level_range(&self, (x, y): (u32, u32)) -> Option<(u32, u32)> {
        let side = u32::try_from(SIDE).unwrap_or(64);
        self.values
            .get(&(x / side, y / side))
            .filter(|values| values.highest != u32::MAX)
            .map(|values| (values.lowest, values.highest))
    }

    /// The level that `CreateNPC` gives the creature of `placement`: its level tag's, held by
    /// its cell's sector's highest, or a boss's marker level (`fight::tagged_level`, #540); else
    /// (`fight::scripted_level`) the hero's, `hero`, by the levels of its cell's sector, then a
    /// horse's by the hero's riding and any other's by the survival counter, `played`, held at the
    /// sector's highest (#562); its roll the same each time the game makes it on its cell
    /// ([`level_dice`]).
    pub(super) fn scripted_level(
        &self,
        placement: &Placement,
        hero: u32,
        played: fight::Played,
    ) -> u32 {
        let (x, y) = placement.cell;
        let side = u32::try_from(SIDE).unwrap_or(64);
        let values = self.values.get(&(x / side, y / side));
        let horse = placement.class == HORSES_CLASS;
        let creature = placement.creature.0;
        if let Some(level) =
            fight::tagged_level(placement.tag, values, creature, horse, &self.fight)
        {
            return level;
        }
        let raise = if horse {
            // A start's horse by a first-level hero's riding, which no class's template holds.
            let riding = if placement.started { 0 } else { self.riding };
            fight::Raise::Horse { riding }
        } else {
            fight::Raise::Played(played)
        };
        let mut dice = level_dice(placement.cell, self.game);
        fight::scripted_level(values, hero, raise, creature, &self.fight, &mut dice)
    }
}

/// Keeps [`Npcs`]' level of the hero's riding, the skill 22 of its arts' skills, by which a
/// script's horse is made ([`Npcs::scripted_level`], #2814).
pub(super) fn hero_riding(arts: Option<Res<crate::arts::HeroArts>>, mut npcs: ResMut<Npcs>) {
    let riding = arts.as_deref().map_or(0, |arts| {
        arts.skills
            .iter()
            .find(|&&(skill, _)| skill == RIDING)
            .map_or(0, |&(_, level)| level)
    });
    if npcs.riding != riding {
        npcs.riding = riding;
    }
}

/// The riding's skill, whose level raises a script's horse (`0x4266F0`).
pub(super) const RIDING: u8 = 22;

/// Spawns the creatures of `request`, as `CreateNPC` makes its own (awake when hostile),
/// holding its items ([`Spawn::items`]), kept by their sectors as a fill's are; the creatures.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub fn spawn_creatures(
    In(request): In<Spawn>,
    mut commands: Commands,
    mut npcs: ResMut<Npcs>,
    mut streamer: ResMut<Streamer>,
    heights: Res<Heights>,
    states: Res<buildings::Buildings>,
    assets: Res<AssetServer>,
    data: Res<crate::game::Data>,
    experience: Res<fight::Experience>,
    (played, holding): (
        Res<drops::Survival>,
        Query<&fight::Holding, With<hero::Body>>,
    ),
) -> Result<Vec<Entity>, String> {
    let npcs = &mut *npcs;
    let mut placement = npcs.requested(&request, &data.0.assets)?;
    let hero = experience.level;
    let side = u32::try_from(SIDE).unwrap_or(64);
    let mut made = Vec::new();
    if let Some(heading) = request.heading {
        placement.heading = heading;
    }
    for &cell in &request.cells {
        placement.cell = cell;
        let at = (cell.0 / side, cell.1 / side);
        let values = npcs.values.get(&at).copied().unwrap_or_default();
        let level = request.level.unwrap_or_else(|| {
            let time = played.time(holding.iter().next());
            let level = npcs.scripted_level(&placement, hero, time);
            placement.made_level(level, (hero, time), &values, &npcs.fight)
        });
        let entity = spawn(
            &mut commands,
            &placement,
            &heights,
            &states,
            &assets,
            (level, &npcs.fight, &npcs.items, &npcs.horses),
        );
        if request.immortal {
            commands.entity(entity).insert(fight::Immortal);
        }
        // A level asked for is the creature's own, not a boss's marker to level at its first
        // fight.
        if request.level.is_some() {
            commands.entity(entity).remove::<fight::Unfought>();
        }
        if request.roams {
            commands.entity(entity).insert((
                bevy::prelude::DespawnOnExit(crate::game::AppState::InGame),
                Named(Id::Born(npcs.kept.mint())),
            ));
            made.push(entity);
            continue;
        }
        let placed = Placed {
            at,
            source: Source::Filled(Box::new(placement.clone())),
        };
        npcs.kept.spawned(&placed);
        commands.entity(entity).insert(placed);
        streamer.adopt(&mut commands, at, entity);
        made.push(entity);
    }
    Ok(made)
}

/// The drops' tables and the difficulty by which a script's item lying is made (#1125).
pub(super) type Laying<'a> = (&'a drops::Tables, opensacred_rules::drops::Difficulty);

/// A script's item of type `item` as its type's record holds it, made by no item maker.
pub(super) fn plain_item(item: u32) -> opensacred_rules::drops::Dropped {
    opensacred_rules::drops::Dropped {
        kind: opensacred_rules::drops::Kind::Other,
        item,
        level: 0,
        key: QUEST_KEY,
        quality: 0,
        amount: 1,
        values: None,
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    }
}

/// The item that the `CreateObj` `placement` of the index `index` lays, as the rules make it
/// (`drops::scripted`, `0x487AB0`; #1125) by `made`: at the level of the hero then, `hero`,
/// held within the levels `values` of its sector by `rules`, a start's at the hero's first
/// level, as its records ran then. That level is kept in `laid` the first time, but for an
/// `Enter`'s item, which its sector makes again at each coming, and the rolls are the
/// placement's own, so that each coming lays the same item, as the original keeps its object.
/// The item as its type's record holds it where the rules leave it so, or without the tables.
pub(super) fn laid_item(
    (laid, values, rules): (
        &mut HashMap<usize, u32>,
        Option<&spawning::SpawnValues>,
        &fight::Rules,
    ),
    (index, placement): (usize, &Placement),
    (hero, made): (u32, Option<Laying>),
) -> opensacred_rules::drops::Dropped {
    let item = placement.creature.0;
    let Some((tables, difficulty)) = made else {
        return plain_item(item);
    };
    // A pile of gold, its record's price its amount, which the pick-up adds to the purse
    // (`0x5D3AB0`'s first step, the files' 600; seen: quest 1301's 5135 gave 600; #3090).
    if opensacred_rules::drops::GOLD.contains(&item) {
        return opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Gold,
            amount: u32::try_from(tables.price(item)).unwrap_or(0),
            ..plain_item(item)
        };
    }
    let hero = if placement.started {
        fight::HERO_LEVEL
    } else {
        hero
    };
    let level = if placement.made.0 {
        rules.script_level(hero, values)
    } else {
        *laid
            .entry(index)
            .or_insert_with(|| rules.script_level(hero, values))
    };
    let mut dice = spawning::Rng::of(placement.cell.0, placement.cell.1, index);
    drops::scripted(
        tables,
        difficulty,
        (item, level, placement.raised),
        &mut dice,
    )
    .unwrap_or_else(|| plain_item(item))
}

/// Places the placement `index` of the sector `at` as it comes in: a kept one anew the first time,
/// where it stood after and never once killed, the others anew each time. Made anew, a weapon
/// that its model cannot shoot is chosen anew by `armoury` where it is read (#1217), which a kept
/// one keeps.
pub(super) fn place_index(
    commands: &mut Commands,
    npcs: &mut Npcs,
    (index, at): (usize, (u32, u32)),
    (heights, states, assets, crowd): (
        &Heights,
        &buildings::Buildings,
        &AssetServer,
        Option<&crowd::Crowd>,
    ),
    (hero, time, area_types, detail): (u32, fight::Played, Option<&quests::AreaTypes>, u8),
    (armoury, made): (Option<Armoury>, Option<Laying>),
    streamer: &mut Streamer,
) {
    // An item that the hero took lies no more (#1256, #1296), nor an object that a `DelNPC`
    // removed (#2758).
    if npcs.taken.contains(&index) || npcs.removed.contains(&index) {
        return;
    }
    let (hero, time) = npcs.made_by(index, (hero, time));
    // A `CreateNPC` of the operand `54` armed once, by the rules of the `Enter` that ran last as
    // it ran; a crossbow its model cannot shoot another weapon (#3072); the weapons and the shield
    // that it takes anew chosen at the items' level that `sdk_CREATENPC` passes, which no type
    // fits (docs/re/spawning.md, "At `CreateNPC`'s items' level 0"); their values made as it is
    // placed ([`RuledItems`]).
    if let Some(sector) = npcs.placements[index].by_rules.take() {
        let mut placement = npcs.placements[index].clone();
        let creature = placement.creature.0;
        let rules = npcs
            .rules
            .get(&sector)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut rng = spawning::Rng::of(placement.cell.0, placement.cell.1, index);
        let items = spawning::CREATE_NPC_ITEMS_LEVEL;
        let weapon = |kind, rng: &mut spawning::Rng| {
            armoury.and_then(|armoury| armoury.weapon(kind, items, rng))
        };
        let shield =
            |rng: &mut spawning::Rng| armoury.and_then(|armoury| armoury.shield(items, rng));
        let held = arm_by_rules(
            &mut placement,
            (rules, creature),
            (&npcs.pools, &npcs.gear, &npcs.makers.switches, &npcs.slots),
            (armoury.is_some(), weapon, shield),
            (items, hero),
            &mut rng,
        );
        bevy::log::debug!(
            "npcs: a {creature} of the scripts on {:?} takes {held:?} by {sector:?}'s rules",
            placement.cell
        );
        npcs.placements[index] = placement;
    }
    // An `Enter`'s creature, made again as its `CreateNPC` runs again, of the type that its
    // area's `RegionChange` list gives it now (`0x482F41`, #1063).
    let turn = area_types
        .filter(|_| npcs.placements[index].made.0 && npcs.placements[index].turns())
        .zip(streamer.area(at))
        .and_then(|(lists, area)| lists.turn(area, npcs.placements[index].creature.0));
    let turned = match turn {
        Some(turn) => match npcs
            .makers
            .retype(&npcs.placements[index], turn, &mut npcs.slots)
        {
            Ok(Some(turned)) => Some(turned),
            Ok(None) => return,
            Err(e) => {
                bevy::log::warn!("npcs: {e:#}");
                return;
            }
        },
        None => None,
    };
    // The creature maker's variant of its type (`0x480D68`, #1370), the same each time the same
    // record makes it.
    let base = turned.as_ref().unwrap_or(&npcs.placements[index]);
    let made_as = (!base.object).then(|| {
        let mut dice = spawning::Rng::of(base.cell.1, base.cell.0, index);
        spawning::made_variant(base.creature.0, &mut dice)
    });
    let turned = match made_as.filter(|&made| made != base.creature.0) {
        // As a pair of no flags turns it, its flags word kept.
        Some(made) => match npcs.makers.retype(
            base,
            quests::Turn {
                from: base.creature.0,
                to: made,
                flags: 0,
            },
            &mut npcs.slots,
        ) {
            Ok(Some(varied)) => Some(varied),
            Ok(None) => turned,
            Err(e) => {
                bevy::log::warn!("npcs: {e:#}");
                turned
            }
        },
        None => turned,
    };
    let placement = turned.as_ref().unwrap_or(&npcs.placements[index]);
    // During an `Enter`, an unnamed non-hostile creature spawns only when `DETAILLEVEL != 0`
    // (`0x482DF0`, `0x182EE78`).
    if detail == 0
        && !placement.object
        && placement.made.0
        && placement.name.is_none()
        && !minds::hostile_to_heroes(placement.side, placement.creature.0)
    {
        return;
    }
    // The start's and the `Init`s' creatures persist; the `Enter`s' are made again.
    let kept = !placement.object && !placement.made.0;
    let again = if kept {
        npcs.kept.again(index)
    } else if !placement.object {
        entered_again(&mut npcs.entered, index)
    } else {
        Again::Anew
    };
    // Made anew, the level its record makes it at: the start's creature's as the game starts,
    // with the hero of its first level and its survival counter at 0; a sector's function's as
    // its sector comes in, and a region's `Init`'s as its region first came near (above), the
    // function having run at the load (docs/decisions/netscript.md, "Sectors' and regions'
    // functions run at the load").
    let made_at = matches!(again, Again::Anew).then(|| {
        if placement.started {
            npcs.scripted_level(placement, fight::HERO_LEVEL, fight::Played::default())
        } else {
            npcs.scripted_level(placement, hero, time)
        }
    });
    // A weapon that its model cannot shoot chosen anew at that level (`sdk_CREATENPC` at
    // `0x484C44`, #1217), the same each time the same record makes it.
    let rearmed = made_at.zip(armoury).and_then(|(level, armoury)| {
        let mut dice = spawning::Rng::of(placement.cell.0, placement.cell.1, index);
        npcs.makers
            .rearmed(placement, (level, armoury, &mut dice), &mut npcs.slots)
    });
    let placement = rearmed.as_ref().unwrap_or(placement);
    // Made anew at a `DefPos` of a radius, it takes a cell of its own about it, its home there
    // (`0x474528`, `0x4833EF`; #2442).
    let drawn = matches!(again, Again::Anew)
        .then(|| spread_cell(placement, index, (heights, crowd), &npcs.drawn))
        .flatten();
    if let Some((x, y)) = drawn {
        npcs.drawn.insert((x, y));
    }
    let spread = drawn
        .and_then(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
        .filter(|&cell| cell != placement.cell)
        .map(|cell| Placement {
            cell,
            ..placement.clone()
        });
    let placement = spread.as_ref().unwrap_or(placement);
    let entity = match again {
        Again::Not => return,
        Again::Anew => {
            // A script's boss then at the hero's level now and more where it is hostile to the
            // hero, as a fill's (`0x550E50`).
            let level = made_at.unwrap_or_default();
            let values = npcs.values.get(&at).copied().unwrap_or_default();
            let level = placement.made_level(level, (hero, time), &values, &npcs.fight);
            spawn(
                commands,
                placement,
                heights,
                states,
                assets,
                (level, &npcs.fight, &npcs.items, &npcs.horses),
            )
        }
        Again::AtStood(stood) => respawn(
            commands,
            placement,
            stood,
            (heights, states, assets),
            (&npcs.fight, &npcs.items, &npcs.horses),
        ),
    };
    // A slave of Shaddar's lives while its sector is in the world, made again only by a load of
    // a save that kept it (docs/re/effects.md, "Shaddar's slaves"; [`place_again`], #3768), and
    // the big demon's illusion so, which ends of itself (#3059).
    if placement.scripted.is_some_and(|(kind, _)| {
        kind == opensacred_rules::shaddar::SLAVE
            || kind == opensacred_rules::particles::BIG_DEMON_ILLUSION
    }) {
        npcs.removed.insert(index);
    }
    // Its queue, a loaded save's or left as it went, which it takes on again (#2890, #5300), and
    // what it did, which it takes up once the frame's placements bear their names ([`take_up`]).
    if let Some(queue) = npcs.queues.remove(&index) {
        queue.give(commands, entity);
    }
    if let Some(left) = npcs.left.remove(&index) {
        commands.entity(entity).insert(TakesUp(left));
    }
    // An item lies as the rules make it, once, of its level kept (#1125).
    let laid = if placement.lies || placement.quest.is_some() {
        laid_item(
            (&mut npcs.laid, npcs.values.get(&at), &npcs.fight),
            (index, placement),
            (hero, made),
        )
    } else {
        plain_item(placement.creature.0)
    };
    // A quest's item lies to be picked up as a drop, its taking's function with it (#1256).
    if let Some(take) = &placement.quest {
        commands.entity(entity).insert((
            QuestItem {
                take: take.clone(),
                index,
                name: placement.key.clone(),
            },
            drops::Lying {
                dropped: laid.clone(),
                resting: true,
            },
        ));
    }
    // An item of a `CreateObj` lies to be picked up as a drop (#1296).
    if placement.lies && placement.quest.is_none() {
        commands.entity(entity).insert((
            ScriptItem {
                index,
                uses: placement.uses.clone(),
                take: placement.taking.clone(),
            },
            // Its script name, by which the test `0x3A` and a `DelNPC` find it wherever the hero
            // puts it (#3147, #3217).
            drops::Lying {
                dropped: opensacred_rules::drops::Dropped {
                    script: placement.key.as_ref().map(|key| key.to_lowercase()),
                    ..laid.clone()
                },
                resting: true,
            },
        ));
    }
    // A special, which takes a label under Alt by its name or its type's (#1425).
    if placement.special {
        commands
            .entity(entity)
            .insert(Special(placement.creature.0));
    }
    // A lying item of a `res:` name goes by its text (#1360), and so does a creature, whose click
    // names it so (#1674), and a special, whose label shows it (#1425).
    if (placement.lies || placement.quest.is_some() || !placement.object || placement.special)
        && let Some(name) = placement.key.as_deref().and_then(TextName::of)
    {
        commands.entity(entity).insert(name);
    }
    if !placement.object {
        commands.entity(entity).insert(PlacementIndex(index));
    }
    // Its name in a save's references, an object's too (#3755).
    if let Ok(index) = u32::try_from(index) {
        commands.entity(entity).insert(Named(Id::Placed(index)));
    }
    // An object goes by its name for a `DelNPC` (#2758).
    if placement.object
        && let Some(name) = &placement.name
    {
        commands.entity(entity).insert(ObjectName(name.clone()));
    }
    // An `Enter`'s creature keeps what it was made of, which a `RegionChange` changes (#1064).
    if placement.made.0 && !placement.object {
        commands
            .entity(entity)
            .insert(Remakes(Box::new(placement.clone())));
    }
    // A door whose trigger is open, as it was left, as the scripts set it while it was gone or
    // as a save keeps it, stands open as it comes (#952, #3830).
    if placement.door
        && placement
            .trigger
            .as_ref()
            .is_some_and(|trigger| npcs.opened.contains(trigger))
    {
        commands.entity(entity).insert(Swing::placed_open());
    }
    // A container, emptied for good once opened (#1380).
    if let Some(function) = &placement.container {
        commands
            .entity(entity)
            .insert(crate::containers::Container::new(
                placement.creature.0,
                assets.load_tracked(placement.model.clone()),
                (function.clone(), placement.trigger.clone()),
                index,
                npcs.emptied.contains(&index),
            ));
    }
    if kept {
        let placed = Placed {
            at,
            source: Source::Kept(index),
        };
        npcs.kept.spawned(&placed);
        commands.entity(entity).insert(placed);
    }
    streamer.adopt(commands, at, entity);
    // A kept creature comes again with the weapon chosen for it (`respawn`).
    if kept
        && turned.is_none()
        && let Some(rearmed) = rearmed
    {
        npcs.placements[index] = rearmed;
    }
}

/// The cell that the creature or object of `placement`, made anew at a `DefPos` of a radius,
/// takes about it (`quests::Place::drawn`, the field reader's draw at `0x474528`;
/// docs/decisions/netscript.md, "Places' cells drawn by their records"): one that
/// may be walked on at its level, is not a building cell ([`Heights::is_building_cell`]), and has
/// no creature standing in it nor made there in this frame (`drawn`), as the original's test of a
/// cell (`0x472AF0`) refuses the masses, the walls, building cells and the cells that a creature
/// holds, a cell of no loaded sector free; drawn by dice of its record, so that the same record
/// makes it at the same cell. None for a placement of no radius.
pub(super) fn spread_cell(
    placement: &Placement,
    index: usize,
    (heights, crowd): (&Heights, Option<&crowd::Crowd>),
    drawn: &HashSet<(i32, i32)>,
) -> Option<(i32, i32)> {
    if placement.spread <= 0 {
        return None;
    }
    let (x, y) = placement.cell;
    let place = quests::Place {
        cell: (i32::try_from(x).ok()?, i32::try_from(y).ok()?),
        radius: placement.spread,
        level: placement.layer,
    };
    let floor = usize::try_from(placement.layer).ok().filter(|&f| f > 0);
    let level_of = |cell| {
        floor.and_then(|floor| {
            heights
                .building_on_floor(cell, floor)
                .and_then(|building| heights.floor_level(building, floor))
        })
    };
    let mut dice = spawning::Rng::of(x, y, index);
    Some(place.drawn(&mut dice, |cell| {
        let level = level_of(cell);
        !heights.holds(cell)
            || (heights.walkable_on(cell, level)
                && !heights.is_building_cell(cell)
                && !drawn.contains(&cell)
                && crowd.is_none_or(|crowd| !crowd.crowded(cell, level, Entity::PLACEHOLDER)))
    }))
}

/// One `FillSector` or `FillRegion` (`0x47C610`) run's sector, cell box and fill parameters.
struct FillRun<'a> {
    at: (u32, u32),
    origin: (i32, i32),
    size: (u32, u32),
    fill: &'a spawning::Fill,
    values: spawning::SpawnValues,
    seed_index: usize,
    group_index: usize,
}

/// Spawns one `FillSector` or `FillRegion` (`0x47C610`) run into its sector over its cell box.
fn spawn_fill_run(
    commands: &mut Commands,
    npcs: &mut Npcs,
    streamer: &mut Streamer,
    (heights, states, assets, dungeons): (
        &Heights,
        &buildings::Buildings,
        &AssetServer,
        &daynight::Dungeons,
    ),
    run: FillRun<'_>,
    (hero, time, detail, armoury): (u32, fight::Played, u8, Option<Armoury>),
) {
    let FillRun {
        at,
        origin,
        size,
        fill,
        values,
        seed_index,
        group_index,
    } = run;
    let side = u32::try_from(SIDE).unwrap_or(64);
    let fill = &*spawning::at_detail(fill, detail);
    let mut rng = spawning::Rng::of(at.0, at.1, seed_index);
    let first = fill
        .entries
        .first()
        .and_then(|entry| npcs.classes.get(&entry.creature).copied());
    let factor = if spawning::animals(first) {
        npcs.factors.animals
    } else {
        npcs.factors.enemies
    };
    let cells = size.0.saturating_mul(size.1);
    let count = spawning::count_in(fill, cells, values, hero, factor, &mut rng);
    // One level for all the creatures of the run, before they are made (`0x47D187`, #582).
    let shared = fight::fill_level(&values, hero, time, &npcs.fight, &mut rng);
    let made_list = {
        let ground = spawning::Ground {
            origin,
            dungeon: dungeons.sector(at),
            class: |creature| npcs.classes.get(&creature).copied(),
            walkable: |cell| heights.walkable_on(cell, None),
            flags: |cell| heights.flags(cell),
        };
        spawning::make_in(fill, count, size, &ground, &mut rng)
    };
    let assets_dir = npcs.makers.assets.clone();
    for made in made_list {
        if !npcs.templates.contains_key(&made.creature) {
            let _ = npcs.template(made.creature, &assets_dir);
        }
        let (Some(template), Ok(cx), Ok(cy)) = (
            npcs.templates.get(&made.creature),
            u32::try_from(made.cell.0),
            u32::try_from(made.cell.1),
        ) else {
            continue;
        };
        let mut placement = template.clone();
        placement.cell = (cx, cy);
        // Its items by the sector's rules, in its hands, and its clips by what it holds; a
        // crossbow its model cannot shoot another weapon of the run's level (#1217).
        let rules = npcs.rules.get(&at).map(Vec::as_slice).unwrap_or_default();
        let weapon = |kind, rng: &mut spawning::Rng| {
            armoury.and_then(|armoury| armoury.weapon(kind, shared, rng))
        };
        let shield =
            |rng: &mut spawning::Rng| armoury.and_then(|armoury| armoury.shield(shared, rng));
        let held = arm_by_rules(
            &mut placement,
            (rules, made.creature),
            (&npcs.pools, &npcs.gear, &npcs.makers.switches, &npcs.slots),
            (armoury.is_some(), weapon, shield),
            (shared, hero),
            &mut rng,
        );
        if !held.is_empty() {
            bevy::log::debug!(
                "npcs: a {} of {at:?}'s fills on {:?} takes {held:?}",
                made.creature,
                placement.cell,
            );
        }
        // A magician's spell of the rule (#2949), or its mark cleared.
        match spell_of(rules, made.creature, &mut rng) {
            Some(Given::Spell(spell)) => placement.spell = spell,
            Some(Given::Unmarked) => placement.unmarked = true,
            None => {}
        }
        // The name its rules call it by (#3071).
        placement.called = called_of(rules, made.creature);
        // A random heading, as the creature maker gives one (`rand() % 361`).
        placement.heading = f32::from(u16::try_from(rng.below(361)).unwrap_or(0));
        // A hostile one bit 0, a peaceful one its type's behaviour (`0x480D40`), and a critter
        // its constructor's bit (`0x52DE40`), which no `CreateNPC` writes over; the run's flags
        // word that a `ReplaceSpawn` or `FillRegion` gave it OR'd in, bit 0 by its hostility, a
        // peaceful one of a word taking no behaviour of its type (`0x480FBE`, `0x481048`; #3073).
        placement.creature.2 |= crowd::constructed(made.creature, placement.creature.1)
            | match (made.hostile, fill.word) {
                (true, word) => word | crowd::HOSTILE,
                (false, 0) => ai::of_type(made.creature),
                (false, word) => word & !crowd::HOSTILE,
            };
        // Its side as the creature maker leaves it for the entry's hostility (#580).
        placement.side = minds::made_side(placement.class, made.creature, made.hostile);
        // A pack's group, by its sector, its record and its leader (docs/decisions/ai.md,
        // "A fill's group numbered by its sector, record and leader").
        placement.group = made.pack.and_then(|leader| {
            let run = u32::try_from(group_index * 100 + leader).ok()? % 1000;
            Some((at.0 % 100 * 100 + at.1 % 100) * 1000 + run)
        });
        // A boss or a champion, at the hero's level and more where it is hostile to the hero
        // (`0x47E6B7`, `0x550E50`); any other at the run's level, one or two more on a dungeon's
        // sector (#570), held at its sector's highest as the creature maker sets it (#562), a
        // horse's not.
        placement.rank = fight::Rank::of_fill(made.creature, made.hostile, &mut rng, &npcs.fight);
        let level = if placement.rank == fight::Rank::Common {
            let horse = placement.class == HORSES_CLASS;
            let dungeon = dungeons.sector((cx / side, cy / side));
            let creature = (made.creature, horse);
            fight::filled_level(shared, dungeon, &values, creature, &npcs.fight, &mut rng)
        } else {
            placement.made_level(1, (hero, time), &values, &npcs.fight)
        };
        // A black rider's horse, of the undead's side, brings its rider (`0x47E863`, #2288).
        let black = made.creature == minds::BLACK_HORSE;
        if black {
            placement.side = UNDEAD_SIDE;
        }
        let entity = spawn(
            commands,
            &placement,
            heights,
            states,
            assets,
            (level, &npcs.fight, &npcs.items, &npcs.horses),
        );
        let cell = placement.cell;
        let heading = placement.heading;
        let placed = Placed {
            at,
            source: Source::Filled(Box::new(placement)),
        };
        npcs.kept.spawned(&placed);
        commands.entity(entity).insert(placed);
        streamer.adopt(commands, at, entity);
        if black {
            black_rider(
                commands,
                (npcs, streamer),
                (at, cell, heading, entity),
                (shared, &values, &mut rng),
                (heights, states, assets),
            );
        }
    }
}

impl Npcs {
    /// Notes the region of each sector that comes in, of the areas `areas`, that comes near for
    /// the first time, with the hero's level and survival counter `now`: the original runs the
    /// region's `Init` then, before any sector's `Enter` (`0x492880`; docs/re/spawning.md, "The
    /// sectors' functions").
    pub(super) fn come_near(
        &mut self,
        areas: impl IntoIterator<Item = u8>,
        now: (u32, fight::Played),
    ) {
        for area in areas {
            self.near.entry(quests::region(area)).or_insert(now);
        }
    }

    /// The hero's level and survival counter by which the placement `index` is made: a region
    /// `Init`'s by those its region came near with ([`Self::come_near`]), its `Init` having run
    /// then, else `now`.
    pub(super) fn made_by(&self, index: usize, now: (u32, fight::Played)) -> (u32, fight::Played) {
        self.placements[index]
            .region
            .and_then(|region| self.near.get(&region).copied())
            .unwrap_or(now)
    }
}

/// Places the NPCs of every sector that came in, as entities of that sector, and marks the cells
/// that its objects take.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub fn place(
    mut commands: Commands,
    mut npcs: ResMut<Npcs>,
    mut streamer: ResMut<Streamer>,
    mut heights: ResMut<Heights>,
    states: Res<buildings::Buildings>,
    dungeons: Res<daynight::Dungeons>,
    assets: Res<AssetServer>,
    (experience, difficulty): (Res<fight::Experience>, Option<Res<crate::game::Difficulty>>),
    (played, replacements, area_types): (
        Res<drops::Survival>,
        Option<Res<crate::scripts::ScriptReplacements>>,
        Option<Res<crate::scripts::ScriptAreaTypes>>,
    ),
    (items, settings): (
        Option<Res<drops::Tables>>,
        Option<Res<crate::settings::Settings>>,
    ),
    crowd: Option<Res<crowd::Crowd>>,
    bodies: Query<(&fight::Base, Option<&fight::Holding>), With<hero::Body>>,
) {
    let npcs = &mut *npcs;
    npcs.drawn.clear();
    let crowd = crowd.as_deref();
    let hero = experience.level;
    // The options' detail, at whose lowest the fills leave the animals out (`0x47CADD`).
    let detail = settings
        .as_deref()
        .map_or(2, |settings| settings.graphics.detail);
    let time = played.time(bodies.iter().next().and_then(|(_, holding)| holding));
    let area_types = area_types.as_ref().map(|lists| &lists.0);
    let side = u32::try_from(SIDE).unwrap_or(64);
    // The weapons' choice, once the drops' tables are read, for the hero, or one of no class
    // before it stands in the world (#1217).
    let chooser = bodies.iter().next().map_or(
        opensacred_rules::drops::Hero {
            creature: 0,
            level: hero,
            ..opensacred_rules::drops::Hero::default()
        },
        |(base, _)| drops::hero(base, hero),
    );
    let armoury = items.as_ref().map(|items| Armoury {
        catalogue: items.catalogue(),
        hero: &chooser,
    });
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let made = items.as_deref().map(|items| (items, difficulty));
    // The placements that the play's scripts made in the sectors in the world (#1014).
    for index in std::mem::take(&mut npcs.pending) {
        let (x, y) = npcs.placements[index].cell;
        place_index(
            &mut commands,
            npcs,
            (index, (x / side, y / side)),
            (&heights, &states, &assets, crowd),
            (hero, time, area_types, detail),
            (armoury, made),
            &mut streamer,
        );
    }
    // Runtime `FillRegion` records targeting already-loaded sectors (`0x47C610`).
    for (index, (at, region_fill)) in std::mem::take(&mut npcs.pending_fills)
        .into_iter()
        .enumerate()
    {
        let mut values = npcs.values.get(&at).copied().unwrap_or_default();
        if values.highest == u32::MAX
            && let Some((lowest, highest)) = region_fill.levels
        {
            values.lowest = lowest;
            values.highest = highest;
        }
        spawn_fill_run(
            &mut commands,
            npcs,
            &mut streamer,
            (&heights, &states, &assets, &dungeons),
            FillRun {
                at,
                origin: region_fill.origin,
                size: region_fill.size,
                fill: &region_fill.fill,
                values,
                seed_index: 20_000 + index,
                group_index: 80 + index,
            },
            (hero, time, detail, armoury),
        );
    }
    let loaded: Vec<(u32, u32)> = streamer.sectors().collect();
    let coming: Vec<u8> = loaded
        .iter()
        .filter(|at| !npcs.spawned.contains(at))
        .map(|&at| streamer.area(at).unwrap_or(0))
        .collect();
    npcs.come_near(coming, (hero, time));
    for &at in &loaded {
        if npcs.spawned.contains(&at) {
            continue;
        }
        npcs.spawned.insert(at);
        npcs.last_enter = Some(at);
        // The patched triggers' cells: of the ground for floors 0 and 1, of the building's floor
        // for 1 and above, and floor-1 static bit-2 entrance cells for floor 0 (`0x463F50`,
        // `0x636C10`). Opened triggers record an explicit open override so nibble-1/2 quest gates
        // opened before the sector loaded become walkable on entry.
        apply_trigger_patches(npcs, &mut heights, at);
        let indices = npcs.by_sector.get(&at).cloned().unwrap_or_default();
        for index in indices {
            place_index(
                &mut commands,
                npcs,
                (index, at),
                (&heights, &states, &assets, crowd),
                (hero, time, area_types, detail),
                (armoury, made),
                &mut streamer,
            );
        }
        // The fills' creatures that went with the sector come back where they stood, or it fills
        // anew, by the area that filled last (#1107).
        let area_of = |sector| u16::from(streamer.area(sector).unwrap_or(0));
        let filling = npcs
            .fills
            .get(&at)
            .is_some_and(|fills| !fills.is_empty())
            .then(|| area_of(at));
        let bound = if dungeons.sector(at) {
            npcs.respawns.dungeon
        } else {
            npcs.respawns.open
        };
        let entered = npcs.kept.enter(at, filling, f64::from(bound), area_of);
        bevy::log::debug!(
            "npcs: {at:?} comes in, {} of its fills back, filling {}",
            entered.back.len(),
            if entered.fill { "anew" } else { "nothing" }
        );
        let had_back = !entered.back.is_empty();
        // The crabs and fish of its waters where none comes back (`0x4939F0`), or at a load since
        // a save keeps none (docs/decisions/saves.md, "Crabs and fish made anew at a load"), once
        // the sectors about it are in.
        if (!had_back || entered.loaded) && !npcs.waters.contains(&at) {
            npcs.waters.push(at);
        }
        // A kept black horse's rider seated on it again, on the cell it shares with it
        // (`0x493E2B`, #2288); one whose horse comes back no more stands on foot.
        let horses: Vec<(u32, u32)> = entered
            .back
            .iter()
            .filter(|(placement, _)| placement.creature.0 == minds::BLACK_HORSE)
            .map(|(_, stood)| stood.cell)
            .collect();
        let mut horses_back = Vec::new();
        let mut riders_back = Vec::new();
        for (mut placement, stood) in entered.back {
            if placement.rides && !horses.contains(&stood.cell) {
                on_foot(&mut placement, &npcs.slots);
            }
            let cell = stood.cell;
            let (horse, rider) = (placement.creature.0 == minds::BLACK_HORSE, placement.rides);
            let entity = respawn(
                &mut commands,
                &placement,
                stood,
                (&heights, &states, &assets),
                (&npcs.fight, &npcs.items, &npcs.horses),
            );
            let placed = Placed {
                at,
                source: Source::Filled(Box::new(placement)),
            };
            npcs.kept.spawned(&placed);
            commands.entity(entity).insert(placed);
            streamer.adopt(&mut commands, at, entity);
            if horse {
                horses_back.push((cell, entity));
            } else if rider {
                riders_back.push((cell, entity));
            }
        }
        for (cell, rider) in riders_back {
            if let Some(i) = horses_back.iter().position(|&(at, _)| at == cell) {
                let (_, horse) = horses_back.swap_remove(i);
                commands
                    .queue(move |world: &mut bevy::prelude::World| seat_rider(world, rider, horse));
            }
        }
        // One-shot `FillRegion` slices clipped to this sector (`0x47C610`; e.g. `Region20Init`):
        // run once on first entry when no kept creatures returned.
        if !had_back
            && !npcs.region_filled.contains(&at)
            && let Some(region_fills) = npcs.region_fills.get(&at).cloned()
        {
            npcs.region_filled.insert(at);
            for (index, region_fill) in region_fills.iter().enumerate() {
                let mut values = npcs.values.get(&at).copied().unwrap_or_default();
                if values.highest == u32::MAX
                    && let Some((lowest, highest)) = region_fill.levels
                {
                    values.lowest = lowest;
                    values.highest = highest;
                }
                spawn_fill_run(
                    &mut commands,
                    npcs,
                    &mut streamer,
                    (&heights, &states, &assets, &dungeons),
                    FillRun {
                        at,
                        origin: region_fill.origin,
                        size: region_fill.size,
                        fill: &region_fill.fill,
                        values,
                        seed_index: 10_000 + index,
                        group_index: 50 + index,
                    },
                    (hero, time, detail, armoury),
                );
            }
        }
        if !entered.fill {
            continue;
        }
        // The creatures that the sector's fills make, on cells at random that they may stand
        // on, the same ones each time the sector comes in (`spawning`).
        let Some(fills) = npcs.fills.get(&at) else {
            continue;
        };
        // As the scripts' `ReplaceSpawn`s of its area change them (#55).
        let area = streamer.area(at).unwrap_or(0);
        let fills: Vec<spawning::Fill> = match &replacements {
            Some(replacements) if !replacements.0.is_empty() => fills
                .iter()
                .map(|fill| replacements.0.fill(area, fill))
                .collect(),
            _ => fills.clone(),
        };
        let values = npcs.values.get(&at).copied().unwrap_or_default();
        let (Ok(x0), Ok(y0)) = (i32::try_from(at.0 * 64), i32::try_from(at.1 * 64)) else {
            continue;
        };
        for (index, fill) in fills.iter().enumerate() {
            spawn_fill_run(
                &mut commands,
                npcs,
                &mut streamer,
                (&heights, &states, &assets, &dungeons),
                FillRun {
                    at,
                    origin: (x0, y0),
                    size: (64, 64),
                    fill,
                    values,
                    seed_index: index,
                    group_index: index,
                },
                (hero, time, detail, armoury),
            );
        }
    }
    // The waters' crabs and fish of the sectors come in anew, the same ones each time, once no
    // sector is building: their cells' rings may reach into the next sectors.
    if streamer.building() == 0 {
        for at in std::mem::take(&mut npcs.waters) {
            if loaded.contains(&at) {
                swimmers(
                    &mut commands,
                    npcs,
                    &mut streamer,
                    at,
                    (&heights, &states, &assets),
                    &dungeons,
                );
            }
        }
    }
    // Sectors that went out place their NPCs again when they come back, as [`Kept`] has it.
    npcs.spawned.retain(|at| loaded.contains(at));
}

/// Spawns the crabs and fish of the waters of sector `at`, come in with no creatures kept
/// (`0x4939F0`, `spawning::swimmers`): of its liquid materials, its area and whether it is a
/// dungeon, the cells of the loaded sectors alone, each at level 1, peaceful, facing its way. A
/// crab, which no `Creature.pak` record describes, is made of the record that [`Npcs::read`] makes
/// its type (`opensacred_rules::fight::recordless`, #664); a type that the game has no template
/// of is left out. A save keeps none: a load makes them so again (docs/decisions/saves.md,
/// "Crabs and fish made anew at a load").
pub(super) fn swimmers(
    commands: &mut Commands,
    npcs: &mut Npcs,
    streamer: &mut Streamer,
    at: (u32, u32),
    (heights, states, assets): (&Heights, &buildings::Buildings, &AssetServer),
    dungeons: &daynight::Dungeons,
) {
    let side = u32::try_from(SIDE).unwrap_or(64);
    let (Some(liquids), Ok(x0), Ok(y0)) = (
        heights.liquids(at),
        i32::try_from(at.0 * side),
        i32::try_from(at.1 * side),
    ) else {
        return;
    };
    let waters = spawning::Waters {
        origin: (x0, y0),
        liquids,
        area: streamer.area(at).unwrap_or(0),
        dungeon: dungeons.sector(at),
        bed: |cell| heights.liquid_bed(cell),
    };
    // A generator of its own, apart from the fills' records'.
    let mut rng = spawning::Rng::of(at.0, at.1, usize::MAX);
    for swimmer in spawning::swimmers(&waters, &mut rng) {
        let (Some(template), Ok(cx), Ok(cy)) = (
            npcs.templates.get(&swimmer.creature),
            u32::try_from(swimmer.cell.0),
            u32::try_from(swimmer.cell.1),
        ) else {
            bevy::log::debug!(
                "npcs: no {} in the water of {},{}",
                swimmer.creature,
                swimmer.cell.0,
                swimmer.cell.1
            );
            continue;
        };
        let mut placement = template.clone();
        placement.cell = (cx, cy);
        placement.plain = true;
        // Its direction on the grid (`0x44DD90`) as the screen's angle that turns to it.
        let (gx, gy) = swimmer.facing;
        placement.heading = (gx + gy).atan2(2.0 * (gx - gy)).to_degrees();
        // Its constructor's bits alone, no behaviour: the creature maker does not make it.
        placement.creature.2 = crowd::constructed(swimmer.creature, placement.creature.1);
        let entity = spawn(
            commands,
            &placement,
            heights,
            states,
            assets,
            (PLAIN_LEVEL, &npcs.fight, &npcs.items, &npcs.horses),
        );
        // Not kept as it goes, lacking the fills' mark (`+0x2B8` bit `0x80`): made again at the
        // next coming in where none comes back.
        streamer.adopt(commands, at, entity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_inits_creature_takes_the_heros_level_as_its_region_first_came_near() {
        // docs/re/spawning.md, "The sectors' functions": a region's `Init` runs once, as the
        // first sector of one of its areas comes into the 3 × 3; the areas 15 to 18 make the
        // region 24, the area 10 the region 6.
        let mut npcs = super::super::tests::bare_npcs();
        let played = |minutes| fight::Played { minutes, sets: 0 };
        let of = |region| Placement {
            region,
            ..Placement::default()
        };
        npcs.placements = vec![of(Some(24)), of(Some(6)), of(None)];
        npcs.come_near([15, 0], (3, played(10)));
        // The region 24 near at the level 3; a later area of it changes nothing.
        npcs.come_near([16, 10], (7, played(40)));
        let now = (12, played(90));
        assert_eq!(npcs.made_by(0, now), (3, played(10)));
        assert_eq!(npcs.made_by(1, now), (7, played(40)));
        // Another function's placement by the hero now.
        assert_eq!(npcs.made_by(2, now), now);
        // A region not near yet, as in a save that kept none: by the hero now.
        npcs.placements.push(of(Some(51)));
        assert_eq!(npcs.made_by(3, now), now);
        // A save keeps them.
        let saved = npcs.saved();
        let mut loaded = super::super::tests::bare_npcs();
        loaded.placements = npcs.placements.clone();
        loaded.resume(saved, |_| None);
        assert_eq!(loaded.made_by(0, now), (3, played(10)));
        // An older save keeps none.
        let older: Saved = ron::from_str(
            "(records: [], opened: [], marked: [], locked: [], taken: [], emptied: [], laid: {})",
        )
        .unwrap();
        assert!(older.near.is_empty());
    }

    #[test]
    fn standing_sector_with_living_fills_spawns_swimmers_on_load_while_reentry_skips_them() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Cell, Sector};

        let make_ponds = || {
            let mut cells = Vec::with_capacity(SIDE * SIDE);
            for r in 0..SIDE {
                for c in 0..SIDE {
                    // 4×4 shallow ponds separated by grass so every interior cell (all parities)
                    // has 8 water neighbours (ring 1) and 7 < 14 water cells at ring 2.
                    let water = r % 7 < 4 && c % 7 < 4;
                    cells.push(Cell {
                        tile: 0,
                        overlays: Vec::new(),
                        heights: if water { [-5; 4] } else { [0; 4] },
                        light: [255; 4],
                        heights2: [0; 4],
                        offsets: [0; 2],
                        flags: 0,
                        ground: if water { 0x90 } else { 0x40 },
                    });
                }
            }
            let mut heights = Heights::default();
            heights.add(&Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0, 0],
                cells,
                statics: Vec::new(),
                layers: Vec::new(),
                buildings: Vec::new(),
            });
            heights
        };

        let run_case = |standing: bool| -> usize {
            let mut npcs = super::super::tests::bare_npcs();
            for id in [spawning::CRAB, spawning::FISH[0], spawning::FISH[1]] {
                npcs.templates.insert(
                    id,
                    Placement {
                        creature: (id, 0, 0),
                        ..Placement::default()
                    },
                );
            }
            let fill_placement = Placement {
                creature: (999, 0, 0),
                cell: (5, 5),
                ..Placement::default()
            };
            let stood = Stood {
                cell: (5, 5),
                layer: 0,
                heading: 0.0,
                health: fight::Health {
                    current: 20,
                    most: 20,
                    level: 1,
                },
                marked: false,
            };
            npcs.kept
                .filled
                .insert((0, 0), vec![(fill_placement, stood)]);
            if standing {
                npcs.kept.standing.insert((0, 0));
            }

            let shared = std::sync::Arc::new(crate::sectors::Shared {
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
                tables: crate::tables::Tables::new(std::path::Path::new("")),
                shadows: None,
            });
            let mut streamer = crate::sectors::Streamer::empty(shared);
            let mut app = App::new();
            app.add_plugins(bevy::asset::AssetPlugin::default());
            let dummy = app.world_mut().spawn_empty().id();
            {
                let mut commands = app.world_mut().commands();
                streamer.adopt(&mut commands, (0, 0), dummy);
            }
            app.world_mut().flush();
            app.insert_resource(npcs)
                .insert_resource(streamer)
                .insert_resource(make_ponds())
                .init_resource::<buildings::Buildings>()
                .init_resource::<daynight::Dungeons>()
                .init_resource::<fight::Experience>()
                .init_resource::<drops::Survival>();
            app.world_mut().run_system_once(place).unwrap();
            let fills = app.world_mut().query::<&Placed>().iter(app.world()).count();
            assert_eq!(fills, 1, "kept living fill must respawn");
            app.world_mut()
                .query_filtered::<&Npc, Without<Placed>>()
                .iter(app.world())
                .count()
        };

        assert!(
            run_case(true) > 0,
            "loaded standing sector with living fills must spawn swimmers anew"
        );
        assert_eq!(
            run_case(false),
            0,
            "non-standing sector returning kept fills must skip swimmers (0x4939F0)"
        );
    }
}
