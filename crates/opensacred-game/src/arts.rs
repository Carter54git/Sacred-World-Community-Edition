//! The hero's combat arts (docs/re/arts.md, #506, #507): its template's at a new game
//! (`opensacred_rules::arts::Arts::new_game`), with the times of the arts' records of
//! `tables/arts.ron` shortened by its skills; their regeneration with the game's time at the
//! speeds of its attributes and items; and what the console's `arts` shows and does, as the
//! original's driver does: the list, an art taught as runes teach it, every art ready, and an
//! art's use, which starts the regeneration of every art of its kind as the hero's own making of
//! it does (`making`, #509).

use std::sync::Arc;

use bevy::prelude::*;
use opensacred_data::heroes::HeroArt;
use opensacred_data::tables::{Arts as Tables, Balance};
use opensacred_rules::arts::{Arts, Context, Shortening, Speeds, Table};

use crate::fight::{Base, Experience, Holding};
use crate::hero::Body;

/// The hero's arts, and what teaching one more needs.
#[derive(Resource, Clone, Debug, Default)]
pub struct HeroArts {
    pub arts: Arts,
    /// The hero's creature type, its class's number (`Class::creature`).
    pub kind: u32,
    /// The arts' two tables.
    pub tables: Arc<Tables>,
    /// The hero's skills and their levels with their items' bonuses, in their slots' order
    /// (`fight::hero_skills`).
    pub skills: Vec<(u8, u32)>,
    /// The curves of the skills that shorten the arts' times.
    pub shortening: Shortening,
    /// While a combo runs or its mark holds (`combos::ComboRun`), the times of the arts used,
    /// which go to the combos rather than to the arts' own regeneration (`0x562470`).
    pub combo_uses: Option<Vec<f32>>,
    /// The speeds its arts regenerate at, of the latest tick ([`regenerate`]), over which an
    /// art's tooltip divides its time (`0x5893B0`, #1694).
    pub speeds: Speeds,
}

impl HeroArts {
    /// Whether the art `art` may be made on horseback, the hero holding a ranged weapon (a bow, a
    /// crossbow or a gun) where `bow`, by its own record's flags (a spell's, else a weapon art's;
    /// `0x52FEEB`, [`opensacred_rules::arts::on_horseback`]); an art of no record may.
    pub fn on_horseback(&self, art: u16, bow: bool) -> bool {
        opensacred_rules::arts::on_horseback(self.flags(art), bow)
    }

    /// Whether the launch test refuses the art `art` to the hero holding what is of the class
    /// `class` (`0x546F80(0)`), by its own record's flags: one made with a two-handed weapon
    /// only (`0x51D840`, [`opensacred_rules::arts::refused_one_handed`]).
    pub fn refused_one_handed(&self, art: u16, class: u8) -> bool {
        opensacred_rules::arts::refused_one_handed(self.flags(art), class)
    }

    /// The flags of the art `art`'s own record, a spell's (`+0x90`), else a weapon art's
    /// (`+0x74`); 0 for an art of no record.
    fn flags(&self, art: u16) -> u8 {
        self.tables
            .spells
            .iter()
            .find(|spell| spell.id == art)
            .map(|spell| spell.flags)
            .or_else(|| {
                self.tables
                    .weapon_arts
                    .iter()
                    .find(|weapon| weapon.id == art)
                    .map(|weapon| weapon.flags)
            })
            .unwrap_or(0)
    }

    /// The arts of a new game of the hero of creature type `kind` and skills `skills`, of its
    /// template's `template`; the tables of `tables`, or none where `tables/arts.ron` is lacking
    /// (assets of a converter before #505), the arts then keeping their template's times; the
    /// skills' curves of `balance`, the original's without it.
    pub fn new_game(
        tables: &crate::tables::Tables,
        kind: u32,
        template: &[HeroArt],
        skills: Vec<(u8, u32)>,
        balance: Option<&Balance>,
    ) -> Self {
        let mut hero = Self::loaded(tables, kind, skills, balance);
        hero.arts = Arts::new_game(template, &hero.context());
        hero
    }

    /// A saved hero file's arts (`0x6058A0` → `0x585260`; `Arts::of_hero`), retaining every entry
    /// regardless of `TAUGHT` (bit 0) and recomputing their times from `tables` and `balance`.
    pub fn of_hero(
        tables: &crate::tables::Tables,
        kind: u32,
        arts: &[HeroArt],
        skills: Vec<(u8, u32)>,
        balance: Option<&Balance>,
    ) -> Self {
        let mut hero = Self::loaded(tables, kind, skills, balance);
        hero.arts = Arts::of_hero(arts, &hero.context());
        hero
    }

    /// Builds a [`HeroArts`] shell with `tables`'s `tables/arts.ron` and `balance`'s shortening.
    fn loaded(
        tables: &crate::tables::Tables,
        kind: u32,
        skills: Vec<(u8, u32)>,
        balance: Option<&Balance>,
    ) -> Self {
        let tables = tables.arts().cloned().unwrap_or_else(|e| {
            warn!("arts: {e}");
            Tables::default()
        });
        Self {
            arts: Arts::default(),
            kind,
            tables: Arc::new(tables),
            skills,
            shortening: balance.map(Shortening::of).unwrap_or_default(),
            combo_uses: None,
            speeds: Speeds::default(),
        }
    }

    /// What the stats' recomputation makes the hero's arts' times of.
    fn context(&self) -> Context<'_> {
        Context {
            tables: &self.tables,
            kind: self.kind,
            skills: &self.skills,
            shortening: &self.shortening,
        }
    }

    /// Teaches `art`, below 1000 a spell, by `levels`, as that many runes would, whatever the
    /// hero's class.
    pub fn learn(&mut self, art: u16, levels: u8) -> Result<(), String> {
        let table = opensacred_rules::arts::table_of(art);
        let mut arts = std::mem::take(&mut self.arts);
        let rose = arts.teach(table, art, levels, &self.context());
        self.arts = arts;
        if rose {
            Ok(())
        } else {
            Err(format!("{art} cannot rise by {levels}: 255 at most"))
        }
    }

    /// Reads a rune of `art` for the hero's class (`cItemUpgrade`, `0x5CD100`,
    /// [`Arts::read_rune`]): refused with [`opensacred_rules::arts::Refusal::NotForClass`] where
    /// neither table holds `art` for the hero's class.
    pub fn read_rune(&mut self, art: u16) -> Result<(), opensacred_rules::arts::Refusal> {
        let mut arts = std::mem::take(&mut self.arts);
        let result = arts.read_rune(art, &self.context());
        self.arts = arts;
        result
    }

    /// Every art ready at once (the console's `arts ready`).
    pub fn ready(&mut self) {
        for entry in &mut self.arts.entries {
            entry.remaining = 0.0;
        }
    }

    /// Clears all learned arts and spells (the console's `arts clear`).
    pub fn clear(&mut self) {
        self.arts.entries.clear();
    }

    /// Keeps the hero's skills, its arts' bonuses of its items and sets, their recomputed times
    /// and its regeneration speeds in line with `base`, `level`, `holds`, `effects` and `rules`
    /// (`0x5796A0`, `0x562730`).
    pub fn refit(
        &mut self,
        base: &Base,
        level: u32,
        holds: &opensacred_rules::fight::Holds,
        effects: &[opensacred_rules::fight::Effect],
        rules: &opensacred_rules::fight::Rules,
    ) {
        let skills = crate::fight::hero_skills(base, level, holds);
        let speeds =
            opensacred_rules::fight::arts_speeds_with(base, level, holds, &skills, effects, rules);
        self.refit_with(base, level, holds, skills, speeds);
    }

    /// As [`Self::refit`] using precomputed `skills` and regeneration `speeds` so [`regenerate`]
    /// computes `hero_skills` and `arts_speeds_with` once per tick.
    fn refit_with(
        &mut self,
        base: &Base,
        level: u32,
        holds: &opensacred_rules::fight::Holds,
        skills: Vec<(u8, u32)>,
        speeds: opensacred_rules::arts::Speeds,
    ) {
        if self.speeds != speeds {
            self.speeds = speeds;
        }
        let skills_changed = self.skills != skills;
        if skills_changed {
            self.skills = skills;
        }
        let bonuses = opensacred_rules::fight::art_bonuses(base, level, holds);
        let mut raised = self.arts.clone();
        raised.set_bonuses(&bonuses, self.kind);
        let raised_anew = raised != self.arts;
        if raised_anew {
            self.arts = raised;
        }
        if skills_changed || raised_anew {
            let mut list = std::mem::take(&mut self.arts);
            list.recompute(&self.context());
            self.arts = list;
        }
    }

    /// Whether [`Self::refit_with`] would modify any field of `self`, allowing [`regenerate`] to
    /// skip mutably dereferencing `ResMut<HeroArts>` on idle 10 Hz ticks.
    fn needs_refit(
        &self,
        base: &Base,
        level: u32,
        holds: &opensacred_rules::fight::Holds,
        skills: &[(u8, u32)],
        speeds: opensacred_rules::arts::Speeds,
    ) -> bool {
        if self.speeds != speeds {
            return true;
        }
        if self.skills != skills {
            return true;
        }
        let bonuses = opensacred_rules::fight::art_bonuses(base, level, holds);
        let mut raised = self.arts.clone();
        raised.set_bonuses(&bonuses, self.kind);
        raised != self.arts
    }

    /// A use of `art`, as its executor starts the regeneration at its first strike or its cast
    /// (`0x562470`): its time added to what is still to run of every art of its kind that shares
    /// its start, the art its own group (`0x562390`: the Dark Elf's traps 1047 to 1053 and the
    /// Vampiress's 1030 to 1037 kept apart from the others, as their executors pass their own ids;
    /// #2803). The hero needs not hold it, as the original's use of an art it lacks. While a
    /// combo runs or its mark holds, the time goes to the combos instead ([`Self::combo_uses`]).
    pub fn start(&mut self, art: u16) {
        self.start_with(art, 1.0, Some(art));
    }

    /// A use of `art` as [`Self::start`], of `share` of its time and with the group `group` (none
    /// a start of every art of its kind, as an executor's group 0; #2995).
    pub fn start_with(&mut self, art: u16, share: f32, group: Option<u16>) {
        let kind = self.arts.get(art).map_or_else(
            || opensacred_rules::arts::art_kind(art),
            opensacred_rules::arts::Entry::kind,
        );
        let time = self.arts.time_of(art, &self.tables) * share;
        if let Some(uses) = &mut self.combo_uses {
            uses.push(time);
            return;
        }
        self.arts.start(time, kind, group);
    }

    /// The waits of the held arts of `arts` set whole, each to its time, as the Vampiress's change
    /// of form sets her day's arts' (`0x557040`: 1022, 1024, 1026, 1028 and 1073 to 1076; #2995).
    pub fn wait_whole(&mut self, arts: &[u16]) {
        for &art in arts {
            let time = self.arts.time_of(art, &self.tables);
            if let Some(entry) = self.arts.entries.iter_mut().find(|entry| entry.art == art) {
                entry.remaining = time;
            }
        }
    }

    /// A line for each art, as the original's driver prints them: its table, id, level and
    /// bonus, whether it is new to the spells page, its shortcut's slot, its time, its factor and
    /// what is still to run.
    pub fn lines(&self) -> Vec<String> {
        if self.arts.entries.is_empty() {
            return vec!["no combat arts".into()];
        }
        self.arts
            .entries
            .iter()
            .map(|e| {
                let table = table_name(e.table);
                let bonus = if e.bonus > 0 {
                    format!("+{}", e.bonus)
                } else {
                    String::new()
                };
                let taught = if e.taught() { " learnt" } else { "" };
                let slot = match e.slot() {
                    0 => String::new(),
                    slot => format!(" slot {slot}"),
                };
                format!(
                    "{table} {} level {}{bonus}{taught}{slot} time {:.1} s, factor {}, to run {:.1} s",
                    e.art, e.level, e.time, e.factor, e.remaining
                )
            })
            .collect()
    }

    /// Its arts as JSON: an object each of the values of its line ([`Self::lines`]), unrounded,
    /// the slot null for none.
    pub fn json(&self) -> serde_json::Value {
        self.arts
            .entries
            .iter()
            .map(|e| {
                serde_json::json!({
                    "table": table_name(e.table),
                    "art": e.art,
                    "level": e.level,
                    "bonus": e.bonus,
                    "learnt": e.taught(),
                    "slot": (e.slot() != 0).then_some(e.slot()),
                    "time": e.time,
                    "factor": e.factor,
                    "to_run": e.remaining,
                })
            })
            .collect()
    }
}

/// Readies every art of the hero, or fills every combo while a combo runs or its mark holds
/// (`0x562470` with −1000 s for both kinds; docs/re/arts.md, "The regeneration"): the statue's
/// power-up (`0x58420B`, `0x584235`) and the combat master's talk (`0x52A83F`, `0x52A863`).
pub(crate) fn refresh(world: &mut World) {
    let in_combo = world.get_resource::<crate::combos::ComboRun>().map_or_else(
        || {
            world
                .get_resource::<HeroArts>()
                .is_some_and(|arts| arts.combo_uses.is_some())
        },
        |run| run.running.is_some() || run.mark,
    );
    if in_combo {
        let running = world
            .get_resource_mut::<crate::combos::ComboRun>()
            .and_then(|mut run| {
                let index = run.running.map(|running| running.index);
                if index.is_some() {
                    run.mark = true;
                }
                index
            });
        let pending = world
            .get_resource_mut::<HeroArts>()
            .and_then(|mut arts| arts.combo_uses.as_mut().map(std::mem::take))
            .unwrap_or_default();
        if let Some(mut combos) = world.get_resource_mut::<crate::combos::HeroCombos>() {
            for time in pending {
                opensacred_rules::combos::used(&mut combos.0, running, time);
            }
            // A negative time of −1000 s takes `DriversComboCocktail` over `PotionDiv`, held at
            // each combo's time (`0x562470`), filling every combo and leaving single arts alone.
            opensacred_rules::combos::refilled(&mut combos.0, 1.0);
        }
        return;
    }
    if let Some(mut arts) = world.get_resource_mut::<HeroArts>() {
        arts.ready();
    }
}

/// The name of an art's table in the lines and the JSON of `arts`.
fn table_name(table: Table) -> &'static str {
    match table {
        Table::Spells => "spell",
        Table::WeaponArts => "art",
    }
}

/// The arts' regeneration (`0x562730`), the hero's alone, on the world's tick as the creatures'
/// updates run it (`frame::WorldTick`, #627): what is still to run of each art goes down by the
/// tick's seconds times its factor and its speed (the spells' for the first table and 1019, the
/// weapon arts' for the rest, 1085–1087 too: `Entry::at_spells_speed`), the speeds by the hero's
/// level, attributes, items, skills and effects (`fight::arts_speeds_with`, #763). It also keeps
/// the hero's skills, its arts' bonuses of its items and sets, and the arts' times by them, as
/// they change (#1717, #1725, #1727, #2374).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn regenerate(
    tick: Res<crate::frame::WorldTick>,
    experience: Res<Experience>,
    rules: Res<crate::fight::Rules>,
    arts: Option<ResMut<HeroArts>>,
    heroes: Query<(&Base, Option<&Holding>, Option<&crate::effects::Effects>), With<Body>>,
    mut timed: Local<Option<Vec<(u8, u32)>>>,
) {
    let (Some(seconds), Some(mut arts), Some((base, holding, effects))) =
        (tick.seconds, arts, heroes.iter().next())
    else {
        return;
    };
    let empty = opensacred_rules::fight::Holds::default();
    let holds = holding.map_or(&empty, |holding| &holding.0);
    let effects = effects
        .map(crate::effects::Effects::list)
        .unwrap_or_default();
    let skills = crate::fight::hero_skills(base, experience.level, holds);
    let speeds = opensacred_rules::fight::arts_speeds_with(
        base,
        experience.level,
        holds,
        &skills,
        &effects,
        &rules,
    );
    // Not while the effect 57 holds, a brain-footer's stare's (`0x562730`, #2567).
    let frozen = effects
        .iter()
        .any(|effect| effect.id == opensacred_rules::casts::FREEZES_REGENERATION);
    let regenerating = !frozen && arts.arts.entries.iter().any(|entry| entry.remaining > 0.0);
    if regenerating {
        arts.arts.regenerate(seconds, speeds);
    }
    if arts.needs_refit(base, experience.level, holds, &skills, speeds) {
        arts.refit_with(base, experience.level, holds, skills, speeds);
    }
    if timed.as_ref() != Some(&arts.skills) {
        let mut list = std::mem::take(&mut arts.arts);
        list.recompute(&arts.context());
        arts.arts = list;
        *timed = Some(arts.skills.clone());
    }
}

/// The hero's arts' regeneration.
pub struct ArtsPlugin;

impl Plugin for ArtsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            regenerate
                .in_set(crate::frame::Unpaused)
                .after(crate::frame::Step::Tick)
                .run_if(crate::frame::ticked),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arts_print_as_the_original_drivers() {
        let template = [HeroArt {
            table: 2,
            id: 1071,
            level: 1,
            bonus: 0,
            flags: 0,
            time: 15.0,
            factor: 1.0,
            remaining: 0.0,
        }];
        let no_assets = crate::tables::Tables::new(std::path::Path::new("no assets"));
        let mut arts = HeroArts::new_game(&no_assets, 1, &template, Vec::new(), None);
        assert_eq!(
            arts.lines(),
            ["art 1071 level 1 time 15.0 s, factor 1, to run 0.0 s"]
        );
        // A use starts its own kind's regeneration, of its own time.
        arts.start(1071);
        assert_eq!(
            arts.lines(),
            ["art 1071 level 1 time 15.0 s, factor 1, to run 15.0 s"]
        );
        arts.ready();
        // A trap's use starts the traps alone, another weapon art's the others alone.
        let entry = |id, time| HeroArt {
            table: 2,
            id,
            level: 1,
            bonus: 0,
            flags: 0,
            time,
            factor: 1.0,
            remaining: 0.0,
        };
        let template = [entry(1047, 10.0), entry(1049, 20.0), entry(1067, 30.0)];
        let mut elf = HeroArts::new_game(&no_assets, 4, &template, Vec::new(), None);
        elf.start(1047);
        let left: Vec<f32> = elf.arts.entries.iter().map(|e| e.remaining).collect();
        assert_eq!(left, [10.0, 10.0, 0.0]);
        elf.ready();
        elf.start(1067);
        let left: Vec<f32> = elf.arts.entries.iter().map(|e| e.remaining).collect();
        assert_eq!(left, [0.0, 0.0, 30.0]);
        // Without the tables an art taught keeps no time; with them it takes its record's.
        arts.learn(18, 2).unwrap();
        assert_eq!(
            arts.lines()[1],
            "spell 18 level 2 learnt time 0.0 s, factor 1, to run 0.0 s"
        );
        assert!(arts.learn(18, 255).is_err());
        arts.arts.entries.clear();
        assert_eq!(arts.lines(), ["no combat arts"]);
    }

    #[test]
    fn the_arts_json_holds_the_values_of_their_lines() {
        let template = [HeroArt {
            table: 2,
            id: 1071,
            level: 3,
            bonus: 2,
            flags: 0x0300,
            time: 15.375,
            factor: 0.5,
            remaining: 7.125,
        }];
        let no_assets = crate::tables::Tables::new(std::path::Path::new("no assets"));
        let mut arts = HeroArts::new_game(&no_assets, 1, &template, Vec::new(), None);
        arts.learn(18, 2).unwrap();
        // A factor of its own, which a new game and a learning make anew.
        arts.arts.entries[0].factor = 0.5;
        assert_eq!(
            arts.lines(),
            [
                "art 1071 level 3+2 slot 3 time 15.4 s, factor 0.5, to run 7.1 s",
                "spell 18 level 2 learnt time 0.0 s, factor 1, to run 0.0 s"
            ]
        );
        assert_eq!(
            arts.json(),
            serde_json::json!([
                {
                    "table": "art", "art": 1071, "level": 3, "bonus": 2, "learnt": false,
                    "slot": 3, "time": 15.375, "factor": 0.5, "to_run": 7.125,
                },
                {
                    "table": "spell", "art": 18, "level": 2, "bonus": 0, "learnt": true,
                    "slot": null, "time": 0.0, "factor": 1.0, "to_run": 0.0,
                },
            ])
        );
        arts.arts.entries.clear();
        assert_eq!(arts.json(), serde_json::json!([]));
    }

    #[test]
    fn reading_a_rune_refuses_another_classs_weapon_art_and_a_missing_art() {
        // docs/re/arts.md, "The runes" (`0x5CD100`): both tables are checked against the hero's
        // class, and an art neither table holds (such as the rune stone 5620's 1011) is refused.
        let weapon_art = |id, classes| opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [10.0, 5.0],
            distance: 130,
            launch: 1,
            factor: [0.75, 0.05],
            value_58: [0.0; 2],
            value_60: [0; 2],
            value_68: [0; 2],
            classes,
            flags: 0,
        };
        let mut seraphim = HeroArts::new_game(
            &crate::tables::Tables::new(std::path::Path::new("no assets")),
            1,
            &[],
            Vec::new(),
            None,
        );
        seraphim.tables = Arc::new(Tables {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1071, 1), weapon_art(1057, 2)],
        });
        assert_eq!(
            seraphim.read_rune(1011),
            Err(opensacred_rules::arts::Refusal::NotForClass)
        );
        assert_eq!(
            seraphim.read_rune(1057),
            Err(opensacred_rules::arts::Refusal::NotForClass)
        );
        assert!(seraphim.arts.entries.is_empty());
        assert_eq!(seraphim.read_rune(1071), Ok(()));
        assert_eq!(seraphim.arts.get(1071).map(|entry| entry.level), Some(1));
    }

    #[test]
    fn refresh_fills_combos_while_a_combo_runs_or_its_mark_holds_and_readies_arts_otherwise() {
        // docs/re/arts.md, "The regeneration" (`0x562470` with −1000 s for both kinds): while a
        // combo runs or its mark holds, the power-up and combat master talk fill every combo and
        // leave single arts untouched; otherwise every art is readied and combos stay as they were.
        let template = [HeroArt {
            table: 2,
            id: 1071,
            level: 1,
            bonus: 0,
            flags: 0,
            time: 15.0,
            factor: 1.0,
            remaining: 10.0,
        }];
        let mut world = World::new();
        let no_assets = crate::tables::Tables::new(std::path::Path::new("no assets"));
        let mut arts = HeroArts::new_game(&no_assets, 1, &template, Vec::new(), None);
        arts.arts.entries[0].remaining = 10.0;
        let mut combos = crate::combos::HeroCombos::default();
        combos.0[0].time = 20.0;
        combos.0[0].regenerated = 3.0;
        combos.0[1].time = 12.0;
        combos.0[1].regenerated = 0.0;
        world.insert_resource(arts);
        world.insert_resource(combos);
        world.insert_resource(crate::combos::ComboRun {
            running: None,
            mark: true,
        });

        refresh(&mut world);
        assert_eq!(
            world.resource::<HeroArts>().arts.entries[0].remaining,
            10.0,
            "single arts stay unready while a combo's mark holds"
        );
        assert_eq!(
            world.resource::<crate::combos::HeroCombos>().0[0].regenerated,
            20.0
        );
        assert_eq!(
            world.resource::<crate::combos::HeroCombos>().0[1].regenerated,
            12.0
        );

        // Once the mark clears, every art is readied and combos are left untouched.
        world.resource_mut::<crate::combos::ComboRun>().mark = false;
        world.resource_mut::<crate::combos::HeroCombos>().0[0].regenerated = 4.0;
        refresh(&mut world);
        assert_eq!(world.resource::<HeroArts>().arts.entries[0].remaining, 0.0);
        assert_eq!(
            world.resource::<crate::combos::HeroCombos>().0[0].regenerated,
            4.0
        );
    }

    #[test]
    fn idle_regenerate_does_not_mark_hero_arts_changed() {
        let template = [HeroArt {
            table: 2,
            id: 1071,
            level: 1,
            bonus: 0,
            flags: 0,
            time: 15.0,
            factor: 1.0,
            remaining: 0.0,
        }];
        let mut app = App::new();
        app.init_resource::<crate::frame::WorldTick>()
            .init_resource::<Experience>()
            .init_resource::<crate::fight::Rules>()
            .insert_resource(HeroArts::new_game(
                &crate::tables::Tables::new(std::path::Path::new("no assets")),
                1,
                &template,
                Vec::new(),
                None,
            ))
            .add_systems(Update, regenerate);
        app.world_mut().spawn((Base::default(), Body::standing()));

        // First tick syncs initial speeds/skills/bonuses.
        let before_first = app.world().resource_ref::<HeroArts>().last_changed();
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.update();
        let after_first = app.world().resource_ref::<HeroArts>().last_changed();
        assert_ne!(after_first, before_first);

        // Subsequent idle tick with no art regenerating leaves `HeroArts` unchanged.
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.update();
        let after_idle = app.world().resource_ref::<HeroArts>().last_changed();
        assert_eq!(after_idle, after_first);

        // Starting an art causes the next tick to regenerate and mark `HeroArts` changed.
        app.world_mut().resource_mut::<HeroArts>().start(1071);
        let after_start = app.world().resource_ref::<HeroArts>().last_changed();
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.update();
        let after_regen = app.world().resource_ref::<HeroArts>().last_changed();
        assert_ne!(after_regen, after_start);
        assert!(app.world().resource::<HeroArts>().arts.entries[0].remaining < 15.0);
    }

    #[test]
    fn meditation_raises_hero_spell_regeneration_speed() {
        let mut inner = opensacred_rules::fight::Base {
            id: 3,
            attributes: [10, 10, 10, 0, 20, 10],
            ..opensacred_rules::fight::Base::default()
        };
        inner.skills[0] = opensacred_rules::fight::MEDITATION;
        inner.levels[0] = 51;
        let base = Base(inner);
        let rules = opensacred_rules::fight::Rules::default();
        let mut arts = HeroArts::new_game(
            &crate::tables::Tables::new(std::path::Path::new("no assets")),
            3,
            &[],
            Vec::new(),
            None,
        );
        arts.refit(
            &base,
            1,
            &opensacred_rules::fight::Holds::default(),
            &[],
            &rules,
        );
        // `(1.0 + 3.0) * (1.0 + 0.2) = 4.8`.
        assert!((arts.speeds.spells - 4.8).abs() < 1e-5, "{:?}", arts.speeds);
        assert_eq!(arts.speeds.weapon_arts, 1.0);
    }
}
