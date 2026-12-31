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
    /// Whether its `items.pak` category is `minds::STILL_CATEGORY` (`0x20`).
    pub(super) still: bool,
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
        fill_items_level: None,
        keep_items: false,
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
        still: kind.still,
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
/// in the game of the seed `game` (`rand() % 2`, docs/re/spawning.md, "`CreateNPC`'s level";
/// docs/decisions/spawning.md, "Sectors' creatures kept and seeded"):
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
            // A start's horse by the hero's starting riding skill (0 for a new game, or the
            // imported hero's riding skill after `0x6058A0`).
            let riding = if placement.started {
                self.start_hero.2
            } else {
                self.riding
            };
            fight::Raise::Horse { riding }
        } else {
            fight::Raise::Played(played)
        };
        let mut dice = level_dice(placement.cell, self.game);
        fight::scripted_level(values, hero, raise, creature, &self.fight, &mut dice)
    }

    /// Whether sector `at` has been populated by [`place`] and has not unloaded since.
    pub(crate) fn is_spawned(&self, at: (u32, u32)) -> bool {
        self.spawned.contains(&at)
    }

    /// Marks sector `at` as populated in tests without running [`place`].
    #[cfg(test)]
    pub(crate) fn mark_spawned(&mut self, at: (u32, u32)) {
        self.spawned.insert(at);
    }

    /// Sets the hero's starting `(level, played, riding)` from an imported hero (`0x60DB60` →
    /// `0x6058A0` before `0x46F9B0`; docs/re/underworld.md, "The engine's start") and updates
    /// pre-seeded `default_view_near` regions before the first sector spawns.
    pub(crate) fn set_start_hero(&mut self, level: u32, played: fight::Played, riding: u32) {
        self.start_hero = (level, played, riding);
        self.riding = riding;
        for value in self.near.values_mut() {
            *value = (level, played);
        }
    }

    /// Records an imported hero's starting stats on `Npcs` and flags the first `place` pass to
    /// refresh them once `equipment::refit` has recomputed worn set and skill bonuses.
    pub(crate) fn mark_imported_start(&mut self, level: u32, played: fight::Played, riding: u32) {
        self.set_start_hero(level, played, riding);
        self.pending_start_hero = true;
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

/// The riding's skill, whose level raises a script's horse (`0x582450`;
/// docs/re/spawning.md, "`CreateNPC`'s level").
pub(crate) const RIDING: u8 = 22;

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
            (
                level,
                &npcs.fight,
                (&npcs.items, &npcs.sockets),
                &npcs.horses,
            ),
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
    (hero, start_hero, made): (u32, u32, Option<Laying>),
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
    let hero = if placement.started { start_hero } else { hero };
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
        // Deterministic cell-seeded roll (docs/decisions/spawning.md, "Sectors' creatures kept and
        // seeded").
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
            (
                &npcs.pools,
                &npcs.gear,
                &npcs.makers.switches,
                &npcs.slots,
                &npcs.type_names,
            ),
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
    // record makes it (docs/decisions/spawning.md, "Sectors' creatures kept and seeded").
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
    // Made anew, the level its record makes it at: the start's creature's as the game starts
    // (with the starting hero's level, survival, and riding — level 1 / 0 / 0 for a new game,
    // or the imported hero's values after `0x6058A0`); a sector's function's as its sector comes
    // in, and a region's `Init`'s as its region first came near (above), the function having run
    // at the load (docs/decisions/netscript.md, "Sectors' and regions' functions run at the load").
    let made_at = matches!(again, Again::Anew).then(|| {
        if placement.started {
            npcs.scripted_level(placement, npcs.start_hero.0, npcs.start_hero.1)
        } else {
            npcs.scripted_level(placement, hero, time)
        }
    });
    // A weapon that its model cannot shoot chosen anew at that level (`sdk_CREATENPC` at
    // `0x484C44`, #1217), the same each time the same record makes it (docs/decisions/spawning.md,
    // "Sectors' creatures kept and seeded").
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
                (
                    level,
                    &npcs.fight,
                    (&npcs.items, &npcs.sockets),
                    &npcs.horses,
                ),
            )
        }
        Again::AtStood(stood) => respawn(
            commands,
            placement,
            stood,
            (heights, states, assets),
            (&npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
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
            (hero, npcs.start_hero.0, made),
        )
    } else {
        plain_item(placement.creature.0)
    };
    let item_level = super::entities::placement_level(placement, heights);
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
                level: item_level,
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
                level: item_level,
            },
        ));
    }
    // A special, which takes a label under Alt by its name or its type's (#1425) and, for
    // signposts, runs its `Take:` function when clicked (`signposts`).
    if placement.special {
        commands.entity(entity).insert(Special {
            kind: placement.creature.0,
            take: placement.taking.clone(),
        });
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
    // A container, emptied for good once opened (#1380; docs/decisions/items.md, "Containers
    // emptied by their placements").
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
    let level_of = |cell| floor.and_then(|floor| heights.on_floor(cell, floor));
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

/// One `FillSector` or `FillRegion` (`0x47C610`) run's reference sector, `MakeGroup` rules
/// sector, persistence mode, cell box and fill parameters.
struct FillRun<'a> {
    /// Sector for RNG seeding, pack group IDs, and corner dungeon check (`0x63D1C0`).
    at: (u32, u32),
    /// Sector whose `MakeGroup` rules apply (`Some(at)` for `FillSector`, `npcs.last_enter` for
    /// `FillRegion` outside an `Enter`).
    rules_at: Option<(u32, u32)>,
    /// True for `FillRegion` (outside an `Enter`: creatures lack `+0x2B8` bit `0x80` and persist
    /// across sector exits and area changes via `Source::RegionFilled` / `Kept::region_kept`).
    persistent: bool,
    origin: (i32, i32),
    size: (u32, u32),
    fill: &'a spawning::Fill,
    values: spawning::SpawnValues,
    seed_index: usize,
    group_index: usize,
}

/// Margin in cells around a fill box loaded into [`Heights`] so [`spawning::is_open`] sees
/// neighbouring sectors' terrain (docs/decisions/spawning.md, "Fills skip isolated walkable
/// pockets").
const POCKET_MARGIN: i32 = 24;

/// Ensures `heights` holds the terrain cells of every sector overlapped by `(origin, size)` plus
/// [`POCKET_MARGIN`] cells so `FillSector` and `FillRegion` (`0x47C610`) test walkability,
/// cell flags, and [`spawning::is_open`] connectivity deterministically across sector borders.
fn ensure_box_heights(
    origin: (i32, i32),
    size: (u32, u32),
    npcs: &Npcs,
    streamer: &mut Streamer,
    heights: &mut Heights,
) {
    for sector in box_sectors(origin, size, POCKET_MARGIN) {
        if streamer.ensure_cells(sector, heights) {
            apply_trigger_patches(npcs, heights, sector);
        }
    }
}

/// Runs one `FillSector` or `FillRegion` (`0x47C610`) over its whole cell box: `FillSector`
/// spawns immediately into `at` as `Source::Filled`; `FillRegion` (`persistent`) ensures terrain
/// cells for the full box, spawns creatures in already-spawned sectors immediately as
/// `Source::RegionFilled`, and parks those in unloaded sectors in `Kept::region_kept` to spawn
/// on first sector entry.
fn spawn_fill_run(
    commands: &mut Commands,
    npcs: &mut Npcs,
    streamer: &mut Streamer,
    (heights, states, assets, dungeons): (
        &mut Heights,
        &buildings::Buildings,
        &AssetServer,
        &daynight::Dungeons,
    ),
    run: FillRun<'_>,
    (hero, time, detail, armoury): (u32, fight::Played, u8, Option<Armoury>),
) {
    let FillRun {
        at,
        rules_at,
        persistent,
        origin,
        size,
        fill,
        values,
        seed_index,
        group_index,
    } = run;
    ensure_box_heights(origin, size, npcs, streamer, heights);
    let side = u32::try_from(SIDE).unwrap_or(64);
    let fill = &*spawning::at_detail(fill, detail);
    // Deterministic sector-seeded roll (docs/decisions/spawning.md, "Sectors' creatures kept and
    // seeded").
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
    let raised = npcs.fight.raised(&values);
    let count = spawning::count_in(fill, cells, raised, hero, factor, &mut rng);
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
        placement.made = (!persistent, false);
        // A black rider's horse (`0x47E863`–`0x47EFA5`, #2288) takes no `MakeGroup` items,
        // spells or names, clears its `+0x1F4` flags word to `0` (not `HOSTILE`), and takes
        // the undead's side before bringing its rider (`black_rider`).
        let black = made.creature == minds::BLACK_HORSE;
        if !black {
            // Its items by the active `Enter`'s rules, in its hands, and its clips by what it
            // holds; a crossbow its model cannot shoot another weapon of the run's level (#1217).
            let rules = rules_at
                .and_then(|sector| npcs.rules.get(&sector))
                .map(Vec::as_slice)
                .unwrap_or_default();
            let weapon = |kind, rng: &mut spawning::Rng| {
                armoury.and_then(|armoury| armoury.weapon(kind, shared, rng))
            };
            let shield =
                |rng: &mut spawning::Rng| armoury.and_then(|armoury| armoury.shield(shared, rng));
            let held = arm_by_rules(
                &mut placement,
                (rules, made.creature),
                (
                    &npcs.pools,
                    &npcs.gear,
                    &npcs.makers.switches,
                    &npcs.slots,
                    &npcs.type_names,
                ),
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
            // A magician's spell of the rules (`0x47EFE7`–`0x47F0E2`, #2949), and its mark clear.
            let (spell, unmarked) = spell_of(rules, made.creature, &mut rng);
            if let Some(spell) = spell {
                placement.spell = spell;
            }
            if unmarked {
                placement.unmarked = true;
            }
            // The name its rules call it by (#3071).
            placement.called = called_of(rules, made.creature);
        }
        // A random heading, as the creature maker gives one (`rand() % 361`).
        placement.heading = f32::from(u16::try_from(rng.below(361)).unwrap_or(0));
        if black {
            placement.creature.2 = 0;
            placement.side = UNDEAD_SIDE;
        } else {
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
        }
        // A pack's group, by its sector, its record and its leader (docs/decisions/ai.md,
        // "A fill's group numbered by its sector, record and leader").
        placement.group = made.pack.and_then(|leader| {
            let run = u32::try_from(group_index * 100 + leader).ok()? % 1000;
            Some((at.0 % 100 * 100 + at.1 % 100) * 1000 + run)
        });
        // A boss or a champion, at the hero's level and more where it is hostile to the hero
        // (`0x47E6B7`, `0x550E50`); any other at the run's level, one or two more on a dungeon's
        // sector (#570), held at its own sector's highest as `FillSector` sets it (`0x63D0C0`,
        // `0x564D60`), a horse's not.
        let cell_sector = (cx / side, cy / side);
        let cell_values = npcs.values.get(&cell_sector).copied();
        placement.rank = fight::Rank::of_fill(made.creature, made.hostile, &mut rng, &npcs.fight);
        let level = if placement.rank == fight::Rank::Common {
            let horse = placement.class == HORSES_CLASS;
            let dungeon = dungeons.sector(cell_sector);
            let creature = (made.creature, horse);
            fight::filled_level(
                shared,
                dungeon,
                cell_values.as_ref(),
                creature,
                &npcs.fight,
                &mut rng,
            )
        } else {
            let rank_values = cell_values.unwrap_or_default();
            placement.made_level(1, (hero, time), &rank_values, &npcs.fight)
        };
        // `FillSector` (`0x47D34B`, `0x47F8E0`) makes all its creatures' items at the fill run's
        // shared level (at most 300), before per-creature dungeon/sector/rank levelling.
        placement.fill_items_level = Some(shared.min(300));
        let cell = placement.cell;
        let heading = placement.heading;
        if persistent && !npcs.spawned.contains(&cell_sector) {
            npcs.kept
                .region_kept
                .entry(cell_sector)
                .or_default()
                .push(RegionCreature {
                    placement,
                    level,
                    stood: None,
                });
            if black
                && let Some((rider, rider_level)) = build_black_rider(
                    npcs,
                    (cell, heading, (false, false)),
                    (shared, cell_values.as_ref(), &mut rng),
                )
            {
                npcs.kept
                    .region_kept
                    .entry(cell_sector)
                    .or_default()
                    .push(RegionCreature {
                        placement: rider,
                        level: rider_level,
                        stood: None,
                    });
            }
            continue;
        }
        let target_sector = if persistent { cell_sector } else { at };
        let entity = spawn(
            commands,
            &placement,
            heights,
            states,
            assets,
            (
                level,
                &npcs.fight,
                (&npcs.items, &npcs.sockets),
                &npcs.horses,
            ),
        );
        let source = if persistent {
            Source::RegionFilled(Box::new(placement))
        } else {
            Source::Filled(Box::new(placement))
        };
        let placed = Placed {
            at: target_sector,
            source,
        };
        npcs.kept.spawned(&placed);
        commands.entity(entity).insert(placed);
        streamer.adopt(commands, target_sector, entity);
        if black {
            black_rider(
                commands,
                (npcs, streamer),
                (target_sector, cell, heading, entity, persistent),
                (shared, cell_values.as_ref(), &mut rng),
                (heights, states, assets),
            );
        }
    }
}

/// Runs one whole-box `FillRegion` (`0x47C610`) persistently over its full rectangle, using its
/// origin corner sector for `SpawnValues` (falling back to `0x33` levels), dungeon check
/// (`0x63D1C0`), RNG seed, and pack group IDs.
fn run_region_fill(
    commands: &mut Commands,
    npcs: &mut Npcs,
    streamer: &mut Streamer,
    (heights, states, assets, dungeons): (
        &mut Heights,
        &buildings::Buildings,
        &AssetServer,
        &daynight::Dungeons,
    ),
    region_fill: &RegionFill,
    (seed_index, group_index): (usize, usize),
    (hero, time, detail, armoury): (u32, fight::Played, u8, Option<Armoury>),
) {
    let side = i32::try_from(SIDE).unwrap_or(64);
    let (Ok(sx), Ok(sy)) = (
        u32::try_from(region_fill.origin.0 / side),
        u32::try_from(region_fill.origin.1 / side),
    ) else {
        return;
    };
    let corner = (sx, sy);
    let mut values = npcs.values.get(&corner).copied().unwrap_or_default();
    if values.highest == u32::MAX
        && let Some((lowest, highest)) = region_fill.levels
    {
        values.lowest = lowest;
        values.highest = highest;
    }
    let rules_at = npcs.last_enter;
    spawn_fill_run(
        commands,
        npcs,
        streamer,
        (heights, states, assets, dungeons),
        FillRun {
            at: corner,
            rules_at,
            persistent: true,
            origin: region_fill.origin,
            size: region_fill.size,
            fill: &region_fill.fill,
            values,
            seed_index,
            group_index,
        },
        (hero, time, detail, armoury),
    );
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
    clippy::type_complexity,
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
    (played, scripts): (
        Res<drops::Survival>,
        Option<Res<crate::scripts::ScriptState>>,
    ),
    (items, settings): (
        Option<Res<drops::Tables>>,
        Option<Res<crate::settings::Settings>>,
    ),
    crowd: Option<Res<crowd::Crowd>>,
    (bodies, hero_start): (
        Query<(&Transform, &fight::Base, Option<&fight::Holding>), With<hero::Body>>,
        Option<Res<hero::Hero>>,
    ),
) {
    let npcs = &mut *npcs;
    npcs.drawn.clear();
    let crowd = crowd.as_deref();
    let hero = experience.level;
    // The options' detail, at whose lowest the fills leave the animals out (`0x47CADD`).
    let detail = settings
        .as_deref()
        .map_or(2, |settings| settings.graphics.detail);
    let time = played.time(bodies.iter().next().and_then(|(.., holding)| holding));
    if npcs.pending_start_hero {
        let riding = bodies
            .iter()
            .next()
            .map(|(_, base, holding)| {
                let empty = fight::Holds::default();
                let holds = holding.map_or(&empty, |holding| &holding.0);
                fight::hero_skills(base, hero, holds)
                    .into_iter()
                    .find(|&(skill, _)| skill == RIDING)
                    .map_or(0, |(_, level)| level)
            })
            .unwrap_or(npcs.riding);
        npcs.set_start_hero(hero, time, riding);
        npcs.pending_start_hero = false;
    }
    let area_types = scripts
        .as_deref()
        .map(crate::scripts::ScriptState::area_types);
    let replacements = scripts
        .as_deref()
        .map(crate::scripts::ScriptState::replacements);
    let side = u32::try_from(SIDE).unwrap_or(64);
    // The weapons' choice, once the drops' tables are read, for the hero, or one of no class
    // before it stands in the world (#1217).
    let chooser = bodies.iter().next().map_or(
        opensacred_rules::drops::Hero {
            creature: 0,
            level: hero,
            ..opensacred_rules::drops::Hero::default()
        },
        |(_, base, holding)| drops::hero(base, hero, holding),
    );
    let hero_at = crate::sectors::hero_point(
        bodies.iter().map(|(at, ..)| at.translation),
        hero_start.as_deref(),
    );
    let armoury = items.as_ref().map(|items| Armoury {
        catalogue: items.catalogue(),
        hero: &chooser,
    });
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let made = items.as_deref().map(|items| (items, difficulty));
    let loaded: Vec<(u32, u32)> = streamer.sectors().collect();
    // Sectors that went out place their NPCs again when they come back, as [`Kept`] has it;
    // prune before draining `pending` and `FillRegion` queues so sectors unloaded this frame do
    // not spawn into unloaded ground.
    npcs.spawned.retain(|at| loaded.contains(at));
    // The placements that the play's scripts made in the sectors in the world (#1014).
    for index in std::mem::take(&mut npcs.pending) {
        let (x, y) = npcs.placements[index].cell;
        let at = (x / side, y / side);
        if !npcs.spawned.contains(&at) {
            continue;
        }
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
    // Only sectors inside the active 3 × 3 about the hero enter and populate (`0x6263B0`,
    // `0x492880`, `0x47CCEC`–`0x47CDEF`); sectors pre-warmed in the outer 5 × 5 ring at wide
    // zoom stay unpopulated until the hero nears them, so they neither evict the current area's
    // kept fills nor stamp regions early.
    let active: Vec<(u32, u32)> = match hero_at {
        Some(point) => loaded
            .iter()
            .copied()
            .filter(|&at| crate::sectors::sector_brought_in(point, at))
            .collect(),
        None => loaded.clone(),
    };
    let coming: Vec<u8> = active
        .iter()
        .filter(|at| !npcs.spawned.contains(at))
        .map(|&at| streamer.area(at).unwrap_or(0))
        .collect();
    npcs.come_near(coming, (hero, time));
    // Whole-box start/init `FillRegion` records (`0x47C610`, e.g. `Region20Init`): each runs once
    // when its trigger fires, placing creatures into `Kept::region_kept` (or spawning immediately
    // into already-spawned sectors) so they persist across sector exits and area changes.
    let due_region_fills: Vec<(usize, RegionFill, (u32, fight::Played))> = npcs
        .region_fills
        .iter()
        .enumerate()
        .filter(|(idx, _)| !npcs.region_fills_done.contains(idx))
        .filter_map(|(idx, (trigger, fill))| {
            let when = match *trigger {
                FillTrigger::Start if !active.is_empty() => (npcs.start_hero.0, npcs.start_hero.1),
                FillTrigger::Region(region) => npcs.near.get(&region).copied()?,
                FillTrigger::Sector(sector)
                    if npcs.spawned.contains(&sector) || active.contains(&sector) =>
                {
                    (hero, time)
                }
                _ => return None,
            };
            Some((idx, fill.clone(), when))
        })
        .collect();
    for (idx, region_fill, (fill_hero, fill_time)) in due_region_fills {
        npcs.region_fills_done.insert(idx);
        run_region_fill(
            &mut commands,
            npcs,
            &mut streamer,
            (&mut heights, &states, &assets, &dungeons),
            &region_fill,
            (10_000 + idx, 50 + idx),
            (fill_hero, fill_time, detail, armoury),
        );
    }
    // Runtime `FillRegion` records run once over their whole box (`0x47C610`).
    for region_fill in std::mem::take(&mut npcs.pending_fills) {
        let serial = npcs.region_fill_runs;
        npcs.region_fill_runs = npcs.region_fill_runs.saturating_add(1);
        run_region_fill(
            &mut commands,
            npcs,
            &mut streamer,
            (&mut heights, &states, &assets, &dungeons),
            &region_fill,
            (20_000 + serial, 80 + serial),
            (hero, time, detail, armoury),
        );
    }
    for &at in &active {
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
        // Persistent `FillRegion` creatures waiting in this sector (`0x47C610`, `0x4811B7`):
        // spawned on first arrival or respawned where they stood, unaffected by `FillSector`
        // area eviction or the respawn gate.
        if let Some(region_kept) = npcs.kept.region_kept.remove(&at) {
            let horses: Vec<(u32, u32)> = region_kept
                .iter()
                .filter(|c| c.placement.creature.0 == minds::BLACK_HORSE)
                .map(|c| c.stood.map_or(c.placement.cell, |stood| stood.cell))
                .collect();
            let mut horses_back = Vec::new();
            let mut riders_back = Vec::new();
            for RegionCreature {
                mut placement,
                level,
                stood,
            } in region_kept
            {
                let cell = stood.map_or(placement.cell, |stood| stood.cell);
                if placement.rides && !horses.contains(&cell) {
                    on_foot(&mut placement, &npcs.slots);
                }
                let (horse, rider) = (placement.creature.0 == minds::BLACK_HORSE, placement.rides);
                let entity = match stood {
                    Some(stood) => respawn(
                        &mut commands,
                        &placement,
                        stood,
                        (&heights, &states, &assets),
                        (&npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
                    ),
                    None => spawn(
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
                    ),
                };
                let placed = Placed {
                    at,
                    source: Source::RegionFilled(Box::new(placement)),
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
                if let Some(i) = horses_back.iter().position(|&(pos, _)| pos == cell) {
                    let (_, horse) = horses_back.swap_remove(i);
                    commands.queue(move |world: &mut bevy::prelude::World| {
                        seat_rider(world, rider, horse);
                    });
                }
            }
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
                (&npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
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
        let fills: Vec<spawning::Fill> = match replacements {
            Some(replacements) if !replacements.is_empty() => fills
                .iter()
                .map(|fill| replacements.fill(area, fill))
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
                (&mut heights, &states, &assets, &dungeons),
                FillRun {
                    at,
                    rules_at: Some(at),
                    persistent: false,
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
}

/// Spawns the crabs and fish of the waters of sector `at`, come in with no creatures kept
/// (`0x4939F0`, `spawning::swimmers`; docs/decisions/spawning.md, "Crabs and fish by the loaded
/// sectors"): of its liquid materials, its area and whether it is a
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
    // A generator of its own, apart from the fills' records' (docs/decisions/spawning.md,
    // "Sectors' creatures kept and seeded").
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
            (
                PLAIN_LEVEL,
                &npcs.fight,
                (&npcs.items, &npcs.sockets),
                &npcs.horses,
            ),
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
            streamer.mark_loaded((0, 0));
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

    #[test]
    fn spawn_fill_run_raises_density_bounds_caps_followers_by_own_sector_and_handles_missing_values()
     {
        use opensacred_data::world::{Cell, Sector};

        type SectorWalkable<'a> = ((u32, u32), &'a dyn Fn(usize, usize) -> bool);
        let make_heights = |sectors: &[SectorWalkable<'_>]| {
            let mut heights = Heights::default();
            for &((sx, sy), walkable) in sectors {
                let mut cells = Vec::with_capacity(SIDE * SIDE);
                for r in 0..SIDE {
                    for c in 0..SIDE {
                        cells.push(Cell {
                            tile: 0,
                            overlays: Vec::new(),
                            heights: [0; 4],
                            light: [255; 4],
                            heights2: [0; 4],
                            offsets: [0; 2],
                            flags: if walkable(c, r) { 0 } else { 1 },
                            ground: 0x40,
                        });
                    }
                }
                heights.add(&Sector {
                    x: sx,
                    y: sy,
                    id: 0,
                    liquids: [0, 0],
                    cells,
                    statics: Vec::new(),
                    layers: Vec::new(),
                    buildings: Vec::new(),
                });
            }
            heights
        };
        let empty_streamer = || {
            Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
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
            }))
        };

        // 1. Gold (`OffLevel = 35, LevelKap = 120`): hero level 36 is at raised lowest (1 + 35),
        // so `count_in` must pick `raised_a` (6), not `raised_b` (18).
        {
            let mut app = App::new();
            app.add_plugins(bevy::asset::AssetPlugin::default());
            let mut npcs = super::super::tests::bare_npcs();
            let row = |name: &str, values: &[i32]| opensacred_data::tables::BalanceVariable {
                name: name.to_owned(),
                offset: 0,
                value: opensacred_data::tables::BalanceValue::I32s(values.to_vec()),
            };
            let balance = opensacred_data::tables::Balance {
                variables: vec![
                    row("BaseOffLevel", &[1, 3, 5, 8, 0, 0]),
                    row("OffLevelProz", &[9, 14, 19, 25, 0, 0]),
                    row("LevelKap", &[50, 120, 190, 250, 0, 0]),
                    row("OffLevel", &[0, 35, 70, 128, 0, 0]),
                ],
                ..opensacred_data::tables::Balance::default()
            };
            npcs.fight = fight::Rules(opensacred_rules::fight::Rules::at(
                Some(&balance),
                opensacred_rules::drops::Difficulty::Gold,
            ));
            npcs.factors = spawning::Factors {
                animals: 1.0,
                enemies: 1.0,
            };
            // Non-pack class 1 creature so every rolled count spawns without dropping extra leaders.
            npcs.classes.insert(200, 1);
            npcs.templates.insert(
                200,
                Placement {
                    creature: (200, 0, 0),
                    class: 1,
                    ..Placement::default()
                },
            );
            let values = spawning::SpawnValues {
                density: 50,
                lowest: 1,
                highest: 4,
            };
            npcs.values.insert((0, 0), values);
            let fill = spawning::Fill {
                per_area: (4, 12, 4096),
                entries: vec![spawning::Entry {
                    creature: 200,
                    weight: 100,
                    hostile: true,
                }],
                hostile: true,
                word: 0,
            };
            let mut heights = make_heights(&[((0, 0), &|_, _| true)]);
            let states = buildings::Buildings::default();
            let dungeons = daynight::Dungeons::default();
            let assets = app.world().resource::<AssetServer>().clone();
            let mut streamer = empty_streamer();
            {
                let mut commands = app.world_mut().commands();
                spawn_fill_run(
                    &mut commands,
                    &mut npcs,
                    &mut streamer,
                    (&mut heights, &states, &assets, &dungeons),
                    FillRun {
                        at: (0, 0),
                        rules_at: Some((0, 0)),
                        persistent: false,
                        origin: (0, 0),
                        size: (64, 64),
                        fill: &fill,
                        values,
                        seed_index: 0,
                        group_index: 0,
                    },
                    (36, fight::Played::default(), 2, None),
                );
            }
            app.world_mut().flush();
            let count = app.world_mut().query::<&Placed>().iter(app.world()).count();
            assert_eq!(
                count, 6,
                "Gold level-36 hero must use raised lowest (36) -> raised_a = 6, not raised_b = 18"
            );
        }

        // 2. Pack followers landing in neighbour sector `(2, 0)` (highest 4) from a fill in
        // `(1, 0)` (highest 38) must be capped at 4, not 38.
        {
            let mut app = App::new();
            app.add_plugins(bevy::asset::AssetPlugin::default());
            let mut npcs = super::super::tests::bare_npcs();
            npcs.factors = spawning::Factors {
                animals: 1.0,
                enemies: 1.0,
            };
            for id in [567_u32, 568] {
                npcs.classes.insert(id, 3);
                npcs.templates.insert(
                    id,
                    Placement {
                        creature: (id, 0, 0),
                        class: 3,
                        ..Placement::default()
                    },
                );
            }
            let values_a = spawning::SpawnValues {
                density: 0,
                lowest: 25,
                highest: 38,
            };
            let values_b = spawning::SpawnValues {
                density: 0,
                lowest: 1,
                highest: 4,
            };
            npcs.values.insert((1, 0), values_a);
            npcs.values.insert((2, 0), values_b);
            // Border strip: box `(126..128, 10..20)` in `(1, 0)` has `c >= 60` walkable in `(1, 0)`
            // (so 3-in-a-row along `-x` succeeds) and `c <= 2` walkable in `(2, 0)`, so followers
            // placed within `±2` cells of the leader cross into `(2, 0)`.
            let mut heights = make_heights(&[
                ((1, 0), &|c, r| (10..20).contains(&r) && c >= 60),
                ((2, 0), &|c, r| (8..22).contains(&r) && c <= 2),
            ]);
            let fill = spawning::Fill {
                per_area: (10, 10, 20),
                entries: vec![
                    spawning::Entry {
                        creature: 567,
                        weight: 100,
                        hostile: false,
                    },
                    spawning::Entry {
                        creature: 568,
                        weight: 200,
                        hostile: false,
                    },
                ],
                hostile: false,
                word: 0,
            };
            let states = buildings::Buildings::default();
            let dungeons = daynight::Dungeons::default();
            let assets = app.world().resource::<AssetServer>().clone();
            let mut streamer = empty_streamer();
            {
                let mut commands = app.world_mut().commands();
                spawn_fill_run(
                    &mut commands,
                    &mut npcs,
                    &mut streamer,
                    (&mut heights, &states, &assets, &dungeons),
                    FillRun {
                        at: (1, 0),
                        rules_at: Some((1, 0)),
                        persistent: false,
                        origin: (126, 10),
                        size: (2, 10),
                        fill: &fill,
                        values: values_a,
                        seed_index: 0,
                        group_index: 0,
                    },
                    (35, fight::Played::default(), 2, None),
                );
            }
            app.world_mut().flush();
            let cross: Vec<u32> = app
                .world_mut()
                .query::<(&Transform, &fight::Health)>()
                .iter(app.world())
                .filter_map(|(t, h)| {
                    let (cx, _) = paths::cell_of(t.translation.x, t.translation.z);
                    (cx >= 128).then_some(h.level)
                })
                .collect();
            assert!(
                !cross.is_empty(),
                "expected at least one cross-border follower in (2, 0)"
            );
            assert!(
                cross.iter().all(|&lvl| lvl == 4),
                "cross-border followers in (2, 0) must cap at 4, got {cross:?}"
            );
        }

        // 3. Sector absent from `npcs.values`: fill of black horse `261` with rider `256` on
        // Bronze must not overflow `Rank::Boss.held`, capping the rider at `0 + LevelUpBoss` (2).
        {
            let mut app = App::new();
            app.add_plugins(bevy::asset::AssetPlugin::default());
            let mut npcs = super::super::tests::bare_npcs();
            npcs.factors = spawning::Factors {
                animals: 1.0,
                enemies: 1.0,
            };
            npcs.classes.insert(minds::BLACK_HORSE, HORSES_CLASS);
            npcs.templates.insert(
                minds::BLACK_HORSE,
                Placement {
                    creature: (minds::BLACK_HORSE, 0, 0),
                    class: HORSES_CLASS,
                    ..Placement::default()
                },
            );
            npcs.templates.insert(
                minds::BLACK_RIDER,
                Placement {
                    creature: (minds::BLACK_RIDER, 0, 0),
                    class: 9,
                    ..Placement::default()
                },
            );
            let fill = spawning::Fill {
                per_area: (1, 1, 4096),
                entries: vec![spawning::Entry {
                    creature: minds::BLACK_HORSE,
                    weight: 100,
                    hostile: true,
                }],
                hostile: true,
                word: 0,
            };
            let mut heights = make_heights(&[((3, 0), &|_, _| true)]);
            let states = buildings::Buildings::default();
            let dungeons = daynight::Dungeons::default();
            let assets = app.world().resource::<AssetServer>().clone();
            let mut streamer = empty_streamer();
            {
                let mut commands = app.world_mut().commands();
                spawn_fill_run(
                    &mut commands,
                    &mut npcs,
                    &mut streamer,
                    (&mut heights, &states, &assets, &dungeons),
                    FillRun {
                        at: (3, 0),
                        rules_at: Some((3, 0)),
                        persistent: false,
                        origin: (192, 0),
                        size: (64, 64),
                        fill: &fill,
                        values: spawning::SpawnValues::default(),
                        seed_index: 0,
                        group_index: 0,
                    },
                    (30, fight::Played::default(), 2, None),
                );
            }
            app.world_mut().flush();
            let riders: Vec<(Entity, u32, bool)> = app
                .world_mut()
                .query::<(Entity, &ai::Mind, &fight::Health)>()
                .iter(app.world())
                .filter(|(_, m, _)| m.creature == minds::BLACK_RIDER)
                .map(|(e, m, h)| (e, h.level, m.thinks.fled()))
                .collect();
            assert_eq!(riders.len(), 1);
            assert_eq!(riders[0].1, 2);
            assert!(
                !riders[0].2,
                "fill black rider must not get mind.levelled()"
            );

            // Throwing the black rider onto foot preserves `!mind.fled()`, so a bow-armed black
            // rider on foot can still emit `Pursues::BacksOff` within 300.
            let rider_entity = riders[0].0;
            let rider_at = *app.world().get::<Transform>(rider_entity).unwrap();
            let placed = app.world().get::<Placed>(rider_entity).unwrap().clone();
            let health = *app.world().get::<fight::Health>(rider_entity).unwrap();
            let way = *app.world().get::<crowd::InTheWay>(rider_entity).unwrap();
            let horse = app
                .world_mut()
                .query::<(Entity, &ai::Mind)>()
                .iter(app.world())
                .find_map(|(e, m)| (m.creature == minds::BLACK_HORSE).then_some(e))
                .expect("black horse");
            {
                let mut commands = app.world_mut().commands();
                riders::throw_rider(
                    &mut commands,
                    (&npcs, &mut streamer),
                    (rider_entity, &rider_at, &placed, Some(&health), &way),
                    (horse, None, None),
                    (&heights, &states, &assets),
                );
            }
            app.world_mut().flush();
            let mut thrown_mind = app
                .world_mut()
                .query::<&ai::Mind>()
                .iter(app.world())
                .find(|m| m.creature == minds::BLACK_RIDER)
                .expect("thrown black rider")
                .clone();
            assert!(
                !thrown_mind.thinks.fled(),
                "thrown black rider must keep !mind.fled() on foot"
            );
            thrown_mind.ranged = true;
            assert!(thrown_mind.send_at_hero());
            let sight = minds::Pursuit {
                here: minds::Spot::new(0.0, 0.0),
                hero: minds::Spot::new(150.0, 0.0),
                walk: None,
                striking: false,
                health: Some((100, 100)),
                target_makes: false,
                listed: None,
                targeted: false,
                hero_size: 20,
                outdoors: true,
                fly_slot: false,
                ghost: false,
                ground: true,
                strikes_down: false,
                levels_meet: true,
                way: true,
                held: None,
                hired: false,
                boss: true,
                target_level: 1,
                time: 1.0,
            };
            let mut rng = spawning::Rng::of(0, 0, 1);
            let backed_off = (0..10).any(|_| {
                matches!(
                    thrown_mind.thinks.pursue(&sight, || true, &mut rng),
                    Some(minds::Pursues::BacksOff { .. })
                )
            });
            assert!(
                backed_off,
                "thrown bow black rider must back off within 300"
            );
        }
    }

    #[test]
    fn place_skips_prewarmed_outer_5_by_5_sectors_until_hero_nears() {
        use bevy::ecs::system::RunSystemOnce;

        // With hero in (50, 39) (area 1) and (52, 39) (area 4, pre-warmed 2 sectors away in
        // `streamer.loaded`), `place` must enter only the active 3 × 3: `(52, 39)` is neither
        // spawned nor flips `kept.last`, nor evicts area 1's kept state, nor stamps area 4's
        // region in `npcs.near` until the hero moves within 1 sector (`#6495`).
        let size = iso::CELL * SIDE as f32;
        let sector_centre = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let entry = |x, y, area| opensacred_data::world::SectorEntry {
            x,
            y,
            id: x + 100 * y,
            file: String::new(),
            music: 0,
            area,
            dungeon: false,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_resource::<Heights>()
            .init_resource::<buildings::Buildings>()
            .init_resource::<daynight::Dungeons>()
            .init_resource::<fight::Experience>()
            .init_resource::<drops::Survival>();
        let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world: opensacred_data::world::World {
                sectors: vec![entry(49, 39, 1), entry(50, 39, 1), entry(52, 39, 4)],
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
        let g1 = app.world_mut().spawn_empty().id();
        let g2 = app.world_mut().spawn_empty().id();
        streamer.mark_loaded((50, 39));
        streamer.mark_loaded((52, 39));
        {
            let mut commands = app.world_mut().commands();
            streamer.adopt(&mut commands, (50, 39), g1);
            streamer.adopt(&mut commands, (52, 39), g2);
        }
        app.insert_resource(streamer);
        app.world_mut().flush();

        let mut npcs = super::super::tests::bare_npcs();
        npcs.kept.last = Some(1);
        npcs.kept.times.insert((49, 39));
        npcs.kept.passed.insert((49, 39), 10.0);
        npcs.kept.clock = 500.0;
        npcs.fills.insert(
            (52, 39),
            vec![spawning::Fill {
                per_area: (1, 1, 4096),
                entries: vec![spawning::Entry {
                    creature: 200,
                    weight: 100,
                    hostile: true,
                }],
                hostile: true,
                word: 0,
            }],
        );
        app.insert_resource(npcs);

        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(sector_centre(50.0, 39.0)),
                fight::Base::default(),
                hero::Body::standing(),
            ))
            .id();

        app.world_mut().run_system_once(place).unwrap();
        let npcs = app.world().resource::<Npcs>();
        assert!(npcs.spawned.contains(&(50, 39)));
        assert!(!npcs.spawned.contains(&(52, 39)));
        assert_eq!(npcs.kept.last, Some(1));
        assert!(npcs.kept.times.contains(&(49, 39)));
        assert!(npcs.kept.passed.contains_key(&(49, 39)));
        let r1 = quests::region(1);
        let r4 = quests::region(4);
        assert_ne!(r1, r4);
        assert!(npcs.near.contains_key(&r1));
        assert!(!npcs.near.contains_key(&r4));

        // Moving hero to (51, 39) brings (52, 39) into the active 3 × 3 and enters it.
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = sector_centre(51.0, 39.0);
        app.world_mut().run_system_once(place).unwrap();
        let npcs = app.world().resource::<Npcs>();
        assert!(npcs.spawned.contains(&(52, 39)));
        assert_eq!(npcs.kept.last, Some(4));
        assert!(npcs.near.contains_key(&r4));
    }

    #[test]
    fn fill_black_horse_skips_rules_and_hostile_and_lazily_loads_rider_template() {
        use bevy::asset::AssetApp;
        use opensacred_data::world::{Cell, Sector};

        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<WorldAsset>()
            .init_asset::<Gltf>();
        let mut npcs = super::super::tests::bare_npcs();
        npcs.factors = spawning::Factors {
            animals: 1.0,
            enemies: 1.0,
        };
        npcs.classes.insert(minds::BLACK_HORSE, HORSES_CLASS);
        npcs.templates.insert(
            minds::BLACK_HORSE,
            Placement {
                creature: (minds::BLACK_HORSE, 0, 0),
                class: HORSES_CLASS,
                ..Placement::default()
            },
        );
        // Deliberately omit `BLACK_RIDER` from `npcs.templates`, supplying only `npcs.types` and
        // `npcs.slots` so `black_rider` must load the template lazily (`#6505`).
        npcs.types.insert(
            minds::BLACK_RIDER,
            Kind {
                model: "rider.glb".into(),
                texture: None,
                size: 30.0,
                speed: [100.0, 200.0],
                class: 9,
                base: fight::Base::default(),
                flags: 0,
                casts: true,
                woman: false,
                still: false,
            },
        );
        npcs.slots
            .insert("rider.glb".into(), motions::Slots::default());
        // Add a `MakeGroup` rule naming `BLACK_HORSE` with a weapon, spell, and name; none of
        // them may be applied to the horse (`0x47E863`).
        npcs.pools.insert(1, vec![1811]);
        npcs.gear.insert(
            1811,
            Gear {
                category: 1,
                kind: Some(7),
                parent: 0,
                model: None,
                texture: None,
                counts: true,
                sound: 0,
                size: 50.0,
                group: 0,
                ogre: false,
            },
        );
        npcs.rules.insert(
            (4, 0),
            vec![Rule {
                types: vec![minds::BLACK_HORSE],
                items: [(1, 100), (-1, 0), (-1, 0)],
                spells: vec![26],
                name: Some(12345),
            }],
        );
        let fill = spawning::Fill {
            per_area: (1, 1, 4096),
            entries: vec![spawning::Entry {
                creature: minds::BLACK_HORSE,
                weight: 100,
                hostile: true,
            }],
            hostile: true,
            word: crowd::HOSTILE,
        };
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 4,
            y: 0,
            id: 0,
            liquids: [0, 0],
            cells: vec![
                Cell {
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
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        let states = buildings::Buildings::default();
        let dungeons = daynight::Dungeons::default();
        let assets = app.world().resource::<AssetServer>().clone();
        let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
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
        }));
        {
            let mut commands = app.world_mut().commands();
            spawn_fill_run(
                &mut commands,
                &mut npcs,
                &mut streamer,
                (&mut heights, &states, &assets, &dungeons),
                FillRun {
                    at: (4, 0),
                    rules_at: Some((4, 0)),
                    persistent: false,
                    origin: (256, 0),
                    size: (64, 64),
                    fill: &fill,
                    values: spawning::SpawnValues {
                        density: 50,
                        lowest: 1,
                        highest: 10,
                    },
                    seed_index: 0,
                    group_index: 0,
                },
                (10, fight::Played::default(), 2, None),
            );
        }
        assert!(npcs.templates.contains_key(&minds::BLACK_RIDER));
        app.insert_resource(npcs);
        app.world_mut().flush();

        let mut horses = app.world_mut().query::<(
            &ai::Mind,
            &Arms,
            Option<&Called>,
            Option<&crate::riding::Ridden>,
        )>();
        let horse_rows: Vec<_> = horses
            .iter(app.world())
            .filter(|(m, ..)| m.creature == minds::BLACK_HORSE)
            .collect();
        assert_eq!(horse_rows.len(), 1);
        let (horse_mind, horse_arms, horse_called, ridden) = horse_rows[0];
        assert_eq!(horse_mind.flags, 0);
        assert_eq!(horse_mind.side, UNDEAD_SIDE);
        assert_eq!(horse_mind.spell, 0);
        assert!(horse_arms.holding.is_empty());
        assert!(horse_arms.worn.is_empty());
        assert!(horse_called.is_none());
        assert!(ridden.is_some(), "black rider must be seated on the horse");

        let mut riders = app
            .world_mut()
            .query::<(&ai::Mind, Option<&crate::riding::Seat>)>();
        let rider_rows: Vec<_> = riders
            .iter(app.world())
            .filter(|(m, _)| m.creature == minds::BLACK_RIDER)
            .collect();
        assert_eq!(rider_rows.len(), 1);
        let (rider_mind, seat) = rider_rows[0];
        assert!(rider_mind.hostile());
        assert_eq!(rider_mind.side, UNDEAD_SIDE);
        assert!(matches!(seat, Some(crate::riding::Seat::Riding { .. })));
    }

    #[test]
    fn fill_region_runs_once_over_whole_box_and_persists_across_area_changes() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Cell, Sector, SectorEntry};

        let entry = |x, y, area| SectorEntry {
            x,
            y,
            id: x + 100 * y,
            file: String::new(),
            music: 0,
            area,
            dungeon: false,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let walkable_sector = |x, y| Sector {
            x,
            y,
            id: 0,
            liquids: [0, 0],
            cells: vec![
                Cell {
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
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };

        // 1. A 2 × 2 multi-sector `RegionFill` (`128 × 128 = 16384` cells) with
        // `per_area = (1, 1, 16384)` must spawn exactly 1 creature across all four sectors (not 4
        // per-sector clipped slices), and a 12-creature leader-class run over the same box shares
        // one run level and one leader cap of 1 (at most one pack group across all four sectors).
        let region_id = quests::region(10);
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_resource::<buildings::Buildings>()
            .init_resource::<daynight::Dungeons>()
            .init_resource::<fight::Experience>()
            .init_resource::<drops::Survival>();

        let mut heights = Heights::default();
        for sy in 10..=11 {
            for sx in 10..=11 {
                heights.add(&walkable_sector(sx, sy));
            }
        }
        heights.add(&walkable_sector(20, 20));
        app.insert_resource(heights);

        let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world: opensacred_data::world::World {
                sectors: vec![
                    entry(10, 10, 10),
                    entry(11, 10, 10),
                    entry(10, 11, 10),
                    entry(11, 11, 10),
                    entry(20, 20, 20),
                ],
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(std::path::Path::new("")),
            shadows: None,
        }));
        let anchor = app.world_mut().spawn_empty().id();
        streamer.mark_loaded((10, 10));
        {
            let mut commands = app.world_mut().commands();
            streamer.adopt(&mut commands, (10, 10), anchor);
        }
        app.insert_resource(streamer);
        app.world_mut().flush();

        let mut npcs = super::super::tests::bare_npcs();
        npcs.factors = spawning::Factors {
            animals: 1.0,
            enemies: 1.0,
        };
        // Non-pack creature 200 (class 1) for exact single-creature box count test, and pack
        // creature 300 (class 14, leader every 3–4) for shared leader cap test.
        for (id, class) in [(200_u32, 1_u8), (300_u32, 14_u8)] {
            npcs.classes.insert(id, class);
            npcs.templates.insert(
                id,
                Placement {
                    creature: (id, 0, 0),
                    class,
                    ..Placement::default()
                },
            );
        }
        let values = spawning::SpawnValues {
            density: 0,
            lowest: 5,
            highest: 15,
        };
        for sy in 10..=11 {
            for sx in 10..=11 {
                npcs.values.insert((sx, sy), values);
            }
        }
        npcs.values.insert((20, 20), values);
        npcs.region_fills.push((
            FillTrigger::Region(region_id),
            RegionFill {
                origin: (640, 640),
                size: (128, 128),
                levels: None,
                fill: spawning::Fill {
                    per_area: (1, 1, 16_384),
                    entries: vec![spawning::Entry {
                        creature: 200,
                        weight: 100,
                        hostile: true,
                    }],
                    hostile: true,
                    word: 1,
                },
            },
        ));
        npcs.region_fills.push((
            FillTrigger::Region(region_id),
            RegionFill {
                origin: (640, 640),
                size: (128, 128),
                levels: None,
                fill: spawning::Fill {
                    per_area: (12, 12, 16_384),
                    entries: vec![spawning::Entry {
                        creature: 300,
                        weight: 100,
                        hostile: true,
                    }],
                    hostile: true,
                    word: 1,
                },
            },
        ));
        // Also put a regular `FillSector` on (20, 20) in area 20 to trigger an area change.
        npcs.fills.insert(
            (20, 20),
            vec![spawning::Fill {
                per_area: (1, 1, 4096),
                entries: vec![spawning::Entry {
                    creature: 200,
                    weight: 100,
                    hostile: true,
                }],
                hostile: true,
                word: 0,
            }],
        );
        app.insert_resource(npcs);

        // Entering sector (10, 10) brings `region_id` near: both whole-box `FillRegion`s run once.
        app.world_mut().run_system_once(place).unwrap();

        let spawned_200 = app
            .world_mut()
            .query::<(&Placed, &ai::Mind)>()
            .iter(app.world())
            .filter(|(_, m)| m.creature == 200)
            .count();
        let kept_200: usize = app
            .world()
            .resource::<Npcs>()
            .kept
            .region_kept
            .values()
            .flatten()
            .filter(|c| c.placement.creature.0 == 200)
            .count();
        assert_eq!(
            spawned_200 + kept_200,
            1,
            "1-creature FillRegion over 4 sectors must make 1 total creature, not 4"
        );

        let mut groups_300: HashSet<u32> = app
            .world_mut()
            .query::<&ai::Mind>()
            .iter(app.world())
            .filter(|m| m.creature == 300)
            .filter_map(|m| m.group)
            .collect();
        for c in app
            .world()
            .resource::<Npcs>()
            .kept
            .region_kept
            .values()
            .flatten()
            .filter(|c| c.placement.creature.0 == 300)
        {
            if let Some(group) = c.placement.group {
                groups_300.insert(group);
            }
        }
        assert_eq!(
            groups_300.len(),
            1,
            "whole-box FillRegion must share a single leader cap (one pack group), got {groups_300:?}"
        );
        assert_eq!(app.world().resource::<Npcs>().region_fills_done.len(), 2);

        // 2. Simulate sector (10, 10) leaving with a wounded FillRegion creature and a FillSector
        // creature, then entering area 20's FillSector (evicting area 10 from `kept.filled`), and
        // returning to (10, 10): the FillRegion creature must persist wounded while the FillSector
        // creature is evicted.
        {
            let mut npcs = app.world_mut().resource_mut::<Npcs>();
            let region_p = Placed {
                at: (10, 10),
                source: Source::RegionFilled(Box::new(Placement {
                    creature: (200, 0, 1),
                    class: 1,
                    cell: (645, 645),
                    ..Placement::default()
                })),
            };
            let fill_p = Placed {
                at: (10, 10),
                source: Source::Filled(Box::new(Placement {
                    creature: (200, 0, 1),
                    class: 1,
                    cell: (646, 646),
                    ..Placement::default()
                })),
            };
            let wounded = Stood {
                cell: (645, 645),
                layer: 0,
                heading: 90.0,
                health: fight::Health {
                    current: 5,
                    most: 40,
                    level: 7,
                },
                marked: false,
            };
            npcs.kept.gone(&region_p, Some(wounded));
            npcs.kept.gone(
                &fill_p,
                Some(Stood {
                    cell: (646, 646),
                    ..wounded
                }),
            );
            // A killed FillRegion creature (`stood == None`) is dropped permanently.
            npcs.kept.gone(&region_p, None);
            assert!(npcs.kept.filled.contains_key(&(10, 10)));
            assert!(npcs.kept.region_kept.contains_key(&(10, 10)));
            // Area 20 enters and fills, evicting area 10 from `kept.filled` but not `region_kept`.
            let entered = npcs.kept.enter((20, 20), Some(20), 300.0, |s| {
                if s == (20, 20) { 20 } else { 10 }
            });
            assert!(entered.fill);
            assert!(!npcs.kept.filled.contains_key(&(10, 10)));
            let survived: Vec<&RegionCreature> = npcs
                .kept
                .region_kept
                .get(&(10, 10))
                .into_iter()
                .flatten()
                .filter(|c| c.stood == Some(wounded))
                .collect();
            assert_eq!(
                survived.len(),
                1,
                "living FillRegion creature must survive area change; killed one must not"
            );
        }

        // 3. `Saved` + `resume` preserves `region_fills_done` and clears `pending_fills` so
        // play-time `FillRegion` records in `saved.records` do not double-spawn on load.
        {
            let mut npcs = app.world_mut().resource_mut::<Npcs>();
            npcs.records.push(vec![opensacred_data::netscript::Record {
                kind: FILL_REGION,
                body: opensacred_data::netscript::Body::Operands(vec![
                    opensacred_data::netscript::Operand {
                        tag: 0x04,
                        value: opensacred_data::netscript::Value::I32x3([640, 640, 0]),
                    },
                    opensacred_data::netscript::Operand {
                        tag: 0x0D,
                        value: opensacred_data::netscript::Value::I32x3([767, 767, 0]),
                    },
                    opensacred_data::netscript::Operand {
                        tag: 0x35,
                        value: opensacred_data::netscript::Value::I32x3([1, 1, 16_384]),
                    },
                    opensacred_data::netscript::Operand {
                        tag: 0x19,
                        value: opensacred_data::netscript::Value::I32x3([200, 100, 1]),
                    },
                ]),
            }]);
            let saved = npcs.saved();
            let mut loaded = super::super::tests::bare_npcs();
            loaded.resume(saved, |_| None);
            assert_eq!(loaded.region_fills_done.len(), 2);
            assert!(
                loaded.pending_fills.is_empty(),
                "resume must not re-queue already-run play-time FillRegion records"
            );
        }
    }

    #[test]
    fn imported_hero_defers_placing_and_levels_start_placements_regions_and_fills() {
        use bevy::prelude::{IntoScheduleConfigs, Update, not, resource_exists};
        use opensacred_data::world::{Cell, Sector, SectorEntry};

        let entry = |x, y, area| SectorEntry {
            x,
            y,
            id: x + 100 * y,
            file: String::new(),
            music: 0,
            area,
            dungeon: false,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let walkable_sector = |x, y| Sector {
            x,
            y,
            id: 0,
            liquids: [0, 0],
            cells: vec![
                Cell {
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
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };

        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_resource::<buildings::Buildings>()
            .init_resource::<daynight::Dungeons>()
            .init_resource::<fight::Experience>()
            .init_resource::<drops::Survival>();

        let mut heights = Heights::default();
        heights.add(&walkable_sector(10, 10));
        app.insert_resource(heights);

        let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world: opensacred_data::world::World {
                sectors: vec![entry(10, 10, 10)],
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(std::path::Path::new("")),
            shadows: None,
        }));
        let anchor = app.world_mut().spawn_empty().id();
        streamer.mark_loaded((10, 10));
        {
            let mut commands = app.world_mut().commands();
            streamer.adopt(&mut commands, (10, 10), anchor);
        }
        app.insert_resource(streamer);
        app.world_mut().flush();

        let mut npcs = super::super::tests::bare_npcs();
        // Pre-seed default-view regions (10 and 110) as `default_view_near` does at `game::load`.
        npcs.near
            .insert(10, (fight::HERO_LEVEL, fight::Played::default()));
        npcs.near
            .insert(110, (fight::HERO_LEVEL, fight::Played::default()));
        npcs.factors = spawning::Factors {
            animals: 1.0,
            enemies: 1.0,
        };
        npcs.classes.insert(200, 1);
        npcs.templates.insert(
            200,
            Placement {
                creature: (200, 0, 0),
                class: 1,
                ..Placement::default()
            },
        );
        // Sector (10, 10) spans levels 1..=60 so level 29 + survival 121 min (+5%) and riding 16
        // (+2 horse levels) are clearly distinguished from hardcoded level 1 / 0 / 0.
        npcs.values.insert(
            (10, 10),
            spawning::SpawnValues {
                density: 0,
                lowest: 1,
                highest: 60,
            },
        );
        // Start-script NPC and horse placements (`placement.started == true`), plus `FillTrigger::Start`.
        let start_npc = Placement {
            creature: (200, 0, 1),
            class: 1,
            cell: (645, 645),
            started: true,
            ..Placement::default()
        };
        let start_horse = Placement {
            creature: (116, 0, 1),
            class: HORSES_CLASS,
            cell: (646, 646),
            started: true,
            ..Placement::default()
        };
        npcs.placements.push(start_npc.clone());
        npcs.placements.push(start_horse.clone());
        npcs.by_sector.insert((10, 10), vec![0, 1]);
        npcs.region_fills.push((
            FillTrigger::Start,
            RegionFill {
                origin: (640, 640),
                size: (64, 64),
                levels: None,
                fill: spawning::Fill {
                    per_area: (1, 1, 4096),
                    entries: vec![spawning::Entry {
                        creature: 200,
                        weight: 100,
                        hostile: true,
                    }],
                    hostile: true,
                    word: 1,
                },
            },
        ));
        app.insert_resource(npcs);
        app.insert_resource(crate::saves::Chosen(6));
        app.add_systems(
            Update,
            place.run_if(not(resource_exists::<crate::saves::Chosen>)),
        );

        // Frame 1: `saves::Chosen` is still pending (`hero::Ready` not yet true) — `place` must
        // not stamp `near` or spawn the starting sector / `FillTrigger::Start` at level 1.
        app.update();
        {
            let npcs = app.world().resource::<Npcs>();
            assert!(
                npcs.spawned.is_empty(),
                "place must defer sector spawning while saves::Chosen is pending"
            );
            assert!(
                npcs.region_fills_done.is_empty(),
                "place must defer FillTrigger::Start while saves::Chosen is pending"
            );
        }

        // Frame 2: imported level-29 hero with survival 7_260 s (121 min, +5%) and riding 16 (+2).
        let imported_level = 29;
        let imported_survival = drops::Survival::of(7_260.0);
        let imported_played = imported_survival.time(None);
        assert_eq!(imported_played.minutes, 121);
        assert!(imported_played.per_cent() > 0);
        let imported_riding: u32 = 16;
        let mut base = opensacred_rules::fight::Base::default();
        base.skills[0] = RIDING;
        base.levels[0] = 16;
        app.world_mut().spawn((
            hero::Body::standing(),
            Transform::from_translation(crate::iso::ground(645.5, 645.5)),
            crate::fight::Base(base),
        ));
        app.insert_resource(fight::Experience(
            opensacred_rules::fight::Experience::of_creature(0, imported_level),
        ));
        app.insert_resource(imported_survival);
        app.world_mut().resource_mut::<Npcs>().mark_imported_start(
            imported_level,
            imported_played,
            imported_riding,
        );
        app.world_mut().remove_resource::<crate::saves::Chosen>();

        app.update();

        let npcs = app.world().resource::<Npcs>();
        assert!(npcs.spawned.contains(&(10, 10)));
        assert_eq!(npcs.region_fills_done.len(), 1);
        // Both pre-seeded default-view regions (10 and 110) must hold the imported hero's stats.
        assert_eq!(npcs.near.get(&10), Some(&(imported_level, imported_played)));
        assert_eq!(
            npcs.near.get(&110),
            Some(&(imported_level, imported_played))
        );
        // Start-script NPC and horse levels must reflect imported level/survival/riding (not 1/0/0).
        let npc_level = npcs.scripted_level(&start_npc, imported_level, imported_played);
        let baseline_npc =
            npcs.scripted_level(&start_npc, fight::HERO_LEVEL, fight::Played::default());
        assert!(
            npc_level > imported_level && npc_level > baseline_npc,
            "start NPC level {npc_level} should include imported level {imported_level} + survival bonus (baseline {baseline_npc})"
        );
        let horse_level = npcs.scripted_level(&start_horse, imported_level, imported_played);
        let mut riding_zero = super::super::tests::bare_npcs();
        riding_zero.values = npcs.values.clone();
        riding_zero.set_start_hero(imported_level, imported_played, 0);
        let horse_no_riding =
            riding_zero.scripted_level(&start_horse, imported_level, imported_played);
        assert_eq!(
            horse_level,
            horse_no_riding + imported_riding / 8,
            "start horse must gain riding/8 (+2) levels from imported riding skill"
        );
        // `FillTrigger::Start` spawned creature must have level >= imported_level (not level 1).
        let spawned_levels: Vec<u32> = app
            .world_mut()
            .query::<(&Placed, &fight::Health)>()
            .iter(app.world())
            .filter(|(placed, _)| matches!(placed.source, Source::RegionFilled(_)))
            .map(|(_, health)| health.level)
            .collect();
        assert_eq!(spawned_levels.len(), 1);
        assert!(
            spawned_levels[0] >= imported_level,
            "FillTrigger::Start creature spawned at level {} instead of imported >= {imported_level}",
            spawned_levels[0]
        );
        // `Saved` + `resume` round-trips `start_hero`.
        let saved = app.world().resource::<Npcs>().saved();
        assert_eq!(
            saved.start_hero,
            Some((imported_level, imported_played, imported_riding))
        );
        let mut reloaded = super::super::tests::bare_npcs();
        reloaded.resume(saved, |_| None);
        assert_eq!(
            reloaded.start_hero,
            (imported_level, imported_played, imported_riding)
        );
    }

    #[test]
    fn place_skips_pending_and_parks_region_fills_when_sector_unloaded_same_frame() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Cell, Sector, SectorEntry};

        let entry = |x, y, area| SectorEntry {
            x,
            y,
            id: 0,
            file: String::new(),
            music: 0,
            area,
            dungeon: false,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let walkable_sector = |x, y| Sector {
            x,
            y,
            id: 0,
            liquids: [0; 2],
            cells: vec![
                Cell {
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
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };

        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ));
        let mut heights = Heights::default();
        heights.add(&walkable_sector(10, 10));
        heights.add(&walkable_sector(11, 10));
        app.insert_resource(heights);

        // Sector `(10, 10)` just unloaded in `Step::Sectors`, leaving only `(11, 10)` loaded,
        // while `npcs.spawned` still contains stale `(10, 10)` from the previous frame.
        let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world: opensacred_data::world::World {
                sectors: vec![entry(10, 10, 10), entry(11, 10, 10)],
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(std::path::Path::new("")),
            shadows: None,
        }));
        streamer.mark_loaded((11, 10));
        app.insert_resource(streamer);

        let mut npcs = super::super::tests::bare_npcs();
        npcs.spawned.insert((10, 10));
        npcs.spawned.insert((11, 10));
        npcs.factors = spawning::Factors {
            animals: 1.0,
            enemies: 1.0,
        };
        npcs.classes.insert(200, 1);
        npcs.templates.insert(
            200,
            Placement {
                creature: (200, 0, 0),
                class: 1,
                ..Placement::default()
            },
        );
        // Pending scripted placement targeting unloaded sector `(10, 10)`.
        npcs.placements.push(Placement {
            creature: (200, 0, 0),
            class: 1,
            cell: (10 * 64 + 10, 10 * 64 + 10),
            ..Placement::default()
        });
        npcs.by_sector.entry((10, 10)).or_default().push(0);
        npcs.pending.push(0);
        // Runtime `FillRegion` targeting unloaded sector `(10, 10)`.
        npcs.pending_fills.push(RegionFill {
            origin: (10 * 64, 10 * 64),
            size: (64, 64),
            fill: spawning::Fill {
                per_area: (1, 1, 4096),
                entries: vec![spawning::Entry {
                    creature: 200,
                    weight: 100,
                    hostile: true,
                }],
                hostile: true,
                word: 1,
            },
            levels: Some((5, 10)),
        });

        app.insert_resource(npcs)
            .init_resource::<buildings::Buildings>()
            .init_resource::<daynight::Dungeons>()
            .init_resource::<fight::Experience>()
            .init_resource::<drops::Survival>();
        app.world_mut().run_system_once(place).unwrap();

        let streamer = app.world().resource::<Streamer>();
        assert!(
            !streamer.is_loaded((10, 10)),
            "place must not mark unloaded sector (10, 10) as loaded"
        );
        assert_eq!(
            app.world_mut().query::<&Placed>().iter(app.world()).count(),
            0,
            "neither pending placement nor FillRegion should spawn into unloaded sector (10, 10)"
        );
        let npcs = app.world().resource::<Npcs>();
        assert!(!npcs.is_spawned((10, 10)));
        assert!(
            !npcs
                .kept
                .region_kept
                .get(&(10, 10))
                .is_none_or(Vec::is_empty),
            "FillRegion creatures for just-unloaded (10, 10) must be parked in region_kept"
        );
    }
}
