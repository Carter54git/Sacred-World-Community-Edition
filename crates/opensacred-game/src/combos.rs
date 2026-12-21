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
//! regeneration rather than to their own (`uses`, `opensacred_rules::combos::used`).

use bevy::prelude::*;
use opensacred_rules::combos::{self, COMBOS, Combo, STEPS, Step};

use crate::ai::Mind;
use crate::arts::HeroArts;
use crate::fight::Health;
use crate::fight::{Base, Experience, Holding};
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
            .filter(|&(_, level): &(u16, u8)| level > 0)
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
/// level, `%s: %d` (`0x957D38`); a step whose art neither table holds writes none.
pub(crate) fn step_lines(combo: &Combo, arts: &HeroArts, texts: &Texts) -> Vec<String> {
    combo
        .steps
        .iter()
        .flatten()
        .filter_map(|&(art, level)| {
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
    let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
    let (magic, physical) = opensacred_rules::fight::regenerations(base, experience.level, &holds);
    // Every combo's speed, ready or not
    // (docs/decisions/arts.md, "Combo's time by the hero's regeneration of the moment").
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
    pub index: usize,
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
/// name (#3764): the original's creature's record keeps its step `+0x2B3` and its combo `+0x2B4`.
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
/// where no combo runs and that one is ready (`0x581A60`), it runs from its first step, on the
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
    (pointer, camera, under, heights, buildings): (
        Res<crate::hud::Pointer>,
        Single<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
        Res<crate::under_cursor::UnderCursor>,
        Option<Res<crate::terrain::Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    combos: Option<Res<HeroCombos>>,
    mut run: ResMut<ComboRun>,
    heroes: Query<(&GlobalTransform, &Body), (Without<Dies>, Without<crate::hero_held::HeroHeld>)>,
    creatures: Query<(), (Or<(With<Mind>, With<crate::npcs::Corpse>)>, Without<Body>)>,
) {
    if !buttons.just_pressed(MouseButton::Right) || run.running.is_some() {
        return;
    }
    let (Some(id), Some(combos), Some(cursor), Ok((hero, body))) = (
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
    if !combos.0.get(index).is_some_and(Combo::ready) {
        info!("combos: {id:#x} is not ready");
        return;
    }
    let (camera, view) = *camera;
    let Ok(ray) = camera.viewport_to_world(view, cursor) else {
        return;
    };
    // The order's creature whatever the pick gives, each step's kind then deciding by it
    // (`target_of`).
    let target = under.0.filter(|&entity| creatures.contains(entity));
    let along = (hero.translation().y - ray.origin.y) / ray.direction.y;
    let ground = heights
        .as_deref()
        .zip(buildings.as_deref())
        .and_then(|(heights, buildings)| {
            crate::pick::pick(
                ray,
                heights,
                buildings,
                (hero.translation().y, body.level()),
            )
        })
        .map_or(ray.origin + ray.direction.as_vec3() * along, |picked| {
            picked.point
        });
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

/// A creature of the hero's list of hostiles for a combo's step (`0xAD3CE0`, nearest first, 55 at
/// most, as his look's last pass left it).
#[derive(Clone, Copy, Debug)]
struct Listed {
    /// The creature.
    entity: Entity,
    /// Its place.
    at: Vec3,
    /// Whether it is alive (`0x549080`): one that died since the look's last pass is not.
    alive: bool,
    /// Whether the hero may strike it, alive and hostile to him (`0x549000`).
    strikes: bool,
    /// Its `Creature.pak` class.
    class: u8,
    /// Its level.
    level: u32,
}

/// What a combo's step is made on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Aim {
    /// Its art on the creature, or on the hero himself, at the order's point where it takes one.
    On(Entity, Option<Vec3>),
    /// Its order refused by the launch test, so that the next step is given at the next update
    /// (`0x4FD488`–`0x4FD4AB`).
    Refused,
}

/// The most creatures of the hero's list (`0x547401`–`0x547492`).
const LISTED: usize = 55;

/// The order of the step's art `art` of the kind of target `launch` of the run `run`, the hero
/// at `here` of the level `level`, of his list `listed` and the bodies `dead` about him, nearest
/// first, `reaches` a straight way from him (docs/re/arts.md, "A hero's combos"). Each step on a
/// creature takes the order's point.
///
/// The first step is the order's (`0x542B5B`), on its creature as the launch test takes it
/// (`0x51D840`): the kind 1 and the jumps on one he may strike, the kind 4 on a body, else
/// refused; the kind 0 on one he may strike, else at the point; the kind 3 at the point; a boon
/// and the kinds 2 and 5 on the hero, as the next ones (docs/decisions/arts.md, "Combo's self-boon
/// after a kill").
///
/// The next ones take their creature anew by the art's kind (`0x4FE870`, from `0x4FEA68`):
///
/// - a boon, and the kinds 2 and 5, the hero himself, but the Daemon's 1094 and 1097 to 1100,
///   which keep their creature; the kind 3 the order's point (docs/decisions/arts.md, "Combo's
///   self-boon after a kill");
/// - a jump (1003, 1017, 1032), another always: the first of the list other than the step's
///   creature that he may strike and reaches;
/// - the kind 1 keeps a creature he may strike; else, of the list, the first of the highest score
///   among those he may strike ([`opensacred_rules::combos::step_score`]), its nearness against
///   the best so far, the step's creature first (`0x4FEB85`–`0x4FEC8B`);
/// - the kind 4 (1034) keeps a body, else takes the first of the list not alive (`0x4FEABA`);
/// - the kind 0 keeps a creature he may strike, else the order's point.
///
/// None where a jump, the kind 1 or the kind 4 finds none: the combo ends.
fn target_of(
    (art, launch): (u16, Option<u8>),
    (hero, here, level): (Entity, Vec3, u32),
    run: &Run,
    (listed, dead): (&[Listed], &[(Entity, Vec3)]),
    reaches: impl Fn(Vec3) -> bool,
) -> Option<Aim> {
    use opensacred_rules::arts::Style;
    let style = opensacred_rules::arts::style(art);
    let own = run.target.filter(|&target| target != hero);
    let point = Some(run.ground);
    let strikes = |entity: Entity| listed.iter().any(|l| l.entity == entity && l.strikes);
    let body = |entity: Entity| {
        dead.iter().any(|&(e, _)| e == entity)
            || listed.iter().any(|l| l.entity == entity && !l.alive)
    };
    let known = |entity: Entity| {
        listed
            .iter()
            .map(|l| (l.entity, l.at))
            .chain(dead.iter().copied())
            .find(|&(e, _)| e == entity)
            .map(|(_, at)| at)
    };
    if matches!(
        style,
        Some(
            Style::Boon
                | Style::Frenzy
                | Style::Bolts
                | Style::Glance
                | Style::Changeling
                | Style::Dash
        )
    ) || matches!(launch, Some(2 | 5))
    {
        if launch == Some(2)
            && combos::KEEP_THEIR_CREATURE.contains(&art)
            && let Some(own) = own
        {
            return Some(Aim::On(own, point));
        }
        return Some(Aim::On(
            hero,
            (style == Some(Style::Dash)).then_some(run.ground),
        ));
    }
    if !run.given {
        return Some(match launch {
            Some(3) => Aim::On(hero, point),
            Some(4) => own
                .filter(|&own| body(own))
                .map_or(Aim::Refused, |own| Aim::On(own, point)),
            Some(1) => own
                .filter(|&own| strikes(own))
                .map_or(Aim::Refused, |own| Aim::On(own, point)),
            _ => Aim::On(own.filter(|&own| strikes(own)).unwrap_or(hero), point),
        });
    }
    if combos::JUMPS.contains(&art) {
        return listed
            .iter()
            .find(|l| Some(l.entity) != own && l.strikes && reaches(l.at))
            .map(|l| Aim::On(l.entity, point));
    }
    match launch {
        Some(3) => Some(Aim::On(hero, point)),
        Some(4) => match own.filter(|&own| body(own)) {
            Some(own) => Some(Aim::On(own, point)),
            None => listed
                .iter()
                .find(|l| Some(l.entity) != own && !l.alive)
                .map(|l| Aim::On(l.entity, point)),
        },
        Some(1) => match own.filter(|&own| strikes(own)) {
            Some(own) => Some(Aim::On(own, point)),
            None => {
                let from = |at: Vec3| (at - here).xz().length();
                // The best so far, its score from −1, the step's creature's place first: each
                // later one earns the nearness against it alone.
                let mut best: Option<(Entity, u32)> = None;
                let mut best_d = own.and_then(known).map_or(f32::INFINITY, from);
                for l in listed.iter().filter(|l| l.strikes) {
                    let d = from(l.at);
                    let score = combos::step_score(l.class, d < best_d, (l.level, level));
                    if best.is_none_or(|(_, best)| score > best) {
                        best = Some((l.entity, score));
                        best_d = d;
                    }
                }
                best.map(|(entity, _)| Aim::On(entity, point))
            }
        },
        _ => Some(Aim::On(
            own.filter(|&own| strikes(own)).unwrap_or(hero),
            point,
        )),
    }
}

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
    let listed: Vec<Listed> = nearest
        .hostiles
        .iter()
        .filter_map(|&entity| {
            let (place, mind, health, dies) = creatures.get(entity).ok()?;
            let alive = health.current > 0 && !dies;
            Some(Listed {
                entity,
                at: place.translation(),
                alive,
                strikes: alive && mind.hostile(),
                class: mind.class,
                level: mind.level,
            })
        })
        .take(LISTED)
        .collect();
    let mut dead: Vec<(Entity, Vec3)> = bodies
        .iter()
        .map(|(entity, place)| (entity, place.translation()))
        .collect();
    dead.sort_by(|a, b| (a.1 - here).length().total_cmp(&(b.1 - here).length()));
    let floor = body.level();
    let reaches = |to: Vec3| {
        heights.as_deref().is_some_and(|heights| {
            crate::paths::straight(here.xz(), to.xz(), |cell| heights.walkable_on(cell, floor))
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
        let Some(aimed) = target_of(
            (art, launch),
            (hero, here, hero_level),
            &current,
            (&listed, &dead),
            reaches,
        ) else {
            info!("combos: the combo ends, nothing to make {art} on");
            run.running = None;
            return;
        };
        let (target, point) = match aimed {
            Aim::On(target, point) => (target, point),
            Aim::Refused => (current.target.unwrap_or(hero), None),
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
            if aimed == Aim::Refused {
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
fn uses(
    arts: Option<ResMut<HeroArts>>,
    combos: Option<ResMut<HeroCombos>>,
    mut run: ResMut<ComboRun>,
    heroes: Query<(Has<Making>, Has<Playing>), With<Body>>,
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
        .is_none_or(|(making, playing)| !making && !playing);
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
    fn the_first_step_takes_the_orders_creature_and_the_next_their_own_by_their_kind() {
        let entity = |bits: u32| Entity::from_raw_u32(bits).unwrap();
        let (hero, foe, boar, far, body) = (entity(1), entity(2), entity(3), entity(4), entity(5));
        let mut run = Run {
            index: 0,
            step: 0,
            target: Some(foe),
            ground: Vec3::new(5.0, 0.0, 5.0),
            given: false,
            seen: false,
        };
        let point = Some(run.ground);
        let on = |entity| Some(Aim::On(entity, point));
        let listed = |entity, x, alive: bool, class, level| Listed {
            entity,
            at: Vec3::new(x, 0.0, 0.0),
            alive,
            strikes: alive,
            class,
            level,
        };
        // The hero of level 1: the goblin of the order, a boar nearer, a goblin farther.
        let list = [
            listed(boar, 20.0, true, 6, 2),
            listed(foe, 30.0, true, 2, 1),
            listed(far, 90.0, true, 2, 1),
        ];
        let dead = [(body, Vec3::new(10.0, 0.0, 0.0))];
        let here = (hero, Vec3::ZERO, 1);
        let all = |_: Vec3| true;
        let aim = |art, run: &Run, list: &[Listed], dead: &[(Entity, Vec3)]| {
            target_of(art, here, run, (list, dead), all)
        };

        // The first step: the order's creature and point, as the launch test takes them; a jump
        // at the clicked goblin, the boar nearer.
        assert_eq!(aim((1003, Some(1)), &run, &list, &dead), on(foe));
        assert_eq!(aim((1071, Some(1)), &run, &list, &dead), on(foe));
        assert_eq!(aim((1034, Some(4)), &run, &list, &dead), Some(Aim::Refused));
        assert_eq!(aim((1071, Some(0)), &run, &list, &dead), on(foe));
        assert_eq!(
            aim((1082, Some(5)), &run, &list, &dead),
            Some(Aim::On(hero, None))
        );
        run.target = Some(body);
        assert_eq!(aim((1071, Some(1)), &run, &list, &dead), Some(Aim::Refused));
        assert_eq!(aim((1034, Some(4)), &run, &list, &dead), on(body));
        assert_eq!(aim((1071, Some(0)), &run, &list, &dead), on(hero));
        run.target = None;
        assert_eq!(aim((1003, Some(1)), &run, &list, &dead), Some(Aim::Refused));

        // The next steps take theirs anew: the kind 1 keeps a creature it may strike, a boon
        // the hero.
        run.given = true;
        run.target = Some(foe);
        assert_eq!(aim((1071, Some(1)), &run, &list, &dead), on(foe));
        assert_eq!(
            aim((1082, Some(5)), &run, &list, &dead),
            Some(Aim::On(hero, None))
        );
        // The jumps take another always, the first reached of the list.
        assert_eq!(aim((1003, Some(1)), &run, &list, &dead), on(boar));
        assert_eq!(
            target_of((1003, Some(1)), here, &run, (&list, &dead), |at| at.x
                > 50.0),
            on(far)
        );
        assert_eq!(aim((1003, Some(1)), &run, &list[1..2], &dead), None);
        // Its creature dead, 10 away: none nearer than it; the boar first, 5 (the level), then
        // the goblin 5 + 5 above it, and the farther goblin's tie keeps it.
        run.target = Some(body);
        assert_eq!(aim((1071, Some(1)), &run, &list, &dead), on(foe));
        // The nearer goblin of level 20: the farther one's level wins it.
        let far_level = [list[0], listed(foe, 30.0, true, 2, 20), list[2]];
        assert_eq!(aim((1071, Some(1)), &run, &far_level, &dead), on(far));
        // Its creature dead 95 away: the boar first, nearer than it, 5 + 5; the goblins after it
        // earn no nearness against the boar, 5 and 5 + 5, neither above.
        let dead_far = [(body, Vec3::new(95.0, 0.0, 0.0))];
        assert_eq!(aim((1071, Some(1)), &run, &far_level, &dead_far), on(boar));
        // None to strike: the combo ends.
        assert_eq!(aim((1071, Some(1)), &run, &[], &dead), None);
        // Its creature gone: a search, the boar first.
        run.target = Some(entity(9));
        assert_eq!(aim((1071, Some(1)), &run, &list, &dead), on(boar));
        // The kind 4 keeps a body, else takes the first of the list dead since its look.
        run.target = Some(body);
        assert_eq!(aim((1034, Some(4)), &run, &list, &dead), on(body));
        run.target = Some(foe);
        assert_eq!(aim((1034, Some(4)), &run, &list, &dead), None);
        let died = [list[0], list[1], listed(far, 90.0, false, 2, 1)];
        assert_eq!(aim((1034, Some(4)), &run, &died, &dead), on(far));
        // The kind 2 the hero, but the Daemon's 1094 keeps its creature.
        assert_eq!(
            aim((1071, Some(2)), &run, &list, &dead),
            Some(Aim::On(hero, None))
        );
        assert_eq!(aim((1094, Some(2)), &run, &list, &dead), on(foe));
        // The kind 0 keeps a creature it may strike, else the order's point.
        assert_eq!(aim((1071, Some(0)), &run, &list, &dead), on(foe));
        run.target = Some(body);
        assert_eq!(aim((1071, Some(0)), &run, &list, &dead), on(hero));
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
}
