//! The icons over the creatures of a dialogue or a trade (#1039, docs/re/netscript.md,
//! "Dialogues"): a creature whose dialogue a script stamped, or a trader, shows over its head the
//! icon that its dialogue's entry or its trade gives (`0x499E90`, `opensacred_rules::quests::icon`),
//! as `cCreature_render` draws it (`0x599F9B`, `0x4090D0`): a square of the icon's image facing
//! the camera above the head's bone, in the tint that `0x4090D0` gives its vertices by the icon,
//! and the same image added over it in a grey that pulses (seen 2026-11-09, #2364: the "?!" of
//! the Underworld's start yellow, its pixels (255, 255, 16) to (255, 255, 221) as the pulse adds
//! its grey to the yellow's blue).
//!
//! While Alt is held (`labels::held`), a townsperson, guard, juggler, stander, or farm animal
//! (`Creature.pak` class != 6 with `BEHAVIOURS_BITS`) that shows no such icon shows its doing's
//! (`opensacred_rules::minds::activity_icon`, `cCreature_render` at `0x599F4D`), drawn alike.

use std::collections::HashMap;
use std::path::Path;

use bevy::math::Affine3A;
use bevy::prelude::*;
use opensacred_rules::quests;

use crate::blended::{self, Layer, Sorted};
use crate::fixed_step::LoadTracked as _;
use crate::frame::Step;
use crate::game::AppState;
use crate::npcs::{Npcs, Talk, Trades};
use crate::{hud, iso};

/// The square, in the models' units, over the head's bone: from −10 to 10 across the screen and
/// from 20 to 40 up it (`0x4090D0`).
const SIDE: f32 = 20.0;
const RAISED: f32 = 30.0;
const HEAD_HEIGHT: f32 = 110.0;
/// The pulse's grey, `(sin(t · 0.005) + 1) · 127` of 255 at `t` milliseconds and 100 more for
/// each of the creature's ids (`0x4097B4`, `0x409B38`), its period 1.26 s.
const PULSE_RATE: f32 = 0.005;
const PULSE_PHASE: f32 = 100.0;
/// The pulse's greys, as many shared materials of each image, the last 254 of 255.
const PULSE_STEPS: u8 = 32;

/// The dialogues' and the trades' icons, their images and their tints (`0x4090D0`): 0 to 5 and
/// the trades' yellow, 10 to 15 a dark grey.
const DIALOGUES: [(i32, &str, u32); 12] = [
    (0, "npc_dialog_01", YELLOW),
    (1, "npc_dialog_02", YELLOW),
    (4, "npc_dialog_05", YELLOW),
    (5, "npc_dialog_07", YELLOW),
    (10, "npc_dialog_01", DARK),
    (11, "npc_dialog_02", DARK),
    (14, "npc_dialog_05", DARK),
    (15, "npc_dialog_07", DARK),
    (0x20, "npc_dialog_smith", YELLOW),
    (0x21, "npc_dialog_trader", YELLOW),
    (0x22, "npc_dialog_combo", YELLOW),
    (0x23, "npc_dialog_trader", YELLOW),
];
const YELLOW: u32 = 0xFFFF_FF00;
const DARK: u32 = 0xFF3F_3F3F;
/// The tint of the townsfolk's and the hurts' icons, and of any other's.
const WHITE: u32 = 0xFFFF_FFFF;
const RED: u32 = 0xFFFF_0000;
/// The townsfolk's icons from `0x40` and from `0x80`, untinted.
const TOWNSFOLK: [&str; 27] = [
    "sim_talk",
    "sim_talk_romance",
    "sim_talk_music",
    "sim_talk_weather",
    "sim_talk_politics",
    "sim_talk_money",
    "sim_talk_war",
    "sim_talk_gamble",
    "sim_listen",
    "sim_fight",
    "sim_guard",
    "sim_quest",
    "sim_sleep",
    "sim_panic",
    "sim_door_where",
    "sim_door_panic",
    "sim_walk",
    "sim_nervous",
    "sim_romance",
    "sim_animal_where",
    "sim_visit",
    "sim_going_home",
    "sim_bbq",
    "sim_door_locked",
    "sim_door_wrong",
    "sim_farm",
    "sim_follow",
];
const HURTS: [&str; 4] = ["sim_physical", "sim_fire", "sim_magic", "sim_poison"];
/// The icons that show nothing.
const NONE: [i32; 3] = [8, 13, 126];
/// The image of any other icon, which `0x4090D0` tints red.
const OTHER: &str = "npc_dialog_02";

/// The image of the icon `icon` and its square's tint, as ARGB (`0x4090D0`'s switch): the
/// dialogues' and the trades' by [`DIALOGUES`], the townsfolk's and the hurts' white, any other
/// the second dialogues' image in red; none for 8, 13 and 126.
fn look(icon: i32) -> Option<(&'static str, u32)> {
    if NONE.contains(&icon) {
        return None;
    }
    if let Some(&(_, name, tint)) = DIALOGUES.iter().find(|(value, ..)| *value == icon) {
        return Some((name, tint));
    }
    let from = |first: i32, names: &[&'static str]| {
        usize::try_from(icon - first)
            .ok()
            .and_then(|index| names.get(index).copied())
    };
    Some(
        from(0x40, &TOWNSFOLK)
            .or_else(|| from(0x80, &HURTS))
            .map_or((OTHER, RED), |name| (name, WHITE)),
    )
}

/// The icons' textures by their names, found among the assets; none where they are missing.
#[derive(Resource, Default)]
pub struct Files(HashMap<&'static str, String>);

impl Files {
    /// The textures of `assets` of every icon's image.
    pub fn find(assets: &Path) -> Self {
        let mut names: Vec<&'static str> = DIALOGUES
            .iter()
            .map(|&(_, name, _)| name)
            .chain(TOWNSFOLK)
            .chain(HURTS)
            .collect();
        names.sort_unstable();
        names.dedup();
        let found = hud::find_textures(assets, &names);
        Self(
            names
                .into_iter()
                .zip(found)
                .filter_map(|(name, file)| Some((name, file?)))
                .collect(),
        )
    }
}

/// The icon a creature of the dialogue `talk`, the trades `trades` and whether it is `stabled`
/// shows, none without any (`cCreature_render`'s test of `+0x14` bit `0x80000`, which the
/// dialogues', the trades' and the stables' `0x63` records set and `DelDlg` clears): its talk the
/// trader's stamp where `stabled` or the tag `0x64` made it a trader, its entry's icon where the
/// table holds its dialogue.
fn icon_of(
    talk: Option<&Talk>,
    trades: Option<&Trades>,
    stabled: bool,
    npcs: Option<&Npcs>,
) -> Option<i32> {
    let trades = trades.map_or(0, |trades| trades.0);
    if talk.is_none() && trades == 0 && !stabled {
        return None;
    }
    let stamp = if stabled || trades & quests::TRADER != 0 {
        quests::TRADER_TALK
    } else {
        0
    };
    let entry = talk.and_then(|talk| npcs?.icon(&talk.0));
    Some(quests::icon(stamp, trades, entry))
}

/// The square's mesh, one unit on a side.
#[derive(Resource)]
struct Square(Handle<Mesh>);

/// A square's look: the image's in its tint (ARGB), or the pulse's in one of its greys.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Face {
    Image(u32),
    Pulse(u8),
}

/// The squares' materials, shared by the icons: of each image's file, the image's in each tint,
/// among the objects, and the pulse's of each of its greys ([`PULSE_STEPS`]), which the pulse's
/// square takes in turn, among the glows, so that it is drawn over the image.
#[derive(Resource, Default)]
struct Looks(HashMap<(String, Face), Handle<Sorted>>);

impl Looks {
    /// The material of the image of `file` in its tint, or of its pulse's grey.
    fn of(
        &mut self,
        file: &str,
        face: Face,
        assets: &AssetServer,
        materials: &mut Assets<Sorted>,
    ) -> Handle<Sorted> {
        self.0
            .entry((file.to_owned(), face))
            .or_insert_with(|| {
                let (base_color, alpha_mode) = match face {
                    Face::Image(tint) => {
                        let [_, r, g, b] = tint.to_be_bytes();
                        (Color::srgb_u8(r, g, b), AlphaMode::Blend)
                    }
                    Face::Pulse(step) => {
                        let grey = f32::from(step) / f32::from(PULSE_STEPS - 1) * 254.0 / 255.0;
                        (Color::srgb(grey, grey, grey), AlphaMode::Add)
                    }
                };
                materials.add(blended::sorted(
                    StandardMaterial {
                        base_color,
                        base_color_texture: Some(assets.load_tracked(file.to_owned())),
                        unlit: true,
                        cull_mode: None,
                        alpha_mode,
                        ..default()
                    },
                    if matches!(face, Face::Pulse(_)) {
                        Layer::Glows
                    } else {
                        Layer::Objects
                    },
                ))
            })
            .clone()
    }
}

/// A creature's icon while it shows: its value, its image's file, its two squares, the image and
/// the pulse, the pulse's grey, and the head's bone once found.
#[derive(Component)]
pub(crate) struct Icon {
    icon: i32,
    /// Whether it shows a doing while Alt is held, not a dialogue's or a trade's.
    doing: bool,
    file: String,
    squares: [Entity; 2],
    step: u8,
    head: Option<Entity>,
}

fn make_square(mut commands: Commands, meshes: Option<ResMut<Assets<Mesh>>>) {
    if let Some(mut meshes) = meshes {
        commands.insert_resource(Square(meshes.add(Rectangle::new(1.0, 1.0))));
    }
}

/// The pulse's grey at `milliseconds` of a creature of the phase `phase`, as a step of
/// [`PULSE_STEPS`].
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the step is rounded from 0 to the last"
)]
fn pulse_step(milliseconds: f32, phase: f32) -> u8 {
    let wave = (((milliseconds + phase) * PULSE_RATE).sin() + 1.0) / 2.0;
    (wave * f32::from(PULSE_STEPS - 1)).round() as u8
}

/// Gives each creature its icon as its dialogue, its entry's icon and its trades make it, and
/// takes away one that no longer shows.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    files: Option<Res<Files>>,
    square: Option<Res<Square>>,
    (npcs, keys): (Option<Res<Npcs>>, crate::controls::Keys),
    (assets, mut looks): (Res<AssetServer>, ResMut<Looks>),
    materials: Option<ResMut<Assets<Sorted>>>,
    creatures: Query<
        (
            Entity,
            Option<&Talk>,
            Option<&Trades>,
            Has<crate::stables::Stabled>,
            Option<&Icon>,
            Option<&crate::ai::Mind>,
        ),
        Or<(
            With<Talk>,
            With<Trades>,
            With<crate::stables::Stabled>,
            With<Icon>,
            With<crate::ai::Mind>,
        )>,
    >,
) {
    let (Some(files), Some(square), Some(mut materials)) = (files, square, materials) else {
        return;
    };
    let alt = crate::labels::held(&keys);
    for (creature, talk, trades, stabled, shown, mind) in &creatures {
        // A dialogue's, a trade's or a stabled horse's icon, else while Alt is held its doing's
        // (`0x599F4D`, `0x4626FC`).
        let talks = icon_of(talk, trades, stabled, npcs.as_deref());
        let doing = talks.is_none();
        let wanted = talks
            .or_else(|| {
                alt.then(|| mind.and_then(|mind| opensacred_rules::minds::activity_icon(mind)))
                    .flatten()
            })
            .and_then(|icon| Some((icon, look(icon)?)))
            .and_then(|(icon, (name, tint))| Some((icon, files.0.get(name)?, tint)));
        if shown.map(|shown| (shown.icon, shown.doing)) == wanted.map(|(icon, ..)| (icon, doing)) {
            continue;
        }
        if let Some(shown) = shown {
            for square in shown.squares {
                commands.entity(square).despawn();
            }
            commands.entity(creature).remove::<Icon>();
        }
        let Some((icon, file, tint)) = wanted else {
            continue;
        };
        debug!("icons: {creature} shows the icon {icon}, {file}");
        let image = looks.of(file, Face::Image(tint), &assets, &mut materials);
        let pulse = looks.of(file, Face::Pulse(0), &assets, &mut materials);
        let squares = [image, pulse].map(|material| {
            commands
                .spawn((
                    Mesh3d(square.0.clone()),
                    MeshMaterial3d(material),
                    Transform::default(),
                    Visibility::Hidden,
                    // Unlit by the night and the dark places, as the original's (#2364).
                    bevy::camera::visibility::RenderLayers::layer(iso::UNTINTED),
                    ChildOf(creature),
                ))
                .id()
        });
        commands.entity(creature).insert(Icon {
            icon,
            doing,
            file: file.clone(),
            squares,
            step: 0,
            head: None,
        });
    }
}

/// Stands each icon over its creature's head, facing the camera, and pulses it.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn place(
    time: Res<Time<Real>>,
    cameras: Query<&GlobalTransform, crate::iso::Eye>,
    mut icons: Query<(Entity, &mut Icon)>,
    children: Query<&Children>,
    names: Query<&Name>,
    places: Query<&GlobalTransform>,
    mut squares: Query<(&mut Transform, &mut Visibility, &mut MeshMaterial3d<Sorted>)>,
    (assets, mut looks): (Res<AssetServer>, ResMut<Looks>),
    materials: Option<ResMut<Assets<Sorted>>>,
) {
    let (Some(view), Some(mut materials)) = (cameras.iter().next(), materials) else {
        return;
    };
    let turned = view.rotation();
    let up = turned * Vec3::Y;
    let milliseconds = time.elapsed_secs_wrapped() * 1_000.0;
    for (creature, mut icon) in &mut icons {
        let Ok(at) = places.get(creature) else {
            continue;
        };
        if icon.head.is_none() {
            icon.head = children.iter_descendants(creature).find(|&e| {
                names
                    .get(e)
                    .is_ok_and(|name| name.as_str() == crate::making::HEAD)
            });
        }
        let head = icon
            .head
            .and_then(|head| places.get(head).ok())
            .map_or(at.translation() + Vec3::Y * HEAD_HEIGHT, |head| {
                head.translation()
            });
        let centre = head + up * RAISED * iso::MODEL_SCALE;
        let inverse = at.affine().inverse();
        let world = Affine3A::from_scale_rotation_translation(
            Vec3::splat(SIDE * iso::MODEL_SCALE),
            turned,
            centre,
        );
        let local = Transform::from_matrix(Mat4::from(inverse * world));
        for square in icon.squares {
            let Ok((mut transform, mut visibility, _)) = squares.get_mut(square) else {
                continue;
            };
            *transform = local;
            visibility.set_if_neq(Visibility::Inherited);
        }
        // The pulse takes the shared material of its grey, its phase its creature's own.
        let id = u16::try_from(creature.to_bits() % 10_000).unwrap_or(0);
        let step = pulse_step(milliseconds, f32::from(id) * PULSE_PHASE);
        if step != icon.step
            && let Ok((_, _, mut material)) = squares.get_mut(icon.squares[1])
        {
            material.0 = looks.of(&icon.file, Face::Pulse(step), &assets, &mut materials);
            icon.step = step;
        }
    }
}

/// The icons over the creatures.
pub struct IconsPlugin;

impl Plugin for IconsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .add_systems(Startup, make_square)
            .add_systems(
                Update,
                (show, place)
                    .chain()
                    .after(crate::npcs::Updated)
                    .in_set(Step::Npcs)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_takes_its_image_and_tint_by_the_originals_switch() {
        // The novice's "?!" yellow, a dimmed one dark grey, a smith's yellow, a townsperson's
        // and a hurt's white.
        assert_eq!(look(0), Some(("npc_dialog_01", YELLOW)));
        assert_eq!(look(11), Some(("npc_dialog_02", DARK)));
        assert_eq!(look(0x20), Some(("npc_dialog_smith", YELLOW)));
        assert_eq!(look(0x40), Some(("sim_talk", WHITE)));
        assert_eq!(look(0x5A), Some(("sim_follow", WHITE)));
        assert_eq!(look(0x83), Some(("sim_poison", WHITE)));
        // None for 8, 13 and 126; any other a red "!", the popups' images and −1 among them.
        assert_eq!(look(8), None);
        assert_eq!(look(126), None);
        assert_eq!(look(-1), Some((OTHER, RED)));
        assert_eq!(look(1043), Some((OTHER, RED)));
        assert_eq!(look(0x5B), Some((OTHER, RED)));
    }

    #[test]
    fn the_pulse_goes_through_its_greys_in_about_a_second_and_a_quarter() {
        assert_eq!(pulse_step(0.0, 0.0), 16);
        // A quarter of 2π / 0.005 ms later, at its brightest; three quarters, at its darkest.
        assert_eq!(pulse_step(314.159, 0.0), PULSE_STEPS - 1);
        assert_eq!(pulse_step(942.478, 0.0), 0);
        assert_eq!(pulse_step(0.0, 314.159), PULSE_STEPS - 1);
    }

    #[test]
    fn a_creature_shows_an_icon_by_its_dialogue_or_its_trades() {
        let talk = Talk("auftrag10".into());
        assert_eq!(icon_of(None, None, false, None), None);
        // A dialogue that the table does not hold shows its entry's default.
        assert_eq!(icon_of(Some(&talk), None, false, None), Some(0));
        assert_eq!(
            icon_of(None, Some(&Trades(quests::MERCHANT)), false, None),
            Some(0x21)
        );
        // The trader of the tag `0x64` and a stabled horse (`0x63`) show icon 4.
        assert_eq!(
            icon_of(Some(&talk), Some(&Trades(quests::TRADER)), false, None),
            Some(4)
        );
        assert_eq!(icon_of(None, None, true, None), Some(4));
    }

    #[test]
    fn step_npcs_peers_and_talk_listen_are_ordered_against_npc_despawns() {
        use std::collections::{HashMap, HashSet, VecDeque};

        use bevy::asset::AssetApp as _;
        use bevy::ecs::schedule::{NodeId, SystemKey};
        use bevy::state::app::AppExtStates as _;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
            crate::frame::FramePlugin,
            crate::npcs::NpcsPlugin,
            IconsPlugin,
            crate::lines::LinesPlugin,
            crate::sectors::SectorsPlugin,
            crate::backbreaker::BackbreakerPlugin,
            crate::flight::FlightPlugin,
            crate::spider_leaps::SpiderLeapsPlugin,
            crate::talk::TalkPlugin,
            crate::scripts::ScriptsPlugin,
        ))
        .init_state::<AppState>()
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<Sorted>();

        app.world_mut().schedule_scope(Update, |world, schedule| {
            schedule.initialize(world).unwrap();
            let find = |needle: &str| -> SystemKey {
                schedule
                    .systems()
                    .unwrap()
                    .find_map(|(key, system)| {
                        system.name().as_string().ends_with(needle).then_some(key)
                    })
                    .unwrap_or_else(|| panic!("no system ending with {needle}"))
            };
            assert!(
                schedule.get_build_settings().auto_insert_apply_deferred,
                "Update schedule must auto-insert ApplyDeferred barriers along ordering edges"
            );
            let graph = schedule.graph();
            // Ancestor sets of every node in the hierarchy graph, so `from` can follow outgoing
            // dependency edges of its containing sets (even across empty intermediate sets such as
            // `Step::Follow`) without falsely treating two peers in the same set as ordered.
            let mut parents: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
            for (parent, child) in graph.hierarchy().all_edges() {
                parents.entry(child).or_default().push(parent);
            }
            let ancestors = |start: NodeId| -> Vec<NodeId> {
                let mut out = Vec::new();
                let mut seen = HashSet::from([start]);
                let mut queue = VecDeque::from([start]);
                while let Some(node) = queue.pop_front() {
                    if let Some(ps) = parents.get(&node) {
                        for &p in ps {
                            if seen.insert(p) {
                                out.push(p);
                                queue.push_back(p);
                            }
                        }
                    }
                }
                out
            };
            let reaches = |from: SystemKey, target: SystemKey| -> bool {
                let mut seen = HashSet::new();
                let mut queue = VecDeque::new();
                for start in
                    std::iter::once(NodeId::System(from)).chain(ancestors(NodeId::System(from)))
                {
                    if seen.insert((start, false)) {
                        queue.push_back((start, false));
                    }
                }
                while let Some((node, crossed_dep)) = queue.pop_front() {
                    if crossed_dep && node == NodeId::System(target) {
                        return true;
                    }
                    for next in graph.dependency().neighbors(node) {
                        if seen.insert((next, true)) {
                            queue.push_back((next, true));
                        }
                    }
                    if crossed_dep {
                        match node {
                            NodeId::Set(_) => {
                                for child in graph.hierarchy().neighbors(node) {
                                    if seen.insert((child, true)) {
                                        queue.push_back((child, true));
                                    }
                                }
                            }
                            NodeId::System(_) => {
                                for anc in ancestors(node) {
                                    if seen.insert((anc, false)) {
                                        queue.push_back((anc, false));
                                    }
                                }
                            }
                        }
                    }
                }
                false
            };

            let script_records = find("::npcs::running::script_records");
            let region_changes = find("::npcs::added::region_changes");
            let morph = find("::npcs::morphing::morph");
            let carry_riders = find("::npcs::riders::carry_riders");
            let die = find("::npcs::dying::die");
            let stance = find("::npcs::walking::stance");
            let icons_show = find("::icons::show");
            let icons_place = find("::icons::place");
            let lines_show = find("::lines::show");
            let lines_lay_out = find("::lines::lay_out");
            let sectors_stream = find("::sectors::stream");
            let sectors_relink = find("::sectors::relink");
            let bb_carry = find("::backbreaker::carry");
            let bb_fling = find("::backbreaker::fling");
            let bb_put_away = find("::backbreaker::put_away");
            let flight_fly = find("::flight::fly");
            let spider_hop = find("::spider_leaps::hop");
            let talk_approach = find("::talk::approach");
            let talk_listen = find("::talk::listen");

            // Every Step::Npcs peer issuing commands on creatures must run after the NPC
            // despawners and remakers so ApplyDeferred flushes despawns before peer commands run.
            for despawner in [script_records, region_changes, morph, carry_riders] {
                for peer in [
                    icons_show,
                    lines_show,
                    sectors_relink,
                    bb_carry,
                    flight_fly,
                    spider_hop,
                ] {
                    assert!(
                        reaches(despawner, peer),
                        "expected ordering edge from {despawner:?} to {peer:?}"
                    );
                }
            }
            assert!(reaches(icons_show, icons_place));
            assert!(reaches(lines_show, lines_lay_out));
            assert!(reaches(die, flight_fly));
            assert!(reaches(flight_fly, stance));
            assert!(reaches(stance, bb_carry));
            assert!(reaches(bb_carry, bb_fling));
            assert!(reaches(bb_fling, bb_put_away));
            // `talk::listen` runs inside Step::HeroMove, after `approach` and before any sector or
            // script despawn can run.
            assert!(reaches(talk_approach, talk_listen));
            assert!(reaches(talk_listen, sectors_stream));
            assert!(reaches(talk_listen, script_records));
            // Sanity check: unordered peers after `npcs::Updated` are not reported as ordered.
            assert!(!reaches(icons_show, lines_show));
            assert!(!reaches(lines_show, icons_show));
        });
    }

    #[test]
    fn a_script_despawn_and_reicon_in_the_same_frame_does_not_panic() {
        use bevy::asset::AssetApp as _;
        use bevy::state::app::AppExtStates as _;
        use opensacred_data::netscript::{Body, Operand, Record, Value};

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
            crate::frame::FramePlugin,
            crate::npcs::NpcsPlugin,
            IconsPlugin,
            crate::lines::LinesPlugin,
            crate::backbreaker::BackbreakerPlugin,
            crate::flight::FlightPlugin,
            crate::spider_leaps::SpiderLeapsPlugin,
        ))
        .add_systems(
            Update,
            crate::sectors::relink
                .after(crate::npcs::Updated)
                .in_set(Step::Npcs),
        )
        .insert_state(AppState::InGame)
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<Sorted>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Gltf>()
        .init_asset::<bevy::gltf::GltfNode>()
        .init_asset::<AnimationClip>()
        .init_asset::<AnimationGraph>()
        .init_asset::<Font>()
        .init_asset::<bevy::world_serialization::WorldAsset>()
        .init_resource::<bevy::world_serialization::WorldInstanceSpawner>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<UiScale>()
        .init_resource::<crate::terrain::Heights>()
        .init_resource::<crate::buildings::Buildings>()
        .init_resource::<crate::crowd::Crowd>()
        .init_resource::<crate::crowd::Nearest>()
        .init_resource::<crate::daynight::Dungeons>()
        .init_resource::<crate::drops::Survival>()
        .init_resource::<crate::fight::Rules>()
        .init_resource::<crate::motions::Factors>()
        .init_resource::<crate::motions::Releases>()
        .init_resource::<crate::hero::GameSpeed>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<crate::fight::Experience>()
        .init_resource::<crate::scripts::WorldRecords>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .add_message::<crate::pickup::TakenForQuest>()
        .add_message::<crate::pickup::TakenPlaced>()
        .add_message::<crate::forge_elements::Signal>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::sfx::Gunfire>()
        .add_message::<crate::arrows::Loose>()
        .add_message::<crate::bolts::Fire>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::fight::DecidesAtRange>()
        .add_message::<crate::fight::Kill>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::events::Made>()
        .insert_resource(crate::sectors::Streamer::empty(std::sync::Arc::new(
            crate::sectors::Shared {
                assets: std::path::PathBuf::new(),
                world: opensacred_data::world::World {
                    sectors: Vec::new(),
                    sheets: Vec::new(),
                    atlases: Vec::new(),
                    assembled_from: Vec::new(),
                },
                sprites: opensacred_data::world::Sprites {
                    sprites: Vec::new(),
                },
                tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                shadows: None,
            },
        )))
        .insert_resource(Npcs::with_icons(&[("auftrag503", 13)]))
        .insert_resource(Files(HashMap::from([(
            "npc_dialog_02",
            "npc_dialog_02.png".to_owned(),
        )])));

        // Camera for `icons::place` and `lines::show` so both loops run.
        app.world_mut().spawn((
            Camera::default(),
            Camera3d::default(),
            GlobalTransform::default(),
        ));

        // Quest 503's `Dialog:ziel503` pattern: a soldier in Porto Draco holds dialogue
        // `"auftrag503"` with hidden icon 13 (no `Icon` yet), plus components that peer
        // `Step::Npcs` systems (`lines::show`, `sectors::relink`, `backbreaker::carry/fling`)
        // remove via deferred commands, while the same script batch deletes that soldier
        // (`DelNPC`) and changes `"auftrag503"`'s icon to 11 (visible).
        let soldier = app
            .world_mut()
            .spawn((
                crate::npcs::ScriptName("res:17105".into()),
                Talk("auftrag503".into()),
                Transform::default(),
                GlobalTransform::default(),
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (299, 7)),
            ))
            .id();
        let survivor = app
            .world_mut()
            .spawn((
                crate::npcs::ScriptName("res:17108".into()),
                Talk("auftrag503".into()),
                Transform::default(),
                GlobalTransform::default(),
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (288, 7)),
            ))
            .id();

        // Warm up one frame so `Startup` (`make_square`) has created `Square` and both creatures
        // have passed through `icons::show` with hidden icon 13 (neither has `Icon`).
        app.update();
        assert!(app.world().get::<Icon>(soldier).is_none());
        assert!(app.world().get::<Icon>(survivor).is_none());

        // Attach components that `lines::show`, `sectors::relink`, and `backbreaker` remove via
        // deferred commands in `Step::Npcs`, on the exact frame `DelNPC` despawns `soldier`.
        app.world_mut().entity_mut(soldier).insert((
            crate::sectors::Unlinked,
            crate::lines::Says::new("missing", Color::WHITE),
            crate::backbreaker::TakenUp::for_test(Entity::PLACEHOLDER),
            crate::backbreaker::Flung::new(opensacred_rules::arts::Flight::new([0.0, 0.0], 0.0)),
        ));
        app.world_mut()
            .entity_mut(survivor)
            .insert(crate::sectors::Unlinked);
        app.world_mut()
            .resource_mut::<crate::scripts::WorldRecords>()
            .0 = vec![
            Record {
                kind: 55,
                body: Body::Operands(vec![Operand {
                    tag: 0x01,
                    value: Value::Str("Res:17105".into()),
                }]),
            },
            Record {
                kind: 86,
                body: Body::Operands(vec![
                    Operand {
                        tag: 0x01,
                        value: Value::Str("auftrag503".into()),
                    },
                    Operand {
                        tag: 0x0B,
                        value: Value::I32(11),
                    },
                ]),
            },
        ];

        app.update();

        assert!(app.world().get_entity(soldier).is_err());
        assert_eq!(app.world().resource::<Npcs>().icon("auftrag503"), Some(11));
        assert!(
            app.world()
                .get::<crate::sectors::Unlinked>(survivor)
                .is_none(),
            "surviving creature is relinked in Step::Npcs"
        );
        let shown = app
            .world()
            .get::<Icon>(survivor)
            .expect("surviving speaker receives the updated icon in the same frame");
        assert_eq!(shown.icon, 11);
        let squares = app
            .world_mut()
            .query::<&MeshMaterial3d<Sorted>>()
            .iter(app.world())
            .count();
        assert_eq!(
            squares, 2,
            "no orphan icon squares spawned for despawned NPC"
        );
    }
}
