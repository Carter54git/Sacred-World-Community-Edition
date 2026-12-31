//! The Dwarf's mines: the sign that lays them ([`MineSign`]), the mines laid ([`Mine`]), their
//! laying and going off as blasts ([`Blast`]), [`mine`], and their lock taken off as the sign goes
//! ([`unlock_mines`]) (docs/re/effects.md, "The Dwarf's mines").

use super::*;

/// The Dwarf's sign of his mines, going with him (docs/decisions/spawning.md, "Following effects
/// go with their bearers"): its caster, the mines it still carries and
/// all it carried, its cooldown, the mines' damages and its level; its look is `mines`'.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the particles' mine sign (`opensacred_rules::particles::MineSign`), which the
// saves' layouts trace by name (#4097); RON writes no names.
#[serde(rename = "SpellMineSign")]
pub(crate) struct MineSign {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) left: u32,
    pub(super) total: u32,
    pub(super) cooldown: f32,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
}

impl MineSign {
    /// The share of its mines it still carries, the arc of its look (`0x7BA610`).
    pub(crate) fn share_left(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        let share = f64::from(self.left) / f64::from(self.total);
        #[expect(clippy::cast_possible_truncation, reason = "a share of 0 to 1")]
        let share = share as f32;
        share
    }
}

/// A mine lying where the sign laid it: its caster, its damages, its level and its time left;
/// its look is `mines`'.
#[derive(Component, Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
pub(crate) struct Mine {
    #[serde(with = "crate::names::required")]
    pub(super) caster: Entity,
    pub(super) damages: [f32; 4],
    pub(super) level: Level,
    pub(super) left: f32,
}

/// Takes the mines' lock off `caster` as its sign goes (`sdk_DESTROY`, `0x5FBDB0` at
/// `0x5FBE91`; [`spells::MINES_LOCK`]), where it is still there.
pub(super) fn unlock_mines(commands: &mut Commands, caster: Entity) {
    if let Ok(mut caster) = commands.get_entity(caster) {
        caster
            .entry::<crate::effects::Effects>()
            .and_modify(|mut effects| effects.take_off(&[u32::from(spells::MINES)]));
    }
}

/// The mines' sounds: the sign's `DWARF_TELLERMINE_LEGEN` as it lays one, at a rate's factor of
/// 0.45 and a tenth at random (`cParticleSystem_dwarf_mine_sign`, 1154, `0x7BA610`), and the
/// mine's `DWARF_TELLERMINE_EXPLOSION` as it goes off, of 0.3 and up to 0.4 more
/// (`cParticleSystem_dwarf_mine`, 1153, `0x7BAD70`).
pub(super) const MINE_LAID: u32 = 2110;
pub(super) const MINE_BLAST: u32 = 2111;

/// Each sign of mines goes with its Dwarf (docs/decisions/spawning.md, "Following effects go with
/// their bearers") and lays a mine where it stands once a second, unless
/// another lies within [`spells::MINES_APART`], until it carries none (`0x5B0719`); each mine goes
/// off as a hostile creature comes within its reach while its Dwarf is gone or stands
/// [`spells::MINE_SAFE`] or more off, or after [`spells::MINE_LIFE`] by itself, as a [`Blast`] of
/// its damages at the factor 1, its caster the Dwarf (`0x5B094A`, the object 794);
/// each laying and each blast with its sound ([`MINE_LAID`], [`MINE_BLAST`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(super) fn mine(
    mut commands: Commands,
    time: Res<Time>,
    mut signs: Query<(Entity, &mut MineSign, &mut Transform), Without<Mine>>,
    mut mines: Query<(Entity, &mut Mine, &Transform), Without<MineSign>>,
    casters: Query<&GlobalTransform, (With<Body>, Without<Dies>)>,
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
    (mut sounds, mut points): (
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::sfx::PlayAt>,
    ),
) {
    let dt = time.delta_secs();
    let laid: Vec<Vec3> = mines.iter().map(|(_, _, at)| at.translation).collect();
    for (entity, mut sign, mut transform) in &mut signs {
        let Ok(caster) = casters.get(sign.caster) else {
            commands.entity(entity).despawn();
            unlock_mines(&mut commands, sign.caster);
            continue;
        };
        transform.translation = caster.translation();
        sign.cooldown = (sign.cooldown - dt).max(0.0);
        let here = transform.translation;
        let near = laid
            .iter()
            .any(|at| (*at - here).xz().length() < spells::MINES_APART);
        if sign.cooldown > 0.0 || near {
            continue;
        }
        commands.spawn((
            Mine {
                caster: sign.caster,
                damages: sign.damages,
                level: sign.level,
                left: spells::MINE_LIFE,
            },
            Transform::from_translation(here),
            DespawnOnExit(AppState::InGame),
        ));
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(MINE_LAID),
            at: Some(entity),
            rate: (0.45, crate::sfx::Roll::Share(0.1)),
        });
        sign.left = sign.left.saturating_sub(1);
        sign.cooldown = BEAT;
        if sign.left == 0 {
            commands.entity(entity).despawn();
            unlock_mines(&mut commands, sign.caster);
        }
    }
    // The creatures on `level`, alive and hostile to the hero, nearer `centre` than `reach` and
    // their size: those that set a mine off.
    let near = |level: Level, centre: Vec2, reach: f32| {
        creatures
            .iter()
            .filter(move |(_, at, way, mind, health, size)| {
                way.creature
                    && way.level == level
                    && mind.hostile()
                    && health.current > 0
                    && (at.translation().xz() - centre).length()
                        < reach + size.map_or(arrows::size(0), |size| size.0)
            })
            .map(|(target, ..)| target)
    };
    for (entity, mut mine, at) in &mut mines {
        mine.left -= dt;
        let centre = at.translation.xz();
        let away = casters.get(mine.caster).map_or(true, |caster| {
            (caster.translation().xz() - centre).length() >= spells::MINE_SAFE
        });
        let touched = away
            && near(mine.level, centre, spells::MINE_REACH)
                .next()
                .is_some();
        if !touched && mine.left > 0.0 {
            continue;
        }
        debug!("spells: a mine of {} goes off", mine.caster);
        points.write(crate::sfx::PlayAt {
            sound: crate::sfx::Of::Id(MINE_BLAST),
            point: at.translation,
            rate: (0.3, crate::sfx::Roll::Share(0.4)),
            factor: 1.0,
        });
        commands.spawn((
            Blast::new(mine.caster, mine.damages, 1.0, mine.level),
            *at,
            DespawnOnExit(AppState::InGame),
        ));
        crate::explosions::blast(&mut commands, at.translation, false);
        commands.entity(entity).despawn();
    }
}
