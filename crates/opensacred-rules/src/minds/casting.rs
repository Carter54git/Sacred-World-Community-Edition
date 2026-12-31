//! Casters' spell and art decisions, group sight, and special-attack marks.

use super::*;

impl Mind {
    /// Whether a special's order is given, the step's counter `+0x12B` at [`ORDER_GIVEN`], which
    /// a mirror's tick reaches from a walk into the band too.
    pub(super) fn cast_ordered(&self) -> bool {
        self.mirrors == ORDER_GIVEN
    }

    /// A caster's walk into its band ([`Pursues::KeepsBand`]) to `to`, its order counted in the
    /// step's counter `+0x12B` (`0x4E1CAC`, `0x4E1D6E`).
    pub(super) fn walks_into_band(&mut self, to: Spot) -> Pursues {
        self.banding = true;
        self.mirrors = BAND_WALKED;
        Pursues::KeepsBand(to)
    }

    /// A caster takes its melee up again from its start after its cast (the sub-state 0, which
    /// clears `+0x128` to `+0x12B`, `0x4E070F`–`0x4E0726`; #1852), the step's counters too.
    pub fn cast_ends(&mut self) {
        self.deciding = true;
        self.stands = 0;
        self.banding = false;
        self.band_waits = 0;
        self.comes = 0;
        self.mirrors = 0;
    }

    /// What its last decision asks of its group's list, taken once ([`Call`]).
    pub fn takes_call(&mut self) -> Option<Call> {
        self.call.take()
    }

    /// Whether it takes the hero for its target now, as its cast ends or at once where its
    /// decision dropped the cast's order (Anducar's guard's `+0x110`, `0x4DB0B4`–`0x4DB10C`,
    /// `0x51D041`–`0x51D076`); taken once.
    pub fn turns_to_hero(&mut self) -> bool {
        std::mem::take(&mut self.hero_after_cast)
    }

    /// Its mark set to 0 (`+0x25F`), by Anducar's guard's third roll (`0x4DB1AB`–`0x4DB24C`) or by
    /// the spell that its record gives it (`0x483D01`, `0x47F08A`): it runs no specials from then
    /// on but a boss's or a champion's keep-back, until its type is set again (docs/re/ai.md, "The
    /// other marks", "The creatures' spells").
    pub fn unmark(&mut self) {
        self.phase = Some(0);
    }

    /// Stopped as the player's hero falls knocked down, as each of the hero's near hostiles is
    /// (`0x54E6D0(1, 0)` on each of `0xAD3CE0`, `0x56E366`–`0x56E8CC`; docs/re/fight.md, "A
    /// knock-down"): it leaves its fight and stands, the AI's state 0, until its timer or the
    /// hero's look has it decide again.
    pub fn hero_falls(&mut self) {
        self.leaves_fight();
    }

    /// Its weapon art refused by the launch test (`0x4FE81A`, `0x54E6D0(1, 0)`; docs/re/fight.md,
    /// "Across a building's levels"): it stops and leaves its fight, dormant, until a look or its
    /// timer wakes it and its idle handler takes its target up again by that handler's tests.
    pub fn art_refused(&mut self) {
        self.leaves_fight();
    }

    /// Moved by its blink's teleport, which sets its AI's state, its sub-state, its action and
    /// the action's sub-state 0 (`sdk_ENGINE_TP` `0x54D9D0`; docs/re/ai.md, "The dispatch and
    /// the common ground"): it leaves its fight, dormant, until a look or its timer wakes it and
    /// its idle handler takes its target up again by that handler's tests.
    pub fn teleported(&mut self) {
        self.leaves_fight();
    }

    /// Moved by a minimummy's blink ([`Pursues::BlinksTo`]): its deadline [`casts::MUMMY_DEADLINE`]
    /// on from the whole seconds of `now`, the real clock's; a blink that the teleport refuses
    /// leaves it (`0x4D907D`–`0x4D9374`).
    pub fn mummy_blinked(&mut self, now: f64) {
        self.cast_deadline = now.floor() + casts::MUMMY_DEADLINE;
    }

    /// Moved by the dryad druid's blink ([`Pursues::DruidBlinks`]): its deadline the whole seconds
    /// of `now`, the real clock's, and [`casts::DRUID_DEADLINE`]; a blink that the teleport
    /// refuses leaves it (`0x4D6760`).
    pub fn druid_blinked(&mut self, now: f64) {
        self.cast_deadline = now.floor() + casts::DRUID_DEADLINE;
    }

    /// Its cast refused at its start (`0x51D23E`, the action 4's sub-state 5 at `0x51D6C9`, the
    /// action 0 and the AI's state 0 at `0x51D705`–`0x51D713`; docs/re/ai.md, "The creatures'
    /// spells"): it stops and leaves its fight awake, so that its next thought takes its target
    /// up again by the idle handler's tests ([`Self::think`]).
    pub fn cast_refused(&mut self) {
        self.leaves_fight();
        self.awake = true;
    }

    /// What a caster of the mark 1 does at a decision of its melee (`0x4D51ED`; #1852,
    /// [`crate::casts`]), before it fights hand to hand ([`Self::pursue`]): none for a type of no
    /// cast, out of the fight, at range, striking or coming on to its target (the melee's
    /// sub-state 1, which runs no specials); it decides standing or on a run of its own. Walking
    /// into its band, it decides nothing until it stands. It stands facing its target for
    /// [`casts::STANDS`] decisions after each, which a cast's end clears ([`Self::cast_ends`]); it
    /// casts the stone at the hero from 400 to 1,500
    /// ([`casts::holds`]); else, on its casting path ([`casts::casting`]), it keeps its band
    /// ([`casts::leaves_band`]), casts its type's spell by a roll with a straight way (`clear`)
    /// once its deadline has passed ([`casts::casts`], the deadline renewed), or else, in one case
    /// of three with the deadline passed and standing, runs to a point 280 about its target at a
    /// whole degree, else stands facing it. Off its path, none: it fights hand to hand.
    /// A dragon (`0x4D5B95`, #1853) casts its meteors farther than its reach and 500 from its
    /// target in one decision of two ([`casts::dragon_casts`]). A big
    /// demon casts its eye lasers or its fire as it comes on ([`casts::big_demon_approaches`]) or
    /// standing ([`casts::big_demon_casts`]), and without a straight way fights hand to hand; none
    /// of the three keeps a deadline.
    /// A magician of the mark 8 (`0x4D5F33`, #1854) decides at every tick: the plant cage at the
    /// hero from 400 to 1,500 ([`casts::cages`]); its band ([`casts::mage_leaves_band`],
    /// [`casts::band_walks`]); its cast by a roll with a way and its deadline passed, or else by a
    /// second where its target fights it ([`casts::mage_casts`]), the spell its type's
    /// ([`casts::mage_spell`]); else it stays facing its target ([`casts::mage_stays`]) or,
    /// standing, runs about it; the god and Anducar's copy fight hand to hand after some of their
    /// turns ([`casts::mage_turns`]).
    /// A caster of a mark of its own decides by its mark ([`casts::own_mark`], #1855), a boss of
    /// [`casts::GENERIC_BOSS`] by [`casts::GENERIC_MARK`], given it at each call (#4428). The spiders
    /// 75 and 55 and the crab queen make their own as they come on, and a dragon breathes its fire
    /// so ([`casts::coming_on`], [`casts::approaches`]). Before any standing decision a boss or a
    /// champion of a mark of [`casts::KEEPS_BACK`], of a type of no cast too, may keep back
    /// (#2563). A shot or a spit of the mark 4 at a decision is none where the creature takes its
    /// place about the hero instead ([`Self::placed`]).
    /// A special's answer that keeps its sub-state leaves [`Self::deciding`] as it was, so that a
    /// decision of the sub-state 0 refuses an event `0x100` ([`Self::sent_at`]) until a decision
    /// writes another sub-state (docs/re/fight.md, "The stand under the special mode";
    /// docs/re/ai.md, "Foes among the creatures").
    pub fn cast(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let decided = self.decide_cast(sight, cast, clear, rng);
        match decided {
            Some(
                Pursues::Casts { .. }
                | Pursues::Aids { .. }
                | Pursues::HoldsTurned { .. }
                | Pursues::MakesArt { .. }
                | Pursues::Leaps(_)
                | Pursues::ThrowsDaggers { .. }
                | Pursues::KeepsBand(_)
                | Pursues::Hops { .. }
                | Pursues::Flees(_)
                | Pursues::Strikes(_)
                | Pursues::GivesUp
                | Pursues::Idles,
            ) => self.deciding = false,
            Some(Pursues::Refused) => self.deciding = true,
            _ => {}
        }
        decided
    }

    fn decide_cast(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        self.stood = false;
        let mark_1 = casts::mark_1(self.creature);
        let dragon = casts::dragon(self.creature);
        let demon = casts::big_demon(self.creature);
        let mage = casts::mark_8(self.creature);
        // The specials give 701 and a boss of 137 its mark again at each call, but to the heroes'
        // class (`0x4D4E88`–`0x4D4EBB`), so that the boss makes 701's special too.
        let generic = self.creature == casts::GENERIC_ARTIST
            || (self.creature == casts::GENERIC_BOSS && sight.boss);
        if generic && self.class != HEROES_CLASS {
            self.phase = Some(casts::GENERIC_MARK);
        }
        let own = casts::own_mark(self.creature).or_else(|| {
            (self.mark() == casts::GENERIC_MARK).then_some(casts::OwnMark::GenericArts)
        });
        let shot = casts::coming_on(self.creature);
        // A mark set to 0 takes the default, the keep-back aside (`0x4D51D8`–`0x4D51E0`).
        let caster = self.phase != Some(0)
            && (mark_1.is_some() || dragon || demon || mage || own.is_some() || shot.is_some());
        // Its casts, shots and spits as it comes on and at its decisions ask its own mark word of
        // 4, whatever its type (`0x4E1F5C`, `0x4D5B95`).
        let mark_4 = self.mark() == casts::MARK_4;
        let shot = shot.filter(|_| mark_4);
        let goblin = self.mark() == casts::GOBLINS_MARK;
        // A boss or a champion that casts nothing may keep back ([`Self::keeps_back`], #2563).
        if !caster && !goblin && !cast.elite {
            return None;
        }
        // The ranged state calls the specials of the marks that cast nothing, a dryad's
        // (`0x4DC465`, #2566).
        let ranged = self.ranged && own != Some(casts::OwnMark::Dryad);
        if !self.fighting || ranged || sight.striking {
            return None;
        }
        let d = (sight.hero - sight.here).length().round();
        // A big demon casts as it comes on too (`0x4E1F73`), the spider shoots so alone, and a
        // dragon breathes its fire so.
        let comes_on = sight.walk.is_some_and(|walk| walk.comes_on);
        if demon && mark_4 && comes_on {
            let roll = rng.below(101);
            let spell = casts::big_demon_approaches(d, roll, rng.below(5))?;
            // Its order sets the step's counters as a special's (`0x4E1FD2`, `0x4E203C`).
            self.comes = 0;
            self.mirrors = ORDER_GIVEN;
            return Some(Pursues::Casts { spell, variant: 0 });
        }
        if let Some(spell) = shot {
            if comes_on && casts::approaches(d, rng.below(101)) {
                return Some(Pursues::Casts { spell, variant: 0 });
            }
            // The medium spider shoots at each decision of its melee where it has no group, else
            // in one of three; in a group, missing the roll turns its mark from 4 to `0x400` and
            // fights hand to hand (`0x4D4E50`'s mark 4, its branch `0x4D5BD9`; docs/re/ai.md,
            // "Its melee is its shot").
            if !comes_on && self.creature == crate::undead::MEDIUM_SPIDER {
                if self.group.is_none() || rng.below(3) == casts::SPIDER_SHOOTS_ON {
                    return (!self.placed(sight)).then_some(Pursues::Casts { spell, variant: 0 });
                }
                self.phase = Some(casts::GOBLINS_MARK);
                return None;
            }
            // The giant spider and the crab queen spit at each decision of their melee by a roll
            // `rand() % 3` of 2 whatever the distance, else within their special's band as a dragon
            // breathes, and fight hand to hand otherwise (`0x4D5BB6`, `0x4D5C23`; docs/re/ai.md,
            // "The giant spider's and the crab queen's spit at their decisions", #3706).
            if !comes_on && casts::spits_at_decisions(self.creature) {
                let reach = reach_f32(self.size(), sight.hero_size);
                let special = rng.below(3) == casts::SPIT_ON
                    || (casts::in_special_band(d, reach)
                        && casts::mark_4_special(rng.below(3), cast.ranged_target));
                return (special && !self.placed(sight))
                    .then_some(Pursues::Casts { spell, variant: 0 });
            }
            if !dragon && self.creature != casts::FIRE_GHOUL {
                return None;
            }
        }
        // Its band's walk (the sub-state 1) it ends before it decides again, and it stands out
        // the band's sub-states that ordered no walk ([`Self::keeps_mages_band`]).
        self.banding &= sight.walk.is_some();
        if self.banding {
            return Some(Pursues::Faces);
        }
        if self.band_waits > 0 {
            self.band_waits -= 1;
            return Some(Pursues::Faces);
        }
        if sight.walk.is_some_and(|walk| walk.comes_on) {
            return None;
        }
        // The count runs whatever the sub-state of the decision that set it (docs/decisions/ai.md,
        // "The specials' walks run their counts whatever the sub-state").
        if self.stands > 0 {
            // A magician of the mark 8 whose target fights it ends its stand at once
            // (`0x4E0A73`–`0x4E0AC6`).
            if mage && sight.targeted {
                self.stands = 0;
                return Some(self.stand_ends(sight, cast, rng));
            }
            self.stands -= 1;
            // It answers before the decision flips the dodge's bit (`0x4E4C72`), the sub-state 6
            // kept for the decision after the stand ([`Self::decides_special`]).
            self.stood = true;
            return Some(Pursues::Faces);
        }
        if let Some(decided) = self.keeps_back(sight, cast, rng) {
            return decided;
        }
        // A goblin of the mark `0x400` runs round the second other member of its group that
        // strikes, at a random angle, else fights hand to hand (`0x4DB4B7`–`0x4DB65A`, #4666); a
        // medium spider reaching this case turns its mark back to 4 at a member not striking or
        // without a group (`0x4DB55C`, `0x4DB65F`).
        if goblin {
            if self.creature == crate::undead::MEDIUM_SPIDER
                && (self.group.is_none() || cast.group_non_striker)
            {
                self.phase = Some(casts::MARK_4);
            }
            let (at, size) = cast.striker?;
            let round = (casts::GOBLINS_ROUND * reach_f32(self.size(), size)).floor();
            let degrees = f32::from(u16::try_from(rng.below(361)).unwrap_or(0)).to_radians();
            self.stands = casts::GOBLINS_STANDS;
            return Some(Pursues::Strolls(
                at + Spot::new(degrees.cos(), degrees.sin()) * round,
                true,
            ));
        }
        if !caster {
            return None;
        }
        let (here, target) = (sight.here, sight.hero);
        if mage {
            return self.mage_casts(sight, cast, clear, rng);
        }
        if let Some(own) = own {
            return self.own_casts(own, sight, cast, clear, rng);
        }
        if demon {
            let roll = rng.below(3);
            let way = clear();
            let spell = casts::big_demon_casts(roll, way, rng.below(3))?;
            return Some(Pursues::Casts { spell, variant: 0 });
        }
        // A dragon's and the fire ghoul's special standing off its target, its breath or its
        // fireball (`0x4D5C8F`…`0x4D5CC7`, #3263).
        if let Some(spell) = shot.filter(|_| dragon || self.creature == casts::FIRE_GHOUL) {
            let reach = reach_f32(self.size(), sight.hero_size);
            if casts::in_special_band(d, reach) {
                let special = casts::mark_4_special(rng.below(3), cast.ranged_target);
                return (special && !self.placed(sight))
                    .then_some(Pursues::Casts { spell, variant: 0 });
            }
        }
        if dragon {
            let reach = reach_f32(self.size(), sight.hero_size);
            if !casts::dragon_casts(d, reach, rng.below(2)) {
                return None;
            }
            return Some(Pursues::Casts {
                spell: casts::METEORS,
                variant: 0,
            });
        }
        let (spell, variant) = mark_1?;
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let renew = |mind: &mut Self, rng: &mut dyn FnMut(u32) -> u32| {
            let roll = rng(3);
            mind.cast_deadline = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
        };
        // The stone at the hero, the only target it holds.
        if cast.at_hero {
            let roll = rng.below(4 + cast.hostiles);
            if casts::holds(
                d,
                (roll, cast.hostiles),
                (self.level, cast.target_level),
                (cast.held, clear()),
            ) {
                renew(self, &mut |n| rng.below(n));
                return Some(hold(casts::STONE, cast.uncaged, rng));
            }
        }
        if !casts::casting(cast.crowded, cast.nearest, rng.below(3)) {
            return None;
        }
        self.stands = casts::STANDS;
        self.comes = self.comes.saturating_add(1);
        if casts::leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
            let to = target + (here - target).unit() * casts::BAND_POINT;
            return Some(self.walks_into_band(to));
        }
        if casts::casts(rng.below(3), clear(), passed) {
            self.mirrors = ORDER_GIVEN;
            renew(self, &mut |n| rng.below(n));
            return Some(Pursues::Casts { spell, variant });
        }
        if rng.below(3) == 2 && sight.walk.is_none() && passed {
            renew(self, &mut |n| rng.below(n));
            return Some(self.runs_about(target, rng));
        }
        Some(Pursues::Faces)
    }

    /// The run of a caster of the mark 1 to a point [`casts::STROLL`] about its target at
    /// `target`, at a whole degree of a roll, at a walk whatever its type (the gait 1,
    /// `0x4D58B4`, `0x4D58DB`).
    fn runs_about(&self, target: Spot, rng: &mut impl Dice) -> Pursues {
        Self::runs(target, (casts::STROLL, false), rng)
    }

    /// A walk to a point `radius` about `target` at a whole degree of a roll, at a run where
    /// `runs`.
    fn runs(target: Spot, (radius, runs): (f32, bool), rng: &mut impl Dice) -> Pursues {
        Pursues::Strolls(Self::about_target(target, radius, rng), runs)
    }

    /// Whether the mark 8's run goes at a run, its gait `2 − 0x426A80(type)`: a walk for a type of
    /// the class 5 (`0x4D6C00`–`0x4D6C12`); the demon prince's run and the ice druid's stroll join
    /// its tail.
    fn tail_runs(&self) -> bool {
        self.class != 5
    }

    /// A point `radius` about `target` at a whole degree of a roll.
    fn about_target(target: Spot, radius: f32, rng: &mut impl Dice) -> Spot {
        let degrees = f32::from(u16::try_from(rng.below(360)).unwrap_or(0));
        let angle = degrees.to_radians();
        target + Spot::new(angle.cos(), angle.sin()) * radius
    }

    /// A decision of a caster of a mark of its own (`0x4D4E50`, #1855; [`Self::cast`]): none
    /// where it fights hand to hand.
    fn own_casts(
        &mut self,
        own: casts::OwnMark,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        use casts::OwnMark;
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let reach = reach_f32(self.size(), sight.hero_size);
        match own {
            // While another hornet of its mark is in the hero's list, it flanks the hero, at once
            // where one strikes, else by a roll of three for each (`0x4D89F2`).
            OwnMark::Hornet => {
                let (others, strikes) = cast.hornets;
                if !(strikes || (0..others).any(|_| rng.below(3) == 0)) {
                    return None;
                }
                return Some(Pursues::Strolls(flank(here, target, cast.id), true));
            }
            // It keeps its walk while its rounded distance to its way's next point is 100 or more;
            // else, while another hornet lives in the hero's list, it circles the hero
            // (`0x4DAB44`). Either deciding again at its next tick, its count set under no mode
            // (`0x4DABBC`, `0x4DAD36`; docs/decisions/ai.md, "The specials' walks run their counts
            // whatever the sub-state").
            OwnMark::Queen => {
                if sight
                    .walk
                    .is_some_and(|walk| (walk.next - here).length().round() >= casts::QUEEN_KEEPS)
                {
                    return Some(Pursues::Faces);
                }
                if !cast.hornet_lives {
                    return None;
                }
                return Some(Pursues::Strolls(circle(here, target, cast.id), true));
            }
            // Within its reach and 30, in one decision of three, the Dark Elf's `Attacke` or
            // `Hardhit` by a coin (`0x4D8133`).
            OwnMark::IceChampion => {
                if d > reach + casts::SPECIAL_ARTS_REACH || rng.below(3) != 0 {
                    return None;
                }
                let art = if rng.below(2) == 0 {
                    casts::DARK_ELFS_ATTACKE
                } else {
                    casts::DARK_ELFS_HARDHIT
                };
                return Some(self.ordered_art(art));
            }
            // By their rolls: the hell golems the Gladiator's `Attacke` (`0x4DAA8A`), the
            // queens the Dark Elf's (`0x4DA90D`).
            OwnMark::HellGolem | OwnMark::ArtQueen => {
                let (b, art) = if own == OwnMark::HellGolem {
                    (casts::GOLEMS_B, casts::GLADIATORS_ATTACKE)
                } else {
                    (casts::QUEENS_B, casts::DARK_ELFS_ATTACKE)
                };
                if !casts::special_passes(b, cast.difficulty, rng.below(100) + 1) {
                    return None;
                }
                return Some(self.ordered_art(art));
            }
            // A Fetzer chooses its phase once (`0x4D9A62`): `0x217` where no other Fetzer
            // fights the hero; where one does and its own target fights it, `0x21B` in one case of
            // three, else `0x217`, standing this decision and deciding anew at the next, its count
            // of 1 reaching no stand (`0x4D9B4B`, `0x4D9C0B`); where its own target fights another,
            // it stops, out of its fight, and takes the idle action, its mark kept (`0x4D9C19`,
            // `0x4D9C20`). Then the Dark Elf's `Attacke` by its phase's roll (`0x4DA90D`,
            // `0x4DA9EC`).
            OwnMark::Fetzer => {
                let b = match self.mark() {
                    casts::FETZER_CHOOSES => {
                        if !cast.fetzer {
                            self.phase = Some(casts::FETZER_PHASE);
                        } else if sight.targeted {
                            self.fetzer_struck(rng.below(3));
                        } else {
                            self.stops();
                            self.idle_asked = true;
                            return Some(Pursues::Idles);
                        }
                        return Some(Pursues::Faces);
                    }
                    casts::FETZER_FAST => casts::FETZERS_FAST_B,
                    _ if self.creature == 344 => casts::FETZER_344_B,
                    _ => casts::QUEENS_B,
                };
                if !casts::special_passes(b, cast.difficulty, rng.below(100) + 1) {
                    return None;
                }
                return Some(self.ordered_art(casts::DARK_ELFS_ATTACKE));
            }
            // By its roll, its deadline neither too far ahead nor running, with a straight line
            // to the hero, it stares by its strength; too weak, by a coin it fails, its deadline
            // renewed and standing, or fights in melee (`0x4D9C2F`).
            OwnMark::BrainFooter => {
                if !casts::special_passes(casts::STARE_B, cast.difficulty, rng.below(100) + 1)
                    || self.cast_deadline > cast.now + casts::STARE_AHEAD
                    || !clear()
                    || !casts::deadline_passed(self.cast_deadline, cast.now)
                {
                    return None;
                }
                let next = match cast.stare {
                    Some(strength) => Pursues::Stares { strength },
                    None if rng.below(2) == 0 => Pursues::Faces,
                    None => return None,
                };
                // Its deadline renewed as the casters' (`0x4D4670(1)`); its count stored under no
                // special mode (`0x4DA3B5`), it decides again at its next tick.
                let roll = rng.below(3);
                self.cast_deadline = cast.now.floor()
                    + f64::from(casts::deadline(self.level, cast.elite, cast.hostiles, roll));
                return Some(next);
            }
            // A minimummy walks on; a boss or Tuktuk blinks from near, by a coin once its
            // deadline passes (Tuktuk whatever it) takes a dagger into its empty hand or throws
            // the one it holds, else runs about the hero; a plain one runs round the hero once two
            // of its group strike, else makes the Gladiator's `Attacke` by its roll
            // (`0x4D8C4F`, `0x4D93C1`).
            OwnMark::Minimummy => {
                if sight.walk.is_some() {
                    return Some(Pursues::Faces);
                }
                let about = |rng: &mut dyn FnMut() -> u32, distance: f32| {
                    let degrees = f32::from(u16::try_from(rng()).unwrap_or(0)).to_radians();
                    target + Spot::new(degrees.cos(), degrees.sin()) * distance
                };
                if cast.elite || self.creature == casts::TUKTUK {
                    // Its deadline goes on only where the blink moves it ([`Self::mummy_blinked`]).
                    if d < (casts::MUMMY_NEAR * reach).floor() {
                        let to = about(&mut || rng.below(361), casts::MUMMY_FAR * reach);
                        return Some(Pursues::BlinksTo(to));
                    }
                    if (casts::deadline_passed(self.cast_deadline, cast.now)
                        || self.creature == casts::TUKTUK)
                        && rng.below(2) == 0
                    {
                        self.cast_deadline = cast.now.floor() + casts::MUMMY_DEADLINE;
                        if !cast.armed {
                            return Some(Pursues::TakesDagger);
                        }
                        // The art's order, its volley's count (`+0x2B3`).
                        self.ordered_art(casts::HURLED_BLADES);
                        return Some(Pursues::ThrowsDaggers {
                            more: casts::daggers_more(rng),
                        });
                    }
                    self.deciding = false;
                    self.stands = casts::MUMMY_STANDS;
                    let to = about(&mut || rng.below(361), casts::MUMMY_FAR * reach);
                    return Some(Pursues::Strolls(to, true));
                }
                if let Some(size) = cast.group_strike {
                    let round = (casts::MUMMY_NEAR * reach_f32(self.size(), size)).floor();
                    self.stands = casts::MUMMY_STANDS;
                    let to = about(&mut || rng.below(361), round);
                    return Some(Pursues::Strolls(to, true));
                }
                if !casts::special_passes(casts::MUMMIES_B, cast.difficulty, rng.below(100) + 1) {
                    return None;
                }
                self.cast_deadline = cast.now.floor() + casts::MUMMY_DEADLINE;
                return Some(self.ordered_art(casts::GLADIATORS_ATTACKE));
            }
            // A dryad of `0x20E` near its target, in one decision of three, leaps to the point
            // that its search found; far, in one of six, orders an art ([`dryads_far_art`]).
            // Of `0x210` far, it takes its bow where it has no ranged weapon; near, it is of
            // `0x20E` again (`0x4D8657`, `0x4D8980`).
            OwnMark::Dryad => {
                let reaches = d.floor() < 2.0 * reach.floor();
                if self.mark() == casts::DRYAD_LANDED {
                    if !reaches {
                        return (!self.ranged).then(|| self.takes_a_bow(rng));
                    }
                    self.phase = None;
                    return None;
                }
                if reaches {
                    if rng.below(casts::DRYADS_LEAP_ONE_IN) != 0 {
                        return None;
                    }
                    let to = cast.leap?;
                    // Its leap's end takes its melee up from its start, which clears the count its
                    // order stores (`0x4D896F`), as an ordered art's ([`Self::ordered_art`]).
                    self.cast_ends();
                    return Some(Pursues::Leaps(to));
                }
                // One with a bow orders it at its decision at range, before the band's test
                // ([`Self::at_range`]).
                if self.ranged {
                    return None;
                }
                return dryads_far_art(rng).map(|art| self.ordered_art(art));
            }
            // A lich or an animated conjurer, by a roll of three of 1 and its deadline below the
            // clock, throws its trap, its deadline renewed as the casters' (`0x4D4670(1)`), its
            // melee taken up again from its start at the cast's end ([`Self::cast_ends`]); else it
            // fights in melee (`0x4DB689`…`0x4DB7B1`, #2731). The trap is a pseudo-spell of its
            // casts, aimed at its own target (docs/decisions/fight.md, "The dark elves' and 701's
            // arts at their own target").
            OwnMark::Trapper => {
                if rng.below(3) != 1 || !casts::deadline_passed(self.cast_deadline, cast.now) {
                    return None;
                }
                let roll = rng.below(3);
                self.cast_deadline = cast.now.floor()
                    + f64::from(casts::deadline(self.level, cast.elite, cast.hostiles, roll));
                self.mirrors = ORDER_GIVEN;
                return Some(Pursues::Casts {
                    spell: casts::trap_of(self.creature),
                    variant: 0,
                });
            }
            // Within its reach and 30 of its target, in one decision of three with its deadline
            // passed, a dark elf or the elf magician orders the Dark Elf's kick or `Attacke`, or
            // throws a trap as a lich throws it, its deadline renewed as the casters'
            // (`0x4D4670(1)`), the art's end taking its melee up again from its start
            // (`0x4D7FBA`). Neither its order nor 701's below gives the flyer's bit.
            // Both aim the art at the creature's own target, not at the local hero
            // (docs/decisions/fight.md, "The dark elves' and 701's arts at their own target").
            OwnMark::DarkElves => {
                if d > reach + casts::SPECIAL_ARTS_REACH
                    || rng.below(3) != 0
                    || !casts::deadline_passed(self.cast_deadline, cast.now)
                {
                    return None;
                }
                let first = rng.below(3);
                let then = rng.below(if first != 0 { 2 } else { 3 });
                let art = casts::dark_elves_art(first, then);
                let roll = rng.below(3);
                self.cast_deadline = cast.now.floor()
                    + f64::from(casts::deadline(self.level, cast.elite, cast.hostiles, roll));
                if casts::throws_trap(art) {
                    self.mirrors = ORDER_GIVEN;
                    return Some(Pursues::Casts {
                        spell: art,
                        variant: 0,
                    });
                }
                return Some(self.ordered_art(art));
            }
            // Within its reach and 30 of its target, by a coin of 1, the type 701 orders the
            // generic `Hardhit` or `Attacke` by a second, with no deadline (`0x4D78E7`).
            OwnMark::GenericArts => {
                if d > reach + casts::SPECIAL_ARTS_REACH || rng.below(2) != 1 {
                    return None;
                }
                let art = casts::generic_art(self.creature, rng.below(2));
                return Some(self.ordered_art(art));
            }
            // Within twice the reach of the two the spider leaps at its target; farther, the
            // melee decides (`0x4D7660`–`0x4D78E2`).
            OwnMark::Spider => {
                if d > casts::SPIDER_LEAPS_WITHIN * reach {
                    return None;
                }
                let (velocity, spin) = casts::spider_leap(here, target, rng);
                return Some(Pursues::Hops { velocity, spin });
            }
            // It walks on or stands in one decision of three, leaves its fight where it has no
            // straight line to the hero, and within twice its reach hides by a coin or while the
            // hero attacks it (`0x4D9789`), its melee deciding at once where it finds nowhere to
            // hide ([`Pursues::Hides`]). Each decides again at its next tick, its count set under
            // no mode (`0x4D9A40`, `0x4D9A54`; docs/decisions/ai.md, "The specials' walks run their
            // counts whatever the sub-state").
            OwnMark::Larva => {
                if sight.walk.is_some() || rng.below(3) == 0 {
                    return (!self.placed(sight)).then_some(Pursues::Stays);
                }
                // Without a straight way to the hero it stops, out of its fight until its idle
                // handler takes it up again (`0x54E6D0(1, 0)`, `0x4D9A4F`).
                if !clear() {
                    self.leaves_fight();
                    return Some(Pursues::GivesUp);
                }
                if d >= 2.0 * reach {
                    return None;
                }
                if rng.below(2) == 1 || sight.targeted {
                    return Some(Pursues::Hides {
                        from: rng.below(360),
                    });
                }
                return None;
            }
            _ => {}
        }
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let casts = |spell: u16| Some(Pursues::Casts { spell, variant: 0 });
        let renew = |mind: &mut Self, roll: u32| {
            mind.cast_deadline = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
        };
        if own == OwnMark::AnducarsGuard {
            return self.anducars_guard(sight, cast, clear, rng);
        }
        // The plant cage of the mark 8 (Anducar's guard's fire on the same path, below).
        if matches!(own, OwnMark::IceDruid | OwnMark::PrincesGuard) && cast.at_hero {
            let roll = rng.below(4 + cast.hostiles);
            if casts::cages(
                self.creature,
                d,
                (roll, cast.hostiles),
                (self.level, cast.target_level),
                (cast.held, clear()),
            ) {
                renew(self, rng.below(3));
                return Some(hold(casts::CAGE, cast.uncaged, rng));
            }
        }
        match own {
            // Decided above.
            OwnMark::Hornet
            | OwnMark::Queen
            | OwnMark::Larva
            | OwnMark::IceChampion
            | OwnMark::HellGolem
            | OwnMark::ArtQueen
            | OwnMark::Fetzer
            | OwnMark::BrainFooter
            | OwnMark::Minimummy
            | OwnMark::Dryad
            | OwnMark::Trapper
            | OwnMark::DarkElves
            | OwnMark::GenericArts
            | OwnMark::Spider
            | OwnMark::AnducarsGuard => None,
            // A flower spits, leaps or stands beyond its melee, and fights in it (#2226).
            OwnMark::Flower => {
                if casts::flower_melee(d, reach) {
                    return None;
                }
                match casts::flower(d, rng.below(7)) {
                    casts::Flower::Spits => casts(casts::SPIT),
                    casts::Flower::Leaps => casts(casts::FLOWER_LEAP),
                    casts::Flower::Melee | casts::Flower::Stands => Some(Pursues::Faces),
                }
            }
            // Each decision stores its count with the special mode (`0x4D71BF`), so that it
            // stands after its band's walk or its turn, a blink that moves it standing nothing;
            // its splinters' end clears it ([`Self::cast_ends`]; docs/decisions/ai.md, "The
            // specials' walks run their counts whatever the sub-state").
            OwnMark::Blinker => {
                self.stands = casts::BLINKER_STANDS;
                self.comes = self.comes.saturating_add(1);
                let unslowed = casts::unslowed(sight.time);
                if d > casts::BLINKER_FAR && self.comes < casts::BAND_MOVES && unslowed {
                    if sight.walk.is_some() {
                        self.deciding = false;
                        return Some(Pursues::Faces);
                    }
                    if casts::band_walks(d, self.creature) {
                        return Some(
                            self.walks_into_band(
                                target + (here - target).unit() * casts::BAND_POINT,
                            ),
                        );
                    }
                }
                if d < casts::BLINKER_NEAR && unslowed {
                    return Some(Pursues::Blinks);
                }
                if rng.below(2) == 1 {
                    return casts(casts::SPLINTERS);
                }
                Some(Pursues::Faces)
            }
            OwnMark::IceElf => {
                let roll = rng.below(3);
                let spell = casts::ice_elf_casts(d, reach, (roll, rng.below(9)), passed)?;
                renew(self, rng.below(3));
                casts(spell)
            }
            // Its band as a magician's; then nearer than five times its reach, by a roll of 1 in
            // 3, its order of itself, the blades of light about itself or the Seraphim's art at
            // the hero, after which its melee starts anew; else a stroll about its target, after
            // whose start it stands 3 decisions, at the mark 8's run's gait by its tail
            // (`0x4D7C31`–`0x4D7E55`, #2899).
            OwnMark::IceDruid => {
                self.comes = self.comes.saturating_add(1);
                if let Some(band) = self.keeps_mages_band(sight) {
                    return Some(band);
                }
                if !casts::ice_druid_orders(d, reach, || rng.below(3)) {
                    self.deciding = false;
                    self.stands = casts::ICE_DRUID_STROLL_STANDS;
                    return Some(Self::runs(target, (casts::STROLL, self.tail_runs()), rng));
                }
                let blades = rng.below(3);
                match casts::ice_druid_order(blades, || rng.below(6)) {
                    casts::DruidOrder::Blades => {
                        self.mirrors = ORDER_GIVEN;
                        casts(casts::BLADES)
                    }
                    casts::DruidOrder::Art(art) => Some(self.ordered_art(art)),
                }
            }
            OwnMark::GodsChild => {
                let roll = rng.below(3);
                casts::gods_child_casts(d, reach, (roll, rng.below(4))).and_then(casts)
            }
            OwnMark::Prince => self.prince(sight, cast, rng),
            OwnMark::PrincesGuard => self.princes_guard(sight, cast),
        }
    }

    /// The demon prince's decision (`0x4D8385`–`0x4D8656`): in a group it calls its members
    /// ([`Call::Members`]); beyond its reach and 30 it casts its fan of flames by a coin, else
    /// stands where it counted a member near ([`GroupSight::near`]) and fights hand to hand where
    /// none; within them it fights hand to hand where none, and else runs about its target, to
    /// stand [`casts::PRINCE_RUN_STANDS`] decisions (docs/decisions/ai.md, "The demon prince's run
    /// stands its count"). Its mode is 0 at each decision, so that its answer 0 is the plain
    /// melee's.
    fn prince(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let reach = reach_f32(self.size(), sight.hero_size);
        if self.group.is_some() {
            self.call = Some(Call::Members);
        }
        let counted = cast.group.near > 0;
        if casts::prince_far(d, reach) {
            if rng.below(2) == 0 {
                return Some(Pursues::Casts {
                    spell: casts::FAN_OF_FLAMES,
                    variant: 0,
                });
            }
            return (counted && !self.placed(sight)).then_some(Pursues::Stays);
        }
        if !counted {
            return None;
        }
        self.deciding = false;
        self.stands = casts::PRINCE_RUN_STANDS;
        Some(Self::runs(
            target,
            (casts::PRINCE_RUN, self.tail_runs()),
            rng,
        ))
    }

    /// Anducar's guard's decision (`0x4DAD41`–`0x4DB4B2`), a copy of the mark 8's whose spell is
    /// its fire: a move counted; its fire at its plant cage's path; its band's entry and its walk;
    /// its fire by the mark 8's rolls, after which it fights the hero where its target follows
    /// the hero ([`Self::turns_to_hero`]); where its target fights it, by a third roll, its
    /// group's marks set to 0 ([`Call::Unmarks`]) and the band's walk; else a run about its
    /// target, at its index's angle in its group's list ([`casts::guard_run_degrees`]), or a turn.
    /// Each of these ends in a roll of [`casts::GUARD_ANSWERS`] whose 0 answers 0: the band's walk,
    /// its run's walk going on near its target, or its fire's order dropped, the guard standing a
    /// tick or two before it decides again.
    fn anducars_guard(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let renew = |mind: &mut Self, roll: u32| {
            mind.cast_deadline = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
        };
        let fire = Pursues::Casts {
            spell: casts::GUARDS_FIRE,
            variant: 0,
        };
        // It counts a move under the special mode (`0x4DAD4D`–`0x4DAD64`).
        self.comes = self.comes.saturating_add(1);
        let decided = 'decided: {
            if cast.at_hero {
                let roll = rng.below(4 + cast.hostiles);
                if casts::cages(
                    self.creature,
                    d,
                    (roll, cast.hostiles),
                    (self.level, cast.target_level),
                    (cast.held, clear()),
                ) {
                    renew(self, rng.below(3));
                    break 'decided fire;
                }
            }
            if casts::mage_leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
                break 'decided self.band_answer(sight);
            }
            if sight.walk.is_some() {
                self.deciding = false;
                break 'decided Pursues::Faces;
            }
            // Its moves go back to 0, and a deadline more than 100 s ahead to 0
            // (`0x4DAF56`–`0x4DAFF3`).
            self.comes = 0;
            if self.cast_deadline > cast.now + casts::GUARD_DEADLINE_RESET {
                self.cast_deadline = 0.0;
            }
            let roll = rng.below(3);
            if casts::mage_casts(roll, clear(), passed, sight.targeted, || rng.below(3)) {
                self.mirrors = ORDER_GIVEN;
                renew(self, rng.below(3));
                self.hero_after_cast = cast.target_led;
                break 'decided fire;
            }
            if sight.targeted && rng.below(3) == 2 {
                if self.group.is_some() {
                    self.call = Some(Call::Unmarks);
                }
                return Some(self.band_answer(sight));
            }
            let bound = casts::mage_stays_bound(passed);
            if casts::mage_stays(rng.below(bound), d, clear()) {
                break 'decided Pursues::Faces;
            }
            self.stands = casts::MAGE_RUN_STANDS;
            let degrees = casts::guard_run_degrees(cast.group.index, rng.below(360));
            let angle = f32::from(u16::try_from(degrees % 360).unwrap_or(0)).to_radians();
            let point = target + Spot::new(angle.cos(), angle.sin()) * casts::GUARD_RUN;
            if (point - here).length().round() <= casts::GUARD_RUN_NEAR {
                break 'decided Pursues::Faces;
            }
            break 'decided Pursues::Strolls(point, self.class != 5);
        };
        // Its run writes its melee's sub-state 6 (`0x4DB412`), whose decision after the run's end
        // stands out its count and then may dodge ([`Self::walk_goes_on`]); within
        // [`casts::GUARD_RUN_NEAR`] it stands, under no sub-state (docs/decisions/ai.md, "The
        // specials' walks run their counts whatever the sub-state").
        let run = matches!(decided, Pursues::Strolls(..));
        if run {
            self.deciding = false;
        }
        if rng.below(casts::GUARD_ANSWERS) != 0 {
            self.walks_on |= run;
            return Some(decided);
        }
        self.walks_on |= run && d <= casts::BAND_FAR;
        Some(match decided {
            // The fire's order dropped: it stands its state 6 out, a tick within its melee's band
            // on its layer and two outside it, and then fights again (`0x51CFD0`).
            Pursues::Casts { .. } => {
                self.deciding = false;
                let reach = reach_f32(self.size(), sight.hero_size);
                let in_melee = sight.levels_meet && d >= reach - BAND && d <= reach + BAND;
                self.band_waits = if in_melee { 1 } else { 2 };
                Pursues::Faces
            }
            // Its run's walk goes on nearer than the band's far bound (`0x4E1CC6`–`0x4E1DC2`).
            Pursues::Strolls(..) if d <= casts::BAND_FAR => decided,
            _ => self.band_answer(sight),
        })
    }

    /// A prince's guard's decision beyond its cage (`0x4DA3CE`–`0x4DA908`): far from a target that
    /// fights nothing and nearly whole, it leaves its fight; farther than twice its reach, in a
    /// group of more than one whose first member is another, it walks to its place by that member
    /// ([`casts::princes_guard_place`]) at that member's gait, or nearer than
    /// [`casts::PLACE_NEAR`] to it turns as that member faces; else it fights hand to hand.
    /// Either of the walk and the turn decides again at its next tick, its count set under no mode
    /// (`0x4DA7EC`, `0x4DA89D`; docs/re/ai.md, "The stand count's stores").
    fn princes_guard(&mut self, sight: &Pursuit, cast: &CastSight) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let reach = reach_f32(self.size(), sight.hero_size);
        let whole = sight
            .health
            .is_some_and(|(current, most)| casts::nearly_whole(current, most));
        if d > casts::PRINCES_GUARD_LEAVES * reach && cast.target_idle && whole {
            self.leaves_fight();
            return Some(Pursues::GivesUp);
        }
        let group = cast.group;
        if d <= casts::PRINCES_GUARD_PLACES * reach || group.members < 2 {
            return None;
        }
        let (first, index) = (group.first?, group.index?);
        let place = casts::princes_guard_place(first.at, first.facing, index, self.size());
        if (place - here).length().round() < casts::PLACE_NEAR {
            return Some(Pursues::TurnsAs(first.facing));
        }
        Some(Pursues::Strolls(place, first.runs))
    }

    /// The band's walk that an answer 0 under the special mode takes (`0x4E1393`–`0x4E14F9`, the
    /// sub-states 1 and 2): walking, it faces its target as it goes; where [`casts::band_walks`],
    /// it walks to [`casts::BAND_POINT`] from its target; else it stands [`casts::BAND_WAITS`]
    /// ticks more before its next decision.
    fn band_answer(&mut self, sight: &Pursuit) -> Pursues {
        self.deciding = false;
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        if sight.walk.is_some() {
            return Pursues::Faces;
        }
        if !casts::band_walks(d, self.creature) {
            self.band_waits = casts::BAND_WAITS;
            return Pursues::Faces;
        }
        self.walks_into_band(target + (here - target).unit() * casts::BAND_POINT)
    }

    /// A magician's band (the mark 8's at `0x4D6203`, the ice druid's alike at `0x4D7C3C`), its
    /// caller having counted this decision's move: nearer than [`casts::MAGE_NEAR`] after a cast
    /// or farther than [`casts::MAGE_FAR`] while its decisions stay below [`casts::MAGE_MOVES`],
    /// it faces its target as it walks, else walks into its band where [`casts::band_walks`], and
    /// else stands [`casts::BAND_WAITS`] ticks more before its next decision (the sub-states 1 and
    /// 2, `0x4E1DC7`, `0x4E436F`); none where it decides on.
    fn keeps_mages_band(&mut self, sight: &Pursuit) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        if !casts::mage_leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
            return None;
        }
        Some(self.band_answer(sight))
    }

    /// A magician's decision of the mark 8 (`0x4D5F33`; [`Self::cast`]), its stands counted down
    /// before: on its own walk, its plant cage and its band's entry alone; none where it fights
    /// hand to hand ([`casts::mage_turns`]).
    fn mage_casts(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let creature = self.creature;
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let renew = |mind: &mut Self, roll: u32, divisor: f64| {
            let sum = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
            mind.cast_deadline = (sum / divisor).floor();
        };
        // It counts a move first, its cage's decision too (`0x4D5F79`–`0x4D5F90`).
        self.comes = self.comes.saturating_add(1);
        // The plant cage at the hero, the only target it holds.
        if cast.at_hero {
            let roll = rng.below(4 + cast.hostiles);
            if casts::cages(
                creature,
                d,
                (roll, cast.hostiles),
                (self.level, cast.target_level),
                (cast.held, clear()),
            ) {
                renew(self, rng.below(3), 1.0);
                return Some(hold(casts::CAGE, cast.uncaged, rng));
            }
        }
        if let Some(band) = self.keeps_mages_band(sight) {
            return Some(band);
        }
        // Walking, it answers here and takes the band's sub-state 1 (Anducar's copy keeps its
        // own), its walk going on: it casts nothing until its walk ends (`0x4D6234`,
        // `0x4D6C82`–`0x4D6C9C`, `0x4D6D0A`).
        if sight.walk.is_some() {
            if !matches!(creature, casts::ANDUCAR | casts::ANDUCARS_DEMON) {
                self.deciding = false;
            }
            return Some(Pursues::Faces);
        }
        // Its moves go back to 0 (`0x4D625C`).
        self.comes = 0;
        // The dryad druid blinks about its target where it fights it, and sets thorns there
        // (`0x4D6350`): moved, it decides again 2 s after ([`Self::druid_blinked`]).
        if creature == casts::DRYAD_DRUID
            && casts::druid_blinks(rng.below(6), clear(), sight.targeted)
        {
            let reach = reach_f32(self.size(), sight.hero_size);
            let (x, y) = casts::druid_blink(rng.below(361), reach);
            return Some(Pursues::DruidBlinks {
                to: target + Spot::new(x, y),
                level: self.level,
            });
        }
        let roll = rng.below(3);
        if casts::mage_casts(roll, clear(), passed, sight.targeted, || rng.below(3)) {
            renew(self, rng.below(3), casts::mage_deadline_divisor(creature));
            let spell = casts::mage_spell(
                creature,
                cast.scripted,
                (cast.hero_low, cast.followers),
                rng,
            );
            // Its friend's heal or shield by its chance (#1854), its roll drawn also where its
            // type's choice is a heal or a shield, which gives the aid up and goes to a friend or
            // to itself, always cast (`0x4D36CD`–`0x4D36D5`).
            let aid = casts::aid_chance(creature, cast.scripted).and_then(|chance| {
                let roll = rng.below(101);
                casts::aid(roll, chance, cast.friends, rng.below(3))
            });
            let decided = match (spell, aid) {
                (Some(spell), _) if casts::on_a_friend(spell) => {
                    Pursues::Casts { spell, variant: 0 }
                }
                (_, Some(spell)) => Pursues::Aids { spell },
                (Some(spell), None) => Pursues::Casts { spell, variant: 0 },
                (None, None) => return Some(Pursues::Faces),
            };
            // Its order's mark comes with an order alone (`0x4D6A70`).
            self.mirrors = ORDER_GIVEN;
            return Some(decided);
        }
        // It turns to its target, and the god and Anducar's copy may fight hand to hand after the
        // turn (`0x4D6C22`–`0x4D6C7D`, `0x4D6B17`, `0x4D7152`–`0x4D71A0`).
        let turns = |rng: &mut _| {
            casts::mage_turns(creature, || Dice::below(rng, 4)).then_some(Pursues::Faces)
        };
        let bound = casts::mage_stays_bound(passed);
        if casts::mage_stays(rng.below(bound), d, clear()) {
            return turns(rng);
        }
        // Anducar's copy sets its count first (`0x4D7057`; docs/decisions/ai.md, "The specials'
        // walks run their counts whatever the sub-state").
        if matches!(creature, casts::ANDUCAR | casts::ANDUCARS_DEMON) {
            self.stands = casts::MAGE_RUN_STANDS;
        }
        // Anducar's demon beyond 400 stays in two cases of three, its count set, neither turning
        // nor walking (`0x4D706A`–`0x4D7097`).
        if creature == casts::ANDUCARS_DEMON && d > 400.0 && rng.below(3) < 2 {
            return Some(Pursues::Stays);
        }
        self.deciding = false;
        self.stands = casts::MAGE_RUN_STANDS;
        Some(Self::runs(
            target,
            (casts::mage_run(creature), self.tail_runs()),
            rng,
        ))
    }

    /// The end of the stand of a magician of the mark 8 whose target fights it, at its decision
    /// (`0x4E0A73`–`0x4E0B9D`; docs/re/fight.md, "The stand under the special mode"): it flees
    /// from its target as the wounded flee ([`runs_off`]), by a coin where it is no boss, has not fled in
    /// this fight, its target stands [`STAND_FLEES_ABOVE`] levels or more above it and makes no
    /// art nor spell, and [`casts::SHARIFO`] whatever else holds; else it strikes at once wherever
    /// it stands, which the attack's start refuses nearer than the band's lower bound to one not
    /// of the heroes' class, and on another level ([`Pursues::Refused`]).
    fn stand_ends(&mut self, sight: &Pursuit, cast: &CastSight, rng: &mut impl Dice) -> Pursues {
        let (here, target) = (sight.here, sight.hero);
        let may_flee = !sight.boss
            && !self.fled
            && cast.target_level >= self.level + STAND_FLEES_ABOVE
            && !sight.target_makes;
        if (may_flee && rng.below(2) == 1) || self.creature == casts::SHARIFO {
            self.fled = true;
            self.in_flight = true;
            return Pursues::Flees(runs_off(here, target, rng));
        }
        let lo = reach_f32(self.size(), sight.hero_size) - BAND;
        let near = self.class != HEROES_CLASS && (target - here).length().round() < lo;
        if near || !sight.levels_meet {
            return Pursues::Refused;
        }
        Pursues::Strikes(true)
    }
}

/// A member of a caster's group as the caster sees it: where it stands, its facing along the
/// grid, a unit, and whether its gait is a run (`+0x1F8`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// Where it stands.
    pub at: Spot,
    /// Its facing along the grid, a unit.
    pub facing: Spot,
    /// Whether its gait is a run.
    pub runs: bool,
}

/// What a caster sees of its group's list (the script manager's map `0xAB4490`; docs/re/ai.md,
/// "The group's list"), which Anducar's guard, the demon prince and the prince's guards read
/// (#4650, #4667, #4668).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupSight {
    /// Its index in its group's list, from 0, none where the list holds it not.
    pub index: Option<usize>,
    /// The members of its list, itself among them.
    pub members: usize,
    /// The list's first member where that is another, alive or not.
    pub first: Option<Member>,
    /// Its list's members within [`casts::PRINCE_CALLS`] of it that live and are hostile to the
    /// hero, itself among them.
    pub near: u32,
}

/// What a caster's decision asks of its group's list ([`Mind::takes_call`]), which the game
/// carries out once the tick's decisions are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// The demon prince's event `0x100` at the local hero to each member within
    /// [`casts::PRINCE_CALLS`] of it that lives, is hostile to the hero and fights nothing
    /// (`0x4D8385`–`0x4D8656`).
    Members,
    /// Anducar's guard's third roll: the mark of each member of its list, its own among them,
    /// set to 0 ([`Mind::unmark`], `0x4DB1AB`–`0x4DB24C`).
    Unmarks,
}

/// What a caster sees beyond its [`Pursuit`] ([`Mind::cast`], #1852).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastSight {
    /// The real clock's seconds, which a caster's deadline counts (`0x6413E0`).
    pub now: f64,
    /// Whether its target is the hero, its target's level (the hero's, or its foe's) and whether
    /// the hero is held already.
    pub at_hero: bool,
    pub target_level: u32,
    pub held: bool,
    /// Whether its target answers the query `0x4F` (set 52's six pieces), by which a hold at it
    /// may be turned ([`casts::turned_hold`], #3437).
    pub uncaged: bool,
    /// Whether it is a boss or a champion.
    pub elite: bool,
    /// The hero's hostiles of the marks 8 and `0x200` fighting hand to hand (`0x4D4670`).
    pub hostiles: u32,
    /// Whether the hero has more than one hostile, and whether it is the nearest of them.
    pub crowded: bool,
    pub nearest: bool,
    /// A magician's: its script's spell (`+0x2B6`, the tag `0x67`; 0 for none), and whether the
    /// hero's health is under a third of its most.
    pub scripted: u16,
    pub hero_low: bool,
    /// The living creatures that its summons made (its list `+0x39C`; **hypothesis**: those that
    /// a creature's summon makes, which it does not hire), by which a summon becomes another.
    pub followers: u32,
    /// A magician's friends, near enough ([`casts::friend_near`]): whether one is wounded
    /// ([`casts::wounded`]), and whether one fights.
    pub friends: (bool, bool),
    /// Its id, of which a hornet's flank and the queen's circle take its parity and its low bits
    /// (the original's object manager's; the game's stand-in its home cell's coordinates' sum,
    /// docs/decisions/ai.md, "The guards' torches").
    pub id: u32,
    /// The other hornets of the mark `0x20F` in the hero's list of hostiles: how many, and whether
    /// one strikes (its action 3, 5 or 10, `0x4D8A4A`); and whether another hornet of the three
    /// lives there ([`casts::HORNETS`], `0x4DABB0`).
    pub hornets: (u32, bool),
    pub hornet_lives: bool,
    /// Whether its target holds a ranged weapon in a hand (`0x54A2A0`) or is the Mage (the type 3),
    /// by which a creature of the mark 4 takes its special in the third decision too
    /// ([`casts::mark_4_special`], #3263).
    pub ranged_target: bool,
    /// How many the hero's list of hostiles holds (`0xAD3BC8`), which a boss's keep-back weighs
    /// ([`Mind::keeps_back`]).
    pub listed: u32,
    /// The game's difficulty, which the specials' rolls take ([`casts::special_passes`]).
    pub difficulty: Difficulty,
    /// Whether another Fetzer (202, 344) of the hero's list fights the hero, which a Fetzer's
    /// choice of its phase weighs with whether its own target fights it ([`Pursuit::targeted`],
    /// `0x4D9A62`, #2568).
    pub fetzer: bool,
    /// A brain-footer's strength against the hero by the levels ([`casts::stare_strength`]),
    /// none where it is too weak to stare (#2567).
    pub stare: Option<f32>,
    /// The size of the second of the other members of its group that strike (their action 3 or
    /// their art's), none where fewer strike (`0x4D8E3F`, #2565).
    pub group_strike: Option<u32>,
    /// The place and the size of the second of the other members of its group whose action is
    /// the strike (3), none where fewer strike (`0x4DB4B7`–`0x4DB65A`, #4666).
    pub striker: Option<(Spot, u32)>,
    /// Whether the walk of its group's list for `0x400` (`0x4DB4B7`) meets a member not striking
    /// (action other than 3), at which a medium spider turns its mark back to 4 (`0x4DB55C`).
    pub group_non_striker: bool,
    /// Whether its right hand holds an item (slot 13, `0x4EB870(13)`), which a minimummy throws
    /// (#2575).
    pub armed: bool,
    /// A dryad's point to leap to near its target, of the search a decision makes
    /// ([`casts::leap_point`], #2566), none where none fits or it is no dryad of `0x20E` near.
    pub leap: Option<Spot>,
    /// Its group's list as it sees it.
    pub group: GroupSight,
    /// Whether its target is a creature that follows the local hero (`+0x251`), not the hero.
    pub target_led: bool,
    /// Whether its target fights nothing (`0x4EB890` of 0).
    pub target_idle: bool,
}
