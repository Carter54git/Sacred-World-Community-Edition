//! The quick save's status notice (docs/decisions/saves.md, "Quick save status notice"): a
//! silent, non-interactive Sacred-styled panel in the window's top-left corner shown briefly after
//! a quick save succeeds, is refused, or fails ([`Kind`], [`Notice`], [`SaveNoticePlugin`]).
//!
//! The original draws the fullscreen `PAK\SAVEGAME.BMP` saving screen behind `cEngine::save`
//! (`0x619BF0`; docs/re/saves.md, "The file", "When it saves"), which OpenSacred omits
//! (docs/decisions/saves.md, "Saving splash screen omitted"). This panel uses the tooltip border
//! (`tooltip::add_border`) and `AntiquaSSK`, restarts in place on repeat presses, and hides while
//! a save screenshot capture (`save_picture::Taken::pending`) or a fullscreen window is active so
//! it never enters a save thumbnail.

use bevy::prelude::*;
use bevy::text::FontSize;

use crate::bar::UiImages;
use crate::fixed_step::LoadTracked as _;
use crate::frame::Playing;
use crate::game::{AppState, FONT};
use crate::own_texts;

/// Top-left inset of the notice panel in 768p interface pixels, leaving room for the tooltip
/// border's `(-13, -11)` top-left corner flourish inside the window edge.
const LEFT: f32 = 24.0;
const TOP: f32 = 22.0;
/// Inner padding of the panel around its single-line label, in interface pixels.
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 6.0;
/// Label font size in interface pixels (`AntiquaSSK`).
const FONT_SIZE: f32 = 18.0;
/// Stacking layer: above gameplay windows and dialogues (`4`), below options/saves (`15`),
/// cinema (`19`), Esc menu (`20`), busy dialogs (`21`), and debug tools.
const LAYER: i32 = 5;
/// Panel dark background opacity at full visibility.
const PANEL_ALPHA: f32 = 0.65;
/// Duration of the initial white-to-colour pulse on each trigger, in real seconds.
const FLASH_SECS: f32 = 0.15;
/// Full-opacity hold time before fading out, in real seconds.
const HOLD_SECS: f32 = 1.8;
/// Fade-out duration after [`HOLD_SECS`], in real seconds.
const FADE_SECS: f32 = 0.5;
/// Total lifetime of one notice before despawning, in real seconds.
const TOTAL_SECS: f32 = HOLD_SECS + FADE_SECS;
/// Label RGB channels in linear/sRGB framebuffer values (`hud`): pale gold (`0xFFFF80`) for
/// success and soft red for refusals and write failures.
const SAVED_RGB: [f32; 3] = [1.0, 1.0, 128.0 / 255.0];
const REFUSED_RGB: [f32; 3] = [1.0, 112.0 / 255.0, 112.0 / 255.0];

/// Outcome reported by the quick-save status notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Quick save finished writing `GAME00.sav`.
    Saved,
    /// Quick save was refused (an obstructing window is open or the hero is dead).
    Refused,
    /// Quick save failed while gathering or writing the save file.
    Failed,
}

impl Kind {
    /// Fluent message key in `text/en-US/saves.ftl` (`own_texts`).
    const fn text_key(self) -> &'static str {
        match self {
            Self::Saved => "save-notice-saved",
            Self::Refused => "save-notice-refused",
            Self::Failed => "save-notice-failed",
        }
    }

    /// Steady-state RGB channels of the label text in sRGB framebuffer values (`hud`).
    const fn rgb(self) -> [f32; 3] {
        match self {
            Self::Saved => SAVED_RGB,
            Self::Refused | Self::Failed => REFUSED_RGB,
        }
    }
}

/// Pending quick-save status notice queued for display on the next update (`saves`).
#[derive(Resource, Default, Debug)]
pub(crate) struct Notice {
    /// Latest status queued to show; overwrites any unshown earlier status.
    pending: Option<Kind>,
}

impl Notice {
    /// Queues `kind` to be shown (or restarted) in the top-left status notice.
    pub(crate) fn show(&mut self, kind: Kind) {
        self.pending = Some(kind);
    }

    /// Queued status waiting to be displayed, for tests.
    #[cfg(test)]
    pub(crate) fn pending(&self) -> Option<Kind> {
        self.pending
    }
}

/// Queues `kind` in `world`'s [`Notice`] resource when present.
pub(crate) fn show_in(world: &mut World, kind: Kind) {
    if let Some(mut notice) = world.get_resource_mut::<Notice>() {
        notice.show(kind);
    }
}

/// Outer container anchored to the window's top-left corner and hidden by cinema mode.
#[derive(Component)]
struct Root;

/// Active status notice panel, tracking its outer root, status kind, real-time age, and text node.
#[derive(Component)]
struct Active {
    /// Outer [`Root`] entity to despawn when the notice expires.
    root: Entity,
    /// Status kind currently displayed.
    kind: Kind,
    /// Elapsed real seconds since the latest trigger.
    age: f32,
    /// Child `Text` entity displaying the status string.
    label: Entity,
}

/// Opacity multiplier in `0.0..=1.0` for a notice at `age` real seconds.
fn opacity(age: f32) -> f32 {
    if age <= HOLD_SECS {
        1.0
    } else {
        (1.0 - (age - HOLD_SECS) / FADE_SECS).clamp(0.0, 1.0)
    }
}

/// Panel background colour at opacity multiplier `alpha` in sRGB framebuffer values (`hud`).
fn panel_colour(alpha: f32) -> Color {
    Color::linear_rgba(0.0, 0.0, 0.0, PANEL_ALPHA * alpha.clamp(0.0, 1.0))
}

/// Label text colour for `kind` at `age` real seconds: briefly pulses from white into `kind`'s
/// colour over [`FLASH_SECS`], then fades with [`opacity`].
fn text_colour(kind: Kind, age: f32) -> Color {
    let settle = (age / FLASH_SECS).clamp(0.0, 1.0);
    let [r, g, b] = kind.rgb().map(|c| 1.0 + (c - 1.0) * settle);
    Color::linear_rgba(r, g, b, opacity(age))
}

/// Spawns, restarts, fades, hides, and despawns the top-left quick-save status notice.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its UI queries and optional overlay resources together"
)]
fn update(
    mut commands: Commands,
    (real, mut notice): (Res<Time<Real>>, ResMut<Notice>),
    (images, assets): (Option<Res<UiImages>>, Res<AssetServer>),
    mut panels: Query<(
        &mut Active,
        &mut Visibility,
        &mut BackgroundColor,
        Option<&Children>,
    )>,
    mut borders: Query<&mut ImageNode>,
    mut labels: Query<(&mut Text, &mut TextColor)>,
    (taken, map, listing, draft, exporting): (
        Option<Res<crate::save_picture::Taken>>,
        Option<Res<crate::world_map::Map>>,
        Option<Res<crate::saves_window::Listing>>,
        Option<Res<crate::options::Draft>>,
        Option<Res<State<crate::pause::Exporting>>>,
    ),
) {
    let hidden = taken.is_some_and(|taken| taken.pending())
        || map.is_some_and(|map| map.shown)
        || listing.is_some()
        || draft.is_some()
        || exporting.is_some_and(|state| *state.get() == crate::pause::Exporting::Shown);
    let desired_visibility = if hidden {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    let incoming = notice.pending.take();

    if let Some((mut active, mut visibility, mut background, children)) = panels.iter_mut().next() {
        if let Some(kind) = incoming {
            active.kind = kind;
            active.age = 0.0;
            if let Ok((mut text, _)) = labels.get_mut(active.label) {
                let wanted = own_texts::text(kind.text_key());
                if text.0 != wanted {
                    text.0 = wanted.to_owned();
                }
            }
        } else {
            active.age += real.delta_secs();
        }
        if active.age >= TOTAL_SECS {
            commands.entity(active.root).despawn();
            return;
        }
        visibility.set_if_neq(desired_visibility);
        let alpha = opacity(active.age);
        let panel_bg = panel_colour(alpha);
        if background.0 != panel_bg {
            background.0 = panel_bg;
        }
        let border_tint = Color::WHITE.with_alpha(alpha);
        if let Some(children) = children {
            for child in children.iter() {
                if let Ok(mut border) = borders.get_mut(child)
                    && border.color != border_tint
                {
                    border.color = border_tint;
                }
            }
        }
        if let Ok((_, mut colour)) = labels.get_mut(active.label) {
            let wanted = text_colour(active.kind, active.age);
            if colour.0 != wanted {
                colour.0 = wanted;
            }
        }
        return;
    }

    let Some(kind) = incoming else {
        return;
    };
    let font: Handle<Font> = assets.load_tracked(FONT);
    let root = commands
        .spawn((
            Root,
            crate::cinema::Interface,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(LEFT),
                top: Val::Px(TOP),
                ..default()
            },
            GlobalZIndex(LAYER),
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let panel = commands
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(PAD_X), Val::Px(PAD_Y)),
                ..default()
            },
            BackgroundColor(panel_colour(1.0)),
            desired_visibility,
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    if let Some(images) = images.as_deref() {
        crate::tooltip::add_border(&mut commands, (images, &assets), panel);
    }
    let label = commands
        .spawn((
            Text::new(own_texts::text(kind.text_key())),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(FONT_SIZE),
                ..default()
            },
            TextLayout::no_wrap(),
            TextColor(text_colour(kind, 0.0)),
            Pickable::IGNORE,
            ChildOf(panel),
        ))
        .id();
    commands.entity(panel).insert(Active {
        root,
        kind,
        age: 0.0,
        label,
    });
}

/// Clears any unshown notice when leaving `InGame` so it does not carry into the next game.
fn clear(mut notice: ResMut<Notice>) {
    notice.pending = None;
}

/// The quick-save status notice.
pub struct SaveNoticePlugin;

impl Plugin for SaveNoticePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Notice>()
            .add_systems(OnExit(AppState::InGame), clear)
            .add_systems(
                Update,
                update.after(crate::saves::QuickSave).in_set(Playing),
            );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_state::<AppState>()
        .add_sub_state::<crate::pause::Play>()
        .add_sub_state::<crate::pause::Exporting>()
        .add_plugins(SaveNoticePlugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::ZERO,
        ));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app
    }

    fn advance(app: &mut App, secs: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f32(secs),
        ));
        app.update();
    }

    #[test]
    fn notice_holds_fades_and_despawns_on_real_time() {
        let mut app = test_app();
        app.world_mut().resource_mut::<Notice>().show(Kind::Saved);
        advance(&mut app, 0.0);

        let (active, vis, bg) = app
            .world_mut()
            .query::<(&Active, &Visibility, &BackgroundColor)>()
            .single(app.world())
            .expect("notice spawned");
        assert_eq!(active.kind, Kind::Saved);
        assert_eq!(*vis, Visibility::Inherited);
        assert!((bg.0.alpha() - PANEL_ALPHA).abs() < 1e-5);
        assert_eq!(
            app.world().get::<Text>(active.label).unwrap().0,
            "Quick saved"
        );
        assert_eq!(
            app.world().get::<TextColor>(active.label).unwrap().0,
            Color::linear_rgba(1.0, 1.0, 1.0, 1.0)
        );

        // After the initial flash settles, text takes the steady pale-gold colour at full opacity.
        advance(&mut app, 0.2);
        let active = app
            .world_mut()
            .query::<&Active>()
            .single(app.world())
            .unwrap();
        assert_eq!(
            app.world().get::<TextColor>(active.label).unwrap().0,
            Color::linear_rgba(SAVED_RGB[0], SAVED_RGB[1], SAVED_RGB[2], 1.0)
        );

        // Halfway through fade-out: alpha drops to ~0.5.
        advance(&mut app, HOLD_SECS - 0.2 + FADE_SECS * 0.5);
        let (active, bg) = app
            .world_mut()
            .query::<(&Active, &BackgroundColor)>()
            .single(app.world())
            .unwrap();
        assert!((bg.0.alpha() - PANEL_ALPHA * 0.5).abs() < 1e-3);
        assert!(
            (app.world()
                .get::<TextColor>(active.label)
                .unwrap()
                .0
                .alpha()
                - 0.5)
                .abs()
                < 1e-3
        );

        // Past TOTAL_SECS: root and panel despawn completely.
        advance(&mut app, FADE_SECS * 0.5 + 0.05);
        assert_eq!(
            app.world_mut()
                .query_filtered::<(), With<Root>>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn repeat_trigger_restarts_in_place_without_stacking() {
        let mut app = test_app();
        app.world_mut().resource_mut::<Notice>().show(Kind::Saved);
        advance(&mut app, 0.0);
        advance(&mut app, HOLD_SECS + FADE_SECS * 0.6);

        // Re-trigger with a refusal while fading: single panel stays, timer resets, text updates.
        app.world_mut().resource_mut::<Notice>().show(Kind::Refused);
        advance(&mut app, 0.05);

        assert_eq!(
            app.world_mut()
                .query_filtered::<(), With<Root>>()
                .iter(app.world())
                .count(),
            1
        );
        let (active, bg) = app
            .world_mut()
            .query::<(&Active, &BackgroundColor)>()
            .single(app.world())
            .unwrap();
        assert_eq!(active.kind, Kind::Refused);
        assert_eq!(active.age, 0.0);
        assert!((bg.0.alpha() - PANEL_ALPHA).abs() < 1e-5);
        assert_eq!(
            app.world().get::<Text>(active.label).unwrap().0,
            "Cannot save now"
        );

        // Failed notice updates text as well.
        app.world_mut().resource_mut::<Notice>().show(Kind::Failed);
        advance(&mut app, 0.2);
        let active = app
            .world_mut()
            .query::<&Active>()
            .single(app.world())
            .unwrap();
        assert_eq!(
            app.world().get::<Text>(active.label).unwrap().0,
            "Quick save failed"
        );
    }

    #[test]
    fn notice_hides_during_save_picture_capture_and_fullscreen_overlays() {
        let mut app = test_app();
        app.init_resource::<crate::save_picture::Taken>();
        app.world_mut().resource_mut::<Notice>().show(Kind::Saved);
        advance(&mut app, 0.0);

        let vis = |app: &mut App| {
            *app.world_mut()
                .query_filtered::<&Visibility, With<Active>>()
                .single(app.world())
                .unwrap()
        };
        assert_eq!(vis(&mut app), Visibility::Inherited);

        // Pending save-picture capture hides the panel immediately so it never enters thumbnails.
        app.world_mut()
            .resource_mut::<crate::save_picture::Taken>()
            .requested = 1;
        advance(&mut app, 0.05);
        assert_eq!(vis(&mut app), Visibility::Hidden);
        app.world_mut()
            .resource_mut::<crate::save_picture::Taken>()
            .count = 1;
        advance(&mut app, 0.05);
        assert_eq!(vis(&mut app), Visibility::Inherited);

        // Saves window, options window, and export screen also hide it.
        app.insert_resource(crate::saves_window::Listing::empty());
        advance(&mut app, 0.05);
        assert_eq!(vis(&mut app), Visibility::Hidden);
        app.world_mut()
            .remove_resource::<crate::saves_window::Listing>();
        advance(&mut app, 0.05);
        assert_eq!(vis(&mut app), Visibility::Inherited);

        app.insert_resource(crate::options::Draft::of(
            crate::settings::Settings::default(),
        ));
        advance(&mut app, 0.05);
        assert_eq!(vis(&mut app), Visibility::Hidden);
        app.world_mut().remove_resource::<crate::options::Draft>();
        advance(&mut app, 0.05);
        assert_eq!(vis(&mut app), Visibility::Inherited);

        // Exiting InGame despawns the notice and clears any queued status.
        app.world_mut().resource_mut::<Notice>().show(Kind::Saved);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        advance(&mut app, 0.0);
        assert_eq!(
            app.world_mut()
                .query_filtered::<(), With<Root>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(app.world().resource::<Notice>().pending(), None);
    }

    #[test]
    fn border_pieces_fade_with_panel_and_restore_on_repeat() {
        let mut app = test_app();
        app.insert_resource(UiImages::for_test_entries(&[
            (21, [0, 0, 32, 6], [false; 2]),
            (34, [0, 0, 6, 32], [false; 2]),
            (55, [0, 0, 38, 18], [false; 2]),
        ]));
        app.world_mut().resource_mut::<Notice>().show(Kind::Saved);
        advance(&mut app, 0.0);

        let border_alphas = |app: &mut App| -> Vec<f32> {
            app.world_mut()
                .query::<&ImageNode>()
                .iter(app.world())
                .map(|image| image.color.alpha())
                .collect()
        };
        let initial = border_alphas(&mut app);
        assert_eq!(initial.len(), 8);
        assert!(initial.iter().all(|&a| (a - 1.0).abs() < 1e-5));

        advance(&mut app, HOLD_SECS + FADE_SECS * 0.5);
        let faded = border_alphas(&mut app);
        assert!(faded.iter().all(|&a| (a - 0.5).abs() < 1e-3));

        app.world_mut().resource_mut::<Notice>().show(Kind::Saved);
        advance(&mut app, 0.05);
        let restored = border_alphas(&mut app);
        assert!(restored.iter().all(|&a| (a - 1.0).abs() < 1e-5));
    }
}
