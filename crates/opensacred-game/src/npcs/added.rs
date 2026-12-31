//! The world's records that the scripts run during the play ([`Npcs::add`]): placed as they run,
//! moved ([`Npcs::moves`]), regrouped ([`Npcs::regroup`]) and saved ([`Npcs::saved`],
//! [`Npcs::resume`]); the components their creatures carry ([`ScriptName`], [`Talk`], [`Trades`],
//! [`OnDeath`]), their `RegionChange`s ([`region_changes`]) and `SetHP`s ([`script_healths`]), and
//! a dead creature lifted ([`lift`]).

use super::*;

impl Npcs {
    /// The cell of `door`, its trigger's (docs/02 §5.7: one cell each, with its floor), if its
    /// trigger is patched on one.
    pub fn door_cell(&self, door: &Door) -> Option<Spot> {
        let name = door.trigger.as_ref()?;
        self.triggers.get(name)?.first().copied()
    }

    /// Whether a hero has turned `door` (#372): its trigger keeps the hero's mark, the bit `0x2000`
    /// of the original's trigger's word `+0x04` (`0x44BCD0`), which the creatures in its way look
    /// for (`0x4D4800`).
    pub fn marked(&self, door: &Door) -> bool {
        door.trigger
            .as_ref()
            .is_some_and(|name| self.marked.contains(name))
    }

    /// Places the records of the world that the scripts ran during the play (#1014): the places
    /// of their `DefPos`s, and the creatures and objects of their `CreateNPC`s and `CreateObj`s,
    /// kept as an `Init`'s and taking their levels as they are made, at once where their sectors
    /// are in the world ([`place`]), else as they come in, each `CreateNPC` of the type that its
    /// sector's area's `RegionChange` list gave it as it ran (`area` the area of a sector, #1063);
    /// their `RegionChange`s on the creatures kept away from the world that they reach, in order
    /// among them (#1064, [`Self::change_kept`]); their `SetNPCState`s and `EquipNPC`s on the
    /// creatures they make ([`set_states`], #2752), and their `EquipNPC`s on those that earlier
    /// records made ([`Self::equip_made`], #2756). How many they placed, each placement made,
    /// what those `EquipNPC`s changed, and the `RegionChange`s for the creatures in the world
    /// ([`region_changes`]; [`Added`]).
    pub fn add(
        &mut self,
        records: &[Record],
        area: impl Fn((u32, u32)) -> Option<u8>,
    ) -> Result<Added> {
        self.add_with(records, area, &HashMap::new())
    }

    /// As [`Self::add`], also seeing the living named creatures currently in the world
    /// (`living`, mapping lower-cased script name to group) so a duplicate-name `CreateNPC`
    /// teleports an existing living creature (`0x4830E4`) instead of spawning a second copy.
    pub(super) fn add_with(
        &mut self,
        records: &[Record],
        area: impl Fn((u32, u32)) -> Option<u8>,
        living: &HashMap<String, Option<u32>>,
    ) -> Result<Added> {
        let records: Vec<&Record> = records.iter().collect();
        define_positions(&mut self.places, records.iter().copied());
        let targets = goto_targets(&records);
        let side = u32::try_from(SIDE)?;
        let mut made: HashMap<*const Record, usize> = HashMap::new();
        let mut changes = Vec::new();
        let mut into_pack = Vec::new();
        let mut applied_obj_states: Vec<(String, Option<bool>, Option<bool>)> = Vec::new();
        let mut teleported: Vec<(String, (u32, u32), i32)> = Vec::new();
        let mut deleted_names: HashSet<String> = HashSet::new();
        let mut removed_groups: HashSet<u32> = HashSet::new();
        let mut batch_npcs: HashMap<String, usize> = HashMap::new();
        for &record in &records {
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            if record.kind == REGION_CHANGE
                && let Some(change) = quests::AreaChange::of(ops)
            {
                self.change_kept(&change, &area)?;
                changes.push(change);
                continue;
            }
            if record.kind == FILL_REGION {
                if let Some(region_fill) = fill_region_of(ops, &self.places) {
                    self.pending_fills.push(region_fill);
                }
                continue;
            }
            if record.kind == DEL_NPC {
                if let Some((name, _)) = deleted(ops) {
                    deleted_names.insert(name.clone());
                    batch_npcs.remove(&name);
                }
                continue;
            }
            if record.kind == SET_GROUP_STATE {
                let state = GroupState::of(ops, &self.dialogues);
                if state.removes
                    && let Some(group) = state.group
                {
                    removed_groups.insert(group);
                    batch_npcs.retain(|_, &mut idx| self.placements[idx].group != Some(group));
                }
                continue;
            }
            if record.kind != CREATE_NPC && record.kind != CREATE_OBJ {
                continue;
            }
            let Some(placement) = self.makers.placement(
                record,
                ops,
                Origin::default(),
                (&self.places, &targets),
                (&mut self.slots, &mut self.headings),
            )?
            else {
                continue;
            };
            let (x, y) = placement.cell;
            let at = (x / side, y / side);
            if record.kind == CREATE_NPC
                && let Some(ref name) = placement.name
            {
                // `CreateNPC` teleports an existing living creature of the same name instead of
                // spawning a duplicate (`0x4830E4`).
                if let Some(&prev) = batch_npcs.get(name) {
                    bevy::log::warn!(
                        "npcs: CreateNPC duplicate name {name}, teleporting placement to {:?}",
                        placement.cell
                    );
                    self.placements[prev].cell = placement.cell;
                    self.placements[prev].layer = placement.layer;
                    self.file_under(prev, at);
                    if self.spawned.contains(&at) {
                        if !self.pending.contains(&prev) {
                            self.pending.push(prev);
                        }
                    } else {
                        self.pending.retain(|&i| i != prev);
                    }
                    continue;
                }
                if !deleted_names.contains(name) {
                    if let Some(&group) = living.get(name)
                        && !group.is_some_and(|g| removed_groups.contains(&g))
                    {
                        bevy::log::warn!(
                            "npcs: CreateNPC duplicate name {name}, teleporting living creature \
                             to {:?}",
                            placement.cell
                        );
                        teleported.push((name.clone(), placement.cell, placement.layer));
                        continue;
                    }
                    let away_existing = (0..self.placements.len()).rev().find(|&idx| {
                        let p = &self.placements[idx];
                        !p.object
                            && !p.ended
                            && !self.removed.contains(&idx)
                            && p.name.as_deref() == Some(name.as_str())
                            && !p.group.is_some_and(|g| removed_groups.contains(&g))
                            && (self.lives_away(idx, p).is_some() || self.pending.contains(&idx))
                    });
                    if let Some(prev) = away_existing {
                        bevy::log::warn!(
                            "npcs: CreateNPC duplicate name {name}, teleporting away placement to \
                             {:?}",
                            placement.cell
                        );
                        self.placements[prev].cell = placement.cell;
                        self.placements[prev].layer = placement.layer;
                        if let Some(Some(stood)) = self.kept.went.get_mut(&prev) {
                            stood.cell = placement.cell;
                            stood.layer = placement.layer;
                        }
                        self.left.remove(&prev);
                        self.file_under(prev, at);
                        if self.spawned.contains(&at) && !self.kept.out.contains(&prev) {
                            if !self.pending.contains(&prev) {
                                self.pending.push(prev);
                            }
                        } else {
                            self.pending.retain(|&i| i != prev);
                        }
                        continue;
                    }
                }
            }
            let placement = match area(at).filter(|_| placement.turns()) {
                Some(area) => match area_turn(ops, area) {
                    Some(turn) => match self.makers.retype(&placement, turn, &mut self.slots)? {
                        Some(turned) => turned,
                        None => continue,
                    },
                    None => placement,
                },
                None => placement,
            };
            // Armed by the rules of the last `Enter` once it is placed (#3072).
            let mut placement = placement;
            if record.kind == CREATE_NPC && by_rules(ops) {
                placement.by_rules = self.last_enter;
                bevy::log::debug!(
                    "npcs: a {} of the scripts on {:?} is to be armed by {:?}'s rules",
                    placement.creature.0,
                    placement.cell,
                    self.last_enter
                );
            }
            let index = self.placements.len();
            if record.kind == CREATE_NPC
                && let Some(ref name) = placement.name
            {
                batch_npcs.insert(name.clone(), index);
            }
            if record.kind == CREATE_OBJ
                && let Some(trigger) = placement.trigger.clone()
            {
                self.registered.insert(trigger.clone());
                if let Some(name) = unique_name_of(ops) {
                    self.named.insert(name.clone(), trigger.clone());
                    if let Some((barred, open)) = self.pending_obj_states.remove(&name) {
                        applied_obj_states.push((trigger, barred, open));
                    }
                }
            }
            self.by_sector.entry(at).or_default().push(index);
            if placement.to_pack && placement.lies {
                into_pack.push(index);
            }
            self.placements.push(placement);
            self.played.insert(index);
            made.insert(std::ptr::from_ref(record), index);
            if self.spawned.contains(&at) {
                self.pending.push(index);
            }
        }
        let equips = set_states(&records, &made, &mut self.placements, &self.dialogues);
        self.makers
            .equip(equips, &mut self.placements, &mut self.slots)?;
        let equipped = self.equip_made(&records, &made)?;
        let born = records
            .iter()
            .enumerate()
            .filter_map(|(position, &record)| {
                made.get(&std::ptr::from_ref(record))
                    .map(|&index| (position, index))
            })
            .collect();
        let mut triggers = self.add_triggers(&records, side);
        for (trigger, barred, open) in applied_obj_states {
            match barred {
                Some(true) => {
                    self.locked.insert(trigger.clone());
                }
                Some(false) => {
                    self.locked.remove(&trigger);
                }
                None => {}
            }
            if let Some(open) = open {
                if open {
                    self.opened.insert(trigger.clone());
                } else {
                    self.opened.remove(&trigger);
                }
                triggers.push((trigger, open));
            }
        }
        Ok(Added {
            equipped,
            placed: made.len(),
            changes,
            born,
            into_pack,
            triggers,
            teleported,
        })
    }

    /// Takes the triggers that `records` make as they run ([`take_triggers`], #3867), registering
    /// every `CreateTrigger` in [`Self::registered`] (`+0x765C`, `0x496520`) and attaching any
    /// preloaded `TriggerPatch` cells from [`Self::loaded_patches`].
    pub(super) fn add_triggers(&mut self, records: &[&Record], side: u32) -> Vec<(String, bool)> {
        for record in records.iter().filter(|r| r.kind == CREATE_TRIGGER) {
            if let Body::Operands(ops) = &record.body
                && let Some(name) = name_of(ops)
            {
                self.registered.insert(name);
            }
        }
        take_triggers(
            records,
            side,
            &self.loaded_patches,
            (&mut self.triggers, &mut self.closed, &mut self.locked),
        )
    }

    /// The item that the `CreateObj` of the placement `index` gives straight into the hero's
    /// backpack ([`TO_PACK`], #3543): as it would lie ([`laid_item`], by `hero` and `made`), with
    /// its script name, and its `Use:` function; none for no such placement.
    pub(super) fn pack_item(
        &mut self,
        index: usize,
        (hero, made): (u32, Option<Laying>),
    ) -> Option<(opensacred_rules::drops::Dropped, Option<String>)> {
        let placement = self.placements.get(index)?.clone();
        let side = u32::try_from(SIDE).ok()?;
        let at = (placement.cell.0 / side, placement.cell.1 / side);
        let laid = laid_item(
            (&mut self.laid, self.values.get(&at), &self.fight),
            (index, &placement),
            (hero, self.start_hero.0, made),
        );
        let dropped = opensacred_rules::drops::Dropped {
            script: placement.key.as_ref().map(|key| key.to_lowercase()),
            ..laid
        };
        Some((dropped, placement.uses))
    }

    /// What the play changed of the scripts' placements and triggers, as a save keeps it.
    pub fn saved(&self) -> Saved {
        Saved {
            records: self.records.clone(),
            opened: self.opened.clone(),
            marked: self.marked.clone(),
            locked: self.locked.clone(),
            latching: self.latching.clone(),
            taken: self.taken.clone(),
            emptied: self.emptied.clone(),
            laid: self.laid.clone(),
            near: self.near.clone(),
            region_fills_done: self.region_fills_done.clone(),
            start_hero: Some(self.start_hero),
        }
    }

    /// Puts back what the play of a loaded save changed, on the placements of its start made
    /// again of its seed (#1958): its records of the world placed again batch by batch, as
    /// [`script_records`] placed them on the placements (their creatures and objects, places,
    /// objects' triggers, icons, states, groups and moves), none in the world yet, their
    /// creatures placed as their sectors come in (`area` the area of a sector); then the triggers
    /// open, marked and locked, the quests' items taken and the containers emptied as they stood,
    /// the levels that the lying items were made at (#1125), the regions entered, and which
    /// start/init `FillRegion` runs already completed.
    pub fn resume(&mut self, saved: Saved, area: impl Fn((u32, u32)) -> Option<u8>) {
        for records in &saved.records {
            let born = match self.add(records, &area) {
                Ok(added) => added.born,
                Err(e) => {
                    bevy::log::warn!("npcs: the save's records of the world: {e:#}");
                    Vec::new()
                }
            };
            reicon(&self.dialogues, &mut self.icons, set_icons(records));
            self.restate(records, &born);
            self.revalue(records, &born);
            self.regroup(records, &born);
            self.moves(records, 0.0);
        }
        // Any play-time `FillRegion` recorded in `saved.records` already executed during the
        // saved session, and its surviving creatures are restored via `Kept::region_kept`.
        self.pending_fills.clear();
        bevy::log::info!(
            "npcs: the save's {} batches of records of the world placed again",
            saved.records.len()
        );
        self.records = saved.records;
        self.opened = saved.opened;
        self.marked = saved.marked;
        self.locked = saved.locked;
        self.latching = saved.latching;
        self.latched.clear();
        self.taken = saved.taken;
        self.emptied = saved.emptied;
        self.laid = saved.laid;
        self.near = saved.near;
        self.region_fills_done = saved.region_fills_done;
        self.start_hero = saved.start_hero.unwrap_or_else(super::default_start_hero);
    }

    /// Puts back what the sectors of a loaded save kept of their creatures (#1959), on the
    /// placements of its start made again ([`Self::resume`]): the kept placements as the play left
    /// them, and where each creature stood or that it was killed, none in the world yet, so that
    /// each comes back as its sector comes in; the followers' placements stay out, which the save
    /// puts back beside the hero ([`follow_again`]).
    pub fn remember(&mut self, creatures: Creatures) {
        let side = u32::try_from(SIDE).unwrap_or(64);
        for (index, placement) in creatures.placements {
            let Some(kept) = self.placements.get_mut(index) else {
                continue;
            };
            let from = (kept.cell.0 / side, kept.cell.1 / side);
            let to = (placement.cell.0 / side, placement.cell.1 / side);
            let region = kept.region;
            *kept = placement;
            kept.region = region;
            // One that a teleport moved away from the world comes in with the sector it was
            // put in (#2448).
            if from != to {
                self.file_under(index, to);
            }
        }
        let killed = creatures.kept.went.values().filter(|went| went.is_none());
        bevy::log::info!(
            "npcs: the save's {} kept creatures, {} killed, and the fills' of {} sectors",
            creatures.kept.went.len(),
            killed.count(),
            creatures.kept.filled.len()
        );
        self.kept = creatures.kept;
        self.queues = creatures.queues.into_iter().collect();
        self.left = creatures.left.into_iter().collect();
        self.entered = creatures.entered.into_iter().collect();
        // Each that lives away comes back with the sector of where it stood or is to be made,
        // which a save's play may have left it filed apart from (#2448, #2453), and each body
        // with the sector where it lies: a follower's with none (#2457).
        let moved: Vec<(usize, (u32, u32))> = self
            .placements
            .iter()
            .enumerate()
            .filter_map(|(index, placement)| {
                let (x, y) = self
                    .lives_away(index, placement)
                    .or_else(|| self.kept.lies(index))?;
                let sector = (x / side, y / side);
                let filed = self
                    .by_sector
                    .get(&sector)
                    .is_some_and(|list| list.contains(&index));
                (!filed).then_some((index, sector))
            })
            .collect();
        for (index, sector) in moved {
            self.file_under(index, sector);
        }
    }

    /// Changes the creatures that the `RegionChange` `change` reaches away from the world
    /// (`0x4ABFE0`, #1064; docs/decisions/netscript.md, "RegionChange reaches unloaded sectors
    /// and rebuilds stats"), each of its area where it stands (`area` the area of a sector): the
    /// start's, the `Init`s' and the play's placements that are not in the world, where they
    /// went or were made, their health kept as its share ([`health_kept`]), and the fills' living
    /// creatures that went with their sectors. An `Enter`'s, made again at each coming, takes the
    /// lists then (#1063).
    pub(super) fn change_kept(
        &mut self,
        change: &quests::AreaChange,
        area: &impl Fn((u32, u32)) -> Option<u8>,
    ) -> Result<()> {
        let side = u32::try_from(SIDE)?;
        let reaches = |(x, y): (u32, u32)| area((x / side, y / side)) == Some(change.area);
        for index in 0..self.placements.len() {
            let placement = &self.placements[index];
            if placement.made.0 || !placement.changes() || self.kept.out.contains(&index) {
                continue;
            }
            let went = self.kept.went.get(&index).copied();
            let cell = match went {
                Some(Some(stood)) if !stood.lies() => stood.cell,
                Some(_) => continue,
                None => placement.cell,
            };
            if !reaches(cell) {
                continue;
            }
            let Some(changed) = self.makers.change(placement, change, &mut self.slots)? else {
                continue;
            };
            if let Some(Some(stood)) = self.kept.went.get_mut(&index) {
                stood.health = health_kept(stood.health, &changed, &self.fight);
            }
            self.placements[index] = changed;
            self.left.remove(&index);
        }
        for gone in self.kept.filled.values_mut() {
            for (placement, stood) in gone.iter_mut() {
                if !placement.changes() || !reaches(stood.cell) {
                    continue;
                }
                if let Some(changed) = self.makers.change(placement, change, &mut self.slots)? {
                    stood.health = health_kept(stood.health, &changed, &self.fight);
                    *placement = changed;
                }
            }
        }
        for gone in self.kept.region_kept.values_mut() {
            for creature in gone.iter_mut() {
                let cell = creature
                    .stood
                    .map_or(creature.placement.cell, |stood| stood.cell);
                if !creature.placement.changes()
                    || creature.stood.is_some_and(|stood| stood.lies())
                    || !reaches(cell)
                {
                    continue;
                }
                if let Some(changed) =
                    self.makers
                        .change(&creature.placement, change, &mut self.slots)?
                {
                    if let Some(stood) = &mut creature.stood {
                        stood.health = health_kept(stood.health, &changed, &self.fight);
                    }
                    creature.placement = changed;
                }
            }
        }
        Ok(())
    }

    /// The creatures that the play's `NPC_Goto`s send walking and its `Teleport`s put somewhere
    /// ([`mover`]), the hero's teleports outside the anim mode left to `scripts` (#1035): their
    /// placements away from the world moved to a cell they go to, the moves returned in order for
    /// the creatures in the world and the hero ([`script_records`]), those between a
    /// `SetAnimMode` or a `SetCinemaMode` and a `SetPlayMode` queued (#1220; a `SetPlayMode`
    /// naming a creature, which ends the mode as that creature's queue reaches it, ends it at
    /// once); a `SetCinemaMode` stops the hero first (#1280). With them, in the same order, what
    /// the other records do to the creatures they name ([`Act`]): an `Attack`'s teleport or cast
    /// ([`phased`], [`cast_by`]), a `PlayAnim` and the other records of [`played`], and under the
    /// mode a `CreateObj` made at a creature's turn ([`maker`]).
    pub(super) fn moves(&mut self, records: &[Record], now: f64) -> Vec<Moved> {
        let mut moves = Vec::new();
        let mut queued = false;
        for record in records {
            match record.kind {
                SET_ANIM_MODE => queued = true,
                SET_CINEMA_MODE => {
                    queued = true;
                    moves.push(Moved {
                        name: HERO.to_owned(),
                        act: Act::Halt,
                        queued: false,
                    });
                }
                SET_PLAY_MODE => queued = false,
                _ => {}
            }
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            if record.kind == ATTACK
                && let Some((name, whither)) = phased(ops, &self.places)
            {
                moves.push(Moved {
                    name,
                    act: Act::Phase(whither),
                    queued,
                });
                continue;
            }
            if record.kind == ATTACK
                && let Some((name, spell, at)) = cast_by(ops, &self.places)
            {
                moves.push(Moved {
                    name,
                    act: Act::Cast { spell, at },
                    queued,
                });
                continue;
            }
            if let Some(moved) = played(record.kind, ops, queued, now) {
                moves.push(moved);
                continue;
            }
            if queued && let Some(name) = maker(record) {
                moves.push(Moved {
                    name,
                    act: Act::Make(Box::new(record.clone())),
                    queued,
                });
                continue;
            }
            let Some(name) = mover(record.kind, ops, queued) else {
                continue;
            };
            let walks = record.kind == NPC_GOTO;
            // Its count of orders starting at 1 with the tag `0x66` (`0x49E210`), so that its
            // first order is a walk's (#1892).
            let strolls = walks && ops.iter().any(|o| o.tag == STROLLS);
            let heading = (!walks).then(|| teleport_heading(ops)).flatten();
            let Some(whither) = [0x04, 0x0C, 0x0D]
                .into_iter()
                .find_map(|tag| whither(ops, tag, &self.places))
                .or_else(|| world_whither(ops))
            else {
                continue;
            };
            if let Whither::Cell((x, y, layer)) = whither
                && name != HERO
                && let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y))
            {
                let side = u32::try_from(SIDE).unwrap_or(64);
                let to = (x / side, y / side);
                let indices: Vec<usize> = self
                    .placements
                    .iter()
                    .enumerate()
                    .filter(|&(index, placement)| {
                        placement.name.as_ref() == Some(&name) && !self.kept.out.contains(&index)
                    })
                    .map(|(index, _)| index)
                    .collect();
                for index in indices {
                    let placement = &mut self.placements[index];
                    placement.cell = (x, y);
                    placement.layer = layer;
                    if let Some(degrees) = heading {
                        placement.heading = f32::from(degrees);
                    }
                    self.left.remove(&index);
                    if let Some(Some(stood)) = self.kept.went.get_mut(&index) {
                        stood.cell = (x, y);
                        stood.layer = layer;
                        if let Some(degrees) = heading {
                            stood.heading = f32::from(degrees);
                        }
                    }
                    self.file_under(index, to);
                }
            }
            moves.push(Moved {
                name,
                act: Act::Go {
                    whither,
                    walks,
                    strolls,
                    heading,
                },
                queued,
            });
        }
        moves
    }

    /// The dialogue that the start's `SetRgnDialog`s give the creature type `creature`.
    pub fn region_talk(&self, creature: u32) -> Option<&str> {
        self.region_talks.get(&creature).map(String::as_str)
    }

    /// The icon of the dialogue `talk`'s entry, the first of its name case aside (`+0x48`,
    /// #1039), none for an empty dialogue or one the table does not hold (index 0 is the empty
    /// sentinel of `0x46F9B0`, rejected by `0x54FBC0`'s `0 < +0x245`).
    pub fn icon(&self, talk: &str) -> Option<i32> {
        if talk.is_empty() {
            return None;
        }
        let index = self
            .dialogues
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, name)| name.eq_ignore_ascii_case(talk))
            .map(|(index, _)| index)?;
        self.icons.get(index).copied()
    }

    /// What the play's `SetCV`s give the creatures made before them (`0x48DF30`, #3873), not
    /// those of the same records before them ([`set_states`]): each record's name, the base
    /// attribute's index and its value, given to the placements of that name here (excluding
    /// placements born in this batch, `born`), and to the creatures in the world by
    /// [`script_records`] ([`set_values`]). One of the hero's name changes nothing
    /// (docs/decisions/netscript.md, "Hero's attributes unchanged by SetCV").
    pub(super) fn revalue(
        &mut self,
        records: &[Record],
        born: &[(usize, usize)],
    ) -> Vec<(String, usize, u8)> {
        let values = revalued(records, born, &mut self.placements);
        self.forget_left(|name| values.iter().any(|(valued, ..)| valued == name));
        values
    }

    /// Forgets what the kept creatures away of the names that `named` takes did as they went
    /// ([`Left`]), which a record of the scripts changed meanwhile: each comes back as its record
    /// now has it, with its queue (#5293).
    fn forget_left(&mut self, named: impl Fn(&str) -> bool) {
        let placements = &self.placements;
        self.left.retain(|&index, _| {
            placements
                .get(index)
                .and_then(|placement| placement.name.as_deref())
                .is_none_or(|name| !named(name))
        });
    }

    /// What the play's `SetNPCState`s give the creatures made before them (#656, #658, #657):
    /// each record's name and its state, given to the placements of that name here (excluding
    /// placements born in this batch, `born`, and records whose name was created earlier in
    /// `records`), and to the creatures in the world by [`script_records`] ([`State::restates`]).
    pub(super) fn restate(
        &mut self,
        records: &[Record],
        born: &[(usize, usize)],
    ) -> Vec<(String, State)> {
        let created_at: HashSet<usize> = born.iter().map(|&(pos, _)| pos).collect();
        let batch: HashSet<usize> = born.iter().map(|&(_, index)| index).collect();
        let mut made: HashSet<String> = HashSet::new();
        let mut stated = Vec::new();
        for (pos, record) in records.iter().enumerate() {
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            let Some(name) = name_of(ops) else {
                continue;
            };
            if record.kind == CREATE_NPC && created_at.contains(&pos) {
                made.insert(name);
                continue;
            }
            if record.kind != SET_NPC_STATE || made.contains(&name) {
                continue;
            }
            let state = State::of(ops, &self.dialogues);
            if !state.restates() {
                continue;
            }
            for (index, placement) in self.placements.iter_mut().enumerate() {
                if !batch.contains(&index) && placement.name.as_ref() == Some(&name) {
                    state.restate_flags(placement);
                    state.restate_placement(placement);
                }
            }
            stated.push((name, state));
        }
        self.forget_left(|name| stated.iter().any(|(restated, _)| restated == name));
        stated
    }

    /// What the records' `EquipNPC`s do to the creatures of their names that earlier records made
    /// (`0x481D80`, #2756), not those of the same records before them ([`set_states`]), none on a
    /// merchant ([`Placement::merchant`]): the items
    /// each leaves on each placement of the name ([`Makers::equipped`]), given to it where it
    /// persists, the start's and the `Init`s' (an `Enter`'s is made again as its record runs),
    /// and returned by the placements' indices for the creatures in the world.
    pub(super) fn equip_made(
        &mut self,
        records: &[&Record],
        made: &HashMap<*const Record, usize>,
    ) -> Result<Vec<Equipped>> {
        let batch: HashSet<usize> = made.values().copied().collect();
        let mut named: HashSet<String> = HashSet::new();
        let mut after: std::collections::BTreeMap<usize, (Vec<u32>, Vec<u32>)> = Default::default();
        for record in records {
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            let Some(name) = name_of(ops) else {
                continue;
            };
            if record.kind == CREATE_NPC && made.contains_key(&std::ptr::from_ref(*record)) {
                named.insert(name);
                continue;
            }
            if record.kind != EQUIP_NPC || named.contains(&name) {
                continue;
            }
            let items: Vec<u32> = ops
                .iter()
                .filter_map(|o| match (o.tag, &o.value) {
                    (0x02, Value::I32(v)) => u32::try_from(*v).ok(),
                    _ => None,
                })
                .collect();
            for (index, placement) in self.placements.iter().enumerate() {
                if placement.object
                    || placement.merchant()
                    || batch.contains(&index)
                    || placement.name.as_ref() != Some(&name)
                {
                    continue;
                }
                let (_, held) = after
                    .entry(index)
                    .or_insert_with(|| (placement.items.clone(), placement.items.clone()));
                *held = self.makers.equipped(held, &items);
            }
        }
        for (&index, (_, items)) in &after {
            let placement = &self.placements[index];
            if placement.made.0 {
                continue;
            }
            if let Some(equipped) =
                self.makers
                    .remade(placement, placement.creature.0, items, &mut self.slots)?
            {
                self.placements[index] = equipped;
                self.left.remove(&index);
            }
        }
        Ok(after
            .into_iter()
            .map(|(index, (before, held))| (index, before, held))
            .collect())
    }

    /// What the play's `SetGroupState`s and `DelNPC`s do (#1021): each given to the placements
    /// of its group or name here, but those that the records after it made (`born`, [`Added`]),
    /// a removal keeping them from being placed again, an object's of its name too (#2758), and
    /// returned, in order, for the creatures and the objects in the world ([`script_records`]).
    /// Quest 45's `Init45` removes Prince Valor and its
    /// `QIS_OnEnter45` makes him again at once, who stands so (#2448).
    pub(super) fn regroup(
        &mut self,
        records: &[Record],
        born: &[(usize, usize)],
    ) -> Vec<Regrouped> {
        let mut regrouped = Vec::new();
        for (position, record) in records.iter().enumerate() {
            let Body::Operands(ops) = &record.body else {
                continue;
            };
            let later: HashSet<usize> = born
                .iter()
                .filter(|&&(at, _)| at > position)
                .map(|&(_, index)| index)
                .collect();
            let change = match record.kind {
                SET_GROUP_STATE => {
                    let state = GroupState::of(ops, &self.dialogues);
                    if state.group.is_none() {
                        continue;
                    }
                    Regrouped::Group(state)
                }
                DEL_NPC => match deleted(ops) {
                    Some((name, bursts)) => Regrouped::Removed { name, bursts },
                    None => continue,
                },
                _ => continue,
            };
            for index in 0..self.placements.len() {
                let placement = &self.placements[index];
                let member = match &change {
                    Regrouped::Group(state) => placement.group == state.group,
                    Regrouped::Removed { name, .. } => placement.name.as_ref() == Some(name),
                };
                if !member || later.contains(&index) {
                    continue;
                }
                // An object of the name is destroyed for good (`0x497F80`), its sector's later
                // comings making it no more.
                if placement.object {
                    if matches!(change, Regrouped::Removed { .. }) {
                        self.removed.insert(index);
                    }
                    continue;
                }
                match &change {
                    Regrouped::Group(state) if !state.removes => {
                        state.apply(&mut self.placements[index]);
                        self.left.remove(&index);
                    }
                    // `SetGroupState 0x51` keeps dead members' bodies (`0x49FAF0`).
                    Regrouped::Group(state) if state.removes && self.kept.lies(index).is_some() => {
                    }
                    // Removed where it is not in the world, its `Enter`'s made again as theirs
                    // come in (`sdk_DESTROY`).
                    _ if !placement.made.0 && !self.kept.out.contains(&index) => {
                        self.kept.went.insert(index, None);
                        self.queues.remove(&index);
                        self.left.remove(&index);
                    }
                    _ => {}
                }
            }
            regrouped.push(change);
        }
        regrouped
    }

    /// Where the placement `index` lives away from the world, wherever it stands: a placement
    /// not in the world now, not an `Enter`'s, made by the start or the play and never killed,
    /// at its own cell, or gone with its sector alive, at the cell where it stood. A sector's
    /// `Init` makes its creatures only as it comes near; the world's creatures are the caller's.
    pub(super) fn lives_away(&self, index: usize, placement: &Placement) -> Option<(u32, u32)> {
        if placement.object || placement.made.0 {
            return None;
        }
        if !self.kept.went.contains_key(&index) && placement.health_share == Some(0) {
            return None;
        }
        let made = placement.started || self.played.contains(&index);
        self.kept.away(index, placement.cell, made)
    }

    /// Where the placement `index` lies dead away from the world: kept as a lying body in
    /// [`Kept::lies`], or never spawned yet with `health_share == Some(0)` after a `SetHP 0` on a
    /// held body.
    fn lies_away(&self, index: usize, placement: &Placement) -> Option<(u32, u32)> {
        if let Some(cell) = self.kept.lies(index) {
            return Some(cell);
        }
        if placement.object || placement.made.0 || self.kept.out.contains(&index) {
            return None;
        }
        let made = placement.started || self.played.contains(&index);
        (made && !self.kept.went.contains_key(&index) && placement.health_share == Some(0))
            .then_some(placement.cell)
    }

    /// Applies a play-time `SetHP` (`0x48E280`; docs/re/netscript.md, "`SetHP`") to placements of
    /// `name` (case aside) currently away from the world: updates `Stood` health (killing non-held
    /// bodies to `None`, keeping held bodies at `0`, or lifting a lying body when `current >= 2`)
    /// and updates never-spawned started/played placements via `health_share` or `kept.went`.
    pub(super) fn set_health_away(&mut self, name: &str, share: u32) {
        for index in 0..self.placements.len() {
            let placement = &mut self.placements[index];
            if placement.object
                || placement.made.0
                || self.kept.out.contains(&index)
                || !placement
                    .name
                    .as_deref()
                    .is_some_and(|own| own.eq_ignore_ascii_case(name))
            {
                continue;
            }
            let holds_body = placement.dialogue
                || placement.talk.is_some()
                || placement.creature.2 & opensacred_rules::undead::LIES_ON != 0;
            match self.kept.went.get_mut(&index) {
                Some(entry) => {
                    let Some(stood) = entry else {
                        continue;
                    };
                    if stood.lies() {
                        if share == 0 {
                            continue;
                        }
                        let mut updated = stood.health;
                        set_health_share(&mut updated, share);
                        if updated.current >= 2 {
                            stood.health = updated;
                        } else {
                            stood.health.most = updated.most;
                        }
                    } else {
                        set_health_share(&mut stood.health, share);
                        if stood.health.current == 0 && !holds_body {
                            *entry = None;
                            self.queues.remove(&index);
                            self.left.remove(&index);
                        }
                    }
                }
                None => {
                    if !(placement.started || self.played.contains(&index)) {
                        continue;
                    }
                    if share == 0 {
                        if holds_body {
                            placement.health_share = Some(0);
                        } else {
                            self.kept.went.insert(index, None);
                            self.queues.remove(&index);
                            self.left.remove(&index);
                        }
                    } else {
                        placement.health_share = Some(share);
                    }
                }
            }
        }
    }

    /// The scripts' groups that hold a creature living away from the world
    /// ([`Self::lives_away`]), excluding raised dead (`0x2000000`), as `GroupIsDead` asks of each
    /// member (`0x48C860`).
    pub fn living_groups(&self) -> HashSet<u32> {
        self.placements
            .iter()
            .enumerate()
            .filter_map(|(index, placement)| {
                if placement.creature.2 & crate::followers::RAISED != 0 {
                    return None;
                }
                let group = placement.group?;
                self.lives_away(index, placement).map(|_| group)
            })
            .collect()
    }

    /// Placements in `group` living away from the world ([`Self::lives_away`]), excluding raised
    /// dead (`0x2000000`), with their placement index and cell (`0x48C860`).
    pub fn living_in_group_away(
        &self,
        group: u32,
    ) -> impl Iterator<Item = (usize, (u32, u32))> + '_ {
        self.placements
            .iter()
            .enumerate()
            .filter_map(move |(index, placement)| {
                if placement.group != Some(group)
                    || placement.creature.2 & crate::followers::RAISED != 0
                {
                    return None;
                }
                self.lives_away(index, placement).map(|cell| (index, cell))
            })
    }

    /// The cell where kept placement `index` currently lives away from the world, or `None` if
    /// killed, spawned in the world, or missing.
    pub fn away_cell(&self, index: usize) -> Option<(u32, u32)> {
        let placement = self.placements.get(index)?;
        self.lives_away(index, placement)
    }

    /// A minimal [`Npcs`] for tests holding one started placement (index 0) in `group` at `cell`
    /// with creature flags `flags`.
    #[cfg(test)]
    pub(crate) fn test_group_away(group: u32, cell: (u32, u32), flags: u32) -> Self {
        let mut npcs = super::tests::bare_npcs();
        npcs.placements.push(Placement {
            group: Some(group),
            cell,
            creature: (76, 0, flags),
            started: true,
            ..Placement::default()
        });
        npcs
    }

    /// The cell where the creature of the script name `name`, case aside, lives away from the
    /// world ([`Self::lives_away`]) or its body lies away from it (#2457), the first placement of
    /// that name that does, which a compass's marker points at as the original's finds the object
    /// of its name wherever it stands (`0x4A5980`, #2406).
    pub fn away(&self, name: &str) -> Option<(u32, u32)> {
        self.placements
            .iter()
            .enumerate()
            .filter(|(_, placement)| {
                placement
                    .name
                    .as_deref()
                    .is_some_and(|own| own.eq_ignore_ascii_case(name))
            })
            .find_map(|(index, placement)| {
                self.lives_away(index, placement)
                    .or_else(|| self.lies_away(index, placement))
            })
    }

    /// The cell of the script's object of the name `name`, case aside, that a `CreateObj` laid
    /// and that stands away from the world, its sector not in it: the first such placement that
    /// no taking and no `DelNPC` took away, which a compass's marker points at as the original's
    /// finds the object of its name wherever it stands (`0x4A5980`, #3105).
    pub fn object_away(&self, name: &str) -> Option<(u32, u32)> {
        let side = u32::try_from(SIDE).ok()?;
        self.placements
            .iter()
            .enumerate()
            .find(|(index, placement)| {
                placement.object
                    && !self.taken.contains(index)
                    && !self.removed.contains(index)
                    && !self
                        .spawned
                        .contains(&(placement.cell.0 / side, placement.cell.1 / side))
                    && placement
                        .name
                        .as_deref()
                        .is_some_and(|own| own.eq_ignore_ascii_case(name))
            })
            .map(|(_, placement)| placement.cell)
    }

    /// Clears the sight's bit of the kept placement `index` (`minds::SIGHT`, `0x59F78F`, #2475):
    /// its creature saw the hero, and comes back so with its sector or a save.
    pub(crate) fn sighted(&mut self, index: usize) {
        if let Some(placement) = self.placements.get_mut(index) {
            placement.creature.2 &= !minds::SIGHT;
        }
    }

    /// Puts the creatures of the script name `name`, case aside, that live away from the world
    /// ([`Self::lives_away`]) on the cell `(x, y)` at `layer`, as a script's `Teleport` moves a
    /// creature wherever its sector stands (`0x491D40`, `sdk_ENGINE_TP`;
    /// docs/decisions/netscript.md, "Creatures' script teleports land on their cell"): where it
    /// stood, or where it is to be made, undrawn about its place, the sector of that cell placing
    /// it as it comes in, at once where that sector is in the world already. Whether any was.
    pub fn put_away(
        &mut self,
        name: &str,
        (x, y): (i32, i32),
        layer: i32,
        heading: Option<u16>,
    ) -> bool {
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return false;
        };
        let side = u32::try_from(SIDE).unwrap_or(64);
        let to = (x / side, y / side);
        let indices: Vec<usize> = self
            .placements
            .iter()
            .enumerate()
            .filter(|&(index, placement)| {
                placement
                    .name
                    .as_deref()
                    .is_some_and(|own| own.eq_ignore_ascii_case(name))
                    && self.lives_away(index, placement).is_some()
            })
            .map(|(index, _)| index)
            .collect();
        for &index in &indices {
            let placement = &mut self.placements[index];
            placement.cell = (x, y);
            placement.layer = layer;
            if let Some(degrees) = heading {
                placement.heading = f32::from(degrees);
            }
            placement.spread = 0;
            self.left.remove(&index);
            if let Some(Some(stood)) = self.kept.went.get_mut(&index) {
                stood.cell = (x, y);
                stood.layer = layer;
                if let Some(degrees) = heading {
                    stood.heading = f32::from(degrees);
                }
            }
            self.file_under(index, to);
            let now = self.spawned.contains(&to);
            if now {
                self.pending.push(index);
            }
            bevy::log::debug!(
                "npcs: {name}, placement {index}, put away on {x},{y}{}",
                if now { ", its sector in the world" } else { "" }
            );
        }
        !indices.is_empty()
    }

    /// Files the placement `index` under the sector `to` alone, which places it as it comes in:
    /// out of the list of any other, where a save's places of the play may have left it, its cell
    /// elsewhere (#2448).
    pub(super) fn file_under(&mut self, index: usize, to: (u32, u32)) {
        for (sector, list) in &mut self.by_sector {
            if *sector != to {
                list.retain(|&other| other != index);
            }
        }
        let list = self.by_sector.entry(to).or_default();
        if !list.contains(&index) {
            list.push(index);
        }
    }

    /// Whether `door`'s trigger is locked (#1006): it opens to nobody (`0x44BCD0`).
    pub fn locked(&self, door: &Door) -> bool {
        door.trigger
            .as_ref()
            .is_some_and(|name| self.locked.contains(name))
    }

    /// Whether the trigger `name` is both barred (`0x8000`) and closed (bit 0 clear): a container
    /// carrying it refuses opening without running `Take:` (docs/decisions/items.md, "Containers
    /// emptied by their placements").
    pub(crate) fn trigger_barred_closed(&self, name: &str) -> bool {
        self.locked.contains(name) && !self.opened.contains(name)
    }

    #[cfg(test)]
    pub(crate) fn set_trigger_for_test(
        &mut self,
        name: &str,
        spots: Vec<Spot>,
        opened: bool,
        locked: bool,
    ) {
        self.triggers.insert(name.to_owned(), spots);
        if opened {
            self.opened.insert(name.to_owned());
        } else {
            self.opened.remove(name);
        }
        if locked {
            self.locked.insert(name.to_owned());
        } else {
            self.locked.remove(name);
        }
    }

    #[cfg(test)]
    pub(crate) fn trigger_open_for_test(&self, name: &str) -> bool {
        self.opened.contains(name)
    }

    /// Lower-cased script names of objects for which `IF` test `0x81` (`IsLocked`, `0x4987B0`;
    /// docs/re/containers.md, "The triggers and the locks") holds: every registered named object
    /// ([`Self::named`]) whose trigger carries bar bit `0x8000` ([`Self::locked`]), plus every
    /// live `ObjectName` entity that has no trigger.
    pub fn locked_objects<'a>(
        &self,
        live_objects: impl IntoIterator<Item = &'a str>,
    ) -> HashSet<String> {
        let mut out: HashSet<String> = self
            .named
            .iter()
            .filter(|(_, trigger)| self.locked.contains(*trigger))
            .map(|(object, _)| object.clone())
            .collect();
        for object in live_objects {
            if !self.named.contains_key(object) {
                out.insert(object.to_owned());
            }
        }
        out
    }

    /// The cells and levels that `door`'s trigger closes ([`spot_levels`]); none for a door that
    /// names no trigger.
    pub fn door_cells(&self, door: &Door, heights: &Heights) -> Vec<((i32, i32), Level)> {
        door.trigger
            .as_ref()
            .and_then(|name| self.triggers.get(name))
            .into_iter()
            .flatten()
            .flat_map(|&spot| spot_levels(heights, spot))
            .collect()
    }
}

/// An NPC's name in the scripts, by which their records name it (`CreateNPC`'s `0x01`,
/// lower-cased).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct ScriptName(pub String);

/// An NPC's dialogue (`+0x245`, #1028): its name in the dialogues' table, whose function
/// `Dialog:<name>` runs as the hero speaks to it (`talk`).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Talk(pub String);

/// An NPC's trades (`+0x200` bits, `opensacred_rules::quests::SMITH` and the others), as its
/// `CreateNPC`'s and the start's `SetNPCState`s' tags give them (`opensacred_rules::quests::npcs::TRADES`), by which it shows
/// its icon (#1039).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trades(pub u32);

/// An NPC's death's functions (#656, docs/re/netscript.md, "The deaths' functions"), of which its
/// death runs one (`scripts`).
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct OnDeath(pub DeathFunctions);

/// The placement that an `Enter`'s creature was made of at its sector's coming, which a
/// `RegionChange` changes it from (#1064, [`region_changes`]).
#[derive(Component, Clone)]
pub(crate) struct Remakes(pub(super) Box<Placement>);

#[cfg(test)]
impl Remakes {
    /// An empty `Remakes` marker for unit tests outside `npcs`.
    pub(crate) fn dummy() -> Self {
        Self(Box::default())
    }
}

/// A creature that a `RegionChange` made again (#1064): it goes, its new self in its place, and
/// what it leaves is not kept ([`keep`]).
#[derive(Component)]
pub(super) struct Remade;

/// Takes `old` away as `made` is made again in its place ([`Remade`]), its look lingering until
/// `made`'s model shows (`models::linger`).
pub(super) fn made_again(commands: &mut Commands, old: Entity, made: Entity) {
    commands.entity(old).insert(Remade);
    commands.queue(move |world: &mut bevy::prelude::World| {
        models::linger(world, old, Some(made));
    });
}

/// The play's `RegionChange`s, in order, that the creatures in the world take
/// ([`region_changes`]).
#[derive(Resource, Default)]
pub struct AreaChanges(pub(super) Vec<quests::AreaChange>);

/// Carries out the play's `RegionChange`s on the creatures and objects in the world (`0x4ABFE0`,
/// #1064; [`Npcs::add`] those away from it; docs/decisions/netscript.md, "RegionChange reaches
/// unloaded sectors and rebuilds stats"): each creature (placed, remade, follower, hired, or
/// unplaced) or non-creature object that its area's change turns, where it stands now, is made
/// again of the new type in its place, on its floor, with its share of health, its group, its
/// dialogue, its death's functions and any follower/hire/queue state kept; a kept one's placement
/// changes with it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(super) fn region_changes(
    mut commands: Commands,
    mut changes: ResMut<AreaChanges>,
    mut npcs: ResMut<Npcs>,
    mut streamer: ResMut<Streamer>,
    (heights, states, assets): (Res<Heights>, Res<buildings::Buildings>, Res<AssetServer>),
    creatures: Query<
        (
            Entity,
            &Transform,
            &crowd::InTheWay,
            &fight::Health,
            &ai::Mind,
            (
                Option<&Placed>,
                Option<&Remakes>,
                Option<&OnDeath>,
                Option<&Talk>,
                (
                    Option<&crate::followers::Hired>,
                    Option<&crate::followers::Follower>,
                    Option<&ScriptName>,
                    Option<&Trades>,
                    Has<RisesAgain>,
                ),
                (
                    Option<&Arms>,
                    Option<&crate::creature_casts::ScriptCast>,
                    Option<&ScriptQueue>,
                ),
            ),
        ),
        Without<Dies>,
    >,
    objects: Query<
        (
            Entity,
            &Object,
            &Named,
            Option<&ObjectName>,
            Option<&Special>,
        ),
        (Without<Dies>, Without<ai::Mind>),
    >,
) {
    if changes.0.is_empty() {
        return;
    }
    let changes = std::mem::take(&mut changes.0);
    let npcs = &mut *npcs;
    let side = u32::try_from(SIDE).unwrap_or(64);
    let assets_dir = npcs.makers.assets.clone();
    for (
        entity,
        at,
        way,
        health,
        mind,
        (
            placed,
            remakes,
            on_death,
            talk,
            (hired, follower, named, trades, rises),
            (arms, cast, queue),
        ),
    ) in &creatures
    {
        let unplaced = placed.is_none() && remakes.is_none();
        let placement = match (placed.map(|placed| &placed.source), remakes) {
            (Some(Source::Kept(index)), _) => npcs.placements.get(*index).cloned(),
            (Some(Source::Filled(placement) | Source::RegionFilled(placement)), _) => {
                Some((**placement).clone())
            }
            (None, Some(remakes)) => Some((*remakes.0).clone()),
            (None, None) => npcs.template(mind.creature, &assets_dir).ok().map(|mut p| {
                p.creature.2 = mind.flags;
                p.side = mind.side;
                p.trades = trades.map_or(0, |t| t.0);
                p.rises = rises;
                p.name = named.map(|n| n.0.clone());
                p.made = (false, true);
                if let Some(arms) = arms {
                    p.items = arms
                        .holding
                        .iter()
                        .map(|(held, _)| held.item)
                        .chain(arms.worn.iter().map(|&(item, ..)| item))
                        .collect();
                }
                p
            }),
        };
        let Some(mut placement) = placement else {
            continue;
        };
        let (x, y) = paths::cell_of(at.translation.x, at.translation.z);
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            continue;
        };
        let sector = (x / side, y / side);
        let area = streamer.area(sector);
        let mut changed = false;
        for change in changes.iter().filter(|change| Some(change.area) == area) {
            if !placement.changes() {
                break;
            }
            match npcs.makers.change(&placement, change, &mut npcs.slots) {
                Ok(Some(new)) => {
                    placement = new;
                    changed = true;
                }
                Ok(None) => {}
                Err(e) => bevy::log::warn!("npcs: {e:#}"),
            }
        }
        if !changed {
            continue;
        }
        bevy::log::info!(
            "npcs: {entity}, a {}, is changed into a {} of side {} by its area's RegionChange",
            mind.creature,
            placement.creature.0,
            placement.side
        );
        if let Some(Source::Kept(index)) = placed.map(|placed| &placed.source)
            && let Some(kept) = npcs.placements.get_mut(*index)
        {
            *kept = placement.clone();
        }
        // Made again where it stands, with what the scripts gave it since.
        let mut there = placement.clone();
        there.cell = (x, y);
        there.layer = heights
            .floor(way.level)
            .map_or(0, |(_, floor)| i32::from(floor));
        there.walk = None;
        there.health_share = None;
        there.group = mind.group;
        there.on_death = on_death
            .map(|on_death| on_death.0.clone())
            .unwrap_or_default();
        there.talk = talk.map(|talk| talk.0.clone());
        let kept = health_kept(*health, &there, &npcs.fight);
        let made = spawn(
            &mut commands,
            &there,
            &heights,
            &states,
            &assets,
            (
                health.level,
                &npcs.fight,
                (&npcs.items, &npcs.sockets),
                &npcs.horses,
            ),
        );
        commands.entity(made).insert(kept);
        if let Some(hired) = hired {
            commands.entity(made).insert(*hired);
        }
        if let Some(&cast) = cast {
            commands.entity(made).insert(cast);
        }
        if let Some(queue) = queue {
            commands.entity(made).insert(queue.clone());
        }
        if let Some(&follower) = follower {
            commands.queue(move |world: &mut bevy::prelude::World| {
                crate::followers::rehire(
                    world,
                    made,
                    follower.master,
                    (follower.escorted(), follower.listed()),
                );
            });
        }
        match placed {
            Some(placed) => {
                let source = match &placed.source {
                    Source::Kept(index) => Source::Kept(*index),
                    Source::Filled(_) => Source::Filled(Box::new(placement)),
                    Source::RegionFilled(_) => Source::RegionFilled(Box::new(placement)),
                };
                commands.entity(made).insert(Placed {
                    at: placed.at,
                    source,
                });
            }
            None if !unplaced => {
                commands.entity(made).insert(Remakes(Box::new(placement)));
            }
            None => {}
        }
        made_again(&mut commands, entity, made);
        streamer.disown(entity);
        if follower.is_some() || unplaced {
            commands
                .entity(made)
                .insert(bevy::prelude::DespawnOnExit(crate::game::AppState::InGame));
        } else {
            streamer.adopt(&mut commands, sector, made);
        }
    }
    // Non-creature placed objects in the target area (`0x4ABFE0`).
    for (entity, object, named, object_name, special) in &objects {
        let Id::Placed(idx) = named.0 else {
            continue;
        };
        let Ok(index) = usize::try_from(idx) else {
            continue;
        };
        let Some(mut placement) = npcs.placements.get(index).filter(|p| p.object).cloned() else {
            continue;
        };
        let (x, y) = paths::cell_of(object.at.x, object.at.z);
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            continue;
        };
        let sector = (x / side, y / side);
        let area = streamer.area(sector);
        let mut changed = false;
        for change in changes.iter().filter(|change| Some(change.area) == area) {
            if !placement.changes() {
                break;
            }
            match npcs.makers.change(&placement, change, &mut npcs.slots) {
                Ok(Some(new)) => {
                    placement = new;
                    changed = true;
                }
                Ok(None) => {}
                Err(e) => bevy::log::warn!("npcs: {e:#}"),
            }
        }
        if !changed {
            continue;
        }
        npcs.placements[index] = placement.clone();
        let mut there = placement.clone();
        there.cell = (x, y);
        there.layer = heights
            .floor(object.level)
            .map_or(0, |(_, floor)| i32::from(floor));
        let made = spawn(
            &mut commands,
            &there,
            &heights,
            &states,
            &assets,
            (1, &npcs.fight, (&npcs.items, &npcs.sockets), &npcs.horses),
        );
        commands.entity(made).insert(Named(Id::Placed(idx)));
        if let Some(name) = object_name {
            commands.entity(made).insert(name.clone());
        }
        if special.is_some() || there.special {
            commands.entity(made).insert(Special {
                kind: there.creature.0,
                take: special
                    .and_then(|s| s.take.clone())
                    .or_else(|| there.taking.clone()),
            });
        }
        made_again(&mut commands, entity, made);
        streamer.disown(entity);
        streamer.adopt(&mut commands, sector, made);
    }
}

/// Sets `health.current` to `share` % of `health.most`, truncated, after initializing
/// `health.most` to `(level + 1) * 100` where it is below 1 (`0x48E280`; docs/re/netscript.md,
/// "`SetHP`").
fn set_health_share(health: &mut fight::Health, share: u32) {
    if health.most < 1 {
        health.most = health.level.saturating_add(1).saturating_mul(100);
    }
    let current = u64::from(health.most) * u64::from(share) / 100;
    health.current = u32::try_from(current).unwrap_or(health.most);
}

/// Carries out the scripts' `SetHP`s (`0x48E280`, #1001; docs/re/netscript.md, "`SetHP`"): the
/// creatures of the name (in the world or away), or the hero for none, take the share of their
/// most health (initializing most health `< 1` to `(level + 1) * 100`), truncated; a living
/// creature or hero taken to `0` dies as by no player's hand, and a dead one taken to at least `2`
/// is lifted (`0x54E6D0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn script_healths(
    mut commands: Commands,
    healths: Option<ResMut<crate::scripts::Healths>>,
    mut npcs: Option<ResMut<Npcs>>,
    mut creatures: Query<(
        Entity,
        &ScriptName,
        &mut fight::Health,
        Option<&Stashed>,
        Has<Dies>,
    )>,
    mut heroes: Query<
        (
            Entity,
            &mut hero::Body,
            &mut fight::Health,
            Has<Dies>,
            Has<hero::Fallen>,
        ),
        Without<ScriptName>,
    >,
) {
    let Some(mut healths) = healths else {
        return;
    };
    // Those lifted by an earlier `SetHP` of the same run, which a later one finds standing: the
    // Underworld's `the_end_of_uw` lifts Vilya at 1 % and lays her down again at 0.
    let mut lifted = HashSet::new();
    for set in std::mem::take(&mut healths.0) {
        let Some(name) = &set.name else {
            for (entity, mut body, mut health, has_dies, has_fallen) in &mut heroes {
                let dead = (has_dies || has_fallen) && !lifted.contains(&entity);
                if dead {
                    if set.share == 0 {
                        continue;
                    }
                    set_health_share(&mut health, set.share);
                    if health.current >= 2 {
                        body.halt();
                        commands.entity(entity).remove::<(Dies, hero::Fallen)>();
                        commands.trigger(crate::blood_stains::Wash(entity));
                        lifted.insert(entity);
                        bevy::log::info!(
                            "npcs: the scripts raise the hero at {}/{}",
                            health.current,
                            health.most
                        );
                    }
                    continue;
                }
                set_health_share(&mut health, set.share);
                if health.current == 0 {
                    commands.entity(entity).insert(Dies::unkilled());
                    lifted.remove(&entity);
                } else {
                    commands.trigger(crate::blood_stains::Wash(entity));
                }
            }
            bevy::log::info!("npcs: the scripts set the hero's health to {} %", set.share);
            continue;
        };
        for (entity, named, mut health, stashed, dead) in &mut creatures {
            if !named.0.eq_ignore_ascii_case(name) {
                continue;
            }
            let dead = dead && !lifted.contains(&entity);
            // A dead one taken above 0 rises where it lies, from any function (`0x48E280`,
            // its stop `0x54E6D0`, which a health below 2 skips; #2477): the Underworld's
            // `refresh_a` brings Anducar back.
            if dead {
                if set.share == 0 {
                    continue;
                }
                set_health_share(&mut health, set.share);
                if let Some(stashed) = stashed
                    && health.current >= 2
                {
                    lift(&mut commands, entity, stashed);
                    commands.trigger(crate::blood_stains::Wash(entity));
                    lifted.insert(entity);
                    bevy::log::info!(
                        "npcs: the scripts raise {name} at {}/{}",
                        health.current,
                        health.most
                    );
                }
                continue;
            }
            set_health_share(&mut health, set.share);
            bevy::log::info!(
                "npcs: the scripts set {name}'s health to {}/{}",
                health.current,
                health.most
            );
            if health.current == 0 {
                commands.entity(entity).insert(Dies::unkilled());
                lifted.remove(&entity);
            } else {
                commands.trigger(crate::blood_stains::Wash(entity));
            }
        }
        if let Some(npcs) = npcs.as_deref_mut() {
            npcs.set_health_away(name, set.share);
        }
    }
}

/// A creature whose queue is removed externally while actively waiting on a stopping `Wait`
/// (`0x59`–`0x5C`) hears its foes again (#3253); normal queue completion (empty queue) and
/// queues without a stopping `Wait` leave `deaf` untouched (`0x59CABB`–`0x59CE48`).
pub(super) fn hear_again(
    gone: On<Remove<ScriptQueue>>,
    queues: Query<&ScriptQueue>,
    mut minds: Query<&mut ai::Mind>,
) {
    if let Ok(queue) = queues.get(gone.entity)
        && matches!(
            queue.0.front(),
            Some(Queued::Wait { until, .. }) if until.stops() && !matches!(until, Until::Mode)
        )
        && let Ok(mut mind) = minds.get_mut(gone.entity)
        && mind.thinks.deaf()
    {
        mind.waits(false, false);
    }
}

/// Whether a creature of the type `creature` takes a `PlayAnim` outside the anim mode: its
/// receive takes the event `0x108` for the type 700 alone, Shaddar (`0x52E8AB`, #3252).
pub(super) fn clip_outside_the_mode(creature: u32) -> bool {
    creature == SHADDAR
}

/// Lifts the dead creature `entity` out of its death (`0x59E151`'s `PlayAnim` over the dying
/// action, `0x48E280`'s stop `0x54E6D0`; #2477): its mind, out of its fight, and its place in the
/// way back from what it kept aside as it died ([`Stashed`]), its dying, its body's mark and its
/// body's end gone (`bodies::stands_again`, #3975).
pub(crate) fn lift(commands: &mut Commands, entity: Entity, stashed: &Stashed) {
    let mut mind = stashed.mind.clone();
    mind.rises();
    let mut lifted = commands.entity(entity);
    lifted
        .remove::<(Dies, Corpse, Stashed)>()
        .insert((mind, stashed.way));
    crate::bodies::stands_again(&mut lifted);
}

/// Script ref name (`0x448C`), destination cell, and appended death function for Shaddar when a
/// hero teleports to `(6300, 1425)` (`sdk_ENGINE_TP`, `0x54D9E3`–`0x54DBA5`; docs/re/objects.md).
pub(crate) const FINALE_SHADDAR_NAME: &str = "res:17548";
pub(crate) const FINALE_SHADDAR_CELL: (u32, u32) = (6287, 1437);
pub(crate) const FINALE_SHADDAR_DEATH: &str = "GAMEFINALWIN81";

/// Ensures Shaddar (`res:17548`, type `700`) stands at `(6287, 1437)` floor 0 with
/// `GAMEFINALWIN81` appended to its `OnDeath(DeathFunctions)` (`sdk_ENGINE_TP`,
/// `0x54D9E3`–`0x54DBA5`; docs/re/objects.md).
pub(crate) fn ensure_finale_shaddar(world: &mut bevy::prelude::World) {
    let side = u32::try_from(SIDE).unwrap_or(64);
    let target_sector = (FINALE_SHADDAR_CELL.0 / side, FINALE_SHADDAR_CELL.1 / side);
    let mut pos = iso::ground(
        FINALE_SHADDAR_CELL.0 as f32 + 0.5,
        FINALE_SHADDAR_CELL.1 as f32 + 0.5,
    );
    if let Some(y) = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.standing(pos.x, pos.z, None))
    {
        pos.y = y;
    }

    // 1. Existing spawned creature with `ScriptName("res:17548")`.
    let existing = {
        let mut query =
            world.query_filtered::<(Entity, &ScriptName), (With<ai::Mind>, Without<Remade>)>();
        query
            .iter(world)
            .find(|(_, name)| name.0.eq_ignore_ascii_case(FINALE_SHADDAR_NAME))
            .map(|(entity, _)| entity)
    };
    if let Some(shaddar) = existing {
        if world.contains_resource::<Heights>() {
            world.resource_scope::<Heights, _>(|world, heights| {
                let mut moved_all = false;
                if let Ok((mut transform, mut way, mut layered)) = world
                    .query::<(
                        &mut Transform,
                        &mut crowd::InTheWay,
                        &mut buildings::Layered,
                    )>()
                    .get_mut(world, shaddar)
                {
                    put_now(
                        &heights,
                        (&mut transform, &mut way, &mut layered),
                        pos,
                        None,
                    );
                    moved_all = true;
                }
                if let Ok(mut entity) = world.get_entity_mut(shaddar) {
                    if !moved_all && let Some(mut transform) = entity.get_mut::<Transform>() {
                        transform.translation = pos;
                    }
                    let moved = entity.get::<Transform>().copied();
                    if let (Some(moved), Some(mut global)) =
                        (moved, entity.get_mut::<GlobalTransform>())
                    {
                        *global = GlobalTransform::from(moved);
                    }
                    entity.remove::<Walk>().insert(JustPlaced);
                }
            });
        } else if let Ok(mut entity) = world.get_entity_mut(shaddar) {
            if let Some(mut transform) = entity.get_mut::<Transform>() {
                transform.translation = pos;
            }
            let moved = entity.get::<Transform>().copied();
            if let (Some(moved), Some(mut global)) = (moved, entity.get_mut::<GlobalTransform>()) {
                *global = GlobalTransform::from(moved);
            }
            entity.remove::<Walk>().insert(JustPlaced);
        }
        if let Ok(mut entity) = world.get_entity_mut(shaddar) {
            if let Some(mut on_death) = entity.get_mut::<OnDeath>() {
                on_death.0.add(FINALE_SHADDAR_DEATH);
            } else {
                let mut functions = DeathFunctions::default();
                functions.add(FINALE_SHADDAR_DEATH);
                entity.insert(OnDeath(functions));
            }
            if let Some(mut placed) = entity.get_mut::<Placed>() {
                placed.at = target_sector;
            }
        }
        return;
    }

    // 2. Existing away/unspawned placement with name `res:17548`.
    if let Some(mut npcs) = world.get_resource_mut::<Npcs>() {
        let away = (0..npcs.placements.len()).rev().find(|&idx| {
            let p = &npcs.placements[idx];
            !p.object
                && !p.ended
                && !npcs.removed.contains(&idx)
                && p.name
                    .as_deref()
                    .is_some_and(|name| name.eq_ignore_ascii_case(FINALE_SHADDAR_NAME))
        });
        if let Some(idx) = away {
            npcs.placements[idx].cell = FINALE_SHADDAR_CELL;
            npcs.placements[idx].layer = 0;
            npcs.placements[idx].on_death.add(FINALE_SHADDAR_DEATH);
            if let Some(Some(stood)) = npcs.kept.went.get_mut(&idx) {
                stood.cell = FINALE_SHADDAR_CELL;
                stood.layer = 0;
            }
            npcs.left.remove(&idx);
            npcs.file_under(idx, target_sector);
            if npcs.spawned.contains(&target_sector)
                && !npcs.kept.out.contains(&idx)
                && !npcs.pending.contains(&idx)
            {
                npcs.pending.push(idx);
            }
            return;
        }
    }

    // 3. Missing: spawn Shaddar (creature type 700) at (6287, 1437) floor 0 with `res:17548` and
    //    `GAMEFINALWIN81` (`sdk_CREATE(700, pos, 0, 1, 0)`).
    let assets_path = world
        .get_resource::<crate::game::Data>()
        .map(|data| data.0.assets.clone())
        .unwrap_or_default();
    let request = Spawn {
        creature: SHADDAR,
        cells: vec![FINALE_SHADDAR_CELL],
        floor: 0,
        level: None,
        rank: fight::Rank::Common,
        hostile: None,
        immortal: false,
        roams: false,
        heading: None,
        items: Vec::new(),
    };
    let hero_level = world
        .get_resource::<fight::Experience>()
        .map_or(fight::HERO_LEVEL, |exp| exp.level);
    let hero_holding = {
        let mut holding = world.query_filtered::<&fight::Holding, With<hero::Body>>();
        holding.iter(world).next().cloned()
    };
    let played = world
        .get_resource::<drops::Survival>()
        .map(|survival| survival.time(hero_holding.as_ref()))
        .unwrap_or_default();
    let Some(mut npcs) = world.remove_resource::<Npcs>() else {
        return;
    };
    let made = npcs.requested(&request, &assets_path);
    let Ok(mut placement) = made else {
        if let Err(err) = made {
            bevy::log::warn!("npcs: finale Shaddar ({SHADDAR}) could not spawn: {err}");
        }
        world.insert_resource(npcs);
        return;
    };
    placement.cell = FINALE_SHADDAR_CELL;
    placement.layer = 0;
    placement.name = Some(FINALE_SHADDAR_NAME.to_owned());
    placement.on_death.add(FINALE_SHADDAR_DEATH);
    let values = npcs.values.get(&target_sector).copied().unwrap_or_default();
    let level = {
        let level = npcs.scripted_level(&placement, hero_level, played);
        placement.made_level(level, (hero_level, played), &values, &npcs.fight)
    };
    let had_heights = world.remove_resource::<Heights>();
    let default_heights = Heights::default();
    let heights = had_heights.as_ref().unwrap_or(&default_heights);
    let had_states = world.remove_resource::<buildings::Buildings>();
    let default_states = buildings::Buildings::default();
    let states = had_states.as_ref().unwrap_or(&default_states);
    let entity = if let Some(assets) = world.get_resource::<AssetServer>().cloned() {
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let entity = {
            let mut commands = Commands::new(&mut queue, world);
            let entity = spawn(
                &mut commands,
                &placement,
                heights,
                states,
                &assets,
                (
                    level,
                    &npcs.fight,
                    (&npcs.items, &npcs.sockets),
                    &npcs.horses,
                ),
            );
            let placed = Placed {
                at: target_sector,
                source: Source::Filled(Box::new(placement.clone())),
            };
            npcs.kept.spawned(&placed);
            commands.entity(entity).insert(placed);
            entity
        };
        queue.apply(world);
        entity
    } else {
        let placed = Placed {
            at: target_sector,
            source: Source::Filled(Box::new(placement.clone())),
        };
        npcs.kept.spawned(&placed);
        let layered = buildings::Layered::at(heights, pos.x, pos.z, None);
        let mut mind = ai::Mind::new(
            pos,
            placement.creature.2,
            placement.made,
            placement.group,
            placement.speed,
            (placement.creature.0, placement.class),
        );
        mind.side = placement.side;
        mind.level = level;
        world
            .spawn((
                Transform::from_translation(pos),
                GlobalTransform::from(Transform::from_translation(pos)),
                layered,
                mind,
                ScriptName(FINALE_SHADDAR_NAME.to_owned()),
                OnDeath(placement.on_death.clone()),
                placed,
                bevy::prelude::DespawnOnExit(crate::game::AppState::InGame),
            ))
            .id()
    };
    if let Some(heights) = had_heights {
        world.insert_resource(heights);
    }
    if let Some(states) = had_states {
        world.insert_resource(states);
    }
    if let Some(mut streamer) = world.remove_resource::<Streamer>() {
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, world);
            streamer.adopt(&mut commands, target_sector, entity);
        }
        queue.apply(world);
        world.insert_resource(streamer);
    }
    world.insert_resource(npcs);
}

/// Runs [`ensure_finale_shaddar`] whenever any hero [`hero::Body::put`] landed on
/// [`hero::FINALE_HERO_CELL`] (`(6300, 1425)`).
pub(super) fn finale_shaddar(world: &mut bevy::prelude::World) {
    let triggered = {
        let mut bodies = world.query::<&mut hero::Body>();
        let mut any = false;
        for mut body in bodies.iter_mut(world) {
            if body.take_finale_shaddar() {
                any = true;
            }
        }
        any
    };
    if triggered {
        ensure_finale_shaddar(world);
    }
}
