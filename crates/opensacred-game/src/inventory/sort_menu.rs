//! Shared sort-mode item descriptor, popup menu, and container sorting helpers for the backpack
//! and town stash (docs/decisions/interface.md, "Town stash sort button and right-click sort
//! modes"): right-clicking either sort button opens a Sacred-styled popup listing the eight
//! [`SortMode`] options, persists the chosen mode per container in `settings::Interface`, and
//! immediately sorts that container without leaking clicks to the world or underlying grids.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use opensacred_rules::drops::Dropped;
use opensacred_rules::equipment::{CLASSES, class_allows, may_use};
use opensacred_rules::inventory::{
    Grid, RUNE_CATEGORY, SortItem, SortMode, Usability, armour_protection, rarity_tier,
    weapon_damage_x2,
};

use super::{CLICK, INVENTORY, Modals, Page, SORT, SortByRows, play, screen_point, sort_image};
use crate::bar::{self, UiImages};
use crate::drops::Tables;
use crate::fixed_step::LoadTracked as _;
use crate::game::AppState;
use crate::hud::Pointer;
use crate::own_texts;
use crate::settings::{Settings, SettingsFile};
use crate::sfx;
use crate::town_stash::{self, Chest, Opened, StashSortByRows};

/// Which container's sort button owns the currently open sort-mode popup menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Backpack,
    Stash,
}

/// State of the right-click sort-mode popup menu.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SortMenu {
    /// Currently open popup target, or `None` when closed.
    pub open: Option<Target>,
}

/// System set for [`handle`], ordered before grid, inventory, and world click systems so popup
/// clicks are swallowed before they can leak underneath.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Handled;

/// Marker on the spawned popup menu root entity.
#[derive(Component)]
pub(super) struct MenuRoot;

/// Marker on each mode row inside the popup menu, storing its index into [`SortMode::ALL`].
#[derive(Component)]
pub(super) struct MenuRow(usize);

/// Popup layout constants in 1024 × 768 logical screen pixels.
const MENU_WIDTH: f32 = 200.0;
const ROW_HEIGHT: f32 = 22.0;
const MENU_PAD: f32 = 6.0;
const MENU_FONT_SIZE: f32 = 15.0;
const MENU_BG: Color = Color::srgba(0.05, 0.04, 0.03, 0.94);
const ROW_HOVER_BG: Color = Color::srgba(0.28, 0.22, 0.12, 0.72);
const ROW_ACTIVE_COLOR: Color = Color::srgb(1.0, 0.85, 0.35);
const ROW_PLAIN_COLOR: Color = Color::srgb(0.92, 0.90, 0.85);

/// Popup rectangle on the 1024 × 768 screen for `target`.
pub(crate) fn popup_rect(target: Target) -> Rect {
    let height = MENU_PAD * 2.0 + ROW_HEIGHT * 8.0;
    let origin = match target {
        Target::Backpack => Vec2::new(INVENTORY.min.x + SORT.1.x + 34.0, 480.0),
        Target::Stash => Vec2::new(town_stash::SORT_AT.x + 34.0, town_stash::SORT_AT.y),
    };
    let clamped = Vec2::new(
        origin.x.clamp(4.0, bar::SCREEN.x - MENU_WIDTH - 4.0),
        origin.y.clamp(4.0, bar::SCREEN.y - height - 4.0),
    );
    Rect::from_corners(clamped, clamped + Vec2::new(MENU_WIDTH, height))
}

/// Row rectangle inside `menu` for row `index` (`0..8`).
pub(crate) fn row_rect(menu: Rect, index: usize) -> Rect {
    let top = menu.min.y + MENU_PAD + f32::from(u8::try_from(index).unwrap_or(0)) * ROW_HEIGHT;
    Rect::from_corners(
        Vec2::new(menu.min.x + MENU_PAD, top),
        Vec2::new(menu.max.x - MENU_PAD, top + ROW_HEIGHT),
    )
}

/// Row index (`0..8`) under screen point `at` within `menu`, if any.
fn hovered_row(menu: Rect, at: Vec2) -> Option<usize> {
    (0..SortMode::ALL.len()).find(|&i| row_rect(menu, i).contains(at))
}

/// Active sort mode configured for `target`, falling back to [`SortMode::Category`].
pub(crate) fn mode_of(settings: Option<&Settings>, target: Target) -> SortMode {
    settings.map_or(SortMode::Category, |settings| match target {
        Target::Backpack => settings.interface.backpack_sort,
        Target::Stash => settings.interface.stash_sort,
    })
}

/// Formats the sort button hover tooltip (`UI_TOOLTIP_AUTOSORT` + active mode + right-click hint)
/// using `<n>` line breaks understood by `tooltip::spawn_tip_left_in`.
pub(crate) fn tooltip_text(base: &str, mode: SortMode) -> String {
    let label = own_texts::text("sort-tip-mode");
    let name = own_texts::text(mode.text_key());
    let hint = own_texts::text("sort-tip-hint");
    format!("{base}<n>{label} {name}<n>{hint}")
}

/// Hero and table context read when constructing [`SortItem`] values for a sort.
#[derive(SystemParam)]
pub(crate) struct SortRead<'w, 's> {
    tables: Option<Res<'w, Tables>>,
    rules: Option<Res<'w, crate::fight::Rules>>,
    hero: Option<Res<'w, crate::hero::Hero>>,
    experience: Option<Res<'w, crate::fight::Experience>>,
    arts: Option<Res<'w, crate::arts::HeroArts>>,
    combats: Query<'w, 's, &'static crate::fight::Combat, With<crate::hero::Body>>,
}

impl SortRead<'_, '_> {
    /// Builds a [`SortItem`] describing `dropped` against the current hero and item tables.
    pub(crate) fn describe(&self, tables: &Tables, dropped: &Dropped) -> SortItem {
        let category = tables.category(dropped.item);
        let set_id = tables.set_of(dropped.item);
        let record = tables.record(dropped.item);
        let values = tables.values(dropped);
        let quality = dropped.values.as_ref().map_or_else(
            || u8::try_from((record.word >> 16) & 0xF).unwrap_or(0),
            |v| v.quality,
        );
        let rarity = rarity_tier(set_id.is_some(), category, quality);
        let default_rules = crate::fight::Rules::default();
        let rules = self.rules.as_deref().unwrap_or(&default_rules);
        let asks = tables.asks(dropped, rules);
        let level = if asks.level > 0 {
            asks.level
        } else {
            dropped.level
        };
        let hero_level = self.experience.as_deref().map_or(1, |xp| xp.0.level);
        let combat = self.combats.iter().next();
        let usability = match self.hero.as_deref() {
            None => Usability::Now,
            Some(hero) => {
                let wearer = crate::equipment::wearer(
                    hero.creature,
                    hero_level,
                    combat,
                    self.arts.as_deref(),
                );
                if may_use(&wearer, &asks) {
                    Usability::Now
                } else if class_allows(wearer.creature, &asks) {
                    Usability::OwnClassHighLevel
                } else {
                    Usability::OtherClass
                }
            }
        };
        let (hero_level, trading, charisma) =
            self.experience.as_deref().map_or((1, 0, 0.0), |xp| {
                crate::merchant::trader(xp, self.arts.as_deref(), combat)
            });
        let sell_value = opensacred_rules::trade::shown(
            tables.trade_price(dropped),
            hero_level,
            trading,
            f64::from(charisma),
            false,
            1.0,
            tables.rules().trade_caps(),
        );
        let rune = (category == RUNE_CATEGORY).then(|| {
            (
                record.word & CLASSES,
                tables.rune_art(dropped.item).unwrap_or(0),
            )
        });
        SortItem {
            category,
            rarity,
            set_id,
            level,
            damage_x2: weapon_damage_x2(values.damage),
            protection: armour_protection(values.resistance, values.defence),
            sell_value,
            usability,
            sockets: values.sockets,
            rune,
            item_id: dropped.item,
        }
    }

    /// Sorts `grid` holding `items` using `mode` and `by_rows`; returns `true` when updated.
    pub(crate) fn sort_container(
        &self,
        items: &[(u32, Dropped)],
        grid: &mut Grid,
        mode: SortMode,
        by_rows: bool,
    ) -> bool {
        let Some(tables) = self.tables.as_deref() else {
            return false;
        };
        let info = |key: u32| {
            items
                .iter()
                .find(|(k, _)| *k == key)
                .map_or_else(SortItem::default, |(_, dropped)| {
                    self.describe(tables, dropped)
                })
        };
        match grid.sorted_by(mode, info, by_rows) {
            Some(sorted) => {
                *grid = sorted;
                true
            }
            None => false,
        }
    }
}

/// Consumes `Action::Back` (`Escape`) in `PreUpdate` before `inventory::toggle` when the sort
/// popup menu is open so Escape closes only the popup.
pub(super) fn close_on_escape(
    mut keys: crate::controls::KeysMut,
    mut menu: ResMut<SortMenu>,
    modals: Modals,
) {
    if modals.blocks() || menu.open.is_none() {
        return;
    }
    if keys.take(crate::controls::Action::Back) {
        menu.open = None;
    }
}

/// Opens the sort popup menu on right-click over either sort button, selects a mode on left-click
/// inside the menu (persisting to `settings.toml` and sorting immediately), closes on outside
/// click or visibility loss, and swallows clicks so they never leak underneath.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its UI, settings, input, and container resources grouped into tuples"
)]
pub(super) fn handle(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, page, opened, modals): (Res<super::Shown>, Res<Page>, Option<Res<Opened>>, Modals),
    (images, backpack_rows, stash_rows): (
        Option<Res<UiImages>>,
        Option<Res<SortByRows>>,
        Option<Res<StashSortByRows>>,
    ),
    mut menu: ResMut<SortMenu>,
    (mut settings, mut settings_file): (Option<ResMut<Settings>>, Option<ResMut<SettingsFile>>),
    (mut pack, mut chest, sort_read): (
        Option<ResMut<crate::pickup::Pack>>,
        Option<ResMut<Chest>>,
        SortRead,
    ),
    mut sounds: MessageWriter<sfx::Play>,
) {
    let stash_showing = shown.0 && opened.as_deref().is_some_and(|o| o.0.is_some());
    let backpack_showing = shown.0 && page.0 == 0;

    // Close menu when its owning window/page hides or a modal takes over.
    if modals.blocks() {
        menu.open = None;
        return;
    }
    match menu.open {
        Some(Target::Backpack) if !backpack_showing => menu.open = None,
        Some(Target::Stash) if !stash_showing => menu.open = None,
        _ => {}
    }

    let at = screen_point(&pointer, &ui_scale, &windows);
    let backpack_hit = backpack_showing
        && images.as_deref().zip(at).is_some_and(|(images, at)| {
            let corner = INVENTORY.min + SORT.1;
            let size = images.size(sort_image(backpack_rows.as_deref().is_some_and(|b| b.0)));
            Rect::from_corners(corner, corner + size).contains(at)
        });
    let stash_hit = stash_showing
        && images.as_deref().zip(at).is_some_and(|(images, at)| {
            let corner = town_stash::SORT_AT;
            let size = images.size(sort_image(stash_rows.as_deref().is_some_and(|b| b.0)));
            Rect::from_corners(corner, corner + size).contains(at)
        });

    let right = buttons.just_pressed(MouseButton::Right);
    let left = buttons.just_pressed(MouseButton::Left);

    if right {
        if backpack_hit {
            buttons.clear_just_pressed(MouseButton::Right);
            play(&mut sounds, CLICK);
            menu.open = if menu.open == Some(Target::Backpack) {
                None
            } else {
                Some(Target::Backpack)
            };
            return;
        }
        if stash_hit {
            buttons.clear_just_pressed(MouseButton::Right);
            play(&mut sounds, CLICK);
            menu.open = if menu.open == Some(Target::Stash) {
                None
            } else {
                Some(Target::Stash)
            };
            return;
        }
    }

    let Some(target) = menu.open else {
        return;
    };
    if !left && !right {
        return;
    }

    // Consume the click while the popup menu is open so it never leaks to underlying grids/world.
    if left {
        buttons.clear_just_pressed(MouseButton::Left);
    }
    if right {
        buttons.clear_just_pressed(MouseButton::Right);
    }

    let rect = popup_rect(target);
    let chosen = left
        .then_some(at)
        .flatten()
        .and_then(|at| hovered_row(rect, at))
        .map(|index| SortMode::ALL[index]);

    menu.open = None;

    let Some(mode) = chosen else {
        return;
    };
    play(&mut sounds, CLICK);
    if let Some(settings) = settings.as_deref_mut() {
        let key = match target {
            Target::Backpack => {
                settings.interface.backpack_sort = mode;
                "interface.backpack_sort"
            }
            Target::Stash => {
                settings.interface.stash_sort = mode;
                "interface.stash_sort"
            }
        };
        if let Some(file) = settings_file.as_deref_mut()
            && let Err(e) = file.save(settings, &[key])
        {
            warn!("sort_menu: saving {key}: {e:#}");
        }
    }
    match target {
        Target::Backpack => {
            if let Some(pack) = pack.as_deref_mut() {
                let by_rows = backpack_rows.as_deref().is_some_and(|b| b.0);
                let pack = &mut pack.pack;
                if sort_read.sort_container(&pack.items, &mut pack.grid, mode, by_rows) {
                    info!("inventory: backpack sorted ({})", mode.as_str());
                }
            }
        }
        Target::Stash => {
            if let Some(chest) = chest.as_deref_mut() {
                let by_rows = stash_rows.as_deref().is_some_and(|b| b.0);
                let chest = &mut *chest;
                if sort_read.sort_container(&chest.items, &mut chest.grid, mode, by_rows) {
                    info!("town stash: sorted ({})", mode.as_str());
                }
            }
        }
    }
}

/// Spawns, updates hover highlights, and despawns the sort-mode popup menu panel.
pub(super) fn draw(
    mut commands: Commands,
    menu: Res<SortMenu>,
    settings: Option<Res<Settings>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (images, assets): (Option<Res<UiImages>>, Res<AssetServer>),
    roots: Query<Entity, With<MenuRoot>>,
    mut rows: Query<(&MenuRow, &mut BackgroundColor)>,
) {
    let rebuild = menu.is_changed()
        || settings.as_ref().is_some_and(|s| s.is_changed())
        || (menu.open.is_some() && roots.is_empty());
    if rebuild {
        for entity in &roots {
            commands.entity(entity).despawn();
        }
        let Some(target) = menu.open else {
            return;
        };
        let active = mode_of(settings.as_deref(), target);
        let rect = popup_rect(target);
        let font: Handle<Font> = assets.load_tracked(crate::game::FONT);
        let screen = commands
            .spawn((
                MenuRoot,
                crate::cinema::Interface,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Px(0.0),
                    margin: UiRect::left(Val::Px(-bar::SCREEN.x / 2.0)),
                    width: Val::Px(bar::SCREEN.x),
                    height: Val::Px(bar::SCREEN.y),
                    ..default()
                },
                GlobalZIndex(30),
                Pickable::IGNORE,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let panel = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(rect.min.x),
                    top: Val::Px(rect.min.y),
                    width: Val::Px(rect.width()),
                    height: Val::Px(rect.height()),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(MENU_PAD)),
                    ..default()
                },
                BackgroundColor(MENU_BG),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(screen).add_child(panel);
        if let Some(images) = images.as_deref() {
            crate::tooltip::add_border(&mut commands, (images, &assets), panel);
        }
        for (index, mode) in SortMode::ALL.into_iter().enumerate() {
            let is_active = mode == active;
            let prefix = if is_active { "> " } else { "  " };
            let label = format!("{prefix}{}", own_texts::text(mode.text_key()));
            let row = commands
                .spawn((
                    MenuRow(index),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(ROW_HEIGHT),
                        padding: UiRect::horizontal(Val::Px(4.0)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(label),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(MENU_FONT_SIZE),
                        ..default()
                    },
                    TextLayout {
                        linebreak: LineBreak::NoWrap,
                        ..default()
                    },
                    TextColor(if is_active {
                        ROW_ACTIVE_COLOR
                    } else {
                        ROW_PLAIN_COLOR
                    }),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(panel).add_child(row);
        }
        return;
    }

    let Some(target) = menu.open else {
        return;
    };
    let rect = popup_rect(target);
    let hovered = screen_point(&pointer, &ui_scale, &windows).and_then(|at| hovered_row(rect, at));
    for (row, mut bg) in &mut rows {
        let colour = if hovered == Some(row.0) {
            ROW_HOVER_BG
        } else {
            Color::NONE
        };
        bg.set_if_neq(BackgroundColor(colour));
    }
}

/// Closes the sort popup menu when entering or leaving a game.
pub(super) fn reset(mut menu: ResMut<SortMenu>) {
    menu.open = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_item(item: u32, level: u32, quality: u8) -> Dropped {
        Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
            item,
            level,
            key: 16,
            quality,
            amount: 1,
            values: Some(opensacred_rules::fight::ItemValues {
                quality,
                ..Default::default()
            }),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    fn ui_images_for_sort() -> UiImages {
        UiImages::for_test_entries(&[
            (usize::try_from(SORT.0).unwrap(), [0, 0, 32, 32], [false; 2]),
            (
                usize::try_from(super::super::SORT_BY_ROWS).unwrap(),
                [0, 0, 32, 32],
                [false; 2],
            ),
        ])
    }

    #[test]
    fn tooltip_text_includes_base_active_mode_and_right_click_hint() {
        let tip = tooltip_text("Sort items", SortMode::Sockets);
        assert!(tip.starts_with("Sort items<n>"));
        assert!(tip.contains(own_texts::text("sort-mode-sockets")));
        assert!(tip.contains(own_texts::text("sort-tip-hint")));
    }

    #[test]
    fn popup_menu_opens_selects_independently_swallows_clicks_and_closes_on_escape_outside_or_modal()
     {
        let mut app = App::new();
        let mut pack = crate::pickup::Pack::default();
        assert!(pack.take(test_item(100, 5, 3), (1, 1)));
        assert!(pack.take(test_item(101, 25, 15), (1, 1)));
        let pack_before = pack.grid.clone();

        let mut chest = Chest::default();
        assert!(chest.grid.place(1, (5, 0), (1, 1)));
        assert!(chest.grid.place(2, (6, 0), (1, 1)));
        chest.items.push((1, test_item(100, 5, 3)));
        chest.items.push((2, test_item(101, 25, 15)));

        let tables = Tables::of_items(&[(100, 5, 0), (101, 5, 0)]);

        let dir =
            std::env::temp_dir().join(format!("opensacred-sort-menu-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let settings_path = dir.join("settings.toml");
        let (file, settings) = SettingsFile::read(Some(settings_path.clone()));

        app.insert_resource(super::super::Shown(true))
            .insert_resource(Page(0))
            .insert_resource(Opened(Some(Entity::PLACEHOLDER)))
            .insert_resource(SortByRows(false))
            .insert_resource(StashSortByRows(false))
            .insert_resource(SortMenu::default())
            .insert_resource(ui_images_for_sort())
            .insert_resource(Pointer(Some(town_stash::SORT_AT + Vec2::splat(8.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(ButtonInput::<MouseButton>::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(crate::controls::Controls::default())
            .insert_resource(settings)
            .insert_resource(file)
            .insert_resource(pack)
            .insert_resource(chest)
            .insert_resource(tables)
            .insert_resource(crate::fight::Rules::default())
            .insert_resource(crate::fight::Experience::default())
            .add_message::<sfx::Play>();
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });

        // 1. Right-click stash sort button opens popup for Stash and consumes right press.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.world_mut().run_system_cached(handle).unwrap();
        assert_eq!(app.world().resource::<SortMenu>().open, Some(Target::Stash));
        assert!(
            !app.world()
                .resource::<ButtonInput<MouseButton>>()
                .just_pressed(MouseButton::Right)
        );

        // 2. Left-click Level row (index 2) updates stash_sort alone, sorts chest immediately,
        //    leaves backpack untouched, persists to settings.toml, closes menu, and swallows click.
        let level_row = row_rect(popup_rect(Target::Stash), 2);
        app.world_mut().resource_mut::<Pointer>().0 = Some(level_row.center());
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset(MouseButton::Left);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut().run_system_cached(handle).unwrap();
        assert_eq!(app.world().resource::<SortMenu>().open, None);
        assert!(
            !app.world()
                .resource::<ButtonInput<MouseButton>>()
                .just_pressed(MouseButton::Left)
        );
        assert_eq!(
            app.world().resource::<Settings>().interface.stash_sort,
            SortMode::Level
        );
        assert_eq!(
            app.world().resource::<Settings>().interface.backpack_sort,
            SortMode::Category
        );
        // Chest item 2 (level 25) is now placed first at (0, 0), backpack untouched.
        assert_eq!(
            app.world()
                .resource::<Chest>()
                .grid
                .at((0, 0))
                .map(|p| p.key),
            Some(2)
        );
        assert_eq!(
            app.world().resource::<crate::pickup::Pack>().grid,
            pack_before
        );
        let (_, persisted) = SettingsFile::read(Some(settings_path));
        assert_eq!(persisted.interface.stash_sort, SortMode::Level);
        assert_eq!(persisted.interface.backpack_sort, SortMode::Category);

        // 3. Right-click backpack sort button opens popup for Backpack; Escape closes only popup.
        app.world_mut().resource_mut::<Pointer>().0 =
            Some(INVENTORY.min + SORT.1 + Vec2::splat(8.0));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset(MouseButton::Right);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.world_mut().run_system_cached(handle).unwrap();
        assert_eq!(
            app.world().resource::<SortMenu>().open,
            Some(Target::Backpack)
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.world_mut().run_system_cached(close_on_escape).unwrap();
        assert_eq!(app.world().resource::<SortMenu>().open, None);
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .just_pressed(KeyCode::Escape)
        );

        // 4. Outside click closes popup and swallows the click.
        app.world_mut().resource_mut::<SortMenu>().open = Some(Target::Backpack);
        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(10.0, 10.0));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset(MouseButton::Left);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut().run_system_cached(handle).unwrap();
        assert_eq!(app.world().resource::<SortMenu>().open, None);
        assert!(
            !app.world()
                .resource::<ButtonInput<MouseButton>>()
                .just_pressed(MouseButton::Left)
        );

        // 5. Switching away from items page or activating a modal closes Backpack popup.
        app.world_mut().resource_mut::<SortMenu>().open = Some(Target::Backpack);
        app.world_mut().resource_mut::<Page>().0 = 1;
        app.world_mut().run_system_cached(handle).unwrap();
        assert_eq!(app.world().resource::<SortMenu>().open, None);

        app.world_mut().resource_mut::<Page>().0 = 0;
        app.world_mut().resource_mut::<SortMenu>().open = Some(Target::Stash);
        app.world_mut().insert_resource(crate::pause::Busy(true));
        app.world_mut().run_system_cached(handle).unwrap();
        assert_eq!(app.world().resource::<SortMenu>().open, None);

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
