//! The hero's combat arts (docs/re/arts.md, #506, #507): its template's at a new game
//! (`opensacred_rules::arts::Arts::new_game`), with the times of the arts' records of
//! `tables/arts.ron` shortened by its skills; their regeneration with the game's time at the
//! speeds of its attributes and items; and what the console's `arts` shows and does, as the
//! original's driver does: the list, an art taught as runes teach it, every art ready, and an
//! art's use, which starts the regeneration of every art of its kind as the hero's own making of
//! it does (`making`, #509).

use std::path::Path;
use std::sync::Arc;

use bevy::prelude::*;
use opensacred_data::heroes::HeroArt;
use opensacred_data::tables::{ARTS, Arts as Tables, Balance};
use opensacred_rules::arts::{Arts, Context, Shortening, Speeds, Table};

use crate::fight::{Base, Experience, Holding};
use crate::files;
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
    /// template's `template`; the tables of `assets`, or none where `tables/arts.ron` is lacking
    /// (assets of a converter before #505), the arts then keeping their template's times; the
    /// skills' curves of `balance`, the original's without it.
    pub fn new_game(
        assets: &Path,
        kind: u32,
        template: &[HeroArt],
        skills: Vec<(u8, u32)>,
        balance: Option<&Balance>,
    ) -> Self {
        let path = assets.join("tables").join(ARTS);
        let tables = match files::read_to_string(&path) {
            Ok(text) => ron::from_str::<Tables>(&text).unwrap_or_else(|e| {
                warn!("arts: {}: {e}", path.display());
                Tables::default()
            }),
            Err(e) => {
                warn!("arts: {}: {e}", path.display());
                Tables::default()
            }
        };
        let mut hero = Self {
            arts: Arts::default(),
            kind,
            tables: Arc::new(tables),
            skills,
            shortening: balance.map(Shortening::of).unwrap_or_default(),
            combo_uses: None,
            speeds: Speeds::default(),
        };
        hero.arts = Arts::new_game(template, &hero.context());
        hero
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
        let table = if art < 1000 {
            Table::Spells
        } else {
            Table::WeaponArts
        };
        let mut arts = std::mem::take(&mut self.arts);
        let rose = arts.teach(table, art, levels, &self.context());
        self.arts = arts;
        if rose {
            Ok(())
        } else {
            Err(format!("{art} cannot rise by {levels}: 255 at most"))
        }
    }

    /// Every art ready at once.
    pub fn ready(&mut self) {
        // Not followed (#5739): while a combo runs or its mark holds, the original's −1000 s
        // fill every combo by the cocktails' rule and leave the arts as they were (`0x562470`).
        for entry in &mut self.arts.entries {
            entry.remaining = 0.0;
        }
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
            || {
                if art < 1000 || matches!(art, 1019 | 1085..=1087) {
                    Table::Spells
                } else {
                    Table::WeaponArts
                }
            },
            opensacred_rules::arts::Entry::kind,
        );
        let time = self.arts.time_of(art, &self.tables) * share;
        if let Some(uses) = &mut self.combo_uses {
            uses.push(time);
            return;
        }
        self.arts.start(time, kind, group, 0);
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
                let table = match e.table {
                    Table::Spells => "spell",
                    Table::WeaponArts => "art",
                };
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
}

/// The arts' regeneration (`0x562730`), the hero's alone, on the world's tick as the creatures'
/// updates run it (`frame::WorldTick`, #627): what is still to run of each art goes down by the
/// tick's seconds times its factor and its speed (the spells' for the first table and 1019, the
/// weapon arts' for the rest, 1085–1087 too: `Entry::at_spells_speed`), the speeds by the hero's
/// level, attributes, items and effects (`fight::arts_speeds_with`, #763). It also keeps the hero's
/// skills, its arts' bonuses of its items and sets, and the arts' times by them, as they change
/// (#1717, #1725, #1727, #2374).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn regenerate(
    tick: Res<crate::frame::WorldTick>,
    experience: Res<Experience>,
    arts: Option<ResMut<HeroArts>>,
    heroes: Query<(&Base, Option<&Holding>, Option<&crate::effects::Effects>), With<Body>>,
    mut timed: Local<Option<Vec<(u8, u32)>>>,
) {
    let (Some(seconds), Some(mut arts), Some((base, holding, effects))) =
        (tick.seconds, arts, heroes.iter().next())
    else {
        return;
    };
    let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
    let effects = effects
        .map(crate::effects::Effects::list)
        .unwrap_or_default();
    let speeds =
        opensacred_rules::fight::arts_speeds_with(base, experience.level, &holds, &effects);
    // Not while the effect 57 holds, a brain-footer's stare's (`0x562730`, #2567).
    let frozen = effects
        .iter()
        .any(|effect| effect.id == opensacred_rules::casts::FREEZES_REGENERATION);
    if !frozen {
        arts.arts.regenerate(seconds, speeds);
    }
    arts.speeds = speeds;
    // The skills with the bonuses of the items it holds and wears (#1717), as they change.
    let skills = crate::fight::hero_skills(base, experience.level, &holds);
    if arts.skills != skills {
        arts.skills = skills;
    }
    // The arts' bonuses of the items it holds and wears (#1725) and of its sets (#1727), as they
    // change.
    let bonuses = opensacred_rules::fight::art_bonuses(base, experience.level, &holds);
    let weapon_arts = opensacred_rules::fight::concentration(base, experience.level, &holds);
    let every = u16::try_from(holds.sets.all_arts).unwrap_or(u16::MAX);
    let mut raised = arts.arts.clone();
    raised.set_bonuses(&bonuses, (weapon_arts, every), arts.kind);
    let raised_anew = raised != arts.arts;
    if raised_anew {
        arts.arts = raised;
    }
    // The times made again from their records at the levels with their bonuses and shortened by
    // the skills, as the skills or the bonuses change (`0x5796A0`, #2374), whoever changed the
    // skills (`statistics::refit` too).
    if raised_anew || timed.as_ref() != Some(&arts.skills) {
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
        let mut arts = HeroArts::new_game(Path::new("no assets"), 1, &template, Vec::new(), None);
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
        let mut elf = HeroArts::new_game(Path::new("no assets"), 4, &template, Vec::new(), None);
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
}
