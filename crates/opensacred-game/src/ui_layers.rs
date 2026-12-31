//! The interface's layers (docs/decisions/interface.md, "Interface assembled at the original's
//! pixels"): the pieces of the interface that the original draws at 1024 × 768 one to one are
//! assembled at the original's pixels, one to one, by cameras of their own into pictures, and
//! each picture is drawn in the window, scaled and filtered once. Drawn each on its own, scaled
//! by a fraction and filtered, the pieces left lines at their joins, so only the assembled
//! composite is filtered.
//!
//! A piece is an image or a background of the interface. The nodes stay where they are: their
//! layout, their pointer's events, their texts and their colours are the window's, and the
//! modules that set them see their own. What draws at the window's pixels still draws there, in
//! the order the interface stacks it: a text's glyphs, a material's node ([`Native`]: the heroes'
//! figures, the glows), a camera's picture (the items' models, the menus' water), an image that a
//! band would show less of ([`sharper_apart`]: the compass's needle, the day's disc), a border, a
//! shadow, a gradient. So each stacking context (a root, or a subtree raised by a `GlobalZIndex`
//! of its own) is cut into bands at what draws at the window's pixels, a text only where a later
//! piece of its band covers its glyphs (#3997), and each band of two pieces or more takes a
//! picture: a mirror of its root's tree under its camera, laid out by the
//! same styles at the original's pixels, draws the band's pieces, and its picture is drawn in the
//! window where the band's first piece stacks ([`composites`]). The window's own drawing of those
//! pieces is left out as Bevy extracts the interface ([`hide`]), from a band's second frame on:
//! in its first its camera draws its first picture, and the pieces that another band drew the
//! frame before stay that band's for it ([`keeper`], #3985), the native nodes that cut them off
//! left out of the window's drawing for it ([`Withheld`], #3993). A band's camera draws only in
//! the frames after its mirror or an image of it changed, its picture kept between ([`drawing`],
//! #2661).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::asset::{AssetEvent, AssetId, embedded_asset};
use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::camera::{CameraUpdateSystems, CompositingSpace, ImageRenderTarget, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendState, PipelineCache, RenderPipelineDescriptor, TextureFormat,
};
use bevy::render::sync_world::MainEntity;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;
use bevy::text::TextLayoutInfo;
use bevy::ui::{
    BackgroundGradient, BorderGradient, CalculatedClip, ComputedNode, UiGlobalTransform, UiSystems,
    UiTargetCamera,
};
use bevy::ui_render::prelude::{MaterialNode, UiMaterial, UiMaterialPlugin};
use bevy::ui_render::ui_material::UiMaterialKey;
use bevy::ui_render::{
    ExtractedUiItem, ExtractedUiMaterialNodes, ExtractedUiNodes, NodeType, RenderUiSystems,
};
use bevy::window::PrimaryWindow;

/// The shader of [`Picture`], embedded in the binary.
const SHADER: &str = "embedded://opensacred_game/layer.wesl";

/// The pieces a band must draw for a picture of its own: one alone has no joins.
const LEAST_PIECES: usize = 2;

/// The layers' cameras' order, before the world's (0): each picture is drawn in the frame that
/// assembles it.
const ORDER: isize = -100;

/// The render layer of the layers' cameras, which no entity of the world is on: they draw the
/// interface alone.
const LAYER: usize = 31;

/// The frames a band's camera draws after a change of its mirror: the change's own and two more,
/// as the render world runs a frame behind and an image may come in a frame after its node.
const FRAMES: u8 = 3;

/// Maximum unmatched mirror nodes kept in a band's pool before evicting the oldest.
const MAX_POOLED: usize = 64;

/// A node of the interface that draws at the window's pixels where the interface stacks it,
/// between the bands: a material's, made [`Native`] by [`NativeMaterialPlugin`].
#[derive(Component)]
pub struct Native;

/// Bevy's plugin of the interface's material `M`, whose nodes draw at the window's pixels
/// ([`Native`]): every material of the interface is added through it.
pub struct NativeMaterialPlugin<M>(PhantomData<M>);

impl<M> Default for NativeMaterialPlugin<M> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<M: UiMaterial> Plugin for NativeMaterialPlugin<M>
where
    M::Data: PartialEq + Eq + Hash + Clone,
{
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<M>::default())
            .add_observer(native_material::<M>);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(
                ExtractSchedule,
                withhold::<M>.after(RenderUiSystems::ExtractBackgrounds),
            );
        }
    }
}

/// Makes a node of the material `M` [`Native`].
fn native_material<M: UiMaterial>(added: On<Add<MaterialNode<M>>>, mut commands: Commands) {
    commands.entity(added.entity).insert(Native);
}

/// A band's picture on the window: its sRGB values, premultiplied (`layer.wesl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Picture {
    #[texture(0)]
    picture: Handle<Image>,
}

impl UiMaterial for Picture {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, _key: UiMaterialKey<Self>) {
        let target = descriptor
            .fragment
            .as_mut()
            .and_then(|fragment| fragment.targets.first_mut())
            .and_then(Option::as_mut);
        if let Some(target) = target {
            target.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        }
    }
}

/// The node in the window that draws a band's picture.
#[derive(Component)]
pub(crate) struct Composite;

/// A node of a band's mirror.
#[derive(Component)]
struct Mirror;

/// A band's parts: its camera, its picture and the material that draws it, the frame its
/// mirror lies in (the window's size in the original's pixels, under the camera), the mirror of
/// its tree's root in the frame, the node that shows the picture in the window, the window's size
/// the picture was made for and the interface's scale its camera's target was given, the mirror
/// of each node of its root's tree, whether the mirror took new nodes this frame, the frames
/// since the parts were made, whether their picture is trusted: the window leaves the band's
/// pieces to it only then ([`ready`]), what its pieces show ([`Signature`]), the frames its
/// camera has still to draw after a change ([`drawing`]), the images its mirror shows, its
/// mirror's nodes in its tree's order but the root's, the nodes a tree made anew takes first
/// ([`retree`]), the hidden node that keeps the nodes no tree takes, with them, whether its tree
/// was made anew this frame, whether its root mirror has synced its tree's style since [`make`]
/// or [`retree`], and whether its camera was held back the last frame ([`drawing`]).
struct Parts {
    camera: Entity,
    picture: Handle<Image>,
    material: Handle<Picture>,
    frame: Entity,
    root: Entity,
    composite: Entity,
    whole: Vec2,
    scale: f32,
    mirrors: HashMap<Entity, Entity>,
    grown: bool,
    age: u32,
    ready: bool,
    signature: Signature,
    left: u8,
    images: HashSet<AssetId<Image>>,
    order: Vec<Entity>,
    spare: VecDeque<Entity>,
    pool: Entity,
    pooled: Vec<Entity>,
    anew: bool,
    root_synced: bool,
    held_back: bool,
    blank: bool,
}

/// What a band's pieces show: each image and its part, by which a band of this frame that takes
/// the parts of one gone is told alike enough for the gone one's picture to stand for its own in
/// its first frame ([`alike`]).
type Signature = HashSet<(AssetId<Image>, [u32; 4])>;

/// The [`Signature`] of `pieces`.
fn signature(pieces: &[Entity], looks: &Query<LookData, Own>) -> Signature {
    pieces
        .iter()
        .filter_map(|&piece| {
            let (_, _, _, image, ..) = looks.get(piece).ok()?;
            let image = image?;
            let rect = image.rect.map_or([0; 4], |rect| {
                [rect.min.x, rect.min.y, rect.max.x, rect.max.y].map(f32::to_bits)
            });
            Some((image.image.id(), rect))
        })
        .collect()
}

/// Whether two bands show the same images, nine in ten of them or more: the quest book made anew
/// as its page changes (#2642), not the inventory that opens as a band of the bar ends (#2640).
fn alike(one: &Signature, other: &Signature) -> bool {
    let shared = one.intersection(other).count();
    shared * 10 >= one.len().max(other.len()) * 9
}

/// A band: the root of its stacking context's tree, the piece the interface stacks first, its
/// pieces and its parts.
struct Band {
    tree: Entity,
    anchor: Entity,
    pieces: HashSet<Entity>,
    parts: Parts,
}

/// Whether Bevy's render pipelines had all been made as the last frame's drawing ended ([`settle`]),
/// shared by the render world and the main world; the items' pictures read it too
/// (`item_pictures`).
#[derive(Resource, Clone, Default)]
pub(crate) struct Settled(Arc<AtomicBool>);

impl Settled {
    /// Whether every render pipeline had been made as the last frame's drawing ended.
    pub(crate) fn made(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Tells whether every render pipeline was made, as [`settle`] does.
    #[cfg(test)]
    pub(crate) fn tell(&self, made: bool) {
        self.0.store(made, Ordering::Relaxed);
    }
}

/// Whether a band's picture is trusted, its parts' readiness kept once given: from the parts'
/// second frame, as a camera draws new nodes from their second frame on (#2642), and only once no
/// pipeline was left to make as the last frame was drawn, as a pipeline still being compiled
/// draws nothing (#2640: at the start, the logos' black screen's band drew nothing while its
/// camera's and its picture's pipelines were compiled, and the menu showed through).
fn ready(parts: &mut Parts, settled: bool) -> bool {
    if !parts.ready && parts.age >= 1 && settled {
        parts.ready = true;
    }
    parts.age = parts.age.saturating_add(1);
    parts.ready
}

/// The bands by their stacking context and their place among its bands.
#[derive(Resource, Default)]
struct Layers(HashMap<(Entity, usize), Band>);

/// The pieces that the bands draw, which the window leaves out ([`hide`]), each by its band's key.
#[derive(Resource, Default)]
struct Hidden(HashMap<Entity, (Entity, usize)>);

/// The band that keeps drawing `piece` of a band of the tree `tree` whose picture is not trusted
/// yet: the one that drew it the frame before (`drew`), where that one is trusted this frame and
/// of the same tree (`trusted`, each trusted band's tree). A native node that comes between a
/// band's pieces (a control's glow under the pointer) cuts the band in two, and the pieces after
/// it make a band of parts made anew, whose picture is trusted only from its second frame on
/// ([`ready`]): the window drew them itself in the first, each scaled apart, a frame of them
/// unfiltered (#3985). Kept by their band till then, they stack under the native node, and the new
/// band's picture leaves them out: shown over the band's, it drew them twice, their shadows
/// darker, in the frames the new band still waited for a pipeline (seen at a run's first glow).
/// Its camera draws them as they come back to it, in the frame they leave the band, as a band's
/// colours changed are drawn.
fn keeper(
    piece: Entity,
    tree: Entity,
    drew: &HashMap<Entity, (Entity, usize)>,
    trusted: &HashMap<(Entity, usize), Entity>,
) -> Option<(Entity, usize)> {
    let key = *drew.get(&piece)?;
    (trusted.get(&key) == Some(&tree)).then_some(key)
}

/// The native nodes left out of the window's drawing this frame: those that cut a band whose
/// pieces another band keeps ([`keeper`]) from that band, which draws them under the nodes for
/// that frame. A control's glow coming over the quest book's tabs spread over the parchment for a
/// frame, the parchment's pieces kept by the band before the glow (#3993); withheld, the glow
/// shows from the frame after, where it stacks.
#[derive(Resource, Default)]
struct Withheld(HashSet<Entity>);

/// The native nodes of `stack` (a stacking context's nodes and their looks in the order the
/// interface stacks them) just before `first`, back to the piece before them: those that cut
/// `first`'s band from the one before it.
fn natives_before(stack: &[(Entity, Look)], first: Entity) -> Vec<Entity> {
    let Some(at) = stack.iter().position(|&(entity, _)| entity == first) else {
        return Vec::new();
    };
    stack[..at]
        .iter()
        .rev()
        .take_while(|&&(_, look)| look != Look::Piece)
        .filter(|&&(_, look)| look == Look::Native)
        .map(|&(entity, _)| entity)
        .collect()
}

/// The nodes of the interface, not the layers' own.
type Own = (With<Node>, Without<Composite>, Without<Mirror>);

/// The roots of the window's interface: nodes of no parent that no camera of their own draws.
type Roots = (With<Node>, Without<ChildOf>, Without<UiTargetCamera>);

/// What the bands read of a text: its glyphs and where its node lies ([`glyphs_area`]).
type TextData = (
    Ref<'static, TextLayoutInfo>,
    Ref<'static, ComputedNode>,
    Ref<'static, UiGlobalTransform>,
);

/// What a band's picture's node reads of the node it lies in, and of the piece it lies before.
type HostData = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    Option<&'static Children>,
    Option<&'static ChildOf>,
    &'static ZIndex,
);

/// The window's interface's tree, as the layers read it.
#[derive(SystemParam)]
struct Tree<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    parents: Query<'w, 's, &'static ChildOf>,
    nodes: Query<'w, 's, (&'static ZIndex, &'static Visibility, &'static UiTransform), Own>,
    raised: Query<'w, 's, (), With<GlobalZIndex>>,
}

/// Linear part (`rotation * scale`) of a [`UiTransform`].
fn linear_of(transform: &UiTransform) -> Mat2 {
    Mat2::from(transform.rotation) * Mat2::from_diagonal(transform.scale)
}

/// Whether a node of `visibility` shows, its parent shown or not: told from the tree as it stands,
/// where Bevy's `InheritedVisibility` of a node spawned this frame comes later in `PostUpdate`
/// (#2642).
fn shown(visibility: Visibility, parent: bool) -> bool {
    match visibility {
        Visibility::Visible => true,
        Visibility::Hidden => false,
        Visibility::Inherited => parent,
    }
}

impl Tree<'_, '_> {
    /// The nodes of the stacking context of `context`, its parent shown or not and its inherited
    /// linear transform, in the order the interface stacks them, each with whether it shows and
    /// its composed linear transform: each node before its children, the children by their
    /// `ZIndex`, in their order where it is the same (`bevy_ui`'s `ui_stack_system`); the subtrees
    /// raised by a `GlobalZIndex` of their own go into `raised` with their parents' showing and
    /// linear transform, contexts of their own.
    fn stacked(
        &self,
        (context, parent, parent_linear): (Entity, bool, Mat2),
        nodes: &mut Vec<(Entity, bool, Mat2)>,
        raised: &mut Vec<(Entity, bool, Mat2)>,
    ) {
        let Ok((_, &visibility, transform)) = self.nodes.get(context) else {
            return;
        };
        let showing = shown(visibility, parent);
        let linear = parent_linear * linear_of(transform);
        nodes.push((context, showing, linear));
        let Ok(children) = self.children.get(context) else {
            return;
        };
        let mut children: Vec<(i32, Entity)> = children
            .iter()
            .filter_map(|child| self.nodes.get(child).ok().map(|(z, ..)| (z.0, child)))
            .collect();
        children.sort_by_key(|&(z, _)| z);
        for (_, child) in children {
            if self.raised.contains(child) {
                raised.push((child, showing, linear));
            } else {
                self.stacked((child, showing, linear), nodes, raised);
            }
        }
    }

    /// The nodes of the tree of `root`, each before its children, in their order.
    fn all(&self, root: Entity) -> Vec<Entity> {
        let mut found = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if !self.nodes.contains(entity) {
                continue;
            }
            found.push(entity);
            if let Ok(children) = self.children.get(entity) {
                stack.extend(children.iter().rev());
            }
        }
        found
    }
}

/// What a node of the interface draws, as the layers see it.
type LookData = (
    &'static Node,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    Option<&'static ImageNode>,
    &'static BackgroundColor,
    &'static BorderColor,
    Has<Native>,
    (
        Has<BoxShadow>,
        Has<BackgroundGradient>,
        Has<BorderGradient>,
        Has<Outline>,
    ),
);

/// A node's [`LookData`] as a query gives it.
type Looked<'a> = (
    &'a Node,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    Option<&'a ImageNode>,
    &'a BackgroundColor,
    &'a BorderColor,
    bool,
    (bool, bool, bool, bool),
);

/// What a node draws: pieces for a band, something at the window's pixels, or neither.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Look {
    Piece,
    Native,
    Neither,
}

/// Whether a band would lose what the window's pixels show of an image: turned or scaled with its
/// node or one about it (`UiTransform`: the compass's needle, the day's disc), or drawn smaller
/// than its part of its texture, either way resampled at the original's pixels. An image
/// stretched over a node larger than its part (a button's middle) loses nothing: a band
/// magnifies it as the window would, and keeps its joins.
fn sharper_apart(
    image: &ImageNode,
    (node, computed, transform, linear): (&Node, &ComputedNode, &UiGlobalTransform, Mat2),
    textures: &Assets<Image>,
) -> bool {
    if !transform.matrix2.abs_diff_eq(Mat2::IDENTITY, 1e-4)
        || !linear.abs_diff_eq(Mat2::IDENTITY, 1e-4)
    {
        return true;
    }
    let texels = match image.rect {
        Some(rect) => rect.size(),
        None => match textures.get(&image.image) {
            Some(texture) => texture.size_f32(),
            None => return false,
        },
    };
    // The size its style gives in the original's pixels, which the layout gives it: weighed as
    // well as the last layout's, which a node whose part and size change together (the health's
    // ring's red part as it fills) has not caught up with in that frame, its new part read as
    // drawn smaller for a frame, and the portrait's bands cut otherwise for it (#2720).
    let styled = match (node.width, node.height) {
        (Val::Px(width), Val::Px(height)) if width > 0.0 && height > 0.0 => {
            Some(Vec2::new(width, height))
        }
        _ => None,
    };
    let smaller = |size: Vec2| (texels - size).max_element() > 0.5;
    if computed.unrounded_size == Vec2::ZERO {
        // Not laid out yet, spawned this frame: of its style's size, else taken as one to one
        // until the layout tells. Taken as one to one, a field's end narrower than its part (the
        // saves' window's) joined the bands about it in its first frame, and the window's rows
        // made anew ended those bands for a frame (#2668).
        return styled.is_some_and(smaller);
    }
    smaller(computed.unrounded_size * computed.inverse_scale_factor()) && styled.is_none_or(smaller)
}

/// What a node of the interface draws: a piece, an image or a background shown; something at the
/// window's pixels, a material's, a camera's picture (of `pictures`), an image
/// [`sharper_apart`], a shadow, a gradient, an outline or a border, whatever else it draws;
/// neither, a text's glyphs alone, a node hidden (not `showing`) or of nothing shown.
fn look(
    (node, computed, transform, image, background, border, native, others): Looked<'_>,
    (showing, linear): (bool, Mat2),
    (pictures, textures): (&HashSet<AssetId<Image>>, &Assets<Image>),
) -> Look {
    if !showing {
        return Look::Neither;
    }
    let (shadow, gradient, border_gradient, outline) = others;
    let bordered = node.border != UiRect::ZERO
        && [border.top, border.right, border.bottom, border.left]
            .iter()
            .any(|colour| colour.alpha() > 0.0);
    let image = image.filter(|image| image.color.alpha() > 0.0);
    let apart = image.is_some_and(|image| {
        pictures.contains(&image.image.id())
            || sharper_apart(image, (node, computed, transform, linear), textures)
    });
    if native || shadow || gradient || border_gradient || outline || bordered || apart {
        return Look::Native;
    }
    if image.is_some() || background.0.alpha() > 0.0 {
        Look::Piece
    } else {
        Look::Neither
    }
}

/// The pictures that cameras draw into, which an image draws at the window's pixels: the items'
/// models, the menus' water.
fn camera_pictures<'a>(targets: impl Iterator<Item = &'a RenderTarget>) -> HashSet<AssetId<Image>> {
    targets
        .filter_map(|target| match target {
            RenderTarget::Image(target) => Some(target.handle.id()),
            _ => None,
        })
        .collect()
}

/// A node of a stacking context as [`cut`] reads it: what it draws, where it shows, and where its
/// text's glyphs show where it shows any, in the window's pixels.
#[derive(Clone, Copy)]
struct Stacked {
    entity: Entity,
    look: Look,
    area: Rect,
    glyphs: Option<Rect>,
}

/// What `clip` shows of `area`, in the window's pixels: an empty rectangle where it shows none of
/// it. The quest book's picture is a grid of tiles of 256 pixels that its window clips, which
/// taken whole lay over the book's titles.
fn clipped(area: Rect, clip: Option<&CalculatedClip>) -> Rect {
    let Some(clip) = clip else {
        return area;
    };
    let Some(rects) = clip.rects() else {
        return Rect::default();
    };
    rects.iter().fold(area, |shown, clip| {
        let back = clip.world_to_clip_local.inverse();
        shown.intersect(Rect::from_corners(
            back.transform_point2(clip.rect.min),
            back.transform_point2(clip.rect.max),
        ))
    })
}

/// Where the glyphs of a text show in the window's pixels, as far as its `clip` shows them; none
/// where it shows none.
fn glyphs_area(
    layout: &TextLayoutInfo,
    (computed, transform): (&ComputedNode, &UiGlobalTransform),
    clip: Option<&CalculatedClip>,
) -> Option<Rect> {
    let origin = computed.content_box().min;
    layout
        .glyphs
        .iter()
        .map(|glyph| {
            let drawn = Rect::from_center_size(
                transform.transform_point2(origin + glyph.position),
                glyph.atlas_info.rect.size(),
            );
            clipped(drawn, clip)
        })
        .filter(|shown| !shown.is_empty())
        .reduce(|one, other| one.union(other))
}

/// The bands of a stacking context's nodes in the order the interface stacks them: the runs of
/// pieces between the nodes that draw at the window's pixels, of [`LEAST_PIECES`] or more. A
/// text's glyphs draw at the window's pixels too, over a band's picture drawn where its first
/// piece stacks, so a band is also cut at a text whose glyphs a later piece of it covers, which
/// stacks over them: the difficulties' list over the choice of the hero's Import (#3997).
fn cut(nodes: impl IntoIterator<Item = Stacked>) -> Vec<Vec<Entity>> {
    let mut bands = Vec::new();
    let mut band: Vec<Entity> = Vec::new();
    // The glyphs that stack among the band's pieces: the count of its pieces before them, and
    // where they lie.
    let mut texts: Vec<(usize, Rect)> = Vec::new();
    let mut close = |run: Vec<Entity>| {
        if run.len() >= LEAST_PIECES {
            bands.push(run);
        }
    };
    for node in nodes {
        match node.look {
            Look::Piece => {
                let covered = texts
                    .iter()
                    .filter(|(_, glyphs)| !glyphs.intersect(node.area).is_empty())
                    .map(|&(at, _)| at)
                    .max();
                if let Some(at) = covered {
                    let rest = band.split_off(at);
                    close(std::mem::replace(&mut band, rest));
                    texts.retain_mut(|(before, _)| {
                        let after = *before > at;
                        *before = before.saturating_sub(at);
                        after
                    });
                }
                band.push(node.entity);
            }
            Look::Native => {
                close(std::mem::take(&mut band));
                texts.clear();
            }
            Look::Neither => {}
        }
        if let Some(glyphs) = node.glyphs
            && !band.is_empty()
        {
            texts.push((band.len(), glyphs));
        }
    }
    close(band);
    bands
}

/// The window's size in the original's pixels, and the interface's scale: the frames' size, and
/// the layers' cameras' scale.
fn window_size(window: &Window, scale: f32) -> (Vec2, f32) {
    let scale = scale.max(0.01);
    (Vec2::new(window.width(), window.height()) / scale, scale)
}

/// A band's picture's size for the window's `whole` size in the original's pixels: whole
/// pixels, a texel to an original's pixel.
fn picture_size(whole: Vec2) -> UVec2 {
    whole.ceil().as_uvec2().max(UVec2::ONE)
}

/// What a band's parts made for the window's size in the original's pixels and the interface's
/// scale of `made` need for `now`'s: a picture of the new size, and its camera's target at the new
/// scale. Two windows of one shape, 1,920 × 1,080 and 3,840 × 2,160 that F11 switches between,
/// have one size in the original's pixels and scales of their own, and a target left at the old
/// scale laid the mirror out twice or half its size (#2703).
fn refit((whole, scale): (Vec2, f32), now: (Vec2, f32)) -> (bool, bool) {
    (whole != now.0, scale != now.1)
}

/// A frame of `whole` size in the original's pixels, laying its root out as the window's
/// viewport lays out a root of its own (`bevy_ui`'s implicit viewport node).
fn frame_style(whole: Vec2) -> Node {
    Node {
        display: Display::Grid,
        width: Val::Px(whole.x),
        height: Val::Px(whole.y),
        align_items: AlignItems::Start,
        justify_items: JustifyItems::Start,
        ..default()
    }
}

/// A band's picture of `size`: its camera's last pass encodes the frame's values into it, and
/// `layer.wesl` reads them back texel by texel.
fn picture_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

/// The node that draws a band's picture of `material` in the window, at `place`.
fn composite_bundle(material: &Handle<Picture>, place: Node, z: ZIndex) -> impl Bundle {
    (
        Composite,
        MaterialNode(material.clone()),
        place,
        z,
        Pickable::IGNORE,
    )
}

/// A band's parts for the tree of `tree`, at the window's `whole` size in the original's pixels
/// and the interface's `scale`.
fn make(
    commands: &mut Commands,
    (pictures, materials): (&mut Assets<Image>, &mut Assets<Picture>),
    tree: Entity,
    (whole, scale): (Vec2, f32),
) -> Parts {
    let picture = pictures.add(picture_image(picture_size(whole)));
    let material = materials.add(Picture {
        picture: picture.clone(),
    });
    let camera = commands
        .spawn((
            Camera2d,
            Camera {
                order: ORDER,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::Image(ImageRenderTarget {
                handle: picture.clone(),
                scale_factor: 1.0 / scale,
            }),
            CompositingSpace::Srgb,
            RenderLayers::layer(LAYER),
            Msaa::Off,
            Tonemapping::None,
            DebandDither::Disabled,
            // A picture of its own, out of the queries of the world's camera (`iso::Eye`), which
            // take one, and of its zoom (#2639).
            crate::iso::Apart,
        ))
        .id();
    let frame = commands
        .spawn((frame_style(whole), UiTargetCamera(camera), Pickable::IGNORE))
        .id();
    let root = commands
        .spawn((Node::default(), Mirror, Pickable::IGNORE, ChildOf(frame)))
        .id();
    let pool = commands
        .spawn((
            Node {
                display: Display::None,
                ..default()
            },
            Mirror,
            Pickable::IGNORE,
            ChildOf(frame),
        ))
        .id();
    let composite = commands
        .spawn(composite_bundle(
            &material,
            Node::default(),
            ZIndex::default(),
        ))
        .id();
    Parts {
        camera,
        picture,
        material,
        frame,
        root,
        composite,
        whole,
        scale,
        mirrors: HashMap::from([(tree, root)]),
        grown: true,
        age: 0,
        ready: false,
        signature: Signature::new(),
        left: FRAMES,
        images: HashSet::new(),
        order: Vec::new(),
        spare: VecDeque::new(),
        pool,
        pooled: Vec::new(),
        anew: false,
        root_synced: false,
        held_back: false,
        blank: false,
    }
}

/// A band's parts given to the tree of `tree`, made anew whole or a band of another's that ended
/// this frame: its mirror's nodes, in their tree's order, and those its pool keeps are the new
/// tree's in its order ([`mirror`]), so that its camera draws the new tree's picture this frame,
/// as it draws a node from its second frame on (#2642: the quest book makes its root anew as its
/// page changes; #2705: the statistics window, as its hover does). They wait in
/// the pool till then, apart, so that the new tree's links never meet the old ones: a node laid
/// under one of its own old descendants made a loop, which the layout panicked at.
fn retree(commands: &mut Commands, parts: &mut Parts, tree: Entity) {
    parts.spare = parts
        .order
        .drain(..)
        .chain(parts.pooled.drain(..))
        .collect();
    let spare: Vec<Entity> = parts.spare.iter().copied().collect();
    commands.entity(parts.pool).add_children(&spare);
    parts.mirrors = HashMap::from([(tree, parts.root)]);
    parts.left = FRAMES;
    parts.anew = true;
    parts.root_synced = false;
    parts.blank = false;
}

/// How many nodes a band's mirror holds, its root's, its tree's and its pool's.
fn held(parts: &Parts) -> usize {
    1 + parts.order.len() + parts.pooled.len()
}

/// Despawns a band's parts: its camera, its frame with its mirror, its picture's node.
fn end(commands: &mut Commands, parts: &Parts) {
    commands.entity(parts.camera).try_despawn();
    commands.entity(parts.frame).try_despawn();
    commands.entity(parts.composite).try_despawn();
}

/// Cuts the shown interface's stacking contexts into their bands, makes the parts of the new and
/// ends those of the gone, keeps the pictures at the window's size, and hands the window's
/// drawing back the pieces that no band draws any longer.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system's parameters and local cache"
)]
fn bands(
    mut commands: Commands,
    (mut layers, mut hidden): (ResMut<Layers>, ResMut<Hidden>),
    (window, scale): (Query<&Window, With<PrimaryWindow>>, Res<UiScale>),
    roots: Query<Entity, Roots>,
    tree: Tree,
    looks: Query<LookData, Own>,
    (texts, clips): (Query<TextData, Own>, Query<Ref<CalculatedClip>, Own>),
    mut cameras: Query<(&mut RenderTarget, Option<&mut Projection>), With<Camera>>,
    (mut pictures, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<Picture>>),
    (settled, composites): (Res<Settled>, Query<(), With<Composite>>),
    (mut withheld, mut inherited): (
        ResMut<Withheld>,
        Query<&mut InheritedVisibility, With<Native>>,
    ),
    mut glyph_cache: Local<HashMap<Entity, (bool, Option<Rect>)>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let settled = settled.made();
    let (whole, scale) = window_size(window, scale.0);
    let native = camera_pictures(cameras.iter().map(|(target, _)| target));
    let mut found = Vec::new();
    // Each stacking context's nodes and their looks, for the natives that cut its bands.
    let mut stacks: HashMap<Entity, Vec<(Entity, Look)>> = HashMap::new();
    for root in &roots {
        if !tree.nodes.contains(root) {
            continue;
        }
        let mut contexts = vec![(root, true, Mat2::IDENTITY)];
        while let Some(context) = contexts.pop() {
            let mut stacked = Vec::new();
            tree.stacked(context, &mut stacked, &mut contexts);
            let nodes: Vec<Stacked> = stacked
                .into_iter()
                .map(|(entity, showing, linear)| {
                    let looked = looks.get(entity).ok();
                    let look = looked.map_or(Look::Neither, |data| {
                        look(data, (showing, linear), (&native, &pictures))
                    });
                    let clip = clips.get(entity).ok();
                    let clip_ref = clip.as_deref();
                    let area = looked.map_or(Rect::EMPTY, |(_, computed, transform, ..)| {
                        clipped(
                            Rect::from_center_size(transform.translation, computed.size()),
                            clip_ref,
                        )
                    });
                    let has_clip = clip.is_some();
                    let clip_changed = clip.as_ref().is_some_and(DetectChanges::is_changed);
                    let glyphs = if showing {
                        texts
                            .get(entity)
                            .ok()
                            .and_then(|(layout, computed, transform)| {
                                let stale = layout.is_changed()
                                    || computed.is_changed()
                                    || transform.is_changed()
                                    || clip_changed
                                    || glyph_cache
                                        .get(&entity)
                                        .is_none_or(|&(cached_clip, _)| cached_clip != has_clip);
                                if stale {
                                    let area =
                                        glyphs_area(&layout, (&computed, &transform), clip_ref);
                                    glyph_cache.insert(entity, (has_clip, area));
                                    area
                                } else {
                                    glyph_cache.get(&entity).and_then(|&(_, area)| area)
                                }
                            })
                    } else {
                        glyph_cache.remove(&entity);
                        None
                    };
                    Stacked {
                        entity,
                        look,
                        area,
                        glyphs,
                    }
                })
                .collect();
            for (index, pieces) in cut(nodes.iter().copied()).into_iter().enumerate() {
                found.push(((context.0, index), root, pieces));
            }
            stacks.insert(
                context.0,
                nodes.iter().map(|node| (node.entity, node.look)).collect(),
            );
        }
    }
    glyph_cache.retain(|&entity, _| texts.contains(entity));
    // The bands gone, their parts spare for the new ones of this frame.
    let wanted: HashSet<(Entity, usize)> = found.iter().map(|(key, ..)| *key).collect();
    let gone: Vec<(Entity, usize)> = layers
        .0
        .keys()
        .copied()
        .filter(|key| !wanted.contains(key))
        .collect();
    let mut spare: Vec<Parts> = gone
        .into_iter()
        .filter_map(|key| layers.0.remove(&key))
        .map(|band| band.parts)
        .collect();
    let mut drawn = HashMap::new();
    // The trusted bands' trees, and the pieces of the others by their trees.
    let mut trusted = HashMap::new();
    let mut untrusted = Vec::new();
    for (key, root, pieces) in found {
        let Some(&anchor) = pieces.first() else {
            continue;
        };
        let shows = signature(&pieces, &looks);
        // Whether the band's tree was made anew whole this frame (#2642).
        let mut anew = false;
        let band = match layers.0.entry(key) {
            Entry::Occupied(entry) => {
                let band = entry.into_mut();
                if band.tree != root {
                    anew = true;
                    retree(&mut commands, &mut band.parts, root);
                    band.tree = root;
                    if !alike(&band.parts.signature, &shows) {
                        band.parts.ready = false;
                        band.parts.age = 0;
                    }
                }
                band
            }
            Entry::Vacant(entry) => {
                // A band of the same images, else one whose mirror holds nodes enough for the new
                // tree, whose picture its camera then draws whole in its first frame (#2705: the
                // statistics window, whose images its hover changes).
                let needed = tree.all(root).len();
                let like = spare
                    .iter()
                    .position(|parts| alike(&parts.signature, &shows))
                    .or_else(|| spare.iter().position(|parts| held(parts) >= needed));
                let parts = match like {
                    Some(index) => {
                        anew = true;
                        let mut parts = spare.swap_remove(index);
                        retree(&mut commands, &mut parts, root);
                        parts
                    }
                    None => make(
                        &mut commands,
                        (&mut pictures, &mut materials),
                        root,
                        (whole, scale),
                    ),
                };
                entry.insert(Band {
                    tree: root,
                    anchor,
                    pieces: HashSet::new(),
                    parts,
                })
            }
        };
        band.anchor = anchor;
        band.pieces = pieces.into_iter().collect();
        band.parts.signature = shows;
        // A picture's node gone with its host's children (a window's rows made anew, #2668) is
        // made again in this frame ([`composites`]), and shows from its second frame on under a
        // host that stays (seen): the window draws the band's pieces itself in this frame, as it
        // does a new piece's. Under a host made anew with the whole tree (the quest book's, #2642)
        // it shows in its first, and the window's drawing would be a frame of the pieces apart
        // (#2675).
        let shown = anew || composites.contains(band.parts.composite);
        if ready(&mut band.parts, settled) && shown {
            drawn.extend(band.pieces.iter().map(|&piece| (piece, key)));
            trusted.insert(key, root);
        } else {
            untrusted.push((key, root, band.pieces.iter().copied().collect::<Vec<_>>()));
        }
        let parts = &mut band.parts;
        let (resized, rescaled) = refit((parts.whole, parts.scale), (whole, scale));
        if resized {
            parts.whole = whole;
            commands.entity(parts.frame).insert(frame_style(whole));
            let size = picture_size(whole);
            if let Err(error) = pictures.insert(&parts.picture, picture_image(size)) {
                warn!("ui layers: the picture at {size}: {error}");
            }
            // The material's bind group made again with the picture's new texture: an asset is
            // marked changed only as it is written.
            if let Some(mut material) = materials.get_mut(&parts.material) {
                material.picture = parts.picture.clone();
            }
        }
        if resized || rescaled {
            parts.scale = scale;
            parts.left = FRAMES;
            if let Ok((mut target, projection)) = cameras.get_mut(parts.camera) {
                *target = RenderTarget::Image(ImageRenderTarget {
                    handle: parts.picture.clone(),
                    scale_factor: 1.0 / scale,
                });
                // Bevy measures a camera's target again as its image, its window or its
                // projection changes, not its target alone (`camera_system`): a picture kept
                // whole, its new scale is told by its projection.
                if let Some(mut projection) = projection {
                    projection.set_changed();
                }
            }
        }
    }
    for parts in spare {
        end(&mut commands, &parts);
    }
    // The pieces of the bands not trusted yet that a trusted band drew, left to it (#3985), and
    // the natives that cut such a band withheld (#3993).
    let mut withholding = HashSet::new();
    for (own, tree, pieces) in untrusted {
        let mut kept = false;
        for piece in pieces {
            let Some(key) = keeper(piece, tree, &hidden.0, &trusted) else {
                continue;
            };
            let Some(band) = layers.0.get_mut(&key) else {
                continue;
            };
            band.pieces.insert(piece);
            drawn.insert(piece, key);
            kept = true;
            if let Some(band) = layers.0.get_mut(&own) {
                band.pieces.remove(&piece);
            }
        }
        if let (true, Some(band), Some(stack)) = (kept, layers.0.get(&own), stacks.get(&own.0)) {
            withholding.extend(natives_before(stack, band.anchor));
        }
    }
    for band in layers.0.values_mut() {
        if band.pieces.is_empty() {
            band.parts.blank = true;
        }
    }
    // The natives withheld the last frame and no longer, extracted again for the window to draw.
    for &entity in withheld.0.difference(&withholding) {
        if let Ok(mut visibility) = inherited.get_mut(entity) {
            visibility.set_changed();
        }
        if let Ok((_, _, _, _, background, ..)) = looks.get(entity) {
            commands.entity(entity).try_insert(*background);
        }
    }
    withheld.0 = withholding;
    // The pieces no band draws any longer, extracted again for the window to draw.
    for &entity in hidden.0.keys().filter(|entity| !drawn.contains_key(entity)) {
        if let Ok((_, _, _, _, background, ..)) = looks.get(entity) {
            commands.entity(entity).try_insert(*background);
        }
    }
    hidden.0 = drawn;
}

/// The mirror's style of an original: its own, a text's at the size its text took.
fn mirrored_style(node: &Node, text: bool, computed: &ComputedNode) -> Node {
    let mut style = node.clone();
    if text {
        let size = computed.unrounded_size * computed.inverse_scale_factor();
        style.width = Val::Px(size.x);
        style.height = Val::Px(size.y);
        style.min_width = Val::Auto;
        style.min_height = Val::Auto;
        style.max_width = Val::Auto;
        style.max_height = Val::Auto;
    }
    style
}

/// What a mirror copies of its original.
type OriginalData = (
    Ref<'static, Node>,
    Ref<'static, ComputedNode>,
    Has<Text>,
    Option<Ref<'static, ImageNode>>,
    &'static BackgroundColor,
    &'static Visibility,
    &'static ZIndex,
    &'static UiTransform,
    &'static ScrollPosition,
);

/// What a mirror keeps of its original.
type MirrorData = (
    &'static mut Node,
    Option<&'static mut ImageNode>,
    &'static mut BackgroundColor,
    Option<&'static Children>,
    &'static mut Visibility,
    &'static mut ZIndex,
    &'static mut UiTransform,
    &'static mut ScrollPosition,
);

/// Keeps `value` at `wanted`, marking it changed only when it is not: whether it was not.
fn keep<T: PartialEq>(mut value: Mut<T>, wanted: T) -> bool {
    let differs = *value != wanted;
    if differs {
        *value = wanted;
    }
    differs
}

/// Whether two images show alike: a module that writes its node's image every frame marks it
/// changed whatever it writes, as seven nodes of a game's bands were written (#2661).
fn same_image(one: &ImageNode, other: &ImageNode) -> bool {
    one.color == other.color
        && one.image.id() == other.image.id()
        && one.texture_atlas == other.texture_atlas
        && one.flip_x == other.flip_x
        && one.flip_y == other.flip_y
        && one.rect == other.rect
        && one.image_mode == other.image_mode
        && one.visual_box == other.visual_box
}

/// The nodes of `nodes` (a tree's, each before its children) that are of `pieces` or hold one: a
/// turn of another changes nothing that the band draws, as a turned piece draws at the window's
/// pixels ([`sharper_apart`]).
fn bearing(nodes: &[Entity], pieces: &HashSet<Entity>, tree: &Tree) -> HashSet<Entity> {
    let mut bearing = HashSet::new();
    for &node in nodes.iter().rev() {
        let holds = tree
            .children
            .get(node)
            .is_ok_and(|children| children.iter().any(|child| bearing.contains(&child)));
        if holds || pieces.contains(&node) {
            bearing.insert(node);
        }
    }
    bearing
}

/// The image a node shows and its part, by which a mirror's node is matched to a new node.
type Looks = (AssetId<Image>, Option<Rect>);

/// The [`Looks`] of `image`.
fn looks_of(image: &ImageNode) -> Looks {
    (image.image.id(), image.rect)
}

/// The [`Looks`] of the mirror's node `node`, none where it shows no image.
fn mirror_looks(mirrors: &Query<MirrorData, With<Mirror>>, node: Entity) -> Option<Looks> {
    mirrors
        .get(node)
        .ok()
        .and_then(|(_, image, ..)| image.map(looks_of))
}

/// Keeps each band's mirror of its root's tree: a node for each of the tree's, a spare one of the
/// band's ([`retree`]) or else spawned for the new and despawned for the gone, the spare ones no
/// node takes kept hidden in its pool, their styles, orders, visibility, turns, scrolls and images
/// the originals', and the colours of the band's pieces alone.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system keeps reusable scratch buffers in a grouped Local"
)]
fn mirror(
    mut commands: Commands,
    mut layers: ResMut<Layers>,
    tree: Tree,
    originals: Query<OriginalData, Without<Mirror>>,
    mut mirrors: Query<MirrorData, With<Mirror>>,
    (mut present, mut matched, mut wanted_children): (
        Local<HashSet<Entity>>,
        Local<HashMap<Entity, Entity>>,
        Local<Vec<Entity>>,
    ),
) {
    for band in layers.0.values_mut() {
        let mut grown = false;
        // Whether anything of the mirror changed: its camera then draws ([`drawing`], #2661).
        let mut changed = false;
        band.parts.images.clear();
        band.parts.order.clear();
        let nodes = tree.all(band.tree);
        present.clear();
        present.extend(nodes.iter().copied());
        let bearing = bearing(&nodes, &band.pieces, &tree);
        band.parts.mirrors.retain(|original, mirror| {
            let kept = present.contains(original);
            if !kept {
                commands.entity(*mirror).try_despawn();
                changed = true;
            }
            kept
        });
        // The new nodes of an image first take the spare or pooled nodes that show it as it is: an
        // image put on a node or changed on it shows from its second frame on (#2705).
        matched.clear();
        for &original in &nodes {
            if band.parts.mirrors.contains_key(&original) {
                continue;
            }
            let Some(wants) = originals
                .get(original)
                .ok()
                .and_then(|(_, _, _, image, ..)| image.map(|image| looks_of(&image)))
            else {
                continue;
            };
            let alike = |node: &Entity| mirror_looks(&mirrors, *node) == Some(wants);
            let (spare, pooled) = (&mut band.parts.spare, &mut band.parts.pooled);
            let node = match spare.iter().position(alike) {
                Some(at) => spare.remove(at),
                None => pooled
                    .iter()
                    .position(alike)
                    .map(|at| pooled.swap_remove(at)),
            };
            if let Some(node) = node {
                matched.insert(original, node);
            }
        }
        for &original in &nodes {
            let Ok((style, computed, text, image, background, visibility, z, turn, scroll)) =
                originals.get(original)
            else {
                continue;
            };
            let piece = band.pieces.contains(&original);
            let Parts {
                mirrors: kept,
                spare,
                pooled,
                images,
                order,
                root_synced,
                ..
            } = &mut band.parts;
            if let Some(image) = &image {
                images.insert(image.image.id());
            }
            let colour = |colour: Color| if piece { colour } else { Color::NONE };
            let existing = kept.contains_key(&original);
            let synced = existing && (original != band.tree || *root_synced);
            if original == band.tree {
                *root_synced = true;
            }
            // Else a node of an image takes a new node, and a node of none one that shows none,
            // the pool's first, so that the last tree's nodes that this one does not show as they
            // are wait there for a tree that does; else a new one. A node's image changed shows
            // from its second frame on, as a new node does: given to another image, the header
            // bar's node was not there for it as the statistics window came back from the
            // health's line, and the bar showed a frame late (#2706).
            let matched = matched.remove(&original);
            let unimaged = |node: &Entity| mirror_looks(&mirrors, *node).is_none();
            let affects = bearing.contains(&original)
                || (style.position_type == PositionType::Relative
                    && tree
                        .parents
                        .get(original)
                        .is_ok_and(|parent| bearing.contains(&parent.parent())));
            let mirror = *kept.entry(original).or_insert_with(|| {
                let taken = matched.or_else(|| {
                    if image.is_some() {
                        return None;
                    }
                    pooled
                        .iter()
                        .position(unimaged)
                        .map(|at| pooled.swap_remove(at))
                        .or_else(|| {
                            spare
                                .iter()
                                .position(unimaged)
                                .and_then(|at| spare.remove(at))
                        })
                });
                taken.unwrap_or_else(|| {
                    if affects {
                        grown = true;
                    }
                    commands
                        .spawn((Node::default(), Mirror, Pickable::IGNORE))
                        .id()
                })
            });
            if original != band.tree {
                order.push(mirror);
            }
            let copy = |image: &ImageNode| ImageNode {
                color: colour(image.color),
                ..image.clone()
            };
            let Ok((node, mirror_image, mirror_background, _, shown, order, turned, mut scrolled)) =
                mirrors.get_mut(mirror)
            else {
                let style = mirrored_style(&style, text, &computed);
                let mut entity = commands.entity(mirror);
                entity.insert((
                    style,
                    BackgroundColor(colour(background.0)),
                    *visibility,
                    *z,
                    *turn,
                    ScrollPosition(scroll.0),
                ));
                if let Some(image) = image {
                    entity.insert(copy(&image));
                }
                continue;
            };
            if !synced || style.is_changed() || (text && computed.is_changed()) {
                changed |= keep(node, mirrored_style(&style, text, &computed));
            }
            changed |= keep(mirror_background, BackgroundColor(colour(background.0)));
            changed |= keep(shown, *visibility);
            changed |= keep(order, *z);
            changed |= keep(turned, *turn) && bearing.contains(&original);
            if scrolled.0 != scroll.0 {
                scrolled.0 = scroll.0;
                changed = true;
            }
            match (image, mirror_image) {
                (Some(image), Some(mut mirrored)) => {
                    if !synced || image.is_changed() {
                        let wanted = copy(&image);
                        if !same_image(&mirrored, &wanted) {
                            *mirrored = wanted;
                            changed = true;
                        }
                    } else {
                        let wanted = colour(image.color);
                        if mirrored.color != wanted {
                            mirrored.color = wanted;
                            changed = true;
                        }
                    }
                }
                (Some(image), None) => {
                    commands.entity(mirror).insert(copy(&image));
                    changed = true;
                }
                (None, Some(_)) => {
                    commands.entity(mirror).remove::<ImageNode>();
                    changed = true;
                }
                (None, None) => {}
            }
        }
        // Each mirror's children in its original's order; the tree's root's mirror stays in
        // its frame. Compare iterators first to avoid allocating `Vec<Entity>` on steady frames.
        for &original in &nodes {
            let Some(&mirror) = band.parts.mirrors.get(&original) else {
                continue;
            };
            let wanted = tree
                .children
                .get(original)
                .into_iter()
                .flat_map(|children| {
                    children
                        .iter()
                        .filter(|child| present.contains(child))
                        .filter_map(|child| band.parts.mirrors.get(&child).copied())
                });
            let current = mirrors
                .get(mirror)
                .ok()
                .and_then(|(_, _, _, children, ..)| children)
                .into_iter()
                .flat_map(|children| children.iter());
            if !current.eq(wanted.clone()) {
                wanted_children.clear();
                wanted_children.extend(wanted);
                commands.entity(mirror).replace_children(&wanted_children);
                changed = true;
            }
        }
        // The spare nodes no node of the tree took, hidden in the pool for a tree to come, capped
        // so repeated rebuilds with changing images do not grow the pool without bound.
        let unused: Vec<Entity> = band.parts.spare.drain(..).collect();
        if !unused.is_empty() {
            commands.entity(band.parts.pool).add_children(&unused);
            band.parts.pooled.extend(unused);
            changed = true;
        }
        if band.parts.pooled.len() > MAX_POOLED {
            // `retree` prepends the previous tree's nodes before earlier pooled ones, so the
            // tail holds the oldest (least-recently-used) entries.
            for evicted in band.parts.pooled.drain(MAX_POOLED..) {
                commands.entity(evicted).try_despawn();
            }
            changed = true;
        }
        band.parts.grown = grown;
        if grown || changed {
            band.parts.left = FRAMES;
        }
    }
}

/// Whether a band's camera draws this frame: always before its picture is trusted; not in a frame
/// its mirror took new nodes, which the camera draws from their second frame on, its picture of
/// the last frame kept (#2642), but in the frame its tree was made anew (`anew`), whose picture
/// lacks only the new nodes where the last frame's is another tree's (#2705), nor two frames
/// running (`held_back`, the last frame's): a mirror that takes new nodes at every frame would
/// hold its camera back for ever, as the backpack's grid's did while its sockets' icons were made
/// anew at every frame (#2718); else in the [`FRAMES`] frames after a change (`left`, counted
/// down), its picture of the last drawing kept between (#2661). Research #2637 measured some
/// 0.2 ms a frame a band's camera at 3,840 × 2,160.
fn drawing(
    ready: bool,
    (grown, anew, blank): (bool, bool, bool),
    (left, held_back): (&mut u8, &mut bool),
) -> bool {
    if !ready {
        *held_back = false;
        return true;
    }
    if grown && !anew && !blank && !*held_back {
        *held_back = true;
        return false;
    }
    *held_back = false;
    let draws = *left > 0;
    *left = left.saturating_sub(1);
    draws
}

/// Keeps each band's picture's node where its first piece stacks: the first child of a context's
/// root that is its first piece, else just before the first piece among its parent's children
/// at its `ZIndex`; over the whole window, placed by its parent's layout of the frame before
/// ([`centre`] puts it right as the layout ends). It also turns each band's camera on or off for
/// the frame ([`drawing`]), a pipeline still being made and an image of its mirror that came in
/// or changed asking for its frames again.
fn composites(
    mut commands: Commands,
    mut layers: ResMut<Layers>,
    hosts: Query<HostData, Without<Composite>>,
    mut placed: Query<(&mut Node, &mut ZIndex), With<Composite>>,
    mut cameras: Query<&mut Camera, With<Camera2d>>,
    (mut images, settled): (MessageReader<AssetEvent<Image>>, Res<Settled>),
) {
    // The images that came in or changed, which a band showing them draws again.
    let came: HashSet<AssetId<Image>> = images
        .read()
        .filter_map(|event| match event {
            AssetEvent::Added { id }
            | AssetEvent::Modified { id }
            | AssetEvent::LoadedWithDependencies { id } => Some(*id),
            AssetEvent::Removed { .. } | AssetEvent::Unused { .. } => None,
        })
        .collect();
    let settled = settled.made();
    for (&(context, _), band) in &mut layers.0 {
        // A pipeline still being made draws nothing (#2640): the band draws on until none is.
        if !settled || !band.parts.images.is_disjoint(&came) {
            band.parts.left = FRAMES;
        }
        if let Ok(mut camera) = cameras.get_mut(band.parts.camera) {
            let parts = &mut band.parts;
            let draws = drawing(
                parts.ready,
                (parts.grown, parts.anew, parts.blank),
                (&mut parts.left, &mut parts.held_back),
            );
            band.parts.anew = false;
            if draws && !band.pieces.is_empty() {
                band.parts.blank = false;
            }
            if camera.is_active != draws {
                camera.is_active = draws;
            }
        }
        let anchor = band.anchor;
        let (host, z, before) = if anchor == context {
            (anchor, ZIndex(i32::MIN), None)
        } else {
            let Ok((.., Some(parent), &z)) = hosts.get(anchor) else {
                continue;
            };
            (parent.parent(), z, Some(anchor))
        };
        let Ok((computed, transform, children, ..)) = hosts.get(host) else {
            continue;
        };
        // The top left of the host's padding box, which its absolute children are placed in, in
        // the original's pixels: the picture's place relative to it.
        let corner =
            (transform.translation + computed.padding_box().min) * computed.inverse_scale_factor();
        let size = picture_size(band.parts.whole).as_vec2();
        let place = Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-corner.x),
            top: Val::Px(-corner.y),
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            ..default()
        };
        // Shown from the band's first frame on, under its pieces while the window still draws
        // them, so that its pipeline is made before the picture is trusted.
        let composite = band.parts.composite;
        if let Ok((node, order)) = placed.get_mut(composite) {
            keep(node, place);
            keep(order, z);
        } else {
            // Gone with its host's children, made again.
            band.parts.composite = commands
                .spawn(composite_bundle(&band.parts.material, place, z))
                .id();
        }
        let composite = band.parts.composite;
        let others: Vec<Entity> = children
            .map(|children| {
                children
                    .iter()
                    .filter(|&child| child != composite)
                    .collect()
            })
            .unwrap_or_default();
        let index = before
            .and_then(|anchor| others.iter().position(|&child| child == anchor))
            .unwrap_or(0);
        let now =
            children.and_then(|children| children.iter().position(|child| child == composite));
        if now != Some(index) {
            commands.entity(host).insert_children(index, &[composite]);
        }
    }
}

/// Puts each band's picture over the window's top left as the layout ends: [`composites`] places
/// it by its host's layout of the frame before, which a host shown or moved this frame left
/// behind.
fn centre(mut composites: Query<(&ComputedNode, &mut UiGlobalTransform), With<Composite>>) {
    for (computed, transform) in &mut composites {
        keep(
            transform,
            UiGlobalTransform::from_translation(computed.size() * 0.5),
        );
    }
}

/// Leaves out of the window's drawing the images and the backgrounds of the pieces that the
/// bands draw, as Bevy extracts the interface: its extraction keeps a node's parts until the node
/// changes, so a piece's are left out once, and again whenever it changes.
fn hide(
    (hidden, withheld): (Extract<Res<Hidden>>, Extract<Res<Withheld>>),
    mut extracted: ResMut<ExtractedUiNodes>,
    mut commands: Commands,
) {
    for &entity in &withheld.0 {
        if let Some((_, items)) = extracted.uinodes.remove(&MainEntity::from(entity)) {
            for item in items.keys() {
                commands.entity(*item).try_despawn();
            }
        }
    }
    for &entity in hidden.0.keys() {
        let Some((_, items)) = extracted.uinodes.get_mut(&MainEntity::from(entity)) else {
            continue;
        };
        items.retain(|&item, node| {
            let piece = matches!(
                node.item,
                ExtractedUiItem::Node {
                    node_type: NodeType::Rect,
                    ..
                }
            );
            if piece {
                commands.entity(item).try_despawn();
            }
            !piece
        });
    }
}

/// Leaves the withheld natives of the material `M` out of the window's drawing for the frame
/// ([`Withheld`]); [`bands`] has them extracted again the frame after.
fn withhold<M: UiMaterial>(
    withheld: Extract<Option<Res<Withheld>>>,
    mut extracted: ResMut<ExtractedUiMaterialNodes<M>>,
    mut commands: Commands,
) {
    let Some(withheld) = withheld.as_deref() else {
        return;
    };
    for &entity in &withheld.0 {
        if let Some((_, items)) = extracted.uinodes.remove(&MainEntity::from(entity)) {
            for item in items.keys() {
                commands.entity(*item).try_despawn();
            }
        }
    }
}

/// Tells the main world whether every render pipeline was made as this frame's drawing ended
/// ([`Settled`]).
fn settle(cache: Res<PipelineCache>, settled: Res<Settled>) {
    let made = cache.waiting_pipelines().next().is_none();
    settled.0.store(made, Ordering::Relaxed);
}

/// The interface's layers.
pub struct UiLayersPlugin;

impl Plugin for UiLayersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "layer.wesl");
        let settled = Settled::default();
        app.add_plugins(UiMaterialPlugin::<Picture>::default())
            .insert_resource(settled.clone())
            .init_resource::<Layers>()
            .init_resource::<Hidden>()
            .init_resource::<Withheld>()
            .add_systems(
                PostUpdate,
                (bands, mirror, composites)
                    .chain()
                    .before(CameraUpdateSystems)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .before(UiSystems::Prepare)
                    // The interface's stack, which Bevy orders apart from its other sets, takes
                    // a band's picture where [`composites`] moved it in this frame: taken before,
                    // a picture whose band began at another piece stacked at its old place for a
                    // frame, the quest book's parchment under a tab's glow (#3993).
                    .before(UiSystems::Stack),
            )
            .add_systems(PostUpdate, centre.in_set(UiSystems::PostLayout));
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .insert_resource(settled)
                .add_systems(Render, settle.in_set(RenderSystems::Cleanup))
                .add_systems(
                    ExtractSchedule,
                    hide.after(RenderUiSystems::ExtractBackgrounds)
                        .after(RenderUiSystems::ExtractImages)
                        .after(RenderUiSystems::ExtractTextBackgrounds),
                );
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::text::{GlyphAtlasInfo, PositionedGlyph};

    use super::*;

    fn entity(index: u32) -> Entity {
        Entity::from_raw_u32(index).unwrap_or(Entity::PLACEHOLDER)
    }

    /// A node of `look` over the whole window, with no text.
    fn stacked(index: u32, look: Look) -> Stacked {
        Stacked {
            entity: entity(index),
            look,
            area: Rect::new(0.0, 0.0, 1024.0, 768.0),
            glyphs: None,
        }
    }

    #[test]
    fn bands_are_cut_at_what_draws_at_the_windows_pixels() {
        let looks = [
            stacked(1, Look::Native),
            stacked(2, Look::Piece),
            stacked(3, Look::Neither),
            stacked(4, Look::Piece),
            stacked(5, Look::Native),
            stacked(6, Look::Piece),
            stacked(7, Look::Native),
            stacked(8, Look::Piece),
            stacked(9, Look::Piece),
            stacked(10, Look::Piece),
        ];
        assert_eq!(
            cut(looks),
            vec![
                vec![entity(2), entity(4)],
                vec![entity(8), entity(9), entity(10)]
            ]
        );
    }

    /// A text among a band's pieces cuts the band only where a later piece of it covers its
    /// glyphs, which would draw over that piece: the choice of the hero's Import under the
    /// difficulties' list (#3997).
    #[test]
    fn a_text_cuts_a_band_where_a_later_piece_covers_it() {
        let piece = |index, area| Stacked {
            area,
            ..stacked(index, Look::Piece)
        };
        let text = |index, glyphs| Stacked {
            glyphs: Some(glyphs),
            ..stacked(index, Look::Neither)
        };
        let panel = Rect::new(300.0, 560.0, 720.0, 740.0);
        let import = Rect::new(448.0, 646.0, 576.0, 683.0);
        let back = Rect::new(368.0, 698.0, 464.0, 735.0);
        let list = Rect::new(440.0, 634.0, 584.0, 682.0);
        let pieces = |nodes: &[Stacked]| cut(nodes.iter().copied());
        // The words on their own buttons, no piece after them over them: one band.
        let closed = [
            piece(1, panel),
            piece(2, import),
            text(3, Rect::new(490.0, 653.0, 535.0, 670.0)),
            piece(4, back),
            text(5, Rect::new(395.0, 705.0, 435.0, 722.0)),
        ];
        assert_eq!(pieces(&closed), [vec![entity(1), entity(2), entity(4)]]);
        // The list's box over Import's word: cut at the word, which stacks between the bands.
        let open = [
            piece(1, panel),
            piece(2, import),
            text(3, Rect::new(490.0, 653.0, 535.0, 670.0)),
            piece(4, back),
            text(5, Rect::new(395.0, 705.0, 435.0, 722.0)),
            piece(6, list),
            piece(7, Rect::new(450.0, 640.0, 470.0, 650.0)),
        ];
        assert_eq!(
            pieces(&open),
            [
                vec![entity(1), entity(2)],
                vec![entity(4), entity(6), entity(7)]
            ]
        );
        // Of two words covered, the band is cut at the later, the earlier under the later band;
        // a word before the band's first piece cuts nothing.
        let word = Rect::new(500.0, 500.0, 510.0, 510.0);
        let over = Rect::new(495.0, 495.0, 515.0, 515.0);
        let two = [
            text(1, word),
            piece(2, Rect::new(0.0, 0.0, 10.0, 10.0)),
            text(3, word),
            piece(4, Rect::new(20.0, 0.0, 30.0, 10.0)),
            text(5, word),
            piece(6, Rect::new(40.0, 0.0, 50.0, 10.0)),
            piece(7, over),
            piece(8, over),
        ];
        assert_eq!(
            pieces(&two),
            [
                vec![entity(2), entity(4)],
                vec![entity(6), entity(7), entity(8)]
            ]
        );
    }

    /// A node shows as far as its clip shows it: a tile of the quest book's picture, clipped by
    /// the picture's window about its centre.
    #[test]
    fn a_node_shows_as_far_as_its_clip_shows_it() {
        let tile = Rect::new(391.0, 13.0, 647.0, 269.0);
        assert_eq!(clipped(tile, None), tile);
        let window = CalculatedClip::default().with_rect(
            Rect::new(-128.0, -128.0, 128.0, 128.0),
            &UiGlobalTransform::from_xy(684.0, 388.0),
        );
        assert_eq!(
            clipped(tile, Some(&window)),
            Rect::new(556.0, 260.0, 647.0, 269.0)
        );
        assert!(clipped(tile, Some(&CalculatedClip::FullyClipped)).is_empty());
    }

    #[test]
    fn the_glyphs_area_is_where_the_text_draws_them() {
        let mut layout = TextLayoutInfo::default();
        let glyph = |x: f32, y: f32, width: f32, height: f32| PositionedGlyph {
            position: Vec2::new(x, y),
            atlas_info: GlyphAtlasInfo {
                texture: AssetId::default(),
                rect: Rect::new(0.0, 0.0, width, height),
                offset: Vec2::ZERO,
                is_alpha_mask: true,
            },
            section_index: 0,
            line_index: 0,
        };
        let still = UiGlobalTransform::default();
        assert_eq!(
            glyphs_area(&layout, (&ComputedNode::DEFAULT, &still), None),
            None
        );
        layout.glyphs = vec![glyph(10.0, 8.0, 6.0, 10.0), glyph(20.0, 9.0, 8.0, 12.0)];
        let computed = ComputedNode {
            size: Vec2::new(100.0, 20.0),
            ..ComputedNode::DEFAULT
        };
        // The node's centre at (500, 650): its content's top left at (450, 640).
        let transform = UiGlobalTransform::from_xy(500.0, 650.0);
        let node = (&computed, &transform);
        assert_eq!(
            glyphs_area(&layout, node, None),
            Some(Rect::new(457.0, 643.0, 474.0, 655.0))
        );
        // Clipped: as far as the clip shows them, none where it shows none.
        let clip = |rect| CalculatedClip::default().with_rect(rect, &still);
        assert_eq!(
            glyphs_area(
                &layout,
                node,
                Some(&clip(Rect::new(0.0, 0.0, 470.0, 768.0)))
            ),
            Some(Rect::new(457.0, 643.0, 470.0, 655.0))
        );
        assert_eq!(
            glyphs_area(
                &layout,
                node,
                Some(&clip(Rect::new(0.0, 0.0, 1024.0, 600.0)))
            ),
            None
        );
        assert_eq!(
            glyphs_area(&layout, node, Some(&CalculatedClip::FullyClipped)),
            None
        );
    }

    /// The pieces a glow cuts off a band stay the band's while the new band's picture is not
    /// trusted, where the band is trusted and of the same tree (#3985).
    #[test]
    fn a_band_not_trusted_yet_leaves_its_pieces_to_the_band_that_drew_them() {
        let (tree, other) = (entity(1), entity(2));
        let (whole, cut_off) = ((tree, 0), (tree, 1));
        let drew = HashMap::from([(entity(10), whole), (entity(11), whole)]);
        let trusted = HashMap::from([(whole, tree)]);
        assert_eq!(keeper(entity(10), tree, &drew, &trusted), Some(whole));
        // A piece no band drew, as a window's first frame: the window draws it.
        assert_eq!(keeper(entity(12), tree, &drew, &trusted), None);
        // Its band not trusted this frame, gone or another tree's: the window draws it.
        assert_eq!(keeper(entity(10), tree, &drew, &HashMap::new()), None);
        let moved = HashMap::from([(entity(10), cut_off)]);
        assert_eq!(keeper(entity(10), tree, &moved, &trusted), None);
        assert_eq!(keeper(entity(10), other, &drew, &trusted), None);
    }

    /// The natives withheld for a band whose pieces another keeps are those that cut it from the
    /// band before: the ones between its first piece and the piece before it (#3993).
    #[test]
    fn the_natives_before_a_band_are_those_that_cut_it() {
        let stack = [
            (entity(1), Look::Piece),
            (entity(2), Look::Piece),
            (entity(3), Look::Native),
            (entity(4), Look::Neither),
            (entity(5), Look::Native),
            (entity(6), Look::Piece),
            (entity(7), Look::Piece),
        ];
        assert_eq!(natives_before(&stack, entity(6)), [entity(5), entity(3)]);
        assert!(natives_before(&stack, entity(2)).is_empty());
        assert!(natives_before(&stack, entity(1)).is_empty());
        assert!(natives_before(&stack, entity(9)).is_empty());
    }

    #[test]
    fn a_picture_holds_the_window_in_whole_original_pixels() {
        assert_eq!(
            picture_size(Vec2::new(1245.45, 768.0)),
            UVec2::new(1246, 768)
        );
        assert_eq!(picture_size(Vec2::ZERO), UVec2::ONE);
    }

    #[test]
    fn an_image_turned_scaled_or_drawn_smaller_is_drawn_apart() {
        let textures = Assets::<Image>::default();
        let node = |size: Vec2, inverse_scale_factor: f32| ComputedNode {
            unrounded_size: size,
            inverse_scale_factor,
            ..ComputedNode::DEFAULT
        };
        let part = ImageNode {
            rect: Some(Rect::new(0.0, 0.0, 32.0, 16.0)),
            ..default()
        };
        let still = UiGlobalTransform::default();
        let style = Node::default();
        let apart = |computed: &ComputedNode, transform: &UiGlobalTransform| {
            sharper_apart(
                &part,
                (&style, computed, transform, Mat2::IDENTITY),
                &textures,
            )
        };
        // One to one, at the window's scale 2 too, and stretched over a larger node: assembled.
        assert!(!apart(&node(Vec2::new(32.0, 16.0), 1.0), &still));
        assert!(!apart(&node(Vec2::new(64.0, 32.0), 0.5), &still));
        assert!(!apart(&node(Vec2::new(200.0, 16.0), 1.0), &still));
        // Drawn smaller than its part, turned or scaled: apart.
        assert!(apart(&node(Vec2::new(16.0, 16.0), 1.0), &still));
        let turned = UiGlobalTransform::from_rotation(Rot2::degrees(30.0));
        assert!(apart(&node(Vec2::new(32.0, 16.0), 1.0), &turned));
        let scaled = UiGlobalTransform::from_scale(Vec2::new(2.0, 1.0));
        assert!(apart(&node(Vec2::new(32.0, 16.0), 1.0), &scaled));
        // Not laid out yet: of its style's size where it gives one in pixels, else one to one
        // (#2668); a non-identity inherited `UiTransform` marks it apart immediately (#7138).
        let unlaid = node(Vec2::ZERO, 1.0);
        let sized = |width: Val, height: Val| Node {
            width,
            height,
            ..default()
        };
        let narrower = sized(Val::Px(16.0), Val::Px(16.0));
        assert!(sharper_apart(
            &part,
            (&narrower, &unlaid, &still, Mat2::IDENTITY),
            &textures
        ));
        let whole = sized(Val::Px(32.0), Val::Px(16.0));
        assert!(!sharper_apart(
            &part,
            (&whole, &unlaid, &still, Mat2::IDENTITY),
            &textures
        ));
        let diamond_linear = linear_of(&UiTransform::from_scale(Vec2::new(1.0, 0.5)))
            * linear_of(&UiTransform::from_rotation(Rot2::radians(
                std::f32::consts::FRAC_PI_4,
            )));
        assert!(sharper_apart(
            &part,
            (&whole, &unlaid, &still, diamond_linear),
            &textures
        ));
        let auto = sized(Val::Auto, Val::Px(8.0));
        assert!(!sharper_apart(
            &part,
            (&auto, &unlaid, &still, Mat2::IDENTITY),
            &textures
        ));
        assert!(!sharper_apart(
            &part,
            (&style, &unlaid, &still, Mat2::IDENTITY),
            &textures
        ));
        // Its part and its style's size grown together, the layout of the last frame smaller: of
        // its style's size, assembled (#2720: the health's ring's red part as it fills); its
        // style smaller too, apart.
        let last = node(Vec2::new(32.0, 10.0), 1.0);
        assert!(!sharper_apart(
            &part,
            (&whole, &last, &still, Mat2::IDENTITY),
            &textures
        ));
        assert!(sharper_apart(
            &part,
            (&narrower, &last, &still, Mat2::IDENTITY),
            &textures
        ));
        assert!(sharper_apart(
            &part,
            (&style, &last, &still, Mat2::IDENTITY),
            &textures
        ));
    }

    /// A band made anew of the same images is alike, one of others not.
    #[test]
    fn bands_of_the_same_images_are_alike() {
        let shows = |parts: &[u32]| -> Signature {
            parts
                .iter()
                .map(|&part| (AssetId::<Image>::default(), [part, 0, 0, 0]))
                .collect()
        };
        let book: Signature = shows(&(0..20).collect::<Vec<_>>());
        assert!(alike(&book, &book));
        // A tab lit among twenty pieces.
        assert!(alike(
            &book,
            &shows(&(0..19).chain([99]).collect::<Vec<_>>())
        ));
        // The bar's pieces against the inventory's.
        assert!(!alike(&book, &shows(&(50..70).collect::<Vec<_>>())));
        assert!(!alike(&book, &shows(&(0..10).collect::<Vec<_>>())));
    }

    /// A band's picture is trusted from its second frame, once no pipeline is left to make, and
    /// stays trusted (#2640).
    #[test]
    fn a_bands_camera_draws_after_a_change_and_keeps_its_picture_between() {
        let frames = |ready: bool, grown: &[bool], left: &mut u8| -> Vec<bool> {
            let mut held_back = false;
            grown
                .iter()
                .map(|&grown| drawing(ready, (grown, false, false), (left, &mut held_back)))
                .collect()
        };
        // Before its picture is trusted, every frame.
        let mut left = 0;
        assert_eq!(frames(false, &[false, true], &mut left), [true, true]);
        // After a change, its frames, then none.
        let mut left = FRAMES;
        assert_eq!(
            frames(true, &[false; 5], &mut left),
            [true, true, true, false, false]
        );
        // A frame its mirror grew keeps the last picture, the frames after the change drawn after.
        let mut left = FRAMES;
        assert_eq!(
            frames(true, &[true, false, false, false, false], &mut left),
            [false, true, true, true, false]
        );
        // A tree made anew draws in its first frame though its mirror grew (#2705).
        let mut left = FRAMES;
        assert!(drawing(true, (true, true, false), (&mut left, &mut false)));
        // A band whose previous picture was rendered blank (pieces emptied by `keeper`) draws
        // immediately rather than holding back and showing a blank frame (#7138).
        let mut left = FRAMES;
        assert!(drawing(true, (true, false, true), (&mut left, &mut false)));
        // A mirror that grows at every frame holds its camera back one frame in two (#2718).
        let mut left = FRAMES;
        assert_eq!(
            frames(true, &[true; 6], &mut left),
            [false, true, false, true, false, true]
        );
    }

    #[test]
    fn a_window_of_the_same_shape_rescales_the_bands_and_keeps_their_pictures() {
        let (hd, uhd) = (
            window_size_of(1920.0, 1080.0),
            window_size_of(3840.0, 2160.0),
        );
        assert_eq!(hd.0, uhd.0);
        // F11 between them: the camera's target at the new scale, the picture kept.
        assert_eq!(refit(hd, uhd), (false, true));
        assert_eq!(refit(uhd, hd), (false, true));
        // Another shape: both.
        assert_eq!(refit(hd, window_size_of(1280.0, 1024.0)), (true, true));
        assert_eq!(refit(hd, hd), (false, false));
    }

    /// [`window_size`] of a window of `width` × `height` pixels, its interface scaled to its
    /// height (`hud::scale`).
    fn window_size_of(width: f32, height: f32) -> (Vec2, f32) {
        let mut window = Window::default();
        window.resolution.set(width, height);
        window_size(&window, height / 768.0)
    }

    #[test]
    fn a_bands_picture_is_trusted_once_its_pipelines_are_made() {
        let mut parts = parts_of(Entity::PLACEHOLDER, Entity::PLACEHOLDER);
        // Its first frame: its camera draws its first picture, whatever is made.
        assert!(!ready(&mut parts, true));
        // Pipelines still compiling, as at the start.
        assert!(!ready(&mut parts, false));
        assert!(!ready(&mut parts, false));
        assert!(ready(&mut parts, true));
        // Kept once given, whatever compiles later.
        assert!(ready(&mut parts, false));
    }

    /// A band's parts of the mirror's root `root` and the pool `pool`, the rest placeholders.
    fn parts_of(root: Entity, pool: Entity) -> Parts {
        Parts {
            camera: Entity::PLACEHOLDER,
            picture: Handle::default(),
            material: Handle::default(),
            frame: Entity::PLACEHOLDER,
            root,
            composite: Entity::PLACEHOLDER,
            whole: Vec2::ZERO,
            scale: 1.0,
            mirrors: HashMap::new(),
            grown: true,
            age: 0,
            ready: false,
            signature: Signature::new(),
            left: FRAMES,
            images: HashSet::new(),
            order: Vec::new(),
            spare: VecDeque::new(),
            pool,
            pooled: Vec::new(),
            anew: false,
            root_synced: false,
            held_back: false,
            blank: false,
        }
    }

    /// A tree made anew takes its band's mirror's nodes in their order, none spawned, so that the
    /// band's camera draws it in its first frame; those it does not take wait in the pool, and the
    /// next tree takes them (#2705: the statistics window, made anew as its hover changes).
    #[test]
    fn a_tree_made_anew_takes_the_mirrors_nodes_and_pools_the_rest() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let tree = |world: &mut World, children: usize| {
            let root = world.spawn(Node::default()).id();
            let mut kids = Vec::with_capacity(children);
            for _ in 0..children {
                kids.push(world.spawn((Node::default(), ChildOf(root))).id());
            }
            (root, kids)
        };
        let (first, first_kids) = tree(&mut world, 3);
        let root = world.spawn((Node::default(), Mirror)).id();
        let pool = world.spawn((Node::default(), Mirror)).id();
        let mut parts = parts_of(root, pool);
        parts.mirrors.insert(first, root);
        world.insert_resource(Layers(HashMap::from([(
            (first, 0),
            Band {
                tree: first,
                anchor: first,
                pieces: first_kids.into_iter().collect(),
                parts,
            },
        )])));
        let pass = |world: &mut World| {
            world
                .run_system_once(mirror)
                .expect("the mirror's system runs");
        };
        let band = |world: &mut World| {
            let layers = world.resource::<Layers>();
            let band = layers.0.values().next().expect("one band");
            (
                band.parts.order.clone(),
                band.parts.pooled.clone(),
                band.parts.grown,
            )
        };
        let anew = |world: &mut World, tree: Entity, pieces: Vec<Entity>| {
            world
                .run_system_once(move |mut commands: Commands, mut layers: ResMut<Layers>| {
                    if let Some(band) = layers.0.values_mut().next() {
                        band.tree = tree;
                        band.pieces = pieces.iter().copied().collect();
                        retree(&mut commands, &mut band.parts, tree);
                    }
                })
                .expect("the tree is made anew");
        };
        pass(&mut world);
        let (made, pooled, grown) = band(&mut world);
        assert_eq!((made.len(), pooled.len(), grown), (3, 0, true));
        // The tree made anew with two nodes: the first two nodes, in order, the third pooled.
        let (second, second_kids) = tree(&mut world, 2);
        anew(&mut world, second, second_kids);
        pass(&mut world);
        let (taken, pooled, grown) = band(&mut world);
        assert_eq!((taken.as_slice(), grown), (&made[..2], false));
        assert_eq!(pooled, [made[2]]);
        let parent = |world: &World, node: Entity| world.get::<ChildOf>(node).map(ChildOf::parent);
        assert_eq!(parent(&world, made[0]), Some(root));
        assert_eq!(parent(&world, made[2]), Some(pool));
        // A tree of four: the three, the pooled one last, and a new one.
        let (third, third_kids) = tree(&mut world, 4);
        anew(&mut world, third, third_kids);
        pass(&mut world);
        let (taken, pooled, grown) = band(&mut world);
        assert_eq!(&taken[..3], &made[..]);
        assert!(!made.contains(&taken[3]));
        assert!(pooled.is_empty() && grown);
    }

    /// A node of an image takes a node of the same image or a new one, never another image's,
    /// which waits in the pool for its own (#2706: the statistics window's header bar).
    #[test]
    fn a_nodes_image_is_never_given_to_another() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let part = |x: f32| ImageNode {
            rect: Some(Rect::new(x, 0.0, x + 1.0, 1.0)),
            ..ImageNode::default()
        };
        let tree = |world: &mut World, parts: &[f32]| {
            let root = world.spawn(Node::default()).id();
            for &x in parts {
                world.spawn((Node::default(), part(x), ChildOf(root)));
            }
            root
        };
        let first = tree(&mut world, &[1.0, 2.0]);
        let root = world.spawn((Node::default(), Mirror)).id();
        let pool = world.spawn((Node::default(), Mirror)).id();
        let mut parts = parts_of(root, pool);
        parts.mirrors.insert(first, root);
        world.insert_resource(Layers(HashMap::from([(
            (first, 0),
            Band {
                tree: first,
                anchor: first,
                pieces: HashSet::new(),
                parts,
            },
        )])));
        let pass = |world: &mut World| {
            world
                .run_system_once(mirror)
                .expect("the mirror's system runs");
        };
        let anew = |world: &mut World, tree: Entity| {
            world
                .run_system_once(move |mut commands: Commands, mut layers: ResMut<Layers>| {
                    if let Some(band) = layers.0.values_mut().next() {
                        band.tree = tree;
                        retree(&mut commands, &mut band.parts, tree);
                    }
                })
                .expect("the tree is made anew");
        };
        let order = |world: &mut World| {
            let layers = world.resource::<Layers>();
            layers
                .0
                .values()
                .next()
                .map(|band| (band.parts.order.clone(), band.parts.pooled.clone()))
                .unwrap_or_default()
        };
        pass(&mut world);
        let (made, _) = order(&mut world);
        // The part 1 alone and a part 3: the part 2's node waits, the part 3 takes a new one.
        let second = tree(&mut world, &[1.0, 3.0]);
        anew(&mut world, second);
        pass(&mut world);
        let (taken, pooled) = order(&mut world);
        assert_eq!(taken[0], made[0]);
        assert!(!made.contains(&taken[1]));
        assert_eq!(pooled, [made[1]]);
        // The part 2 again: its own node.
        let third = tree(&mut world, &[2.0]);
        anew(&mut world, third);
        pass(&mut world);
        let (taken, _) = order(&mut world);
        assert_eq!(taken, [made[1]]);
    }

    /// Pooled unmatched mirror nodes are bounded by [`MAX_POOLED`] across repeated retrees,
    /// evicting and despawning the oldest entries.
    #[test]
    fn a_bands_pool_evicts_oldest_nodes_past_its_cap() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let part = |x: f32| ImageNode {
            rect: Some(Rect::new(x, 0.0, x + 1.0, 1.0)),
            ..ImageNode::default()
        };
        let tree = |world: &mut World, x: f32| {
            let root = world.spawn(Node::default()).id();
            world.spawn((Node::default(), part(x), ChildOf(root)));
            root
        };
        let first = tree(&mut world, 0.0);
        let root = world.spawn((Node::default(), Mirror)).id();
        let pool = world.spawn((Node::default(), Mirror)).id();
        let mut parts = parts_of(root, pool);
        parts.mirrors.insert(first, root);
        world.insert_resource(Layers(HashMap::from([(
            (first, 0),
            Band {
                tree: first,
                anchor: first,
                pieces: HashSet::new(),
                parts,
            },
        )])));
        world.run_system_once(mirror).unwrap();
        let oldest = world
            .resource::<Layers>()
            .0
            .values()
            .next()
            .unwrap()
            .parts
            .order[0];
        for step in 1..=(MAX_POOLED + 10) {
            let next = tree(&mut world, step as f32);
            world
                .run_system_once(move |mut commands: Commands, mut layers: ResMut<Layers>| {
                    if let Some(band) = layers.0.values_mut().next() {
                        band.tree = next;
                        retree(&mut commands, &mut band.parts, next);
                    }
                })
                .unwrap();
            world.run_system_once(mirror).unwrap();
        }
        let pooled = &world
            .resource::<Layers>()
            .0
            .values()
            .next()
            .unwrap()
            .parts
            .pooled;
        assert_eq!(pooled.len(), MAX_POOLED);
        assert!(!pooled.contains(&oldest));
        assert!(world.get_entity(oldest).is_err());
    }

    /// A node's showing is told from the tree itself, a node spawned this frame's too (#2642).
    #[test]
    fn a_node_shows_by_its_own_visibility_and_its_parents() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let root = world.spawn(Node::default()).id();
        let hidden = world
            .spawn((Node::default(), Visibility::Hidden, ChildOf(root)))
            .id();
        let under = world.spawn((Node::default(), ChildOf(hidden))).id();
        let visible = world
            .spawn((Node::default(), Visibility::Visible, ChildOf(hidden)))
            .id();
        let plain = world.spawn((Node::default(), ChildOf(root))).id();
        let stacked = world
            .run_system_once(move |tree: Tree| {
                let (mut nodes, mut raised) = (Vec::new(), Vec::new());
                tree.stacked((root, true, Mat2::IDENTITY), &mut nodes, &mut raised);
                nodes
                    .into_iter()
                    .map(|(e, showing, _)| (e, showing))
                    .collect::<Vec<_>>()
            })
            .unwrap();
        assert_eq!(
            stacked,
            vec![
                (root, true),
                (hidden, false),
                (under, false),
                (visible, true),
                (plain, true)
            ]
        );
    }

    /// A newly spawned node under a scaled or rotated [`UiTransform`] ancestor carries its
    /// composed non-identity linear transform before layout runs, so [`sharper_apart`] classifies
    /// its image as [`Look::Native`] on frame 0 (#7138).
    #[test]
    fn unlaid_transformed_descendants_compose_ui_transform_in_stacked() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let root = world.spawn(Node::default()).id();
        let squeezed = world
            .spawn((
                Node::default(),
                UiTransform::from_scale(Vec2::new(1.0, 0.5)),
                ChildOf(root),
            ))
            .id();
        let turned = world
            .spawn((
                Node::default(),
                UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4)),
                ChildOf(squeezed),
            ))
            .id();
        let stacked = world
            .run_system_once(move |tree: Tree| {
                let (mut nodes, mut raised) = (Vec::new(), Vec::new());
                tree.stacked((root, true, Mat2::IDENTITY), &mut nodes, &mut raised);
                nodes
            })
            .unwrap();
        let (_, _, root_linear) = stacked.iter().find(|&&(e, ..)| e == root).copied().unwrap();
        let (_, _, turned_linear) = stacked
            .iter()
            .find(|&&(e, ..)| e == turned)
            .copied()
            .unwrap();
        assert!(root_linear.abs_diff_eq(Mat2::IDENTITY, 1e-4));
        assert!(!turned_linear.abs_diff_eq(Mat2::IDENTITY, 1e-4));
    }

    /// Spawning an unrelated `PositionType::Absolute` node (such as a `Look::Native` creature
    /// mark or fog diamond) under the same UI root does not mark an unrelated band `grown` (#7138).
    #[test]
    fn absolute_non_bearing_spawn_does_not_mark_band_grown() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let root = world.spawn(Node::default()).id();
        let piece = world
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ChildOf(root),
            ))
            .id();
        let mirror_root = world.spawn((Node::default(), Mirror)).id();
        let pool = world.spawn((Node::default(), Mirror)).id();
        let mut parts = parts_of(mirror_root, pool);
        parts.mirrors.insert(root, mirror_root);
        world.insert_resource(Layers(HashMap::from([(
            (root, 0),
            Band {
                tree: root,
                anchor: piece,
                pieces: HashSet::from([piece]),
                parts,
            },
        )])));
        world.run_system_once(mirror).unwrap();
        assert!(world.resource::<Layers>().0[&(root, 0)].parts.grown);

        // Steady frame: nothing new -> not grown.
        world.run_system_once(mirror).unwrap();
        assert!(!world.resource::<Layers>().0[&(root, 0)].parts.grown);

        // Spawn an unrelated `PositionType::Absolute` sibling not in `band.pieces`: must not
        // set `grown`, so this band's camera is not held back.
        world.spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            ChildOf(root),
        ));
        world.run_system_once(mirror).unwrap();
        assert!(!world.resource::<Layers>().0[&(root, 0)].parts.grown);

        // Spawning a new piece that IS in `band.pieces` still marks `grown`.
        let new_piece = world
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ChildOf(root),
            ))
            .id();
        world
            .resource_mut::<Layers>()
            .0
            .get_mut(&(root, 0))
            .unwrap()
            .pieces
            .insert(new_piece);
        world.run_system_once(mirror).unwrap();
        assert!(world.resource::<Layers>().0[&(root, 0)].parts.grown);
    }

    /// The world's camera stays the one camera of `iso::Eye` with a band's beside it (#2639).
    #[test]
    fn a_bands_camera_is_none_of_the_worlds() {
        let mut world = World::new();
        let world_camera = world.spawn(Camera3d::default()).id();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut pictures = Assets::<Image>::default();
        let mut materials = Assets::<Picture>::default();
        let tree = world.spawn_empty().id();
        let parts = {
            let mut commands = Commands::new(&mut queue, &world);
            make(
                &mut commands,
                (&mut pictures, &mut materials),
                tree,
                (Vec2::new(1024.0, 768.0), 1.0),
            )
        };
        queue.apply(&mut world);
        assert!(world.get::<Camera>(parts.camera).is_some());
        let mut eyes = world.query_filtered::<Entity, crate::iso::Eye<With<Camera>>>();
        assert_eq!(eyes.iter(&world).collect::<Vec<_>>(), vec![world_camera]);
    }

    /// A band created or retreed after its root was spawned still copies the root's `Node` onto
    /// `parts.root` even when the root's `Node` did not change on that frame (#6331: Esc menu
    /// unveiled after `Unveils`, reused `tooltip::Root`, and split taskbar bands).
    #[test]
    fn a_bands_root_syncs_style_when_created_or_retreed_after_root_spawn() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Layers>()
            .add_systems(Update, mirror);
        let screen = Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Px(0.0),
            margin: UiRect::left(Val::Px(-512.0)),
            width: Val::Px(1024.0),
            height: Val::Px(768.0),
            ..default()
        };
        let bar = Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            bottom: Val::Px(0.0),
            margin: UiRect::left(Val::Px(-512.0)),
            width: Val::Px(1024.0),
            height: Val::Px(92.0),
            ..default()
        };
        let first_tree = app.world_mut().spawn(screen.clone()).id();
        let second_tree = app.world_mut().spawn(bar.clone()).id();
        // Run `mirror` once before the band exists so neither root's `Node` is marked changed.
        app.update();
        let mirror_root = app.world_mut().spawn((Node::default(), Mirror)).id();
        let pool = app.world_mut().spawn((Node::default(), Mirror)).id();
        let mut parts = parts_of(mirror_root, pool);
        parts.mirrors.insert(first_tree, mirror_root);
        app.world_mut().resource_mut::<Layers>().0.insert(
            (first_tree, 0),
            Band {
                tree: first_tree,
                anchor: first_tree,
                pieces: HashSet::from([first_tree]),
                parts,
            },
        );
        app.update();
        assert_eq!(app.world().get::<Node>(mirror_root), Some(&screen));
        // Retree to `second_tree` while its `Node` is unchanged.
        use bevy::ecs::system::RunSystemOnce;
        app.world_mut()
            .run_system_once(move |mut commands: Commands, mut layers: ResMut<Layers>| {
                let band = layers.0.values_mut().next().expect("one band");
                band.tree = second_tree;
                retree(&mut commands, &mut band.parts, second_tree);
            })
            .expect("retree runs");
        app.update();
        assert_eq!(app.world().get::<Node>(mirror_root), Some(&bar));
    }

    /// A matched pooled mirror node copies `ImageNode` fields beyond `(image, rect)` (such as
    /// `flip_x`/`flip_y`) even when the new original's `ImageNode` is unchanged (#6331).
    #[test]
    fn a_reused_mirror_node_syncs_unchanged_image_flags() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Layers>()
            .add_systems(Update, mirror);
        let rect = Some(Rect::new(0.0, 0.0, 38.0, 18.0));
        let plain = ImageNode {
            rect,
            flip_x: false,
            ..default()
        };
        let flipped = ImageNode {
            rect,
            flip_x: true,
            ..default()
        };
        let first_tree = app.world_mut().spawn(Node::default()).id();
        let first_child = app
            .world_mut()
            .spawn((Node::default(), plain, ChildOf(first_tree)))
            .id();
        let second_tree = app.world_mut().spawn(Node::default()).id();
        let second_child = app
            .world_mut()
            .spawn((Node::default(), flipped, ChildOf(second_tree)))
            .id();
        let mirror_root = app.world_mut().spawn((Node::default(), Mirror)).id();
        let pool = app.world_mut().spawn((Node::default(), Mirror)).id();
        let mut parts = parts_of(mirror_root, pool);
        parts.mirrors.insert(first_tree, mirror_root);
        app.world_mut().resource_mut::<Layers>().0.insert(
            (first_tree, 0),
            Band {
                tree: first_tree,
                anchor: first_child,
                pieces: HashSet::from([first_child]),
                parts,
            },
        );
        // First pass populates the mirror and clears change detection on `second_child`'s `ImageNode`.
        app.update();
        let reused = app.world().resource::<Layers>().0[&(first_tree, 0)]
            .parts
            .order[0];
        use bevy::ecs::system::RunSystemOnce;
        app.world_mut()
            .run_system_once(move |mut commands: Commands, mut layers: ResMut<Layers>| {
                let band = layers.0.values_mut().next().expect("one band");
                band.tree = second_tree;
                band.anchor = second_child;
                band.pieces = HashSet::from([second_child]);
                retree(&mut commands, &mut band.parts, second_tree);
            })
            .expect("retree runs");
        app.update();
        let mirrored = app.world().get::<ImageNode>(reused).expect("reused image");
        assert!(mirrored.flip_x);
    }
}
