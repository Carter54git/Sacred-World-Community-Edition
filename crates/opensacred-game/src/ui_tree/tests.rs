use bevy::ui::{ComputedStackIndex, UiGlobalTransform};
use bevy::window::{PrimaryWindow, WindowResolution};
use serde_json::{Value, json};

use super::*;
use crate::sent_input::{Message, Pending};

/// A node laid out at `rect` in physical pixels, at twice the interface's pixels, drawn `depth`th.
fn laid(rect: Rect, depth: u32) -> impl Bundle {
    (
        Node::default(),
        ComputedNode {
            size: rect.size(),
            inverse_scale_factor: 0.5,
            ..ComputedNode::DEFAULT
        },
        UiGlobalTransform::from_translation(rect.center()),
        ComputedStackIndex(depth),
        InheritedVisibility::VISIBLE,
    )
}

/// A taskbar of a colour at the original's place at twice its size in the middle of a window 256
/// pixels wider, its inventory's button, a text and a hidden button within it, a picture apart
/// that takes no click, and a mirror of the taskbar that `ui_layers` would make.
fn world() -> World {
    let mut world = World::new();
    world.spawn((
        Window {
            resolution: WindowResolution::new(2560, 1536),
            ..default()
        },
        PrimaryWindow,
    ));
    world.init_resource::<Pending>();
    let bar = world
        .spawn((
            laid(Rect::new(255.6, 1352.0, 2303.6, 1536.0), 1),
            BackgroundColor(Color::BLACK),
            UiName::new("UI_WND_TASKBAR"),
        ))
        .id();
    world.spawn((
        laid(Rect::new(1054.0, 1410.0, 1122.0, 1478.0), 2),
        ImageNode::default(),
        UiName::aliased("UI_TB_INVENTORY", "inventory"),
        ChildOf(bar),
    ));
    world.spawn((
        laid(Rect::new(356.0, 1400.0, 556.0, 1430.0), 3),
        Text::new("12"),
        TextFont::from_font_size(14.0),
        ChildOf(bar),
    ));
    world
        .spawn((
            laid(Rect::new(1156.0, 1410.0, 1224.0, 1478.0), 4),
            UiName::new("UI_TB_HIDDEN"),
            ChildOf(bar),
        ))
        .insert(InheritedVisibility::HIDDEN);
    world.spawn((
        laid(Rect::new(10.0, 10.0, 50.0, 30.0), 0),
        ImageNode::default(),
        Pickable::IGNORE,
    ));
    // A mirror of the taskbar under a camera of its own, as `ui_layers` makes one.
    let camera = world.spawn_empty().id();
    world.spawn((
        laid(Rect::new(0.0, 676.0, 1024.0, 768.0), 5),
        UiName::new("UI_WND_TASKBAR"),
        UiTargetCamera(camera),
    ));
    world
}

#[test]
fn ui_lists_the_named_nodes_shown_under_their_windows_in_the_originals_pixels() {
    let mut world = world();
    assert_eq!(
        list(&mut world),
        [
            "UI_WND_TASKBAR fill 0,676 1024x92",
            "  UI_TB_INVENTORY (inventory) image 399,705 34x34"
        ]
    );
    assert_eq!(list(&mut World::new()), ["no window shown"]);
}

#[test]
fn a_press_clicks_the_middle_of_a_control_named_within_its_window() {
    let mut world = world();
    assert_eq!(
        press(
            &mut world,
            "ui_wnd_taskbar",
            "ui_tb_inventory",
            MouseButton::Left
        ),
        Ok("pressed ui_wnd_taskbar UI_TB_INVENTORY at 1088,1444".to_owned())
    );
    let sent = &world.resource::<Pending>().0;
    assert_eq!(sent.len(), 3);
    assert!(matches!(
        sent.front(),
        Some((0, Message::Moved(moved))) if moved.position == Vec2::new(1088.0, 1444.0)
    ));
    assert_eq!(
        press(
            &mut world,
            "UI_WND_TASKBAR",
            "inventory",
            MouseButton::Right
        ),
        Ok("pressed UI_WND_TASKBAR UI_TB_INVENTORY at 1088,1444".to_owned()),
        "a control is found by its second name too"
    );
    assert!(
        press(
            &mut world,
            "UI_WND_TASKBAR",
            "UI_TB_HIDDEN",
            MouseButton::Left
        )
        .is_err(),
        "a hidden control takes no press"
    );
    assert!(
        press(
            &mut world,
            "UI_WND_MERC",
            "UI_TB_INVENTORY",
            MouseButton::Left
        )
        .is_err()
    );
}

#[test]
fn a_dump_gives_every_node_shown_with_its_window_rectangle_and_text() {
    let mut world = world();
    let nodes: Vec<Value> = dump(&mut world)
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(nodes.len(), 4, "{nodes:?}");
    assert_eq!(
        nodes[0],
        json!({
            "name": null, "alias": null, "window": null, "level": 0, "kind": "image",
            "rect": [10.0, 10.0, 40.0, 20.0],
            "depth": 0, "clip": null, "area": null, "font": null, "text": null,
        })
    );
    assert_eq!(nodes[1]["window"], "UI_WND_TASKBAR");
    assert_eq!(nodes[1]["kind"], "fill", "a node of a colour");
    assert_eq!(nodes[2]["name"], "UI_TB_INVENTORY");
    assert_eq!(nodes[2]["level"], 1);
    assert_eq!(nodes[2]["window"], "UI_WND_TASKBAR");
    assert_eq!(nodes[2]["area"], json!([1054.0, 1410.0, 68.0, 68.0]));
    assert_eq!(nodes[3]["kind"], "text");
    assert_eq!(nodes[3]["window"], "UI_WND_TASKBAR");
    assert_eq!(nodes[3]["font"], json!(28.0), "the font in physical pixels");
}
