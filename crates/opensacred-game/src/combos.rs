//! The hero's combos (#1530; docs/re/arts.md, "A hero's combos"): the four that a new game gives
//! it empty (`0x55E1B0`, `opensacred_rules::combos`), their regeneration on the world's tick at
//! the speed of the hero's regenerations, their images in the bar's slots (the combos' table at
//! `0x955348`) and their description's lines (`0x581550`); the console's `combos` lists them and
//! makes one as the combat master does. The combos page shows them (`combos_page`), the master's
//! window makes them (`master`).
//!
//! Their run in play (#1531): the right button with a combo on it runs a ready one, its steps
//! given one after another as orders of their arts at their levels ([`ComboRun`], `order`,
//! `steps`), and the arts' uses while it runs and until the hero stands idle go to the combos'
//! regeneration rather than to their own (`uses`, `opensacred_rules::combos::used`). Their step
//! lists resolve each step through the hero's form and weapon mode (`step_lines`;
//! docs/decisions/arts.md, "Combo steps named by executed art").

use bevy::prelude::*;
use opensacred_rules::combos::{self, Aim as StepAim, COMBOS, Combo, Listed, STEPS, Step};
use opensacred_rules::minds::Spot;

use crate::ai::Mind;
use crate::arts::HeroArts;
use crate::fight::Health;
use crate::fight::{Base, Experience, Holding};
use crate::followers::spot;
use crate::game::AppState;
use crate::hero::Body;
use crate::lines::Texts;
use crate::making::{Making, Playing};
use crate::npcs::Dies;

/// The image of the first combo's grey picture; each combo's are three, grey, pale and vivid, in
/// `gui_combo01` (the table's `+0x24` to `+0x2C`).
const FIRST_IMAGE: u32 = 801;

/// The hero's combos.
#[derive(Resource, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HeroCombos(pub [Combo; COMBOS]);

impl Default for HeroCombos {
    fn default() -> Self {
        Self(combos::new_hero())
    }
}

impl HeroCombos {
    /// The combo of the id `id`, none for another art.
    pub fn get(&self, id: u16) -> Option<&Combo> {
        combos::index_of(id).and_then(|index| self.0.get(index))
    }

    /// Lines for the console: each combo's steps, its time, its speed and what of it has
    /// regenerated.
    pub fn lines(&self) -> Vec<String> {
        self.0
            .iter()
            .enumerate()
            .map(|(index, combo)| {
                let steps: Vec<String> = combo
                    .steps
                    .iter()
                    .flatten()
                    .map(|(art, level)| format!("{art}:{level}"))
                    .collect();
                let steps = if steps.is_empty() {
                    "no steps".to_owned()
                } else {
                    steps.join(" ")
                };
                format!(
                    "combo {} ({:#x}): {steps}, time {:.1} s, speed {:.2}, regenerated {:.1} s, \
                     shown {:.1} s",
                    index + 1,
                    combo.id,
                    combo.time,
                    combo.speed,
                    combo.regenerated,
                    combo.shown_time()
                )
            })
            .collect()
    }

    /// Its combos as JSON: an object each of the values of its line ([`Self::lines`]), unrounded,
    /// the steps each an art and its level.
    pub fn json(&self) -> serde_json::Value {
        self.0
            .iter()
            .enumerate()
            .map(|(index, combo)| {
                let steps: Vec<[u16; 2]> = combo
                    .steps
                    .iter()
                    .flatten()
                    .map(|&(art, level)| [art, level])
                    .collect();
                serde_json::json!({
                    "combo": index + 1,
                    "id": combo.id,
                    "steps": steps,
                    "time": combo.time,
                    "speed": combo.speed,
                    "regenerated": combo.regenerated,
                    "shown": combo.shown_time(),
                })
            })
            .collect()
    }
}

/// Whether the art `art` is one of the hero's combos (the cursor's and a slot's kind 4).
pub(crate) fn is_combo(art: u16) -> bool {
    combos::index_of(art).is_some()
}

/// The three images of the combo `id`, grey, pale and vivid.
pub(crate) fn sprites(id: u16) -> Option<[u32; 3]> {
    let first = FIRST_IMAGE + 3 * u32::try_from(combos::index_of(id)?).ok()?;
    Some([first, first + 1, first + 2])
}

/// The steps that `words` name, each `ART:LEVEL`, at most four.
pub(crate) fn parse_steps(words: &[String]) -> Result<[Step; STEPS], String> {
    if words.len() > STEPS {
        return Err(format!("a combo has {STEPS} steps at most"));
    }
    let mut steps = [None; STEPS];
    for (step, word) in steps.iter_mut().zip(words) {
        let parsed = word
            .split_once(':')
            .and_then(|(art, level)| Some((art.parse().ok()?, level.parse().ok()?)))
            .filter(|&(_, level): &(u16, u16)| level > 0)
            .ok_or_else(|| format!("{word}: a step is ART:LEVEL, its level 1 or more"))?;
        *step = Some(parsed);
    }
    Ok(steps)
}

/// The name of the art `art`, of `arts`' tables and `texts`.
pub(crate) fn art_name<'a>(art: u16, arts: &HeroArts, texts: &'a Texts) -> Option<&'a str> {
    let tables = &arts.tables;
    let name = tables
        .spells
        .iter()
        .find(|spell| spell.id == art)
        .map(|spell| spell.name)
        .or_else(|| {
            tables
                .weapon_arts
                .iter()
                .find(|record| record.id == art)
                .map(|record| record.name)
        })?;
    texts.id(name)
}

/// The description's lines of `combo` (`0x581550`'s mode 2): each step's art's name and its
/// level, `%s: %d` (`0x957D38`), resolved through the hero's current form
/// (`opensacred_rules::arts::right_button`) and weapon mode (`crate::tooltip::art::shown_id`;
/// docs/decisions/arts.md, "Combo steps named by executed art"); a step whose art neither table
/// holds writes none.
pub(crate) fn step_lines(
    combo: &Combo,
    arts: &HeroArts,
    effects: Option<&crate::effects::Effects>,
    ranged: bool,
    texts: &Texts,
) -> Vec<String> {
    combo
        .steps
        .iter()
        .flatten()
        .filter_map(|&(art, level)| {
            let art = opensacred_rules::arts::right_button(art, arts.kind, |key| {
                effects.is_some_and(|effects| effects.holds_any(&[key]))
            });
            let art = crate::tooltip::art::shown_id(art, ranged);
            art_name(art, arts, texts).map(|name| format!("{name}: {level}"))
        })
        .collect()
}

/// The combos' regeneration on the world's tick, as the arts': each at the speed of the hero's
/// regenerations (`Combo::speed_of`), its attributes `MagicRegen` and `PhysicalRegen` grown by its
/// level and raised by its items' (`fight::regenerations`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query takes its components one by one"
)]
fn regenerate(
    tick: Res<crate::frame::WorldTick>,
    experience: Res<Experience>,
    combos: Option<ResMut<HeroCombos>>,
    heroes: Query<(&Base, Option<&Holding>, Option<&crate::effects::Effects>), With<Body>>,
) {
    let (Some(seconds), Some(mut combos), Some((base, holding, effects))) =
        (tick.seconds, combos, heroes.iter().next())
    else {
        return;
    };
    // Not while the effect 57 holds, a brain-footer's stare's (`0x562730`, #2567).
    let frozen =
        effects.is_some_and(|effects| effects.holds(opensacred_rules::casts::FREEZES_REGENERATION));
    let empty = opensacred_rules::fight::Holds::default();
    let holds = holding.map_or(&empty, |holding| &holding.0);
    let (magic, physical) = opensacred_rules::fight::regenerations(base, experience.level, holds);
    // Every combo's speed, ready or not
    // (docs/decisions/arts.md, "Combo's time by the hero's regeneration of the moment"); avoid
    // mutably dereferencing `ResMut<HeroCombos>` when all speeds match and no combo regenerates.
    let changes = combos
        .0
        .iter()
        .any(|combo| combo.speed != combo.speed_of(magic, physical) || (!combo.ready() && !frozen));
    if !changes {
        return;
    }
    for combo in &mut combos.0 {
        let speed = combo.speed_of(magic, physical);
        if combo.speed != speed {
            combo.speed = speed;
        }
        if !combo.ready() && !frozen {
            combo.regenerate(seconds);
        }
    }
}

/// A combo that runs: its index, the step it gives next, the creature and the point on the
/// ground of its order (`0xAD3EA8`), whether a step's order is given and whether its art was seen
/// playing.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Run {
    #[serde(with = "crate::saves::fixed::index")]
    pub index: usize,
    #[serde(with = "crate::saves::fixed::index")]
    pub step: usize,
    #[serde(with = "crate::names::optional")]
    target: Option<Entity>,
    ground: Vec3,
    given: bool,
    seen: bool,
}

/// The combo that runs (the creature's `+0x2B4`, its index and 1, and `+0x2B3`, its step) and the
/// mark of a combo whose step an art's use was (`+0x401`, the stats' `+0x59`): while either holds,
/// the arts' uses go to the combos (`0x562470`), and the mark goes once no combo runs and the hero
/// stands idle (`0x542C91`).
#[derive(
    Resource, Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize,
)]
pub struct ComboRun {
    pub running: Option<Run>,
    pub mark: bool,
}

/// The combo that runs and its mark, which a save keeps with the hero's doing, its target by its
/// name (#3764; docs/decisions/saves.md, "Combo order target and ground kept through a save"): the
/// original's creature's record keeps its step `+0x2B3` and its combo `+0x2B4`.
impl bevy::ecs::entity::MapEntities for ComboRun {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        if let Some(run) = &mut self.running {
            run.target = run.target.map(|target| mapper.get_mapped(target));
        }
    }
}

impl ComboRun {
    /// The combo run of a load, its target found or none (`names::found`).
    pub(crate) fn found(mut self) -> Self {
        if let Some(run) = &mut self.running {
            run.target = crate::names::found(run.target);
        }
        self
    }
}

impl ComboRun {
    /// Runs `run` from its first step, the mark of a combo before it gone (`+0x401` 0,
    /// `0x530186` to `0x530276`).
    fn start(&mut self, run: Run) {
        self.running = Some(run);
        self.mark = false;
    }

    /// A line for the console, as the original's driver prints it: the combo that runs (its
    /// index and 1, 0 for none), its step and the mark.
    pub fn line(&self) -> String {
        let (running, step) = self.running.map_or((0, 0), |run| (run.index + 1, run.step));
        format!("running {running} step {step} mark {}", u8::from(self.mark))
    }

    /// Its JSON, of the values of its line ([`Self::line`]): the combo that runs (1 to 4) and its
    /// step, or nulls, and the mark.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "running": self.running.map(|run| run.index + 1),
            "step": self.running.map(|run| run.step),
            "mark": self.mark,
        })
    }
}

/// The console's run of the combo `id` on the hostile creature nearest the hero, as a right
/// click on it orders it ([`order`]): where none runs and it is ready.
pub(crate) fn make(world: &mut World, id: u16) -> Result<(), String> {
    let index = combos::index_of(id).ok_or("no such combo")?;
    if world.resource::<ComboRun>().running.is_some() {
        return Err("a combo runs".into());
    }
    let ready = world
        .get_resource::<HeroCombos>()
        .and_then(|combos| combos.0.get(index))
        .is_some_and(Combo::ready);
    if !ready {
        return Err(format!("{id:#x} is not ready"));
    }
    let mut heroes = world.query_filtered::<&GlobalTransform, (With<Body>, Without<Dies>)>();
    let here = heroes
        .iter(world)
        .next()
        .ok_or("the hero is not in the world yet")?
        .translation();
    let mut creatures = world.query_filtered::<
        (Entity, &GlobalTransform, &Mind, &Health),
        (Without<Dies>, Without<Body>),
    >();
    let (target, ground) = creatures
        .iter(world)
        .filter(|(_, _, mind, health)| mind.hostile() && health.current > 0)
        .map(|(entity, at, ..)| (entity, at.translation()))
        .min_by(|a, b| (a.1 - here).length().total_cmp(&(b.1 - here).length()))
        .ok_or("no hostile creature is about")?;
    world.resource_mut::<ComboRun>().start(Run {
        index,
        step: 0,
        target: Some(target),
        ground,
        given: false,
        seen: false,
    });
    info!("combos: {id:#x} runs on {target}");
    Ok(())
}

/// A press of the right button with a combo on it (the engine's `+0x58` 2, its id at `+0x5A`):
/// where no combo runs and its mark does not hold (`0x530178`, `0x530186`) and that one is ready
/// (`0x581A60`), it runs from its first step, on the
/// creature or the body that the cursor picks (`under_cursor`), whatever its side, and the order's
/// point, the walkable cell under the cursor (`pick`), else where the cursor's line meets the
/// hero's height (`0x530186` to `0x530276`, kept at `0xAD3EA8`); a combo not ready does nothing,
/// under Ctrl too, where the walk to himself that the original's posts does nothing (`0x5301E6` to
/// `0x530224`, #3434). A held hero takes no press (`hero_held`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn order(
    buttons: Res<ButtonInput<MouseButton>>,
    selected: Res<crate::making::Selected>,
    (pointer, camera, under, heights, buildings, data): (
        Res<crate::hud::Pointer>,
        Single<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
        Res<crate::under_cursor::UnderCursor>,
        Option<Res<crate::terrain::Heights>>,
        Option<Res<crate::buildings::Buildings>>,
        Option<Res<crate::game::Data>>,
    ),
    combos: Option<Res<HeroCombos>>,
    (mut run, mut tramples): (ResMut<ComboRun>, MessageWriter<crate::trample::Start>),
    heroes: Query<
        (&GlobalTransform, &Body, Option<&crate::riding::Seat>),
        (Without<Dies>, Without<crate::hero_held::HeroHeld>),
    >,
    creatures: Query<(), (Or<(With<Mind>, With<crate::npcs::Corpse>)>, Without<Body>)>,
) {
    if !buttons.just_pressed(MouseButton::Right) || run.running.is_some() || run.mark {
        return;
    }
    let (Some(id), Some(combos), Some(cursor), Ok((hero, body, seat))) = (
        selected.0.filter(|&id| is_combo(id)),
        combos,
        pointer.0,
        heroes.single(),
    ) else {
        return;
    };
    let Some(index) = combos::index_of(id) else {
        return;
    };
    // From the saddle a combo slot triggers the horse's override (trample) rather than running on
    // the rider (`0x52FEEB`, `0x6E3584`; docs/re/horses.md, "Fighting from horseback").
    if seat.and_then(crate::riding::Seat::ridden).is_some() {
        tramples.write(crate::trample::Start);
        return;
    }
    if !combos.0.get(index).is_some_and(Combo::ready) {
        info!("combos: {id:#x} is not ready");
        return;
    }
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    // The order's creature whatever the pick gives, each step's kind then deciding by it
    // ([`combos::step_target`]).
    let target = under.0.filter(|&entity| creatures.contains(entity));
    let ground = heights.as_deref().zip(buildings.as_deref()).map_or_else(
        || crate::pick::at_height(ray, 0.0),
        |(heights, buildings)| {
            crate::hero::order_target(
                ray,
                heights,
                buildings,
                data.as_deref().map(|data| &data.0.tables),
                (hero.translation().y, body.level()),
            )
            .0
        },
    );
    info!("combos: {id:#x} runs on {target:?}");
    run.start(Run {
        index,
        step: 0,
        target,
        ground,
        given: false,
        seen: false,
    });
}

/// The most creatures of the hero's list (`0x547401`–`0x547492`).
const LISTED: usize = 55;

/// Gives the running combo's steps (`0x542B5B`, `0x4FE870`): the first at once, each next at the
/// runner's call, once its step's art has acted and little of its clip is left
/// ([`Playing::next_step_due`]), once its action ended by itself, or as its order or the shot it
/// handed over ends with the runner's call ([`crate::making::Called`]); a step without an art
/// passes, the first too (docs/decisions/arts.md, "Combo's empty first step passes"),
/// and the combo ends at the call after its last art, or at the give of a fourth. Each step is an
/// order of its art in the hero's form (`0x552370`) at its level (`0x56ABE0`), its readiness not
/// asked; one the launch test refuses, its whole test asked at its give
/// ([`crate::making::refused_before_cases`] among it), or at its order's first run
/// ([`crate::making::Refused`]), passes at the next update (`0x51D6C9`, `0x4FD488`).
/// The combo stops where a walk or an attack takes the step ([`crate::making::Cut`]), or the
/// hero's order ends otherwise before its art played: its AI state fallen back to 0
/// (`0x542C6A`; docs/re/arts.md, "A step's ends").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn steps(
    mut commands: Commands,
    mut run: ResMut<ComboRun>,
    (combos, arts, clips, players): (
        Option<Res<HeroCombos>>,
        Option<Res<HeroArts>>,
        Option<Res<crate::hero::Clips>>,
        Query<&AnimationPlayer>,
    ),
    heroes: Query<
        (
            Entity,
            &GlobalTransform,
            Option<&Making>,
            Option<&Playing>,
            Option<&crate::effects::Effects>,
            &Body,
            (
                Has<crate::making::Cut>,
                Has<crate::making::Refused>,
                Has<crate::making::Called>,
            ),
            (
                Option<&crate::attack::Attack>,
                Option<&crate::fight::Holding>,
            ),
        ),
        Without<Dies>,
    >,
    creatures: Query<(&GlobalTransform, &Mind, &Health, Has<Dies>), Without<Body>>,
    (nearest, bodies, heights, experience, levels): (
        Res<crate::crowd::Nearest>,
        Query<
            (Entity, &GlobalTransform),
            (Or<(With<Dies>, With<crate::npcs::Corpse>)>, Without<Body>),
        >,
        Option<Res<crate::terrain::Heights>>,
        Option<Res<Experience>>,
        Query<(
            Option<&crate::crowd::InTheWay>,
            Option<&crate::riding::Ridden>,
            Option<&crate::npcs::Corpse>,
        )>,
    ),
    (bearers, ranks, pack, dungeons): (
        Query<&crate::effects::Effects>,
        Query<&crate::fight::Ranked>,
        Option<Res<crate::pickup::Pack>>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
) {
    let Some(mut current) = run.running else {
        return;
    };
    let (
        Some(combos),
        Some(arts),
        Ok((hero, at, making, playing, effects, body, (cut, refused, called), (attack, holding))),
    ) = (combos, arts, heroes.single())
    else {
        run.running = None;
        return;
    };
    let next = if !current.given {
        true
    } else if let (Some(playing), Some(making)) = (playing, making) {
        current.seen = true;
        let player = clips
            .as_deref()
            .and_then(|clips| clips.player)
            .and_then(|player| players.get(player).ok());
        playing.next_step_due(making.art, player)
    } else if making.is_some() || attack.is_some_and(crate::attack::Attack::art_shot) {
        // Its order walks, or the shot it handed over plays.
        false
    } else if cut {
        info!("combos: the combo stops, a walk or an attack takes its step");
        run.running = None;
        return;
    } else if current.seen || refused || called {
        // Its art ended by itself, at its act or after its clip, its order's launch test
        // refused it at its first run, or its order or its shot called the runner as it ended.
        true
    } else {
        info!("combos: the combo stops, the hero's order gone");
        run.running = None;
        return;
    };
    if !next {
        if run.running != Some(current) {
            run.running = Some(current);
        }
        return;
    }
    let Some(combo) = combos.0.get(current.index).copied() else {
        run.running = None;
        return;
    };
    // The hero's list of hostiles, nearest first, as his look's last pass left it
    // (`crowd::Nearest`), those dead since among them, and the bodies about him, nearest first.
    let here = at.translation();
    let entry = |entity| {
        let (place, mind, health, dies) = creatures.get(entity).ok()?;
        let alive = health.current > 0 && !dies;
        Some(Listed {
            id: entity,
            at: spot(place.translation()),
            alive,
            strikes: alive && mind.hostile(),
            class: mind.class,
            level: mind.level,
        })
    };
    let mut listed: Vec<Listed<Entity>> = nearest
        .hostiles
        .iter()
        .filter_map(|&entity| entry(entity))
        .take(LISTED)
        .collect();
    // Include the run's own target when it is not in the hostiles list (such as a living friend
    // for a launch type 2 step, `0x51D840`, `0x4FEF12`–`0x4FEF6D`).
    if let Some(target) = current.target
        && target != hero
        && !listed.iter().any(|l| l.id == target)
        && let Some(target) = entry(target)
    {
        listed.push(target);
    }
    let mut dead: Vec<(Entity, Vec3)> = bodies
        .iter()
        .map(|(entity, place)| (entity, place.translation()))
        .collect();
    dead.sort_by(|a, b| (a.1 - here).length().total_cmp(&(b.1 - here).length()));
    let dead: Vec<(Entity, Spot)> = dead.into_iter().map(|(e, at)| (e, spot(at))).collect();
    let floor = body.level();
    let reaches = |to: Vec3| {
        heights.as_deref().is_some_and(|heights| {
            crate::paths::straight(here.xz(), to.xz(), |cell| {
                heights
                    .straight_level(cell, floor)
                    .is_some_and(|at| heights.walkable_on(cell, at))
            })
        })
    };
    let hero_level = experience
        .as_deref()
        .map_or(1, |experience| experience.level);
    while current.step < STEPS {
        let step = current.step;
        current.step += 1;
        let Some((art, level)) = combo.steps[step] else {
            continue;
        };
        let art = opensacred_rules::arts::right_button(art, arts.kind, |key| {
            effects.is_some_and(|effects| effects.holds_any(&[key]))
        });
        let launch = crate::making::launch(&arts, art);
        let Some(aimed) = combos::step_target(
            (art, launch),
            (hero, spot(here), hero_level),
            (current.target, current.given),
            (&listed, &dead),
            |to| reaches(Vec3::new(to.x, here.y, to.y)),
        ) else {
            info!("combos: the combo ends, nothing to make {art} on");
            run.running = None;
            return;
        };
        let (target, point) = match aimed {
            StepAim::On(target, point) => (target, point.then_some(current.ground)),
            StepAim::Refused => (current.target.unwrap_or(hero), None),
        };
        // The next step takes this one's creature for its own.
        if target != hero {
            current.target = Some(target);
        }
        // The launch test that the order's first run asks (`0x51D840` at `0x4FD47F`, the cast's
        // at `0x51E1B7`), the hero standing at a refusal: its levels
        // (`opensacred_rules::arts::launch_refused`), a step at a creature or a corpse on another
        // level refused and the point of one at a point the order's ground at his height, on his
        // floor; its refusals before its cases (`crate::making::refused_before_cases`); and at an
        // enemy of the launch type 1 a line of sight or a way to it (`0x51DD7B`, `0x51DDC5`) and
        // the bound of levels of the stone, the cage, 19, 36 and 1031 (`0x51D90D`).
        let target_level = (target != hero)
            .then(|| {
                let (way, ridden, corpse) = levels.get(target).ok()?;
                crate::npcs::level_of(way, ridden, corpse)
            })
            .flatten();
        let refusal = 'refusal: {
            if aimed == StepAim::Refused {
                break 'refusal Some("no creature of its kind".to_owned());
            }
            if launch.is_some_and(|launch| {
                opensacred_rules::arts::launch_refused(launch, floor, target_level)
            }) {
                break 'refusal Some("on another level".to_owned());
            }
            let locks = crate::making::lock_holder(
                (art, launch),
                effects,
                (target != hero).then(|| bearers.get(target).ok()),
            );
            let standing = heights
                .as_deref()
                .map(|heights| crate::making::standing(heights, here, floor));
            if let Err(why) = crate::making::refused_before_cases(
                &arts,
                art,
                (
                    effects,
                    locks,
                    (pack.as_deref(), holding.map_or(0, |holding| holding.class)),
                ),
                standing,
            ) {
                break 'refusal Some(why);
            }
            if launch == Some(1)
                && target != hero
                && let Ok((place, mind, ..)) = creatures.get(target)
            {
                let dungeon = dungeons
                    .as_deref()
                    .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
                if heights.as_deref().is_some_and(|heights| {
                    !crate::making::enemy_reached(
                        (here, floor),
                        place.translation(),
                        heights,
                        dungeon,
                    )
                }) {
                    break 'refusal Some("no line nor way to it".to_owned());
                }
                let boss = ranks
                    .get(target)
                    .is_ok_and(|rank| rank.0 == crate::fight::Rank::Boss);
                let in_play = arts.arts.level_in_play(
                    art,
                    opensacred_rules::arts::Creature {
                        kind: arts.kind,
                        level: hero_level,
                        player: true,
                    },
                );
                if in_play.is_some_and(|in_play| {
                    !opensacred_rules::spells::level_admits(
                        art,
                        (mind.level, boss),
                        (hero_level, in_play),
                    )
                }) {
                    break 'refusal Some("of a level too high".to_owned());
                }
            }
            None
        };
        let refused = refusal.is_some();
        let mut ordered = commands.entity(hero);
        ordered.remove::<(
            Making,
            Playing,
            crate::attack::Attack,
            crate::attack::Striking,
            crate::making::Cut,
            crate::making::Refused,
            crate::making::Called,
        )>();
        if let Some(why) = &refusal {
            info!(
                "combos: the step {} refuses {art} at {target}, by the launch test: {why}",
                step + 1
            );
        } else {
            info!(
                "combos: the step {} makes {art} at level {level} on {target}",
                step + 1
            );
            ordered.insert(Making {
                art,
                target,
                point,
                level: Some(u32::from(level)),
            });
        }
        current.given = true;
        // A refused step plays nothing: the next is given at the next update, as the refused
        // spell's sub-state 5 takes it (`0x51D6C9`).
        current.seen = refused;
        // It runs on to the runner's call after this step's art, which passes the steps left
        // without one, so that the art's use is the combo's; a fourth ends it as it is given
        // (`+0x2B3` reaching 4, `0x4FEF73`).
        run.running = (current.step < STEPS).then_some(current);
        return;
    }
    // Its end gives the hero the AI's state 0, over a click held through its last art
    // (`0x4FF077`–`0x4FF08C`; docs/re/arts.md, "A left click during a combo").
    info!("combos: the combo ends past its last step");
    commands.entity(hero).remove::<crate::attack::Attack>();
    run.running = None;
}

/// The arts' uses while a combo runs or its mark holds go to the combos (`0x562470`): the running
/// combo's regeneration from 0, every combo's less the art's time, and the mark set while a combo
/// runs; the mark goes once no combo runs and the hero stands idle (`0x542C91`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query names the hero's busy components"
)]
fn uses(
    arts: Option<ResMut<HeroArts>>,
    combos: Option<ResMut<HeroCombos>>,
    mut run: ResMut<ComboRun>,
    heroes: Query<
        (
            &Body,
            Has<Making>,
            Has<Playing>,
            Has<crate::attack::Attack>,
            Has<crate::talk::Talking>,
        ),
        With<Body>,
    >,
) {
    let (Some(mut arts), Some(mut combos)) = (arts, combos) else {
        return;
    };
    let running = run.running.map(|running| running.index);
    if arts
        .combo_uses
        .as_ref()
        .is_some_and(|uses| !uses.is_empty())
    {
        let taken = arts.combo_uses.replace(Vec::new()).unwrap_or_default();
        for time in taken {
            combos::used(&mut combos.0, running, time);
            if running.is_some() {
                run.mark = true;
            }
        }
    }
    let idle = heroes
        .iter()
        .next()
        .is_none_or(|(body, making, playing, attacking, talking)| {
            !making
                && !playing
                && !attacking
                && !talking
                && body.moving().is_none()
                && body.target().is_none()
        });
    if running.is_none() && run.mark && idle {
        run.mark = false;
    }
    let wanted = run.running.is_some() || run.mark;
    if wanted != arts.combo_uses.is_some() {
        arts.combo_uses = wanted.then(Vec::new);
    }
}

/// A new game's combos, empty, none running.
fn reset(mut commands: Commands) {
    commands.insert_resource(HeroCombos::default());
    commands.insert_resource(ComboRun::default());
}

/// The hero's combos.
pub struct CombosPlugin;

impl Plugin for CombosPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeroCombos>()
            .init_resource::<ComboRun>()
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(
                Update,
                (
                    order
                        .in_set(crate::frame::Control)
                        .before(crate::hero::steer),
                    (uses, steps)
                        .chain()
                        .after(crate::making::Made)
                        .before(crate::hero::take_orders),
                )
                    .in_set(crate::frame::Unpaused)
                    .in_set(crate::frame::Step::HeroMove)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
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
    fn the_combos_and_their_run_give_their_lines_values_as_json() {
        let mut combos = HeroCombos::default();
        combos.0[1].steps[0] = Some((1071, 2));
        combos.0[1].steps[1] = Some((1003, 1));
        combos.0[1].time = 40.0;
        combos.0[1].speed = 2.0;
        combos.0[1].regenerated = 12.5;
        let lines = combos.lines();
        assert_eq!(
            lines[1],
            format!(
                "combo 2 ({:#x}): 1071:2 1003:1, time 40.0 s, speed 2.00, regenerated 12.5 s, \
                 shown 20.0 s",
                combos.0[1].id
            )
        );
        let json = combos.json();
        assert_eq!(json.as_array().map(Vec::len), Some(COMBOS));
        assert_eq!(
            json[1],
            serde_json::json!({
                "combo": 2, "id": combos.0[1].id, "steps": [[1071, 2], [1003, 1]], "time": 40.0,
                "speed": 2.0, "regenerated": 12.5, "shown": 20.0,
            })
        );
        assert_eq!(json[0]["steps"], serde_json::json!([]));

        let idle = ComboRun::default();
        assert_eq!(idle.line(), "running 0 step 0 mark 0");
        assert_eq!(
            idle.json(),
            serde_json::json!({ "running": null, "step": null, "mark": false })
        );
        let running = ComboRun {
            running: Some(Run {
                index: 1,
                step: 2,
                target: None,
                ground: Vec3::ZERO,
                given: false,
                seen: false,
            }),
            mark: true,
        };
        assert_eq!(running.line(), "running 2 step 2 mark 1");
        assert_eq!(
            running.json(),
            serde_json::json!({ "running": 2, "step": 2, "mark": true })
        );
    }

    #[test]
    fn a_step_cut_by_a_walk_ends_the_combo_and_a_one_step_combo_is_spent() {
        let mut app = App::new();
        let mut combos = HeroCombos::default();
        for (index, steps) in [
            [Some((1059, 1)), None, None, None],
            [Some((1059, 1)), Some((1059, 1)), None, None],
        ]
        .into_iter()
        .enumerate()
        {
            let combo = &mut combos.0[index];
            combo.steps = steps;
            combo.time = 10.0;
            combo.regenerated = 10.0;
        }
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(HeroArts::default())
            .add_systems(Update, (uses, steps).chain());
        let foe = app.world_mut().spawn(GlobalTransform::default()).id();
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        let run = |index| Run {
            index,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        };
        let running = |app: &App| app.world().resource::<ComboRun>().running;
        let making = |app: &App| app.world().get::<Making>(hero).is_some();

        // A combo of one step: its art's use, at its act, goes to the combo, which ends at the
        // runner's call after it; a second order finds it not ready.
        app.world_mut().resource_mut::<ComboRun>().start(run(0));
        app.update();
        assert!(making(&app) && running(&app).is_some());
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::acted_at(foe));
        app.world_mut()
            .resource_mut::<HeroArts>()
            .combo_uses
            .get_or_insert_default()
            .push(3.0);
        app.update();
        assert_eq!(running(&app), None);
        let world = app.world();
        assert!(world.resource::<ComboRun>().mark);
        assert_eq!(world.resource::<HeroCombos>().0[0].regenerated, 0.0);
        assert!(make(app.world_mut(), 0x200).is_err());

        // A new run clears the mark; a step not acted waits; a walk takes it: no step 2.
        app.world_mut()
            .entity_mut(hero)
            .remove::<(Making, Playing)>();
        app.world_mut().resource_mut::<ComboRun>().start(run(1));
        assert!(!app.world().resource::<ComboRun>().mark);
        app.update();
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::stand_in(foe));
        app.update();
        assert_eq!(running(&app).map(|run| run.step), Some(1));
        app.world_mut()
            .entity_mut(hero)
            .remove::<(Making, Playing)>()
            .insert(crate::making::Cut);
        app.update();
        assert_eq!(running(&app), None);
        assert!(!making(&app));

        // A step whose `Attacke` found its target gone gives no next step, acted and its stance
        // counted; its end is a cut, which ends the combo.
        app.world_mut().resource_mut::<ComboRun>().start(run(1));
        app.update();
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::lost_at(foe));
        app.update();
        assert_eq!(running(&app).map(|run| run.step), Some(1));
        app.world_mut()
            .entity_mut(hero)
            .remove::<(Making, Playing)>()
            .insert(crate::making::Cut);
        app.update();
        assert_eq!(running(&app), None);

        // A step whose art ended by itself brings the next, a walk's mark of before gone.
        app.world_mut().resource_mut::<ComboRun>().start(run(1));
        app.update();
        assert!(app.world().get::<crate::making::Cut>(hero).is_none());
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::stand_in(foe));
        app.update();
        app.world_mut()
            .entity_mut(hero)
            .remove::<(Making, Playing)>();
        app.update();
        assert!(making(&app));
        assert_eq!(running(&app).map(|run| run.step), Some(2));
    }

    #[test]
    fn a_step_its_orders_launch_test_refused_gives_the_next_and_another_end_stops_the_combo() {
        // docs/re/arts.md, "A step's ends" (#5469).
        let mut app = App::new();
        let mut combos = HeroCombos::default();
        let combo = &mut combos.0[0];
        combo.steps = [Some((1059, 1)), Some((1058, 1)), None, None];
        combo.time = 10.0;
        combo.regenerated = 10.0;
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(HeroArts::default())
            .add_systems(Update, (uses, steps).chain());
        let foe = app.world_mut().spawn(GlobalTransform::default()).id();
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        let run = Run {
            index: 0,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        };
        let running = |app: &App| app.world().resource::<ComboRun>().running;
        let art = |app: &App| app.world().get::<Making>(hero).map(|making| making.art);

        // The first step's order refused at its first run, nothing played: the second is given
        // at the next update, the refusal's mark gone.
        app.world_mut().resource_mut::<ComboRun>().start(run);
        app.update();
        assert_eq!(art(&app), Some(1059));
        app.world_mut()
            .entity_mut(hero)
            .remove::<Making>()
            .insert(crate::making::Refused);
        app.update();
        assert_eq!(art(&app), Some(1058));
        assert_eq!(running(&app).map(|run| run.step), Some(2));
        assert!(app.world().get::<crate::making::Refused>(hero).is_none());

        // An order that ends otherwise before its art played stops the combo.
        app.world_mut().entity_mut(hero).remove::<Making>();
        app.world_mut().resource_mut::<ComboRun>().start(run);
        app.update();
        assert_eq!(art(&app), Some(1059));
        app.world_mut().entity_mut(hero).remove::<Making>();
        app.update();
        assert_eq!(running(&app), None);
        assert_eq!(art(&app), None);
    }

    #[test]
    fn the_multi_shot_and_an_arts_shot_give_the_next_step_at_once_and_at_the_shots_end() {
        // docs/re/arts.md, "A step's ends" (#5622): the Wood Elf's multi-shot 1005 and a special
        // arrow without a bow call the runner at once (`0x50C773`, `0x50C7AF`), a shot of an art
        // with a bow at the shot's end (`0x4FDAC8`); a shot taken by a walk stops the combo.
        let mut app = App::new();
        let mut combos = HeroCombos::default();
        let combo = &mut combos.0[0];
        combo.steps = [Some((1005, 1)), Some((1061, 1)), Some((1058, 1)), None];
        combo.time = 10.0;
        combo.regenerated = 10.0;
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(HeroArts::default())
            .add_systems(Update, (uses, steps).chain());
        let foe = app.world_mut().spawn(GlobalTransform::default()).id();
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        let run = Run {
            index: 0,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        };
        let running = |app: &App| app.world().resource::<ComboRun>().running;
        let art = |app: &App| app.world().get::<Making>(hero).map(|making| making.art);
        let shot = || {
            crate::attack::Attack::shot(
                foe,
                crate::arrows::Special {
                    art: 1061,
                    level: 1,
                    factor: 1.0,
                    seconds: None,
                    count: 3,
                },
            )
        };

        // The multi-shot's order ends with the runner's call: the second step at the next update.
        app.world_mut().resource_mut::<ComboRun>().start(run);
        app.update();
        assert_eq!(art(&app), Some(1005));
        app.world_mut()
            .entity_mut(hero)
            .remove::<Making>()
            .insert(crate::making::Called);
        app.update();
        assert_eq!(art(&app), Some(1061));
        assert!(app.world().get::<crate::making::Called>(hero).is_none());
        // Its order hands its shot over: the combo waits while it plays, and gives the third
        // step at its end.
        app.world_mut()
            .entity_mut(hero)
            .remove::<Making>()
            .insert(shot());
        app.update();
        assert_eq!(running(&app).map(|run| run.step), Some(2));
        assert_eq!(art(&app), None);
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::attack::Attack>()
            .insert(crate::making::Called);
        app.update();
        assert_eq!(art(&app), Some(1058));

        // A shot that a walk takes ends with no call: the combo stops.
        app.world_mut().entity_mut(hero).remove::<Making>();
        app.world_mut()
            .resource_mut::<ComboRun>()
            .start(Run { step: 1, ..run });
        app.update();
        assert_eq!(art(&app), Some(1061));
        app.world_mut()
            .entity_mut(hero)
            .remove::<Making>()
            .insert(shot());
        app.update();
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::attack::Attack>();
        app.update();
        assert_eq!(running(&app), None);
        assert_eq!(art(&app), None);
    }

    #[test]
    fn a_step_asks_the_whole_launch_test_so_that_one_under_its_own_effect_passes() {
        // docs/re/arts.md, "A step's ends" (#5623): seen, the Gladiator's third 1015 under the
        // effect of the second refused and the next step given; the cannon's arts refused with
        // no cannon worn, and the Dwarf's 1084 with no two-handed weapon held (#5732).
        let mut app = App::new();
        let mut combos = HeroCombos::default();
        for (index, steps) in [
            [Some((1015, 1)), Some((1058, 1)), None, None],
            [Some((1085, 1)), Some((1058, 1)), None, None],
            [Some((1084, 1)), Some((1058, 1)), None, None],
        ]
        .into_iter()
        .enumerate()
        {
            let combo = &mut combos.0[index];
            combo.steps = steps;
            combo.time = 10.0;
            combo.regenerated = 10.0;
        }
        // 1084's record, of the flag of a two-handed weapon only.
        let sweep = opensacred_data::tables::WeaponArt {
            id: 1084,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 130,
            // The launch type 0, on any, so that the foe needs no mind (`making::launch`).
            launch: 0,
            factor: [1.35, 0.15],
            value_58: [26_000.0, 0.6],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 0x80,
            flags: opensacred_rules::arts::TWO_HANDED_ONLY,
        };
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(HeroArts {
                tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                    spells: Vec::new(),
                    weapon_arts: vec![sweep],
                }),
                ..default()
            })
            .add_systems(Update, (uses, steps).chain());
        let foe = app.world_mut().spawn(GlobalTransform::default()).id();
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect {
                art: 1015,
                ..opensacred_rules::fight::Effect::new(0x22, 1.0)
            },
            10.0,
        );
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing(), effects))
            .id();
        let run = |index| Run {
            index,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        };
        let running = |app: &App| app.world().resource::<ComboRun>().running;
        let art = |app: &App| app.world().get::<Making>(hero).map(|making| making.art);

        // 1015 under its own effect is refused at its give, nothing ordered, and the next step
        // comes at the next update.
        app.world_mut().resource_mut::<ComboRun>().start(run(0));
        app.update();
        assert_eq!(art(&app), None);
        assert_eq!(running(&app).map(|run| run.step), Some(1));
        app.update();
        assert_eq!(art(&app), Some(1058));

        // 1085 with no cannon worn so too, and 1084 with a one-handed weapon held.
        let holding =
            |class| crate::fight::Holding(opensacred_rules::fight::Holds { class, ..default() });
        app.world_mut().entity_mut(hero).insert(holding(1));
        for index in [1, 2] {
            app.world_mut().entity_mut(hero).remove::<Making>();
            app.world_mut().resource_mut::<ComboRun>().start(run(index));
            app.update();
            assert_eq!(art(&app), None);
            app.update();
            assert_eq!(art(&app), Some(1058));
        }

        // With a two-handed weapon of either class, 1084 is ordered.
        for class in [2, 3] {
            app.world_mut().entity_mut(hero).remove::<Making>();
            app.world_mut().entity_mut(hero).insert(holding(class));
            app.world_mut().resource_mut::<ComboRun>().start(run(2));
            app.update();
            assert_eq!(art(&app), Some(1084));
        }

        // Its effect gone, 1015 is ordered.
        app.world_mut().entity_mut(hero).remove::<Making>();
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::effects::Effects::default());
        app.world_mut().resource_mut::<ComboRun>().start(run(0));
        app.update();
        assert_eq!(art(&app), Some(1015));
    }

    #[test]
    fn a_click_during_a_steps_art_waits_and_is_lost_to_the_next_step_and_to_the_combos_end() {
        // docs/re/arts.md, "A left click during a combo" (#5470).
        let mut app = App::new();
        let mut combos = HeroCombos::default();
        let combo = &mut combos.0[0];
        combo.steps = [Some((1059, 1)), Some((1058, 1)), None, None];
        combo.time = 10.0;
        combo.regenerated = 10.0;
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(HeroArts::default())
            .add_systems(Update, (uses, steps).chain());
        let foe = app.world_mut().spawn(GlobalTransform::default()).id();
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        app.world_mut().resource_mut::<ComboRun>().start(Run {
            index: 0,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        });
        let clicked = |app: &App| app.world().get::<crate::attack::Attack>(hero).is_some();
        let running = |app: &App| app.world().resource::<ComboRun>().running;

        // A click in the first step's art, acted two ticks ago: alone it would be taken, under the
        // combo it waits; the second step's give takes it away.
        app.update();
        let playing = Playing::letting_go_at(foe);
        assert!(!crate::attack::waits_for_art(Some(&playing), false));
        assert!(crate::attack::waits_for_art(Some(&playing), true));
        app.world_mut()
            .entity_mut(hero)
            .insert((Playing::stand_in(foe), crate::attack::Attack::ordered(foe)));
        app.update();
        assert!(clicked(&app) && running(&app).is_some());
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::letting_go_at(foe));
        app.update();
        assert_eq!(running(&app).map(|run| run.step), Some(2));
        assert!(!clicked(&app));

        // A click in the last step's art is lost at the combo's end past it.
        app.world_mut()
            .entity_mut(hero)
            .insert((Playing::stand_in(foe), crate::attack::Attack::ordered(foe)));
        app.update();
        assert!(clicked(&app) && running(&app).is_some());
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::letting_go_at(foe));
        app.update();
        assert_eq!(running(&app), None);
        assert!(!clicked(&app));
    }

    #[test]
    fn each_combo_has_its_three_images() {
        assert_eq!(sprites(0x200), Some([801, 802, 803]));
        assert_eq!(sprites(0x203), Some([810, 811, 812]));
        assert_eq!(sprites(1071), None);
        assert!(is_combo(0x201) && !is_combo(0x204) && !is_combo(13));
    }

    #[test]
    fn the_console_names_a_combos_steps() {
        let words = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(
            parse_steps(&words("1070:3 1071:2 20:1")),
            Ok([Some((1070, 3)), Some((1071, 2)), Some((20, 1)), None])
        );
        assert_eq!(parse_steps(&[]), Ok([None; STEPS]));
        assert!(parse_steps(&words("1070:0")).is_err());
        assert!(parse_steps(&words("1070")).is_err());
        assert!(parse_steps(&words("1:1 2:1 3:1 4:1 5:1")).is_err());
    }

    #[test]
    fn an_empty_first_step_passes_each_step_takes_its_level_and_a_fourth_ends_the_combo() {
        // docs/decisions/arts.md, "Combo's empty first step passes"; docs/re/arts.md, "A hero's
        // combos": the fourth step's give ends the run.
        let mut app = App::new();
        let mut combos = HeroCombos::default();
        let combo = &mut combos.0[0];
        combo.steps = [None, Some((1059, 1)), Some((1058, 2)), Some((1059, 3))];
        combo.time = 10.0;
        combo.regenerated = 10.0;
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(HeroArts::default())
            .add_systems(Update, (uses, steps).chain());
        let foe = app.world_mut().spawn(GlobalTransform::default()).id();
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        app.world_mut().resource_mut::<ComboRun>().start(Run {
            index: 0,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        });
        let made = |app: &App| {
            app.world()
                .get::<Making>(hero)
                .map(|making| (making.art, making.level))
        };
        let step = |app: &App| {
            app.world()
                .resource::<ComboRun>()
                .running
                .map(|run| run.step)
        };
        // The run's first update: the empty first step passes and the second is given at once.
        app.update();
        assert_eq!(made(&app), Some((1059, Some(1))));
        assert_eq!(step(&app), Some(2));
        // Each next as its step's art ends by itself, at the step's own level.
        let ends = |app: &mut App| {
            app.world_mut()
                .entity_mut(hero)
                .insert(Playing::stand_in(foe));
            app.update();
            app.world_mut()
                .entity_mut(hero)
                .remove::<(Making, Playing)>();
            app.update();
        };
        ends(&mut app);
        assert_eq!(made(&app), Some((1058, Some(2))));
        assert_eq!(step(&app), Some(3));
        // The fourth is given and the combo ends with its give.
        ends(&mut app);
        assert_eq!(made(&app), Some((1059, Some(3))));
        assert_eq!(step(&app), None);
    }

    /// The arts' tables of a spell 5 and the weapon arts 5 and 1059, named by the texts 501, 599
    /// and 1590.
    fn named_tables() -> opensacred_data::tables::Arts {
        let spell = opensacred_data::tables::Spell {
            id: 5,
            name: 501,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            launch: 1,
            regeneration: [10, 1],
            effects: [[0, 0]; 13],
            values: [[0, 0]; 3],
            caps: [0; 3],
            element: 0,
            classes: 1,
            flags: 0,
        };
        let weapon_art = |id, name| opensacred_data::tables::WeaponArt {
            id,
            name,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [1.0, 0.0],
            value_58: [0.0, 0.0],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 1,
            flags: 0,
        };
        opensacred_data::tables::Arts {
            spells: vec![spell],
            weapon_arts: vec![weapon_art(5, 599), weapon_art(1059, 1590)],
        }
    }

    #[test]
    fn a_combos_description_names_each_steps_art_and_level_in_their_order() {
        // docs/re/arts.md, "A combo's description", the mode 2.
        let arts = HeroArts {
            tables: std::sync::Arc::new(named_tables()),
            ..default()
        };
        let texts = Texts::of("id-501 = Spell\nid-599 = Other\nid-1590 = Art\n");
        // A step of no art, and one of an art that neither table holds, write nothing; the spells'
        // table is asked before the weapon arts'.
        let mut combo = Combo::empty(0);
        combo.steps = [Some((1059, 3)), None, Some((1234, 1)), Some((5, 12))];
        assert_eq!(
            step_lines(&combo, &arts, None, false, &texts),
            ["Art: 3", "Spell: 12"]
        );
        // An empty combo's is empty.
        assert!(step_lines(&Combo::empty(1), &arts, None, false, &texts).is_empty());
    }

    #[test]
    fn a_combos_step_lines_resolve_form_and_bow_remapping() {
        // docs/decisions/arts.md, "Combo steps named by executed art": Daemon active forms,
        // Vampiress night form, and bow remapping (`1059 -> 1063`, `1091` stays `1091`).
        use opensacred_rules::fight::{Effect, effects::KEPT};
        let weapon_art = |id, name| opensacred_data::tables::WeaponArt {
            id,
            name,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [1.0, 0.0],
            value_58: [0.0, 0.0],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 0xFF,
            flags: 0,
        };
        let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: Vec::new(),
            weapon_arts: vec![
                weapon_art(1059, 100),
                weapon_art(1063, 101),
                weapon_art(1094, 102),
                weapon_art(1091, 103),
                weapon_art(1075, 104),
                weapon_art(1040, 105),
            ],
        });
        let texts = Texts::of(
            "id-100 = Attack\nid-101 = BowAttack\nid-102 = Soaring\nid-103 = Descent\n\
             id-104 = DayAttack\nid-105 = NightAttack\n",
        );

        // Daemon: 1094 resolves to 1091 while soaring, and keeps 1091 even with a bow held.
        let daemon = HeroArts {
            kind: 9,
            tables: tables.clone(),
            ..default()
        };
        let mut combo = Combo::empty(0);
        combo.steps = [Some((1094, 2)), Some((1059, 3)), None, None];
        assert_eq!(
            step_lines(&combo, &daemon, None, false, &texts),
            ["Soaring: 2", "Attack: 3"]
        );
        let mut effects = crate::effects::Effects::default();
        effects.add(
            Effect {
                art: 1094,
                ..Effect::new(KEPT, 1.0)
            },
            30.0,
        );
        assert_eq!(
            step_lines(&combo, &daemon, Some(&effects), true, &texts),
            ["Descent: 2", "BowAttack: 3"]
        );

        // Vampiress by night: day Attacke (1075) resolves to night Attacke (1040), which is not
        // bow-remapped.
        let night = HeroArts {
            kind: opensacred_rules::arts::VAMPIRESS_BY_NIGHT,
            tables,
            ..default()
        };
        let mut vamp_combo = Combo::empty(1);
        vamp_combo.steps = [Some((1075, 4)), None, None, None];
        assert_eq!(
            step_lines(&vamp_combo, &night, None, true, &texts),
            ["NightAttack: 4"]
        );
    }

    #[test]
    fn every_combos_speed_is_made_at_each_tick_a_ready_ones_too() {
        // docs/decisions/arts.md, "Combo's time by the hero's regeneration of the moment".
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut tick = crate::frame::WorldTick::default();
        tick.seconds = Some(0.5);
        world.insert_resource(tick);
        world.init_resource::<Experience>();
        let mut base = opensacred_rules::fight::Base::default();
        base.extras[3] = 30;
        base.extras[4] = 60;
        let level = world.resource::<Experience>().level;
        let (magic, physical) =
            opensacred_rules::fight::regenerations(&base, level, &Default::default());
        world.spawn((Base(base), Body::standing()));
        // A ready combo of a weapon art and a regenerating one of a spell, each at the speed of
        // an earlier tick.
        let mut combos = HeroCombos::default();
        for (index, (art, regenerated)) in [(1059, 10.0), (5, 2.0)].into_iter().enumerate() {
            let combo = &mut combos.0[index];
            combo.steps[0] = Some((art, 1));
            combo.time = 10.0;
            combo.regenerated = regenerated;
            combo.speed = 1.0;
        }
        world.insert_resource(combos);
        world.run_system_once(regenerate).unwrap();
        let [ready, regenerating, ..] = world.resource::<HeroCombos>().0;
        assert_eq!(ready.speed, ready.speed_of(magic, physical));
        assert!(ready.speed > 1.0);
        assert_eq!(ready.regenerated, 10.0);
        assert_eq!(regenerating.speed, regenerating.speed_of(magic, physical));
        assert!(regenerating.speed > 1.0);
        assert_eq!(regenerating.regenerated, 2.0 + 0.5 * regenerating.speed);
    }

    #[test]
    fn the_players_orders_are_dropped_while_a_combo_runs_or_its_mark_holds() {
        // docs/re/arts.md, "A hero's combos" (`0x530178`, `0x530186`): a right-button order of an
        // art, a spell or a combo is dropped while a combo runs or its mark holds.
        use bevy::camera::CameraProjection;
        let mut app = App::new();
        let mut tables = named_tables();
        tables.weapon_arts[1].classes = 2;
        let mut arts = HeroArts {
            kind: 2,
            tables: std::sync::Arc::new(tables),
            ..default()
        };
        arts.learn(1059, 1).unwrap();
        arts.ready();
        let mut combos = HeroCombos::default();
        combos.0[0].steps = [Some((1059, 1)), None, None, None];
        combos.0[0].time = 10.0;
        combos.0[0].regenerated = 10.0;
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<ComboRun>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .add_message::<crate::trample::Start>()
            .insert_resource(crate::hud::Pointer(Some(Vec2::new(400.0, 300.0))))
            .insert_resource(arts)
            .insert_resource(combos)
            .add_systems(Update, (crate::making::aim, order));
        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        let mut mind = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
        mind.side = 2;
        let foe = world
            .spawn((
                mind,
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                GlobalTransform::default(),
            ))
            .id();
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(foe);
        let hero = world
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        let press = |app: &mut App, art: u16| {
            app.world_mut().resource_mut::<crate::making::Selected>().0 = Some(art);
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.reset_all();
            buttons.press(MouseButton::Right);
            app.update();
        };

        // While a combo runs (without `Playing` on the hero), a right press for an art inserts no
        // `Making`.
        app.world_mut().resource_mut::<ComboRun>().start(Run {
            index: 0,
            step: 0,
            target: Some(foe),
            ground: Vec3::ZERO,
            given: true,
            seen: false,
        });
        press(&mut app, 1059);
        assert!(app.world().get::<Making>(hero).is_none());

        // With `running` none and `mark` set, neither an art nor a combo press takes hold.
        *app.world_mut().resource_mut::<ComboRun>() = ComboRun {
            running: None,
            mark: true,
        };
        press(&mut app, 1059);
        assert!(app.world().get::<Making>(hero).is_none());
        press(&mut app, 0x200);
        assert!(app.world().resource::<ComboRun>().running.is_none());

        // Once the mark clears, both an art and a combo press take hold.
        app.world_mut().resource_mut::<ComboRun>().mark = false;
        press(&mut app, 1059);
        assert_eq!(app.world().get::<Making>(hero).map(|m| m.art), Some(1059));
        app.world_mut().entity_mut(hero).remove::<Making>();
        press(&mut app, 0x200);
        assert_eq!(
            app.world()
                .resource::<ComboRun>()
                .running
                .map(|run| run.index),
            Some(0)
        );
    }

    #[test]
    fn a_launch_type_2_combo_step_targets_a_living_friend() {
        // docs/re/arts.md, "A hero's combos" (#5493): a launch type 2 step keeps a living friend
        // (not in `Nearest::hostiles`) rather than falling back to the hero.
        let mut app = App::new();
        let mut tables = named_tables();
        tables.weapon_arts[1].launch = 2;
        let arts = HeroArts {
            kind: 2,
            tables: std::sync::Arc::new(tables),
            ..default()
        };
        let mut combos = HeroCombos::default();
        combos.0[0].steps = [Some((1059, 1)), Some((1059, 1)), None, None];
        combos.0[0].time = 10.0;
        combos.0[0].regenerated = 10.0;
        app.init_resource::<ComboRun>()
            .init_resource::<crate::crowd::Nearest>()
            .insert_resource(combos)
            .insert_resource(arts)
            .add_systems(Update, steps);
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 3));
        mind.side = opensacred_rules::minds::HEROES;
        assert!(!mind.hostile());
        let friend = app
            .world_mut()
            .spawn((
                mind,
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                GlobalTransform::default(),
            ))
            .id();
        let hero = app
            .world_mut()
            .spawn((GlobalTransform::default(), Body::standing()))
            .id();
        app.world_mut().resource_mut::<ComboRun>().start(Run {
            index: 0,
            step: 0,
            target: Some(friend),
            ground: Vec3::ZERO,
            given: false,
            seen: false,
        });
        app.update();
        assert_eq!(
            app.world().get::<Making>(hero).map(|m| m.target),
            Some(friend)
        );
        // On a later step too, the living friend is kept.
        app.world_mut()
            .entity_mut(hero)
            .insert(Playing::acted_at(friend));
        app.update();
        assert_eq!(
            app.world().get::<Making>(hero).map(|m| m.target),
            Some(friend)
        );
    }

    #[test]
    fn right_clicking_combo_or_forbidden_target_art_from_horseback_starts_trample() {
        use bevy::camera::CameraProjection;
        let mut app = App::new();
        let mut tables = named_tables();
        // Art 1059: launch type 1 (wants a creature target) and forbidden on horseback (`flags = 1`).
        tables.weapon_arts[1].classes = 2;
        tables.weapon_arts[1].launch = 1;
        tables.weapon_arts[1].flags = 1;
        let mut arts = HeroArts {
            kind: 2,
            tables: std::sync::Arc::new(tables),
            ..default()
        };
        arts.learn(1059, 1).unwrap();
        arts.ready();
        let mut combos = HeroCombos::default();
        combos.0[0].steps = [Some((1059, 1)), None, None, None];
        combos.0[0].time = 10.0;
        combos.0[0].regenerated = 10.0;
        // Combo slot 1 is unready (`regenerated = 0.0`) and must still trigger trample on horseback.
        combos.0[1].steps = [Some((1059, 1)), None, None, None];
        combos.0[1].time = 10.0;
        combos.0[1].regenerated = 0.0;
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<ComboRun>()
            .init_resource::<crate::under_cursor::UnderCursor>()
            .add_message::<crate::trample::Start>()
            .insert_resource(crate::hud::Pointer(Some(Vec2::new(400.0, 300.0))))
            .insert_resource(arts)
            .insert_resource(combos)
            .add_systems(Update, (crate::making::aim, order));
        let world = app.world_mut();
        let mut projection = OrthographicProjection {
            far: 5_000.0,
            ..OrthographicProjection::default_3d()
        };
        projection.update(800.0, 600.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        world.spawn((
            camera,
            GlobalTransform::from(
                Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
            ),
        ));
        let horse = world.spawn_empty().id();
        let hero = world
            .spawn((
                GlobalTransform::default(),
                Body::standing(),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        let press = |app: &mut App, selected: u16| -> usize {
            app.world_mut().resource_mut::<crate::making::Selected>().0 = Some(selected);
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.reset_all();
            buttons.press(MouseButton::Right);
            app.update();
            app.world_mut()
                .resource_mut::<Messages<crate::trample::Start>>()
                .drain()
                .count()
        };

        // Ready combo (0x200) and unready combo (0x201) from horseback emit `trample::Start`
        // and never start `ComboRun`.
        assert_eq!(press(&mut app, 0x200), 1);
        assert!(app.world().resource::<ComboRun>().running.is_none());
        assert_eq!(press(&mut app, 0x201), 1);
        assert!(app.world().resource::<ComboRun>().running.is_none());

        // Forbidden launch-type-1 art (1059) right-clicked on bare ground (`UnderCursor(None)`)
        // emits `trample::Start` and inserts no `Making`.
        assert_eq!(press(&mut app, 1059), 1);
        assert!(app.world().get::<Making>(hero).is_none());
    }
}
