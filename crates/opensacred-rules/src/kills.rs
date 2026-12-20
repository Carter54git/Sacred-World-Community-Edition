//! Who a kill's gains go to ([`gains`]): its experience, whose bonuses add to it and the player's
//! statistics' record, as the dying creature's handler sends them (`0x534763`–`0x534D71`;
//! docs/re/fight.md, "Who is sent the experience", "The undead that rise again").

/// The killer of a kill as the dying creature's handler tells it apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Killer {
    /// The local hero.
    Hero,
    /// A follower of the local hero, hired, summoned or raised: of the hero's list `+0x39C`
    /// (`0x4FC900`).
    Follower,
    /// Any other creature.
    Creature,
}

/// Who earns a kill's experience: who the event `0x10D` goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Earner {
    /// The local hero, of the victim's level and its own: its own kill (`0x534C99`), or its
    /// follower's, which goes whole to its master, the follower earning none (`0x534C2E`).
    Hero,
    /// The killer itself, of the victim's level and its own: a creature that follows no player
    /// (`0x534D0B`).
    Killer,
}

/// Whose bonuses add to the hero's experience of a kill (`0x5347DB`–`0x534828`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bonus {
    /// None: a kill that the hero does not earn.
    #[default]
    None,
    /// The hero's: its items' effect 843 by its attributes, its potions' and its sets' shares.
    Hero,
    /// The master's items' effect 843 by the master's attributes and the follower's own
    /// potions', of no sets.
    Master,
}

/// What a kill gives and to whom ([`gains`]); nothing by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gains {
    /// Who earns the victim's experience, none where it rises again.
    pub earner: Option<Earner>,
    /// Whether the victim is worth its experience: one that a black magician raised, of
    /// `+0x1F4` bit `0x100000`, is worth 0, its event still sent (`0x534857`).
    pub worth: bool,
    /// Whose bonuses add to the hero's experience.
    pub bonus: Bonus,
    /// Whether the kill makes the player's statistics' record (`0x424250`, at `0x5348BA`): the
    /// hero's kill or its follower's.
    pub records: bool,
}

/// The gains of a kill by `killer` of a victim that was `raised` by a black magician and that
/// `rises` again, an undead of class 5 whose most health is not 0, which gives nothing at this
/// death (`0x534775`–`0x534786`).
pub fn gains(killer: Killer, raised: bool, rises: bool) -> Gains {
    if rises {
        return Gains::default();
    }
    let (earner, bonus) = match killer {
        Killer::Hero => (Earner::Hero, Bonus::Hero),
        Killer::Follower => (Earner::Hero, Bonus::Master),
        Killer::Creature => (Earner::Killer, Bonus::None),
    };
    Gains {
        earner: Some(earner),
        worth: !raised,
        bonus,
        records: earner == Earner::Hero,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_earns_its_own_kill_with_its_bonuses_and_records_it() {
        let gains = gains(Killer::Hero, false, false);
        assert_eq!(
            gains,
            Gains {
                earner: Some(Earner::Hero),
                worth: true,
                bonus: Bonus::Hero,
                records: true,
            }
        );
    }

    #[test]
    fn a_followers_kill_goes_to_its_master_with_the_masters_items() {
        let gains = gains(Killer::Follower, false, false);
        assert_eq!(gains.earner, Some(Earner::Hero));
        assert_eq!(gains.bonus, Bonus::Master);
        assert!(gains.worth && gains.records);
    }

    #[test]
    fn another_creatures_kill_is_its_own_and_unrecorded() {
        let gains = gains(Killer::Creature, false, false);
        assert_eq!(gains.earner, Some(Earner::Killer));
        assert_eq!(gains.bonus, Bonus::None);
        assert!(gains.worth);
        assert!(!gains.records);
    }

    #[test]
    fn a_raised_victim_is_worth_nothing_and_still_sent() {
        for killer in [Killer::Hero, Killer::Follower, Killer::Creature] {
            let gains = gains(killer, true, false);
            assert!(gains.earner.is_some(), "{killer:?}");
            assert!(!gains.worth, "{killer:?}");
        }
        assert!(gains(Killer::Hero, true, false).records);
    }

    #[test]
    fn an_undead_that_rises_gives_nothing_at_this_death() {
        for killer in [Killer::Hero, Killer::Follower, Killer::Creature] {
            assert_eq!(gains(killer, false, true), Gains::default(), "{killer:?}");
        }
    }
}
