//! Melee and ranged pursuit, charges, parting, fears, reaches, doors, and combat stances.

use super::*;

impl Mind {
    /// What a creature that fights the hero does next, by what it sees (`0x4E0300`): farther
    /// than 2,000 it gives up; wounded to a third, near the hero, it flees 700 from it at a run,
    /// or about itself on the hero's place ([`runs_off`]), once a fight (`flees`); farther than the band of its reach it comes on, at a run by its
    /// rolls ([`Self::comes_on_runs`]), after the hero as it moves; nearer, it steps back to the
    /// band's middle off its own place ([`step_off`]), steered by the hero as it goes, striking at
    /// once in the band, and strikes where it stops, the hero still nearer (the sub-state 2,
    /// [`Self::stepped`]); moving so after a tick of the mirror's and one beyond the band, it is
    /// steered to the band's middle by the step's counters, then strikes at once
    /// ([`Pursues::Steers`]); else it stands in the band, turned to the hero, where it strikes
    /// (#280), and decides again when the strike ends (`0x4E81EB`–`0x4E81FA`): at once when the
    /// strike chains, else once it has waited
    /// ([`Self::ends_strike`]). Deciding, the second, third or fourth of the hero's list of
    /// hostiles that stands nearer than `R − 15` to the first takes its place about the hero
    /// instead ([`place`], the sub-state 5): farther than the band from it, it walks there at a
    /// run in one case of two (never one of class 5), stopping within 40, for a tick, and is
    /// then steered by the hero alone, striking in the band, coming on beyond it and stepping
    /// back nearer. One that went to melee from its bow ([`Self::at_range`]) takes a bow again,
    /// deciding, coming on or in the band, for the hero beyond its reach + 100 (`0x4D4A80`, at
    /// `0x4E0C63`, `0x4E1B78` and `0x4E43C5`). One with a ranged weapon fights at range instead
    /// ([`Self::at_range`]), where a line of sight to the hero with the flyer's flag (`clear`)
    /// counts. `None` while it does not fight, or walks on. The leash, by which it goes home from
    /// too far and leaves the fight, is the caller's to ask before ([`Self::leash`]).
    pub fn pursue(
        &mut self,
        sight: &Pursuit,
        clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let asked = std::mem::take(&mut self.asked_first);
        if !self.fighting {
            return None;
        }
        let sixth = std::mem::take(&mut self.sixth);
        if self.ranged {
            return self.at_range(sight, clear, rng);
        }
        if sight.striking && self.mid_strike_4 {
            // Mid-strike AI state 4.0 (`0x4E0300`, #5909): clears step counters and shot chain,
            // checks give-up, bow switch (`0x4E0C63`) and wounded flight (`0x4E0EF9`–`0x4E1180`),
            // and otherwise stays in 4.0 leaving the strike playing.
            let d = (sight.hero - sight.here).length();
            let reach = reach_f32(self.size(), sight.hero_size);
            self.comes = 0;
            self.mirrors = 0;
            self.shots.reset();
            if d > GIVES_UP {
                self.leaves_fight();
                return Some(Pursues::GivesUp);
            }
            if self.takes_bow && d > reach + TAKES_BOW_BEYOND {
                return Some(self.takes_a_bow(rng));
            }
            if !asked && let Some(fled) = self.flight(sight, d, rng) {
                return Some(fled);
            }
            return None;
        }
        self.decides_in_melee(sight);
        let Pursuit {
            here,
            hero,
            walk,
            striking,
            target_makes,
            listed,
            hero_size,
            outdoors,
            ground,
            levels_meet,
            way,
            held,
            ..
        } = *sight;
        let reach = reach_f32(self.size(), hero_size);
        let (lo, hi) = (reach - BAND, reach + BAND);
        // A come-on's walk to the hero's place ends at its first update nearer than the reach,
        // the band's middle (`0x5987E8`–`0x5989C1`), where the band's test at a tick has not
        // ended it before (docs/re/fight.md, "Where a creature that comes on stops").
        let within = reach;
        let d = (hero - here).length();
        if d > GIVES_UP {
            self.leaves_fight();
            return Some(Pursues::GivesUp);
        }
        // From a player's hero held by a knock-back it stands off, the type 56 always and another
        // by the balance's roll in 1,000 at a tick: it stops, out of its fight, until its idle
        // state takes its target up again (`0x4E066C`–`0x4E069B`, `0x54E6D0(1, 0)` at
        // `0x4E4C69`; docs/re/ai.md, "A held creature").
        if let Some(chance) = held
            && (self.creature == DASHER || rng.below(1000) < chance)
        {
            self.stops();
            return Some(Pursues::StandsOff);
        }
        // The type 56's dash, a tick at a time until its target lies within its reach, where it
        // strikes it (the sub-state 13, `0x4E1522`–`0x4E1ADE`, #4133).
        if self.dashing {
            if d.round() <= reach {
                self.dashing = false;
                return Some(Pursues::DashStrikes);
            }
            return Some(Pursues::Dashes);
        }
        if self.creature == DASHER
            && !striking
            && d.round() > DASH_FROM
            && d.round() < DASH_TO
            && rng.below(DASH_ONE_IN) == 0
            && way
        {
            self.dashing = true;
            return Some(Pursues::Dashes);
        }
        // A flyer of the mark 2 on the ground outside a dungeon takes its swoop by its roll
        // (`0x4DB7E0`, `0x63D260` at `0x4D757F`, #3707).
        if outdoors && !self.flying && self.swoops_by_roll() && rng.below(4) == SWOOP_ROLL {
            self.flying = true;
            self.swoop = Swoop::Pass;
        }
        // A creature of a swooping mark on the ground, a dungeon's too, flies at its target and
        // swoops (`0x4D74F9`–`0x4D765B`, the sub-states 7 and 8; #3589); off it, it takes the
        // default.
        if ground && self.swoops() {
            self.flying = true;
            self.descends = false;
            return self.swoop((here, hero), walk, reach);
        }
        if self.takes_bow && !striking && d > reach + TAKES_BOW_BEYOND {
            return Some(self.takes_a_bow(rng));
        }
        // A riding black rider (docs/decisions/spawning.md, "Black riders carried by their
        // horses"), or the hornet hunter by its special's roll (`0x4DB7B6`, #2562).
        if (self.rides && self.creature == BLACK_RIDER || self.creature == casts::HUNTER)
            && !striking
        {
            let charging = self.charge != Charge::None;
            if let Some(next) = self.charges((here, hero), walk.is_some(), reach, rng) {
                return Some(next);
            }
            if charging && walk.is_some() {
                return None;
            }
        }
        // Deciding nearer than the band, it steps off ([`step_off`]), and moving so near it is
        // steered by the mirror ([`Self::mirrored`]); either leaves it in the sub-state 2
        // (`0x4E210A`). The heroes' class never steps back: it strikes where it stands
        // (`0x4E1E33`).
        let heroes = self.class == HEROES_CLASS;
        let stepped = std::mem::take(&mut self.stepped);
        // Moving in the band's sub-state, coming on, stepping back, steered or to its place,
        // the step's counters come before the band's tests (`0x4E4404`–`0x4E4414`): both above
        // 0, it is steered to the band's middle ([`steered_to`]) for a tick, both raised, and
        // both above [`STEERS_FOR`] it strikes at once wherever its target stands, both set to 0.
        // Beyond the band, or its target on another level, it counts a tick of its come-on
        // (`0x4E478E`). That strike carries no mark of a near one, so that the attack's start
        // refuses it nearer than the band's lower bound to one not of the heroes' class, and on
        // another layer than its target's to every class (`0x4E51E3`–`0x4E51FB`,
        // [`Pursues::Refused`]).
        if let Some(moves) = walk.filter(|walk| walk.comes_on || stepped || self.placing.is_some())
        {
            if self.comes > 0 && self.mirrors > 0 {
                self.placing = None;
                if self.comes > STEERS_FOR && self.mirrors > STEERS_FOR {
                    self.comes = 0;
                    self.mirrors = 0;
                    if !striking && (!levels_meet || (!heroes && d.round() < lo)) {
                        self.deciding = true;
                        return Some(Pursues::Refused);
                    }
                    return Some(Pursues::Strikes(!striking));
                }
                self.comes = self.comes.wrapping_add(1);
                self.mirrors = self.mirrors.wrapping_add(1);
                self.stepped = true;
                return Some(Pursues::Steers {
                    to: steered_to(here, hero, reach),
                    runs: moves.runs,
                    backwards: d.round() <= hi,
                });
            }
            if d.round() > hi || !levels_meet {
                self.comes = self.comes.wrapping_add(1);
            }
        }
        // Its place held for a tick, it is steered by the hero alone, as the sub-state 2 steers
        // a creature that moves (`0x4E23A4`): beyond its band, or the hero on another level, it
        // comes on (`0x4E4709`).
        if let Some(runs) = self.placing.take() {
            return Some(if d > hi || !levels_meet {
                Pursues::ComesOn { runs, within }
            } else if d < lo && !heroes {
                self.mirrored(here, hero)
            } else {
                Pursues::Strikes(!striking)
            });
        }
        // Stopped after its step back, still in the sub-state 2 (`0x4E43C5`), it decides nothing
        // anew: the hero not beyond its band, it strikes where it stands, nearer than the band's
        // lower bound too, its strike marked so (`0x4E499F`); one that stood on the hero's own
        // point stepped off it in a direction rolled ([`step_off`]). On another layer than the
        // hero's the attack's start passes the mark alone, so that it refuses that strike at the
        // band's lower bound or farther (`0x4E51E3`–`0x4E51FB`).
        if stepped && walk.is_none() && d <= hi {
            if !striking && !levels_meet && d.round() >= lo {
                self.deciding = true;
                return Some(Pursues::Refused);
            }
            return Some(Pursues::Strikes(!striking));
        }
        // Where [`Self::decides_first`] did not ask them, a decision of the sub-state 6 flips its
        // dodge's bit and may dodge (`0x4E0C93`–`0x4E0EF4`, #4423), and a wounded one may flee.
        if !asked {
            if sixth && !striking && self.flips_dodge() {
                self.dodge_bit = !self.dodge_bit;
                if dodges(self, (d, sight.target_level, target_makes), rng) {
                    return Some(self.dodging((here, hero), sight.takes_wing(), rng));
                }
            }
            if let Some(fled) = self.flight(sight, d, rng) {
                return Some(fled);
            }
        }
        // Deciding, near the hero's nearest hostile, it takes its place (`0x4E1404`, `0x4E224E`).
        if walk.is_none()
            && !striking
            && let Some(to) = listed.and_then(|listed| place(here, hero, listed, reach))
        {
            let runs = self.class != 5 && rng.below(2) == 0;
            if (to - here).length() > hi {
                self.placing = Some(runs);
                return Some(Pursues::TakesPlace {
                    to,
                    runs,
                    within: PLACE_WITHIN,
                });
            }
        }
        match walk {
            // Coming on, at a tick that finds it in the band, its distance a whole number rounded
            // to the nearest, the hero on its level, it strikes at once where it stands (the
            // sub-state 2 of a creature that moves, `0x4E4540`–`0x4E4552`, `0x4B2350`, #4138).
            // The heroes' class, coming on nearer than the band, strikes at once and pushes its
            // target back to the band's lower bound (`0x4E4589`–`0x4E4672`, #4156).
            Some(walk) if walk.comes_on && levels_meet && heroes && d.round() < lo => {
                Some(Pursues::Pushes {
                    to: push_off(here, hero, reach),
                    starts: !striking,
                })
            }
            Some(walk) if walk.comes_on && levels_meet && (lo..=hi).contains(&d.round()) => {
                Some(Pursues::Strikes(!striking))
            }
            // Coming on, it follows the hero as it moves; any other walk it ends first (#387).
            Some(walk) if walk.comes_on && (walk.target - hero).length() > BAND => {
                Some(Pursues::ComesOn {
                    runs: walk.runs,
                    within,
                })
            }
            // Stepping back, it is steered by the hero alone at each tick (the sub-state 2 of a
            // creature that moves, `0x4E4540`–`0x4E46BB`), its distance a whole number rounded to
            // the nearest: the hero on its level, in the band it strikes at once, and nearer it is
            // steered to its own place mirrored about the hero's; beyond the band, or the hero on
            // another level, it comes on.
            Some(walk) if stepped && (d.round() > hi || !levels_meet) => Some(Pursues::ComesOn {
                runs: walk.runs,
                within,
            }),
            Some(_) if stepped && d.round() >= lo => Some(Pursues::Strikes(!striking)),
            Some(_) if stepped => Some(self.mirrored(here, hero)),
            // Any other walk runs on, of its sub-state 6 or its flight, and it decides after its
            // end ([`Self::walk_goes_on`], #4361); a come-on's end leaves it in the sub-state 2.
            Some(walk) => {
                self.stepped = stepped;
                self.walks_on = !walk.comes_on;
                None
            }
            // Its target on another level it does not strike, in its band or not: it comes on,
            // its way taking the door (`0x4E1DE8`–`0x4E1E12`, #3852), and not mirrored about its
            // target as the original's (docs/decisions/fight.md, "A target on another floor is
            // come at on its floor").
            None if d > hi || !levels_meet => Some(Pursues::ComesOn {
                runs: self.comes_on_runs(rng),
                within,
            }),
            None if d < lo && !heroes => {
                self.stepped = true;
                Some(Pursues::StepsBack(step_off(here, hero, reach, rng)))
            }
            None => Some(Pursues::Strikes(!striking)),
        }
    }

    /// Moving nearer than its band to the hero at `hero`, it is steered to its own place `here`
    /// mirrored about the hero's, as far again (twice its place less the target's), staying in
    /// the sub-state 2, and counts a tick of the mirror's (`+0x12B`, `0x4E4677`–`0x4E46BB`).
    fn mirrored(&mut self, here: Spot, hero: Spot) -> Pursues {
        self.stepped = true;
        self.mirrors = self.mirrors.wrapping_add(1);
        Pursues::StepsBack(here + (here - hero))
    }

    /// Whether it comes on at a run (#2489): where `rand() % 11` is above [`RUNS_ABOVE`] as it
    /// decides (`0x4E13C4`–`0x4E13E3`), and a type not of class 5 in two cases of three more as it
    /// sets out (`0x4E2102`–`0x4E215B`), a walk in some 4 of 33.
    pub fn comes_on_runs(&self, rng: &mut impl Dice) -> bool {
        rng.below(11) > RUNS_ABOVE || (self.class != 5 && rng.below(3) != 0)
    }

    /// Whether a caster walks to its band at a run, its target `d` from it (`0x4E1C80`–`0x4E1CB3`,
    /// #2489): nearer than [`casts::BAND_NEAR`] a type not of class 5 always, whatever its roll,
    /// farther as it comes on ([`Self::comes_on_runs`]).
    pub fn keeps_band_runs(&self, d: f32, rng: &mut impl Dice) -> bool {
        if d < casts::BAND_NEAR {
            if self.class == 5 {
                return false;
            }
            // The walk's end draws its roll of the run where it runs already
            // (`0x4E2119`–`0x4E215B`).
            rng.below(3);
            true
        } else {
            self.comes_on_runs(rng)
        }
    }

    /// Whether it steps back from too near at a run (the step back `0x4E1E22`–`0x4E1F57`, #2489):
    /// as it comes on ([`Self::comes_on_runs`]), the step back writing no gait of its own over its
    /// decision's roll before the upgrade of every move (`0x4E2102`, #4421).
    pub fn steps_back_runs(&self, rng: &mut impl Dice) -> bool {
        self.comes_on_runs(rng)
    }

    /// The leash (`0x4E4023`–`0x4E419C`, read whole for #2489): fighting in melee, not at range
    /// (the AI's state 4 alone), the hero or the hero's follower `d` from it, of the level
    /// `level`, at its full health `health`, of no master (`masterless`, `+0x251` 0 or below) and
    /// not of class 1, with its target farther than 533 and its home in another sector than its
    /// own (`home_elsewhere`), it leaves
    /// the fight and walks home where it stands more than 3 levels above its target and farther
    /// than 2,500 from home, or farther than 5,000 from home; whether it does. So the start's
    /// outlaws, of the hero's level, never go home in melee. Which targets hold it is the
    /// caller's to ask.
    pub fn leash(
        &mut self,
        here: Spot,
        (d, level): (f32, u32),
        (home_elsewhere, masterless): (bool, bool),
        health: Option<(u32, u32)>,
    ) -> bool {
        let from_home = (here - self.home).length();
        let goes = self.fighting
            && !self.ranged
            && health.is_some_and(|(current, most)| current >= most)
            && masterless
            && self.class != HEROES
            && d > LEASH_BEYOND
            && home_elsewhere
            && ((self.level > level + LEASH_LEVELS && from_home > LEASH) || from_home > LEASH_FAR);
        if goes {
            self.leaves_fight();
        }
        goes
    }

    /// A riding black rider's charge's next step from `here` at the hero at `hero`, moving or not,
    /// of the reach `reach` (the melee's sub-states 11 and 12, #2288): deciding, standing, it
    /// charges in one case of eleven; running at the hero while farther than the reach less 15,
    /// for 20 updates at most; then it strikes in passing and rides 400 beyond along its heading
    /// turned ±30° by a coin; within 300 of the hero it rides on while it moves and takes another
    /// leg as it stops, 10 at most; from 300 it charges again in one case of three, with the
    /// effect 24, else decides. The hornet hunter charges so by its special, in one decision of
    /// three whatever it does, and without the effect (`0x4DB7B6`, #2562). None where it decides
    /// as any other.
    pub(super) fn charges(
        &mut self,
        (here, hero): (Spot, Spot),
        moving: bool,
        reach: f32,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let d = (hero - here).length();
        let turn = |rng: &mut dyn FnMut() -> u32| {
            if rng() == 0 {
                CHARGE_TURN
            } else {
                -CHARGE_TURN
            }
        };
        match self.charge {
            // In its decision, while standing or walking (`0x4D5A98`; docs/decisions/spawning.md,
            // "Black riders carried by their horses"); the hornet hunter by its special, in one
            // decision of three whatever it does (`0x4DB7B6`).
            Charge::None => {
                let enters = if self.creature == casts::HUNTER {
                    rng.below(HUNTER_CHARGES_ONE_IN) == HUNTER_CHARGES_ONE_IN - 1
                } else {
                    rng.below(CHARGES_ONE_IN) == CHARGES_ONE_IN - 1
                };
                if !enters {
                    return None;
                }
                self.charge = Charge::Run(1);
                Some(Pursues::Charges {
                    to: hero,
                    again: false,
                })
            }
            Charge::Run(updates) if d > reach - CHARGE_SHORT && updates < CHARGE_UPDATES => {
                self.charge = Charge::Run(updates + 1);
                Some(Pursues::Charges {
                    to: hero,
                    again: false,
                })
            }
            Charge::Run(_) => {
                self.charge = Charge::Away(0);
                let heading = (hero - here).unit();
                let turned = turn(&mut || rng.below(2));
                Some(Pursues::Passes {
                    to: hero + (heading * CHARGE_AWAY).turned(turned),
                })
            }
            Charge::Away(_) if moving && d < CHARGE_LEAVES => None,
            Charge::Away(legs) if d < CHARGE_LEAVES => {
                if legs >= CHARGE_LEGS {
                    self.charge_ends();
                    return None;
                }
                self.charge = Charge::Away(legs + 1);
                let heading = (here - hero).unit();
                let turned = turn(&mut || rng.below(2));
                Some(Pursues::RidesAway {
                    to: hero + (heading * CHARGE_AWAY).turned(turned),
                })
            }
            Charge::Away(_) => {
                if rng.below(3) == 2 {
                    self.charge = Charge::Run(1);
                    // The effect 24 the mark 10's alone, a riding black rider's (`0x4E33B5`).
                    return Some(Pursues::Charges {
                        to: hero,
                        again: self.rides,
                    });
                }
                self.charge_ends();
                None
            }
        }
    }

    /// Its charge over: its counts, which the original keeps in the step's counter `+0x12B`, end
    /// at 0 (`0x4E2EF9`, `0x4E2F01`, `0x4E3337`, `0x4E3349`, `0x4E337E`).
    fn charge_ends(&mut self) {
        self.charge = Charge::None;
        self.mirrors = 0;
    }

    /// What a creature fighting in melee does that comes on at the hero at `hero` with no
    /// straight line to it, in the band's sub-state, `standing` or not: it asks one way to the
    /// hero's own place (`reaches`, `0x4F7710` at `0x4E48F1`) and comes on along one, standing its
    /// counters cleared ([`Self::cast_ends`], `0x4E4921`); else it
    /// leaves the fight (`0x4E4940`), as the door search there finds no door or one that the
    /// melee drops as no creature (`0x4E4931`; docs/re/fight.md, "Melee: the AI's state 4").
    pub fn blocked(
        &mut self,
        hero: Spot,
        standing: bool,
        reaches: impl FnOnce(Spot) -> bool,
    ) -> Blocked {
        if reaches(hero) {
            // Standing, a way found takes the melee's sub-state 0, which clears the step's
            // counters (`0x4E4921`); the game asks it at a moving creature's re-steer too.
            if standing {
                self.cast_ends();
            }
            return Blocked::ComesOn;
        }
        self.leaves_fight();
        Blocked::GivesUp
    }

    /// What a creature with a ranged weapon that fights the hero does next, by what it sees and
    /// whether it has a line of sight to the hero with the flyer's flag (`clear`), as `0x4DBFC0`
    /// keeps it 300 to 800
    /// from the hero: while its shot plays it waits; deciding, it shoots from 250 to 650, else
    /// makes the far art that a dryad's specials ordered before ([`Self::orders_far_art`], #4930),
    /// else it orders nothing in that tick, a walk going on, and moves to its band from the next (docs/re/
    /// fight.md, "The tick between the decision and the move", #4306); moving, it gives up farther
    /// than 2,000; nearer than 300, up to ten times
    /// since it last decided and not fled, it backs off once it stands, as far again from the
    /// hero, at a walk backwards in one case of two, else at a run (a walk for one of class 5); farther than
    /// 800 it comes on, after the hero as it moves, stopping within 450; between, without that
    /// line, it goes round once it stands to its place turned about the hero by −30° to +30°,
    /// stopping within 25; else it shoots, whether it walks or not. A shot is one of its attack's
    /// clips (one of five) at its chain's factor (`+0x210`, [`Chain`]), which only a call to fight
    /// that reaches it mid-shot raises and its melee sets back, and it decides again after it: a
    /// shot ends in the AI's state 0, from which the idle handler takes the creature into the
    /// state 8 again only for a target within 800 in its line of sight (`0x542B20`), so that it
    /// leaves the fight for one gone farther or out of its line, and takes its idle action again
    /// (#972). A player's follower keeps fighting (docs/decisions/fight.md, "A player's follower
    /// keeps the archers' band"). A rider
    /// decides as any archer; moving, it gives up farther than 2,000, shoots nearer than 800
    /// whatever its walk and its line, and comes on at a run beyond, its horse standing between
    /// its shots (docs/re/fight.md, "A rider at range", #4310). One of the heroes' class decides
    /// as any archer, and then shoots wherever it and its target stand (#4403).
    ///
    /// It goes to melee (`0x4D4B70`, [`melee_switch`]) when the hero attacks it (`targeted`) from
    /// within 1.5 times the reach, in one case of two, as it decides not to shoot and as it would
    /// back off standing, unless it is a player's follower (`hired`, #4309): its bow put away, a sword, a dagger, a bastard sword or a mace in its
    /// right hand, and, by its type, the bit by which it takes a bow again
    /// ([`Self::pursue`]). Before all that, one of class 5 within 150 of the hero goes to melee in
    /// one case of four with its bow put away and no other weapon, unless its mark (`+0x25F`,
    /// [`Self::mark`]) is 10, the black rider's, who keeps his bow on foot too.
    fn at_range(
        &mut self,
        sight: &Pursuit,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let Pursuit {
            here,
            hero,
            walk,
            striking,
            targeted,
            hero_size,
            hired,
            ..
        } = *sight;
        let within = SWITCHES_WITHIN * reach_f32(self.size(), hero_size);
        // A player's follower goes to no melee from its bow (`0x4D4BFC`–`0x4D4C06`, #4309).
        let targeted = targeted && !hired;
        // The shot's action plays while its AI is idle (the AI's state 0, `0x4DC9A3`).
        if striking {
            return None;
        }
        let d = (hero - here).length();
        if d < DROPS_BOW_WITHIN
            && self.class == 5
            && self.mark() != KEEPS_BOW_MARK
            && rng.below(4) == 0
        {
            return Some(self.goes_to_melee(None));
        }
        if self.deciding {
            // The state 8's decision clears the step's counters, its back-offs' among them
            // (`0x4DC4B5`–`0x4DC4C3`).
            self.comes = 0;
            self.mirrors = 0;
            if std::mem::take(&mut self.shot) && !hired && !(d < ATTACKS_WITHIN && clear()) {
                self.leaves_fight();
                return Some(Pursues::GivesUp);
            }
            self.decided = true;
            // A dryad's specials before the band's test (`0x4DC465`): its far art, which gives
            // way to the band's plain shot in the same update, and outside the band is made
            // from where it stands, its bow's shot (`0x4D88EA`–`0x4D8976`, `0x4DCB31`;
            // docs/re/fight.md, "The shots' chain").
            let art = self
                .orders_far_art(d, hero_size)
                .then(|| dryads_far_art(rng))
                .flatten();
            if (SHOOTS.0..=SHOOTS.1).contains(&d) {
                return Some(self.shoot());
            }
            if let Some(art) = art {
                // Its art's end leaves it idle, as a shot's does.
                self.shot = true;
                return Some(self.ordered_art(art));
            }
            if let Some(switch) = self.switches(d, targeted, within, rng) {
                return Some(switch);
            }
            // Else it takes the sub-state 1 and orders nothing in that update: its move, or its
            // shot beyond 650, comes at its next, a walk going on meanwhile (`0x4DCB31`, #4306).
            self.deciding = false;
            return None;
        }
        // One of the heroes' class shoots from wherever it stands, walking or not, wherever its
        // target stands, with no give-up, no rider's test and no move (`0x4DC5FC`–`0x4DC627`,
        // #4403); a target of no object, the original's other case, no creature of the game takes.
        if self.class == HEROES_CLASS {
            return Some(self.shoot());
        }
        if d > GIVES_UP {
            self.leaves_fight();
            return Some(Pursues::GivesUp);
        }
        // A rider shoots nearer than 800 at once, its shot cutting a walk, whatever its line: it
        // never backs off nor goes round (`0x4DC693`–`0x4DC698`, #4310).
        if self.rides && d < RIDER_SHOOTS {
            return Some(self.shoot());
        }
        if d < KEEPS.0 && !self.fled && self.mirrors < BACKS_OFF {
            if walk.is_some() {
                return None;
            }
            if let Some(switch) = self.switches(d, targeted, within, rng) {
                return Some(switch);
            }
            self.mirrors += 1;
            let (runs, backwards) = backs_off_how(rng.below(2), self.class);
            self.runs_at_range = runs;
            return Some(Pursues::BacksOff {
                to: here + (here - hero),
                runs: self.runs_at_range,
                backwards,
            });
        }
        if d > KEEPS.1 {
            return match walk {
                Some(walk) if walk.comes_on && (walk.target - hero).length() <= BAND => None,
                // A rider's horse runs (`0x4F4C4D`).
                _ => Some(Pursues::ComesOn {
                    runs: self.runs_at_range || self.rides,
                    within: COMES_WITHIN,
                }),
            };
        }
        if d >= KEEPS.0 && !clear() {
            if walk.is_some() {
                return None;
            }
            let turn = f32::from(u16::try_from(rng.below(2 * GOES_ROUND + 1)).ok()?)
                - f32::from(u16::try_from(GOES_ROUND).ok()?);
            return Some(Pursues::GoesRound {
                to: hero + (here - hero).turned(turn),
                runs: self.runs_at_range,
                within: GOES_ROUND_WITHIN,
            });
        }
        Some(self.shoot())
    }

    /// Whether its last pursuit made a decision at range, the state 8's sub-state 0
    /// (`0x4DBFC0`), before it read its band: the decision at which the original levels a boss or
    /// a champion still unfought by the local hero, whatever its target (`0x4DC48F`, `0x4DC4AC`;
    /// docs/re/fight.md, "Bosses and champions"). Taken, so that it tells each decision once.
    pub fn decided_at_range(&mut self) -> bool {
        std::mem::take(&mut self.decided)
    }

    /// Whether its specials at its decision at range, `d` from its target of the size
    /// `hero_size`, may order a far art: a dryad of the mark `0x20E`, its mark not set to 0,
    /// its target no nearer than twice their reach (`0x4D8657`, `0x4D88EA`).
    fn orders_far_art(&self, d: f32, hero_size: u32) -> bool {
        casts::own_mark(self.creature) == Some(casts::OwnMark::Dryad)
            && self.phase != Some(0)
            && self.mark() != casts::DRYAD_LANDED
            && d.floor() >= 2.0 * reach_f32(self.size(), hero_size).floor()
    }

    /// A shot (the action 5, `0x4DCB80`): the factor of its speed by its chain; it decides again
    /// after it (non-hero NPCs always take their single first attack slot, `0x5467A0`).
    fn shoot(&mut self) -> Pursues {
        self.deciding = true;
        self.shot = true;
        self.mirrors = 0;
        Pursues::Shoots {
            chain: self.shots.factor,
        }
    }

    /// Whether an archer `d` from the hero goes to melee (`0x4D4B70`): the hero attacking it
    /// (`targeted`) from within 1.5 times the reach (`within`), by [`melee_switch`]. The
    /// original's other conditions, its id above 16 and its `+0x1F0` not 12, hold for every
    /// creature of the game; a player's follower it refuses, for which [`Self::at_range`] gives
    /// no `targeted` (#4309).
    fn switches(
        &mut self,
        d: f32,
        targeted: bool,
        within: f32,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        if !targeted || d > within {
            return None;
        }
        let (weapon, takes_bow) = melee_switch(self.creature, self.class, &mut |n| rng.below(n))?;
        self.takes_bow = takes_bow;
        Some(self.goes_to_melee(Some(weapon)))
    }

    /// It puts its bow away and fights in melee (the AI's state 4, deciding), with `weapon` in its
    /// right hand if it takes one: its melee decides at its next update and walks or strikes at
    /// the one after (`0x4D4B70`; docs/re/fight.md, "The decision's tick", #4308), through
    /// [`Self::takes_up`] from the next tick's, the switch coming in this tick's [`Self::pursue`].
    pub(super) fn goes_to_melee(&mut self, weapon: Option<u32>) -> Pursues {
        self.ranged = false;
        self.taking_up = DECIDES_IN - 1;
        self.armed = weapon.is_some();
        self.deciding = true;
        self.placing = None;
        self.stepped = false;
        // The state 8's decision clears the step's counters (`0x4DC4B5`–`0x4DC4C3`).
        self.comes = 0;
        self.mirrors = 0;
        Pursues::ToMelee(weapon)
    }

    /// It takes a bow again (`0x4D4A80`), a landed dryad too (#2566): `BOW_LONG` or `BOW_SHORT`
    /// by one coin ([`bow`], #4400) in its left hand, its right hand emptied, the bit cleared, and
    /// it fights at range (the AI's state 8, deciding).
    pub(super) fn takes_a_bow(&mut self, rng: &mut impl Dice) -> Pursues {
        self.takes_bow = false;
        self.ranged = true;
        self.armed = true;
        self.deciding = true;
        self.mid_strike_4 = false;
        self.placing = None;
        self.stepped = false;
        Pursues::TakesBow(bow(&mut |n| rng.below(n)))
    }

    /// Whether it went to melee from its bow and takes one again ([`Self::pursue`]).
    pub fn takes_bow(&self) -> bool {
        self.takes_bow
    }

    /// Where it parts to at this tick of the world, standing at `here`, given [`Parting`]
    /// (`0x544890`, `0x54FCB0`, `0x5454E5`–`0x545B2A`): unless it stays (`CreateNPC`'s tag `0x74`),
    /// has a dialogue, is a trader, fights, holds `+0x200` bit `0x10` (deaf or casting/making), is
    /// ridden, is the black horse ([`BLACK_HORSE`]), is one of the prince's guards
    /// ([`casts::PRINCES_GUARDS_MARK`]), or the local hero is in the AI's state 1 or 10 (going to a
    /// target or talking), in one tick of 6, to a point by [`parting`]. The parting wakes it: the
    /// AI's sub-state 1 written with its walk (`0x545CD2`–`0x545D0D`), it takes its awake part at
    /// its next tick as at any wake, its timer's count kept. A type that flies takes its flight to
    /// part where it stands `on_ground`, on no building's floor (`0x545D36`, #2569). A script's
    /// hold keeps none from parting (docs/decisions/ai.md, "A script's hold keeps none from
    /// parting").
    pub fn parts(&mut self, here: Spot, around: Parting, rng: &mut impl Dice) -> Option<Spot> {
        let to = (around.crowded
            && self.flags & STAYS == 0
            && !self.dialogue
            && !self.trader
            && !self.fighting
            && !self.deaf
            && !around.busy
            && !around.ridden
            && self.creature != BLACK_HORSE
            && self.mark() != casts::PRINCES_GUARDS_MARK
            && !around.hero_busy
            && rng.below(PARTS) == 0)
            .then(|| parting(self.home, here, rng));
        if to.is_some() {
            self.awake = true;
            if self.flies && around.on_ground {
                self.flying = true;
            }
        }
        to
    }

    /// How near `other` makes it flee or step away, if at all (`0x4EF150`, #1364): a wild animal
    /// flees one within 300 and a farm animal steps away from one within 200, either from one
    /// that attacks within 800; one that attacks nothing is feared by neither where it is an
    /// animal itself, nor by a farm animal where it is a townsperson (its flag 8).
    pub fn fears(&self, other: &Fearsome) -> Option<f32> {
        let wild = self.flags & (WILD | WILD_TOO) != 0;
        let farm = !wild && self.flags & (FARM | FARM_LOOSE) != 0;
        if !(wild || farm) {
            return None;
        }
        if !other.attacks && (other.animal || (farm && other.flags & TOWNSFOLK != 0)) {
            return None;
        }
        Some(match (other.attacks, wild) {
            (true, _) => FLEE_ATTACKER,
            (false, true) => FLEE,
            (false, false) => SHY,
        })
    }

    /// The nearest that it fears at `here` among `others`, each within its distance
    /// ([`Self::fears`]), as the behaviour walks its sector's creatures (`0x4EF150`): where it
    /// stands.
    pub fn nearest_feared(
        &self,
        here: Spot,
        others: impl IntoIterator<Item = Fearsome>,
    ) -> Option<Spot> {
        others
            .into_iter()
            .filter_map(|other| {
                let distance = (other.at - here).length();
                let within = self.fears(&other)?;
                (distance < within).then_some((distance, other))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, other)| other.at)
    }

    /// What it does at this tick of the world by its behaviour, awake at `here`, `crowded` or
    /// not, walking to `walking` or standing, the nearest it fears at `fear` (`behaviour`): an
    /// animal strolls in one tick of 101 ([`STROLLS`]), or at once where another shares its cell,
    /// and a guard at the same chance; a wild animal flees whatever its fearer wears, the
    /// effect 855's and set 41's terror being a swooping flyer's (docs/re/ai.md, "The flyers",
    /// #3596). An animal of a type that flies ([`Self::flies`]), on the ground outside a
    /// dungeon (`outdoors`: `+0x24` 0, not a sector of `0x63D180`), takes off ([`Self::flying`])
    /// on a stroll and on its way home, a wild one on its flight from one nearer than 200, which
    /// then carries it farther ([`take_off`]), a farm one on its step away from one nearer than
    /// 231 (`0x4EF150`); fleeing from one farther, it walks
    /// ([`Self::gait`]).
    pub fn behaves(
        &mut self,
        here: Spot,
        fear: Option<Spot>,
        (crowded, walking, outdoors): (bool, Option<Spot>, bool),
        rng: &mut impl Dice,
    ) -> Option<(Spot, Why)> {
        // One that stays where it is made takes no behaviour (`0x4EE030`).
        if self.still {
            return None;
        }
        let strolls = rng.below(STROLLS) == 0 || (crowded && self.is_animal());
        let mut chosen = behaviour(self, here, fear, (strolls, walking), rng);
        // The animals' doings as they decide standing (`0x4F092A`, `0x4F0A5C`, `0x4F0457`,
        // `0x4F054C`, `0x4F058F`; #3424): a farm animal's step away and stroll, a wild one's
        // flight, its walk back or its stroll, and the wild one's 0 where it does none.
        if walking.is_none() {
            let why = chosen.map(|(_, why)| why);
            if self.flags & WILDS != 0 {
                self.activity = match why {
                    Some(Why::Flees) => activity::FLEES,
                    Some(Why::GoesBack | Why::Strolls) => activity::WILD_WALKS,
                    _ => activity::NONE,
                };
            } else if self.flags & FARMS != 0 {
                match why {
                    Some(Why::StepsAway) => self.activity = activity::STEPS_AWAY,
                    Some(Why::Strolls) => self.activity = activity::FARM_STROLLS,
                    _ => {}
                }
            }
        }
        if self.flies
            && outdoors
            && self.is_animal()
            && let Some((to, why)) = chosen.as_mut()
        {
            let near = |within| fear.filter(|&at| (here - at).length() < within);
            match *why {
                Why::Flees => {
                    if let Some(fear) = near(TAKES_OFF_WILD) {
                        *to = take_off(here, fear, rng);
                        self.flying = true;
                    }
                }
                Why::StepsAway => self.flying |= near(TAKES_OFF_FARM).is_some(),
                Why::Strolls | Why::GoesBack => self.flying = true,
                _ => {}
            }
        }
        chosen
    }

    /// The gait of the walk it takes for `why` by its behaviour, `outdoors` as for
    /// [`Self::behaves`]: aloft, it flies, at [`FLIES_AT`] by its pace (`0x4F75F0`); else a
    /// flight from what it fears goes at a run, but a flyer's on the ground outside a dungeon at a
    /// walk (`0x4F039B`), and the rest at a walk (`0x4EF150`).
    pub fn gait(&self, why: Why, outdoors: bool) -> Gait {
        if self.flying {
            Gait::Flies
        } else if why == Why::Flees && !(self.flies && outdoors) {
            Gait::Runs
        } else {
            Gait::Walks
        }
    }

    /// Where it steps aside to, walking at `here` under an order of its own (its AI's state and
    /// its action other than 0, which the caller tells), at the hero's look from `hero`, the
    /// hero's AI in its state 0 (`0x547070`): not hostile and within 91 of the hero, to the first
    /// of 10 points within 200 of itself that it `reaches`, where the original's look finds the
    /// point and stops the creature (docs/decisions/ai.md, "Creature walking by the standing hero
    /// steps aside").
    pub fn steps_aside(
        &self,
        here: Spot,
        hero: Spot,
        rng: &mut impl Dice,
        mut reaches: impl FnMut(Spot) -> bool,
    ) -> Option<Spot> {
        if self.hostile() || (here - hero).length().round() >= ASIDE_WITHIN {
            return None;
        }
        (0..ASIDE_TRIES)
            .map(|_| about(here, ASIDE, rng))
            .find(|&to| reaches(to))
    }

    /// Whether it stands where it was made (the flags `0x800` and `0x1000`, `CreateNPC`'s tags
    /// `0x43` and `0x44`), whose doing is its standing ([`activity::STANDS`], `0x4F46C9`).
    pub fn stands_by_flags(&self) -> bool {
        self.flags & STANDING != 0
    }

    /// What a townsperson that talks at a meeting shows (`0x4FC618`, `0x4FC646`): its talk, or in
    /// one case of two a topic of seven by `rand() % 7`.
    pub fn talks_of(&self, rng: &mut impl Dice) -> u16 {
        if rng.below(2) == 0 {
            activity::TOPICS + u16::try_from(rng.below(7)).unwrap_or(0)
        } else {
            activity::TALKS
        }
    }

    /// Whether it turns to the partner it meets and talks: an adult, in one case of two.
    pub fn talks_at_meeting(&self, rng: &mut impl Dice) -> bool {
        !self.is_child() && rng.below(2) == 0
    }

    /// Whether, talking at a meeting, it plays its attack's clip in place of its talk
    /// (`0x4FC490`, #2251; **hypothesis** for its sense: a slap): a woman ([`Self::woman`]), in
    /// one case of 11, its partner farther than 100 and nearer than 140 (`distance`).
    pub fn slaps(&self, distance: f32, rng: &mut impl Dice) -> bool {
        self.woman && rng.below(11) == 0 && distance > SLAPS_FROM && distance < SLAPS_TO
    }

    /// A juggler's instrument, if its hands are empty, at random (`0x4F29E2`), and whether it
    /// plays on and on: one of the flag `0x10000000`.
    pub fn juggles(&self, rng: &mut impl Dice) -> (usize, bool) {
        let instrument = usize::try_from(rng.below(4)).unwrap_or(0);
        (instrument, self.flags & JUGGLER != 0)
    }
}

/// What a creature fighting the hero sees ([`Mind::pursue`]): where it and the hero stand, its
/// walk if it walks, whether it strikes, its health and its most if it has one, and where it
/// stands in the hero's list of hostiles if it is in it (`0xAD3CE0`,
/// nearest first, docs/re/motions.md, "The fight stance"): its index, 0 the nearest, and where
/// the nearest stands; and whether the hero attacks it, the creature the hero's attack's target
/// (`0x4D4B70`: the target's AI's state 4 or 8 with it as its target, or the target's strike or
/// shot at it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pursuit {
    pub here: Spot,
    pub hero: Spot,
    pub walk: Option<Walking>,
    pub striking: bool,
    pub health: Option<(u32, u32)>,
    /// Whether its target makes an art or a spell, which refuses its flight ([`flees`]).
    pub target_makes: bool,
    pub listed: Option<(usize, Spot)>,
    pub targeted: bool,
    /// The hero's size ([`size`]), of which and the creature's the reach is the mean.
    pub hero_size: u32,
    /// Whether it stands on the ground outside a dungeon (`+0x24` 0, not a sector of
    /// `0x63D180`), where a non-ghost creature with slot 179 takes wing on a wounded flight or a
    /// dodge and a flyer of the mark 2 takes its swoop by its roll (`0x63D260`).
    pub outdoors: bool,
    /// Whether its model has the flyer's slot 179 (`*_FLY_LOOP`, `0x426250`, `0x4117B0`).
    pub fly_slot: bool,
    /// Whether its `Creature.pak` flags hold the ghost bit `0x20` (`undead::GHOST_FLAG`,
    /// `0x43AD80`): a ghost never takes wing on a wounded flight or a dodge (`0x4E1336`).
    pub ghost: bool,
    /// Whether it stands on the ground (`+0x24` 0), a dungeon's too, where alone the fight's
    /// specials swoop (`0x4D74F9`–`0x4D74FE`).
    pub ground: bool,
    /// Whether its target strikes it down as it would flee wounded: the hero of set 58's six
    /// pieces ([`crate::set_bonuses::STRIKES_FLEEING`]) by the levels ([`struck_down`]).
    pub strikes_down: bool,
    /// Whether its target stands on its own level, the layer and the floor (`0x4E1DE8`–`0x4E1E12`):
    /// the melee's decision strikes it only so, and else comes on, its way through the door
    /// (docs/re/fight.md, "Across a building's levels", #3852).
    pub levels_meet: bool,
    /// Whether a straight way leads to its target tested with own id and flag 0 (terrain and
    /// triggers only, skipping creatures, `0x4D5B20`, `0x4FCC80`), which the dash's type alone
    /// asks ([`DASHER`], #4133).
    pub way: bool,
    /// Where its target is a player's hero held by a knock-back (`+0x200` bit `0x40000`), the
    /// chance in 1,000 at a tick that it stands off from it (`SleepIdleSetIdleChance`,
    /// [`crate::fight::Rules::stands_off`], #4147).
    pub held: Option<u32>,
    /// Whether it is a player's follower, its master the hero (`+0x251` from 1 to 16), the flag
    /// 4's followers, the summoned and the raised among them: its bow sends it to no melee
    /// (`0x4D4BFC`–`0x4D4C06`), and its shot ends no fight (docs/re/fight.md, "A player's
    /// follower at range", #4309).
    pub hired: bool,
    /// Whether it is a boss (`+0x1F4` bit `0x80000`), which never flees wounded ([`flees`]).
    pub boss: bool,
    /// Its target's level, against which its own weighs its dodge ([`dodges`]).
    pub target_level: u32,
    /// Its clips' factor (`+0x2C9`), its time's ([`crate::fight::time_factor`]), 1.0 where no
    /// effect 15 slows it: at [`casts::SLOWED_TO`] or below it takes no band's walk.
    pub time: f32,
}

impl Pursuit {
    /// Whether this creature takes wing on a wounded flight or a dodge (`0x4E1336`, `0x4E0E83`):
    /// on the ground outside a dungeon, its model has slot 179, and its type is no ghost.
    pub(super) fn takes_wing(&self) -> bool {
        self.outdoors && self.fly_slot && !self.ghost
    }
}

/// The order of a hold at the hero, the stone or the plant cage: turned where its set 52 turns
/// it ([`casts::turned_hold`], #3437), else cast at the hero.
pub(super) fn hold(spell: u16, uncaged: bool, rng: &mut impl Dice) -> Pursues {
    match casts::turned_hold(uncaged, rng) {
        Some(onto) => Pursues::HoldsTurned { spell, onto },
        None => Pursues::Casts { spell, variant: 0 },
    }
}

/// What the world tells [`Mind::parts`] about a standing creature (`0x5454E5`–`0x545B2A`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parting {
    /// Whether its cell is crowded (`0x54FCB0`).
    pub crowded: bool,
    /// Whether it stands on the ground, on no building's floor (`0x545D36`).
    pub on_ground: bool,
    /// Whether another creature rides it (`+0x1EC` not 0).
    pub ridden: bool,
    /// Whether it holds `+0x200` bit `0x10` in the world (casting or making an art that bars walks).
    pub busy: bool,
    /// Whether the local hero is in the AI's state 1 (going to a target) or 10 (talking).
    pub hero_busy: bool,
}

/// A hornet's flank (`0x4D89F2`, #2562): the point `50·((id & 3) + 8)` from the hero at `hero`
/// along the line from the hero to the hornet at `here`, turned 45° one way for an odd `id` and
/// the other way for an even one.
pub(super) fn flank(here: Spot, hero: Spot, id: u32) -> Spot {
    let steps = u8::try_from(id % 4 + casts::FLANK_STEPS).unwrap_or(u8::MAX);
    let r = casts::FLANK_STEP * f32::from(steps);
    let turn = if id % 2 == 1 {
        casts::FLANK_TURN
    } else {
        -casts::FLANK_TURN
    };
    hero + ((here - hero).unit() * r).turned(turn)
}

/// The queen's circle (`0x4DAB44`, #2562): the point [`casts::QUEEN_CIRCLE`] from the hero at
/// `hero` at the queen's own angle from it turned by [`casts::QUEEN_TURN`] rad, one way for an odd
/// `id` and the other way for an even one.
pub(super) fn circle(here: Spot, hero: Spot, id: u32) -> Spot {
    let turn = casts::QUEEN_TURN.to_degrees();
    let turn = if id % 2 == 1 { turn } else { -turn };
    hero + ((here - hero).unit() * casts::QUEEN_CIRCLE).turned(turn)
}

/// The points a larva at `here` tries to hide at, from the angle `from` in degrees
/// ([`Pursues::Hides`]): [`casts::HIDE_TRIES`] points [`casts::HIDES_AT`] from it,
/// [`casts::HIDE_STEP`] degrees apart.
pub fn hiding_points(here: Spot, from: u32) -> impl Iterator<Item = Spot> {
    (0..casts::HIDE_TRIES).map(move |k| {
        let k = f32::from(u16::try_from(k).unwrap_or(0));
        let from = f32::from(u16::try_from(from).unwrap_or(0));
        let degrees = (from + casts::HIDE_STEP * k).to_radians();
        here + Spot::new(degrees.cos(), degrees.sin()) * casts::HIDES_AT
    })
}

/// The place about the hero at `hero` of a creature at `here` that is the `index`-th of the
/// hero's list of hostiles, from 0, whose first stands at `first` (`0x4E1404`, `0x4E224E`): for
/// the second, third and fourth, nearer than `R − 15` to the first, the point `R − 15` from the
/// hero along the world's `+x`, `−y` and `+y`, the grid's axes, `R` the reach `reach`; `None`
/// for any other.
pub fn place(here: Spot, hero: Spot, (index, first): (usize, Spot), reach: f32) -> Option<Spot> {
    let along = *PLACES.get(index.checked_sub(1)?)?;
    ((here - first).length() < reach - BAND).then(|| hero + along * (reach - BAND))
}

/// The size of a creature of type `creature` (`0x4DBC60`, docs/re/fight.md, #642), `armed`
/// whether it holds something of a class other than 0 (`0x546F80(0)`): 70 for the Wood Elf, the
/// Vampiress by day and 333; 80, or 110 armed, for the Dark Elf and the types 274 to 303; 100 for
/// the Seraphim and others; 120 for the Gladiator and others; up to 480 for the great beasts;
/// [`SIZE`] for the Mage, the Vampiress by night, the Dwarf, the Daemon and every type without
/// one of its own.
pub fn size(creature: u32, armed: bool) -> u32 {
    match creature {
        5 | 6 | 333 => 70,
        4 | 274..=303 if armed => 110,
        4 | 274..=303 => 80,
        1 | 32..=34 | 38 | 45 | 48..=51 | 192 | 316 | 699 => 100,
        259 => 110,
        2 | 37 | 44 | 182 | 188 | 194 | 260 | 307 | 308 | 315 | 322 | 670 | 671 | 689 | 690 => 120,
        190 | 193 | 348 => 170,
        187 | 202..=208 | 253..=255 | 344 | 350..=352 | 359 => 200,
        183 => 300,
        55 => 420,
        52 | 74 | 88 | 100..=103 => 480,
        _ => SIZE,
    }
}

/// The share of its rate at which the Dwarf's strike that opens his attack with a weapon of the
/// class 2 plays its clip (the float `0x890F50`; [`strike_clip_share`]).
const DWARF_OPENING_SHARE: f32 = 0.65;

/// The share of its rate at which a strike's clip plays, of a creature of the type `creature`
/// holding what is of the class `class`, where `opens` the strike begins its attack (the attack
/// action's sub-state 0) rather than chaining onto one: the Dwarf's opening strike with a weapon
/// of the class 2 at [`DWARF_OPENING_SHARE`], every other opening strike at its whole rate
/// (`0x4E5229`–`0x4E5252`; docs/re/fight.md, "Melee: the AI's state 4", #3353); a chained strike
/// plays at its whole rate too, the original's for it not read.
pub fn strike_clip_share(creature: u32, class: u8, opens: bool) -> f32 {
    if opens && creature == crate::horses::DWARF && class == 2 {
        DWARF_OPENING_SHARE
    } else {
        1.0
    }
}

/// The blend asked for the clip of a strike that begins its attack, the attack action's
/// sub-state 0 (`0x4E526C`; also `0x4E7D90` and `0x4E83ED`).
const STRIKE_BLEND: f32 = 0.25;
/// The blend asked for the clip of an NPC's strike that chains onto the one before (`0x4E775A`).
const CHAINED_STRIKE_BLEND: f32 = 0.2;
/// The blend asked for a shot's clip, the BFG's too (`0x4DCB80`'s sub-state 0, `0x4DCCF7`).
const SHOT_BLEND: f32 = 0.25;
/// The blend asked for the clip of the railgun's shot (`0x4DCDA7`–`0x4DCDCA`).
const RAILGUN_SHOT_BLEND: f32 = 0.1;

/// The blend asked of the player for a strike's clip, which it turns into seconds over the rate
/// (`crate::arts::clip_blend`; docs/re/fight.md, "The strikes' blends"): [`STRIKE_BLEND`] for
/// one that `opens` its attack, the hero's every strike among them, and
/// [`CHAINED_STRIKE_BLEND`] for an NPC's that chains onto the one before.
pub fn strike_blend(opens: bool) -> f32 {
    if opens {
        STRIKE_BLEND
    } else {
        CHAINED_STRIKE_BLEND
    }
}

/// The blend asked of the player for a shot's clip (`0x4DCB80`'s sub-state 0; docs/re/fight.md,
/// "At range: the AI's state 8"): [`SHOT_BLEND`], the railgun's [`RAILGUN_SHOT_BLEND`] for a
/// shot of its `bolt`, and none for a `gun`'s shot where its shooter stands outside its
/// `stance` (`+0x200` bit `0x8000`, which no creature but the hero takes).
pub fn shot_blend(bolt: Option<crate::arts::Bolt>, gun: bool, stance: bool) -> f32 {
    match bolt {
        Some(crate::arts::Bolt::Railgun) => RAILGUN_SHOT_BLEND,
        Some(crate::arts::Bolt::Bfg) => SHOT_BLEND,
        None if gun && !stance => 0.0,
        None => SHOT_BLEND,
    }
}

/// The reach of two creatures of the sizes `size` and `other` ([`size`]): their mean, in whole
/// units (`0x4DBC60`).
pub fn reach(size: u32, other: u32) -> u32 {
    (size + other) / 2
}

/// The reach of two creatures of the sizes `size` and `other` ([`reach`]) as a distance.
pub fn reach_f32(size: u32, other: u32) -> f32 {
    units(reach(size, other))
}

/// A whole number of world units, a reach, as a distance.
pub(super) fn units(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// A creature's walk: its target, its way's next point (point 1 after the place it searched from,
/// `0x4DAB44`), whether it comes on at the hero (a walk of [`Pursues::ComesOn`], which follows the
/// hero as it moves) rather than fleeing, stepping back or going about, and whether it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walking {
    pub target: Spot,
    pub next: Spot,
    pub comes_on: bool,
    pub runs: bool,
}

/// What a creature fighting the hero does next ([`Mind::pursue`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pursues {
    /// Too far from the hero, a larva with no straight way to it, or a prince's guard far from
    /// its target that fights nothing, it leaves the fight.
    GivesUp,
    /// A Fetzer choosing its phase while its own target fights another stops, out of its fight,
    /// and takes the idle action at its next thought (`0x4D9C19`, `0x4D9C20`).
    Idles,
    /// Wounded, it runs to the point.
    Flees(Spot),
    /// It dodges from a target two levels or more above it to the point, at a run or a walk
    /// ([`dodges`]).
    Dodges { to: Spot, runs: bool },
    /// Wounded, it would flee, but its target, the hero of set 58, strikes it down: it stops
    /// what it does and takes the hero's sure strike of [`STRUCK_DOWN`] (`0x4E1095`–`0x4E115A`).
    StruckDown,
    /// It comes on at the hero, at a run or not, and stops within `within` of it.
    ComesOn { runs: bool, within: f32 },
    /// A riding black rider, or the hornet hunter, charges the hero at a run, the rider again
    /// with the effect 24 (#2288, #2562).
    Charges { to: Spot, again: bool },
    /// It strikes the hero in passing and rides on to the point (#2288).
    Passes { to: Spot },
    /// A swooping flyer flies to the point, striking its target first where `strikes`: its
    /// pass's strike as it flies on beyond it, or its turn back ([`Swoop`], #3589).
    Swoops { to: Spot, strikes: bool },
    /// It rides another leg of its charge away to the point (#2288).
    RidesAway { to: Spot },
    /// Too near the hero, it steps back to the point, walking backwards (`+0x200` bit `0x800`,
    /// `0x4E1E22`–`0x4E1F57`, its upgrade at `0x4E2102`; docs/re/movement.md, "The walk
    /// backwards").
    StepsBack(Spot),
    /// Moving in its band's sub-state with both of the step's counters above 0, it walks to the
    /// point at its gait, backwards where `backwards`, and stops within [`STEERED_WITHIN`] of it
    /// ([`steered_to`], `0x4E4474`–`0x4E4531`, #4401).
    Steers {
        to: Spot,
        runs: bool,
        backwards: bool,
    },
    /// Of the heroes' class, moving nearer than its band to its target, it strikes at once
    /// (`starts` true unless already striking), as [`Pursues::Strikes`] does, and sends its target
    /// an order to walk to the point ([`push_off`], `0x4E4589`–`0x4E4672`, #4156).
    Pushes { to: Spot, starts: bool },
    /// Too far from home, it walks home and leaves the fight ([`Mind::leash`], which the caller
    /// asks).
    GoesBack,
    /// In the band, turned to the hero, it starts its single attack clip (`true`), unless it
    /// strikes already (`false`; `0x5467A0`).
    Strikes(bool),
    /// A caster casts its spell of the variant at its target (#1852, [`Mind::cast`]); a heal or a
    /// shield ([`casts::on_a_friend`]) of a magician's type's choice on the friend of the least
    /// share of health or of the greatest ([`casts::by_share`]).
    Casts { spell: u16, variant: u8 },
    /// A magician's aid of its chance ([`casts::aid`]), its heal on the first friend wounded or its
    /// shield on the last that fights (`0x4D36D5`–`0x4D37F7`).
    Aids { spell: u16 },
    /// A caster's hold at the hero, the stone or the plant cage, that the hero's set 52 turns
    /// onto another ([`casts::turned_hold`], #3437): cast toward the hero still, it holds `onto`.
    HoldsTurned { spell: u16, onto: casts::Turned },
    /// A caster stands facing its target, or walks on.
    Faces,
    /// It orders nothing: it keeps its facing, and walks on where it walks (Anducar's demon's
    /// stay, `0x4D706A`–`0x4D7097`).
    Stays,
    /// A prince's guard at its place turns at once to face along the grid's direction, its group's
    /// first member's facing (`0x44DBF0`, #4668).
    TurnsAs(Spot),
    /// A caster walks to the point of its band.
    KeepsBand(Spot),
    /// A caster goes to the point about its target, at a run or not.
    Strolls(Spot, bool),
    /// A caster blinks away from its target (the black magician 10's, #1855): to the first of
    /// [`casts::BLINK_TRIES`] points about it ([`casts::blink_try`]) that a straight way reaches.
    Blinks,
    /// The type 56 dashes a tick on at its target ([`dash_line`], #4133).
    Dashes,
    /// The type 56's dash reaches its target: a plain strike with no clip, the knock-back of
    /// [`DASH_KNOCKBACK`] and the green sparks at its target (`0x4E166B`–`0x4E1716`, #4133).
    DashStrikes,
    /// The step's counters' strike nearer than the band's lower bound, of a creature not of the
    /// heroes' class: the attack's start, where no parry takes it first, refuses it, the strike
    /// marked as no near one (`+0x164` not `0x6F`), so that the creature stands turned to its
    /// target and decides again at its next update (`0x4E51FD`–`0x4E5207`, `0x4E521C`,
    /// `0x4E6303`–`0x4E6324`; docs/re/fight.md, "Stepping off its target", #4582).
    Refused,
    /// It stands off from its target, a player's hero held by a knock-back: stopped, out of its
    /// fight, which its thought takes up again once the hero's look wakes it ([`Mind::think`]).
    StandsOff,
    /// It makes the weapon art `art` at its target, as a special orders it (the AI's state 11,
    /// #2564).
    MakesArt { art: u16 },
    /// A brain-footer stares at its target of the strength `strength` and stops (#2567).
    Stares { strength: f32 },
    /// A minimummy blinks to the point, a battle fog where it leaves and where it lands (#2565),
    /// its deadline renewed ([`Mind::mummy_blinked`]); where it may not stand there, its melee
    /// decides as though its special answered none, coming on and striking (`0x4D5F37`).
    BlinksTo(Spot),
    /// A minimummy takes a dagger ([`casts::DAGGER`]) into its empty right hand (#2575).
    TakesDagger,
    /// A minimummy throws the dagger in its hand at its target by the Gladiator's hurled blades,
    /// and `more` after it, each taken anew (#2575).
    ThrowsDaggers { more: u8 },
    /// A dryad leaps to the point by the art 1003 (#2566).
    Leaps(Spot),
    /// The spider 71 leaps at its target, thrown from the world's height
    /// [`casts::SPIDER_LEAP_HEIGHT`] at the velocity on the ground `velocity` and the rise
    /// [`casts::SPIDER_LEAP_RISE`], spinning by `spin` (#4686).
    Hops { velocity: [f32; 2], spin: [f32; 3] },
    /// A larva hides from its target (#2562): it runs to the first of [`casts::HIDE_TRIES`] points
    /// [`casts::HIDES_AT`] from it, from the angle `from` in degrees by [`casts::HIDE_STEP`], that
    /// it may stand on, with no straight line from its target and a path to it; with none it
    /// answers as no special does, and its melee decides at once (docs/re/ai.md, "The hornets and
    /// the larvae").
    Hides { from: u32 },
    /// The dryad druid blinks to the point about its target and sets thorns about the target
    /// ([`casts::druid_thorns`] of its level), its deadline renewed ([`Mind::druid_blinked`]),
    /// where it may stand there; else nothing (#1883).
    DruidBlinks { to: Spot, level: u32 },
    /// At range, too near the hero, it backs off to the point, at a run or not, at a walk
    /// backwards in one case of two (docs/re/movement.md, "The walk backwards").
    BacksOff {
        to: Spot,
        runs: bool,
        backwards: bool,
    },
    /// At range, without a straight line to the hero, it goes round to the point, at a run or
    /// not, stopping within `within` of it.
    GoesRound { to: Spot, runs: bool, within: f32 },
    /// At range, it stops, turns to the hero and shoots its single attack clip (`0x4DCB80`,
    /// `0x5467A0`), at its attack speed times `chain`.
    Shoots { chain: f32 },
    /// In melee, it walks to its place about the hero for a tick, at a run or not, stopping
    /// within `within` of it.
    TakesPlace { to: Spot, runs: bool, within: f32 },
    /// At range, it puts away the bow of its left hand and fights in melee, with this weapon in
    /// its right hand (`0x4D4B70`), or with none, one of class 5 near the hero (`0x4DBFC0`).
    ToMelee(Option<u32>),
    /// In melee, it puts away what its right hand holds, takes this bow in its left hand and
    /// fights at range (`0x4D4A80`).
    TakesBow(u32),
}

/// What a creature fighting in melee does that comes on at the hero without a straight line to
/// it ([`Mind::blocked`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// A way leads to the hero: it comes on.
    ComesOn,
    /// No way: it leaves the fight.
    GivesUp,
}

/// A door as a creature in its way sees it (`0x4D4800`): the door, where it stands, its layer (0
/// the ground, else a building's floor), whether it is open (its trigger's bit 0), barred (bit
/// 15, which keeps it from opening) and marked by a hero (its flags' bit `0x2000`, which the
/// door's handler sets at a hero's turn, `0x44BCD0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorSeen<T> {
    pub door: T,
    pub at: Spot,
    pub layer: i32,
    pub open: bool,
    pub barred: bool,
    pub marked: bool,
}

/// Whether a creature's layer and a door's meet (`0x4D4800`, `0x53A170`): the same, or the ground
/// and the first floor either way.
pub fn meets(creature: i32, door: i32) -> bool {
    creature == door || matches!((creature, door), (0 | 1, 0 | 1))
}

/// The door in the way of a creature at `here` on `layer`, of its sector's `doors` (`0x4D4800`):
/// the nearest, straight from it, that is closed, not barred and marked by a hero, on its layer
/// or on the ground and the first floor either way; so a creature goes only for a closed door
/// that a hero has opened or closed before.
pub fn door_in_the_way<T>(
    here: Spot,
    layer: i32,
    doors: impl IntoIterator<Item = DoorSeen<T>>,
) -> Option<T> {
    doors
        .into_iter()
        .filter(|door| !door.open && !door.barred && door.marked && meets(layer, door.layer))
        .map(|door| ((door.at - here).length(), door.door))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, door)| door)
}

/// Whether a rider goes for a door of the type `door` in its way (`0x53A170`, a creature of
/// `+0x200` bit 2, the value 4, a rider in the saddle; #2293): the 19 gates, palisades, fences and
/// cages among the door types, 5674, 5676 to 5679, 5740 to 5750 and 5756 to 5758; before another
/// door it takes its mount (`+0x1EC`) for its target instead, which gets it off its horse.
pub fn rides_through(door: u32) -> bool {
    matches!(door, 5674 | 5676..=5679 | 5740..=5750 | 5756..=5758)
}

/// Whether a creature that went for a door, standing at `here` on `layer`, opens it, at `door`
/// on `door_layer` (`0x53A170`): within 300 of it ([`opens_within`]), on its layer or the ground
/// and the first floor either way.
pub fn opens(here: Spot, layer: i32, door: Spot, door_layer: i32) -> bool {
    opens_within((door - here).length()) && meets(layer, door_layer)
}

/// Whether one that went for a door or a container turns it from `distance` on the ground: that
/// distance rounded to the nearest (`0x4B2710`) at most [`OPENS_WITHIN`], so below 300.5
/// (`0x53BE70`–`0x53BE92`, #4424).
pub fn opens_within(distance: f32) -> bool {
    distance.round() <= OPENS_WITHIN
}

/// The switch to melee of an archer of type `creature` and class `class` whose target attacks it
/// from near (`0x4D4B70`), by the rolls of `roll`, each a number below its argument as the
/// original's `rand() % n`, in the original's order: in one case of two it goes, else `None`;
/// its weapon `SWORD` in one case of four, else `DAGGER` in one of three, else `STREITKOLBEN` or
/// `SWORD_BASTARD` by a coin; and whether it takes the bit back by which it takes a bow again, in
/// three cases of four, never for one of class 5 but the black rider, and for the goblin warrior
/// only in one case of three of those.
pub(super) fn melee_switch(
    creature: u32,
    class: u8,
    roll: &mut impl FnMut(u32) -> u32,
) -> Option<(u32, bool)> {
    if roll(2) == 0 {
        return None;
    }
    let weapon = if roll(4) == 0 {
        SWORD
    } else if roll(3) == 0 {
        DAGGER
    } else if roll(2) != 0 {
        STREITKOLBEN
    } else {
        SWORD_BASTARD
    };
    let takes_bow = (class != 5 || creature == BLACK_RIDER)
        && (creature != GOBLIN_WARRIOR || roll(3) == 1)
        && roll(4) != 0;
    Some((weapon, takes_bow))
}

/// The bow a creature takes again (`0x4D4A80`), by the roll of `roll` as [`melee_switch`]'s:
/// `BOW_LONG` or `BOW_SHORT` by a coin.
pub(super) fn bow(roll: &mut impl FnMut(u32) -> u32) -> u32 {
    if roll(2) != 0 { BOW_LONG } else { BOW_SHORT }
}

/// The fixed damages of the four kinds of the sure strike by which the hero of set 58 strikes
/// down a creature that would flee it (`0x4E10A1`–`0x4E10DE`: the record's first word 255, its
/// hit's kind and word `0xFF`, for which the strike's resolution sets the hit's sum to 100,000,
/// `0x56D0A3`–`0x56D0B9`).
pub const STRUCK_DOWN: [f32; 4] = [255.0, 0.0, 0.0, 0.0];

/// Whether the hero of set 58's six pieces, of level `hero_level`, strikes down a creature of
/// `level` on bronze's scale (`level_on_bronze`, `fight::Rules::on_bronze`, `0x5522D0`) that would
/// flee it wounded (`0x4E1061`–`0x4E108F`): the hero's level and twice the difficulty's index,
/// and 2, at least the creature's.
pub fn struck_down(hero_level: u32, difficulty: Difficulty, level_on_bronze: u32) -> bool {
    let d = u32::try_from(difficulty.index()).unwrap_or(0);
    hero_level + 2 * d + 2 >= level_on_bronze
}

/// How far beyond the hero a target of its attack stands for set 60's cages (`0x4E073F`, the
/// distance above 200), how many cages hold it, and the plant cage's level they hold by
/// (`0x4E07F4`–`0x4E09D1`: ten objects 849 by the event `0x49` of the spell 40's record at the
/// level 2).
pub const BINDS_BEYOND: f32 = 200.0;
pub const BIND_CAGES: u32 = 10;
pub const BIND_LEVEL: u32 = 2;

/// The marks of the casters among a target that set 60 cages (`0x4E07DD`: the mark's bits
/// `0x25`).
const BINDS_MARKS: u16 = 0x25;

/// Whether set 60's cages take a target: a ranged fighter, with a bow or a crossbow in a hand
/// (`ranged`, `0x54A2A0`), a creature of type `creature` whose mark has a bit of
/// [`BINDS_MARKS`] ([`casts::mark`]), or a magician of a script's spell (`spell`, `+0x2B6`).
pub fn bindable(ranged: bool, creature: u32, spell: u8) -> bool {
    ranged || casts::mark(creature) & BINDS_MARKS != 0 || spell != 0
}

/// The per cent of the attacks of the hero of set 60's flag ([`crate::set_bonuses::BINDS`]) that
/// cage their target: `⌊30·D⌋`, 30 on bronze to 70 on niobium (`0x4E074A`–`0x4E07A5`, the float
/// 30 at `0x890F18`).
pub fn bind_chance(difficulty: Difficulty) -> u32 {
    crate::fight::whole_part(30.0 * crate::set_bonuses::factor(difficulty))
}

/// Whether the hero of set 60's flag cages the target of an attack it starts in melee (the AI's
/// state 4, its sub-state 0, `0x4E06FD`): the target farther than [`BINDS_BEYOND`] and
/// [`bindable`], and `roll` (`rand() % 100`) below [`bind_chance`].
pub fn binds(distance: f32, bindable: bool, roll: u32, difficulty: Difficulty) -> bool {
    distance > BINDS_BEYOND && bindable && roll < bind_chance(difficulty)
}

/// Whether a creature fighting the hero flees (`0x4E0300`): at a third of its `health`'s most or
/// less, within 199 of the hero, no `boss` (`+0x1F4` bit `0x80000`) nor of the classes 1 and 5,
/// not fled yet in this fight, a levelled one counting as fled ([`Mind::levelled`]), while its
/// target makes no art nor spell (`makes`: its AI's state 11 or 6, or its action 4 or 8 to 15,
/// `0x4E0FB0`–`0x4E1020`; a plain strike, the action 3, refuses none, #2497), in one case of
/// eight a tick (`roll` of 0 to 7, `rand() & 7` at `0x4E0F67`; docs/re/fight.md, "Melee: the
/// AI's state 4").
pub(super) fn flees(
    (current, most): (u32, u32),
    distance: f32,
    mind: &Mind,
    (makes, boss): (bool, bool),
    roll: u32,
) -> bool {
    current * 3 <= most
        && distance <= FLEES_WITHIN
        && !boss
        && !matches!(mind.class, 1 | 5)
        && !mind.fled
        && !makes
        && roll == 0
}

/// Whether a creature fighting in melee dodges at a decision of its sub-state 6, its dodge's bit
/// just flipped ([`Mind::pursue`]; docs/re/fight.md, "Melee: the AI's state 4"): the bit set,
/// its target `distance` from it nearer than [`DODGES_WITHIN`] (rounded to the nearest), the type
/// [`DODGES_BY_COIN`] then by a coin of 1 (`rand() % 2`, spent whatever follows), its target's
/// level `target_level` [`DODGES_BELOW`] or more above its own, and its target making no art nor
/// spell (`makes`, as [`flees`] asks; `0x4E0CB8`–`0x4E0DBC`).
pub(super) fn dodges(
    mind: &Mind,
    (distance, target_level, makes): (f32, u32, bool),
    rng: &mut impl Dice,
) -> bool {
    if !mind.dodge_bit || distance.round() >= DODGES_WITHIN {
        return false;
    }
    if mind.creature == DODGES_BY_COIN && rng.below(2) != 1 {
        return false;
    }
    target_level >= mind.level + DODGES_BELOW && !makes
}

/// Where a struck creature at `here` runs off to from its target at `from` (the flight's order
/// `0x539F60(0)`, [`Mind::runs_off_struck`]; docs/re/ai.md, "Foes among the creatures"), and a
/// wounded one flees to (`0x4E115F`–`0x4E126E`; docs/re/fight.md, "Melee: the AI's state 4",
/// #4422): 700 beyond its place along the line from its target where it stands 10 to 1,000 off,
/// else a point within 400 of itself along each axis (`rand() % 801 − 400`).
pub fn runs_off(here: Spot, from: Spot, rng: &mut impl Dice) -> Spot {
    let away = here - from;
    if (RUNS_OFF_ALONG.0..=RUNS_OFF_ALONG.1).contains(&away.length()) {
        here + away.unit() * RUNS_OFF_FOR
    } else {
        about(here, RUNS_OFF_ABOUT, rng)
    }
}

/// A point within `within` of `at` along each axis, at random.
pub(super) fn about(at: Spot, within: i32, rng: &mut impl Dice) -> Spot {
    let mut offset = || {
        let span = u32::try_from(2 * within + 1).unwrap_or(1);
        let d = i32::try_from(rng.below(span)).unwrap_or(within) - within;
        f32::from(i16::try_from(d).unwrap_or(0))
    };
    at + Spot::new(offset(), offset())
}
