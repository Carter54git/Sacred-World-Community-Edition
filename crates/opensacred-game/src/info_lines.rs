//! The info lines of the scripts' `InfoPlayer`s (#2499; docs/re/interface.md, "The info lines",
//! `cUI_TextLines`): each text a line of its own in the font 3, centred across the screen from
//! 170 pixels down, each later line under those before (`0x7237D0`). A line's age and alpha run
//! by the real clock, on through a pause (`0x723550`): for its first π/3 s it glows, its glyphs
//! drawn again 64 times about it in a crimson of `sin(3·age)` added to the frame; from π/6 s it
//! shows plain in `ARGBInfoText`'s colour of the balance, its alpha 1; past `CHAT_DELAY`, 8 s, it
//! fades over a second and goes (`0x723020`). The lines hide while the world map, the saves'
//! window, the options or the hero export show, their clocks running on.

use std::f32::consts::{FRAC_PI_3, FRAC_PI_6};

use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
    ShaderType,
};
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial, UiMaterialKey};

use crate::frame::Playing;
use crate::game::AppState;

const SHADER: &str = "embedded://opensacred_game/info_glow.wesl";

/// How far down the screen the first line's top lies, in the original's pixels (`0x723020`: its
/// rectangle at 170 of the 1024 × 768 screen, 32 high).
const TOP: f32 = 170.0;
/// Maximum pixel width of one info line before wrapping into separate entries (`0x7237D0`).
const MAX_WIDTH: f32 = crate::bar::SCREEN.x;
/// How long a line holds before it fades, in seconds: fixed at 8 s rather than reading `CHAT_DELAY`
/// from `Settings.cfg` (`0x81C1B0`, `0x9E4D30`; docs/decisions/interface.md, "Info lines held for
/// 8 seconds").
const HOLDS: f32 = 8.0;
/// The glow's colour at its height, of 255 (`0x8971C4`, `0x890F18`, `0x890DC8`), and how far
/// about the glyphs its copies reach, in pixels (`0x7232E7`–`0x723535`).
const GLOW: [f32; 3] = [212.0, 30.0, 60.0];
const GLOW_REACH: f32 = 7.0;
/// `ARGBInfoText`'s colour where the balance lacks it: orange (`0xFFFF8000`, docs/02 §6.3).
const ORANGE: u32 = 0xFFFF_8000;

/// The glow's share of its colour at a line's age `age` in seconds: `sin(3·age)` for its first
/// π/3 s, after which it is gone.
fn glow_share(age: f32) -> Option<f32> {
    (age < FRAC_PI_3).then(|| (3.0 * age).sin().max(0.0))
}

/// Whether a line of the age `age` shows plain: past π/6 s, the glow's height.
fn plain(age: f32) -> bool {
    age > FRAC_PI_6
}

/// What the glow's shader takes: its colour, of the frame's values, and the picture's texels a
/// pixel.
#[derive(ShaderType, Debug, Clone, Copy, Default)]
struct GlowUniform {
    colour: Vec4,
    scale: Vec4,
}

/// The glow of a line: its glyphs' coverage drawn again at ±1, 3, 5 and 7 pixels on both axes,
/// 64 times, added onto the screen.
#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub(crate) struct Glow {
    #[uniform(0)]
    glow: GlowUniform,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
}

impl UiMaterial for Glow {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, _key: UiMaterialKey<Self>) {
        // The light added, the screen's alpha kept.
        let target = descriptor
            .fragment
            .as_mut()
            .and_then(|fragment| fragment.targets.first_mut())
            .and_then(Option::as_mut);
        if let Some(target) = target {
            target.blend = Some(BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::Zero,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
            });
        }
    }
}

/// The lines' column across the screen.
#[derive(Component)]
struct Lines;

/// A line: its age and its alpha in seconds of the real clock, its colour, its plain text's node,
/// and its glow's node and material.
#[derive(Component)]
struct Line {
    age: f32,
    alpha: f32,
    colour: Color,
    plain: Entity,
    glow: Entity,
    material: Handle<Glow>,
}

/// The texts that the scripts' `InfoPlayer`s show, to be laid out as lines (`talk::notices`).
#[derive(Resource, Default)]
pub(crate) struct Shown(pub Vec<String>);

/// Lays each text shown out as lines of their own under those that show, one a line of its text.
fn add(
    mut commands: Commands,
    mut shown: ResMut<Shown>,
    data: Option<Res<crate::game::Data>>,
    (mut images, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<Glow>>),
    (ui_scale, windows): (Res<UiScale>, Query<&Window>),
    columns: Query<Entity, With<Lines>>,
    mut font: Local<Option<Vec<u8>>>,
) {
    if shown.0.is_empty() {
        return;
    }
    let texts = std::mem::take(&mut shown.0);
    if font.is_none() {
        *font = crate::files::read(crate::files::path(crate::game::FONT)).ok();
    }
    let Some(font) = font.as_deref() else {
        warn!("info lines: no font {}", crate::game::FONT);
        return;
    };
    let scale = ui_scale.0 * windows.single().map_or(1.0, Window::scale_factor);
    let colour = data
        .as_deref()
        .and_then(|data| data.0.tables.balance().ok())
        .and_then(|balance| balance.i32("ARGBInfoText"))
        .map_or(ORANGE, |argb| u32::from_ne_bytes(argb.to_ne_bytes()));
    let colour = crate::tooltip::argb(colour);
    let column = columns.iter().next().unwrap_or_else(|| {
        commands
            .spawn((
                Lines,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(TOP),
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                GlobalZIndex(2),
                DespawnOnExit(AppState::InGame),
            ))
            .id()
    });
    for text in texts
        .iter()
        .flat_map(|text| crate::place_names::wrap_lines(font, text, MAX_WIDTH))
    {
        let Some((size, image)) = crate::place_names::line(font, &text, scale) else {
            continue;
        };
        info!("info lines: {text}");
        let image = images.add(image);
        let material = materials.add(Glow {
            glow: GlowUniform {
                colour: Vec4::ZERO,
                scale: Vec4::splat(scale),
            },
            picture: image.clone(),
        });
        spawn_line(&mut commands, column, size, (image, material), colour);
    }
}

/// Spawns one info line under `column`: the plain text before the additive glow so the 64 glow
/// copies add over the orange glyphs between π/6 and π/3 s (`0x723020`).
fn spawn_line(
    commands: &mut Commands,
    column: Entity,
    size: Vec2,
    (image, material): (Handle<Image>, Handle<Glow>),
    colour: Color,
) -> Entity {
    let line = commands
        .spawn((
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(column),
        ))
        .id();
    let plain = commands
        .spawn((
            ImageNode::new(image).with_color(colour.with_alpha(1.0)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(line),
        ))
        .id();
    let glow = commands
        .spawn((
            MaterialNode(material.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-GLOW_REACH),
                top: Val::Px(-GLOW_REACH),
                width: Val::Px(size.x + 2.0 * GLOW_REACH),
                height: Val::Px(size.y + 2.0 * GLOW_REACH),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(line),
        ))
        .id();
    commands.entity(line).insert(Line {
        age: 0.0,
        alpha: 1.0,
        colour,
        plain,
        glow,
        material,
    });
    line
}

/// Runs each line on by the real clock (`0x723550`): its glow's colour by its age, its plain text
/// from π/6 s, its alpha falling after [`HOLDS`] s, and it goes at 0; the lines hide while the
/// world map (`+0x94`), the saves' window (`+0xAC`), the options (`+0xBC`) or the hero export
/// (`+0xD0`, `pause::Exporting::Shown`) show (`0x723020`, `0x758ED0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources one by one"
)]
fn run(
    mut commands: Commands,
    real: Res<Time<Real>>,
    mut lines: Query<(Entity, &mut Line)>,
    mut columns: Query<&mut Visibility, (With<Lines>, Without<ImageNode>)>,
    mut nodes: Query<(&mut Visibility, Option<&mut ImageNode>), Without<Lines>>,
    mut materials: ResMut<Assets<Glow>>,
    (map, listing, draft, exporting): (
        Option<Res<crate::world_map::Map>>,
        Option<Res<crate::saves_window::Listing>>,
        Option<Res<crate::options::Draft>>,
        Option<Res<State<crate::pause::Exporting>>>,
    ),
) {
    let dt = real.delta_secs();
    let hidden = map.is_some_and(|map| map.shown)
        || listing.is_some()
        || draft.is_some()
        || exporting.is_some_and(|state| *state.get() == crate::pause::Exporting::Shown);
    for mut visibility in &mut columns {
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for (entity, mut line) in &mut lines {
        line.age += dt;
        if line.age > HOLDS {
            line.alpha -= dt;
        }
        if line.alpha <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let share = glow_share(line.age);
        if let Ok((mut visibility, _)) = nodes.get_mut(line.glow) {
            visibility.set_if_neq(if share.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        if let Some(share) = share
            && let Some(mut glow) = materials.get_mut(&line.material)
        {
            let [r, g, b] = GLOW.map(|c| (c * share).floor() / 255.0);
            glow.glow.colour = Vec4::new(r, g, b, 1.0);
        }
        if let Ok((mut visibility, image)) = nodes.get_mut(line.plain) {
            visibility.set_if_neq(if plain(line.age) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if let Some(mut image) = image {
                let colour = line.colour.with_alpha(line.alpha.clamp(0.0, 1.0));
                if image.color != colour {
                    image.color = colour;
                }
            }
        }
    }
}

/// The info lines.
pub struct InfoLinesPlugin;

impl Plugin for InfoLinesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "info_glow.wesl");
        app.add_plugins(crate::ui_layers::NativeMaterialPlugin::<Glow>::default())
            .init_resource::<Shown>()
            .add_systems(OnExit(AppState::InGame), |mut shown: ResMut<Shown>| {
                shown.0.clear();
            })
            .add_systems(Update, (add, run).chain().in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_spawns_before_additive_glow() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Glow>>();
        let image = world.resource_mut::<Assets<Image>>().add(Image::default());
        let material = world.resource_mut::<Assets<Glow>>().add(Glow {
            glow: GlowUniform {
                colour: Vec4::ZERO,
                scale: Vec4::ONE,
            },
            picture: image.clone(),
        });
        let column = world.spawn((Lines, Visibility::Inherited)).id();
        let colour = crate::tooltip::argb(ORANGE);
        let line_entity = {
            let mut commands = world.commands();
            let id = spawn_line(
                &mut commands,
                column,
                Vec2::new(120.0, 25.0),
                (image, material),
                colour,
            );
            world.flush();
            id
        };
        let line = world.get::<Line>(line_entity).expect("Line component");
        let children = world.get::<Children>(line_entity).expect("Line children");
        let plain_pos = children
            .iter()
            .position(|child| child == line.plain)
            .expect("plain child");
        let glow_pos = children
            .iter()
            .position(|child| child == line.glow)
            .expect("glow child");
        assert!(
            plain_pos < glow_pos,
            "plain child ({plain_pos}) must spawn before additive glow ({glow_pos})"
        );
    }

    #[test]
    fn a_line_glows_then_shows_plain_and_holds() {
        // The glow rises to its height at π/6 s and is gone at π/3 s.
        assert_eq!(glow_share(0.0), Some(0.0));
        let top = glow_share(FRAC_PI_6).expect("it glows");
        assert!((top - 1.0).abs() < 1e-6);
        assert!(glow_share(FRAC_PI_3 + 0.01).is_none());
        // The plain line from the glow's height on.
        assert!(!plain(0.5) && plain(0.53));
        assert_eq!(HOLDS, 8.0);
    }

    #[test]
    fn the_lines_hide_under_the_world_map_the_saves_window_and_the_options() {
        // docs/re/interface.md, "The info lines (`cUI_TextLines`)": hidden while the world map,
        // the saves' or the options' window shows.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Assets<Glow>>();
        let column = world.spawn((Lines, Visibility::Inherited)).id();
        let hidden = |world: &mut World| {
            world.run_system_once(run).unwrap();
            world.get::<Visibility>(column) == Some(&Visibility::Hidden)
        };
        assert!(!hidden(&mut world));
        world.insert_resource(crate::saves_window::Listing::empty());
        assert!(hidden(&mut world));
        world.remove_resource::<crate::saves_window::Listing>();
        assert!(!hidden(&mut world));
        world.insert_resource(crate::options::Draft::of(
            crate::settings::Settings::default(),
        ));
        assert!(hidden(&mut world));
        world.remove_resource::<crate::options::Draft>();
        assert!(!hidden(&mut world));
    }

    #[test]
    fn info_lines_hide_under_export_window_while_their_clocks_keep_running() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_sub_state::<crate::pause::Play>()
            .add_sub_state::<crate::pause::Exporting>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Glow>>()
            .add_systems(Update, run);
        let image = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default());
        let material = app.world_mut().resource_mut::<Assets<Glow>>().add(Glow {
            glow: GlowUniform {
                colour: Vec4::ZERO,
                scale: Vec4::ONE,
            },
            picture: image.clone(),
        });
        let column = app.world_mut().spawn((Lines, Visibility::Inherited)).id();
        let line_entity = {
            let mut commands = app.world_mut().commands();
            let id = spawn_line(
                &mut commands,
                column,
                Vec2::new(100.0, 25.0),
                (image, material),
                crate::tooltip::argb(ORANGE),
            );
            app.world_mut().flush();
            id
        };

        // Enter Export hero window: column hides while the line's age keeps advancing.
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::ZERO,
        ));
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Exporting>>()
            .set(crate::pause::Exporting::Shown);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(0.5),
        ));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(column),
            Some(&Visibility::Hidden)
        );
        let age = app.world().get::<Line>(line_entity).unwrap().age;
        assert!((age - 0.5).abs() < 1e-4, "expected age ~0.5, got {age}");

        // Leave Export hero window: column becomes visible again.
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Running);
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(column),
            Some(&Visibility::Inherited)
        );
    }

    #[test]
    fn wrap_splits_info_lines_strictly_at_1024_pixels() {
        // 10 px per character, 6 px per space: 100 chars = 1000 px (< 1024), adding a 3-char word
        // pushes width to 1000 + 6 + 30 = 1036 px (>= 1024), wrapping into a second entry.
        let text = format!("{} abc def", "a".repeat(100));
        let wrapped = crate::place_names::wrap_with(&text, MAX_WIDTH, 6.0, |w| {
            f32::from(u16::try_from(w.len()).unwrap()) * 10.0
        });
        assert_eq!(wrapped, ["a".repeat(100), "abc def".to_owned()]);
        // A single word wider than 1,024 px takes its own line without splitting mid-word.
        let wide = format!("{} tail", "w".repeat(110));
        let wrapped_wide = crate::place_names::wrap_with(&wide, MAX_WIDTH, 6.0, |w| {
            f32::from(u16::try_from(w.len()).unwrap()) * 10.0
        });
        assert_eq!(wrapped_wide, ["w".repeat(110), "tail".to_owned()]);
    }
}
