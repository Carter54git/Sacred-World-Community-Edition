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
//! type 54 step with the wings by the type's name; on the ground each type follows the cascade's
//! own matches (#3247).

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
const HERO_MALE: u32 = 102;
/// The wings, by their sound ids: the small, the big and the others (`0x68EB90`).
const SMALL_WINGS: [u32; 2] = [1194, 1199];
const BIG_WINGS: [u32; 2] = [1197, 1198];
const WINGS: [u32; 2] = [1195, 1196];
/// The type whose steps are the wings' wherever it is (`0x68EB90`).
const BIG_WINGED: u32 = 54;
/// The Big Demon, whose steps jolt the screen (`0x639080`).
const BIG_DEMON: u32 = 53;
/// The jolt a Big Demon's step sends (`0x639080`).
const JOLT: u32 = 18;

/// The first prefix table of `0x697860` (`+0xBCF4`, 35 `TYPE_NPC_*` prefixes):
/// `footsteps_otherhuman` (104) by the ground as the hero's (docs/re/sound.md, "The two tables").
const HUMAN_PREFIXES: [&str; 35] = [
    "TYPE_NPC_ANDUCAR",
    "TYPE_NPC_AMAZONE",
    "TYPE_NPC_BAR_FEM",
    "TYPE_NPC_BARBARIAN",
    "TYPE_NPC_BARONESS",
    "TYPE_NPC_BLACK_MAGICIAN",
    "TYPE_NPC_BLACKSMITH",
    "TYPE_NPC_CITIZEN",
    "TYPE_NPC_DARKELVE",
    "TYPE_NPC_DEMODREY",
    "TYPE_NPC_DRUID",
    "TYPE_NPC_DRYAD",
    "TYPE_NPC_ELVE",
    "TYPE_NPC_FARMER",
    "TYPE_NPC_GAUKLER",
    "TYPE_NPC_GARGADUK",
    "TYPE_NPC_MERCHAND",
    "TYPE_NPC_NOBLE",
    "TYPE_NPC_NOVIZIN",
    "TYPE_NPC_PRIEST",
    "TYPE_NPC_PRUTUK",
    "TYPE_NPC_RAEUBER",
    "TYPE_NPC_ROCHEFORD",
    "TYPE_NPC_SHARIFA",
    "TYPE_NPC_SHARIFO",
    "TYPE_NPC_SOLDIER",
    "TYPE_NPC_SORCERESS",
    "TYPE_NPC_THIEF",
    "TYPE_NPC_TUKTUK",
    "TYPE_NPC_VALOR",
    "TYPE_NPC_VILYA_UW",
    "TYPE_NPC_WIZARD",
    "TYPE_NPC_WITCH",
    "TYPE_NPC_WIRT",
    "TYPE_NPC_WUESTLING",
];

/// The second prefix table of `0x697860` (`+0xBD00`, 12 prefixes): `footsteps_otheranimals` (106),
/// group 1 (docs/re/sound.md, "The two tables").
const ANIMAL_PREFIXES: [&str; 12] = [
    "TYPE_NATURE_BULL",
    "TYPE_NATURE_BEAR",
    "TYPE_NATURE_COW",
    "TYPE_NATURE_DEER",
    "TYPE_NATURE_PIG",
    "TYPE_NATURE_RABBIT",
    "TYPE_NATURE_RED_DEER",
    "TYPE_NATURE_WILD_BOAR",
    "TYPE_NATURE_WOLF",
    "TYPE_NPC_TERRORSPRINTER",
    "TYPE_NPC_CHAMP",
    "TYPE_NPC_MAGIER",
];

/// The wing substrings checked by `0x68EB90` (`0x9DED9C`–`0x9DEDEC`).
const SMALL_WING_NAMES: [&str; 6] = ["CROW", "BAT", "CHICKEN", "EISVOGEL", "PAPAGEI", "VAMPBAT"];
const BIG_WING_NAMES: [&str; 3] = ["DRAGON", "FLIGHT_LIZARD", "FLIGHT_DEMON"];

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

/// Whether `name` matches `prefix` under `0x68EB90`'s `strncmp` over the shorter length.
fn prefix_match(name: &str, prefix: &str) -> bool {
    !name.is_empty() && (name.starts_with(prefix) || prefix.starts_with(name))
}

/// Whether `kind` is in `0x68EB90`'s numeric `LIGHT` (103, group 4) switch.
fn is_light(kind: u32) -> bool {
    matches!(
        kind,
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
            | 711..=712
    )
}

/// Whether `kind` is in `0x68EB90`'s numeric `BIG` (107, [`Ground::Big`]) switch.
fn is_big(kind: u32) -> bool {
    matches!(
        kind,
        37 | 39..=43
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
            | 365..=367
    )
}

/// Whether `name` is a giant spider (`TYPE_NPC_GIGANT_SPIDER*`), whose step rate is 0.3 lower
/// (`0x68EB90`; docs/re/sound.md, "The other creatures' footsteps").
fn is_giant_spider(name: Option<&str>) -> bool {
    name.and_then(|name| name.strip_prefix("TYPE_"))
        .is_some_and(|rest| rest.starts_with("NPC_GIGANT_SPIDER"))
}

/// The sound of the steps of a creature of the type `kind` and type name `name` (from
/// `tables/type_names.ron`), `aloft` or on the ground (`0x68EB90`, `0x697860`; docs/re/sound.md,
/// "The other creatures' footsteps"): the wings aloft and for the type 54, else the two prefix
/// tables (`+0xBCF4`, `+0xBD00`), the numeric `LIGHT` (103) and `BIG` (107) cases, and the
/// `TYPE_` name cascade; none for a type left unmatched.
pub fn sound(kind: u32, name: Option<&str>, aloft: bool) -> Option<Sound> {
    if aloft || kind == BIG_WINGED {
        return Some(Sound::Wings(wings(name)));
    }
    let ground = |profile| Some(Sound::Ground(profile, Ground::Only(1)));
    if let Some(name) = name {
        if HUMAN_PREFIXES
            .iter()
            .any(|&prefix| prefix_match(name, prefix))
        {
            return Some(Sound::Ground(HUMAN, Ground::Hero));
        }
        if ANIMAL_PREFIXES
            .iter()
            .any(|&prefix| prefix_match(name, prefix))
        {
            return ground(ANIMALS);
        }
    }
    if is_light(kind) {
        return Some(Sound::Ground(LIGHT, Ground::Only(4)));
    }
    if is_big(kind) {
        return Some(Sound::Ground(BIG, Ground::Big));
    }
    let rest = name?.strip_prefix("TYPE_")?;
    if rest.starts_with("NATURE_HORSE") || rest.starts_with("NPC_UNICORN") {
        Some(Sound::Ground(HORSE, Ground::Horse))
    } else if rest.starts_with("NPC_FEUERGHUL") {
        Some(Sound::Ground(HERO_MALE, Ground::Only(4)))
    } else if rest.starts_with("NPC_DRAGON") || rest.starts_with("NPC_BIG_DEMON") {
        ground(BIGGER)
    } else if [
        "NPC_ORC_",
        "NPC_WARRIOR",
        "NPC_GOBLIN",
        "NPC_PIRATE",
        "NPC_UPIRATE",
        "NPC_DPIRATE",
        "NPC_ANDUCAR_GARDE",
        "NPC_GLORB",
        "NPC_DAEMONENFUERST",
    ]
    .iter()
    .any(|&prefix| rest.starts_with(prefix))
    {
        ground(METAL)
    } else if [
        "NPC_TATZELANNOY",
        "NPC_GIGANT_SPIDER",
        "NPC_KILLERKRABBE",
        "NPC_RUINENASSEL",
    ]
    .iter()
    .any(|&prefix| rest.starts_with(prefix))
    {
        ground(TATZEL)
    } else if ["NPC_SPIDER_M", "NPC_SMALLSPIDER", "NPC_MED_SPIDER"]
        .iter()
        .any(|&prefix| rest.starts_with(prefix))
    {
        ground(SPIDERS)
    } else if ["NPC_SKELETON", "NPC_DWARF_SKELETON"]
        .iter()
        .any(|&prefix| rest.starts_with(prefix))
    {
        ground(SKELETONS)
    } else {
        None
    }
}

/// The wings of a creature of the type name `name` (`0x68EB90`, `0x9DED9C`–`0x9DEDEC`): small
/// wings for `CROW`, `BAT`, `CHICKEN`, `EISVOGEL`, `PAPAGEI`, or `VAMPBAT`; big wings for
/// `DRAGON`, `FLIGHT_LIZARD`, or `FLIGHT_DEMON`; else generic wings.
fn wings(name: Option<&str>) -> [u32; 2] {
    let Some(name) = name else {
        return WINGS;
    };
    if SMALL_WING_NAMES.iter().any(|&part| name.contains(part)) {
        SMALL_WINGS
    } else if BIG_WING_NAMES.iter().any(|&part| name.contains(part)) {
        BIG_WINGS
    } else {
        WINGS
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

/// The types' names from `tables/type_names.ron`, by creature type id (`0x8EC328`, `0x68EB90`).
#[derive(Resource, Default)]
struct Names(HashMap<u32, String>);

/// Where a walking creature's clip was at the last frame, of its loop, and which clip node played.
#[derive(Component)]
pub(crate) struct Stepped(AnimationNodeIndex, f32);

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
    let mut names = Names::default();
    if let Some(type_names) = data
        .as_ref()
        .and_then(|data| data.0.tables.type_names().ok())
    {
        names.0 = type_names
            .iter()
            .map(|entry| (entry.kind, entry.name.clone()))
            .collect();
    }
    commands.insert_resource(names);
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
    (moments, printing, names): (Res<Moments>, Res<Printing>, Option<Res<Names>>),
    mut walkers: Query<
        (
            Entity,
            &Npc,
            (Option<&Walk>, Option<&crate::npcs::Steered>),
            &GlobalTransform,
            (&crate::ai::Mind, Has<crate::flight::Aloft>),
            (Option<&mut Stepped>, Option<&crate::crowd::InTheWay>),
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
    // Steps fire as the moving clip's own place passes its moments (docs/decisions/sound.md,
    // "Steps at their clip's own place").
    for (entity, npc, (walk, steered), at, (mind, aloft), (stepped, way)) in &mut walkers {
        let moving = match (walk, steered) {
            (Some(walk), _) => npc.walking(walk),
            (None, Some(steered)) => npc.steered(steered),
            (None, None) => None,
        };
        let Some((player, node, name, _)) = moving else {
            if stepped.is_some() {
                commands.entity(entity).remove::<Stepped>();
            }
            continue;
        };
        let at_moments = moments.of(name);
        if at_moments.is_empty() {
            if stepped.is_some() {
                commands.entity(entity).remove::<Stepped>();
            }
            continue;
        }
        let Ok((player, graph)) = players.get(player) else {
            if stepped.is_some() {
                commands.entity(entity).remove::<Stepped>();
            }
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
            if stepped.is_some() {
                commands.entity(entity).remove::<Stepped>();
            }
            continue;
        };
        if duration <= 0.0 {
            if stepped.is_some() {
                commands.entity(entity).remove::<Stepped>();
            }
            continue;
        }
        let now = (active.seek_time() / duration).rem_euclid(1.0);
        let last = match stepped {
            Some(mut stepped) if stepped.0 == node => {
                let last = stepped.1;
                stepped.1 = now;
                last
            }
            Some(mut stepped) => {
                *stepped = Stepped(node, now);
                continue;
            }
            None => {
                commands.entity(entity).insert(Stepped(node, now));
                continue;
            }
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
            // Its footprint, on the ground or a building's floor (`0x639080`, `0x426480`,
            // docs/re/drawing.md, "The footprints", #3066, #5854), but the Big Demon's, whose
            // steps leave fires.
            if lays_print(aloft, kind, &printing) {
                prints.write(crate::footprints::Step {
                    at: at.translation(),
                    facing: at.rotation() * Vec3::X,
                });
            }
            // No footstep at the lowest sound quality (`0x68EBBF`).
            let type_name = names
                .as_deref()
                .and_then(|names| names.0.get(&kind))
                .map(String::as_str);
            let Some(sound) = sound(kind, type_name, aloft)
                .filter(|_| !crate::settings::low_sound(settings.as_deref()))
            else {
                continue;
            };
            let base = if is_giant_spider(type_name) { 0.1 } else { 0.4 };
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

/// Whether a stepping creature of the type `kind` leaves a footprint on a ground or floor cell
/// (`0x639080`, `0x426480`, docs/re/drawing.md, "The footprints", #3066, #5854): not aloft, not a
/// Big Demon (whose steps leave fires), and of a type that lays them.
fn lays_print(aloft: bool, kind: u32, printing: &Printing) -> bool {
    !aloft && kind != BIG_DEMON && printing.0.contains(&kind)
}

/// The footsteps of the creatures other than the hero.
pub struct StepsPlugin;

impl Plugin for StepsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(
                Update,
                step.after(crate::frame::Step::Models)
                    .run_if(resource_exists::<Moments>)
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
        assert_eq!(
            sound(300, Some("TYPE_NPC_SOLDIER01"), false),
            Some(Sound::Ground(HUMAN, Ground::Hero))
        );
        assert_eq!(
            sound(53, Some("TYPE_NPC_BIG_DEMON"), false),
            Some(Sound::Ground(BIGGER, Ground::Only(1)))
        );
        assert_eq!(
            sound(54, Some("TYPE_NPC_FLIGHT_DEMON"), false),
            Some(Sound::Wings(BIG_WINGS))
        );
        assert_eq!(
            sound(551, Some("TYPE_NATURE_HORSE_01"), false),
            Some(Sound::Ground(HORSE, Ground::Horse))
        );
        assert_eq!(
            sound(214, Some("TYPE_NPC_DPIRATE01"), false),
            Some(Sound::Ground(METAL, Ground::Only(1)))
        );
        assert_eq!(
            sound(512, Some("TYPE_NATURE_WOLF"), false),
            Some(Sound::Ground(ANIMALS, Ground::Only(1)))
        );
        // Numeric LIGHT (103) and BIG (107) still match without a prefix-table name.
        assert_eq!(
            sound(33, Some("TYPE_NPC_UNLISTED"), false),
            Some(Sound::Ground(LIGHT, Ground::Only(4)))
        );
        assert_eq!(
            sound(37, Some("TYPE_NPC_UNLISTED"), false),
            Some(Sound::Ground(BIG, Ground::Big))
        );
        // Prefix-table match precedes numeric LIGHT/BIG and the TYPE_ cascade (ANDUCAR -> 104).
        assert_eq!(
            sound(999, Some("TYPE_NPC_ANDUCAR_GARDE"), false),
            Some(Sound::Ground(HUMAN, Ground::Hero))
        );
        assert_eq!(sound(1, Some("TYPE_NPC_SERAPHIM"), false), None);
        assert!(is_giant_spider(Some("TYPE_NPC_GIGANT_SPIDER_DEMON")));
        assert!(!is_giant_spider(Some("TYPE_NPC_MED_SPIDER")));
        assert_eq!(group(Ground::Horse, 0xC), 5);
        assert_eq!(group(Ground::Big, 0x5), 2);
    }

    #[test]
    fn a_flyer_flaps_its_wings_aloft_alone() {
        // Aloft, by its type's name from `tables/type_names.ron`; on the ground, none.
        assert_eq!(
            sound(513, Some("TYPE_NATURE_CROW"), true),
            Some(Sound::Wings(SMALL_WINGS))
        );
        assert_eq!(
            sound(514, Some("TYPE_NATURE_BAT"), true),
            Some(Sound::Wings(SMALL_WINGS))
        );
        assert_eq!(
            sound(594, Some("TYPE_NPC_VAMPBAT"), true),
            Some(Sound::Wings(SMALL_WINGS))
        );
        assert_eq!(
            sound(560, Some("TYPE_NATURE_CHICKEN"), true),
            Some(Sound::Wings(SMALL_WINGS))
        );
        assert_eq!(
            sound(35, Some("TYPE_NPC_FLIGHT_LIZARD"), true),
            Some(Sound::Wings(BIG_WINGS))
        );
        assert_eq!(
            sound(52, Some("TYPE_NPC_DRAGON_01"), true),
            Some(Sound::Wings(BIG_WINGS))
        );
        assert_eq!(
            sound(190, Some("TYPE_NPC_GIANT_FLY"), true),
            Some(Sound::Wings(WINGS))
        );
        assert_eq!(
            sound(54, Some("TYPE_NPC_FLIGHT_DEMON"), true),
            Some(Sound::Wings(BIG_WINGS))
        );
        assert_eq!(sound(190, Some("TYPE_NPC_GIANT_FLY"), false), None);
        assert_eq!(sound(513, Some("TYPE_NATURE_CROW"), false), None);
        assert_eq!(sound(514, Some("TYPE_NATURE_BAT"), false), None);
        assert_eq!(sound(594, Some("TYPE_NPC_VAMPBAT"), false), None);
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

    #[test]
    fn a_grounded_printing_creature_lays_prints_without_a_floor_exclusion() {
        let mut printing = Printing::default();
        printing.0.insert(76);
        printing.0.insert(BIG_DEMON);
        assert!(lays_print(false, 76, &printing));
        assert!(!lays_print(true, 76, &printing));
        assert!(!lays_print(false, BIG_DEMON, &printing));
        assert!(!lays_print(false, 99, &printing));
    }

    #[test]
    fn stepped_clears_on_stop_and_resets_on_clip_switch() {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<AnimationGraph>()
        .init_asset::<AnimationClip>()
        .insert_resource(Heights::default())
        .insert_resource(sfx::Sfx::new(&opensacred_data::sound::Sound {
            samples: Vec::new(),
            profiles: Vec::new(),
            music: Vec::new(),
            names: Vec::new(),
        }))
        .add_message::<sfx::Play>()
        .add_message::<crate::fx::SmallFire>()
        .add_message::<crate::footprints::Step>();

        let mut clip = AnimationClip::default();
        clip.set_duration(1.0);
        let clip_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(clip);
        let mut graph = AnimationGraph::new();
        let walk_node = graph.add_clip(clip_handle.clone(), 1.0, graph.root);
        let run_node = graph.add_clip(clip_handle, 1.0, graph.root);
        let graph_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);

        let mut moments = Moments::default();
        moments.0.insert("WALK".into(), vec![0.4, 0.9]);
        moments.0.insert("RUN".into(), vec![0.9]);
        app.world_mut().insert_resource(moments);
        let mut printing = Printing::default();
        printing.0.insert(76);
        app.world_mut().insert_resource(printing);

        let mut player = AnimationPlayer::default();
        player.play(walk_node).seek_to(0.8);
        let player_entity = app
            .world_mut()
            .spawn((player, AnimationGraphHandle(graph_handle.clone())))
            .id();
        let foot = app
            .world_mut()
            .spawn((
                Name::new("Bip01 R Foot"),
                GlobalTransform::from_translation(Vec3::new(10.0, 0.0, 0.0)),
            ))
            .id();
        let mind =
            crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 1));
        let walker = app
            .world_mut()
            .spawn((
                Npc::moving_by(
                    player_entity,
                    graph_handle,
                    (walk_node, "WALK"),
                    (run_node, "RUN"),
                ),
                crate::npcs::Steered(Some(false)),
                GlobalTransform::default(),
                mind,
            ))
            .add_child(foot)
            .id();

        let run_step = |app: &mut App| -> usize {
            app.world_mut().run_system_cached(step).unwrap();
            app.world_mut()
                .resource_mut::<Messages<crate::footprints::Step>>()
                .drain()
                .count()
        };

        // Frame 1 at 0.8 records Stepped without firing.
        assert_eq!(run_step(&mut app), 0);
        assert!(app.world().get::<Stepped>(walker).is_some());

        // Stop moving: Stepped is removed.
        app.world_mut()
            .get_mut::<crate::npcs::Steered>(walker)
            .unwrap()
            .0 = None;
        assert_eq!(run_step(&mut app), 0);
        assert!(app.world().get::<Stepped>(walker).is_none());

        // Restart walk at 0.05: must not falsely wrap from stale 0.8 across moment 0.9.
        app.world_mut()
            .get_mut::<crate::npcs::Steered>(walker)
            .unwrap()
            .0 = Some(false);
        app.world_mut()
            .get_mut::<AnimationPlayer>(player_entity)
            .unwrap()
            .animation_mut(walk_node)
            .unwrap()
            .seek_to(0.05);
        assert_eq!(run_step(&mut app), 0);

        // Advance walk 0.05 -> 0.8 passes moment 0.4 and fires 1 step.
        app.world_mut()
            .get_mut::<AnimationPlayer>(player_entity)
            .unwrap()
            .animation_mut(walk_node)
            .unwrap()
            .seek_to(0.8);
        assert_eq!(run_step(&mut app), 1);

        // Switch directly from walk (0.8) to run (0.05) without stopping: no false wrap across 0.9.
        app.world_mut()
            .get_mut::<crate::npcs::Steered>(walker)
            .unwrap()
            .0 = Some(true);
        app.world_mut()
            .get_mut::<AnimationPlayer>(player_entity)
            .unwrap()
            .play(run_node)
            .seek_to(0.05);
        assert_eq!(run_step(&mut app), 0);

        // Advance run 0.05 -> 0.95 passes moment 0.9 and fires 1 step.
        app.world_mut()
            .get_mut::<AnimationPlayer>(player_entity)
            .unwrap()
            .animation_mut(run_node)
            .unwrap()
            .seek_to(0.95);
        assert_eq!(run_step(&mut app), 1);
    }
}
