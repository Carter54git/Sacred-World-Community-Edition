# Rendering: Bevy and wgpu, Vulkan, 4K and HD assets

## Summary

* The renderer is written from scratch on **Bevy 0.20 / wgpu 30**: Vulkan by default on Windows and Linux, DX12 as the fallback on Windows, Metal on macOS, Vulkan or GLES on Android, WebGPU in the browser (M8, #5893).
  The code of the original renderer (D3D7) is not ported; only facts are taken from it: the projection, the diamond geometry, the order of passes.
* The scene stays isometric under an orthographic camera with the original's angle, but becomes a real 3D scene: **the ground is a mesh from the heightmap**, objects are sprites in world space with depth, characters are skeletal glTF models with lighting and shadows.
* **4K:** rendering at native resolution; by default the same area of the world is visible as in the original at zoom 1.0 (§3.4).
  The UI and text are scaled separately from the scene, with the window's height, and rasterized at the window's resolution (§3.5).
* The main limit of the image is the 256² ARGB4444 textures without mipmaps.
  The base textures go to the game as KTX2 with BC7 and mipmaps since M3 (#700); **HD packs** remove the size limit (milestone M7): offline upscaling with free models into masters that the converter's stage B packs the same way, path-based substitution on top of the base assets.
* The original's bottleneck is about 9,600 draw calls per frame on the CPU (community-reported).
  A few large meshes (a sector's ground, a page of sprites) and Bevy's GPU skinning remove it; the budget is 60 fps at 3840×2160 on a mid-range graphics card.

## 1. How the original renders (facts to reproduce)

| Aspect | Fact | Status |
|---|---|---|
| API | Direct3D 7 TnL HAL through the `dxDriver7` wrapper; about 17 render states and 2 texture stages | confirmed |
| Resolution | hardcoded 1024×768; the screen center 512/384 is hardcoded in 17 places in the code | confirmed |
| Projection | `ortho(±267·zoom, ±200·zoom, −600, 2500)`: 534×400 world units on 1024×768 at zoom 1; zoom 0.5–2.0 | confirmed |
| Ground | diamonds of ≈96×48 pixels at zoom 1; 18 diamonds per 256×256 texture sheet; corner heights are int8 in steps of 5 (78.4% of cells are flat) and shift the screen Y by h/zoom; corner lighting is gray values | confirmed |
| Depth | sprites get their depth from a formula of screen Y, height and the `atan 0.5` angle (2:1 dimetric) | confirmed |
| Objects | static objects and sprites are quads, point-filtered, blended by their alpha (`SRCALPHA`, `INVSRCALPHA`) after an alpha test (`ALPHAREF 0x40`, `GREATER`); the miniatures without the test (docs/re/drawing.md) | confirmed |
| Characters | Granny meshes; CPU skinning twice per frame (the model and the flat shadow) | confirmed |
| Shadows | a mesh flattened onto the ground, through the stencil; with 16-bit color there is no stencil | confirmed |
| Fog | D3D fog is not used; "fog" is a weather sprite effect | confirmed |
| Textures | ARGB4444 and A8R8G8B8 (bytes B, G, R, A), no mipmaps, no DXT | confirmed |
| Fonts | rasterized through GDI into 256² pages | confirmed |
| Frame order | tile rows top to bottom → blend layers → water and lava → static sprites → models → effects → UI | community-reported |
| Load | ≈9,600 draw calls and 8,400 texture switches per frame at zoom 2, the widest view | community-reported |

Details: the floor cell, the heights and the UV table in docs/02, §5.2–5.4; the render states from `tools/analysis/render/d3d7scan.py`.

## 2. What we change

| Original | New renderer | Why |
|---|---|---|
| Ground quads offset along screen Y | a terrain mesh from the same heights in world coordinates, unlit, with the original's corner light as its vertex colour | no tile "jitter"; one depth for the ground, the sprites and the models |
| 1024×768 and a fixed far plane | any resolution; depth is computed from the visible area | 4K and wide screens without clipping |
| Per-vertex lighting only | the original's light and night colours, multiplied over the drawn frame in a fullscreen pass (docs/decisions/drawing.md, "Night as a pass over the frame"); a fixed directional light and an ambient light for the models | the original's look by day and by night |
| Flat stencil shadows | the same flattened meshes for the models, a coverage pass in place of the stencil (docs/decisions/drawing.md, "Models' shadows by coverage, not stencil"); the statics' shadows from the original's shadow atlas | Bevy's main pass has no stencil |
| CPU skinning | Bevy GPU skinning | takes the load off the CPU |
| Thousands of small draw calls | one ground mesh per sector, drawn from a pool of tile sheets that the loaded sectors share, one sprite mesh per page of 2,048 × 2,048 | 60 fps in 4K |
| 256² GDI fonts | Bevy's text (parley) at native resolution; the original TTFs; a free Unicode font is planned | crisp text at any scale |
| No mipmaps | a full mip chain in the KTX2 textures that the GPU samples (#700, docs/decisions/drawing.md, "Textures as KTX2 with mipmaps"); the ground's tile sheets are filtered linearly without them, and the sprites' pages carry 4 levels of their own, which stand in where the screen shrinks the sprites (#839; docs/decisions/drawing.md, "Linear filter at every zoom") | no shimmering when zoomed out |

Fidelity of the image is not a goal: differences are acceptable if the game looks better and reads the same.
Where the game draws as the original does instead, a row of docs/decisions/drawing.md says why (§3.6).

## 3. How the Bevy renderer is organized

### 3.1 World

* **Sectors** are streamed in around the hero: the 3 × 3 about the hero's (`sectors::LOAD_RADIUS`, a constant, not a setting).
  For each sector, a terrain mesh is built at load time: a quad per cell, its corners' heights from the converted data, its texture coordinate the flat screen position in the sector.
* **The tile sheets** are the layers of an array texture that the loaded sectors share (`sheet_pool`, #2484): each 256² sheet is a layer; the places of the 18 diamonds in a sheet come from a table recovered from the code (`tools/analysis/world/uv_table.py`).
  The ground's shader composes a cell's tile and its blend layers through their masks, texel by texel (§3.6).
* **Water and lava** are surfaces of their own over their beds, their materials' frames cycling as the original's (§3.6); there is no sky reflection.
* **Static objects** (trees, houses, decorations) are sprite quads in the plane of the screen, each at the depth of its cell (§3.6).
  The camera looks at a constant angle, so the quads are oriented once at load time.
  Their opaque texels are sorted through the depth buffer; the translucent ones go in a separate sorted pass.

### 3.2 Characters and items

* glTF models from the converter with the Bip01 skeleton; materials are PBR with standard parameters, with no claim to accuracy.
* Animations are glTF clips; Bevy's animation graph blends walking, running, attacks and skills.
  Blend parameters from Granny (ADSR, durations) are carried over approximately.
* Weapons and armor are attached to bones by name; changing equipment swaps meshes without rebuilding the skeleton.

### 3.3 Effects

* The original's effect classes are described in code, not in data: each is a function of `opensacred-rules`' `particles` that fills one machinery of emitters, colour ramps, sizes and lifetimes.
* The executor is our own, on the CPU: `opensacred-rules`' `particles` runs the original's particle systems and `fx` draws them as billboards (#1092, docs/re/effects.md).

### 3.4 Camera and visible area

* An orthographic camera at a pitch of 30°, under which a cell shows the original's 2:1 diamond; the original's `atan 0.5` is the angle of its own view of the models (§3.6).
* The base visible area is the original's 768-pixel-high screen at zoom 1, 607 world units tall (534×400 in the units of the models, §3.6); at 3840×2160 it fills the whole screen, keeping the proportions by height.
* Zoom spans the original's range of views (0.5–2.0, §1).
* The ground and the sprites are filtered linearly at any zoom, each texel weighted by its alpha (docs/decisions/drawing.md, "Linear filter at every zoom"); a point filter and a sharp bilinear one were tried and dropped (#124, #136).

### 3.5 UI and text

* A new interface in Bevy UI, laid out on the original's 768-pixel-high screen and scaled with the window's height (`hud.rs`), whatever the desktop's scaling: the window's scale factor is fixed at 1 (`main.rs`).
  The settings hold no scale of the interface (docs/10 §3).
* Text: Bevy's text (parley) at native resolution.
  The original fonts (`ANTQS__.TTF`, `CAROLING.TTF`) are converted by `opensacred-convert ui`; the game sets its words over the world in `ANTQS__.TTF` (`game::FONT`), and its debug panels and console in Bevy's default font.
* The original's interface images are assembled at the original's pixels, one to one, into pictures that are scaled to the window and filtered once (`ui_layers`, #2636; docs/decisions/interface.md, "Interface assembled at the original's pixels"); no nine-slice stretching is used.

### 3.6 What `opensacred-game` does

The game (`crates/opensacred-game`, Bevy 0.20) implements R1 and R2, and R3 as M5 closed it on 2026-11-09 (§8): the shadows, day and night, the weather and the effects (#1092).
Where it departs from §2 and §3.1–3.4, it mostly draws as the original does, on purpose, and a row of docs/decisions/drawing.md says why (the sprites' depth and alpha, the liquids, the night, the models' shadows, the linear filter); a departure that is interim says so below.

* **Camera:** orthographic, yaw 45°, pitch 30° (sin 30° = 1/2 gives the 2:1 diamond), in the original's world units (a cell is 24·√5 = 53.67 units, the edge of its diamond in pixels; 1.26 pixels a unit), scaled so that a cell's diamond is 96 × 48 pixels at zoom 1 and the view is as tall as the original's 768-pixel screen at any resolution (607 world units).
  The "534 × 400" of §1 and §3.4 is in the units of the models, which the original projects at 1.92 pixels a unit while its ground is drawn in 2D: so a model unit is 1.52 world units (`iso::MODEL_SCALE`), and the hero stands about 120 pixels tall at zoom 1, matching the well and the bench beside the village's citizens; the creatures' speeds take the same factor.
  The original's depth formula names the angle `atan 0.5` (26.6°); the 30° pitch keeps the 3D ground on the 2D diamonds exactly.
  The same camera draws the models and the effects, which the original draws in a view of their own that looks down at `atan 0.5`: what lies flat in their frame shows a ninth deeper on the screen and the models a thirtieth lower (docs/decisions/drawing.md, "Models and effects seen as the ground is").
  The zoom is the original's number, the camera's scale (`iso::ZOOM`), as the original's zoom scales its projection `ortho(±267·zoom, ±200·zoom, …)` (§1, docs/02 §5.3): zoom 2 shows twice the world, the widest view, and 0.5 half of it (#330: the game's number was the inverse).
  The wheel steps the zoom by a tenth a notch, turned forward bringing the world closer.
* **Colour:** no display transform: the camera has `Tonemapping::None` and no debanding, so the art's texels reach the screen as they are, as in the original (Bevy's default TonyMcMapface turned 250 into 193 and 224 into 181, and took 6 % of the chroma; #28).
  The lit models looked the same either way, so the lights stay.
  The frame holds sRGB values, in a target of `Rgba8Unorm`, and the blending takes them as they are, as the original's Direct3D 7 device blends its frame's 8-bit values (`srgb`, #109): Bevy's own sRGB compositing, which Bevy grants to 2D cameras alone, granted to the 3D camera, since every material of the game encodes its colour last (`post.wesl`, `standard.wesl`) and the HUD gives Bevy's interface its colours and images in those values; Bevy's last pass decodes the frame onto the window.
  The sRGB target before blended in linear light, so a translucent dark texel darkened less than in the original: black at half its alpha over a grey of 128 left 92 rather than 64.
* **Ground:** per sector, a mesh of the cells with their corner heights and light as vertex colour, unlit, whose texels the ground's shader composes from the tile sheets (`terrain::GroundMaterial`, `ground.wesl`, #2484): each texel of its cell's stack of layers, the ground tile and each floor overlay through its mask's alpha or its own, in integers.
  The sheets lie in an array texture that the loaded sectors share (`sheet_pool`, §4); a sector sends its distinct stacks, some 3,000 words, and a 64 × 64 table of where each cell's stack begins.
  Until #2484 each sector's stacks were composed on the CPU into an atlas of its own (748 slots for the median sector, 7.7 MB), whose slots' diamonds lay edge to edge since #1651; the shader holds a texel past a sector's edge at the edge of its diamond's row, as it did then.
  The material filters the ground as the one image the original's frame makes of the diamonds: the texture coordinate is the flat screen position in the sector, and each of the four texels around a fragment comes from the cell it lies in, so that the cells' edges blend as their insides do; filtering each cell alone left a step at every edge, a grid of diamonds once magnified (across the edges the steps were 4 times those inside at 2.8 pixels a texel, against 1.3 now).
  It takes the texels as stored and multiplies them by the light in sRGB values, then decodes the product, as the original multiplies the 8-bit values (docs/02 §5.3); a `StandardMaterial` multiplies its vertex colour in linear light, which left shaded ground too light (a light of 128 kept 73 % of the brightness instead of 50 %).
* **Objects:** each sprite and miniature is a quad in the plane of the screen at the depth of its cell's centre at height 0, whatever the cell's height, as the original orders its lists by the cells alone (#112), drawn in two passes (docs/decisions/drawing.md, "Sprites' opaque and translucent texels apart"): its opaque texels through the depth buffer, then the others blended by their alpha, after the original's alpha test for the sprites, the blended things in layers in the original's order (`blended`, docs/re/drawing.md).
  The shader filters the four texels around a sample linearly, each colour weighted by its alpha, so that the transparent texels, black in the atlases, do not darken the edges.
  A sector's sprites are read when the sector is built, each as the converter assembled it from its pieces, one to one (#838; docs/02 §5.6), and packed into pages of 2,048 × 2,048 (the start's 3 × 3 sectors use 489 sprites), one mesh per page: filtering each piece in its own atlas left a step at every piece's edge, a line on roofs and walls once magnified, and the samples keep to the sprite's own texels (`sprites.wesl`).
  A page holds each sprite at multiples of 8 texels with its 4 levels (docs/02 §12.2, #839), so that its texels at a level are its texels shifted right by the level, and the shader takes the levels where the screen shrinks the sprites: the texels a pixel spans, the same over the whole screen as the camera is orthographic, give a fractional level, whose two nearest are filtered and blended, the image alone where a texel covers a pixel or more.
  Until #838 the game assembled them itself, decoding every atlas their pieces lay in.
  A sprite's image is its width and height from its pieces' smallest corner, past which its pieces are transparent (docs/02 §3.3): where the art is cut at its edge to go on in another sprite, the edge's texels reach the edge, rather than fading into the transparent texels past it, which let what lay behind the two sprites show as a line between them (#35).
  The shader places a sprite's corners on screen from the original's pixels, whole numbers that an `f32` holds exactly across the world, rather than from their world positions, which each sprite works out from its own cell's anchor and which round apart by a sixteenth of a unit at the world's coordinates: where two floors met at one pixel of the original, a column of pixels at zoom 0.5, the closest view, fell in neither and showed what lay under them (#113).
  Miniatures take their square of their type's atlas, one mesh per atlas.
  The trees, the walls of type 25 and the floors of type 29 drawn after the hero fade about it as the original's do, from 50 out of 255 at the middle of its figure to whole 190 pixels off (docs/re/drawing.md, "The trees about the heroes").
  The statics' shadows are quads of the cells of the original's shadow atlas (`SHADOW_TREE00`) at each static's foot, a rectangle or leaning right, drawn by the sprites' shader in its blended pass, list 1 between lists 0 and 2 and the furniture's with their sprites, fading out by night (docs/re/drawing.md, "The statics' shadows").
  Sprites at one depth (one cell's, or those of the cells of one diagonal) come forward a little in the original's order, by their cell's place along the screen's right and their place in the cell's chain (`sprites.wesl`, docs/re/drawing.md), the depth taken from the cell's centre relative to the point the camera looks at; the camera's depth range is 10,000–30,000 units, a thousandth of a unit a step of the depth buffer.
  The ground lies 5,000 units behind along the line of sight, so it never hides an object (the original draws it first); the underlay types go behind the ordinary sprites (draw lists 0 and 2, by the object's mask) and the types of list 4 in front of them (docs/02 §6.1).
  The liquids' surfaces lie between the ground and list 0, and the miniatures of the liquid cells under them, as the original draws those before the surfaces (docs/re/drawing.md).
  The models (the hero, the NPCs and their weapons, the start script's objects) take their cell's place too, after the cell's statics, with a hundredth of their own depth (`models.wesl`, docs/re/drawing.md): a sprite covers a model whole or not at all, as in the original, which draws them in its lists without depth.
  Among themselves the models are ordered by their true depths, which a depth prepass of the models alone holds (`prepass.wesl`, `nearest.wesl`, #998).
* **Water and lava:** each liquid cell shows the frames of its sector's liquid material (`B_WATER`, `C_LAVA`, …), a frame over 4 × 4 cells, cycling in 2,048 ms as the original does, each cell's surface flat at height 0 and each corner as opaque as the bed is deep there, the bed's height times the material's factor, and under the clear waters' surfaces their second layer, the frames again over 2 × 2 cells added to the frame, brighter over the deeper bed and gone by night (docs/re/liquids.md, docs/decisions/drawing.md, "Clear waters' second layer per cell").
* **Streaming:** the 3 × 3 sectors around the hero's are built off the main thread, two at a time, and spawned one a frame; farther than two sectors they go.
* **Characters:** the hero (`--class`: any of the eight heroes, the Seraphim, the Gladiator, the Battle Mage, the Wood Elf, the Dark Elf, the Daemon, the Dwarf and the Vampiress) as its glTF with idle, walk and run clips, starting at its start script's `StartPosition` blended by `AnimationTransitions`, at the creature's walk and run speeds (Shift held walks), round the cells it may not walk on by the client's rule and search, and through the doors onto the buildings' inside layers (docs/re/movement.md); the start script's NPCs in the clips the client plays standing by the class of what they hold (docs/re/motions.md), holding their weapons and shields as the client equips them (docs/re/equipment.md), and its objects (1,990 in the Seraphim's: barrels, chests, book stands, coffins, signposts); the NPCs of the quests the start enters, the Seraphim's novice walking into the chapel as the first quest sends her (docs/decisions/netscript.md, "NPCs sent by scripts walk the hero's way").
  The hero, the NPCs and the chests, barrels and the like of the start script cast the original's shadows, their meshes flattened onto the ground at their height, leaning up and to the right (docs/re/drawing.md, "The models' shadows"; docs/decisions/drawing.md, "Models' shadows by coverage, not stencil").
* **Creatures:** the creatures of the sectors' `Init` and `Enter` functions and of their `FillSector` records (docs/re/spawning.md), their life while no foe is near (docs/re/ai.md), and the fight between them and the hero (docs/re/fight.md); the buildings' doors open and close (#274).
  The damage numbers (their rise, fade and layout read for #4240 and #4255, docs/re/fight.md, "A strike's resolution") and the creatures' lines (#270) are interface text over the world, in `ANTQS__.TTF` (`fight.rs`, `lines.rs`).
* **HUD:** the original's bar, the hero's portrait and the windows at the original's places (#1087, docs/re/interface.md; the windows' modules are listed in docs/11-code-map.md); the interface is laid out on a 768-pixel-high screen scaled to the window's height (`hud.rs`), its images assembled at the original's pixels and scaled once (`ui_layers`, §3.5), and the original's cursor (`MOUSE_MAIN` and the others, each in the top left 32 × 32 of its image) grows with the system's display scale exactly, 48 × 48 at 150 % (#2436; docs/decisions/interface.md, "Bar, portrait and cursor scaled").
  The menus, the pause, the debug overlay, the log, the console and the keys' help are Bevy UI on the same screen (docs/10).
* **Day and night:** the original's clock (08:00 at the start, a day in an hour) and phases, and the night's colour laid over the frame drawn by a fullscreen pass, as the original multiplies its art by its vertices' colour; lit by night by the light statics and the hero's own light (docs/re/daynight.md, docs/decisions/drawing.md, "Night as a pass over the frame").
* **Sound:** what plays is in docs/06 §2 and docs/re/sound.md.
  The game decodes a whole track into memory (`opus`, #701), so only the tracks playing are loaded.
* **Measured:** at 3840 × 2160 while the hero runs across sectors (`--benchmark`, music on, on a development machine with 32 logical cores), about 690 frames a second on 2026-10-18 with four compute threads (#40), and 750 at 1920 × 1080 with the hero standing; the slowest frames, 30 ms, came when sectors spawned.
  The day before, without the music and before the compute pool's limit, 650 to 775 while the hero ran across three sectors.
  Later the same day, with the ground filtered across the cells' edges, about 570 at 3840 × 2160 (#38); on 2026-10-19, running across sectors, 580 without the overlay and 566 with it (docs/10 §5, #170).
  Since the creatures, their life and the fight came (2026-10-20), on 2026-10-25 (`main` at #927, the hero standing at the Seraphim's start, `--hidden`, #928): 365 to 392 frames a second at 3840 × 2160 in three runs and 391 at 1920 × 1080, the slowest frames 22 to 24 ms, no stall.
  The two sizes giving the same rate, the frame is now bound by the CPU, the world's systems, rather than by the GPU (**estimate**: not profiled).
  Before the four compute threads, a few frames a run took 30–150 ms, with vsync too and with the hero standing: Bevy's compute pool had 24 threads, and with the main and render threads, the audio's and the rest of the system's there were more threads ready to run than cores, so a thread that lost its core waited for the scheduler's next tick.
  The stalls came in multiples of 15.6 ms, Windows' tick; ordinary systems (`propagate_parent_transforms`, `prepare_lights`) took 20–30 ms in them, a thread of the process that only slept a millisecond at a time woke up to 78 ms late, and another process's such thread up to 31 ms late; the sound crackled with them.
  The game gives the compute pool four threads (`COMPUTE_THREADS`, #2): no stall in the benchmark's runs since, and more frames.
  `--benchmark` counts the process's stalls (a thread of its own woken more than 20 ms late).
* **Looking at frames:** `--screenshot FILE` saves one frame once the scene is ready, `--record DIR` the next `--record-frames` (90) as `DIR/frame-NNNN.png`, with `--target` sending the hero off meanwhile: flicker and stutter show frame by frame.
  `--record FILE.mkv` (and the command `record FILE.mkv N`) records them into one Matroska file instead (#1226): the game writes its frames as raw BGRA (Matroska's VFW mode), each at its `Time<Real>`, and a text track of each frame's times (its number, Bevy's frame count, `Time<Real>` and `Time<Virtual>` with their deltas, whether the world is paused) into FFmpeg's standard input on a thread of its own, and FFmpeg encodes them losslessly in FFV1 (`bgra`, the frames' alpha opaque, as VLC shows FFV1's `bgr0` with its red and green swapped, #2643; `-fps_mode passthrough`: none dropped or repeated; `-enc_time_base:v demux`: each at its own time, where the time base of a frame rate guessed from the first frames put uneven frames two on one time, #2616), tagged with the game's version, the class, the sector, the window's size, the frames of settling and the command line (Matroska's tags read back in capitals).
  No PNG is encoded in the game's process: at 1920 × 1080 with the hero running, a recording of 300 frames into Matroska kept 60 frames a second (the slowest 25.5 ms), one into PNGs 36 (the slowest 66 ms), 2026-11-11 on an RTX 4080.
  The frames come back as the same pixels with `ffmpeg -i rec.mkv -fps_mode passthrough frame-%04d.png`, their times with `ffmpeg -i rec.mkv -map 0:s -f srt -`.
  FFmpeg's Matroska muxer writes its blocks' times in milliseconds and has no option for another scale, so that once it ends the game remuxes its file (the one asked for with `.part` after its name, #2667) into the one asked for (`mkv::remux`, #1227): a microsecond a unit (`TimestampScale` 1000), each frame's block and its times' event at the frame's exact time, a cluster a frame (a block's 16-bit offset from its cluster reaches 32.8 ms at a microsecond), the packets copied as they are, the info's duration, the cues and the seek head written anew; a block more than FFmpeg's millisecond from its frame's time fails the remux, which then leaves FFmpeg's file under the name asked for.
  FFmpeg's raw video takes the size that the stream's head names alone, and refused the frames of another size, so that a change of the window's size lost the recording or its frames silently: the recording now ends at the first frame of another size with the frames before it, and the log's warning tells the sizes and the frames kept (#2672).
  The game's end finishes a recording that still runs (`quit`, the window closed; #2667): the stream closes after the frames captured, and the game waits for FFmpeg's end and the remux, so that the file asked for holds them; cut off with the process, the recording left FFmpeg's file beside one cut short.
  A recording of 300 frames at 1920 × 1080 (1 GB) took 1.5 s more for the remux; its packets lie at the text track's times to the microsecond, all 300 decode and a seek finds its frame by the cues (2026-11-11).
  The game's whole mix goes with them as a third track (#1230): a tap (`sound_tap`) after the volume control on every channel's track, the movies' among them, adds each of Kira's chunks into a sum that the last tap of the chunk hands to the recording through a lock-free ring buffer (`rtrb`), from the chunk after the recording's first frame; Kira's sub tracks run their effects before their own volume, which stays 0 dB, and its main track sums them with no effect of its own, so that the sum is what goes to the device (#1228).
  The recording sets the mix's first frame at the time its chunk was summed against the frames' `Time<Real>` (which counts from its first update), as float PCM at the device's rate in blocks of 1,024 frames, silence before it, and cuts it at the last frame's end; FFmpeg encodes it into FLAC of 24 bits (`-sample_fmt s32`), and the remux puts each FLAC frame at its first sample's time by the frame's header.
  Without a sound device the recording has no sound, and the log says so.
  Measured on a movie's start (2026-11-11): its sound begins 43 ms after the frame that started it, the audio thread's buffer between the frame's command and its chunk, and its pictures show 47 to 94 ms after their times, so that the sound and the picture lie within a frame or two of each other.
  A capture of the desktop does not see the window (FFmpeg's `gdigrab` gets the wallpaper behind it).

## 4. Performance budget

| Metric | Target |
|---|---|
| Frames per second at 3840×2160, at the widest view (zoom 2, §3.6) | ≥ 60 on a mid-range graphics card |
| CPU time to prepare a frame | ≤ 4 ms |
| Draw calls per frame | hundreds, not thousands (batching) |
| VRAM for the base assets | ≤ 2 GB (only the hero's surroundings are loaded) |

The game holds the world's textures as uncompressed RGBA8: the ground's tile sheets without mipmaps in a pool that the loaded sectors share (since #2484, below) and the sprites' pages of 2,048 texels across with their 4 levels (#839), composed per sector (up to 21 MB each); only the textures of the loaded sectors and of the creatures in them are in memory at any one time.
An overworld sector brings 30 to 110 MB of them, which in one frame took it to 40 to 70 ms; a sector that comes in out of view sends them ahead of it instead, 8 MiB and one texture more a frame, and comes in the frame after its last (`sectors::Staged`, `UPLOAD_PER_FRAME`, #1651), while the sectors in view of a hero that arrives come in at once with all of theirs.
Only the sectors' textures wait so: Bevy's own limit of a frame's uploads (`RenderAssetBytesPerFrame`) would hold back the meshes that the particles, the ripples and the butterflies make anew every frame too, and Bevy drops an asset's last upload as it takes a new one, so they would vanish for the frames they waited.
A minute's run across nine sectors coming in had its slowest frame at 32 ms after, against 71 and 141 ms before (#1651, `benchmark 60` on a development machine).
A hero that arrives on the overworld waits for the four sectors in view (#1650), and their builds spread their tile sheets, their atlases' bands of rows of slots, their sprites and their pages over a pool of half the logical cores (`parallel`, #1654).
The four decode their tile sheets once between them (`terrain::Decoded`: some 400 reads, 170 sheets), and the archives read their entries at their offsets through a file kept open (`opensacred_data::archive::Archive`), where opening the file anew took some 40 µs a read and did not get faster over threads.
The four built in 26 to 56 ms after against 116 to 172 before, and the arrival's frame took 109 to 183 ms against 264 to 278 (the original's 67 to 83, docs/02 §5.1; the jumps of `cell` about the start, on a development machine).
Most of the rest is the upload of the four sectors' textures, some 200 MB, which Bevy prepares one after another in the render world, some 90 ms.
Made on the GPU by the build threads instead, through buffers of their own mapped as they were made or through `Queue::write_texture`, they took as long or longer, the copies held back by the memory's bandwidth and the queue's lock: only fewer bytes would shorten it (#1656).
Since #1656 the arrival waits for the sectors that the camera's view shows by its zoom and the window's proportions, each sector's diamonds widened by how far what it draws reaches past them (`sectors::in_view`, `world.ron`'s `reach`): over eight jumps of `cell` on the overworld at 1,920 × 1,080, at zoom 1 2.6 sectors and the arrival's frame 31 to 102 ms, 65 on average, and at the widest zoom 4.5 sectors and 58 to 132 ms past the first jump, where half a sector along either axis of the ground had taken 3.5 at any zoom and left out the tall sprites of a sector below the screen's edge.
Since #2484 the ground is composed by its shader from the tile sheets (`ground.wesl`, `sheet_pool`), where each sector sent an atlas of its composed stacks of layers, 7.7 MB for the median sector and 20 to 30 MB on the overworld about the start.
The sheets lie in a 2D array texture of 1,024 layers of 256 × 256 texels, 256 MB, which the loaded sectors share: a sheet is written into a layer of its own through the render queue as the first sector that takes it comes in, and its layer is free again once the last such sector is gone.
The most distinct sheets that 4 × 4 sectors of the world take is 576, and those that one sector takes 248 (a scan of the 6,050 sectors, 2026-11-10), so that the 3 × 3 loaded about the hero and those coming in fit with room to spare.
A sector sends its stacks, a texture of some 3,000 words, and the sheets the pool does not hold yet, which a sector coming in out of view sends ahead of it as its textures, 8 MiB a frame (`Ground::stage`).
Each texel composes its cell's stack, the ground tile and each overlay through its mask's alpha or its own, in integers as the atlas was composed, so that the frames are the same: the synthetic scene of the screenshot test to the texel, and the start's chapel but for what moves (2026-11-10).
Over the eight jumps of `cell` of #1656's kind at 1,920 × 1,080, the sectors in view built at once in 4 to 48 ms against 6 to 81 before, and the arrival's frame of the three jumps onto the overworld's larger sectors took 35, 62 and 23 ms at zoom 1 against 62, 123 and 46 before, and 58, 124 and 21 ms at the widest zoom against 87, 190 and 38 (the others alike, about 18 ms, the first jump's above 130 ms in both).
The frame rate at 3,840 × 2,160 at the widest zoom by the start stayed as it was, 107 to 110 frames a second against 109 to 111 (`--benchmark 10`, two runs each).
The cameras that draw the items' models into the interface's pictures (the weapon sets', the backpack's and the windows' grids that it draws, the equipment's, the held item's) draw only in the four frames after something of their render layer changed, a part made, gone, moved, shown or hidden, a mesh, a material or a texture of one changed or still loading, or the camera itself, and while a render pipeline is still being made; their pictures keep their last drawing between, as an inactive camera keeps its target's (`item_pictures`, #2660).
Research #2637 measured 1.89 ms a frame saved with the inventory open at 3,840 × 2,160; with the frames held at 60 a second by a locked desktop, the game's process took 1.49 s of the CPU a second against 1.63 (three runs each, 2026-11-13), the GPU's load the same.
The interface's bands draw so too (`ui_layers::drawing`, #2661): a band's camera draws in the three frames after a write into its mirror (a style, an image, a colour, a visibility, an order, a scroll, a child; a turn of a node that holds a piece of it), an image of it come in or changed, the window's size or its tree changed, and while a render pipeline is still being made; a node's image is compared with its mirror's, as modules write theirs every frame unchanged.
In a game no band's camera draws while nothing changes, where three drew every frame, and none of six with the inventory open; at 60 frames a second the game's process took 1.30 s of the CPU a second against 1.48 with the inventory open, and 1.30 against 1.38 in a game (three runs each, 2026-11-13).
The camera of what the night leaves untinted (`iso::Untinted`) draws only while a part of its layer shows within the view and a margin of a quarter of it (`daynight::on_demand`, #2662): a part made, put on the layer or shown in the frame, else one shown whose bounds (Bevy's, or its mesh's for an effect that Bevy does not cull) the frame before's transforms put in the view; the interface goes to the world's camera meanwhile (`IsDefaultUiCamera`), after the night's pass as before, and the camera's lights take one cluster.
Research #2637 measured some 1 ms a frame of it at 3,840 × 2,160; by day it stood idle in two of seven sectors tried about the start (the fires, the items' glitter and the champions' rank symbols keep it drawing), where the graphics card drew 2 to 3 W less at 60 frames a second (four runs, 2026-11-13).
The menus' water (`ripples`) is drawn as high as the original's screen, 768 pixels, and scaled with its picture by the interface, as the original's joins its picture at its pixels (#2663): drawn at the window's height, its three passes took 1.69 ms a frame at 3,840 × 2,160 (research #2637); on the main menu at that size the graphics card drew 39.4 W against 41.1 and its load was 36.6 % against 37.4 (three runs each, the frames held at 60 a second, 2026-11-13), and the water shows softer, at the picture's own sharpness.
The models', the items' and the effects' textures come as KTX2 since #700, the opaque ones in BC7 with their mip chains, a byte a texel; those with alpha in 8-bit RGBA (docs/decisions/drawing.md, "Textures as KTX2 with mipmaps").

## 5. HD assets (milestone M7)

1. **Selection:** ground and tiles, characters and weapons, UI, effects, in order of visibility.
2. **Upscaling:** free models: Real-ESRGAN through ncnn-vulkan (BSD-3) or waifu2x-ncnn-vulkan (MIT); the Rust option is ONNX models through the `ort` crate.
3. **Alpha channel:** ARGB4444 gives 16 transparency levels; the alpha is upscaled separately and smoothed, otherwise the edges become jagged.
4. **Ground tiles:** upscaling the whole 256² sheet, followed by a check of the diamond seams; if needed, upscaling with overlap.
5. **Packing:** KTX2, BC7 for PC, ASTC or UASTC for Android, a full set of mipmaps.
6. **Hooking up:** the `assets-hd/` directory holds the HD masters at the same relative paths; stage B is to build them into overlay archives, which the game already reads before the base ones (`files`, the assets' `overlays/`, #699).
7. **Size:** upscaling all textures ×4 gives ≈25 GB in BC7 (estimate), so HD packs are selective and separate.

HD packs are derived from the game assets and, like the assets themselves, are not published.
An HD pack is a mod of the asset layer alone, built into a folder among the player's mods (docs/13 §2.1).

## 6. Platforms

| Platform | wgpu backend | Specifics |
|---|---|---|
| Windows 11 x64 | Vulkan; DX12 as fallback | the main target; the game names no backend and the settings hold no such choice (docs/10 §3): Bevy takes Vulkan where the system has it, else DX12, and the `WGPU_BACKEND` variable names another for a run (§7) |
| Linux | Vulkan | the same functionality |
| macOS on Apple silicon | Metal | the same functionality (M8, #3956); a player's build from source drew the game on a Retina screen at the scale of 2 (#3937) |
| Android | Vulkan; GLES as fallback | a smaller streaming radius; ASTC; touch controls |
| Browser (WebAssembly) | WebGPU | M8 (#5893), architecture researched first (#5894); local converted assets only |

## 7. Testing

* **Screenshot tests:** a headless render of test scenes (a sector, a character, an effect) to PNG and comparison with a reference within a tolerance.
  **Implemented 2026-10-17** for a sector: `opensacred-game`'s `scene_tests` writes a synthetic world in the converter's formats (a patterned tile sheet, a frame of water, a sector with a hill, a pond and light, trees and an underlay slab), renders it through the game's terrain, liquid, sprite and camera code into an image with no window, waits until every texture is loaded and no pipeline compiles, and compares it with `crates/opensacred-game/tests/screenshots/scene.png` in blocks of 4 × 4 pixels (at most 1 % of the blocks may differ by more than 12 levels; a 2 % zoom fails).
  It needs no game files, so CI runs it, on Mesa's software Vulkan; the reference was rendered on a development machine's GPU, and Windows' software adapter (WARP, `WGPU_BACKEND=dx12 WGPU_FORCE_FALLBACK_ADAPTER=1`) matches it too, in 70 s instead of 1: neither differs in any block, while a 2 % zoom differs in 6.5 % of them.
* **Cross-check with the original:** reference frames of the original, which runs on Windows 11 without a wrapper in a 1024×768 window (docs/09 §2.2), in 32-bit color mode (`GFX32 : 1`, the GOG default), for visual cross-checking, with no requirement for pixel matching.
  A frame whose draw calls have to be inspected is captured in RenderDoc through dgVoodoo2, since RenderDoc does not capture D3D7 (docs/03 §1).
* **Debugging:** RenderDoc, the Vulkan SDK validation layers, Bevy's built-in diagnostics (frame time, number of draw calls).
  In the game, F7 shows the frame rate and times and F12 the log (docs/10 §5, #170, #169, #1536).

## 8. Rendering milestones

| Step | Result | Plan milestone |
|---|---|---|
| R1 First sector | terrain mesh, tile atlas, orthographic camera, 4K | M2 |
| R2 Slice | sector streaming, sprite objects, hero with animations, water | M2 |
| R3 Full world | all object types, shadows, day and night lighting, weather, effects (the effects, the last of them, came with M5, closed 2026-11-09; §3.6) | M5 |
| R4 4K polish | graphics settings (the options window's graphic settings came, #2340; the interface scales with the window's height, §3.5) | M6 |
| R5 HD pipeline | upscaling, KTX2, path-based substitution | M7 |

## Open questions

1. How well upscaling copes with 4-bit alpha: check on a sample in M7.

## Sources

* Heights, the floor cell and the UV table: docs/02, §5.2–5.4; `tools/analysis/world/uv_table.py`.
  Render states: `tools/analysis/render/d3d7scan.py`.
* Community measurements and workarounds (sacred-bild), behavior at high resolutions: docs/09, §2.
* Bevy 0.20: bevy.org/news/bevy-0-20; wgpu 30.0.1: crates.io.
