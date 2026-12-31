//! The casts that the scripts order (#1871): a script's `Attack` of a spell's art at once or at
//! its turn ([`ScriptCast`]), waiting for its caster to come ([`PendingCasts`], [`pending`]) and
//! made a [`Casting`] ([`ordered`]).

use super::*;

/// A cast that a script's `Attack` of a spell's art orders, at once or at its turn (the event
/// `0x105`; #1871): its spell, its target (`Entity::PLACEHOLDER` for a place) and its target's
/// place as it was ordered, made a [`Casting`] at its target's place as it comes. A save keeps it
/// as a cast at that place (`npcs::SavedQueue`, #2890): the target's entity is the run's own.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScriptCast {
    pub(super) spell: u16,
    #[serde(skip, default = "at_a_place")]
    pub(crate) target: Entity,
    pub(crate) point: Vec3,
}

/// The target of a cast at a place ([`ScriptCast`]).
pub(super) fn at_a_place() -> Entity {
    Entity::PLACEHOLDER
}

impl ScriptCast {
    pub fn new(spell: u16, target: Entity, point: Vec3) -> Self {
        Self {
            spell,
            target,
            point,
        }
    }
}

/// The scripts' casts at once by creatures that their runs make, which come in a later frame
/// (#1871): each caster's name, its cast, and how long it still waits.
#[derive(Resource, Default)]
pub struct PendingCasts(Vec<(String, ScriptCast, f32)>);

impl PendingCasts {
    /// Keeps `cast` for the creature of the name `name` until it comes, for [`PENDING`] seconds.
    pub fn wait(&mut self, name: String, cast: ScriptCast) {
        self.0.push((name, cast, PENDING));
    }
}

/// How long a script's cast waits for its caster to come.
pub(super) const PENDING: f32 = 2.0;

/// Gives each pending cast to its caster once it comes, or drops it after its wait.
pub(super) fn pending(
    mut commands: Commands,
    time: Res<Time>,
    mut pending: ResMut<PendingCasts>,
    named: Query<(Entity, &crate::npcs::ScriptName), Without<Dies>>,
) {
    if pending.0.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    pending.0.retain_mut(|(name, cast, left)| {
        if let Some((caster, _)) = named.iter().find(|(_, named)| named.0 == *name) {
            debug!("creature_casts: {caster}, {name}, comes for its script's cast");
            commands.entity(caster).insert(*cast);
            return false;
        }
        *left -= dt;
        *left > 0.0
    });
}

/// Makes each script's cast a [`Casting`] at its target's place, or at its point where the target
/// is gone or a place.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(super) fn ordered(
    mut commands: Commands,
    casts: Query<(Entity, &ScriptCast), (Without<Casting>, Without<Dies>)>,
    places: Query<&GlobalTransform>,
) {
    for (entity, cast) in &casts {
        let point = places
            .get(cast.target)
            .map_or(cast.point, GlobalTransform::translation);
        debug!(
            "creature_casts: {entity} casts {} at {} by a script",
            cast.spell, cast.target
        );
        commands
            .entity(entity)
            .remove::<ScriptCast>()
            .insert(Casting::new(cast.spell, 0, cast.target, point));
    }
}
