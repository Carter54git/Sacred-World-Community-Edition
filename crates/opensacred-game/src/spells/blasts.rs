//! The blasts of the Dwarf's mines and the Dark Elf's bomb traps, the object 794 ([`Blast`],
//! [`blasts()`]): each strikes once, in the first frame of its burn that finds a foe
//! (docs/re/arts.md, "The objects' hits"; docs/re/effects.md, "The Dwarf's mines").

use opensacred_rules::arts::EXPLOSION_REACH;
use opensacred_rules::particles::EXPLOSION_BURNS;

use super::*;

/// A blast yet to strike (the object 794): its caster, its damages, its strikes' factor, its
/// level, and the time it still burns, from [`EXPLOSION_BURNS`].
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
// Named apart from the Daemon's charge's blast (`opensacred_rules::arts::Blast`), which the saves'
// layouts trace by name (#4097); RON writes no names.
#[serde(rename = "SpellBlast")]
pub(crate) struct Blast {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) damages: [f32; 4],
    pub(super) share: f32,
    pub(super) level: Level,
    pub(super) left: f32,
}

impl Blast {
    /// The blast of `caster`'s mine or trap of `damages` at the factor `share` on `level`, its
    /// whole burn ahead.
    pub(super) fn new(caster: Entity, damages: [f32; 4], share: f32, level: Level) -> Self {
        Self {
            caster,
            damages,
            share,
            level,
            left: EXPLOSION_BURNS,
        }
    }
}

/// Each blast, while it burns (its flags `0x400`), gathers at each frame its caster's foes within
/// [`EXPLOSION_REACH`] and their size (`0x5A85A8`, `fight::object_foes`); in the first frame
/// that gathers any it strikes each of them once and goes (`0x5ADFD3`, its cooldown `+0x11C` set
/// to −1); one that gathers none while it burns goes without a strike.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn blasts(
    mut commands: Commands,
    time: Res<Time>,
    mut blasts: Query<(Entity, &mut Blast, &Transform)>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &InTheWay,
            &ai::Mind,
            &Health,
            Option<&arrows::Size>,
        ),
        (Without<Body>, Without<Dies>),
    >,
    (heroes, casters): (
        Query<(Entity, &GlobalTransform, &Body, &Health), Without<Dies>>,
        Query<(Has<Body>, Option<&ai::Mind>)>,
    ),
    mut hits: MessageWriter<fight::Hit>,
) {
    for (entity, mut blast, at) in &mut blasts {
        blast.left -= time.delta_secs();
        if blast.left < 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let centre = at.translation.xz();
        let (hero, mind) = casters.get(blast.caster).unwrap_or((false, None));
        let struck: Vec<Entity> = fight::object_foes(
            (blast.caster, hero, mind),
            heroes
                .iter()
                .map(|(hero, at, body, health)| (hero, at.translation(), body, health)),
            creatures
                .iter()
                .map(|(target, at, way, mind, health, size)| {
                    (target, at.translation(), way, mind, health, size)
                }),
            blast.level,
        )
        .into_iter()
        .filter(|&(_, at, size)| (at - centre).length() < EXPLOSION_REACH + size)
        .map(|(target, ..)| target)
        .collect();
        if struck.is_empty() {
            continue;
        }
        debug!("spells: a blast of {} strikes {struck:?}", blast.caster);
        for target in struck {
            hits.write(fight::Hit {
                attacker: blast.caster,
                target,
                share: blast.share,
                ranged: false,
                art: None,
                fixed: Some(blast.damages),
                kind: fight::Kind::Plain,
                word: fight::Word::None,
                ward: true,
                object: true,
                weapon: None,
            });
        }
        commands.entity(entity).despawn();
    }
}
