//! The groups' lists of their members, in the order they joined, and what the group specials of
//! Anducar's guard, the demon prince and the prince's guards see of them and ask of them
//! ([`Lists`], [`Sights`], [`answer`]; docs/re/ai.md, "The group's list", "The other marks").

use std::collections::HashMap;

use bevy::prelude::*;
use opensacred_rules::casts::PRINCE_CALLS;
use opensacred_rules::minds::{Call, GroupSight, Member, Spot};

use crate::ai::{Mind, Thinks};
use crate::creature_casts::Casting;
use crate::crowd::InTheWay;
use crate::fight::Health;
use crate::frame::Step;
use crate::npcs::{Dies, Walk};
use crate::terrain::Level;

/// Each group's members by its number, in the order they joined it (`0xAB4490`, `0x4A9EF0`); a
/// member leaves as its entity goes, the list's last taking its index (`0x4AA1D0`).
#[derive(Resource, Default, Debug)]
pub struct Lists(HashMap<u32, Vec<Entity>>);

impl Lists {
    /// Whether `group`'s list holds `entity` (`0xAB4490`, `0x4A9EF0`): a creature moved to another
    /// group by `SetNPCState` stays in its old list (`0x4629EF`).
    pub fn holds(&self, group: u32, entity: Entity) -> bool {
        self.0
            .get(&group)
            .is_some_and(|members| members.contains(&entity))
    }

    /// The members of `group`, in the order they joined it.
    pub fn members(&self, group: u32) -> &[Entity] {
        self.0.get(&group).map_or(&[], Vec::as_slice)
    }

    /// Empties `group`'s list (`0x6AFD20`, called by `GroupGoto` `0x49FDC8` when over cap).
    pub fn clear(&mut self, group: u32) {
        self.0.remove(&group);
    }
}

/// The groups whose lists hold a creature, its body too while it lies: one moved to another
/// group stays in its old list (`SetNPCState`, `0x4629EF`).
#[derive(Component, Default, Debug)]
pub struct Listed(Vec<u32>);

/// A creature whose group a script set (`SetNPCState`), which joins that group's list.
#[derive(Event, Clone, Copy, Debug)]
pub(crate) struct Joins(pub(crate) Entity);

/// What each member of a group sees of its group's list at this tick ([`see`]), alongside the
/// first member's floor when another leads the list.
#[derive(Resource, Default, Debug)]
pub struct Sights(HashMap<Entity, (GroupSight, Option<Level>)>);

impl Sights {
    /// What `entity` sees of its group's list: nothing where it is in none.
    pub fn of(&self, entity: Entity) -> GroupSight {
        self.0
            .get(&entity)
            .map(|&(sight, _)| sight)
            .unwrap_or_default()
    }

    /// The floor of `entity`'s group's first member when another leads the list and stands on a
    /// known floor (`0x4DA8AB`).
    pub fn first_level(&self, entity: Entity) -> Option<Level> {
        self.0.get(&entity).and_then(|&(_, level)| level)
    }
}

/// `entity` joins the list of its mind's group, at its end, unless the list holds it already.
fn join(lists: &mut Lists, entity: Entity, mind: &Mind, listed: &mut Listed) {
    let Some(group) = mind.group else {
        return;
    };
    let list = lists.0.entry(group).or_default();
    if !list.contains(&entity) {
        list.push(entity);
    }
    if !listed.0.contains(&group) {
        listed.0.push(group);
    }
}

/// A creature made with a group joins its list (a fill's, `CreateNPC`'s, a sector's kept
/// creature made again: `0x47EFD0`, `0x483A46`, `0x4939F0`).
fn made(
    made: On<Insert<Mind>>,
    mut lists: ResMut<Lists>,
    mut members: Query<(&Mind, &mut Listed)>,
) {
    if let Ok((mind, mut listed)) = members.get_mut(made.entity) {
        join(&mut lists, made.entity, mind, &mut listed);
    }
}

/// A creature whose group a script set joins that group's list.
fn joins(joins: On<Joins>, mut lists: ResMut<Lists>, mut members: Query<(&Mind, &mut Listed)>) {
    if let Ok((mind, mut listed)) = members.get_mut(joins.0) {
        join(&mut lists, joins.0, mind, &mut listed);
    }
}

/// A creature that goes leaves each list it is in, the list's last member taking its index
/// (`0x463E6C`, `0x4AA1D0`); its death takes it out of none.
fn leaves(left: On<Remove<Listed>>, mut lists: ResMut<Lists>, listed: Query<&Listed>) {
    let Ok(listed) = listed.get(left.entity) else {
        return;
    };
    for group in &listed.0 {
        if let Some(list) = lists.0.get_mut(group) {
            if let Some(index) = list.iter().position(|&member| member == left.entity) {
                list.swap_remove(index);
            }
            if list.is_empty() {
                lists.0.remove(group);
            }
        }
    }
}

/// The ground's point under a world point.
fn spot(point: Vec3) -> Spot {
    Spot::new(point.x, point.z)
}

/// What each living member of a group sees of its group's list before the creatures think: its
/// index, the list's length, its first member where that is another (a body counts: where it
/// stands, the way it faces, whether it runs), and the members within [`PRINCE_CALLS`] that live
/// and are hostile to the hero, itself among them (`0x4D8385`, `0x4DA70B`, `0x4DB2FB`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
fn see(
    lists: Res<Lists>,
    mut sights: ResMut<Sights>,
    members: Query<
        (
            Entity,
            &Transform,
            Option<&Mind>,
            Option<&Walk>,
            Option<&Health>,
            Option<&InTheWay>,
            Has<Dies>,
        ),
        With<Listed>,
    >,
) {
    sights.0.clear();
    let lives = |mind: Option<&Mind>, health: Option<&Health>, dies: bool| {
        !dies && mind.is_some() && health.is_none_or(|health| health.current > 0)
    };
    for (entity, transform, mind, _, health, _, dies) in &members {
        let Some(mind) = mind.filter(|_| lives(mind, health, dies)) else {
            continue;
        };
        let Some(list) = mind.group.and_then(|group| lists.0.get(&group)) else {
            continue;
        };
        let here = transform.translation;
        let first_entry = list
            .first()
            .filter(|&&first| first != entity)
            .and_then(|&first| members.get(first).ok());
        let first = first_entry.map(|(_, first, _, walk, ..)| Member {
            at: spot(first.translation),
            facing: spot(first.rotation * Vec3::X),
            runs: walk.is_some_and(Walk::runs),
        });
        let first_level = first_entry.and_then(|(_, _, _, _, _, way, _)| way.map(|way| way.level));
        let near = list
            .iter()
            .filter_map(|&member| members.get(member).ok())
            .filter(|&(_, at, mind, _, health, _, dies)| {
                lives(mind, health, dies)
                    && mind.is_some_and(|mind| mind.hostile())
                    && (at.translation - here).xz().length() <= PRINCE_CALLS
            })
            .count();
        sights.0.insert(
            entity,
            (
                GroupSight {
                    index: list.iter().position(|&member| member == entity),
                    members: list.len(),
                    first,
                    near: u32::try_from(near).unwrap_or(u32::MAX),
                },
                first_level,
            ),
        );
    }
}

/// Answers what each creature's decision asked of its group's list: the demon prince's event
/// `0x100` at the hero to each member within [`PRINCE_CALLS`] of it that lives, is hostile to the
/// hero and fights nothing (`0x4D8385`), Anducar's guard's marks of its list set to 0
/// (`0x4DB1AB`); and turns at the hero a guard whose order of its fire at the hero's follower its
/// decision dropped (`0x4DB0B4`; a cast's end turns it in `creature_casts`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
fn answer(
    lists: Res<Lists>,
    mut minds: Query<(&Transform, &mut Mind, Has<Casting>, Option<&Health>), Without<Dies>>,
) {
    let mut calls = Vec::new();
    for (transform, mut mind, casting, _) in &mut minds {
        if let Some(call) = mind.thinks.takes_call()
            && let Some(list) = mind.group.and_then(|group| lists.0.get(&group))
        {
            calls.push((call, transform.translation, list.clone()));
        }
        if !casting && mind.thinks.turns_to_hero() {
            mind.takes_hero();
        }
    }
    for (call, here, list) in calls {
        for member in list {
            let Ok((at, mut mind, _, health)) = minds.get_mut(member) else {
                continue;
            };
            match call {
                Call::Members => {
                    // A member that lives, is hostile to the hero and fights nothing (`0x4EB890`
                    // of 0).
                    if health.is_none_or(|health| health.current > 0)
                        && mind.hostile()
                        && !mind.fighting()
                        && (at.translation - here).xz().length() <= PRINCE_CALLS
                    {
                        mind.send_at_hero();
                    }
                }
                Call::Unmarks => mind.unmark(),
            }
        }
    }
}

/// Removes dead or raised members ahead of the first living one from each group's list that
/// `GroupIsDead` asked of (`0x48C860`, `0x48CAE8`, `0x48CB10`), by swap-removal (`0x4AA1D0`), and
/// clears their group (`+0x249`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn prune(
    mut asked: MessageReader<crate::compass::GroupAsked>,
    mut lists: ResMut<Lists>,
    mut members: Query<(
        Option<&mut Mind>,
        Option<&mut crate::npcs::Stashed>,
        Option<&mut Listed>,
        Option<&Health>,
        Has<Dies>,
    )>,
) {
    let mut groups = Vec::new();
    for ask in asked.read() {
        if !groups.contains(&ask.group) {
            groups.push(ask.group);
        }
    }
    for group in groups {
        let Some(list) = lists.0.get_mut(&group) else {
            continue;
        };
        while let Some(&entity) = list.first() {
            let alive = members.get(entity).is_ok_and(|(mind, _, _, health, dies)| {
                !dies
                    && mind.is_some_and(|mind| mind.flags & crate::followers::RAISED == 0)
                    && health.is_none_or(|health| health.current > 0)
            });
            if alive {
                break;
            }
            list.swap_remove(0);
            if let Ok((mind, stashed, listed, _, _)) = members.get_mut(entity) {
                if let Some(mut mind) = mind {
                    mind.group = None;
                }
                if let Some(mut stashed) = stashed {
                    stashed.mind.group = None;
                }
                if let Some(mut listed) = listed {
                    listed.0.retain(|&g| g != group);
                }
            }
        }
        if list.is_empty() {
            lists.0.remove(&group);
        }
    }
}

/// The groups' lists and what their members see of them and ask of them.
pub struct GroupsPlugin;

impl Plugin for GroupsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lists>()
            .init_resource::<Sights>()
            .add_message::<crate::compass::GroupAsked>()
            .add_observer(made)
            .add_observer(joins)
            .add_observer(leaves)
            .add_systems(Update, prune.in_set(Step::Crowd).before(see))
            .add_systems(
                Update,
                (see.before(Thinks), answer.after(Thinks))
                    .in_set(Step::Crowd)
                    .run_if(crate::frame::ticked),
            );
    }
}

#[cfg(test)]
mod tests;
