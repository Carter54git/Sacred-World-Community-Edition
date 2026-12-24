//! The hurled blades' strikes (the Seraphim's): the item in the hero's hand that strikes
//! ([`Blade`]), the bones it strikes from ([`blade_bones`]), and the strikes at each of the
//! world's ticks ([`blades()`]).

use super::*;

/// The item in a hero's hand that its hurled blades strike with (`0x5038F0`): the one in its
/// right hand, else its left's (`+0x1D8`, `+0x1D4`), and its size (`items.pak +0x14`, 50 for 0,
/// `0x428CE0`); a hero without one strikes nothing with them.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Blade {
    pub right: bool,
    pub size: f32,
}

/// The bones whose point the hurled blades strike from, by the hand of the hero's [`Blade`]: the
/// hero's own socket of the item in that hand, else the hand.
pub(super) fn blade_bones(blade: Blade) -> [&'static str; 2] {
    if blade.right {
        ["Bone_weapon_01", HAND_BONE]
    } else {
        ["Bone_weapon_02", "Bip01 L Hand"]
    }
}

/// The hurled blades' strikes (the Seraphim's 1054, `0x5038F0`), at each of the world's ticks
/// as its executor runs: the point of the hero's socket of its [`Blade`] (`0x44CA30` of
/// `Bone_weapon_01` or `Bone_weapon_02`), and the living creature nearest it that it touches by
/// the two sizes (`arts::blade_touches`, the creature's `arrows::Size`), where it is hostile and
/// not the one struck last, takes a strike of the art's level and factor and becomes the last.
/// The original takes the first object of its sectors' lists that the point touches
/// (`0x600340`), of any kind, and strikes nothing that tick where that is the last struck or one
/// it may not strike (`0x549000`); the nearest creature stands for the first
/// (docs/decisions/arts.md, "Hurled blade strikes the nearest creature it touches").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
pub(super) fn blades(
    tick: Res<WorldTick>,
    mut heroes: Query<
        (
            Entity,
            &mut Playing,
            Option<&Blade>,
            Option<&Making>,
            Option<&Body>,
        ),
        Without<Dies>,
    >,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &Mind,
            &Health,
            Option<&crate::arrows::Size>,
            Option<&crate::crowd::InTheWay>,
        ),
        (Without<Dies>, Without<Body>),
    >,
    (children, bones, worn): (Query<&Children>, Query<(&Name, &GlobalTransform)>, Worn),
    (mut hits, mut sparks, mut blows): (
        MessageWriter<fight::Hit>,
        MessageWriter<Spark>,
        MessageWriter<crate::sfx::Blow>,
    ),
) {
    if tick.seconds.is_none() {
        return;
    }
    for (hero, mut playing, blade, making, body) in &mut heroes {
        // From the first run past its clip's blend (docs/re/arts.md, "The wait for the clip's
        // blend"), which `styles::make` before this tells (`Playing::blended`).
        if playing.style != Style::Blades || playing.blend > 0.0 {
            continue;
        }
        let Some(blade) = blade.copied() else {
            continue;
        };
        let Some(point) = bone(hero, &blade_bones(blade), &children, (&bones, &worn)) else {
            continue;
        };
        // Only living creatures on the hero's own layer (`+0x24`, `0x600340`).
        let hero_level = body.and_then(Body::level);
        let touched = creatures
            .iter()
            .filter(|&(.., health, _, way)| {
                health.current > 0 && way.and_then(|way| way.level) == hero_level
            })
            .map(|(entity, at, mind, _, size, _)| {
                let distance = (at.translation() - point).xz().length();
                let size = size.map_or(opensacred_rules::arrows::SIZE, |size| size.0);
                (entity, mind.hostile(), distance, size)
            })
            .filter(|&(.., distance, size)| arts::blade_touches(distance, size, blade.size))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((entity, true, ..)) = touched
            && Some(entity) != playing.last
        {
            blows.write(crate::sfx::Blow::Swing {
                striker: hero,
                air: None,
            });
            hits.write(fight::Hit {
                fixed: None,
                kind: fight::Kind::Art,
                word: fight::Word::None,
                ward: false,
                object: false,
                weapon: None,
                attacker: hero,
                target: entity,
                share: playing.factor,
                ranged: false,
                art: Some(playing.level),
            });
            if let Some(making) = making {
                sparks.write(Spark {
                    art: making.art,
                    by: hero,
                    on: entity,
                });
            }
            playing.last = Some(entity);
        }
    }
}
