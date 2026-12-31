//! The doors (docs/re/movement.md): a door's cell and model ([`Door`]), its swing by `ai`, the hero
//! or the scripts ([`Swing`], [`swing`], [`door_clips`], [`stand_open`]), the cells that its
//! trigger closes and opens ([`turn_trigger`], [`open_trigger`], [`spot_levels`]), a container's
//! trigger ([`open_container_trigger`]), and a rider that a door gets off its horse
//! ([`GetsOff`]).

use super::*;

/// A door, which the townsfolk go into the houses and out of them by (`ai`): its type, by which
/// it sounds (`sfx::door_profile`), its model, its clips of opening and closing (`*_ACTIVATE`,
/// `*_DEACTIVATE`) and its animation player once it has them, and whether it is open (bit 0 of
/// its trigger's word, `0x4FC8D0`).
#[derive(Component)]
pub struct Door {
    pub(super) kind: u32,
    pub(super) gltf: Handle<Gltf>,
    pub(super) clips: Option<(AnimationNodeIndex, AnimationNodeIndex)>,
    pub(super) player: Option<Entity>,
    pub open: bool,
    /// The trigger it names, whose cells open and close with it (#372).
    pub(super) trigger: Option<String>,
    /// The direction of its leaf on the ground, along its type's heading (docs/02 §5.7).
    pub along: Vec2,
}

impl Door {
    /// Its type.
    pub fn kind(&self) -> u32 {
        self.kind
    }

    /// A door for a test.
    #[cfg(test)]
    pub(crate) fn for_test(open: bool) -> Self {
        Self {
            kind: 5700,
            gltf: Handle::default(),
            clips: None,
            player: None,
            open,
            trigger: None,
            along: Vec2::X,
        }
    }
}

/// An NPC rider that a door in its way gets off its horse (`0x53A170`, its mount its target;
/// `opensacred_rules::minds::rides_through`, #2293), which [`carry_riders`] puts down on foot.
#[derive(Component)]
pub struct GetsOff;

/// A door that `ai` or the hero (`doors`) opens or closes, as the event `0x21` turns it
/// (`0x4FC8D0`, `0x44BCD0`): the event of a creature that is no hero leaves open a door that a
/// hero turned before.
#[derive(Component)]
pub struct Swing {
    pub open: bool,
    pub(super) by_hero: bool,
    /// The scripts' setting of its trigger's bit (`SetObjState`, `0x415F00`, `0x416280`), which
    /// turns it whatever its bar and its mark (#952).
    pub(super) scripted: bool,
    /// A door placed with its trigger open, which stands open at once, without its sound.
    pub(super) at_once: bool,
}

impl Swing {
    /// A townsperson's opening (`true`) or closing of a door.
    pub fn to(open: bool) -> Self {
        Self {
            open,
            by_hero: false,
            scripted: false,
            at_once: false,
        }
    }

    /// The hero's.
    pub fn by_hero(open: bool) -> Self {
        Self {
            open,
            by_hero: true,
            scripted: false,
            at_once: false,
        }
    }

    /// The scripts'.
    pub fn by_script(open: bool) -> Self {
        Self {
            open,
            by_hero: false,
            scripted: true,
            at_once: false,
        }
    }

    /// A door's whose trigger is open as it is placed: open at once, its clip of opening at its
    /// end and no sound, as the original gives a door or a container whose trigger is open its
    /// opening's clip moved to its last tenth of a second (`0x450960` at `0x4509DD`,
    /// `0x450B70`; docs/re/fight.md, "Doors in the way"; #3830), within a frame rather than over
    /// that tenth (docs/decisions/fight.md, "A door placed open stands open at once").
    pub fn placed_open() -> Self {
        Self {
            open: true,
            by_hero: false,
            scripted: true,
            at_once: true,
        }
    }
}

/// Palisade gate item types (`Door_Pali01.GRN`, `Door_Pali02.GRN`) whose `SetObjState` sets
/// trigger flag `0x04` and clears flag `0x08` (`0x48B079`).
pub(super) const PALISADE_GATES: std::ops::RangeInclusive<u32> = 5676..=5679;

/// Duration in seconds of the `0x4000` latch armed by `0x415F00` / `0x416280` on a trigger with
/// flag `0x44` (`cEvent_trigger` mode 2, `0x8092F0`: 1,000 ms).
pub(super) const LATCH_SECONDS: f32 = 1.0;

/// The speed of an opening's clip that ends it in a frame: a door placed open ([`Swing::placed_open`])
/// and a container placed again emptied (`containers`).
pub(crate) const AT_ONCE: f32 = 1000.0;

/// The cells and levels that a trigger's cell `(x, y, floor)` closes or opens (`0x463F50`,
/// `0x636C55`–`0x636C7B`): the ground for floors 0 and 1, the building's floor for 1 and above,
/// and for floor 0 any building's floor-1 entrance cell at `(x, y)` that carries static door bit
/// 2 (which `0x636C10` maps to key `floor = 0`).
pub(super) fn spot_levels(heights: &Heights, (x, y, floor): Spot) -> Vec<((i32, i32), Level)> {
    let mut levels = Vec::new();
    if floor <= 1 {
        levels.push(((x, y), None));
    }
    if floor == 0 {
        if let Some(building) = heights.building_on_floor((x, y), 1)
            && let Some(level) = heights.floor_level(building, 1)
            && heights.has_door_flag((x, y), Some(level))
        {
            levels.push(((x, y), Some(level)));
        }
    } else if let Ok(floor) = usize::try_from(floor)
        && let Some(building) = heights.building_on_floor((x, y), floor)
        && let Some(level) = heights.floor_level(building, floor)
    {
        levels.push(((x, y), Some(level)));
    }
    levels
}

/// Applies the `TriggerPatch`es recorded for sector `at` (`StartCode`'s and script updates,
/// `0x463F50`, `0x637AF0`, `0x493440`) onto `heights`: opened triggers record an explicit open
/// override (`Heights::free`), closed ones mark their cells closed (`Heights::occupy`).
pub fn apply_trigger_patches(npcs: &Npcs, heights: &mut Heights, at: (u32, u32)) {
    for (name, spot) in npcs.closed.get(&at).map(Vec::as_slice).unwrap_or_default() {
        let open = npcs.opened.contains(name);
        for (cell, level) in spot_levels(heights, *spot) {
            if open {
                heights.free(cell, level);
            } else {
                heights.occupy(cell, level);
            }
        }
    }
}

/// Marks an [`AnimationPlayer`] whose ancestor chain has no [`Door`] so [`door_clips`] does not
/// walk its ancestors on later frames.
#[derive(Component)]
pub(super) struct NotDoorPlayer;

/// Gives each door's animation player its clips of opening and closing, the opening's played to
/// its end at once for a door that stands open already ([`Swing::placed_open`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its exclusion filters"
)]
pub(super) fn door_clips(
    mut commands: Commands,
    mut doors: Query<&mut Door>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut players: Query<
        (Entity, &mut AnimationPlayer),
        (
            Without<AnimationGraphHandle>,
            Without<StaticPlayer>,
            Without<NotDoorPlayer>,
        ),
    >,
    parents: Query<&ChildOf>,
) {
    if doors.is_empty() {
        return;
    }
    for (entity, mut player) in &mut players {
        // The door this player belongs to: the nearest ancestor with `Door`.
        let mut ancestor = entity;
        let door = loop {
            if doors.contains(ancestor) {
                break Some(ancestor);
            }
            match parents.get(ancestor) {
                Ok(parent) => ancestor = parent.parent(),
                Err(_) => break None,
            }
        };
        let Some(Ok(mut door)) = door.map(|door| doors.get_mut(door)) else {
            if ancestor != entity {
                commands.entity(entity).insert(NotDoorPlayer);
            }
            continue;
        };
        let Some(gltf) = gltfs.get(&door.gltf) else {
            continue;
        };
        let named = |suffix: &str| {
            gltf.named_animations
                .iter()
                .find(|(name, _)| name.ends_with(suffix))
                .map(|(_, clip)| clip.clone())
        };
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        if let (Some(open), Some(close)) = (named("_ACTIVATE"), named("_DEACTIVATE")) {
            door.clips = Some((
                graph.add_clip(open, 1.0, root),
                graph.add_clip(close, 1.0, root),
            ));
        }
        door.player = Some(entity);
        let mut transitions = AnimationTransitions::new();
        if let Some((open, _)) = door.clips.filter(|_| door.open) {
            transitions
                .play(&mut player, open, Duration::ZERO)
                .set_speed(AT_ONCE);
        }
        commands
            .entity(entity)
            .insert((AnimationGraphHandle(graphs.add(graph)), transitions));
    }
}

/// Opens or closes each door that `ai`, the hero or the scripts swing ([`Swing`]), playing its
/// clip once, and its sound of opening or closing before it, at the door, at a rate's factor of
/// 0.45 and a tenth's roll (`0x44BCD0`, `0x695800`; #1166).
pub(super) fn swing(
    mut commands: Commands,
    mut doors: Query<(Entity, &mut Door, &Swing)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut npcs: ResMut<Npcs>,
    mut heights: ResMut<Heights>,
    speed: Res<hero::GameSpeed>,
    (mut sounds, settings): (
        MessageWriter<sfx::Play>,
        Option<Res<crate::settings::Settings>>,
    ),
) {
    // No door's sound at the lowest sound quality (`0x695865`).
    let quiet = crate::settings::low_sound(settings.as_deref());
    let mut sound = |entity, door: &Door, open: bool, name: Option<&str>| {
        if door.open == open || quiet {
            return;
        }
        let Some(profile) = sfx::door_profile(door.kind, name) else {
            return;
        };
        let group = if open { sfx::OPEN } else { sfx::CLOSE };
        sounds.write(sfx::Play {
            sound: sfx::Of::Profile(profile, group),
            at: Some(entity),
            rate: (0.45, sfx::Roll::Tenths),
        });
    };
    for (entity, mut door, swing) in &mut doors {
        // Placed open: [`stand_open`]'s.
        if swing.at_once {
            continue;
        }
        if !swing.open && !swing.by_hero && !swing.scripted && npcs.marked(&door) {
            commands.entity(entity).remove::<Swing>();
            continue;
        }
        // A locked door opens to nobody, and closes as an unlocked one does (`0x44BCD0`).
        if swing.open && !swing.scripted && !door.open && npcs.locked(&door) {
            bevy::log::debug!("npcs: {entity} is locked");
            commands.entity(entity).remove::<Swing>();
            continue;
        }
        let (Some((open, close)), Some(player)) = (door.clips, door.player) else {
            // Its clips not yet given, it waits, unless its model has none.
            if door.player.is_some() {
                let name = npcs.type_names.get(&door.kind).map(String::as_str);
                sound(entity, &door, swing.open, name);
                if turn_trigger(&mut npcs, &mut heights, &door, swing) {
                    door.open = swing.open;
                }
                commands.entity(entity).remove::<Swing>();
            }
            continue;
        };
        // Skip replaying the clip when the door is already in the target state
        // (docs/decisions/netscript.md, "Queued ActObj skips clip on a door already in state, and
        // mounts are omitted").
        if door.open != swing.open
            && let Ok((mut player, mut transitions)) = players.get_mut(player)
        {
            let clip = if swing.open { open } else { close };
            transitions
                .play(&mut player, clip, Duration::ZERO)
                .set_speed(speed.0);
        }
        let name = npcs.type_names.get(&door.kind).map(String::as_str);
        sound(entity, &door, swing.open, name);
        if turn_trigger(&mut npcs, &mut heights, &door, swing) {
            door.open = swing.open;
        }
        commands.entity(entity).remove::<Swing>();
    }
}

/// Stands each door placed open ([`Swing::placed_open`]) open at once: its trigger's cells free
/// already, as its sector came in with the trigger open, no sound, and its clip of opening at its
/// end, here or as [`door_clips`] gives it.
pub(super) fn stand_open(
    mut commands: Commands,
    mut doors: Query<(Entity, &mut Door, &Swing)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (entity, mut door, swing) in &mut doors {
        if !swing.at_once {
            continue;
        }
        door.open = true;
        if let (Some((open, _)), Some(player)) = (door.clips, door.player)
            && let Ok((mut player, mut transitions)) = players.get_mut(player)
        {
            transitions
                .play(&mut player, open, Duration::ZERO)
                .set_speed(AT_ONCE);
        }
        commands.entity(entity).remove::<Swing>();
    }
}

/// Opens or closes the cells of `door`'s trigger as `swing` turns it (bit 0 of the trigger's
/// state, docs/re/movement.md), keeps a hero's mark on it (#372), and enforces `0x415F00` /
/// `0x416280`'s 1,000 ms `0x4000` latch on triggers carrying flag `0x44` ([`PALISADE_GATES`]).
/// Returns `false` when the trigger is currently latched and refuses the state change.
pub(super) fn turn_trigger(
    npcs: &mut Npcs,
    heights: &mut Heights,
    door: &Door,
    swing: &Swing,
) -> bool {
    // A hero's swing alone marks it: the events 1 and 2 that would mark it too come with the
    // sender 0 in a game of one player (`0x415F00`, `0x416280`; docs/re/fight.md, "Doors in the
    // way").
    let Some(name) = door.trigger.as_ref() else {
        return true;
    };
    if npcs.latched.contains_key(name) {
        bevy::log::debug!("npcs: trigger {name} is latched");
        return false;
    }
    if swing.by_hero {
        npcs.marked.insert(name.clone());
    }
    let was_open = npcs.opened.contains(name);
    open_trigger(npcs, heights, name, swing.open);
    if was_open != swing.open && npcs.latching.contains(name) {
        npcs.latched.insert(name.clone(), LATCH_SECONDS);
    }
    true
}

/// Opens the trigger `name` of a container as it opens (`0x44BCD0`, #1380): its cells, if it has
/// any, freed; `containers::open` skips the shared `chestTrigger` so barrel and chest cells stay
/// solid (docs/decisions/items.md, "Containers emptied by their placements").
pub(crate) fn open_container_trigger(npcs: &mut Npcs, heights: &mut Heights, name: &str) {
    open_trigger(npcs, heights, name, true);
}

/// Closes the trigger `name` of a town stash as its window hides (`0x416280`, #1411).
pub(crate) fn close_container_trigger(npcs: &mut Npcs, heights: &mut Heights, name: &str) {
    open_trigger(npcs, heights, name, false);
}

/// Opens or closes the cells of the trigger `name`, bit 0 of its state, and keeps the state for
/// the sectors that come in.
pub(super) fn open_trigger(npcs: &mut Npcs, heights: &mut Heights, name: &str, open: bool) {
    let spots = npcs.triggers.get(name).cloned().unwrap_or_default();
    if open {
        npcs.opened.insert(name.to_owned());
    } else {
        npcs.opened.remove(name);
    }
    for spot in spots {
        for (cell, level) in spot_levels(heights, spot) {
            if open {
                heights.free(cell, level);
            } else {
                heights.occupy(cell, level);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palisade_gate_touched_by_set_obj_state_enforces_one_second_latch() {
        use std::time::Duration;

        let mut npcs = super::super::tests::bare_npcs();
        npcs.named
            .insert("gate_obj".to_owned(), "tr_gate".to_owned());
        npcs.named
            .insert("plain_obj".to_owned(), "tr_plain".to_owned());
        npcs.triggers
            .insert("tr_gate".to_owned(), vec![(10, 10, 0)]);
        npcs.triggers
            .insert("tr_plain".to_owned(), vec![(12, 10, 0)]);
        let mut heights = Heights::default();
        heights.occupy((10, 10), None);
        heights.occupy((12, 10), None);

        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .insert_resource(npcs)
            .insert_resource(heights)
            .insert_resource(hero::GameSpeed(1.0))
            .init_resource::<crate::scripts::ObjStates>()
            .add_message::<crate::forge_elements::Signal>()
            .add_message::<sfx::Play>()
            .add_systems(Update, (tick, script_states, swing).chain());

        // Spawn a palisade gate (`5676`) and an ordinary door (`5700`), both with a dummy player
        // so `swing` executes immediately without waiting for GLTF clips.
        let dummy_player = app.world_mut().spawn_empty().id();
        let gate = app
            .world_mut()
            .spawn(Door {
                kind: 5676,
                gltf: Handle::default(),
                clips: None,
                player: Some(dummy_player),
                open: false,
                trigger: Some("tr_gate".to_owned()),
                along: Vec2::X,
            })
            .id();
        let plain = app
            .world_mut()
            .spawn(Door {
                kind: 5700,
                gltf: Handle::default(),
                clips: None,
                player: Some(dummy_player),
                open: false,
                trigger: Some("tr_plain".to_owned()),
                along: Vec2::X,
            })
            .id();

        // `SetObjState` unbars & opens both: sets flag `0x04` (`latching`) on the palisade gate
        // only, and opening latches `tr_gate` for 1.0 s (`0x48B079`, `0x415F00`).
        app.world_mut()
            .resource_mut::<crate::scripts::ObjStates>()
            .0
            .extend([
                crate::scripts::ObjState {
                    name: "gate_obj".to_owned(),
                    barred: Some(false),
                    open: Some(true),
                    signal: false,
                    trigger: false,
                },
                crate::scripts::ObjState {
                    name: "plain_obj".to_owned(),
                    barred: Some(false),
                    open: Some(true),
                    signal: false,
                    trigger: false,
                },
            ]);
        app.update();
        assert!(app.world().get::<Door>(gate).unwrap().open);
        assert!(app.world().get::<Door>(plain).unwrap().open);
        assert!(app.world().resource::<Npcs>().latching.contains("tr_gate"));
        assert!(!app.world().resource::<Npcs>().latching.contains("tr_plain"));
        assert!(
            app.world()
                .resource::<Npcs>()
                .latched
                .contains_key("tr_gate")
        );
        assert!(app.world().resource::<Npcs>().opened.contains("tr_gate"));

        // Advance 0.5 s (< 1.0 s) and click both doors to close: palisade gate refuses state
        // change while latched, ordinary door closes immediately.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(500));
        app.world_mut()
            .entity_mut(gate)
            .insert(Swing::by_hero(false));
        app.world_mut()
            .entity_mut(plain)
            .insert(Swing::by_hero(false));
        app.update();
        assert!(app.world().get::<Door>(gate).unwrap().open);
        assert!(app.world().resource::<Npcs>().opened.contains("tr_gate"));
        assert!(!app.world().get::<Door>(plain).unwrap().open);
        assert!(!app.world().resource::<Npcs>().opened.contains("tr_plain"));

        // `SetObjState` bar/unbar (`0x06`/`0x07`) is never blocked by the `0x4000` latch.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::ZERO);
        app.world_mut()
            .resource_mut::<crate::scripts::ObjStates>()
            .0
            .push(crate::scripts::ObjState {
                name: "gate_obj".to_owned(),
                barred: Some(true),
                open: None,
                signal: false,
                trigger: false,
            });
        app.update();
        assert!(app.world().resource::<Npcs>().locked.contains("tr_gate"));
        app.world_mut()
            .resource_mut::<crate::scripts::ObjStates>()
            .0
            .push(crate::scripts::ObjState {
                name: "gate_obj".to_owned(),
                barred: Some(false),
                open: None,
                signal: false,
                trigger: false,
            });
        app.update();
        assert!(!app.world().resource::<Npcs>().locked.contains("tr_gate"));

        // Advance another 0.6 s (total 1.1 s > 1.0 s): latch expires and clicking closes the gate
        // and re-arms the 1.0 s latch (`0x416280`).
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(600));
        app.update();
        assert!(
            !app.world()
                .resource::<Npcs>()
                .latched
                .contains_key("tr_gate")
        );
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::ZERO);
        app.world_mut()
            .entity_mut(gate)
            .insert(Swing::by_hero(false));
        app.update();
        assert!(!app.world().get::<Door>(gate).unwrap().open);
        assert!(!app.world().resource::<Npcs>().opened.contains("tr_gate"));
        assert!(
            app.world()
                .resource::<Npcs>()
                .latched
                .contains_key("tr_gate")
        );
    }
}
