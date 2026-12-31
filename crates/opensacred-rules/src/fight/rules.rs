//! The fight's rules of the balance ([`Rules`]'s methods; docs/re/fight.md): how the difficulty
//! hardens a creature hostile to the hero ([`Hardened`]), its values by its type, level and rank,
//! and the factors of the arts, the guns and the creatures' specials that the balance gives.

use super::*;

/// The base spell level of a creature that is no player's and lacks the art (`0x580A10`,
/// docs/re/arts.md, "A creature's arts"): `⌊level / 5⌋ + 1`.
pub fn creature_spell_base(level: u32) -> u32 {
    level / 5 + 1
}

impl Rules {
    /// The level at which a creature that is no player's and lacks a spell makes it, as every
    /// creature's spells do (`0x580A10`, docs/re/ai.md, "The creatures' spells"):
    /// [`creature_spell_base`], times `SpellFakBoss` for a boss and `SpellFakChamp` for a
    /// champion, truncated.
    pub fn creature_spell_level(&self, level: u32, rank: Rank) -> u32 {
        let factor = match rank {
            Rank::Boss => self.spell_ranks[0],
            Rank::Champion => self.spell_ranks[1],
            Rank::Common | Rank::Levelled => 1.0,
        };
        whole_f64(f64::from(creature_spell_base(level)) * f64::from(factor))
    }

    /// The factor of the damage of a creature's spell of the level `level` (`0x56A800`):
    /// `MagieAll` at `5L − 2` by the bands of `AllOverLv`, with the quirk of the weapons' factor
    /// (`0x56A890`): 0.597 at the level 1, 0.79 at 5, toward 0.76 above.
    pub fn creature_spell_damage(&self, level: u32) -> f64 {
        self.magic.factor((5 * level).saturating_sub(2))
    }

    /// The rate of a creature's regeneration (`0x562730`): an NPC's `RegInFight`; the hero's
    /// `RegInFight` in the fight, the nearest hostile of its look (`hostile`, its distance, if one
    /// is found) within [`in_fight_within`] of whether it holds a `ranged` weapon, `RegEnemyNear`
    /// within 1,000, else `RegNoEnemy`.
    pub fn regeneration_rate(&self, hero: bool, hostile: Option<f32>, ranged: bool) -> f32 {
        let [fighting, near, alone] = self.regeneration;
        match hostile {
            _ if !hero => fighting,
            Some(distance) if distance < in_fight_within(ranged) => fighting,
            Some(distance) if distance <= ENEMY_NEAR => near,
            _ => alone,
        }
    }
}

/// How the difficulty hardens a creature hostile to the hero as its stats are recomputed
/// (`0x5796A0`, at `0x579B27`; docs/re/fight.md, "The difficulty"; #1125): on platinum and on
/// niobium its attribute 3 is 1.5 and 2 times its type's, its attack speed and its pace start from
/// 170 and 160, and 200 and 190, and its regeneration value is 1.5 and 1 times its attribute 3,
/// in place of twice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Hardened {
    #[default]
    No,
    Platinum,
    Niobium,
}

impl Hardened {
    /// How `difficulty` hardens a hostile creature.
    pub fn on(difficulty: Difficulty) -> Self {
        match difficulty {
            Difficulty::Platinum => Self::Platinum,
            Difficulty::Niobium => Self::Niobium,
            _ => Self::No,
        }
    }

    /// The attribute 3 of the type's `b3`: 1.5 times it on platinum, truncated, twice on niobium.
    pub(super) fn attribute(self, b3: u32) -> u32 {
        match self {
            Self::No => b3,
            Self::Platinum => whole_f64(f64::from(b3) * 1.5),
            Self::Niobium => 2 * b3,
        }
    }

    /// The attack speed and the pace that the recomputation starts from, where it sets them.
    pub(super) fn speeds(self) -> Option<(f32, f32)> {
        match self {
            Self::No => None,
            Self::Platinum => Some((170.0, 160.0)),
            Self::Niobium => Some((200.0, 190.0)),
        }
    }

    /// The regeneration value of the grown attribute 3 `a3`: twice it, 1.5 times on platinum,
    /// truncated, once on niobium.
    pub(super) fn regeneration(self, a3: u32) -> u32 {
        match self {
            Self::No => 2 * a3,
            Self::Platinum => 3 * a3 / 2,
            Self::Niobium => a3,
        }
    }
}

/// The factor of the eiterblume's spit's damages (the float `0x890820`, in `0x4E5C7A`).
pub(super) const EITERBLUME_SPIT: f32 = 0.8;
/// The factor of its spinneling's spit's damages (the float `0x890670`, in `0x4E5C7A`).
pub(super) const SPINNELING_SPIT: f32 = 0.5;

impl Rules {
    /// The rules of the balance `balance` on bronze, the original's values where it lacks them
    /// (the health's factors 1).
    pub fn of(balance: Option<&Balance>) -> Self {
        Self::at(balance, Difficulty::Bronze)
    }

    /// A sector's levels `values` raised by the difficulty's additions, as `CreateNPC` and
    /// `FillSector` take them (`0x48440E`, `0x47CEEF`, docs/re/spawning.md): the lowest by
    /// `OffLevel` and the highest by `LevelKap` of its column, both 0 on bronze; a bound of 0, which
    /// a sector without levels has, stays.
    pub fn raised(&self, values: &SpawnValues) -> SpawnValues {
        let raise = |bound: u32, by: u32| {
            if bound > 0 {
                bound.saturating_add(by)
            } else {
                0
            }
        };
        SpawnValues {
            lowest: raise(values.lowest, self.ranks.off),
            highest: raise(values.highest, self.ranks.cap),
            ..*values
        }
    }

    /// The level that a script's `CreateObj` makes an item at for a hero of level `hero` in a
    /// sector of the levels `values` (`0x487B8A`…`0x487CA6`, docs/re/netscript.md, "The items'
    /// levels"): the hero's level held at most at the sector's highest and then at least at its
    /// lowest, each raised by the difficulty's addition (`OffLevel` to the lowest, `LevelKap` to
    /// the highest, 0 on bronze) and then by its per cent `OffLevelProz`, truncated, so that the
    /// lowest prevails; the hero's level itself in a sector without levels or of a highest of 0.
    pub fn script_level(&self, hero: u32, values: Option<&SpawnValues>) -> u32 {
        let Some(values) = values.filter(|values| values.highest > 0) else {
            return hero;
        };
        let (lowest, highest) = self.item_bounds(values);
        hero.min(highest).max(lowest)
    }

    /// A sector's levels `values` as the items that the scripts and the containers make take them
    /// (`0x487B8A`, `0x5D58A7`): the lowest raised by `OffLevel` and the highest by `LevelKap` of
    /// the difficulty's column (0 on bronze), each then by its per cent `OffLevelProz`, truncated.
    pub(super) fn item_bounds(&self, values: &SpawnValues) -> (u32, u32) {
        let per_cent = whole(self.scale[1]);
        let scaled = |bound: u32| {
            bound.saturating_add(
                u32::try_from(u64::from(bound) * u64::from(per_cent) / 100).unwrap_or(u32::MAX),
            )
        };
        (
            scaled(values.lowest.saturating_add(self.ranks.off)),
            scaled(values.highest.saturating_add(self.ranks.cap)),
        )
    }

    /// The level that the item maker of a container's contents makes an item at for the hero of
    /// level `hero`, the container standing in a sector of the levels `values` (`0x5D57C0`,
    /// docs/re/containers.md, "The contents"): a roll `R(H, ⌊1.05·H⌋)`, the factor the float a
    /// little below 1.05, held at most at a bound. In a sector of levels the bound is the greater
    /// of its lowest and of the least of 1 and its highest, both raised as [`Self::item_bounds`]
    /// raises them, so that the lowest bounds the level (**confirmed** in the running original,
    /// #2858: a hero of level 30 made a chest's items at 1 in the sector 50,39 of the levels 1 to
    /// 4 and at 18 in the sector 97,10 of 18 to 31); in a sector without levels, or of a highest of
    /// 0, the bound is a roll of its own as the first, drawn before it.
    pub fn contained_level(
        &self,
        hero: u32,
        values: Option<&SpawnValues>,
        dice: &mut impl Dice,
    ) -> u32 {
        let roll = |dice: &mut _| {
            let most = truncated(f64::from(NEAR_HERO) * f64::from(hero));
            let level = crate::drops::between(i64::from(hero), most, dice);
            u32::try_from(level).unwrap_or(hero)
        };
        let bound = match values.filter(|values| values.highest > 0) {
            Some(values) => {
                let (lowest, highest) = self.item_bounds(values);
                highest.min(1).max(lowest)
            }
            None => roll(dice),
        };
        roll(dice).min(bound)
    }

    /// The level that a quest's reward (`Gewinn`) makes its item at for the hero of level `hero`
    /// standing in a sector of the levels `values` (`0x4AC940` at `0x4AD8CB`…`0x4ADA15`): the
    /// bound 1, or in a sector of levels the greater of its lowest and of the least of 1 and its
    /// highest, both raised as [`Self::item_bounds`] raises them, as a container's
    /// ([`Self::contained_level`]); the bound scaled by the difficulty with a survival counter of 0
    /// (`0x552230(b, 0)`); then the roll `R(H, ⌊1.05·H⌋)` held at most at it. So on bronze the item
    /// is at most at the sector's lowest, and at 1 in a sector without levels (#2872).
    pub fn reward_level(
        &self,
        hero: u32,
        values: Option<&SpawnValues>,
        dice: &mut impl Dice,
    ) -> u32 {
        let bound = values
            .filter(|values| values.highest > 0)
            .map_or(1, |values| {
                let (lowest, highest) = self.item_bounds(values);
                highest.min(1).max(lowest)
            });
        let bound = played_level(bound, Played::default(), self);
        let most = truncated(f64::from(NEAR_HERO) * f64::from(hero));
        let roll = crate::drops::between(i64::from(hero), most, dice);
        u32::try_from(roll).unwrap_or(hero).min(bound)
    }

    /// The level that a container's gold is made for, of the hero of level `hero` standing in a
    /// sector of the levels `values` (`0x4A0CE5`): the hero's level held at most at the sector's
    /// highest raised by `LevelKap` (not by `OffLevelProz`), the hero's own in a sector without
    /// levels or of a highest of 0.
    pub fn gold_level(&self, hero: u32, values: Option<&SpawnValues>) -> u32 {
        values
            .filter(|values| values.highest > 0)
            .map_or(hero, |values| {
                hero.min(values.highest.saturating_add(self.ranks.cap))
            })
    }

    /// The level of a horse that a trader's stock makes again (`0x537270`), for a hero of level
    /// `hero` in a sector of the levels `values`: the hero's level held at least at the sector's
    /// lowest raised by `OffLevel` and at most at its highest raised by `LevelKap`, else the
    /// hero's plus the roll `roll` (`rand() & 1`, 0 or 1); the hero's level itself in a sector
    /// of no lowest or no highest.
    pub fn restock_level(&self, hero: u32, values: Option<&SpawnValues>, roll: u32) -> u32 {
        let Some(values) = values.filter(|values| values.lowest > 0 && values.highest > 0) else {
            return hero;
        };
        let lowest = values.lowest.saturating_add(self.ranks.off);
        let highest = values.highest.saturating_add(self.ranks.cap);
        if hero < lowest {
            lowest
        } else if hero > highest {
            highest
        } else {
            hero + roll
        }
    }

    /// The difficulty's factor of a creature's attack and defence (`ProzAW`) as the getters of a
    /// creature not a hero give them (`0x56AA10`, `0x56AA90`), 0.65 on bronze.
    pub fn creatures_aw(&self) -> f32 {
        self.difficulty[0]
    }

    /// The factors by which the getters of a creature's attack and defence (`0x56AA10`,
    /// `0x56AA90`) give them, of the rank `rank`: [`Self::creatures_aw`] times its rank's
    /// ([`Rank::fight`]), which the creature's own values leave to the strike's resolution.
    pub fn getters(&self, rank: Rank) -> [f32; 2] {
        rank.fight(self).map(|factor| self.creatures_aw() * factor)
    }

    /// The most damage that a creature of level `level` deals a player in a strike (`0x56B130`
    /// at `0x56DA04`…`0x56DA9F`): `(6·(E + 9))^1.5 · 0.32258 · m`, `E` its level on bronze's scale
    /// ([`Rules::on_bronze`]) and `m` the difficulty's share ([`CAPS`]), on the x87 unit.
    pub fn player_cap(&self, level: u32) -> f64 {
        let e = f64::from(self.on_bronze(level));
        (CAP_LEVEL_TIMES * (e + CAP_LEVEL_PLUS)).powf(CAP_POWER)
            * f64::from(CAP_FACTOR)
            * f64::from(self.cap)
    }

    /// The level `E` of a creature of level `level` on bronze's scale ([`level_on_bronze`]) by
    /// the difficulty's `BaseOffLevel` and `OffLevelProz`; `L` itself on bronze.
    pub fn on_bronze(&self, level: u32) -> u32 {
        level_on_bronze(level, self.scale.map(f64::from))
    }

    /// The rules of the balance `balance` on `difficulty`: the values of its rows of six by the
    /// difficulty's column (`0x94E7C8`, docs/re/fight.md), the cap of the experience by the
    /// difficulty itself; the original's bronze values where the balance lacks them, but for the
    /// fade's start levels, which the difficulty picks out of the row on file.
    pub fn at(balance: Option<&Balance>, difficulty: Difficulty) -> Self {
        let default = Self::default();
        let Some(b) = balance else {
            return Self {
                hardened: Hardened::on(difficulty),
                of: difficulty,
                start_levels: start_levels(difficulty, |i| START_LEVELS[i]),
                ..default
            };
        };
        let column = difficulty.column();
        let hardened = Hardened::on(difficulty);
        let points = (1..=5)
            .map(|i| Some((b.f32(&format!("HP_s{i}"))?, b.f32(&format!("HP_w{i}"))?)))
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
        let named = |names: [&str; KINDS], or: [f32; KINDS]| {
            let mut values = or;
            for (value, name) in values.iter_mut().zip(names) {
                *value = b.f32(name).unwrap_or(*value);
            }
            values
        };
        Self {
            points,
            factor: b.row_f32("ProzHP", column).unwrap_or(1.0),
            stat_offset: b.f32("BalStatOff").unwrap_or(default.stat_offset),
            damage_divisors: named(
                ["BalCharPD", "BalCharFD", "BalCharMD", "BalCharGD"],
                default.damage_divisors,
            ),
            resistance_divisors: named(
                ["BalCharPR", "BalCharFR", "BalCharMR", "BalCharGR"],
                default.resistance_divisors,
            ),
            resistances: named(
                [
                    "BalanceResPh",
                    "BalanceResFe",
                    "BalanceResMa",
                    "BalanceResGi",
                ],
                default.resistances,
            ),
            balance: [
                b.f32("BalanceDmg").unwrap_or(1.0),
                b.f32("BalanceRes").unwrap_or(1.0),
            ],
            experience: [
                b.row_f32("ProzExp", column).unwrap_or(1.0),
                b.f32("UnterExpAnteil").unwrap_or(0.85),
                b.f32("UnterExpVoll").unwrap_or(1.0),
                b.f32("ObereEXPVoll").unwrap_or(1.1),
            ],
            difficulty: [
                b.row_f32("ProzAW", column).unwrap_or(0.65),
                b.row_f32("ProzDmg", column).unwrap_or(0.9),
                b.row_f32("ProzRes", column).unwrap_or(1.0),
            ],
            cap: CAPS[difficulty.index()],
            scale: ["BaseOffLevel", "OffLevelProz"].map(|name| {
                b.row_i32(name, column)
                    .and_then(|v| i16::try_from(v).ok())
                    .map_or(0.0, f32::from)
            }),
            regeneration: {
                let mut rates = default.regeneration;
                for (rate, name) in
                    rates
                        .iter_mut()
                        .zip(["RegInFight", "RegEnemyNear", "RegNoEnemy"])
                {
                    if let Some(value) = b.i32(name).and_then(|v| i16::try_from(v).ok()) {
                        *rate = f32::from(value);
                    }
                }
                rates
            },
            curves: Curves::of(b),
            effects: EffectCurves::of(b),
            // The cap by the difficulty itself, bronze's first, none above gold's (0).
            level_cap: match difficulty.index() {
                index @ 0..=2 => b
                    .row_i32("LevelKap", index)
                    .and_then(|v| i16::try_from(v).ok())
                    .map_or(default.level_cap, f32::from),
                _ => 0.0,
            },
            start_levels: start_levels(difficulty, |i| {
                b.row_i32("StartLevMulti", i)
                    .and_then(|v| i16::try_from(v).ok())
                    .map_or(START_LEVELS[i], f32::from)
            }),
            skill_levels: SKILL_LEVELS
                .iter()
                .enumerate()
                .map(|(i, &or)| {
                    b.i32(&format!("skilllearn{}", i + 1))
                        .and_then(|v| u32::try_from(v).ok())
                        .unwrap_or(or)
                })
                .collect(),
            ranks: Ranks::of(b, column),
            range: {
                let [least, most, share] = default.range;
                let distance = |name, or| {
                    b.i32(name)
                        .and_then(|v| i16::try_from(v).ok())
                        .map_or(or, f32::from)
                };
                [
                    distance("FernAWMin", least),
                    distance("FernAWMax", most),
                    b.f32("FernAWProz").unwrap_or(share),
                ]
            },
            bands: Bands::of(b, "WaffenAll", &default.bands),
            magic: Bands::of(b, "MagieAll", &default.magic),
            spell_ranks: [
                b.f32("SpellFakBoss").unwrap_or(default.spell_ranks[0]),
                b.f32("SpellFakChamp").unwrap_or(default.spell_ranks[1]),
            ],
            multi_shot: b.f32("Multipfeil").unwrap_or(default.multi_shot),
            geschick: b.f32("BalanceGeschick").unwrap_or(default.geschick),
            daemon_damage: b.f32("DaemonDamageBonus").unwrap_or(default.daemon_damage),
            daemon_brake: b.f32("Kampfdaemonbremse").unwrap_or(default.daemon_brake),
            terror_base: b.i32("SchreckenBase").unwrap_or(default.terror_base),
            dragon_fire: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("dragonfire_dmg_{}", kinds[k]))
                        .unwrap_or(default.dragon_fire[k])
                })
            },
            dryad_ghost: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("dryadghost_dmg_{}", kinds[k]))
                        .unwrap_or(default.dryad_ghost[k])
                })
            },
            spit: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("spiderpuke_dmg_{}", kinds[k]))
                        .unwrap_or(default.spit[k])
                })
            },
            shaddar_slave: {
                let kinds = ["ph", "fi", "ma", "po"];
                std::array::from_fn(|k| {
                    b.f32(&format!("shaddar_slave_dmg_{}", kinds[k]))
                        .unwrap_or(default.shaddar_slave[k])
                })
            },
            shaddar_slave_speed: b
                .f32("shaddar_slave_speed")
                .unwrap_or(default.shaddar_slave_speed),
            spawn_weapon: [
                b.f32("SpawnWeaponMin").unwrap_or(default.spawn_weapon[0]),
                b.f32("SpawnWeaponMax").unwrap_or(default.spawn_weapon[1]),
            ],
            rare: b
                .effect_chances
                .iter()
                .map(|chance| (chance.effect, [chance.a, chance.b, chance.most]))
                .collect(),
            tollwut: b.f32("TollwutFactor").unwrap_or(default.tollwut),
            painkiller: b.f32("Painkiller").unwrap_or(default.painkiller),
            leech_factor: std::array::from_fn(|i| {
                b.row_f32("Leechfactor", i)
                    .unwrap_or(default.leech_factor[i])
            }),
            leech_with_distance: b
                .i32("LeechWithDist")
                .map_or(default.leech_with_distance, |on| on != 0),
            exchange: {
                let mut prices = default.exchange;
                for (k, price) in prices.iter_mut().enumerate() {
                    if let Some(value) = b
                        .i32(&format!("lotto{}", k + 2))
                        .and_then(|v| u32::try_from(v).ok())
                    {
                        *price = value;
                    }
                }
                prices
            },
            riding: {
                let mut values = default.riding;
                for (value, name) in
                    values
                        .iter_mut()
                        .zip(["ReitenSkOff", "ReitenSKLev", "ReitenSKMW"])
                {
                    if let Some(read) = b.i32(name).and_then(|v| i16::try_from(v).ok()) {
                        *value = f32::from(read);
                    }
                }
                values
            },
            stands_off: b
                .i32("SleepIdleSetIdleChance")
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(default.stands_off),
            guns: {
                let [(pistols, pistols_falloff), (muskets, muskets_falloff)] = default.guns;
                [
                    (
                        b.f32("HandGunRange").unwrap_or(pistols),
                        b.f32("HandGunFalloff").unwrap_or(pistols_falloff),
                    ),
                    (
                        b.f32("RifleRange").unwrap_or(muskets),
                        b.f32("RifleFalloff").unwrap_or(muskets_falloff),
                    ),
                ]
            },
            min_level_factor: b
                .f32("MinLevelFactor")
                .filter(|&v| v > 0.0)
                .unwrap_or(default.min_level_factor),
            longevity_combat: b
                .f32("LongivityCombatFactor")
                .unwrap_or(default.longevity_combat),
            skills: default.skills,
            hardened,
            of: difficulty,
        }
    }

    /// `Balance.bin`'s `MinLevelFactor` (`0xAD55AC`, default `0.8`).
    pub fn min_level_factor(&self) -> f32 {
        self.min_level_factor
    }

    /// `Balance.bin`'s `LongivityCombatFactor` (`0xAD56B0`, default `0.5`).
    pub fn longevity_combat(&self) -> f32 {
        self.longevity_combat
    }

    /// `Balance.bin`'s `Painkiller` per cent as a multiplier (`Balance.bin +0x12B8`, default
    /// `1.0` for `100.0`, [`painkiller`]).
    pub fn painkiller_factor(&self) -> f32 {
        self.painkiller * 0.01
    }

    /// `Balance.bin`'s `TollwutFactor` multiplier (`Balance.bin +0x1268`, default `1.0`,
    /// [`wounded`]).
    pub fn tollwut_factor(&self) -> f32 {
        self.tollwut
    }

    /// These rules under the hero's table `hero`: its skill slots, and its levels that open one
    /// more skill where it names them, the balance's where not.
    #[must_use]
    pub fn with_hero(self, hero: &hero::Hero) -> Self {
        Self {
            skill_levels: hero.skills.opens_at.clone().unwrap_or(self.skill_levels),
            skills: hero.skills.clone(),
            ..self
        }
    }

    /// The hero's skill slots of the rules' own table ([`Rules::with_hero`]).
    pub fn skills(&self) -> &hero::Skills {
        &self.skills
    }

    /// The skills that the learning mode offers ([`hero::Skills::offered`]).
    pub fn offered(&self) -> usize {
        usize::try_from(self.skills.offered).unwrap_or(usize::MAX)
    }

    /// The chance in 1,000 at a tick that a creature of another type than the dash's stands off
    /// from its target, a player's hero held by a knock-back (`SleepIdleSetIdleChance`, 20 in
    /// GOG 2.28's balance; `0x4E066C`–`0x4E069B`, docs/re/ai.md, "A held creature", #4147).
    pub fn stands_off(&self) -> u32 {
        self.stands_off
    }

    /// The full-damage range and fall-off rate `(range, falloff)` for a gun of `family`
    /// ([`PISTOLS_FAMILY`] or [`MUSKETS_FAMILY`]; `HandGunRange`/`HandGunFalloff`,
    /// `RifleRange`/`RifleFalloff`), or `None` for any other family.
    pub fn gun_range_falloff(&self, family: u8) -> Option<(f32, f32)> {
        match family {
            PISTOLS_FAMILY => Some(self.guns[0]),
            MUSKETS_FAMILY => Some(self.guns[1]),
            _ => None,
        }
    }

    /// The guns' fall-off of a strike at `distance` world units from its target, by the items'
    /// values `hands` of its attacker's left hand and its right ([`Holds::hands`];
    /// `0x56D219`–`0x56D47A`): the right hand's factor, then the left's, each
    /// `r/(max(d − r, 0)·f + r)` on the distance rounded to the nearest whole, `r` and `f` its
    /// family's range and fall-off, for a weapon of [`PISTOLS_FAMILY`] or [`MUSKETS_FAMILY`], 1
    /// for any other hand ([`Blow::falloff`]).
    pub fn gun_falloff(&self, hands: &[Option<ItemValues>; 2], distance: f32) -> [f64; 2] {
        let distance = f64::from(distance.round());
        [hands[1], hands[0]].map(|held| {
            let Some((range, falloff)) = held.and_then(|v| self.gun_range_falloff(v.family)) else {
                return 1.0;
            };
            let range = f64::from(range);
            range / ((distance - range).max(0.0) * f64::from(falloff) + range)
        })
    }

    /// The combat master's exchange's price of `runes` runes (`0xAD4B2C`'s word by the count): 0
    /// below two, which the button does not light for, the balance's `lotto2` to `lotto4` for two
    /// to four.
    pub fn exchange_price(&self, runes: usize) -> u32 {
        runes
            .checked_sub(2)
            .and_then(|k| self.exchange.get(k))
            .copied()
            .unwrap_or(0)
    }

    /// The parameters `[a, b, most]` of the rare effect `effect`: the balance's, else [`RARE`].
    pub fn rare(&self, effect: u32) -> [f32; 3] {
        self.rare
            .iter()
            .find(|&&(listed, _)| listed == effect)
            .map_or(RARE, |&(_, parameters)| parameters)
    }

    /// The difficulty the rules are of.
    pub fn difficulty(&self) -> Difficulty {
        self.of
    }

    /// How the difficulty hardens a creature, `hostile` to the hero or not: none that is not.
    pub fn hardened(&self, hostile: bool) -> Hardened {
        if hostile { self.hardened } else { Hardened::No }
    }

    /// The factor of the Dark Elf's traps' strikes, the bomb's, the pentagram's and the poison's
    /// (`0x5ABD80` at `0x5AC6E9` to `0x5AC7A3`), and of their tooltip (`0x589737`), of a creature
    /// of the skills `skills`, its third attribute `a2` and the points spent on it `spent`, which
    /// the attribute holds already and which the original adds again (`0x5A03B0`, the stats'
    /// byte `+0x1E`): the curves of its skills 2 and 26 summed times the float 0.01, stored as a
    /// float, plus `(spent + a2)` over `BalanceGeschick`, plus 1, stored as a float.
    pub fn trap_factor(&self, skills: &[(u8, u32)], (a2, spent): (f32, u8)) -> f32 {
        let level = |skill: u8| {
            skills
                .iter()
                .find(|&&(id, _)| id == skill)
                .map_or(0, |&(_, at)| at)
        };
        let curves = stored(
            (f64::from(curve(self.curves.damage, level(2)))
                + f64::from(curve(self.curves.traps, level(26))))
                * HUNDREDTH,
        );
        stored(
            (f64::from(spent) + f64::from(a2)) / f64::from(self.geschick) + f64::from(curves) + 1.0,
        )
    }

    /// The factor of the whole value of the Gladiator's 1016's effect, of a creature of the
    /// skills `skills` and the attribute `a0` `strength` (`0x4FF0B0` at `0x500203`): one plus a
    /// hundredth of the damage multipliers' curve at the level of its skill 2 plus `strength`
    /// over `BalanceGeschick`, at 53 bits (`opensacred_rules::arts::glance`).
    pub fn glance_factor(&self, skills: &[(u8, u32)], strength: f32) -> f64 {
        let level = skills
            .iter()
            .find(|&&(skill, _)| skill == 2)
            .map_or(0, |&(_, at)| at);
        f64::from(curve(self.curves.damage, level)) * HUNDREDTH
            + f64::from(strength) / f64::from(self.geschick)
            + 1.0
    }

    /// The element that a weapon of each kind's most damage `most` shows in hand
    /// (`crate::arrows::weapon_element`), by the balance's `SpawnWeaponMin` and `SpawnWeaponMax`.
    pub fn weapon_element(&self, most: [f32; 4]) -> Option<(crate::arrows::Element, f32)> {
        crate::arrows::weapon_element(most, self.spawn_weapon)
    }

    /// The damages that a skeleton warrior of the level `level` gives the head it throws off
    /// (`crate::undead::head_damage`), by the balance's `SpawnWeaponMin` and `SpawnWeaponMax`.
    pub fn head_damage(
        &self,
        level: u32,
        dice: &mut impl crate::spawning::Dice,
    ) -> [[f32; 2]; KINDS] {
        crate::undead::head_damage(level, self.spawn_weapon, dice)
    }

    /// The damages of the four kinds of a dragon's fire on the ground (923, `0x5AF75D`): each
    /// kind's `dragonfire_dmg_*` times one plus a hundredth of the damage multipliers' curve at the
    /// level `skill_2` of the dragon's skill 2, times its level `level` plus 9, truncated and held
    /// to 65,534, at 53 bits.
    pub fn ground_fire_damages(&self, level: u32, skill_2: u32) -> [f32; 4] {
        self.object_damages(self.dragon_fire, level, skill_2)
    }

    /// The damages of the four kinds of a dryad ghost's strike (1162, `0x5B17AB`): as a dragon's
    /// fire on the ground's ([`Self::ground_fire_damages`]) of `dryadghost_dmg_*`, at the level
    /// of its object's first word, 0 for a fill's ghost, and the skill 2 of its dummy 1249: 18
    /// physical and 22 fire at a skill of 0.
    pub fn dryad_ghost_damages(&self, skill_2: u32) -> [f32; 4] {
        self.object_damages(self.dryad_ghost, 0, skill_2)
    }

    /// The damages of the four kinds of a hunting slave's strike of the last fight (921,
    /// `0x5AF593`; #2919): each kind's `shaddar_slave_dmg_*` rounded down, 100 each.
    pub fn slave_damages(&self) -> [f32; 4] {
        self.shaddar_slave.map(f32::floor)
    }

    /// A slave's wandering speed in the flight's units a second (`shaddar_slave_speed` rounded
    /// down, `0x7AA6F0`), 85.
    pub fn slave_speed(&self) -> f32 {
        self.shaddar_slave_speed.floor()
    }

    /// The damages of the four kinds of a creature's spit (880, `0x4E5C7A`; #2099): each kind's
    /// `spiderpuke_dmg_*` times the spitter's level `level`, times one plus its dexterity
    /// `dexterity` over `BalanceGeschick`, times one plus a hundredth of the damage multipliers'
    /// curve at the level `skill_2` of its skill 2; the eiterblume's (186) times
    /// [`EITERBLUME_SPIT`] and its spinneling's (333) times [`SPINNELING_SPIT`]; truncated and held
    /// to 65,534 as the object's strike takes them (`0x5AE93E`).
    pub fn spit_damages(
        &self,
        creature: u32,
        level: u32,
        (dexterity, skill_2): (f32, u32),
    ) -> [f32; 4] {
        let lore = f64::from(curve(self.curves.damage, skill_2)) * HUNDREDTH + 1.0;
        let skill = f64::from(dexterity) / f64::from(self.geschick) + 1.0;
        let kind = match creature {
            186 => f64::from(EITERBLUME_SPIT),
            333 => f64::from(SPINNELING_SPIT),
            _ => 1.0,
        };
        self.spit.map(|base| {
            let value = f64::from(base) * f64::from(level) * skill * lore * kind;
            stored(value.trunc().clamp(0.0, 65_534.0))
        })
    }

    /// Each kind's `per_level` times one plus a hundredth of the damage multipliers' curve at the
    /// level `skill_2`, times `level` plus 9, truncated and held to 65,534, at 53 bits.
    pub(super) fn object_damages(&self, per_level: [f32; 4], level: u32, skill_2: u32) -> [f32; 4] {
        let factor = f64::from(curve(self.curves.damage, skill_2)) * HUNDREDTH + 1.0;
        let reach = f64::from(level) + 9.0;
        per_level.map(|per_level| {
            let value = factor * reach * f64::from(per_level);
            stored(value.trunc().clamp(0.0, 65_534.0))
        })
    }

    /// The curve of the skill `skill` at `level` that the arts' tooltip reads (`0x5893B0`): the
    /// weapon lore's (2), the damage multipliers', and the magic lore's (14); none of another.
    pub fn lore_curve(&self, skill: u8, level: u32) -> Option<f32> {
        match skill {
            2 => Some(curve(self.curves.damage, level)),
            14 => Some(curve(self.curves.magic, level)),
            26 => Some(curve(self.curves.traps, level)),
            _ => None,
        }
    }

    /// The balance's `BalanceGeschick`, over which the attributes add to some arts' factors.
    pub fn geschick(&self) -> f32 {
        self.geschick
    }

    /// The factor of the Daemon's attack speed while an effect keyed by 1097 (`0x449`) holds
    /// (`Kampfdaemonbremse`, `Balance.bin +0x1270`, `0x584FE0`).
    pub fn daemon_brake(&self) -> f32 {
        self.daemon_brake
    }

    /// The terror's per cent that every hero's look has before its items' 852, as the list of
    /// the bonuses tells it (`0x55E5E0` at `0x55F1B6`, #3100): `SchreckenBase/D`, rounded, `D`
    /// the difficulty's factor of the sets ([`Self::terror_threshold`]).
    pub fn terror_base(&self) -> u32 {
        let factor = f64::from(crate::set_bonuses::factor(self.of));
        whole_f64(
            (f64::from(self.terror_base) / factor + 0.5)
                .trunc()
                .max(0.0),
        )
    }

    /// The level on bronze's scale at or below which the look of a hero of level `level`, its
    /// items' effect 852 of `value` ([`TERROR`]), kills a hostile creature at once ([`terrifies`],
    /// `0x5903F0`, read 2026-11-08 for #1125): none without the effect; else the per cent
    /// `⌊v + SchreckenBase/D + 0.5⌋` of its level, rounded, at most 100, `D` the difficulty's
    /// factor of the sets (`set_bonuses::factor`).
    pub fn terror_threshold(&self, value: f32, level: u32) -> u32 {
        if value == 0.0 {
            return 0;
        }
        let factor = f64::from(crate::set_bonuses::factor(self.of));
        let per_cent = (f64::from(self.terror_base) / factor + f64::from(value) + 0.5).trunc();
        let threshold = (per_cent * f64::from(0.01_f32) * f64::from(level) + 0.5).trunc();
        whole_f64(threshold.clamp(0.0, 100.0))
    }

    /// The multi-shot's factor of a shot of `arrows` arrows (`0x56D173`): `Multipfeil` to the
    /// power of the number, 1 for a single arrow.
    pub fn multi_shot(&self, arrows: u32) -> f32 {
        if arrows <= 1 {
            1.0
        } else {
            self.multi_shot
                .powi(i32::try_from(arrows).unwrap_or(i32::MAX))
        }
    }

    /// The factor `share` of a strike (the event's `+0x1C`) of an attacker under the multi-shot
    /// of the whole value `whole` with a ranged weapon in a hand, every strike of its, an arrow's
    /// or a spell's (`0x56D11E`–`0x56D184`; docs/re/fight.md, "The archers"): `share`, 0 or 1
    /// taken as 1, times [`Self::multi_shot`] of its arrows ([`crate::arrows::volley`]).
    pub fn multi_shot_share(&self, share: f32, whole: i32) -> f32 {
        let share = if share == 0.0 || share == 1.0 {
            1.0
        } else {
            share
        };
        share * self.multi_shot(crate::arrows::volley(Some(whole)))
    }

    /// The factor of a creature's level `level` (`0x5658F0`): the first pair of points whose
    /// levels hold it, else the last pair, which the original takes without its test, so that
    /// the factor goes on along the last segment's line above the last point (#418); the pair's
    /// first weight plus the level times its slope, the level taken whole rather than from the
    /// first point (the original's own). 1 without two points. As the client's FPU computes it
    /// (`0x565BF9` to `0x565C2E`): the slope first, then the level and the first weight, in
    /// double precision, the factor stored as a float; in floats throughout, 2.4400005 at level
    /// 216 took a most health of 109,259 to 266,592, where the original's 2.4400003 takes it to
    /// 266,591 (#1449).
    pub(super) fn level_factor(&self, level: f32) -> f32 {
        let pairs = self.points.windows(2);
        let last = pairs.clone().last();
        pairs
            .take(self.points.len().saturating_sub(2))
            .find(|pair| pair[0].0 <= level && level <= pair[1].0)
            .or(last)
            .map_or(1.0, |pair| {
                let ((s0, w0), (s1, w1)) = (pair[0], pair[1]);
                let [s0, w0, s1, w1, level] = [s0, w0, s1, w1, level].map(f64::from);
                stored(w0 + level * ((w1 - w0) / (s1 - s0)))
            })
    }
}

/// Whether a creature of level `level` takes on a hero of level `hero` (`0x542B20`, docs/re/fight.md,
/// "Who fights"): its level on bronze's scale ([`Rules::on_bronze`]) against the hero's, `r` above
/// the threshold `t` ([`levels_ratio`]) by more than 0.04 of `voll − t`: when the hero would earn
/// more than the least experience from it.
pub fn takes_on(level: u32, hero: u32, (anteil, voll): (f32, f32)) -> bool {
    let (r, t) = levels_ratio(level, hero, anteil);
    r > t && (r - t) / (voll - t) > 0.04
}
