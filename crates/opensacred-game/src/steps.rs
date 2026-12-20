//! The footsteps of the creatures other than the hero (#1171; docs/re/sound.md, "The other
//! creatures' footsteps"). A creature that walks or runs, a horse carried under its rider among
//! them (#1180), steps at its clip's motion's moments
//! (`tables/motions.ron`'s `floats_46`: the right foot's `[1]` and the left's `[0]`, and the
//! forelegs' `[3]` and `[2]` where not 0), each once a loop of the clip (`0x5941A0`); each step
//! plays at the creature, at the volume of its place, the sound its type takes (`0x68EB90`): the
//! humans' `footsteps_otherhuman` by the ground as the hero's, the animals', the big ones', the
//! metal clothes', the skeletons', the horses', the bigger ones', the tatzelwurms' and the
//! spiders', the wings of the fliers, at a rate of the sample's of 0.9 to 1.1 (0.6 to 0.8 for the
//! giant spiders); and the Big Demon's step jolts the screen (`0x639080`, the weather's event of
//! kind 12 of 18) and, where no sector's `Enter` made it, leaves a small fire (`fx::SmallFire`,
//! #3028).
//!
//! The types' sounds are the original's cascade worked out over its types' names
//! (`0x8EC328`): the two tables of name prefixes that `0x697860` fills, the lists of types, and the
//! names' parts. A flyer aloft (`flight::Aloft`, the original's `+0x1F4` bit `0x200000`) and the
//! type 54 step with the wings by the type's name; on the ground the cascade gives the flying
//! types no step (#3247).

use std::collections::HashMap;

use bevy::animation::graph::AnimationNodeType;
use bevy::prelude::*;
use opensacred_rules::weather::Event;

use crate::frame::{Playing, Unpaused};
use crate::game::{AppState, Data};
use crate::npcs::{Dies, Npc, Walk};
use crate::sfx::{self, Of, Roll};
use crate::terrain::Heights;

/// The profiles of the steps (`sndProfiles.pak`).
const HUMAN: u32 = 104;
const ANIMALS: u32 = 106;
const LIGHT: u32 = 103;
const BIG: u32 = 107;
const METAL: u32 = 109;
const SKELETONS: u32 = 108;
const HORSE: u32 = 105;
const BIGGER: u32 = 113;
const TATZEL: u32 = 112;
const SPIDERS: u32 = 114;
/// The wings, by their sound ids: the small, the big and the others.
const SMALL_WINGS: [u32; 2] = [1194, 1199];
const BIG_WINGS: [u32; 2] = [1197, 1198];
const WINGS: [u32; 2] = [1195, 1196];
/// The type whose steps are the big wings' wherever it is (`0x68EB90`).
const BIG_WINGED: u32 = 54;
/// The Big Demon, whose steps jolt the screen, and the giant spiders, whose steps are slower.
const BIG_DEMON: u32 = 53;
const GIANT_SPIDERS: [u32; 2] = [55, 237];
/// The jolt a Big Demon's step sends (`0x639080`).
const JOLT: u32 = 18;

/// The sound of a type's steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// A profile's group by the ground under the creature.
    Ground(u32, Ground),
    /// Two wings' sounds, one at even odds.
    Wings([u32; 2]),
}

/// How a step's group follows the ground (its cell's nature, the high nibble of its ground byte).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// As the hero's (`0x68EDDA`'s switch).
    Hero,
    /// The horses': 2 on water and swamp, 5 on the two roads and `IND-STONE`, else 1.
    Horse,
    /// The big ones': 2 on water and swamp, else 1.
    Big,
    /// One group whatever the ground.
    Only(u8),
}

/// The sound of the steps of a creature of the type `kind`, `aloft` or on the ground
/// (`0x68EB90`): the wings aloft and for the type 54, else the cascade's, none for a type that
/// makes none (the heroes' types and the flying types on the ground among them).
pub fn sound(kind: u32, aloft: bool) -> Option<Sound> {
    if aloft || kind == BIG_WINGED {
        return Some(Sound::Wings(wings(kind)));
    }
    let ground = |profile| Some(Sound::Ground(profile, Ground::Only(1)));
    match kind {
        4..=5
        | 78..=79
        | 82
        | 104
        | 133..=134
        | 182..=184
        | 216..=219
        | 222..=231
        | 238
        | 249
        | 257..=260
        | 262..=323
        | 326..=327
        | 361
        | 363
        | 368
        | 597..=598
        | 640..=663
        | 665..=688
        | 691..=705 => Some(Sound::Ground(HUMAN, Ground::Hero)),
        211..=212
        | 349
        | 512
        | 516
        | 520..=528
        | 530..=533
        | 536..=538
        | 540..=541
        | 543
        | 545
        | 567..=571
        | 573..=588
        | 591..=593
        | 599..=600 => ground(ANIMALS),
        33..=36
        | 47
        | 50
        | 57..=59
        | 69..=70
        | 73
        | 93
        | 95..=98
        | 106..=107
        | 119..=124
        | 189
        | 192
        | 197
        | 204
        | 210
        | 213
        | 329
        | 334
        | 339..=343
        | 346
        | 350
        | 711..=712 => Some(Sound::Ground(LIGHT, Ground::Only(4))),
        37
        | 39..=43
        | 45
        | 49
        | 51
        | 60..=62
        | 68
        | 77
        | 84
        | 89..=92
        | 137
        | 187
        | 196
        | 202
        | 205..=208
        | 253..=254
        | 330..=332
        | 344
        | 359..=360
        | 365..=367 => Some(Sound::Ground(BIG, Ground::Big)),
        38
        | 67
        | 76
        | 85..=87
        | 118
        | 127..=130
        | 142..=143
        | 171..=181
        | 185
        | 188
        | 214..=215
        | 245
        | 250..=252
        | 356..=357
        | 689..=690 => ground(METAL),
        32 | 48 | 80..=81 | 112..=117 | 131 | 355 | 708..=710 | 713..=714 => ground(SKELETONS),
        72 | 550..=558 => Some(Sound::Ground(HORSE, Ground::Horse)),
        52..=53 | 74 | 88 | 94 | 100..=103 => ground(BIGGER),
        55..=56 | 194 | 209 | 237 | 246 | 347..=348 => ground(TATZEL),
        71 | 75 | 99 | 109 | 234..=236 | 601 => ground(SPIDERS),
        _ => None,
    }
}

/// The wings of the type `kind`, by its name: the crows' small, the type 54's big, the others'
/// (the giant fly's and the hornets').
fn wings(kind: u32) -> [u32; 2] {
    match kind {
        BIG_WINGED => BIG_WINGS,
        513 | 589..=590 => SMALL_WINGS,
        _ => WINGS,
    }
}

/// The group of a step of `ground` on a cell of the nature `nature`.
fn group(ground: Ground, nature: u8) -> u8 {
    match ground {
        Ground::Hero => crate::sound::group_of(nature),
        Ground::Horse => match nature {
            0x5 | 0x9 | 0xA => 2,
            0xB..=0xD => 5,
            _ => 1,
        },
        Ground::Big => match nature {
            0x5 | 0x9 | 0xA => 2,
            _ => 1,
        },
        Ground::Only(group) => group,
    }
}

/// Whether a clip at `now` of its loop has passed `moment` since it was at `last`, once a loop.
fn passed(last: f32, now: f32, moment: f32) -> bool {
    if now >= last {
        last < moment && moment <= now
    } else {
        moment > last || moment <= now
    }
}

/// The moments of the steps of each motion by its clip's name, upper-cased without its `.GRN`,
/// which the hero's steps take too (`sound::step`).
#[derive(Resource, Default)]
pub struct Moments(HashMap<String, Vec<f32>>);

impl Moments {
    /// The moments of the steps of the clip `name`, none for a clip whose motion has none.
    pub fn of(&self, name: &str) -> &[f32] {
        self.0
            .get(&name.to_ascii_uppercase())
            .map_or(&[], Vec::as_slice)
    }
}

/// The bones that a step's moment steps with, by its index among [`Moments::of`]'s: the right
/// foot's (36), the left foot's (37), the right hand's and the left hand's (`0x598410` to
/// `0x598740`; docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)").
pub(crate) const STEP_BONES: [&str; 4] = [
    "Bip01 R Foot",
    "Bip01 L Foot",
    "Bip01 R Hand",
    "Bip01 L Hand",
];

/// The point of the step of `walker`, which stands at `place`, at its moment of the index `index`:
/// its stepping bone's ([`STEP_BONES`]) on the ground, at its place's height (`0x639217`,
/// `0x63952C`); none where its model has not the bone.
pub(crate) fn step_point(
    walker: Entity,
    place: Vec3,
    index: usize,
    children: &Query<&Children>,
    (bones, worn): (&Query<(&Name, &GlobalTransform)>, &crate::making::Worn),
) -> Option<Vec3> {
    let bone = STEP_BONES.get(index)?;
    crate::making::bone(walker, &[bone], children, (bones, worn)).map(|at| at.with_y(place.y))
}

/// The types whose feet's moments step without their bones, and those whose right foot's does
/// (docs/re/sound.md, "The other creatures' footsteps").
const BONELESS_FEET: [u32; 2] = [55, 56];
const BONELESS_RIGHT_FOOT: [u32; 4] = [71, 75, 99, 109];

/// The moments of the indices `passing` of `walker`, of the type `kind`, which stands at `place`,
/// that make a step, each with its point where its model has the bone ([`step_point`]).
/// A foot's moment of a walker `winged` (aloft, or the Daemon in 1094's form) plays its wings
/// with no bone asked (`0x5984F7`, `0x5985D4`), and those of [`BONELESS_FEET`] and the right
/// foot's of [`BONELESS_RIGHT_FOOT`] step without it; any other whose bone its model lacks, or
/// whose model is not loaded, makes no step at all: no sound, no footprint, no fire and no jolt
/// (`0x44CA30` at `0x59849B`, `0x598588`, `0x59865D`, `0x598704`).
pub(crate) fn steps_made(
    walker: Entity,
    (place, kind, winged): (Vec3, u32, bool),
    passing: impl IntoIterator<Item = usize>,
    children: &Query<&Children>,
    (bones, worn): (&Query<(&Name, &GlobalTransform)>, &crate::making::Worn),
) -> Vec<(usize, Option<Vec3>)> {
    passing
        .into_iter()
        .filter_map(|index| {
            let point = step_point(walker, place, index, children, (bones, worn));
            let foot = index < 2;
            let boneless = foot
                && (winged
                    || BONELESS_FEET.contains(&kind)
                    || (index == 0 && BONELESS_RIGHT_FOOT.contains(&kind)));
            (point.is_some() || boneless).then_some((index, point))
        })
        .collect()
}

/// The creature types that lay footprints (`0x426480`,
/// `opensacred_rules::particles::lays_footprints`; #3066).
#[derive(Resource, Default)]
struct Printing(std::collections::HashSet<u32>);

/// Where a walking creature's clip was at the last frame, of its loop.
#[derive(Component)]
struct Stepped(f32);

fn begin(mut commands: Commands, data: Option<Res<Data>>) {
    let mut moments = Moments::default();
    if let Some(motions) = data.as_ref().and_then(|data| data.0.tables.motions().ok()) {
        for motion in motions {
            let [left, right, left_hand, right_hand] = motion.floats_46;
            let mut at = vec![right, left];
            if left_hand != 0.0 || right_hand != 0.0 {
                at.extend([right_hand, left_hand]);
            }
            let name = motion.name.to_ascii_uppercase();
            let name = name.strip_suffix(".GRN").unwrap_or(&name).to_owned();
            if motion.floats_46.iter().any(|&m| m != 0.0) {
                moments.0.insert(name, at);
            }
        }
    }
    commands.insert_resource(moments);
    let mut printing = Printing::default();
    if let Some((creatures, items)) = data
        .as_ref()
        .and_then(|data| Some((data.0.tables.creatures().ok()?, data.0.tables.items().ok()?)))
    {
        let classes: HashMap<u32, u8> = items.iter().map(|item| (item.slot, item.class)).collect();
        printing.0 = creatures
            .iter()
            .filter(|creature| {
                let item = classes.get(&creature.id).copied().unwrap_or(0);
                opensacred_rules::particles::lays_footprints(creature.class, item)
            })
            .map(|creature| creature.id)
            .collect();
    }
    commands.insert_resource(printing);
}

/// Plays the steps of the creatures that walk or run, and the Big Demon's jolts.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn step(
    mut commands: Commands,
    (moments, printing): (Res<Moments>, Res<Printing>),
    walkers: Query<
        (
            Entity,
            &Npc,
            (Option<&Walk>, Option<&crate::npcs::Steered>),
            &GlobalTransform,
            (&crate::ai::Mind, Has<crate::flight::Aloft>),
            (Option<&Stepped>, Option<&crate::crowd::InTheWay>),
        ),
        Without<Dies>,
    >,
    players: Query<(&AnimationPlayer, &AnimationGraphHandle)>,
    (graphs, clips, settings): (
        Res<Assets<AnimationGraph>>,
        Res<Assets<AnimationClip>>,
        Option<Res<crate::settings::Settings>>,
    ),
    (heights, children, bones, worn): (
        Res<Heights>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut sfx, mut sounds, mut weather, mut fires, mut prints): (
        ResMut<sfx::Sfx>,
        MessageWriter<sfx::Play>,
        Option<ResMut<crate::weather::Weather>>,
        MessageWriter<crate::fx::SmallFire>,
        MessageWriter<crate::footprints::Step>,
    ),
) {
    for (entity, npc, (walk, steered), at, (mind, aloft), (stepped, way)) in &walkers {
        let moving = match (walk, steered) {
            (Some(walk), _) => npc.walking(walk),
            (None, Some(steered)) => npc.steered(steered),
            (None, None) => None,
        };
        let Some((player, node, name, _)) = moving else {
            continue;
        };
        let at_moments = moments.of(name);
        if at_moments.is_empty() {
            continue;
        }
        let Ok((player, graph)) = players.get(player) else {
            continue;
        };
        let duration = graphs
            .get(graph)
            .and_then(|graph| graph.get(node))
            .and_then(|node| match &node.node_type {
                AnimationNodeType::Clip(clip) => clips.get(clip),
                _ => None,
            })
            .map_or(0.0, AnimationClip::duration);
        let Some(active) = player.animation(node) else {
            continue;
        };
        if duration <= 0.0 {
            continue;
        }
        let now = (active.seek_time() / duration).rem_euclid(1.0);
        commands.entity(entity).insert(Stepped(now));
        let Some(&Stepped(last)) = stepped else {
            continue;
        };
        let kind = mind.thinks.creature;
        // Backwards, its clip's place falls, and passes the moments from above (#3948).
        let backwards = walk.is_some_and(crate::npcs::Walk::is_backwards);
        let passing = at_moments
            .iter()
            .enumerate()
            .filter(|&(_, &moment)| {
                if backwards {
                    passed(now, last, moment)
                } else {
                    passed(last, now, moment)
                }
            })
            .map(|(index, _)| index);
        let place = at.translation();
        let made = steps_made(
            entity,
            (place, kind, aloft),
            passing,
            &children,
            (&bones, &worn),
        );
        for (_, point) in made {
            if kind == BIG_DEMON
                && let Some(weather) = weather.as_mut()
            {
                weather.set(Event::Jolt(JOLT));
            }
            // A small fire at the step of a Big Demon that no sector's `Enter` made (`+0x14` bit
            // `0x80000000`, `0x5FE4B0`), the demon its caster (`0x639492`–`0x639532`, #3028): at
            // its stepping foot's point, its object at the demon's place.
            if kind == BIG_DEMON
                && !mind.thinks.enter
                && let Some(point) = point
            {
                fires.write(crate::fx::SmallFire {
                    at: point,
                    object: Some(place),
                    level: way.and_then(|way| way.level),
                    caster: Some(entity),
                    breath: false,
                });
            }
            // Its footprint, on the ground and of a type that lays them, but the Big Demon's, whose
            // steps leave fires (`0x639080`, `0x426480`, #3066).
            if !aloft
                && kind != BIG_DEMON
                && way.is_none_or(|way| way.level.is_none())
                && printing.0.contains(&kind)
            {
                prints.write(crate::footprints::Step {
                    at: at.translation(),
                    facing: at.rotation() * Vec3::X,
                });
            }
            // No footstep at the lowest sound quality (`0x68EBBF`).
            let Some(sound) =
                sound(kind, aloft).filter(|_| !crate::settings::low_sound(settings.as_deref()))
            else {
                continue;
            };
            let base = if GIANT_SPIDERS.contains(&kind) {
                0.1
            } else {
                0.4
            };
            let of = match sound {
                Sound::Ground(profile, ground) => {
                    let place = at.translation();
                    let nature = heights.step_nature(place.x, place.z).unwrap_or(0);
                    Of::Profile(profile, group(ground, nature))
                }
                Sound::Wings(pair) => Of::Id(pair[usize::try_from(sfx.dice.below(2)).unwrap_or(0)]),
            };
            sounds.write(sfx::Play {
                sound: of,
                at: Some(entity),
                rate: (base, Roll::Share(0.2)),
            });
        }
    }
}

/// The footsteps of the creatures other than the hero.
pub struct StepsPlugin;

impl Plugin for StepsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(
                Update,
                step.run_if(resource_exists::<Moments>)
                    .in_set(Playing)
                    .in_set(Unpaused),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clips_moments_are_found_by_its_name_in_any_case() {
        let moments = Moments(HashMap::from([(
            "DAEM_ATTACK_SPECIAL05".to_owned(),
            vec![0.367, 0.089, 0.923, 0.645],
        )]));
        assert_eq!(
            moments.of("daem_attack_special05"),
            [0.367, 0.089, 0.923, 0.645]
        );
        assert!(moments.of("DAEM_WALK_BH").is_empty());
    }

    #[test]
    fn a_type_steps_by_its_sound() {
        assert_eq!(sound(300, false), Some(Sound::Ground(HUMAN, Ground::Hero)));
        assert_eq!(
            sound(53, false),
            Some(Sound::Ground(BIGGER, Ground::Only(1)))
        );
        assert_eq!(sound(54, false), Some(Sound::Wings(BIG_WINGS)));
        assert_eq!(sound(551, false), Some(Sound::Ground(HORSE, Ground::Horse)));
        assert_eq!(sound(1, false), None);
        assert_eq!(group(Ground::Horse, 0xC), 5);
        assert_eq!(group(Ground::Big, 0x5), 2);
    }

    #[test]
    fn a_flyer_flaps_its_wings_aloft_alone() {
        // Aloft, by its type's name; on the ground, the cascade gives it no step.
        assert_eq!(sound(513, true), Some(Sound::Wings(SMALL_WINGS)));
        assert_eq!(sound(190, true), Some(Sound::Wings(WINGS)));
        assert_eq!(sound(54, true), Some(Sound::Wings(BIG_WINGS)));
        for kind in [190, 193, 335, 336, 513, 589, 590] {
            assert_eq!(sound(kind, false), None, "{kind}");
        }
    }

    #[test]
    fn a_moment_is_passed_once_a_loop() {
        assert!(passed(0.1, 0.3, 0.2));
        assert!(!passed(0.2, 0.3, 0.2));
        assert!(passed(0.9, 0.1, 0.95));
        assert!(passed(0.9, 0.1, 0.05));
        assert!(!passed(0.9, 0.1, 0.5));
    }

    #[test]
    fn a_moment_whose_bone_the_model_lacks_makes_no_step() {
        // docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)", "A
        // model without the bone", and docs/re/sound.md, "The other creatures' footsteps": a
        // model of the right foot alone steps at its moment alone, and one not loaded, of no
        // bones yet, at none, but for its feet's wings aloft and the types that step without.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let place = Vec3::new(100.0, 7.0, 200.0);
        let right = world
            .spawn((
                Name::new(STEP_BONES[0]),
                GlobalTransform::from_translation(Vec3::new(110.0, 12.0, 195.0)),
            ))
            .id();
        let one_foot = world
            .spawn(GlobalTransform::from_translation(place))
            .add_child(right)
            .id();
        let loading = world.spawn(GlobalTransform::from_translation(place)).id();
        let made = world
            .run_system_once(
                move |children: Query<&Children>,
                      bones: Query<(&Name, &GlobalTransform)>,
                      worn: crate::making::Worn| {
                    let made = |walker, kind, winged| {
                        steps_made(
                            walker,
                            (place, kind, winged),
                            [0, 1, 2, 3],
                            &children,
                            (&bones, &worn),
                        )
                    };
                    [
                        made(one_foot, 76, false),
                        made(loading, 76, false),
                        made(loading, 76, true),
                        made(loading, 55, false),
                        made(loading, 71, false),
                    ]
                },
            )
            .expect("the steps are made");
        assert_eq!(made[0], [(0, Some(Vec3::new(110.0, 7.0, 195.0)))]);
        assert!(made[1].is_empty());
        // The feet alone, with no point: the hands ask their bones whatever the type.
        assert_eq!(made[2], [(0, None), (1, None)]);
        assert_eq!(made[3], [(0, None), (1, None)]);
        assert_eq!(made[4], [(0, None)]);
    }

    #[test]
    fn a_step_stands_at_its_moments_foot_on_its_walkers_ground() {
        // docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)": the
        // moment [1] steps with the right foot, [0] with the left, at the height of the walker's
        // place; none where the model has not the bone.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let place = Vec3::new(100.0, 7.0, 200.0);
        let foot = |world: &mut World, name: &'static str, at: Vec3| {
            world
                .spawn((Name::new(name), GlobalTransform::from_translation(at)))
                .id()
        };
        let right = foot(&mut world, "Bip01 R Foot", Vec3::new(110.0, 12.0, 195.0));
        let left = foot(&mut world, "Bip01 L Foot", Vec3::new(90.0, 9.0, 205.0));
        let walker = world
            .spawn(GlobalTransform::from_translation(place))
            .add_children(&[right, left])
            .id();
        let points = world
            .run_system_once(
                move |children: Query<&Children>,
                      bones: Query<(&Name, &GlobalTransform)>,
                      worn: crate::making::Worn| {
                    [0, 1, 2, 4]
                        .map(|index| step_point(walker, place, index, &children, (&bones, &worn)))
                },
            )
            .expect("the points are found");
        assert_eq!(
            points,
            [
                Some(Vec3::new(110.0, 7.0, 195.0)),
                Some(Vec3::new(90.0, 7.0, 205.0)),
                None,
                None
            ]
        );
    }
}
