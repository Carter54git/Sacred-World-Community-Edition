//! Creatures' timers, wake-up, idle actions, alarms, doors, holds, behaviours, and townsfolk.

use super::*;

impl Mind {
    /// Whether its type may take a torch by night (`0x4EFA50`, `0x4F0FA8`): none of the type 71,
    /// of the types 512 to 600 or of the class 6 (`0x426A30`), nor of the category
    /// [`STILL_CATEGORY`] (`0x20`, `0x434070`, which spares the weapons' types too).
    fn takes_torches(&self) -> bool {
        self.creature != 71
            && !(512..=600).contains(&self.creature)
            && !self.still
            && self.class != ANIMAL_CLASS
    }

    /// What a guard does with its left hand at a tick of its behaviour, awake within 1,500 of the
    /// hero (`0x4EF150` at `0x4EFA50`), `odd` whether its id is odd, by `night` or not (22:20 to
    /// 03:20, `0x41BAB0`), its left hand holding the type `left` (slot 12): one of an even id
    /// never; by night one whose left hand is empty takes a torch ([`TORCH`]), and otherwise,
    /// the dusk and the dawn among it, one that holds a torch there puts it away.
    pub fn guard_torch(&self, odd: bool, night: bool, left: Option<u32>) -> Option<Torch> {
        match left {
            _ if !odd => None,
            None if night && self.takes_torches() => Some(Torch::Takes),
            Some(TORCH) if !night => Some(Torch::PutsAway),
            _ => None,
        }
    }

    /// What a townsperson does with its left hand as it decides, `outdoors` or not, by `night`
    /// or not, its left hand holding the type `left`: on the evening's way outdoors
    /// (`evening_outdoors`) by night it takes a torch into its empty left hand ([`TORCH`],
    /// `0x4F0FA8`); on the evening's way indoors and on the day's way it puts away whatever its
    /// left hand holds, unless it stands outdoors by night (`0x4F1898`, `0x4F1ACF`).
    pub fn townsperson_torch(
        &self,
        evening_outdoors: bool,
        (outdoors, night): (bool, bool),
        left: Option<u32>,
    ) -> Option<Torch> {
        match left {
            None if evening_outdoors && night && self.takes_torches() => Some(Torch::Takes),
            Some(_) if !evening_outdoors && !(outdoors && night) => Some(Torch::PutsAway),
            _ => None,
        }
    }

    /// Sets the creature dormant from its behaviour with its timer's count set back by the whole
    /// parts of `per_second` in `distance` plus [`FAR_ROLL_SHARE`] of a roll from 1 to 10
    /// (docs/re/ai.md, "A behaviour's far dormancy").
    fn set_far_dormant(&mut self, distance: f32, per_second: f32, rng: &mut impl Dice) {
        self.active = false;
        let roll = f32::from(u16::try_from(rng.below(10)).unwrap_or(0)) + 1.0;
        self.clock = self.period - (distance / per_second).floor() + roll * FAR_ROLL_SHARE;
    }

    /// Whether a guard awake by its behaviour, walking or standing, the hero `distance` off, goes
    /// dormant there: farther than [`BEHAVES_WITHIN`], the distance rounded, it leaves its
    /// behaviour, a walk of its going on to its point, and its timer's count is set by
    /// [`FAR_PER_SECOND`] (`0x4EF97D`–`0x4EFA26`; docs/re/ai.md, "A behaviour's far dormancy").
    pub fn guards_far(&mut self, distance: f32, rng: &mut impl Dice) -> bool {
        let distance = distance.round();
        if !(self.active && self.is_guard() && distance > BEHAVES_WITHIN) {
            return false;
        }
        self.set_far_dormant(distance, FAR_PER_SECOND, rng);
        true
    }

    /// Whether a follower of the flag 4 (a partner or a child escort), the hero `distance` off,
    /// goes dormant there: farther than [`BEHAVES_WITHIN`], the distance rounded, it leaves its
    /// behaviour and its timer's count is set by [`FAR_PER_SECOND`] (`0x4EF2B2`,
    /// `0x4EF3BC`–`0x4EF448`; docs/re/ai.md, "A behaviour's far dormancy").
    pub fn partner_far(&mut self, distance: f32, rng: &mut impl Dice) -> bool {
        let distance = distance.round();
        if distance <= BEHAVES_WITHIN {
            return false;
        }
        self.set_far_dormant(distance, FAR_PER_SECOND, rng);
        true
    }

    /// Whether an awake non-guard creature of a behaviour, the hero `distance` off, stands beyond
    /// its far-dormancy range (`0x4EFFCE`, `0x4F0645`, `0x4F0A87`; docs/re/ai.md, "A behaviour's
    /// far dormancy"): `distance` rounded above [`Self::range`], a townsperson with a dialogue
    /// spared.
    pub fn is_far(&self, distance: f32, zoom: f32) -> bool {
        self.active
            && !self.is_guard()
            && !(self.is_townsperson() && self.dialogue)
            && distance.round() > self.range(zoom)
    }

    /// Leaves a non-guard creature of a behaviour dormant from `distance` to the hero (for a
    /// townsperson put into a house, measured again from there, `0x4F0BA0`), setting its timer's
    /// count by [`FAR_WILD_PER_SECOND`] for wild animals (`0x4EFFE3`–`0x4F0079`) and
    /// [`FAR_PER_SECOND`] for farm animals and townsfolk (`0x4F065A`–`0x4F06F0`,
    /// `0x4F0B49`–`0x4F0BCF`; docs/re/ai.md, "A behaviour's far dormancy").
    pub fn dormant_far(&mut self, distance: f32, rng: &mut impl Dice) {
        let per_second = if self.is_wild_animal() {
            FAR_WILD_PER_SECOND
        } else {
            FAR_PER_SECOND
        };
        self.set_far_dormant(distance.round(), per_second, rng);
    }

    /// How far from the hero it goes dormant again while it stands awake by its behaviour: a
    /// townsperson farther than 600 times the camera's `zoom`, any other farther than 1,500.
    pub fn range(&self, zoom: f32) -> f32 {
        if self.is_townsperson() {
            TOWNSFOLK_RANGE * zoom
        } else {
            BEHAVES_WITHIN
        }
    }

    /// Runs its timer `dt` seconds on (the creatures' update, `0x53947B`–`0x53954A`): every
    /// creature counts it, and its firing that finds one of the timed flags ([`TIMED`]) dormant
    /// ([`Self::dormant`]) wakes it, the jitter taken off what the timer kept (`0x5375C0`, #617);
    /// one that finds it awake, or of other flags, wakes nothing and keeps no jitter, its next
    /// firing a period later (#4560). Its firing lets a held creature go where it slides no more,
    /// whatever its flags.
    /// Before it counts, a count set back below [`COUNT_LEAST`] is put to 0 and a period above
    /// [`PERIOD_MOST`] to [`PERIOD`], so that no hold lasts longer than [`PERIOD_MOST`] and a
    /// period; and it counts no time while the creature is in a throw's `flight`, though it tests
    /// its firing (`0x537F3D`–`0x537F8E`, #4115). The update runs it whatever its AI does:
    /// [`Self::think`] runs it first, and a creature that thinks not, a script's clip or queue
    /// running, still runs it (#3628).
    pub fn run_timer(&mut self, dt: f32, (sliding, flight): (bool, bool), rng: &mut impl Dice) {
        self.run_timer_with(dt, (sliding, flight), false, rng);
    }

    /// Runs its timer `dt` seconds on (`0x53947B`–`0x53954A`), waking a timed dormant creature
    /// including a melee fighter in mid-strike (`striking`, `docs/re/ai.md`, "Dormant and awake",
    /// #5909).
    fn run_timer_with(
        &mut self,
        dt: f32,
        (sliding, flight): (bool, bool),
        striking: bool,
        rng: &mut impl Dice,
    ) {
        if !flight {
            if self.clock < COUNT_LEAST {
                self.clock = 0.0;
            }
            if self.period > PERIOD_MOST {
                self.period = PERIOD;
            }
            self.clock += dt;
        }
        if fires(&mut self.clock, self.period) {
            if self.flags & TIMED != 0 && self.dormant(striking) {
                let jitter = f32::from(u16::try_from(rng.below(31)).unwrap_or(15)) * 0.1;
                self.clock -= jitter - JITTER;
                self.awake = true;
            }
            if !sliding {
                self.held = false;
            }
        }
    }

    /// Whether it is dormant, the AI's state 0 in its sub-state 0, which its timer and
    /// `sdk_WAKE` wake (`0x53949A`, `0x59F580`): idle ([`Self::idle`]), standing after its shot
    /// ([`Self::after_shot`]), or playing a melee strike before taking state 2 or 4
    /// (`striking && !self.ranged && !self.mid_strike_4`, #5909), with no wake pending.
    pub(super) fn dormant(&self, striking: bool) -> bool {
        !self.awake
            && !self.to_door
            && !self.active
            && (self.idle()
                || self.after_shot()
                || (striking && !self.ranged && !self.mid_strike_4))
    }

    /// Woken by `sdk_WAKE` as a foe strikes its master, a follower of the flag 4
    /// ([`escort_woken`]): as [`Self::called`].
    pub fn wake(&mut self) {
        self.called(false);
    }

    /// Woken by `sdk_WAKE` (`0x59F580`) where it is dormant ([`Self::dormant`]), its timer's
    /// count set to its period (`0x59F5AC`–`0x59F5CF`), so that its timer's next firing wakes
    /// nothing and starts its period again (#4561).
    fn called(&mut self, striking: bool) {
        if self.dormant(striking) {
            self.awake = true;
            self.clock = self.period;
        }
    }

    /// Woken by its standing action where it stands crowded and does not part, one of the
    /// behaviours' bits ([`BEHAVIOURS_BITS`]) idle in the AI's state 0 (`0x54646C`–`0x5464BF`):
    /// it takes its behaviour at its next tick as at any wake, its timer's count kept, which
    /// `sdk_WAKE` sets ([`Self::called`]).
    pub fn wakes_crowded(&mut self) {
        if self.flags & BEHAVIOURS_BITS != 0 && self.idle() {
            self.awake = true;
        }
    }

    /// Its own timer, the hero's look and its thought this tick, by what it `senses`
    /// (`0x5375C0`, `0x542B20`): the hero's look first wakes a dormant creature not hostile within
    /// its [`RANGE`] while the hero's AI's state is 0 (`Senses::hero_idle`), and a hostile one of
    /// bit 0 through its gate ([`passes_gate`]), neither held, and gives the idle action to the
    /// other hostile ones in range, held or not; then the timer of a hostile creature or a
    /// townsperson fires every 5 s (2.5 s for one that `CreateNPC` woke) and wakes it where it is
    /// dormant, jittered by ±1.5 s ([`Self::run_timer`]).
    /// Awake, it goes dormant again farther than 1,500 or 1,000 from the hero along the grid's
    /// axes; one standing dormant after its shot ([`Self::after_shot`]) takes its target up in
    /// its fight ([`Self::woken_after_shot`]); a hostile creature of bit 0 not fighting, it and the hero in
    /// a settlement that its home is not ([`in_settlement`], `Senses::settled`), in one case of six
    /// walks home from farther than 200 or stops within it, else takes for its target the hero or
    /// a creature of its
    /// sector that its look takes ([`Self::picks_foe`], `Senses::foes`, [`Thought::foe`]), and
    /// comes at it from
    /// within 800 when it takes it on, has it within its reach, is a boss or a champion of no
    /// group (`Senses::ranked`) or has a sight pending ([`SIGHT`]), and it has a line of sight to
    /// it as a flyer would, over the water and the fences (`clear`, asked with the target's point),
    /// raising its group's alarm in one case of two (`0x46AE70`). Its take-up ends otherwise
    /// (`0x542B20`; docs/re/fight.md, "Who fights: the test of the levels"):
    /// - its test of the levels failed, nothing sparing it: dormant, in one case of three taking its
    ///   idle action;
    /// - its target the hero held (`Senses::hero_held`, `0x543E93`): dormant;
    /// - its target 800 or farther: dormant;
    /// - no straight line: one that goes for doors ([`Self::seeks_doors`]) goes for the door in its
    ///   way that `door` finds (`0x5442E8`, `0x4D4800`), else dormant;
    /// - a straight line but, with no ranged weapon in a hand, no way to its target that `way` finds
    ///   (asked with the target's point, `0x4F7710`): dormant, always taking its idle action, but
    ///   before a target of [`FOUGHT_WITH_NO_WAY`], which it comes at.
    ///
    /// A peaceful creature of a behaviour takes its behaviour while it stands. Woken while its
    /// strike or its shot plays, a creature takes its behaviour, one of no behaviour doing nothing;
    /// and a creature of bit 0 and of a behaviour loses its bit 0 at a wake before a hero dead or
    /// to whom it is no foe ([`Senses::hero_down`]). A hostile creature of neither bit 0 nor a
    /// behaviour does nothing awake, and one not fighting whose word is 0 takes its flags again at
    /// the end ([`Self::word_zero`]). While it goes for a door it thinks nothing.
    pub fn think(
        &mut self,
        senses: &Senses,
        clear: impl FnOnce(Spot) -> bool,
        door: impl FnOnce() -> bool,
        way: impl FnOnce(Spot) -> bool,
        rng: &mut impl Dice,
    ) -> Thought {
        if self.to_door {
            return Thought::default();
        }
        let Senses {
            dt,
            seen,
            here,
            hero,
            hero_moves,
            hero_held,
            looked_held,
            hero_idle,
            takes_on,
            walking,
            striking,
            hero_down,
            sliding,
            flight,
            foes,
            hero_size,
            listed,
            own,
            ranked,
            fellow_fights,
            followed,
            settled,
        } = *senses;
        let mut thought = Thought::default();
        let distance = (here - hero).length();
        // Its idle action, asked by the look below, or by its specials as they stopped it.
        let mut idle = std::mem::take(&mut self.idle_asked);
        // The hero's look, of the hero's update before the creature's (`0x53918C`), which reaches
        // no hostile one on guard (the AI's state 2, which the look, the idle action and its
        // group's alarm, all of the state 0, do not reach; #3073); its hostile branch skips one
        // whose strike or shot plays (`0x54782F`), while its peaceful branch (`0x547944`,
        // `0x547B3F`) tests `+0xFC == 0 && +0xFE == 0` alone and wakes a peaceful fighter in
        // mid-strike (#5909). Its wake, which skips a held creature (`0x59F580`'s test of `+0x200`
        // bit `0x40000`), restarts the timer's period, whose firing below wakes nothing (#4561),
        // and its idle action reaches a held one too (`0x54EA30`). One not hostile it passes over,
        // waking it not and giving it nothing, while the hero's AI's state is not 0 (`0x547905`).
        if seen && distance < RANGE && !self.on_guard() {
            if !self.hostile() {
                if hero_idle && !self.held {
                    self.called(striking);
                }
            } else if !striking {
                if self.flags & 0x1 != 0 && passes_gate(distance, hero_moves, looked_held) {
                    if !self.held {
                        self.called(striking);
                    }
                } else {
                    idle = true;
                }
            }
        }
        self.run_timer_with(dt, (sliding, flight), striking, rng);
        if !self.turned {
            self.waits_turned = false;
        }
        // Nor does a hostile one on guard think (#3073).
        if self.on_guard() {
            return thought;
        }
        // Held, its idle state thinks nothing (`0x542B20` at `0x542B4B`), but the look's idle
        // action reaches it, whose step waits for the hold's end (docs/re/ai.md, "A held
        // creature").
        if self.held {
            if idle {
                self.idle_acts(&mut thought, (here, hero), (walking, fellow_fights), rng);
            }
            return thought;
        }
        // A fill black horse `261` runs `0x542B20` on every world tick and wakes its standing idle
        // mark-10 rider (`0x54443E`–`0x5444AC`; docs/re/horses.md, "The black riders"), bypassing
        // both the hero's look moving-400 gate and the dormant timer.
        if self.rides && self.creature == BLACK_RIDER && !walking && !striking {
            self.awake = true;
        }
        if self.awake {
            self.awake = false;
            let away = (here - hero).abs();
            let far = away.x > FAR_X || away.y > FAR_Y;
            // A creature of bit 0 and of a behaviour, a fill's hostile guard of the word `0x4001`,
            // keeps the hostile creatures' way only while the hero is there alive and it is
            // hostile to him; else it loses its bit 0 for good and takes its behaviour below
            // (`0x543091`–`0x5430F6`; docs/re/ai.md, "The guards' mode on a hostile creature").
            // One without the bit loses nothing. Its sides turned over count among the original's
            // behaviours' bits (`0x1006DCF8`), so a turned one, the hero no foe of its, loses the
            // bit too (docs/re/ai.md, "Foes among the creatures").
            if !far
                && !self.after_shot()
                && !striking
                && !self.fighting
                && (self.flags & BEHAVIOURS != 0 || self.turned)
                && (hero_down || !self.hostile())
            {
                self.flags &= !0x1;
            }
            if far {
                self.clock = FAR_CLOCK;
            } else if self.after_shot() && !striking {
                // Dormant after its shot, the AI's state 0, it takes its target up in its fight's
                // update, which has the shot's end (`0x542B20`; docs/re/fight.md, "At range: the
                // AI's state 8").
                self.shot_woken = true;
            } else if striking {
                // Woken while its strike or its shot plays, it takes its behaviour whatever its
                // bit 0 and whether it fights or not, and a creature of no behaviour does nothing
                // (`0x543076`–`0x54308B`, `0x544401`–`0x544418`, #5909).
                if self.flags & BEHAVIOURS != 0 && !self.still {
                    self.active = true;
                }
            } else if self.hostile() && !self.fighting && self.flags & 0x1 != 0 {
                // It and the hero in a settlement, its home none, it leaves it in one case of
                // six, standing or walking (its strike and its shot taken above): it walks home,
                // its walk overwritten, or within 200 of its home it stops, and takes no target
                // (`0x543125`–`0x543272`).
                let leaves = in_settlement(self.side, (settled.here, settled.home))
                    && settled.hero
                    && rng.below(6) == 1;
                if leaves {
                    let from_home = (here - self.home).abs();
                    if from_home.x > AWAY || from_home.y > AWAY {
                        thought.home = Some(self.home);
                    } else {
                        thought.stops = true;
                    }
                } else {
                    // Its target: the hero, or a creature its look takes (`0x5433F2`); else
                    // the Underworld's foe of its pair among the hero's hostiles (`0x543631`,
                    // #2905), its index after the fighters'.
                    let foe = self.picks_foe((here, hero), foes, followed, rng);
                    let pairs: Vec<Listed> = listed.iter().map(|&(_, seen)| seen).collect();
                    let foe =
                        underworld_foe((self.creature, self.class), &pairs, own, || rng.below(2))
                            .map(|index| foes.len() + index)
                            .or(foe);
                    let picked = foe.and_then(|index| {
                        foes.get(index).or_else(|| {
                            let index = index.checked_sub(foes.len())?;
                            listed.get(index).map(|(foe, _)| foe)
                        })
                    });
                    let (target, takes_on, size, kind) = match picked {
                        Some(foe) => (foe.at, foe.takes_on, foe.size, Some(foe.creature)),
                        None => (hero, takes_on, hero_size, None),
                    };
                    // Its target worth experience to it, or within its reach, or itself a boss
                    // or a champion of no group or of a sight pending, whatever the levels
                    // (`0x543DD5`–`0x543E14`); within 800, a line of sight to it with the
                    // flyer's flag, and a way to it: it comes at it (`0x542B20`).
                    let distance = (here - target).length();
                    let spared = (ranked && self.group.is_none()) || self.flags & SIGHT != 0;
                    let takes_on = takes_on || spared || distance <= reach_f32(self.size(), size);
                    if !takes_on {
                        // Dormant again, in one case of three stepping about (`0x543E37`).
                        idle = rng.below(3) == 0;
                    } else if hero_held && picked.is_none() {
                        // Its target held: dormant again (`0x543E93`).
                    } else if distance >= ATTACKS_WITHIN {
                        // Dormant again (`0x543EB0`–`0x543F49`).
                    } else if !clear(target) {
                        // No straight line: the door in its way (`0x5442E8`), else dormant again
                        // (`0x5442F5`).
                        if self.seeks_doors() && door() {
                            self.to_door = true;
                            thought.door = true;
                        }
                    } else if !self.ranged
                        && !kind.is_some_and(|kind| FOUGHT_WITH_NO_WAY.contains(&kind))
                        && !way(target)
                    {
                        // No way to it: dormant again, stepping about (`0x544265`–`0x544270`).
                        idle = true;
                    } else {
                        self.fighting = true;
                        self.deciding = true;
                        self.enters(Entry::Own, true);
                        thought.attacks = true;
                        thought.foe = foe;
                        // In a group, in one case of two, it raises the alarm (`0x46AE70`).
                        thought.alarm = self.group.is_some() && rng.below(2) == 0;
                    }
                }
            } else if self.turned && !self.fighting {
                // Its sides turned over (the effect 14), the hero no foe of its: its behaviour of
                // `0x40000` takes the nearest of the hero's hostiles within 1,000 and fights it,
                // its index after the fighters' (`0x4EF150` at `0x4EFE3F`, #3976).
                // Its idle state gives it the AI's state 2 (`0x544303`), whose behaviour sends it at
                // its foe at the next tick, or at the tick it finds one where it waited for one.
                if let Some(index) = turned_foe(listed) {
                    self.fighting = true;
                    self.deciding = true;
                    let entry = if self.waits_turned {
                        Entry::Own
                    } else {
                        Entry::Turned
                    };
                    self.waits_turned = false;
                    self.enters(entry, true);
                    thought.attacks = true;
                    thought.foe = Some(foes.len() + index);
                } else {
                    self.waits_turned = true;
                }
            } else if self.flags & BEHAVIOURS != 0 && !self.fighting && !self.still {
                // A guard that fights takes its behaviour again once its fight is over.
                self.active = true;
            }
            // A hostile one of no bit 0 and of no behaviour does nothing awake: its word holds
            // none of the awake part's bits (`0x542CAE`–`0x542CD4`, `0x544418`).
        }
        // The idle state's end: its word 0 takes its flags again (`0x54443E`).
        if !self.fighting {
            self.word_zero(hero_down);
        }
        if idle {
            self.idle_acts(&mut thought, (here, hero), (walking, fellow_fights), rng);
        }
        thought
    }

    /// Its idle action into `thought` ([`idle_action`], `0x54EA30`), where it stands, `walking`
    /// not, fights not or stands dormant after its shot, and goes for no door; a fellow of its
    /// group fighting where `fellow_fights`.
    fn idle_acts(
        &mut self,
        thought: &mut Thought,
        (here, hero): (Spot, Spot),
        (walking, fellow_fights): (bool, bool),
        rng: &mut impl Dice,
    ) {
        // One dormant after its shot steps and fidgets as any dormant one does (docs/re/fight.md,
        // "At range: the AI's state 8").
        if walking || (self.fighting && !self.after_shot()) || self.to_door {
            return;
        }
        match idle_action(self, (here, hero), fellow_fights, rng) {
            // A step of a member of an `Enter` function's group moves the whole group, itself
            // among them, one of the guards' mode too (`0x54F2AE`; [`Self::fellow_steps`]).
            Some(Idle::Step(step)) if self.enter && self.group.is_some() => {
                thought.step = Some(step);
            }
            // A lone hostile one of the guards' mode takes its behaviour instead, its home
            // moved to the step (#3073).
            Some(Idle::Step(step)) if self.guards_instead() => self.home = step,
            Some(Idle::Step(step)) => {
                thought.step = Some(step);
                if self.enter {
                    self.home = step;
                }
            }
            Some(Idle::Fidget(fidget)) => thought.fidget = Some(fidget),
            Some(Idle::Alarm) => thought.alarm = true,
            None => {}
        }
    }

    /// Gone into its fight by `entry`: it stands through [`Self::takes_up`] for the ticks before
    /// its fight's first walk, strike or shot ([`entry_ticks`]), counted from this tick's
    /// [`Self::takes_up`] where it is still to come (`before`), else from the next tick's.
    pub fn enters(&mut self, entry: Entry, before: bool) {
        self.entering = true;
        let ticks = entry_ticks(entry, self.ranged);
        self.taking_up = if before {
            ticks
        } else {
            ticks.saturating_sub(1)
        };
    }

    /// What it does at this tick after it went into its fight ([`Self::enters`]), which it
    /// counts: a way into a fight sets the fight's state, its sub-state 0 and its target alone and
    /// orders nothing, so that the melee decides at its next update and walks or strikes at the one
    /// after (`0x4E0300`), its decision stopping a walk that went on meanwhile, and the fight at
    /// range shoots at its next (`0x4DBFC0`; docs/re/ai.md, "The two steps after its end", "The
    /// ticks before a fight acts", #4289, #4300). So after a strike in melee that does not chain
    /// ([`Self::ends_strike`]) and after a switch from its bow ([`Self::goes_to_melee`]), whose
    /// melee decides at its next update too (#4308), and after a walk that its melee let run on
    /// ended ([`Self::walk_goes_on`], #4361). The decision acts in its own tick, so that a
    /// flight comes a tick after the original's (docs/decisions/fight.md, "The melee decides and
    /// acts in one tick"). At range its first decision after its entry, where its walk ended since
    /// its last update ([`Self::begins_update`]), sets its shots' chain back to 1 and waits a tick
    /// more, as the original's state 8 decides in the walk's end, the action 2 (`0x4DC5B5`;
    /// docs/re/fight.md, "The shots' chain", "The walk's end").
    pub fn takes_up(&mut self) -> TakeUp {
        let Some(left) = self.taking_up.checked_sub(1) else {
            if std::mem::take(&mut self.entering) && self.ranged && self.walk_ended {
                self.shots.reset();
                return TakeUp::Waits;
            }
            return TakeUp::Acts;
        };
        self.taking_up = left;
        if left == 0 && !self.ranged {
            TakeUp::Decides
        } else {
            TakeUp::Waits
        }
    }

    /// Whether its walk goes on at this tick (`walking`), told before [`Self::takes_up`]: where
    /// a walk that its melee's decision let run on ([`Self::pursue`]) has ended, its melee
    /// decides at this tick, standing, and walks or strikes at the next, as the original's
    /// decides at the update after the one that ends a walk of the sub-state 6 (`0x4E09D7`);
    /// where that walk was its flight, it stands this tick too, as the original's writes the
    /// sub-state 0 at the update after the flight's end and decides at the next (`0x4E14FE`–
    /// `0x4E151D`; docs/re/fight.md, "The decision's tick").
    pub fn walk_goes_on(&mut self, walking: bool) {
        if walking {
            return;
        }
        let flight = std::mem::take(&mut self.in_flight);
        if std::mem::take(&mut self.walks_on) && self.fighting && !self.ranged {
            let ticks = if flight { DECIDES_IN } else { DECIDES_IN - 1 };
            self.taking_up = self.taking_up.max(ticks);
            // The end of a flight or a dodge leaves it in the sub-state 0 (`0x4E14FE`–`0x4E151D`).
            self.sixth = !flight;
            self.deciding = flight;
        }
    }

    /// The step of a group's member, the stepper among them, whose fellow of an `Enter` function
    /// stepped by `step` (`0x54F2AE` to `0x54F725`): the same step from `here`, within 50 more
    /// along each axis, a walking member sent anew; its home within 50 more of that, unless it
    /// bears a name of its own ([`Self::named`], `0x54F3FA`–`0x54F430`).
    pub fn fellow_steps(&mut self, here: Spot, step: Spot, rng: &mut impl Dice) -> Spot {
        let target = about(here + step, FELLOW, rng);
        let home = about(target, FELLOW, rng);
        if !self.named {
            self.home = home;
        }
        target
    }

    /// The alarm of the group `group` (`0x46AE70`): it sends the group's hostile members that it
    /// reaches at the hero ([`Self::reached_by_alarm`], its strike or shot playing where
    /// `striking`; docs/decisions/ai.md, "A group's alarm at the hero sends its hostile members
    /// alone"); whether it sends this one, which leaves any other as it is.
    pub fn hears_alarm(&mut self, group: u32, striking: bool) -> bool {
        if self.reached_by_alarm(group, striking) && self.hostile() && !self.deaf {
            self.answers_alarm(striking);
            true
        } else {
            false
        }
    }

    /// Whether its own timer or the hero's look woke it at its last thought as it stood dormant
    /// after its shot ([`Self::after_shot`], `0x542B20`): its fight's update takes the wake, which
    /// a later update finds no more, so that a wake while its shot still plays is lost.
    pub fn woken_after_shot(&mut self) -> bool {
        std::mem::take(&mut self.shot_woken)
    }

    /// Its wake lost, found in a fidget's clip: its idle handler leaves a creature whose action
    /// stands in a sub-state of 100 or more dormant again (`0x542CAE`, `0x5445DF`; docs/re/ai.md,
    /// "Dormant and awake").
    pub fn loses_wake(&mut self) {
        self.awake = false;
    }

    /// Whether it stands after its shot, its AI in the state 0 from that order until its next
    /// decision at range (`0x4DC9CD`), which its group's alarm reaches as an idle member
    /// (`0x46B17F`; docs/re/fight.md, "The shots' chain", #4370).
    pub fn after_shot(&self) -> bool {
        self.fighting && self.shot
    }

    /// Sent to its fight by its group's alarm (the event `0x100`, `0x52FA63`), to decide at range
    /// or in melee by what it holds; after its shot ([`Self::after_shot`]) with no test of the idle
    /// take-up that follows a shot, its shots' chain as it was.
    fn answers_alarm(&mut self, striking: bool) {
        if striking && !self.ranged {
            self.mid_strike_4 = true;
        }
        self.fighting = true;
        self.deciding = true;
        self.shot = false;
    }

    /// Whether a creature of the guards' mode `0x4000` (a fill's run that a `ReplaceSpawn` of
    /// `0x46` changed, `0x4001`, among them) takes its guards' behaviour in place of the walk of an
    /// idle step, its own or its group fellow's, which takes it: an order to walk sets its AI's
    /// state 2 (`0x52F142`), whose behaviour runs for the mode whatever its bit 0 and its side
    /// (`0x4EE030` at `0x4EE1A4`; docs/re/ai.md, "The guards' mode on a hostile creature", #3073).
    pub fn guards_instead(&mut self) -> bool {
        if self.is_guard() && !self.fighting {
            self.active = true;
            true
        } else {
            false
        }
    }

    /// Whether it is a hostile creature on guard, its guards' behaviour running in the AI's state
    /// 2 ([`Self::guards_instead`]) until a walk of its behaviour, back to its post or a stroll,
    /// takes it back to the state 0, a foe within 500 takes it into its fight, or the hero beyond
    /// 1,500 leaves it dormant.
    pub fn on_guard(&self) -> bool {
        self.active && self.hostile()
    }

    /// Whether it is idle: in the AI's state 0 out of its fight, neither fighting, going for a
    /// door nor taking its behaviour.
    pub fn idle(&self) -> bool {
        !self.fighting && !self.to_door && !self.active
    }

    /// Whether its group `group`'s alarm reaches it, in the AI's state 0 whatever its action
    /// (`0x46B17F`): idle ([`Self::idle`]), after its shot or in mid-shot ([`Self::after_shot`]),
    /// or its strike playing in state 0 (`striking && !self.mid_strike_4`), as a strike's order
    /// sets the AI's state 0 (`0x4E4CF0`); so not one on guard or awake in a behaviour
    /// (`self.active`, the state 2) nor one going for a door (1).
    fn reached_by_alarm(&self, group: u32, striking: bool) -> bool {
        self.group == Some(group)
            && !self.to_door
            && !self.active
            && (self.idle() || self.after_shot() || (striking && !self.mid_strike_4))
    }

    /// The alarm of its group `group` raised by a member that was struck and fights a creature
    /// (`0x46AE70`, the event `0x100` with the member's target, `0x52FA63`): a member that it
    /// reaches ([`Self::reached_by_alarm`], its strike or shot playing where `striking`) takes
    /// that creature for its foe, whatever its side; whether it does. One with a ranged weapon
    /// fights it at range (#670).
    pub fn joins(&mut self, group: u32, striking: bool) -> bool {
        if !self.reached_by_alarm(group, striking) || self.deaf {
            return false;
        }
        self.answers_alarm(striking);
        true
    }

    /// The alarm of its group `group` raised by a member that was struck and fights no one, alive
    /// (`0x46AE70`, `sdk_WAKE`): a member that it reaches ([`Self::reached_by_alarm`], its strike
    /// or shot playing where `striking`) wakes where it is dormant, its timer's period started
    /// again ([`Self::called`]), and decides at its next tick; whether it hears the alarm.
    pub fn wakes(&mut self, group: u32, striking: bool) -> bool {
        if !self.reached_by_alarm(group, striking) {
            return false;
        }
        self.called(striking);
        true
    }

    /// Whether it goes for a door in its way (`0x4D4800`): not of the classes 2, 5 and 6
    /// (`Creature.pak +0x04`; by their models the beasts, the undead and the animals), but one of
    /// class 5 whose mark (`+0x25F`) is set ([`Self::mark`]): of their makers' marks
    /// (`0x43C540`) the magic skeletons, the mummies, the zombie 34, the undead goblins' magician
    /// and the black rider (#1369), and none whose raising cleared it ([`Self::raised`]).
    pub fn seeks_doors(&self) -> bool {
        match self.class {
            2 | 6 => false,
            5 => self.mark() != 0,
            _ => true,
        }
    }

    /// Whether it goes for a door in its way (the AI's state 1).
    pub fn to_door(&self) -> bool {
        self.to_door
    }

    /// An order to walk, the event 4, which it takes whatever its action and its AI's state
    /// (`0x52F13D`–`0x52F177`; docs/re/ai.md, "An order to walk: the event 4"): it goes for its
    /// door no more.
    pub fn takes_order(&mut self) {
        self.to_door = false;
    }

    /// Standing by the door it went for, which it opened or could not, it takes the AI's state 0
    /// again (`0x53A170`), whose choice looks for the hero anew (`0x542B20`), at once
    /// (**hypothesis**: the sub-state that the state 0 takes then is not read).
    pub fn left_door(&mut self) {
        self.to_door = false;
        self.awake = true;
    }

    /// A rider that a door in its way gets off its horse (`0x53A170`; [`rides_through`]) goes for
    /// no door on its horse: on foot it goes for the door at its next decision.
    pub fn gets_off_for_door(&mut self) {
        self.to_door = false;
    }

    /// Knocked back by a kick or the whirling blow (`0x531AF7`, the event of kind 3 in the
    /// creature's events' handler): it leaves its fight and stands (`0x54E6D0`: the AI's state 0,
    /// the action 0), and is held (`+0x200` bit `0x40000`), its timer set to fire in [`HELD`]
    /// seconds, or in `held` where that is longer (the roar's, `0x4FF0B0` at `0x4FFDCA`); held,
    /// it thinks nothing but the hero's look's idle action ([`Self::think`]), and the first
    /// firing of its timer that finds its slide over lets it go and wakes it (`0x5375C0`). Its
    /// slide's count takes a caster's deadline and leaves [`casts::NO_DEADLINE`] there at its end
    /// (`0x531AFC`, `0x594F02`), so that it casts as if its deadline had passed once it fights
    /// again.
    pub fn knocked(&mut self, held: f32) {
        self.held_for(HELD.max(held));
        self.cast_deadline = casts::NO_DEADLINE;
    }

    /// Knocked back by the Dwarf's cannon 1087, which clears the event's hold at once (`+0x200`
    /// bit `0x40000`, `+0x204` 0, `0x51798E`; docs/re/arts.md, "The Dwarf's", #3430): it leaves
    /// its fight and stands as a knocked creature does, but is not held, and thinks again as its
    /// slide ends, its deadline passed as a knocked one's ([`Self::knocked`]).
    pub fn knocked_unheld(&mut self) {
        self.stopped();
        self.cast_deadline = casts::NO_DEADLINE;
    }

    /// Reached by the Gladiator's roar 1014, which writes its slide's count `slide` where a
    /// caster keeps its deadline (`+0x24D`, `0x4FFCC5`–`0x4FFD22`), knocked or not: a caster it
    /// does not knock waits until the real clock's whole seconds pass `slide` itself.
    pub fn roared(&mut self, slide: u32) {
        self.cast_deadline = f64::from(slide);
    }

    /// Stopped where it stands (`0x54E6D0`), unheld: it leaves its fight and stands, and thinks
    /// again at its next update.
    pub fn stopped(&mut self) {
        self.stops();
        self.to_door = false;
    }

    /// Stopped where it stands and its AI timer (`+0x208`) backed off by [`TALK_BACKOFF`] seconds
    /// when a hero starts approaching it from beyond `1.5 * reach` (`0x529C60`, `0x54E6D0`).
    pub fn awaited_for_talk(&mut self) {
        self.stopped();
        self.clock -= TALK_BACKOFF;
    }

    /// Held by the Gladiator's bare-handed `Attacke` (the slot 210, `0x502711`–`0x502772`;
    /// docs/re/arts.md, "The arts' clips", #3429): the knock-back's hold (`+0x200` bit
    /// `0x40000`), its timer set to fire no sooner than `seconds` on, without ending what it
    /// does; so held, a creature that fights decides and strikes a foe within its band, but takes
    /// no step until its timer fires (docs/re/ai.md, "A held creature", #3622).
    pub fn held_at_least(&mut self, seconds: f32) {
        self.held = true;
        self.clock = self.clock.min(self.period - seconds);
    }

    /// Let go by the Gladiator's backbreaker 1010 where the roll keeps it held no more
    /// (`0x4FF0B0`; docs/re/arts.md, "The Gladiator's", #3621): held still, its timer comes back
    /// to fire within `seconds`, a hold due sooner kept, with no least time of a stun.
    pub fn let_go(&mut self, seconds: f32) {
        self.held = true;
        self.clock = self.clock.max(self.period - seconds);
    }

    /// Stunned where it stands by the Gladiator's jump (`0x4FF0B0` at `0x500973`): it leaves its
    /// fight and stands (`0x54E6D0`), and is held as a knocked creature is ([`Self::knocked`])
    /// for `seconds`, at least [`STUNNED`].
    pub fn stunned(&mut self, seconds: f32) {
        self.held_for(seconds.max(STUNNED));
    }

    /// Whether, deciding at `sight`, it is the second, third or fourth of the hero's list of
    /// hostiles nearer than `R − 15` to the first ([`place`]), by which its specials' answer 1,
    /// given with the special mode clear as the mark 4's shot and spit leave it, turns into its
    /// place about the hero (`0x4E13F4`–`0x4E1435`; docs/re/ai.md, "The giant spider's and the
    /// crab queen's spit at their decisions"): the melee then decides ([`Self::pursue`]).
    pub(super) fn placed(&self, sight: &Pursuit) -> bool {
        let reach = reach_f32(self.size(), sight.hero_size);
        sight
            .listed
            .is_some_and(|listed| place(sight.here, sight.hero, listed, reach).is_some())
    }

    /// The keep-back of a boss or a champion of a mark of [`casts::KEEPS_BACK`] that misses less
    /// than a twelfth of its most health, before any mark's special (`0x4D4EF6`–`0x4D51AC`,
    /// #2563): none where it does not keep back; the melee's decision (`Some(None)`) where it is
    /// the first of the hero's list, the list holds fewer than two or the hero attacks it; else by
    /// the band's entry ([`casts::leaves_band`]) it walks into its band, to [`casts::BAND_POINT`]
    /// from the hero; else standing, in one case of three it walks to [`casts::KEEP_BACK`] from
    /// the hero at a random angle and stands; else in one case of six the melee decides; else it
    /// turns to the hero where the list holds more than three, and otherwise by a roll of 2 of 6,
    /// the melee deciding at the others. Its band's walk and its turn stand [`casts::KEEP_PAUSE`]
    /// decisions after, the melee's decisions none.
    pub(super) fn keeps_back(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        rng: &mut impl Dice,
    ) -> Option<Option<Pursues>> {
        let (current, most) = sight.health?;
        if !cast.elite
            || most.saturating_sub(current) >= most / casts::KEEP_SHARE
            || !casts::KEEPS_BACK.contains(&self.mark())
        {
            return None;
        }
        if cast.listed < 2 || cast.nearest || sight.targeted {
            return Some(None);
        }
        self.stands = casts::KEEP_PAUSE;
        self.comes = self.comes.saturating_add(1);
        let d = (sight.hero - sight.here).length().round();
        if casts::leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
            let to = sight.hero + (sight.here - sight.hero).unit() * casts::BAND_POINT;
            return Some(Some(self.walks_into_band(to)));
        }
        if sight.walk.is_none() && rng.below(3) == 2 {
            self.stands = casts::KEEP_STANDS;
            let degrees = f32::from(u16::try_from(rng.below(360)).unwrap_or(0));
            let (sin, cos) = degrees.to_radians().sin_cos();
            let to = sight.hero + Spot::new(cos, sin) * casts::KEEP_BACK;
            return Some(Some(Pursues::Strolls(to, false)));
        }
        if rng.below(6) != 4 && (cast.listed > 3 || rng.below(6) >= 4) {
            return Some(Some(Pursues::Faces));
        }
        // It leaves its mode, its count stored under none, and so stands nothing (`0x4D506E`,
        // `0x4D51A1`).
        self.stands = 0;
        Some(None)
    }

    /// The order of the art `art` at its target, at whose end its melee takes its target up again
    /// from its start, its counters cleared, the order's own among them (the AI's state 0,
    /// the state 11's end `0x4FE80A`; docs/re/fight.md, "The stand under the special
    /// mode"): cleared at the order, as no decision comes before the end ([`Self::cast_ends`]).
    pub(super) fn ordered_art(&mut self, art: u16) -> Pursues {
        self.cast_ends();
        Pursues::MakesArt { art }
    }

    /// Its mark (`+0x25F`): the one the specials gave it ([`Mind::phase`]), else its type's
    /// ([`casts::mark`]).
    pub fn mark(&self) -> u16 {
        self.phase.unwrap_or_else(|| casts::mark(self.creature))
    }

    /// Raised by the Vampiress's awakening 1034, its mark is cleared to its `0xF000` bits
    /// (`0x511088`), so that it makes none of its type's specials (`0x4D4E50`, docs/re/ai.md,
    /// "The creatures' spells"; docs/re/arts.md, "The Vampiress's", #3140).
    pub fn raised(&mut self) {
        self.phase = Some(self.mark() & 0xF000);
    }

    /// The Vampiress's distracting bat takes the mark `0x80` as her art 1036 makes it, the other
    /// bits but `0xF000` cleared (`(mark & 0xF080) | 0x80`, `0x5116A0`), so that it swoops
    /// ([`Self::swoops`], #3589).
    pub fn distracts(&mut self) {
        self.bat_marked(crate::arts::BAT_DISTRACTS);
    }

    /// The Vampiress's bat takes its art's mark's bit `bit` as her art makes it, the other bits but
    /// `0xF000` cleared: the original's `(mark & (0xF000 | bit)) | bit`, which is `(mark & 0xF000) |
    /// bit` (`0x511FB4`, `0x5116A0`, `0x51092F`; `crate::arts::bat_mark`, #4103).
    pub fn bat_marked(&mut self, bit: u16) {
        self.phase = Some((self.mark() & 0xF000) | bit);
    }

    /// Whether it swoops at its target in melee: its mark one of [`SWOOPS`] (`0x4D74F9`), or the
    /// mark [`SWOOPS_BY_ROLL`] while it is aloft in its swoop (#3707).
    pub fn swoops(&self) -> bool {
        SWOOPS.contains(&self.mark()) || (self.flying && self.swoops_by_roll())
    }

    /// Whether it is of the mark that takes its swoop by a roll at its melee decisions, the mark
    /// [`SWOOPS_BY_ROLL`] alone, the whole mark as the dispatch compares it (`0x4D51B1`, #3972).
    pub(super) fn swoops_by_roll(&self) -> bool {
        self.mark() == SWOOPS_BY_ROLL
    }

    /// Whether it is aloft in its swoop, which a blow may fell ([`swoop_fall_chance`]): fighting,
    /// flying, of a swooping mark.
    pub fn swooping(&self) -> bool {
        self.fighting && self.flying && self.swoops()
    }

    /// A swooping flyer felled (`0x535C89`–`0x535D89`; docs/re/ai.md, "Foes among the
    /// creatures"): it stops, out of its fight (`0x54E6D0(1, 0)`), and is held as a knock-back
    /// holds, its timer set to fire in [`SWOOP_FALL_HOLD`], its flyer's bit kept; its swoop starts
    /// again from its pass.
    pub fn falls_from_swoop(&mut self) {
        self.held_for(SWOOP_FALL_HOLD);
    }

    /// A swooping flyer set down by its pass's terror ([`pass_terror`], `0x54E6D0(1, 0)`,
    /// `0x44D520(1, 0)`): its flying over and its model on the ground at once, its swoop starting
    /// again from its pass.
    pub fn set_down(&mut self) {
        self.flying = false;
        self.descends = false;
        self.swoop = Swoop::Pass;
    }

    /// A swooping flyer's decision at `here` against its target at `target`, its walk `walk` and
    /// the reach of the two `reach` (the sub-states 7 and 8, `0x4E24CC`–`0x4E2E8E`): its pass
    /// within its band strikes the target and flies on [`SWOOP_BEYOND`] beyond it along its line,
    /// taking its turn, and farther flies at the target; its turn as the constants of [`TURN_NEAR`]
    /// tell, else it passes again at its next decision. A hold's clips' factor, at which the
    /// original's pass strikes nothing, is not asked: a held creature decides nothing here.
    pub(super) fn swoop(
        &mut self,
        (here, target): (Spot, Spot),
        walk: Option<Walking>,
        reach: f32,
    ) -> Option<Pursues> {
        let d = (target - here).length();
        match self.swoop {
            Swoop::Pass if (SWOOP_NEAREST..=reach - SWOOP_BAND).contains(&d) => {
                self.swoop = Swoop::Turn;
                // Its pass's strike moves its home to its place (`0x4E2B10`).
                self.home = here;
                let to = target + (target - here).unit() * SWOOP_BEYOND;
                Some(Pursues::Swoops { to, strikes: true })
            }
            Swoop::Pass => Some(Pursues::Swoops {
                to: target,
                strikes: false,
            }),
            Swoop::Turn => {
                let far_from_home = (here - self.home).length() > TURN_HOME;
                if d < TURN_NEAR && far_from_home {
                    return walk.is_none().then(|| Pursues::Swoops {
                        to: target + (here - target).unit() * TURN_OFF,
                        strikes: false,
                    });
                }
                if d > TURN_FAR {
                    return Some(Pursues::Swoops {
                        to: target,
                        strikes: false,
                    });
                }
                if let Some(walk) = walk {
                    let heading = (walk.target - here).unit();
                    let toward = (target - here).unit();
                    let cosine = heading.x * toward.x + heading.y * toward.y;
                    if cosine < TURN_COSINE {
                        // docs/decisions/ai.md, "A swooping flyer's turn".
                        let turned = heading.turned(-TURN_STEP.to_degrees());
                        return Some(Pursues::Swoops {
                            to: here + turned * TURN_AHEAD,
                            strikes: false,
                        });
                    }
                }
                self.swoop = Swoop::Pass;
                None
            }
        }
    }

    /// A Fetzer struck while it chooses takes its phase (`0x535C78`, #2568): `0x21B` by `roll` of
    /// 0 of 3, else `0x217`.
    pub fn fetzer_struck(&mut self, roll: u32) {
        if self.mark() == casts::FETZER_CHOOSES {
            self.phase = Some(if roll == 0 {
                casts::FETZER_FAST
            } else {
                casts::FETZER_PHASE
            });
        }
    }

    /// Stunned by a strike's effect 862 (M18, `0x56D74B`): it leaves its fight and stands, and is
    /// held for [`SHOCKED`] seconds, which cuts any longer hold short.
    pub fn shocked(&mut self) {
        self.held_for(SHOCKED);
    }

    /// It leaves its fight and is held, its timer set to fire in `seconds` without clamping to
    /// [`STUNNED`] (`debug::hold`).
    pub fn held_for(&mut self, seconds: f32) {
        self.stops();
        self.to_door = false;
        self.held = true;
        self.clock = self.period - seconds;
    }

    /// Whether it is held (`+0x200` bit `0x40000`): after a knock-back ([`Self::knocked`]), or by
    /// [`Self::held_at_least`] or [`Self::let_go`].
    pub fn held(&self) -> bool {
        self.held
    }

    /// A script's queued entry done with more of them waiting sets its AI's state to 0
    /// (`0x59F368`; #1874): it clears states 1 (`to_door`), 2 (`active`, `waits_turned`), 4 and 8
    /// (`fighting`), which an entry that waits for no fight (a sound, a call, a teleport) may end.
    /// A caster's (the states 6 and 11) the caller leaves alone.
    pub fn queue_goes_on(&mut self) {
        self.leaves_fight();
        self.to_door = false;
        self.active = false;
        self.waits_turned = false;
    }

    /// It rises from its death (`0x53E460`, #2459): its action and its state back to 0, out of
    /// its fight.
    pub fn rises(&mut self) {
        self.leaves_fight();
    }

    /// A boss's or a champion's levelling marks it as fled (`+0x1F4` bit `0x200`, `0x550E50`;
    /// docs/re/fight.md, "Bosses and champions"), so that it neither flees wounded ([`flees`])
    /// nor backs off at range until it leaves its fight.
    pub fn levelled(&mut self) {
        self.fled = true;
    }

    /// Clears the fled mark (`+0x1F4` bit `0x200`) when `SetNPCState` (`0x46213D`) sets a
    /// creature's level tag to `1000`, so its first fight levels it (`0x550E50`;
    /// docs/re/spawning.md, "`SetNPCState`'s level").
    pub fn unlevelled(&mut self) {
        self.fled = false;
    }

    /// Split by a hero's bonus 846, or made of the split, it splits no more (`+0x1FC` bit 2) and
    /// counts as fled (`+0x1F4` bit `0x200`, `0x56F1C9`–`0x56F259`; docs/re/fight.md, "The rare
    /// effects"), so that it neither flees wounded nor backs off at range until it leaves its
    /// fight.
    pub fn split_off(&mut self) {
        self.split = true;
        self.fled = true;
    }

    /// Whether a hero's bonus 846 split it, or it was made of a split ([`Self::split_off`]).
    pub fn split(&self) -> bool {
        self.split
    }

    /// Whether it counts as fled in its fight (`+0x1F4` bit `0x200`): fled wounded, or levelled
    /// as a boss or a champion ([`Self::levelled`]), or split ([`Self::split_off`]).
    pub fn fled(&self) -> bool {
        self.fled
    }

    /// Stopped by a knock-back or a stun (`0x54E6D0`): it leaves its fight, and where it fought, the
    /// stop clears `+0x200` bit `0x10` too.
    pub(super) fn stops(&mut self) {
        if self.fighting {
            self.deaf = false;
        }
        self.leaves_fight();
    }

    /// It leaves its fight, with the hero or a creature: its fight's flags, counts and walks
    /// cleared.
    pub(super) fn leaves_fight(&mut self) {
        self.fighting = false;
        self.mid_strike_4 = false;
        self.taking_up = 0;
        self.sixth = false;
        self.walks_on = false;
        self.in_flight = false;
        self.fled = false;
        self.swoop = Swoop::Pass;
        self.dashing = false;
        self.placing = None;
        self.stepped = false;
        self.shot = false;
        self.cast_ends();
    }
}

/// The `items.pak` category (`0x20`, patched at load by `0x42998D`–`0x4299A5`) of creatures that
/// stay where they are made (#967; e.g. the waters' crab and fish): they take no behaviour
/// (`0x4EE030`), take no torches (`0x434070`), and their moving action stops as it starts
/// (`0x4F4770` at `0x4F47DA`).
pub const STILL_CATEGORY: u8 = 0x20;

/// Whether `category` (an `items.pak` category byte) is [`STILL_CATEGORY`] (`0x20`).
pub fn is_still_category(category: u8) -> bool {
    category == STILL_CATEGORY
}

/// The flags the creature maker (`0x480D40`) gives a peaceful creature of type `creature` made
/// without flags, as a sector's fill makes them: the wild animals' to the wolves, the crows, the
/// bats, the first rabbit, the deer, the bears, the bulls and the wild boars; the farm animals'
/// to the pigs, the cows, the sheep, the horses and the chickens; none to the others, the two
/// other rabbits among them, which keep their constructor's critter bit alone
/// ([`crate::ways::constructed`]) and so take no behaviour. `CreateNPC` writes its own flags over
/// them (`0x4839F6`).
pub fn of_type(creature: u32) -> u32 {
    const WILD_TYPES: [u32; 25] = [
        512, 513, 514, 515, 516, 530, 531, 532, 533, 536, 537, 538, 540, 541, 543, 545, 567, 568,
        569, 570, 589, 590, 594, 595, 596,
    ];
    const FARM_TYPES: [u32; 25] = [
        520, 521, 522, 523, 524, 525, 526, 527, 528, 544, 550, 551, 552, 553, 554, 555, 556, 557,
        558, 560, 561, 562, 563, 565, 566,
    ];
    if WILD_TYPES.contains(&creature) {
        WILD
    } else if FARM_TYPES.contains(&creature) {
        FARM
    } else {
        0
    }
}

/// Runs a creature's timer (`+0x208` against its period `+0x204`, `0x5375C0`) on a tick: once
/// `clock` is above `period` the timer fires, taking periods off it while it stays above, so that
/// it keeps the remainder (none when that is above ten periods). Whether it fired.
pub(super) fn fires(clock: &mut f32, period: f32) -> bool {
    if *clock <= period {
        return false;
    }
    while *clock > period {
        *clock -= period;
        if *clock > period * 10.0 {
            *clock = 0.0;
        }
    }
    true
}

/// The hero's look about, every 0.3 s (`0x547070`), its timer's.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// The time gathered toward the next look.
    clock: f32,
    /// Whether a hold of the hero held its timer back at the last tick.
    held: bool,
}

impl Look {
    /// Whether the hero looks in a tick of `dt` seconds, and if so whether it finds itself held:
    /// at the first tick that takes its timer above 0.3 s, which keeps what is above, so that the
    /// looks come 2 or 3 ticks apart (#617); none while a hold that sets its timer holds it,
    /// `held`, at whose end the timer fires anew, its look finding the hero held still
    /// (`0x531BB6`, `0x53918C` before `0x539538`; docs/re/ai.md, "Dormant and awake").
    pub fn looks(&mut self, dt: f32, held: bool) -> Option<bool> {
        if held {
            self.held = true;
            self.clock = 0.0;
            return None;
        }
        if std::mem::take(&mut self.held) {
            return Some(true);
        }
        self.clock += dt;
        fires(&mut self.clock, LOOK_EVERY).then_some(false)
    }
}

/// What a creature senses as it thinks ([`Mind::think`]): the time step in seconds; whether the
/// hero looked in this tick with the creature in the 3 × 3 sectors about it; where the creature
/// and the hero stand; whether the hero moves; whether the creature takes on the hero by the test
/// of the levels (`fight::takes_on`); whether it walks; and the creatures of its sector that it
/// may take for its foe instead of the hero, those that fight, of another side than its own,
/// alive and hostile to it (`0x54338B`); and the hero's list of hostiles but itself, each as a
/// foe and as the Underworld's pairs see it, with its own distance from the hero where it is in
/// the list, else the first's ([`underworld_foe`], #2905).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses<'a> {
    pub dt: f32,
    pub seen: bool,
    pub here: Spot,
    pub hero: Spot,
    pub hero_moves: bool,
    /// Whether the hero is held (`+0x200` bit `0x40000`, a knock-back's or a knock-down's hold):
    /// a take-up of it ends dormant (`0x543E93`).
    pub hero_held: bool,
    /// Whether the hero's look of this tick found it held, the first at its hold's end
    /// ([`Look::looks`]): it wakes no hostile creature then ([`passes_gate`]).
    pub looked_held: bool,
    /// Whether the hero's AI's state (`+0xFC`) was 0 at its look: the look wakes a creature not
    /// hostile only then (`0x547905`; docs/re/ai.md, "The hero's AI's state at the looks").
    pub hero_idle: bool,
    pub takes_on: bool,
    /// Whether it walks or its strike or its shot plays, its action not 0: it takes no idle
    /// action then (`0x54EAA3`–`0x54EAC5`).
    pub walking: bool,
    /// Whether its strike or its shot plays (the action 3 or 5): the hero's look wakes it not
    /// (`0x54782F`), and woken so it takes its behaviour or does nothing ([`Mind::think`]).
    pub striking: bool,
    /// Whether the local hero is no more there alive (its health `+0x4D8` 0, its AI's state 9
    /// or its action 6): a creature of bit 0 and of a behaviour loses its bit 0 at its wake
    /// ([`Mind::think`]).
    pub hero_down: bool,
    /// Whether it slides from a knockback (`+0x200` bit `0x20000`), which holds it on
    /// ([`Mind::knocked`]).
    pub sliding: bool,
    /// Whether it is in a throw's flight (`+0x14` bit `0x100000`), through which its timer counts
    /// no time ([`Mind::run_timer`]).
    pub flight: bool,
    /// The hero's size ([`size`]), of which and the creature's the reach is the mean.
    pub hero_size: u32,
    /// The living creatures of its sector hostile to it, which its look weighs
    /// ([`Mind::picks_foe`]).
    pub foes: &'a [Foe],
    pub listed: &'a [(Foe, Listed)],
    pub own: f32,
    /// Whether it is a boss (`+0x1F4` bit `0x80000`) or a champion of the mark (`+0x2B8` bit
    /// `0x40`, not of a champion's levelling alone), which a failed test of the levels spares
    /// outside a group ([`Mind::think`]).
    pub ranked: bool,
    /// Whether another member of its group fights (`0x46B370`): in the AI's state 4 or 8 with a
    /// target, or with its strike or its shot playing, whatever its place, which raises the
    /// group's alarm in its idle action's stead ([`Thought::alarm`]).
    pub fellow_fights: bool,
    /// Whether the local hero's list of followers holds one whose flags stop an idle hostile's
    /// look ([`stops_looks`]), which only those that look always take then
    /// ([`Mind::think`]).
    pub followed: bool,
    /// Whether its cell, its home's and the hero's are a settlement's, by which it leaves one
    /// ([`in_settlement`]).
    pub settled: Settled,
}

/// Whether the cells under a creature, under its home (`+0x2B9`) and under the hero bear the
/// settlement's flag (`+0x1E` bit 1, docs/02 §5.2), which `0x4D4DA0` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settled {
    /// Its own cell's.
    pub here: bool,
    /// Its home's cell's.
    pub home: bool,
    /// The hero's cell's.
    pub hero: bool,
}

/// A creature that an idle hostile creature may take for its foe ([`Senses::foes`]): where it
/// stands, whether the creature takes it on by the test of the levels, its own level against the
/// foe's (`fight::takes_on`, `0x542B20`), and its size ([`size`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
    pub at: Spot,
    pub takes_on: bool,
    pub size: u32,
    /// Its type (`+0x10`), of which [`FOUGHT_WITH_NO_WAY`] is asked.
    pub creature: u32,
    /// Its side (`+0x1F0`), against the looker's.
    pub side: u8,
    /// Whether it fights: the AI's state 4 or 8 with a target, or its strike or its shot
    /// playing (the action 3 or 5), or the AI's state 6 or 11 with the action's target
    /// (`0x5434C2`–`0x543508`).
    pub fights: bool,
    /// Whether its flags hold the bit [`TAGGED`] or its sides are turned over (`+0x1F4` bits
    /// `0x50000`, `0x54349E`), which admit it to every look whatever its side, its fight and its
    /// distance against the hero's.
    pub marked: bool,
    /// Whether this entry is the hero herself, weighed in her place in the sector's list
    /// (`0x5433F2`–`0x54361A`; docs/re/ai.md, "Foes among the creatures").
    pub hero: bool,
}

/// What a creature's thought makes it do this tick ([`Mind::think`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thought {
    /// It walks home, to this point.
    pub home: Option<Spot>,
    /// It stops where it stands, its walk ended (`0x54E6D0(1, 0)`).
    pub stops: bool,
    /// It comes at its target (the AI's state 4).
    pub attacks: bool,
    /// It raises its group's alarm (`0x46AE70`): at its target where it attacks, else standing
    /// by its idle action, which only wakes the group's idle members (`0x54EB19`).
    pub alarm: bool,
    /// Its target, the index of a creature of [`Senses::foes`], or `None` for the hero.
    pub foe: Option<usize>,
    /// The idle action's step: the point it walks to, its home for one of an `Enter` function.
    pub step: Option<Spot>,
    /// The idle action's fidget: the clip it plays once where it stands.
    pub fidget: Option<Fidget>,
    /// It goes for the door in its way that its thought found (the AI's state 1).
    pub door: bool,
}

/// The clip of an idle creature's fidget (`0x54EA30`): one of its model's `*_FUN_IDLE_*`, the
/// slot given, or its attack's, its action 4's first slot (`0x5467A0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidget {
    Fun(u16),
    Attack,
}

/// The first of the fidgets' slots, `*_FUN_IDLE_*`, and how many they are (180 to 192).
pub const FUN_SLOTS: u16 = 180;
pub const FUN_COUNT: u16 = 13;

/// What the idle action makes a creature do ([`idle_action`]): a step to a point, or a fidget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Idle {
    Step(Spot),
    Fidget(Fidget),
    Alarm,
}

/// What the idle action makes a creature at `here` do (`0x54EA30`): nothing, before its rolls,
/// for a creature riding ([`Mind::rides`], its mount `+0x1EC`, `0x54EA53`), for a black horse
/// (`0x54EA61`, #4319), for one confused ([`Mind::confused`], `0x54EA6E`), for one of
/// `CreateNPC`'s tag `0x74` ([`STAYS`], `0x54EACB`) and for one that bears a name of its own
/// ([`Mind::named`], `0x54EADB`–`0x54EAE5`); its group's alarm,
/// before its rolls too, for a member of a group of which
/// another member fights (`fellow_fights`, `0x54EAEB`–`0x54EB1E`); else in one case of ten it
/// fidgets ([`fidget`]), else in one case of four it steps: within 150 along each axis, or home in
/// one case of four, for a creature of an `Init` function or the start script; its place turned
/// about the hero by −30° to +30°, for one of an `Enter` function; `None` otherwise.
pub(super) fn idle_action(
    mind: &Mind,
    (here, hero): (Spot, Spot),
    fellow_fights: bool,
    rng: &mut impl Dice,
) -> Option<Idle> {
    if mind.rides
        || mind.creature == BLACK_HORSE
        || mind.confused
        || mind.flags & STAYS != 0
        || mind.named
    {
        return None;
    }
    if fellow_fights && mind.group.is_some() {
        return Some(Idle::Alarm);
    }
    if rng.below(10) == 0 {
        return Some(Idle::Fidget(fidget(mind.fun, rng)));
    }
    if rng.below(4) != 0 {
        return None;
    }
    if mind.enter {
        let degrees = f32::from(u16::try_from(rng.below(61)).ok()?) - 30.0;
        return Some(Idle::Step(hero + (here - hero).turned(degrees)));
    }
    if rng.below(4) == 0 {
        return Some(Idle::Step(mind.home));
    }
    Some(Idle::Step(about(here, STEP, rng)))
}

/// The clip of a fidget (`0x54EA30`, read 2026-11-07 for #1364): in one case of two the model's
/// `*_FUN_IDLE_*` slots that it has (`fun`, bit `i` the slot `180 + i`, `+0xF8`) are tried in
/// turn, each taken in one case of two, the first taken played; else, or where none is taken,
/// its attack's clip.
pub(super) fn fidget(fun: u16, rng: &mut impl Dice) -> Fidget {
    if rng.below(2) == 0 {
        for i in 0..FUN_COUNT {
            if fun & (1 << i) != 0 && rng.below(2) != 0 {
                return Fidget::Fun(FUN_SLOTS + i);
            }
        }
    }
    Fidget::Attack
}

/// Why a creature walks by itself: it flees at a run, steps away, goes back home or to its post,
/// strolls, parts from another in its cell, or steps out of the hero's way; a townsperson visits
/// an animal, goes home, takes a partner, follows it, steps off from it, meets it, stands by it in
/// danger or forgets it, trades,
/// plays, gathers about another at play, goes in or out by a door, wanders, is put into a house,
/// juggles or walks up to the Daemon; a hostile creature attacks the hero or gives up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Flees,
    StepsAway,
    GoesBack,
    Strolls,
    Parts,
    StepsAside,
    Visits,
    GoesHome,
    TakesPartner,
    Follows,
    StepsOff,
    /// Nearer than [`STEP_OFF_BELOW`] and farther than [`MEETS`].0: tries its step-off points
    /// first (`0x4EF565`–`0x4EF6AD`), meeting its partner if a point is reached and standing
    /// (or fleeing for a player partner in danger) if none is (`0x4F00B4`).
    StepsOffThenMeets,
    Meets,
    Stands,
    Forgets,
    Trades,
    Plays,
    Gathers,
    GoesIn,
    GoesOut,
    Wanders,
    PutIn,
    Juggles,
    WalksUp,
    Attacks,
    GivesUp,
}

/// A townsperson's roll of 26 (`0x4F22F0`): a child always rolls 20, a juggler of `0x10000000`
/// always 9, one of the jugglers' types 9 in one case of six, and anyone else's 9 counts as 10.
pub fn roll(mind: &Mind, rng: &mut impl Dice) -> u32 {
    if mind.is_child() {
        return 20;
    }
    let roll = rng.below(26);
    if mind.flags & JUGGLER != 0 || (JUGGLERS.contains(&mind.creature) && rng.below(6) == 0) {
        9
    } else if roll == 9 {
        10
    } else {
        roll
    }
}

/// What a townsperson decides by day, by its roll (`0x4F22F0`), about the creatures `T` near it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision<T> {
    /// It walks to the animal, which it does not go to next.
    Visits(T),
    /// It walks home.
    GoesHome,
    /// It takes the human for its partner, and walks home if `true`.
    Partner(T, bool),
    /// It walks to the trader and talks there.
    Trade(T),
    /// A child's play ([`child`]).
    Child,
    /// It goes into the nearest house.
    House,
    /// A juggler plays its instrument.
    Juggle,
    /// A field's roll that found no field (`0x4F22F0`): it returns without stopping, so it walks
    /// off no door's point.
    Again,
    Stop,
}

/// A townsperson's doings (`+0x261`; docs/re/interface.md, "The labels on Alt"), written by the
/// townsfolk's behaviour (`0x4EF150`) and the meetings (`0x4FC490`) as they take one up. None
/// takes a visit's barbecue, 19 (docs/decisions/ai.md, "A visit's barbecue left out"), or the
/// doors' retries, 20 and 21 (docs/decisions/ai.md, "Townsfolk's traders, doors and danger");
/// the fields' 28 and 29 the original writes only once its fields' branch finds a field, which it
/// never does (docs/re/interface.md, "The labels on Alt").
pub mod activity {
    /// None: its roll stopped (`0x4F31E5`), or a meeting starts (`0x4FC4DA`).
    pub const NONE: u16 = 0;
    /// It follows its partner (`0x4EF188`).
    pub const FOLLOWS: u16 = 1;
    /// It talks at a meeting, or listens (`0x4FC618`, `0x4FC650`).
    pub const TALKS: u16 = 2;
    pub const LISTENS: u16 = 3;
    /// A guard with a foe within 500, and one on its post (`0x4EFB31`, `0x4EFB03`).
    pub const FIGHTS: u16 = 4;
    pub const GUARDS: u16 = 5;
    /// A creature that stands (the flags `0x800` and `0x1000`, `0x4F46C9`).
    pub const STANDS: u16 = 6;
    /// The evening's way taken, 1 more in danger (`0x4F0F72`).
    pub const SLEEPS: u16 = 7;
    /// Outdoors, on its way to a door, 1 more in danger (`0x4F1037`).
    pub const TO_DOOR: u16 = 9;
    /// A walk without a door: within 400 of itself, and 1 more in danger (`0x4F2FEB`,
    /// `0x4F1875`).
    pub const WALKS: u16 = 11;
    /// Indoors by the evening's way (`0x4F1AAB`).
    pub const NERVOUS: u16 = 13;
    /// It leaves the house by day (`0x4F1B49`).
    pub const GOES_OUT: u16 = 14;
    /// It takes a partner (`0x4F237A`), walks to an animal (`0x4F2439`), walks home
    /// (`0x4F25EC`), goes into a house (`0x4F2603`) or visits a trader (`0x4F29D4`).
    pub const ROMANCE: u16 = 15;
    pub const ANIMAL: u16 = 16;
    pub const GOES_HOME: u16 = 18;
    /// A farm animal steps away from a creature, and strolls about home (`0x4F092A`,
    /// `0x4F0A5C`; #3424).
    pub const STEPS_AWAY: u16 = 22;
    pub const FARM_STROLLS: u16 = 23;
    /// A wild animal flees, and walks back home or strolls about it (`0x4F0457`, `0x4F054C`).
    pub const FLEES: u16 = 24;
    pub const WILD_WALKS: u16 = 25;
    pub const GOES_IN: u16 = 26;
    /// A townsperson whose roll stops by a door's point walks off (`0x4F332F`, #3424).
    pub const WALKS_OFF: u16 = 27;
    pub const TRADER: u16 = 37;
    /// The first of the meetings' seven topics (`0x4FC646`).
    pub const TOPICS: u16 = 30;
    /// A slap at a meeting, and its partner's (`0x4FC75E`, #2251).
    pub const SLAPS: u16 = 35;
    pub const SLAPPED: u16 = 30;
}

/// The icon of each doing ([`activity`], the table at `0x959830`), its index past the table's
/// 38 none.
const ACTIVITY_ICONS: [u8; 38] = [
    0, 0x5A, 0x40, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x50, 0x51, 0x50, 0x52,
    0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x50, 0x50, 0x50, 0x50, 0x54, 0x50, 0x59, 0x59, 0x41, 0x42,
    0x43, 0x44, 0x45, 0x46, 0x47, 0x21,
];

/// The behaviours' bits of `+0x1F4` (`0x1006DCF8`): the animals, the townsfolk, the jugglers,
/// the guards and those that stand, by which a creature shows its doings' icons (`0x599F5A`) and
/// is woken standing crowded (`0x54646C`, [`Mind::wakes_crowded`]).
const BEHAVIOURS_BITS: u32 = 0x1006_DCF8;
/// The icon over a creature of `mind` while Alt is held (`cCreature_render`, `0x599F4D`): its
/// doing's of [`ACTIVITY_ICONS`], where its flags are of [`BEHAVIOURS_BITS`], its `Creature.pak`
/// class is not [`ANIMAL_CLASS`] (6, so class 4/5 farm horses and cows with farm flags still show),
/// and the icon lies from 1 to `0x5A`; none else, and none where it shows a dialogue's or trade's.
pub fn activity_icon(mind: &Mind) -> Option<i32> {
    if mind.flags & BEHAVIOURS_BITS == 0 || mind.class == ANIMAL_CLASS || mind.still {
        return None;
    }
    let icon = *ACTIVITY_ICONS.get(usize::from(mind.activity))?;
    (1..=0x5A).contains(&icon).then_some(i32::from(icon))
}

/// Where a townsperson at `here` whose roll stopped by a door's point walks off to (`0x4F332F`,
/// docs/re/ai.md, "The roll", #3424): within 250 of itself along each axis.
pub fn walks_off(here: Spot, rng: &mut impl Dice) -> Spot {
    about(here, WALKS_OFF, rng)
}

/// What a townsperson standing does when it decides by day, by its roll (`0x4F22F0`): 0 takes
/// the nearest human, `human`, for its partner, 2 too and walks home, 1 walks to the nearest
/// animal, `animal`, 3 walks home, 5 and 8 visit the trader `trader`, one of the flag 8 in one
/// case of three only (in the other two its field's branch finds no field and returns without
/// stopping, [`Decision::Again`], `0x4F2643`); 4, 6 and 7 go into a house (#248), 9 plays an
/// instrument (#253) and a child's 20 its play (#252); the rest stop.
pub fn townsperson<T>(
    mind: &Mind,
    human: Option<T>,
    animal: Option<T>,
    trader: Option<T>,
    rng: &mut impl Dice,
) -> Decision<T> {
    match (roll(mind, rng), human, animal) {
        (0, Some(human), _) => Decision::Partner(human, false),
        (2, Some(human), _) => Decision::Partner(human, true),
        (1, _, Some(animal)) => Decision::Visits(animal),
        (2 | 3, ..) => Decision::GoesHome,
        (4 | 6 | 7, ..) => Decision::House,
        (9, ..) => Decision::Juggle,
        // An adult's 20 stops (`0x4F231D`).
        (20, ..) if mind.is_child() => Decision::Child,
        (5 | 8, ..) => {
            if (mind.flags & TOWNSFOLK != 0 || mind.flags & TOWNSFOLK_TOO != 0) && rng.below(3) != 0
            {
                Decision::Again
            } else {
                trader.map_or(Decision::Stop, Decision::Trade)
            }
        }
        _ => Decision::Stop,
    }
}

/// The trader a townsperson at `here` visits among `traders`, each at its point (`0x4EE660`): the
/// second nearest when it is within 800, else the nearest.
pub fn trader_for<T: Copy>(here: Spot, mut traders: Vec<(T, Spot)>) -> Option<T> {
    let d = |at: Spot| (at - here).length();
    traders.sort_by(|a, b| d(a.1).total_cmp(&d(b.1)));
    match traders.as_slice() {
        [_, (second, at), ..] if d(*at) <= TRADER_WITHIN => Some(*second),
        [(nearest, _), ..] => Some(*nearest),
        [] => None,
    }
}

/// What a townsperson standing at `here` does about its partner at `partner`, whether that
/// partner is a player (`hero`) and whether it stands in danger (`danger`; [`in_danger`],
/// `0x4EF150` with the flag 4, `0x4FC490`; docs/re/ai.md, "Partners"):
/// - in danger farther than 500 it stands (`0x4F363D`);
/// - within 500 in danger, a follower of a creature partner stands except at meeting distance
///   (docs/decisions/ai.md, "A follower of a creature partner in danger stands");
/// - within 500 in danger, a follower of a player partner is ordered off first (`0x539F60(0)` at
///   `0x4EF479`), which stands from 200 to 240 (`Why::Flees`) and where no step-off point is
///   found within 150;
/// - from 80 to 150 it tries its step-off points first and meets only if one is reached
///   (`Why::StepsOffThenMeets`, `0x4EF565`–`0x4EF6AD`, `0x4F00B4`);
/// - from 150 to 200 it meets its partner (`0x4EF72B`–`0x4EF774`);
/// - farther than 900 it goes back to its own behaviour unless following a player (`0x4EF6AF`);
/// - farther than 240 it walks up to it (`Why::Follows`; [`forgets_on_its_way`]);
/// - within 80 it steps off to 220 from it (`Why::StepsOff`, [`steps_off`]);
/// - else (from 200 to 240 out of danger) it forgets it (`0x4EF949`–`0x4EF967`).
pub fn follow(here: Spot, partner: Spot, (hero, danger): (bool, bool)) -> Why {
    let d = (partner - here).length();
    if danger && d > STANDS_IN_DANGER {
        Why::Stands
    } else if d > MEETS.0 && d < STEP_OFF_BELOW {
        Why::StepsOffThenMeets
    } else if d >= STEP_OFF_BELOW && d < MEETS.1 {
        Why::Meets
    } else if danger && !hero {
        Why::Stands
    } else if d > FOLLOWS_WITHIN {
        if hero { Why::Follows } else { Why::GoesBack }
    } else if d > CATCHES_UP {
        Why::Follows
    } else if d <= MEETS.0 {
        Why::StepsOff
    } else if danger {
        Why::Flees
    } else {
        Why::Forgets
    }
}

/// What a townsperson standing at `here` while playing a clip once (`+0x152 >= 100`) does about
/// its partner at `partner` (`0x4EF4BD`; docs/re/ai.md, "Partners"): step 7 (the follow) is
/// skipped, while step 5 (danger) and step 8 (the meeting's test) still run — meeting from 80 to
/// 200, standing beyond 500 in danger, fleeing a player partner within 500 in danger, standing
/// for a creature partner within 500 in danger (docs/decisions/ai.md, "A follower of a creature
/// partner in danger stands"), and forgetting out of danger outside meeting distance.
pub fn follow_clip(here: Spot, partner: Spot, (hero, danger): (bool, bool)) -> Why {
    let d = (partner - here).length();
    if danger && d > STANDS_IN_DANGER {
        Why::Stands
    } else if d > MEETS.0 && d < MEETS.1 {
        Why::Meets
    } else if danger {
        if hero { Why::Flees } else { Why::Stands }
    } else {
        Why::Forgets
    }
}

/// The floor number a follower stepping off on its own floor `floor` takes after a step-off point
/// is reached (`0x4EF63C`–`0x4EF681`; docs/re/ai.md, "Partners", "The step-off"): 0 on the
/// ground, else `rand() % (floor + 1)`.
pub fn step_off_floor(floor: u8, rng: &mut impl Dice) -> u8 {
    match floor {
        0 => 0,
        f => u8::try_from(rng.below(u32::from(f) + 1)).unwrap_or(f),
    }
}

/// Whether a townsperson that follows its partner is in danger (`0x4EF356`–`0x4EF455`): the
/// nearest of the hero's hostiles as its last look found it (`hero_nearest`, none where it found
/// none) below 300 from the hero, or its partner fighting (`partner_fights`).
pub fn in_danger(hero_nearest: Option<f32>, partner_fights: bool) -> bool {
    hero_nearest.is_some_and(|d| d < DANGER_NEAR_HERO) || partner_fights
}

/// Whether a townsperson that walks after its partner `d` from it forgets it as it goes, at 1,380
/// or more (`0x4EF933`): so only the hero, a partner that [`follow`] does not forget beyond 900.
pub fn forgets_on_its_way(d: f32) -> bool {
    d >= FORGETS_FROM
}

/// Whether a townsperson walking at `here` after its partner at `partner` is re-aimed at the
/// partner's place, to stop within [`FOLLOWER_STOPS`] of it (`0x4F4C57`–`0x4F4F60`): the partner
/// farther than 270, the distance rounded to the nearest (`0x5370B0`, `0x4F4F09`), and a `player`
/// partner not while the hero's nearest hostile, at `nearest`, lies below 300
/// ([`escort_reaimed`]).
pub fn partner_reaimed(here: Spot, partner: Spot, player: bool, nearest: Option<f32>) -> bool {
    (partner - here).length().round() > HEADS_AGAIN && (!player || escort_reaimed(nearest))
}

/// Where a creature steps off to from its partner at `partner` (`0x4EF565`–`0x4EF6AD`): the first
/// of 10 points 220 from it that it `reaches`, each at an angle of `rand() % 361` whole radians,
/// its coordinates truncated toward 0 (`0x84A1F4`).
pub fn steps_off(
    partner: Spot,
    rng: &mut impl Dice,
    mut reaches: impl FnMut(Spot) -> bool,
) -> Option<Spot> {
    (0..STEP_OFF_TRIES)
        .map(|_| {
            let angle = f32::from(u16::try_from(rng.below(STEP_OFF_ANGLES)).unwrap_or(0));
            let (sin, cos) = angle.sin_cos();
            Spot::new(
                (partner.x + STEPS_OFF * cos).trunc(),
                (partner.y + STEPS_OFF * sin).trunc(),
            )
        })
        .find(|&to| reaches(to))
}
