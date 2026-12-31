//! The skins over a creature's model, its overlay state (the event `0x109`, the creature's
//! `+0x60`, one at a time, a new one in place of the one before): its model drawn a second time,
//! or in its place, in the state's texture, grey and pass. They are the fire skin's and the
//! quickening's lava 10 (docs/re/effects.md, "The fire skin"); the crusader's crosses 6, the stone
//! skin's glow 7 and 8 and the water form 1 and 3 ("The light strikes"); the flesh to stone's
//! stone 9, which takes the place of the model's own materials while it lasts ("The flesh to
//! stone"); a vision's look, worn for good (`opensacred_rules::spells::VISIONS`, `npcs::Vision`);
//! and the glow 13 in which a creature of `CreateNPC`'s `0x8D` emerges ("The emerging glow").
//! The items that it wears, holds or carries on its back take the skin with it (`0x44B87C`;
//! "The light strikes", "The overlay on what a creature holds"), but in one of the Daemon's forms,
//! where they take the form's vision's look ([`form_items`]).

use std::collections::HashMap;

use bevy::camera::visibility::{DynamicSkinnedMeshBounds, NoFrustumCulling, RenderLayers};
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::mesh::MeshTag;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use opensacred_rules::spells::{
    CROSS_SKIN_SCALE, CROSS_SKIN_TEXTURE, EMERGING_FALLS, EMERGING_RISES, FORM_ITEM_LOOKS,
    GLOW_SKIN_SCROLL, GLOW_SKIN_TEXTURE, LAVA_SKIN_TEXTURE, SKIN_BLINK, SPEED_SKIN_TEXTURE,
    STONED_TEXTURE, WATER_SKIN_TEXTURE, cross_skin_grey, emerging_glow, lava_skin_grey, skin_shows,
    vision_grey,
};

use crate::blended::Layer;
use crate::fixed_step::LoadTracked as _;
use crate::frame::{Playing, Unpaused};
use crate::game::Data;
use crate::models::{Anchors, ModelMaterial, Pass, in_order};

/// A skin over a creature's model: the fire skin's lava and the quickening's speed (the state
/// 10), the crusader's strength's crosses (6), the stone skin's glow (7, then 8), the stone's (9),
/// the water form's (1, then 3), a vision's look of its texture (the states 22 and 23), which the
/// model wears in place of its own look, the emerging glow (13), or a split blow's (16 to 21).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Overlay {
    Lava,
    Speed,
    Cross,
    Glow,
    Stone,
    Water,
    Vision(&'static str),
    Emerging,
    /// The raised dead's blood lines (the state 11, `0x44AA8E`, #3447), for good.
    Bloodlines,
    /// A split blow's look in its flag's texture (the states 16 to 21,
    /// `opensacred_rules::set_bonuses::SPLIT_SKINS`), drawn as the stone skin's glow without its
    /// blink, which comes only where its bearer wears no other skin ([`ask`]).
    Split(&'static str),
}

/// The blood lines' texture, their base-model diffuse/ambient tint (`0x642910` material `+0x120`,
/// set around `0x44A8C0` by `0x44AA8E`; docs/re/drawing.md, "The models' light";
/// docs/re/effects.md, "The light strikes"), and their grey's middle and swing:
/// `⌊192 + 64·sin(4t)⌋`, a pulse of about 1.57 s from 128 up (`0x44AACE`, the float 192.0 at
/// `0x890D30`).
const BLOODLINES_TEXTURE: &str = "FX_BLOODLINES";
const BLOODLINES_TINT: [f32; 3] = [0.6, 0.6, 0.3];
const BLOODLINES_MIDDLE: f64 = 192.0;
const BLOODLINES_SWING: f64 = 64.0;
const BLOODLINES_PULSE: f64 = 4.0;

/// Tints `color` by [`BLOODLINES_TINT`] in the frame's sRGB space, preserving its alpha
/// (`0x44AA8E`, `0x642910`).
fn bloodlines_tint(color: Color) -> Color {
    let srgb = color.to_srgba();
    Color::srgba(
        srgb.red * BLOODLINES_TINT[0],
        srgb.green * BLOODLINES_TINT[1],
        srgb.blue * BLOODLINES_TINT[2],
        srgb.alpha,
    )
}

/// The blood lines' grey at `t` seconds, of the frame's values (`0x44AACE`), held at 255 at its
/// top's 256.
fn bloodlines_grey(t: f64) -> f32 {
    let grey = BLOODLINES_SWING
        .mul_add((BLOODLINES_PULSE * t).sin(), BLOODLINES_MIDDLE)
        .floor()
        .min(255.0)
        / 255.0;
    #[expect(clippy::cast_possible_truncation, reason = "a grey of 0 to 1")]
    let grey = grey as f32;
    grey
}

/// The emerging glow's seconds in all.
pub(crate) const EMERGING_SECONDS: f32 = EMERGING_RISES + EMERGING_FALLS;

/// A skin asked for its seconds as a save keeps it (#3767), `#[serde(with)]`: any overlay but a
/// vision's look, which its creature's placement asks as it is made and no saved state carries.
pub(crate) mod kept {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::Overlay;

    #[derive(Clone, Copy, Serialize, Deserialize)]
    #[serde(rename = "Overlay")]
    enum Kept {
        Lava,
        Speed,
        Cross,
        Glow,
        Stone,
        Water,
        Emerging,
        Bloodlines,
    }

    pub fn serialize<S: Serializer>(
        skin: &Option<(Overlay, f32)>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        skin.and_then(|(overlay, seconds)| {
            let kept = match overlay {
                Overlay::Lava => Kept::Lava,
                Overlay::Speed => Kept::Speed,
                Overlay::Cross => Kept::Cross,
                Overlay::Glow => Kept::Glow,
                Overlay::Stone => Kept::Stone,
                Overlay::Water => Kept::Water,
                Overlay::Emerging => Kept::Emerging,
                Overlay::Bloodlines => Kept::Bloodlines,
                // A split's look, of 0.3 s, goes unsaved.
                Overlay::Vision(_) | Overlay::Split(_) => return None,
            };
            Some((kept, seconds))
        })
        .serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<Option<(Overlay, f32)>, D::Error> {
        let skin = Option::<(Kept, f32)>::deserialize(from)?;
        Ok(skin.map(|(kept, seconds)| {
            let overlay = match kept {
                Kept::Lava => Overlay::Lava,
                Kept::Speed => Overlay::Speed,
                Kept::Cross => Overlay::Cross,
                Kept::Glow => Overlay::Glow,
                Kept::Stone => Overlay::Stone,
                Kept::Water => Overlay::Water,
                Kept::Emerging => Overlay::Emerging,
                Kept::Bloodlines => Overlay::Bloodlines,
            };
            (overlay, seconds)
        }))
    }
}

impl Overlay {
    /// The texture its model is drawn in.
    fn texture(self) -> &'static str {
        match self {
            Self::Lava => LAVA_SKIN_TEXTURE,
            Self::Speed => SPEED_SKIN_TEXTURE,
            Self::Cross => CROSS_SKIN_TEXTURE,
            Self::Glow => GLOW_SKIN_TEXTURE,
            Self::Stone => STONED_TEXTURE,
            Self::Water => WATER_SKIN_TEXTURE,
            Self::Vision(texture) | Self::Split(texture) => texture,
            // `DUMMYA_16`, white whole, which the glow's grey alone stands for.
            Self::Emerging => "DUMMYA_16",
            Self::Bloodlines => BLOODLINES_TEXTURE,
        }
    }

    /// Whether its model wears it in place of its own materials, rather than under a copy added
    /// over it.
    fn worn(self) -> bool {
        matches!(self, Self::Stone | Self::Water | Self::Vision(_))
    }

    /// Whether it blinks out for 2 s after its seconds: the stone skin's glow (the state 8) and
    /// the water form (3).
    fn blinks(self) -> bool {
        matches!(self, Self::Glow | Self::Water)
    }

    /// Whether its timer counts up from 0 in game time for ever rather than down to its end: the
    /// blood lines' (the state 11, `0x44A520`).
    fn counts_up(self) -> bool {
        self == Self::Bloodlines
    }
}

/// A creature that wears the raised dead's blood lines already ([`bloodlines`]).
#[derive(Component)]
pub(crate) struct Bloodlined;

/// Gives each creature of the raised dead's flag (`+0x1F4` bit `0x2000000`) its blood lines for
/// good, once (the event `0x109` with 11 and `FX_BLOODLINES.TGA`; docs/re/effects.md, "The light
/// strikes", #3447): the Vampiress's raised (1034, `0x511088`), the raised dead's kills that
/// rise (`followers::chain`) and the scripts' creatures of `0x85` (`CreateNPC`'s `0x48343C`,
/// `SetNPCState`'s `0x46176A`–`0x4618E7`); one of the scripts', no follower, takes the raising's
/// pentagram at its feet too (866), its side already set by `minds::created_side` or
/// `SetNPCState`.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn bloodlines(
    mut commands: Commands,
    creatures: Query<
        (
            Entity,
            &crate::ai::Mind,
            &GlobalTransform,
            Has<crate::followers::Follower>,
        ),
        (Without<Bloodlined>, Without<crate::npcs::Dies>),
    >,
) {
    for (entity, mind, at, follows) in &creatures {
        if mind.flags & crate::followers::RAISED == 0 {
            continue;
        }
        debug!("skins: {entity} wears the blood lines");
        commands
            .entity(entity)
            .insert((Bloodlined, Asked(Overlay::Bloodlines, 0.0)));
        if !follows {
            crate::vamp_sights::raise(&mut commands, entity, at.translation());
        }
    }
}

/// An ask for a bearer's skin, of its seconds (`spells`, `stones`, a split blow's `fight`; a
/// vision's for good, `npcs`).
#[derive(Component, Clone, Copy)]
pub(crate) struct Asked(pub Overlay, pub f32);

/// A bearer's skin: its overlay, its timer (its seconds left, or the blood lines' seconds worn,
/// [`Overlay::counts_up`]), whether it blinks out (the stone skin's state 8, the water form's 3),
/// the copies' material once made, whether its model is dressed in it, the copies of its model's
/// meshes that draw it, or its meshes that wear it, each with the material it wore before and the
/// one it wears, and whether they wear it now.
#[derive(Component)]
struct Skin {
    overlay: Overlay,
    left: f32,
    blinking: bool,
    material: Option<Handle<ModelMaterial>>,
    dressed: bool,
    copies: Vec<Entity>,
    swapped: Vec<(Entity, Handle<ModelMaterial>)>,
    worn: Vec<Handle<ModelMaterial>>,
    wearing: bool,
    /// The emerging glow's bearer's own meshes, or the `Fringe`/`WithEffect` children hidden
    /// during a worn overlay, with the layers they are drawn in, and whether they are left.
    own: Vec<(Entity, Option<RenderLayers>)>,
    unseen: bool,
    /// Meshes moved to `RenderLayers::layer(iso::UNTINTED)` while wearing `Overlay::Vision(_)`,
    /// with their original layers restored on `undress`.
    untinted: Vec<(Entity, Option<RenderLayers>)>,
    /// Whether it is held each frame rather than timed: the water form's look of the Dark Elf
    /// whom set 26 hides ([`hidden_by_set`], #3396), which counts no seconds and blinks not, and
    /// goes at once with the hiding.
    held: bool,
}

impl Skin {
    fn new(overlay: Overlay, left: f32) -> Self {
        Self {
            overlay,
            left,
            blinking: false,
            material: None,
            dressed: false,
            copies: Vec::new(),
            swapped: Vec::new(),
            worn: Vec::new(),
            wearing: true,
            own: Vec::new(),
            unseen: false,
            untinted: Vec::new(),
            held: false,
        }
    }

    /// Takes its bearer's own meshes out of every layer (`out`) or puts them back into theirs.
    /// They leave by their render layers, not by their visibility, which `models::follow_detail`
    /// sets again at every frame on the effect's copies (`models::WithEffect`).
    fn unseen(&mut self, commands: &mut Commands, out: bool) {
        if self.unseen == out {
            return;
        }
        self.unseen = out;
        for (mesh, layers) in &self.own {
            if let Ok(mut mesh) = commands.get_entity(*mesh) {
                match (out, layers) {
                    (true, _) => {
                        mesh.insert(RenderLayers::none());
                    }
                    (false, Some(layers)) => {
                        mesh.insert(layers.clone());
                    }
                    (false, None) => {
                        mesh.remove::<RenderLayers>();
                    }
                }
            }
        }
    }

    /// Puts its meshes in its own look (`on`) or in their own materials, hiding or restoring
    /// `Fringe`/`WithEffect` children alongside the worn overlay.
    fn wear(&mut self, commands: &mut Commands, on: bool) {
        if self.wearing == on {
            return;
        }
        self.wearing = on;
        for ((mesh, own), worn) in self.swapped.iter().zip(&self.worn) {
            if let Ok(mut mesh) = commands.get_entity(*mesh) {
                mesh.insert(MeshMaterial3d(if on { worn.clone() } else { own.clone() }));
            }
        }
        self.unseen(commands, on);
    }

    /// Takes the skin off its bearer's meshes: its copies go, and its meshes wear their own
    /// materials and render layers again.
    fn undress(&mut self, commands: &mut Commands) {
        for copy in self.copies.drain(..) {
            commands.entity(copy).try_despawn();
        }
        for (mesh, own) in self.swapped.drain(..) {
            if let Ok(mut mesh) = commands.get_entity(mesh) {
                mesh.insert(MeshMaterial3d(own));
            }
        }
        for (mesh, layers) in self.untinted.drain(..) {
            if let Ok(mut mesh) = commands.get_entity(mesh) {
                match layers {
                    Some(layers) => {
                        mesh.insert(layers);
                    }
                    None => {
                        mesh.remove::<RenderLayers>();
                    }
                }
            }
        }
        self.worn.clear();
        self.unseen(commands, false);
        self.own.clear();
    }
}

/// A mesh of a model, its material converted: its mesh, its material, its joints, its tag and
/// its bounds.
type ModelMesh = (
    &'static Mesh3d,
    &'static MeshMaterial3d<ModelMaterial>,
    Option<&'static SkinnedMesh>,
    &'static MeshTag,
    Has<DynamicSkinnedMeshBounds>,
    Has<NoFrustumCulling>,
);

/// The seconds left of the emerging glow that `entity` bears or is asked, as a save keeps it with
/// its model's overlay (`+0x60` to `+0x6C`; docs/re/fight.md, "Sides"); none where it bears none.
pub(crate) fn emerging_left(world: &World, entity: Entity) -> Option<f32> {
    if let Some(&Asked(Overlay::Emerging, left)) = world.get::<Asked>(entity) {
        return Some(left);
    }
    world
        .get::<Skin>(entity)
        .filter(|skin| skin.overlay == Overlay::Emerging)
        .map(|skin| skin.left)
}

/// Gives a loaded creature the emerging glow that its save kept ([`emerging_left`]) in place of
/// the one its making asked anew: the glow going on from its seconds `left`, or, where none, the
/// glow ending at its next frame.
pub(crate) fn emerge_again(creature: &mut EntityWorldMut<'_>, left: Option<f32>) {
    if creature
        .get::<Asked>()
        .is_some_and(|asked| asked.0 == Overlay::Emerging)
    {
        creature.remove::<Asked>();
    }
    match creature.get_mut::<Skin>() {
        Some(mut skin) if skin.overlay == Overlay::Emerging => {
            skin.left = left.unwrap_or(0.0);
        }
        _ => {
            if let Some(left) = left {
                creature.insert(Asked(Overlay::Emerging, left));
            }
        }
    }
}

/// Whether `entity` already wears the raised dead's blood lines ([`Bloodlined`]), so a load
/// restores the overlay without re-spawning the raising pentagram (`0x46176A`, #6019).
pub(crate) fn bloodlined(world: &World, entity: Entity) -> bool {
    world.get::<Bloodlined>(entity).is_some()
}

/// Restores [`Bloodlined`] and its blood lines overlay on a loaded creature when its save kept
/// it ([`bloodlined`]), without re-spawning pentagram 866.
pub(crate) fn bloodline_again(creature: &mut EntityWorldMut<'_>, kept: bool) {
    if kept {
        creature.insert((Bloodlined, Asked(Overlay::Bloodlines, 0.0)));
    }
}

/// A timed skin temporarily covered by set 26's hiding (`Overlay::Water`, `held: true`): keeps
/// ticking inside [`run`] while hidden and is restored when hiding ends (`0x599952`–`0x59997B`,
/// `0x59A3C7`; docs/re/sets.md §4, "The effect 63").
#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct HiddenUnder {
    /// The underlying overlay saved while set 26 overrides the drawn state.
    overlay: Overlay,
    /// Seconds remaining (or elapsed for [`Overlay::counts_up`]), ticked in [`run`].
    left: f32,
    /// Whether the underlying overlay has entered its blink-out phase.
    blinking: bool,
}

/// Draws the Dark Elf whom seven pieces of set 26 hide in the water form's look while they hide
/// him (`ai::unseen_hero` of his set alone, never while fallen or dying): `0x5396DB` gives
/// effect 63 at every tick on actions 0, 1, or 2 out of combat, and `cCreature_render`
/// (`0x599952`–`0x59997B`, restored at `0x59A3C7`; docs/re/sets.md §4, "The effect 63", #3396)
/// transiently overrides his overlay state to 1 for the draw without destroying any underlying
/// skin ([`HiddenUnder`]); plain (or back to the underlying skin) at once when he falls, dies,
/// strikes, shoots, or casts.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn hidden_by_set(
    mut commands: Commands,
    kind: Option<Res<crate::hero::Hero>>,
    mut heroes: Query<
        (
            Entity,
            Option<&crate::fight::Holding>,
            (
                Has<crate::attack::Striking>,
                Option<&crate::attack::Attack>,
                Option<&crate::making::Making>,
                Has<crate::making::Playing>,
                Option<&crate::talk::Talking>,
            ),
            (Has<crate::hero::Fallen>, Has<crate::npcs::Dies>),
            Option<&mut Skin>,
            Option<&HiddenUnder>,
        ),
        With<crate::hero::Body>,
    >,
) {
    for (
        hero,
        holding,
        (striking, attack, making, playing, talking),
        (fallen, dies),
        skin,
        under,
    ) in &mut heroes
    {
        let activity = crate::ai::hero_activity(striking, attack, making, playing, talking);
        let hides = !fallen
            && !dies
            && crate::ai::unseen_hero(
                kind.as_deref().map(|hero| hero.creature),
                (None, holding),
                activity,
            );
        match (hides, skin) {
            (true, Some(skin)) if skin.held => {}
            (true, skin) => {
                if let Some(mut skin) = skin {
                    let saved = HiddenUnder {
                        overlay: skin.overlay,
                        left: skin.left,
                        blinking: skin.blinking,
                    };
                    skin.undress(&mut commands);
                    commands.entity(hero).insert(saved);
                }
                commands.entity(hero).insert(Skin {
                    held: true,
                    ..Skin::new(Overlay::Water, f32::INFINITY)
                });
            }
            (false, Some(mut skin)) if skin.held => {
                skin.undress(&mut commands);
                if let Some(&under) = under {
                    commands.entity(hero).remove::<HiddenUnder>().insert(Skin {
                        blinking: under.blinking,
                        ..Skin::new(under.overlay, under.left)
                    });
                } else {
                    commands.entity(hero).remove::<Skin>();
                }
            }
            (false, _) => {}
        }
    }
}

/// Holds on each item fastened to a bearer in one of the Daemon's forms the vision's look in the
/// form's texture ([`FORM_ITEM_LOOKS`]), as the item's draw takes the state 15 from its holder's
/// answer in place of the holder's own state (`0x44B87C`, `0x44AEC9`; docs/re/effects.md, "The
/// overlay on what a creature holds"), and takes it off as the form ends. The bearer's own skin is
/// dressed again, without the item while it wears the look ([`dress`]) and with it once plain.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn form_items(
    mut commands: Commands,
    bearers: Query<(Entity, &crate::effects::Effects)>,
    (children, parents): (Query<&Children>, Query<&ChildOf>),
    mut items: Query<(Entity, Option<&mut Skin>), crate::npcs::Carried>,
    mut skins: Query<
        &mut Skin,
        (
            Without<crate::npcs::Wielded>,
            Without<crate::npcs::Shouldered>,
            Without<crate::npcs::WornBy>,
        ),
    >,
) {
    let mut looks: HashMap<Entity, &'static str> = HashMap::new();
    for (bearer, effects) in &bearers {
        let Some(&(_, look)) = FORM_ITEM_LOOKS
            .iter()
            .find(|(art, _)| effects.holds_any(&[*art]))
        else {
            continue;
        };
        for item in children.iter_descendants(bearer) {
            if items.contains(item) {
                looks.insert(item, look);
            }
        }
    }
    let mut changed = Vec::new();
    for (item, skin) in &mut items {
        let wanted = looks.get(&item).copied();
        let worn = skin.as_deref().and_then(|skin| match skin.overlay {
            Overlay::Vision(look) if skin.held => Some(look),
            _ => None,
        });
        if wanted == worn {
            continue;
        }
        if let Some(mut skin) = skin {
            skin.undress(&mut commands);
            commands.entity(item).remove::<Skin>();
        }
        if let Some(look) = wanted {
            debug!("skins: {item} takes its bearer's form's look {look}");
            commands.entity(item).insert(Skin {
                held: true,
                ..Skin::new(Overlay::Vision(look), f32::INFINITY)
            });
        }
        changed.push(item);
    }
    for item in changed {
        for holder in parents.iter_ancestors(item) {
            if let Ok(mut skin) = skins.get_mut(holder) {
                skin.undress(&mut commands);
                skin.dressed = false;
            }
        }
    }
}

/// Gives each asking bearer its skin, or its skin its new seconds, as the event `0x109` sets the
/// state and its timer anew: a skin of another overlay in place of the one it wore; a split's look
/// only to a bearer of none, as a blow's handler sets its state only where the state is 0
/// (`0x5321AD`–`0x532571`), and a vision stays in its vision look against any other overlay
/// (`0x44A9D0`, `0x44B1B8`; docs/re/drawing.md, "The visions"). When set 26's hiding (`Skin.held`)
/// covers the bearer, the ask updates [`HiddenUnder`] instead so the overlay never leaks for a
/// frame over the water look.
fn ask(
    mut commands: Commands,
    mut asked: Query<(Entity, &Asked, Option<&mut Skin>, Option<&mut HiddenUnder>)>,
) {
    for (bearer, &Asked(overlay, seconds), skin, under) in &mut asked {
        commands.entity(bearer).remove::<Asked>();
        if skin.as_deref().is_some_and(|skin| skin.held) {
            match under {
                Some(_) if matches!(overlay, Overlay::Split(_)) => {}
                Some(under)
                    if matches!(under.overlay, Overlay::Vision(_))
                        && !matches!(overlay, Overlay::Vision(_)) => {}
                Some(mut under) if under.overlay == overlay => {
                    under.left = seconds;
                    under.blinking = false;
                }
                _ => {
                    commands.entity(bearer).insert(HiddenUnder {
                        overlay,
                        left: seconds,
                        blinking: false,
                    });
                }
            }
            continue;
        }
        match skin {
            Some(_) if matches!(overlay, Overlay::Split(_)) => {}
            Some(skin)
                if matches!(skin.overlay, Overlay::Vision(_))
                    && !matches!(overlay, Overlay::Vision(_)) => {}
            Some(mut skin) if skin.overlay == overlay => {
                skin.left = seconds;
                skin.blinking = false;
            }
            skin => {
                if let Some(mut skin) = skin {
                    skin.undress(&mut commands);
                }
                commands.entity(bearer).insert(Skin::new(overlay, seconds));
            }
        }
    }
}

/// The texture of `overlay`, loaded, where the assets have it: the stone's as a model's own; any
/// other skin's repeated along both its axes, as the crosses' and the glow's coordinates run past
/// its edges, and without its smaller levels, as the original's textures have one, so that its
/// streaks and crosses keep their contrast on a small model rather than averaging out (#2169).
fn texture(data: Option<&Data>, server: &AssetServer, overlay: Overlay) -> Option<Handle<Image>> {
    let name = overlay.texture();
    let path = data.and_then(|data| crate::fx::texture_path(&data.0.assets, name));
    let Some(path) = path else {
        warn!("skins: no texture {name}; the skin is not drawn");
        return None;
    };
    if overlay == Overlay::Stone {
        return Some(server.load_tracked(path));
    }
    Some(
        server
            .load_tracked_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    lod_max_clamp: 0.0,
                    address_mode_u: ImageAddressMode::Repeat,
                    address_mode_v: ImageAddressMode::Repeat,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load::<Image>(path),
    )
}

/// Dresses each bearer's model in its skin once its meshes are converted (`models`): its own
/// meshes and those of every item it wears, holds or carries on its back, but an item that wears a
/// skin of its own ([`form_items`]). The lava, the speed,
/// the crosses and the glow draw a copy of each, the same mesh skinned to the same joints, tagged
/// with the same slot, added in the objects' layer of the blended things; the stone gives each its
/// material with the stone's texture, lit, a material of the stone for each material the model
/// wears; the water form and a vision give each a material of their looks so (`models::water`,
/// `models::vision`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries name their components"
)]
fn dress(
    mut commands: Commands,
    mut skins: Query<(Entity, &mut Skin)>,
    (children, skinned, meshes, looks): (
        Query<&Children>,
        Query<(), With<Skin>>,
        Query<ModelMesh>,
        Query<
            (
                Option<&RenderLayers>,
                Has<crate::models::Fringe>,
                Has<crate::models::WithEffect>,
            ),
            With<Mesh3d>,
        >,
    ),
    (data, server, anchors): (Option<Res<Data>>, Res<AssetServer>, Res<Anchors>),
    mut materials: ResMut<Assets<ModelMaterial>>,
    real: Res<Time<Real>>,
) {
    for (bearer, mut skin) in &mut skins {
        if skin.dressed {
            continue;
        }
        let mut own = Vec::new();
        let mut stack = vec![bearer];
        while let Some(entity) = stack.pop() {
            if meshes.contains(entity) {
                own.push(entity);
            }
            stack.extend(
                children
                    .get(entity)
                    .into_iter()
                    .flatten()
                    .filter(|&&child| !skinned.contains(child)),
            );
        }
        if own.is_empty() {
            continue;
        }
        skin.dressed = true;
        let overlay = skin.overlay;
        if overlay.worn() {
            // Without its texture the skin lasts unseen.
            let Some(look) = texture(data.as_deref(), &server, overlay) else {
                continue;
            };
            // Worn overlays draw one pass over the base geometry alone (`0x44A9D0`, `0x40C320`;
            // docs/re/drawing.md, "The visions"): hide `Fringe` and `WithEffect` children by
            // taking them out of every render layer rather than hiding visibility, since
            // `models::follow_detail` overwrites `WithEffect` visibility every frame.
            for &mesh in &own {
                if let Ok((layers, fringe, with_effect)) = looks.get(mesh)
                    && (fringe || with_effect)
                {
                    skin.own.push((mesh, layers.cloned()));
                }
            }
            if !skin.own.is_empty() {
                skin.unseen(&mut commands, true);
            }
            own.retain(|&mesh| {
                looks
                    .get(mesh)
                    .is_ok_and(|(_, fringe, with_effect)| !fringe && !with_effect)
            });
            let mut made: HashMap<AssetId<ModelMaterial>, Handle<ModelMaterial>> = HashMap::new();
            for entity in own {
                let Ok((_, worn, ..)) = meshes.get(entity) else {
                    continue;
                };
                let Some(base) = materials.get(&worn.0).cloned() else {
                    continue;
                };
                let material = made
                    .entry(worn.0.id())
                    .or_insert_with(|| {
                        if overlay == Overlay::Water {
                            return materials.add(crate::models::water(
                                base.base,
                                &anchors,
                                look.clone(),
                            ));
                        }
                        if let Overlay::Vision(_) = overlay {
                            return materials.add(crate::models::vision(
                                base.base,
                                &anchors,
                                look.clone(),
                                grey(overlay, 0.0, real.elapsed_secs_f64()),
                            ));
                        }
                        let mut base = base;
                        base.base.base_color = Color::WHITE;
                        base.base.base_color_texture = Some(look.clone());
                        crate::models::set_lit(&mut base, true);
                        materials.add(base)
                    })
                    .clone();
                skin.swapped.push((entity, worn.0.clone()));
                skin.worn.push(material.clone());
                let mut mesh_cmd = commands.entity(entity);
                mesh_cmd.insert(MeshMaterial3d(material));
                // Visions draw unlit and added (`0x40C320`), as bright by night as by day: put
                // their meshes on `iso::UNTINTED` above `night.wesl` and restore on `undress`.
                if matches!(overlay, Overlay::Vision(_)) {
                    let layers = looks
                        .get(entity)
                        .ok()
                        .and_then(|(layers, ..)| layers.cloned());
                    skin.untinted.push((entity, layers));
                    mesh_cmd.insert(RenderLayers::layer(crate::iso::UNTINTED));
                }
            }
        } else {
            let left = skin.left;
            // The emerging glow hides every mesh of its bearer while it rises (`0x44ADA7`, #3074).
            if overlay == Overlay::Emerging {
                skin.own = own
                    .iter()
                    .map(|&mesh| {
                        let layers = looks
                            .get(mesh)
                            .ok()
                            .and_then(|(layers, ..)| layers.cloned());
                        (mesh, layers)
                    })
                    .collect();
            }
            // Raised dead's blood lines (state 11, `0x44AA8E`, `0x642910`; docs/re/drawing.md,
            // "The models' light"; docs/re/effects.md, "The light strikes") draw the base model
            // through the light manager's material `+0x120` of diffuse and ambient `(0.6, 0.6,
            // 0.3)` before the additive `FX_BLOODLINES` pass; clone each base/fringe material so
            // `undress` restores the original asset handle cleanly.
            if overlay == Overlay::Bloodlines {
                let mut made: HashMap<AssetId<ModelMaterial>, Handle<ModelMaterial>> =
                    HashMap::new();
                for &entity in &own {
                    if looks
                        .get(entity)
                        .is_ok_and(|(_, _, with_effect)| with_effect)
                    {
                        continue;
                    }
                    let Ok((_, worn, ..)) = meshes.get(entity) else {
                        continue;
                    };
                    let Some(base) = materials.get(&worn.0).cloned() else {
                        continue;
                    };
                    let material = made
                        .entry(worn.0.id())
                        .or_insert_with(|| {
                            let mut tinted = base;
                            tinted.base.base_color = bloodlines_tint(tinted.base.base_color);
                            materials.add(tinted)
                        })
                        .clone();
                    skin.swapped.push((entity, worn.0.clone()));
                    skin.worn.push(material.clone());
                    commands.entity(entity).insert(MeshMaterial3d(material));
                }
            }
            // Added overlays draw once over the base geometry, never duplicating `Fringe` or
            // `WithEffect` children (`0x44A9D0`; docs/re/drawing.md, "The visions").
            own.retain(|&mesh| {
                looks
                    .get(mesh)
                    .is_ok_and(|(_, fringe, with_effect)| !fringe && !with_effect)
            });
            let material = skin
                .material
                .get_or_insert_with(|| {
                    let added = StandardMaterial {
                        base_color: grey(overlay, left, 0.0),
                        base_color_texture: (overlay != Overlay::Emerging)
                            .then(|| texture(data.as_deref(), &server, overlay))
                            .flatten(),
                        uv_transform: coordinates(overlay, 0.0),
                        unlit: true,
                        ..default()
                    };
                    materials.add(in_order(added, &anchors, Pass::Added(Layer::Objects)))
                })
                .clone();
            for entity in own {
                let Ok((mesh, _, skinned, tag, dynamic, unculled)) = meshes.get(entity) else {
                    continue;
                };
                // After the night's pass, which leaves it as it is: the original adds it unlit in
                // its own grey, which no night's light darkens (`0x40D310`; #2172).
                let mut copy = commands.spawn((
                    Mesh3d(mesh.0.clone()),
                    MeshMaterial3d(material.clone()),
                    tag.clone(),
                    ChildOf(entity),
                    Visibility::default(),
                    RenderLayers::layer(crate::iso::UNTINTED),
                    crate::shadows::NoShadow,
                ));
                if let Some(skinned) = skinned {
                    copy.insert(skinned.clone());
                }
                if dynamic {
                    copy.insert(DynamicSkinnedMeshBounds);
                }
                if unculled {
                    copy.insert(NoFrustumCulling);
                }
                skin.copies.push(copy.id());
            }
        }
        debug!(
            "skins: {bearer} wears {:?} over {} meshes for {:.1} s",
            skin.overlay,
            skin.copies.len() + skin.swapped.len(),
            skin.left
        );
    }
}

/// An added skin's grey at its timer `left` and `real` seconds of the real clock: the lava's, the
/// speed's and the emerging glow's by the seconds left, at each frame (docs/decisions/drawing.md,
/// "Emerging glow by the frame"), the blood lines' by their seconds worn, the crosses' and a
/// vision's by the real clock, the glow and a split's white. A grey of the frame's values in linear light, as the
/// model's material takes it: its texels are decoded, multiplied by it and encoded again
/// (`standard.wesl`), so that the frame takes the texels' values times the grey, as the
/// original's device adds them (#2169).
fn grey(overlay: Overlay, left: f32, real: f64) -> Color {
    let grey = match overlay {
        Overlay::Lava | Overlay::Speed => lava_skin_grey(left),
        Overlay::Cross => cross_skin_grey(real * 1000.0),
        Overlay::Vision(_) => vision_grey(real * 1000.0),
        Overlay::Emerging => emerging_glow(EMERGING_SECONDS - left).0,
        Overlay::Bloodlines => bloodlines_grey(f64::from(left)),
        Overlay::Glow | Overlay::Split(_) | Overlay::Stone | Overlay::Water => 1.0,
    };
    Color::srgb(grey, grey, grey)
}

/// An added skin's texture coordinates at `real` seconds of the real clock: the crosses' times 3,
/// the glow's and a split's scrolled along both by 0.05 a second.
fn coordinates(overlay: Overlay, real: f64) -> Affine2 {
    match overlay {
        Overlay::Cross => Affine2::from_scale(Vec2::splat(CROSS_SKIN_SCALE)),
        Overlay::Glow | Overlay::Split(_) => {
            let scroll = (real * f64::from(GLOW_SKIN_SCROLL)).fract();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a share of the texture below 1"
            )]
            let scroll = scroll as f32;
            Affine2::from_translation(Vec2::splat(scroll))
        }
        Overlay::Lava
        | Overlay::Speed
        | Overlay::Stone
        | Overlay::Water
        | Overlay::Vision(_)
        | Overlay::Emerging
        | Overlay::Bloodlines => Affine2::IDENTITY,
    }
}

/// Runs each skin on: its seconds count down (`0x44A520`), the blood lines' up, the lava's, the
/// speed's and the blood lines' grey pulses by them, the crosses' by the real clock, and the glow
/// scrolls; its seconds over, the glow and the water form blink for 2 s more (the states 8 and 3),
/// then the skin is taken off and its bearer is as before.
fn run(
    mut commands: Commands,
    (time, real): (Res<Time>, Res<Time<Real>>),
    mut skins: Query<(Entity, &mut Skin)>,
    mut hidden_under: Query<(Entity, &mut HiddenUnder)>,
    mut visibilities: Query<&mut Visibility>,
    mut materials: ResMut<Assets<ModelMaterial>>,
) {
    let dt = time.delta_secs();
    let now = real.elapsed_secs_f64();
    for (bearer, mut under) in &mut hidden_under {
        if under.overlay.counts_up() {
            under.left += dt;
        } else {
            under.left -= dt;
        }
        if under.left < 0.0 && under.overlay.blinks() && !under.blinking {
            under.blinking = true;
            under.left += SKIN_BLINK;
        }
        if under.left < 0.0 {
            commands.entity(bearer).remove::<HiddenUnder>();
        }
    }
    for (bearer, mut skin) in &mut skins {
        if skin.overlay.counts_up() {
            skin.left += dt;
        } else if !skin.held {
            skin.left -= dt;
        }
        if skin.left < 0.0 && skin.overlay.blinks() && !skin.blinking {
            skin.blinking = true;
            skin.left += SKIN_BLINK;
        }
        if skin.left < 0.0 {
            skin.undress(&mut commands);
            commands.entity(bearer).remove::<Skin>();
            continue;
        }
        // Its bearer's model made anew (a quickening's pace, an item worn or taken in hand), its
        // copies or its swapped meshes went with its meshes: it is dressed again on the new ones.
        if skin.copies.iter().any(|&copy| !visibilities.contains(copy))
            || skin
                .swapped
                .iter()
                .any(|&(mesh, _)| !visibilities.contains(mesh))
        {
            skin.undress(&mut commands);
            skin.dressed = false;
            continue;
        }
        // The emerging glow's bearer unseen while it rises (`0x44ADA7`, #3074), and drawn by the
        // options' detail while it falls (docs/decisions/drawing.md, "Emerging glow's fall by the
        // options' detail").
        if skin.overlay == Overlay::Emerging && skin.dressed {
            let rises = emerging_glow(EMERGING_SECONDS - skin.left).1;
            skin.unseen(&mut commands, rises);
        }
        if skin.blinking {
            // The water form's look and its plain model in turns.
            let shows = skin_shows(skin.left);
            skin.wear(&mut commands, shows);
            let shown = if shows {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            for &copy in &skin.copies {
                if let Ok(mut visibility) = visibilities.get_mut(copy) {
                    visibility.set_if_neq(shown);
                }
            }
        }
        if let Some(mut material) = skin
            .material
            .as_ref()
            .and_then(|material| materials.get_mut(material))
        {
            material.base.base_color = grey(skin.overlay, skin.left, now);
            material.base.uv_transform = coordinates(skin.overlay, now);
        }
    }
}

/// Pulses every dressed vision's worn materials by the real clock (`0x40C320`, `0x6413E0`;
/// docs/re/drawing.md, "The visions"), continuing while the game is paused without unpausing timed
/// skins' countdowns.
fn pulse_visions(
    real: Res<Time<Real>>,
    skins: Query<&Skin>,
    mut materials: ResMut<Assets<ModelMaterial>>,
) {
    let now = real.elapsed_secs_f64();
    for skin in &skins {
        if let Overlay::Vision(_) = skin.overlay {
            let grey = grey(skin.overlay, skin.left, now);
            for worn in &skin.worn {
                if let Some(mut material) = materials.get_mut(worn) {
                    material.base.base_color = grey;
                }
            }
        }
    }
}

/// The skins over the creatures' models.
pub struct SkinsPlugin;

impl Plugin for SkinsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (hidden_by_set, bloodlines, ask, form_items, dress, run)
                .chain()
                .after(crate::frame::Step::Models)
                .in_set(Playing)
                .in_set(Unpaused),
        )
        .add_systems(Update, pulse_visions.after(run).in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_items_fastened_to_a_bearer_in_a_daemons_form_take_its_look_and_go_plain_after_it() {
        // `0x44B87C`, `0x44AEC9`: in the form 1098 a held item takes the vision's look in
        // `GRN_SHADETEXTURE07` in place of the bearer's own skin, which dresses again without it;
        // the items of a bearer in no form stay plain; the form over, the item goes plain.
        use opensacred_rules::fight::Effect;
        let mut app = App::new();
        app.add_systems(Update, form_items);
        let world = app.world_mut();
        let mut form = crate::effects::Effects::default();
        form.add(
            Effect {
                art: 1098,
                ..Effect::new(1, 0.0)
            },
            10.0,
        );
        let bearer = world.spawn(form).id();
        let mut skin = Skin::new(Overlay::Glow, 5.0);
        skin.dressed = true;
        world.entity_mut(bearer).insert(skin);
        let hand = world.spawn(ChildOf(bearer)).id();
        let held = world
            .spawn((crate::npcs::WornBy(bearer), ChildOf(hand)))
            .id();
        let plain = world.spawn(crate::effects::Effects::default()).id();
        let other = world
            .spawn((crate::npcs::WornBy(plain), ChildOf(plain)))
            .id();
        app.update();
        let look = |app: &App, item| {
            app.world()
                .get::<Skin>(item)
                .map(|skin| (skin.overlay, skin.held))
        };
        assert_eq!(
            look(&app, held),
            Some((Overlay::Vision("GRN_SHADETEXTURE07"), true))
        );
        assert_eq!(look(&app, other), None);
        assert!(!app.world().get::<Skin>(bearer).unwrap().dressed);
        // It holds on, and goes as the form ends.
        app.world_mut().get_mut::<Skin>(bearer).unwrap().dressed = true;
        app.update();
        assert!(look(&app, held).is_some());
        assert!(app.world().get::<Skin>(bearer).unwrap().dressed);
        app.world_mut()
            .entity_mut(bearer)
            .insert(crate::effects::Effects::default());
        app.update();
        assert_eq!(look(&app, held), None);
        assert!(!app.world().get::<Skin>(bearer).unwrap().dressed);
    }

    #[test]
    fn a_loaded_creature_takes_its_emerging_glow_as_saved_in_place_of_its_makings() {
        let mut world = World::new();
        let asked = world.spawn(Asked(Overlay::Emerging, EMERGING_SECONDS)).id();
        let worn = world.spawn(Skin::new(Overlay::Emerging, 3.0)).id();
        let other = world.spawn(Skin::new(Overlay::Glow, 3.0)).id();
        assert_eq!(emerging_left(&world, asked), Some(EMERGING_SECONDS));
        assert_eq!(emerging_left(&world, worn), Some(3.0));
        assert_eq!(emerging_left(&world, other), None);
        // Its making's ask gives way to the saved seconds, or goes where none was saved.
        emerge_again(&mut world.entity_mut(asked), Some(5.0));
        assert!(matches!(
            world.get::<Asked>(asked),
            Some(&Asked(Overlay::Emerging, left)) if left == 5.0
        ));
        emerge_again(&mut world.entity_mut(asked), None);
        assert!(world.get::<Asked>(asked).is_none());
        // A glow worn already goes on from the saved seconds, or ends at its next frame.
        emerge_again(&mut world.entity_mut(worn), Some(1.5));
        assert_eq!(emerging_left(&world, worn), Some(1.5));
        emerge_again(&mut world.entity_mut(worn), None);
        assert_eq!(emerging_left(&world, worn), Some(0.0));
        // Another skin stays as it is where no glow was saved.
        emerge_again(&mut world.entity_mut(other), None);
        assert!(world.get::<Asked>(other).is_none());
        assert_eq!(world.get::<Skin>(other).map(|skin| skin.left), Some(3.0));
    }

    #[test]
    fn a_raised_creature_wears_the_blood_lines_without_clobbering_its_side() {
        let mut app = App::new();
        app.add_systems(Update, bloodlines);
        let mind = |flags| {
            crate::ai::Mind::new(
                Vec3::ZERO,
                flags,
                (false, false),
                None,
                [70.0, 180.0],
                (76, 3),
            )
        };
        let raised = crate::followers::RAISED;
        let mut raised_peaceful = mind(raised | 0x1);
        raised_peaceful.side = 3;
        let scripts = app
            .world_mut()
            .spawn((raised_peaceful, GlobalTransform::default()))
            .id();
        let master = app.world_mut().spawn_empty().id();
        let followers = app
            .world_mut()
            .spawn((
                mind(raised),
                GlobalTransform::default(),
                crate::followers::Follower::of(master),
            ))
            .id();
        let plain = app
            .world_mut()
            .spawn((mind(0x1), GlobalTransform::default()))
            .id();
        let side = app
            .world()
            .get::<crate::ai::Mind>(followers)
            .map(|m| m.side);
        app.update();
        let world = app.world();
        assert!(world.get::<Bloodlined>(scripts).is_some());
        assert!(
            world
                .get::<Asked>(scripts)
                .is_some_and(|asked| asked.0 == Overlay::Bloodlines && asked.1 == 0.0)
        );
        // `bloodlines` never overwrites `mind.side` (so `0x85` + `0x0E` stays peaceful).
        assert_eq!(
            world.get::<crate::ai::Mind>(scripts).map(|m| m.side),
            Some(3)
        );
        assert!(world.get::<Bloodlined>(followers).is_some());
        assert_eq!(
            world.get::<crate::ai::Mind>(followers).map(|m| m.side),
            side
        );
        assert!(world.get::<Bloodlined>(plain).is_none());
    }

    #[test]
    fn the_blood_lines_pulse_from_128_to_255_about_every_1_57_s() {
        assert!((bloodlines_grey(0.0) - 192.0 / 255.0).abs() < 1e-6);
        let top = std::f64::consts::FRAC_PI_8;
        assert!((bloodlines_grey(top) - 1.0).abs() < 1e-6);
        assert!((bloodlines_grey(3.0 * top) - 128.0 / 255.0).abs() < 1e-6);
        assert!((bloodlines_grey(top + std::f64::consts::FRAC_PI_2) - 1.0).abs() < 1e-6);
    }

    /// Each creature's blood lines start at 192 and pulse by their own seconds of game time, not by
    /// the real clock.
    #[test]
    fn the_blood_lines_pulse_from_192_by_their_own_seconds_of_game_time() {
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;
        let mut world = World::new();
        world.init_resource::<Assets<ModelMaterial>>();
        let mut real = Time::<Real>::default();
        real.update_with_duration(Duration::from_secs(100));
        world.insert_resource(real);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(250));
        world.insert_resource(time);
        let early = world.spawn(Skin::new(Overlay::Bloodlines, 0.0)).id();
        let later = world.spawn(Skin::new(Overlay::Bloodlines, 1.0)).id();
        let grey_of = |world: &World, bearer| {
            world
                .get::<Skin>(bearer)
                .map(|skin| grey(skin.overlay, skin.left, 100.0).to_srgba().red)
        };
        assert_eq!(grey_of(&world, early), Some(192.0 / 255.0));
        world.run_system_once(run).unwrap();
        let close = |grey: Option<f32>, t| {
            grey.is_some_and(|grey| (grey - bloodlines_grey(t)).abs() < 1e-6)
        };
        assert!(close(grey_of(&world, early), 0.25));
        assert!(close(grey_of(&world, later), 1.25));
        // The real clock gives none of it.
        assert_eq!(
            grey(Overlay::Bloodlines, 0.0, 37.0),
            grey(Overlay::Bloodlines, 0.0, 100.0)
        );
    }

    /// The grey is the original's value in the frame (#2169): an sRGB colour, which the material
    /// takes in linear light and its encoding gives back, so that the texels' values are
    /// multiplied by it, not linear light, which the encoding would raise.
    #[test]
    fn grey_is_the_frames_value() {
        for left in [0.0, 0.3, 0.7, 1.2] {
            let grey = grey(Overlay::Speed, left, 0.0);
            assert!((grey.to_srgba().red - lava_skin_grey(left)).abs() < 1e-6);
            assert!(grey.to_linear().red < lava_skin_grey(left));
        }
        let crosses = grey(Overlay::Cross, 0.0, 0.25);
        assert!((crosses.to_srgba().red - cross_skin_grey(250.0)).abs() < 1e-6);
        assert_eq!(grey(Overlay::Glow, 0.0, 0.0).to_srgba().red, 1.0);
    }

    /// The stone and the water form are worn in place of the model's look; the glow and the water
    /// form blink out for 2 s after their seconds.
    #[test]
    fn the_worn_and_the_blinking_skins() {
        assert!(Overlay::Stone.worn() && Overlay::Water.worn());
        assert!(!Overlay::Lava.worn() && !Overlay::Glow.worn());
        assert!(Overlay::Glow.blinks() && Overlay::Water.blinks());
        assert!(!Overlay::Stone.blinks() && !Overlay::Speed.blinks());
        assert_eq!(Overlay::Water.texture(), "GRN_SHADETEXTURE02");
    }

    /// A split blow's look comes only to a bearer of no skin, white, scrolled as the glow, with no
    /// blink, and goes unsaved.
    #[test]
    fn a_split_blows_look_comes_only_where_no_skin_is_worn() {
        use bevy::ecs::system::RunSystemOnce;
        let split = Overlay::Split("FX_MULTITEXBASE02");
        let mut world = World::new();
        let bare = world.spawn(Asked(split, 0.3)).id();
        let glowing = world
            .spawn((Skin::new(Overlay::Glow, 5.0), Asked(split, 0.3)))
            .id();
        world.run_system_once(ask).unwrap();
        let worn = |world: &World, bearer| {
            world
                .get::<Skin>(bearer)
                .map(|skin| (skin.overlay, skin.left))
        };
        assert_eq!(worn(&world, bare), Some((split, 0.3)));
        assert_eq!(worn(&world, glowing), Some((Overlay::Glow, 5.0)));
        assert!(world.get::<Asked>(glowing).is_none());
        assert_eq!(split.texture(), "FX_MULTITEXBASE02");
        assert!(!split.worn() && !split.blinks());
        assert_eq!(grey(split, 0.3, 0.0).to_srgba().red, 1.0);
        assert_eq!(coordinates(split, 2.0), coordinates(Overlay::Glow, 2.0));
        let mut saved = String::new();
        kept::serialize(
            &Some((split, 0.3)),
            &mut ron::Serializer::new(&mut saved, None).unwrap(),
        )
        .unwrap();
        assert_eq!(saved, "None");
    }

    #[test]
    fn hidden_by_set_clears_water_overlay_on_art_play_talk_and_ctrl_attack() {
        use bevy::ecs::system::RunSystemOnce;
        let worn = opensacred_rules::set_bonuses::Worn::of((1..=7).map(|item| (item, 26)));
        let mut holding = crate::fight::Holding::default();
        holding.0.sets = opensacred_rules::set_bonuses::stats(
            &worn,
            opensacred_rules::drops::Difficulty::Bronze,
            false,
        );
        let mut world = World::new();
        let mut hero = crate::hero::Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = opensacred_rules::ways::DARK_ELF;
        world.insert_resource(hero);
        let entity = world.spawn((crate::hero::Body::standing(), holding)).id();

        // Standing/walking Dark Elf with set 26 gets held Water overlay.
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_some_and(|skin| skin.held));

        // Ordering a weapon art (`Making`, art >= 1000) clears the Water overlay.
        world.entity_mut(entity).insert(crate::making::Making {
            art: 1065,
            target: Entity::PLACEHOLDER,
            point: None,
            level: None,
        });
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_none());

        // Clearing Making restores overlay; Playing clears it.
        world
            .entity_mut(entity)
            .remove::<crate::making::Making>()
            .insert(crate::making::Playing::for_test());
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_none());

        // Approaching a talk keeps overlay; open Talking (action 7) clears it.
        world
            .entity_mut(entity)
            .remove::<crate::making::Playing>()
            .insert(crate::talk::Talking::with(Entity::PLACEHOLDER, false));
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_some_and(|skin| skin.held));

        world
            .entity_mut(entity)
            .insert(crate::talk::Talking::with(Entity::PLACEHOLDER, true));
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_none());

        // Ctrl-click Attack (target == None) clears overlay too.
        world.entity_mut(entity).remove::<crate::talk::Talking>();
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_some_and(|skin| skin.held));
        world
            .entity_mut(entity)
            .insert(crate::attack::Attack::in_air(Vec3::ZERO));
        world.run_system_once(hidden_by_set).unwrap();
        assert!(world.get::<Skin>(entity).is_none());
    }

    /// Temporary directory removed on drop for skin-texture unit tests.
    struct TempDir(std::path::PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Creates a temporary assets directory holding stub files for all skin textures used by
    /// tests so [`texture`] resolves paths cleanly without real game files.
    fn stub_skin_data(tag: &str) -> (TempDir, Data) {
        use std::fs;
        use std::sync::Arc;

        let path = std::env::temp_dir().join(format!(
            "opensacred-skins-test-{}-{tag}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        let tex_dir = path.join("textures").join("texture");
        fs::create_dir_all(&tex_dir).expect("textures/texture dir");
        for (i, overlay) in [
            Overlay::Vision("GRN_SHADETEXTURE07"),
            Overlay::Water,
            Overlay::Stone,
            Overlay::Lava,
            Overlay::Bloodlines,
        ]
        .into_iter()
        .enumerate()
        {
            let name = overlay.texture();
            fs::write(tex_dir.join(format!("{i:04}-{name}.png")), []).expect("stub texture");
        }
        let data = Data(Arc::new(crate::sectors::Shared {
            assets: path.clone(),
            world: opensacred_data::world::World {
                sectors: Vec::new(),
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(&path),
            shadows: None,
        }));
        (TempDir(path), data)
    }

    #[test]
    fn vision_stays_protected_in_ask_against_other_overlays() {
        use bevy::ecs::system::RunSystemOnce;

        // docs/re/drawing.md, "The visions" (`0x44A9D0`, `0x44B1B8`): asking a timed overlay on a
        // vision must not replace `Overlay::Vision(_)`.
        let vision = Overlay::Vision("GRN_SHADETEXTURE07");
        let mut world = World::new();
        for other in [
            Overlay::Lava,
            Overlay::Stone,
            Overlay::Water,
            Overlay::Cross,
            Overlay::Glow,
            Overlay::Emerging,
            Overlay::Bloodlines,
        ] {
            let bearer = world
                .spawn((Skin::new(vision, f32::INFINITY), Asked(other, 5.0)))
                .id();
            world.run_system_once(ask).unwrap();
            assert_eq!(
                world.get::<Skin>(bearer).map(|s| s.overlay),
                Some(vision),
                "{other:?} must not replace Overlay::Vision"
            );
            assert!(world.get::<Asked>(bearer).is_none());
        }
    }

    #[test]
    fn vision_meshes_use_untinted_layer_restore_on_undress_and_pulse_while_paused() {
        use std::time::Duration;

        use bevy::asset::AssetApp;
        use bevy::render::storage::ShaderBuffer;
        use bevy::state::app::AppExtStates;

        // docs/re/drawing.md, "The visions" (`0x40C320`, `0x6413E0`): vision meshes move onto
        // `iso::UNTINTED`, restore their original `RenderLayers` on `undress`, and pulse by
        // `Time<Real>` while `Play::Paused` keeps timed skins frozen.
        let (_dir, data) = stub_skin_data("vision-pulse");
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .insert_state(crate::game::AppState::InGame)
        .insert_state(crate::pause::Play::Running)
        .configure_sets(
            Update,
            (
                Playing.run_if(in_state(crate::game::AppState::InGame)),
                Unpaused.run_if(in_state(crate::pause::Play::Running)),
            ),
        )
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<ModelMaterial>()
        .init_resource::<Anchors>()
        .insert_resource(data)
        .add_plugins(SkinsPlugin);

        let mat = app
            .world_mut()
            .resource_scope(|world, anchors: Mut<Anchors>| {
                world.resource_mut::<Assets<ModelMaterial>>().add(in_order(
                    StandardMaterial::default(),
                    &anchors,
                    crate::models::Pass::Tested,
                ))
            });

        let vision_bearer = app
            .world_mut()
            .spawn(Skin::new(
                Overlay::Vision("GRN_SHADETEXTURE07"),
                f32::INFINITY,
            ))
            .id();
        let mesh_with_layer = app
            .world_mut()
            .spawn((
                ChildOf(vision_bearer),
                Mesh3d(Handle::default()),
                MeshMaterial3d(mat.clone()),
                MeshTag::new(0),
                Visibility::default(),
                RenderLayers::layer(0),
            ))
            .id();
        let mesh_default_layer = app
            .world_mut()
            .spawn((
                ChildOf(vision_bearer),
                Mesh3d(Handle::default()),
                MeshMaterial3d(mat.clone()),
                MeshTag::new(0),
                Visibility::default(),
            ))
            .id();
        let timed_bearer = app.world_mut().spawn(Skin::new(Overlay::Lava, 5.0)).id();
        app.world_mut().spawn((
            ChildOf(timed_bearer),
            Mesh3d(Handle::default()),
            MeshMaterial3d(mat),
            MeshTag::new(0),
            Visibility::default(),
        ));

        app.update();
        assert_eq!(
            app.world().get::<RenderLayers>(mesh_with_layer),
            Some(&RenderLayers::layer(crate::iso::UNTINTED))
        );
        assert_eq!(
            app.world().get::<RenderLayers>(mesh_default_layer),
            Some(&RenderLayers::layer(crate::iso::UNTINTED))
        );

        // Pause the game: real clock advances vision pulse while timed skin's `left` stays fixed.
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
        let left_at_pause = app.world().get::<Skin>(timed_bearer).unwrap().left;
        let worn_handle = app.world().get::<Skin>(vision_bearer).unwrap().worn[0].clone();

        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_millis(250));
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_millis(250));
        app.update();

        let now = app.world().resource::<Time<Real>>().elapsed_secs_f64();
        let expected = grey(Overlay::Vision("GRN_SHADETEXTURE07"), f32::INFINITY, now);
        let actual = app
            .world()
            .resource::<Assets<ModelMaterial>>()
            .get(&worn_handle)
            .unwrap()
            .base
            .base_color;
        assert_eq!(actual, expected);
        assert_eq!(
            app.world().get::<Skin>(timed_bearer).unwrap().left,
            left_at_pause
        );

        // Undressing restores each mesh's original `RenderLayers`.
        let mut skin = app
            .world_mut()
            .entity_mut(vision_bearer)
            .take::<Skin>()
            .unwrap();
        let mut commands = app.world_mut().commands();
        skin.undress(&mut commands);
        app.world_mut().flush();
        assert_eq!(
            app.world().get::<RenderLayers>(mesh_with_layer),
            Some(&RenderLayers::layer(0))
        );
        assert_eq!(app.world().get::<RenderLayers>(mesh_default_layer), None);
    }

    #[test]
    fn dress_skips_fringe_and_with_effect_for_worn_and_added_overlays() {
        use bevy::asset::AssetApp;
        use bevy::render::storage::ShaderBuffer;

        // docs/re/drawing.md, "The visions" (`0x44A9D0`, `0x40C320`): neither worn overlays
        // (`Vision`, `Water`, `Stone`) nor added overlays (`Lava`) duplicate `Fringe` or
        // `WithEffect` children; worn overlays hide them from all render layers and restore on
        // `undress`.
        let (_dir, data) = stub_skin_data("fringe-effect");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ShaderBuffer>()
            .init_asset::<ModelMaterial>()
            .init_resource::<Anchors>()
            .insert_resource(data)
            .add_systems(Update, dress);
        let mat = app
            .world_mut()
            .resource_scope(|world, anchors: Mut<Anchors>| {
                world.resource_mut::<Assets<ModelMaterial>>().add(in_order(
                    StandardMaterial::default(),
                    &anchors,
                    crate::models::Pass::Tested,
                ))
            });

        for overlay in [
            Overlay::Vision("GRN_SHADETEXTURE07"),
            Overlay::Water,
            Overlay::Stone,
            Overlay::Lava,
        ] {
            let bearer = app.world_mut().spawn(Skin::new(overlay, 5.0)).id();
            let base = app
                .world_mut()
                .spawn((
                    ChildOf(bearer),
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(mat.clone()),
                    MeshTag::new(0),
                ))
                .id();
            let fringe = app
                .world_mut()
                .spawn((
                    ChildOf(bearer),
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(mat.clone()),
                    MeshTag::new(0),
                    crate::models::Fringe::for_test(),
                    RenderLayers::layer(0),
                ))
                .id();
            let effect = app
                .world_mut()
                .spawn((
                    ChildOf(bearer),
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(mat.clone()),
                    MeshTag::new(0),
                    crate::models::WithEffect::for_test(),
                ))
                .id();

            app.update();
            let skin = app.world().get::<Skin>(bearer).unwrap();
            if overlay.worn() {
                assert_eq!(skin.swapped.len(), 1, "{overlay:?}");
                assert_eq!(skin.swapped[0].0, base, "{overlay:?}");
                assert_eq!(
                    app.world().get::<RenderLayers>(fringe),
                    Some(&RenderLayers::none()),
                    "{overlay:?}"
                );
                assert_eq!(
                    app.world().get::<RenderLayers>(effect),
                    Some(&RenderLayers::none()),
                    "{overlay:?}"
                );
            } else {
                assert_eq!(skin.copies.len(), 1, "{overlay:?}");
                assert_eq!(
                    app.world()
                        .get::<ChildOf>(skin.copies[0])
                        .map(ChildOf::parent),
                    Some(base),
                    "{overlay:?}"
                );
                assert_eq!(
                    app.world().get::<RenderLayers>(fringe),
                    Some(&RenderLayers::layer(0)),
                    "{overlay:?}"
                );
                assert_eq!(app.world().get::<RenderLayers>(effect), None, "{overlay:?}");
            }

            let mut skin = app.world_mut().entity_mut(bearer).take::<Skin>().unwrap();
            let mut commands = app.world_mut().commands();
            skin.undress(&mut commands);
            app.world_mut().flush();
            assert_eq!(
                app.world().get::<RenderLayers>(fringe),
                Some(&RenderLayers::layer(0)),
                "{overlay:?} restore fringe"
            );
            assert_eq!(
                app.world().get::<RenderLayers>(effect),
                None,
                "{overlay:?} restore effect"
            );
            app.world_mut().despawn(bearer);
        }
    }

    #[test]
    fn bloodlines_tints_base_material_and_restores_on_undress() {
        use bevy::asset::AssetApp;
        use bevy::render::storage::ShaderBuffer;

        // docs/re/drawing.md, "The models' light" & docs/re/effects.md, "The light strikes"
        // (`0x44AA8E`, `0x642910`): overlay state 11 tints base and fringe meshes by
        // `(0.6, 0.6, 0.3)` alongside the additive `FX_BLOODLINES` copy without mutating the
        // shared original material, and restores the original material on `undress`.
        let (_dir, data) = stub_skin_data("bloodlines-tint");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ShaderBuffer>()
            .init_asset::<ModelMaterial>()
            .init_resource::<Anchors>()
            .insert_resource(data)
            .add_systems(Update, dress);
        let original = app
            .world_mut()
            .resource_scope(|world, anchors: Mut<Anchors>| {
                world.resource_mut::<Assets<ModelMaterial>>().add(in_order(
                    StandardMaterial::default(),
                    &anchors,
                    crate::models::Pass::Tested,
                ))
            });

        let bearer = app
            .world_mut()
            .spawn(Skin::new(Overlay::Bloodlines, 0.0))
            .id();
        let base = app
            .world_mut()
            .spawn((
                ChildOf(bearer),
                Mesh3d(Handle::default()),
                MeshMaterial3d(original.clone()),
                MeshTag::new(0),
                Visibility::default(),
            ))
            .id();
        let fringe = app
            .world_mut()
            .spawn((
                ChildOf(bearer),
                Mesh3d(Handle::default()),
                MeshMaterial3d(original.clone()),
                MeshTag::new(0),
                Visibility::default(),
                crate::models::Fringe::for_test(),
            ))
            .id();

        app.update();

        let skin = app.world().get::<Skin>(bearer).unwrap();
        assert_eq!(skin.copies.len(), 1);
        assert_eq!(skin.swapped.len(), 2);
        let copy = skin.copies[0];
        let base_mat = app
            .world()
            .get::<MeshMaterial3d<ModelMaterial>>(base)
            .unwrap()
            .0
            .clone();
        let fringe_mat = app
            .world()
            .get::<MeshMaterial3d<ModelMaterial>>(fringe)
            .unwrap()
            .0
            .clone();
        assert_ne!(base_mat.id(), original.id());
        assert_eq!(base_mat.id(), fringe_mat.id());
        let materials = app.world().resource::<Assets<ModelMaterial>>();
        let tinted = materials.get(&base_mat).unwrap().base.base_color.to_srgba();
        assert!((tinted.red - 0.6).abs() < 1e-6);
        assert!((tinted.green - 0.6).abs() < 1e-6);
        assert!((tinted.blue - 0.3).abs() < 1e-6);
        assert_eq!(
            materials.get(&original).unwrap().base.base_color,
            Color::WHITE
        );

        let mut skin = app.world_mut().entity_mut(bearer).take::<Skin>().unwrap();
        let mut commands = app.world_mut().commands();
        skin.undress(&mut commands);
        app.world_mut().flush();
        assert!(app.world().get_entity(copy).is_err());
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<ModelMaterial>>(base)
                .unwrap()
                .0
                .id(),
            original.id()
        );
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<ModelMaterial>>(fringe)
                .unwrap()
                .0
                .id(),
            original.id()
        );
    }

    fn set_26_dark_elf() -> (crate::hero::Hero, crate::fight::Holding) {
        let mut hero = crate::hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = opensacred_rules::ways::DARK_ELF;
        let worn = opensacred_rules::set_bonuses::Worn::of((1..=7).map(|id| (id, 26)));
        let holding = crate::fight::Holding(opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::stats(
                &worn,
                opensacred_rules::drops::Difficulty::Bronze,
                false,
            ),
            ..Default::default()
        });
        (hero, holding)
    }

    #[test]
    fn hidden_by_set_clears_when_dark_elf_falls_or_dies() {
        let (hero_res, holding) = set_26_dark_elf();
        let mut app = App::new();
        app.insert_resource(hero_res)
            .add_systems(Update, hidden_by_set);
        let hero = app
            .world_mut()
            .spawn((crate::hero::Body::standing(), holding))
            .id();

        app.update();
        let skin = app.world().get::<Skin>(hero).expect("hidden by set 26");
        assert_eq!((skin.overlay, skin.held), (Overlay::Water, true));

        // Falling clears set 26's held water look and keeps it off while fallen.
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::hero::Fallen::now());
        app.update();
        assert!(app.world().get::<Skin>(hero).is_none());
        app.update();
        assert!(app.world().get::<Skin>(hero).is_none());

        // Rising restores hiding; `Dies` clears it as well.
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::hero::Fallen>();
        app.update();
        assert!(app.world().get::<Skin>(hero).is_some_and(|s| s.held));
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::npcs::Dies::unkilled());
        app.update();
        assert!(app.world().get::<Skin>(hero).is_none());
    }

    #[test]
    fn hidden_by_set_preserves_ticks_and_restores_underlying_skin() {
        let (hero_res, holding) = set_26_dark_elf();
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Time<Real>>()
            .init_resource::<Assets<ModelMaterial>>()
            .insert_resource(hero_res)
            .add_systems(Update, (hidden_by_set, run).chain());
        let hero = app
            .world_mut()
            .spawn((
                crate::hero::Body::standing(),
                holding,
                Skin::new(Overlay::Stone, 10.0),
            ))
            .id();

        // Set 26 covers `Overlay::Stone` with `Overlay::Water` without discarding it.
        app.update();
        let skin = app.world().get::<Skin>(hero).unwrap();
        assert_eq!((skin.overlay, skin.held), (Overlay::Water, true));

        // Advance time by 3 s while hidden: `Overlay::Stone` keeps ticking down underneath.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(3));
        app.update();
        let skin = app.world().get::<Skin>(hero).unwrap();
        assert_eq!((skin.overlay, skin.held), (Overlay::Water, true));
        assert!((app.world().get::<HiddenUnder>(hero).unwrap().left - 7.0).abs() < 1e-4);

        // Entering combat clears hiding and restores `Overlay::Stone` with its ticked-down timer.
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::attack::Striking::stand_in());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::ZERO);
        app.update();
        let restored = app.world().get::<Skin>(hero).expect("stone restored");
        assert_eq!((restored.overlay, restored.held), (Overlay::Stone, false));
        assert!((restored.left - 7.0).abs() < 1e-4);
        assert!(app.world().get::<HiddenUnder>(hero).is_none());

        // Hide again and let the remaining 7 s expire underneath: unhiding leaves no skin.
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::attack::Striking>();
        app.update();
        assert!(app.world().get::<Skin>(hero).is_some_and(|s| s.held));
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(8));
        app.update();
        assert!(app.world().get::<HiddenUnder>(hero).is_none());
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::attack::Striking::stand_in());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::ZERO);
        app.update();
        assert!(app.world().get::<Skin>(hero).is_none());
    }

    #[test]
    fn ask_does_not_leak_skin_over_active_set_26_hide() {
        let (hero_res, holding) = set_26_dark_elf();
        let mut app = App::new();
        app.insert_resource(hero_res)
            .add_systems(Update, (hidden_by_set, ask).chain());
        let hero = app
            .world_mut()
            .spawn((crate::hero::Body::standing(), holding))
            .id();

        app.update();
        assert_eq!(
            app.world().get::<Skin>(hero).map(|s| (s.overlay, s.held)),
            Some((Overlay::Water, true))
        );

        // Asking for `Overlay::Stone` while hidden must not leak onto `Skin` on any frame.
        app.world_mut()
            .entity_mut(hero)
            .insert(Asked(Overlay::Stone, 10.0));
        app.update();
        assert_eq!(
            app.world().get::<Skin>(hero).map(|s| (s.overlay, s.held)),
            Some((Overlay::Water, true))
        );
        assert!(app.world().get::<Asked>(hero).is_none());
        app.update();
        assert_eq!(
            app.world().get::<Skin>(hero).map(|s| (s.overlay, s.held)),
            Some((Overlay::Water, true))
        );

        // Once hiding ends, `Overlay::Stone` surfaces cleanly.
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::attack::Striking::stand_in());
        app.update();
        let restored = app.world().get::<Skin>(hero).expect("stone restored");
        assert_eq!((restored.overlay, restored.held), (Overlay::Stone, false));
        assert!((restored.left - 10.0).abs() < 1e-4);
    }
}
