use std::fs;

use opensacred_data::world::{Cell, Sprite};

use super::*;

/// The order of drawing's shader library.
pub(crate) const ORDER: &str = include_str!("../order.wesl");

/// A constant `name` of a shader's `source`: the order of drawing (`order.wesl`), which the
/// sprites' shader uses, or the models' shader.
pub(crate) fn shader_constant(source: &str, name: &str) -> f32 {
    let line = source
        .lines()
        .find(|l| l.starts_with(&format!("const {name}: f32 = ")))
        .unwrap();
    let value = line.split('=').nth(1).unwrap().trim().trim_end_matches(';');
    // A number, or a quotient of two.
    let number = |text: &str| text.trim().parse::<f32>().unwrap();
    value
        .split_once('/')
        .map_or_else(|| number(value), |(a, b)| number(a) / number(b))
}

/// Writes an 8-bit RGBA texture of `width` × `height` pixels, all of `colour`, as the converter
/// writes the world's atlases.
fn write_atlas(path: &Path, width: u32, height: u32, colour: [u8; 4]) {
    let pixels: Vec<u8> = (0..width * height).flat_map(|_| colour).collect();
    let file = texture::write(texture::Encoding::Rgba8, width, height, &[pixels]).unwrap();
    fs::write(path, file).unwrap();
}

/// A sprite of `width` × `height` pixels whose image covers it whole.
fn whole(width: u16, height: u16) -> Sprite {
    Sprite {
        width,
        height,
        rect: [0, 0, width, height],
    }
}

/// Writes the image of each of `sprites` under `dir/world`, all opaque white, as the converter
/// writes them (#838, #839).
fn write_sprites(dir: &Path, sprites: &Sprites) {
    fs::create_dir_all(dir.join("world").join(opensacred_data::world::SPRITES_DIR)).unwrap();
    for (id, sprite) in sprites.sprites.iter().enumerate() {
        let Some(sprite) = sprite else { continue };
        let [x0, y0, x1, y1] = sprite.rect.map(usize::from);
        let (width, height) = (x1 - x0, y1 - y0);
        let id = u32::try_from(id).unwrap();
        fs::write(
            dir.join("world").join(sprite_image(id, texture::EXTENSION)),
            sprite_file(width, height, &[255; 4].repeat(width * height)),
        )
        .unwrap();
    }
}

#[test]
fn what_stands_on_a_floor_lies_in_front_of_it() {
    // A floor of the cell (3300, 2500), its plane 112 or 224 units of the models' height high
    // (`+0x33` 4 or 8).
    for height in [112, 224] {
        let spot = Spot::new(3300.5, 2500.5, 0.0, 0.0).on_floor(Some(height));
        let h = f32::from(height) * iso::PIXELS_PER_MODEL_HEIGHT;
        // A model standing anywhere on a cell of the floor around it: its foot on the screen
        // `h` pixels above its ground point, its place its cell's centre after its statics.
        for (cx, cy) in [(3300, 2500), (3298, 2503), (3304, 2497)] {
            let place = iso::ground(cx as f32 + 0.5, cy as f32 + 0.5);
            let model = nearness([place.x, 0.0, place.z, crate::models::PLACE]);
            for (dx, dy) in [(0.0, 0.0), (0.99, 0.0), (0.0, 0.99), (0.99, 0.99)] {
                let (gx, gy) = (cx as f32 + dx, cy as f32 + dy);
                let foot = Vec2::new(48.0 * (gx - gy), 24.0 * (gx + gy) - h);
                let floor = nearness(spot.anchor_at(foot));
                // In front by more than the half unit a model spreads about its place, of the
                // floor and of the quads standing on it, however far they come forward.
                let standing = floor + f64::from(ON_FLOOR + FLOOR_ROOM);
                assert!(
                    model - 0.5 > standing,
                    "{height} ({gx}, {gy}): {model} {standing}"
                );
                // The floor further up the screen, further back on it, lies further back.
                let above = nearness(spot.anchor_at(foot - Vec2::new(0.0, 24.0)));
                assert!(above < floor - 30.0, "{height} ({gx}, {gy})");
            }
        }
        // Its anchor is the ground point under the floor's point, `FLOOR_BEHIND` back.
        let corner = Vec2::new(48.0 * 0.3, 24.0 * 5000.0 - h);
        let ground = Vec3::from_array(spot.anchor_at(corner)[..3].try_into().unwrap())
            - iso::forward() * FLOOR_BEHIND;
        let (cx, cy) = (ground.x / iso::CELL, ground.z / iso::CELL);
        assert!((48.0 * (cx - cy) - corner.x).abs() < 1e-2);
        assert!((24.0 * (cx + cy) - (corner.y + h)).abs() < 1e-2);
        assert!(ground.y.abs() < 1e-3);
    }
    // Any other sprite takes its own anchor at every corner.
    let spot = Spot::new(3300.5, 2500.5, 0.0, 3.0);
    assert_eq!(spot.anchor_at(Vec2::new(10.0, 20.0)), spot.placed());
}

/// The quads of the house of [`floor_house`]'s part, by their objects.
const WALL: usize = 0;
const FLOOR: usize = 1;
const CARPET: usize = 2;
const CHEST: usize = 3;
const FRONT: usize = 4;
const BED: usize = 5;

/// A building over the cells (4..=12, 5..=20), its anchor at (8, 8), as the house of sector
/// 52,39, with its floor 2's parts, of mask 4, and an object outside it, their sprites over
/// their whole rectangles, built in a directory named after `name`: the statics, and the
/// height of the floor's plane in pixels.
fn floor_house(name: &str) -> (Statics, f32) {
    let dir = std::env::temp_dir().join(format!("opensacred-game-{name}-{}", std::process::id()));
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["atlas.ktx2".into()],
        assembled_from: Vec::new(),
    };
    // Sprites over their whole rectangles: a floor, a carpet, a chest, a wall and a bed.
    let sprite = |width, height| Some(whole(width, height));
    let sprites = Sprites {
        sprites: vec![
            None,
            sprite(400, 300),
            sprite(200, 150),
            sprite(60, 60),
            sprite(100, 400),
            sprite(190, 150),
        ],
    };
    write_sprites(&dir, &sprites);
    // A building over the cells (4..=12, 5..=20), its anchor at (8, 8), as the house of
    // sector 52,39.
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    let mut cells = vec![cell; SIDE * SIDE];
    for cy in 5..=20i8 {
        for cx in 4..=12i8 {
            let at = &mut cells[usize::try_from(cy).unwrap() * SIDE + usize::try_from(cx).unwrap()];
            at.flags = buildings::BUILDING_CELL;
            at.offsets = [8 - cx, 8 - cy];
        }
    }
    // Its floor 2's parts, of mask 4, at `(x, y)` on the screen, and an object outside it.
    let side = u16::try_from(SIDE).unwrap();
    let object = |cx: u16, cy: u16, sprite, (x, y), type_flags, floor| StaticObject {
        cell: cy * side + cx,
        kind: 1,
        flags: BUILDING_PART,
        x,
        y,
        record: 0,
        type_flags,
        mask: 4,
        sprite,
        animation: None,
        miniature: None,
        shadow: None,
        floor,
        children: Vec::new(),
    };
    // The floor's plane 140 units high (`+0x33` 5), 240 pixels over the ground.
    let height = 140;
    let h = f32::from(height) * iso::PIXELS_PER_MODEL_HEIGHT;
    let mut outside = object(30, 30, 3, (0, 1440), 9, None);
    outside.flags = 0;
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: vec![
            // A wall of the row before the floor's.
            object(4, 5, 4, (-98, -300), 9, None),
            // The floor, of a cell at the back.
            object(5, 5, 1, (-200, 24), 0x209, Some(height)),
            // A carpet with its top corner at its cell's point on the floor, its art reaching
            // six rows down the screen, as the carpet of that house does.
            object(8, 8, 2, (-100, 168), 9, None),
            // A chest on the carpet, three rows down the screen.
            object(9, 10, 3, (-78, 210), 9, None),
            // A wall at the front corner, which reaches down to the ground.
            object(12, 20, 4, (-434, 452), 9, None),
            // A bed by the cell (9, 9) on its diagonal, drawn after that cell, its art
            // reaching left and three rows down the screen.
            object(10, 8, 5, (-60, 150), 9, None),
            outside,
        ],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    (statics, h)
}

/// The depth that the sprites' shader gives quad `q` of `batch` at `p` on the screen, from
/// its corners, linear across its rectangle: the depth of its place, or the floor's plane's
/// brought forward over the floor's part, whichever is nearer (`sprites.wesl`).
fn quad_depth(batch: &Batch, q: usize, p: Vec2) -> f64 {
    let corners = 4 * q..4 * q + 4;
    let s: Vec<Vec2> = batch.screens[corners.clone()]
        .iter()
        .map(|&s| Vec2::from(s))
        .collect();
    let tx = f64::from((p.x - s[0].x) / (s[1].x - s[0].x));
    let ty = f64::from((p.y - s[0].y) / (s[3].y - s[0].y));
    let lerp = |v: Vec<f64>| {
        let top = v[0] + (v[1] - v[0]) * tx;
        let bottom = v[3] + (v[2] - v[3]) * tx;
        top + (bottom - top) * ty
    };
    let own = lerp(
        batch.anchors[corners.clone()]
            .iter()
            .map(|&a| nearness(a))
            .collect(),
    );
    let floor = lerp(
        batch.floors[corners.clone()]
            .iter()
            .map(|&a| nearness(a))
            .collect(),
    );
    let over = (0..2).all(|axis| {
        let f = lerp(
            batch.footprints[corners.clone()]
                .iter()
                .map(|f| f64::from(f[axis]))
                .collect(),
        );
        (0.0..1.0).contains(&f)
    });
    if over { own.max(floor) } else { own }
}

/// Whether quad `q` of `batch` covers `p` on the screen.
fn covers(batch: &Batch, q: usize, p: Vec2) -> bool {
    let [x0, y0] = batch.screens[4 * q];
    let [x1, y1] = batch.screens[4 * q + 2];
    (x0..x1).contains(&p.x) && (y0..y1).contains(&p.y)
}

/// Points of a rectangle of the screen, ten steps across and down.
fn grid(x: f32, y: f32, w: f32, h: f32) -> impl Iterator<Item = Vec2> {
    (0..=10u8).flat_map(move |i| {
        (0..=10u8).map(move |j| Vec2::new(x + w * f32::from(i) / 10.0, y + h * f32::from(j) / 10.0))
    })
}

#[test]
fn what_stands_on_a_floor_lies_over_it_whole() {
    let (statics, h) = floor_house("floor");
    let batch = statics
        .batches
        .iter()
        .find(|b| b.part == Some(((8, 8), 4)))
        .unwrap();
    let other = statics.batches.iter().find(|b| b.part.is_none()).unwrap();
    assert!(batch.on_floor && !other.on_floor);
    let depth = |q, p| quad_depth(batch, q, p);
    let (wall, floor, carpet, chest, front) = (WALL, FLOOR, CARPET, CHEST, FRONT);
    // The carpet over all its rows, and the chest over the carpet, in front of the floor's
    // plane, as the original draws them over it.
    for p in grid(-100.0, 168.0, 200.0, 150.0) {
        assert!(
            depth(carpet, p) > depth(floor, p) + f64::from(ON_FLOOR) - 1e-3,
            "{p}"
        );
    }
    for p in grid(-78.0, 210.0, 60.0, 60.0) {
        assert!(depth(chest, p) > depth(carpet, p), "{p}");
        assert!(depth(chest, p) > depth(floor, p), "{p}");
    }
    // A model on the floor in front of them, at the cell (11, 11), its foot on the floor at
    // its cell's centre, lies in front of them from its head down to its cell's front corner.
    let place = iso::ground(11.5, 11.5);
    let model = nearness([place.x, 0.0, place.z, crate::models::PLACE]) - 0.5;
    let foot = Vec2::new(0.0, 24.0 * 23.0 - h);
    for p in grid(-30.0, foot.y - 120.0, 60.0, 144.0) {
        assert!(model > depth(carpet, p) && model > depth(chest, p), "{p}");
    }
    // Where a sprite does not reach below its cell's point on the floor by half a cell, its
    // place: the carpet's top corner.
    let top = Vec2::new(0.0, 168.0);
    assert_eq!(depth(carpet, top), nearness(batch.anchors[4 * carpet]));
    // The wall before the floor stands on none; the wall at the front comes forward over the
    // floor's part alone, not down to the ground before the building.
    assert!(
        (4 * wall..4 * wall + 4)
            .all(|i| batch.floors[i] == batch.anchors[i] && batch.footprints[i] == [-1.0; 2])
    );
    let ground = Vec2::new(-384.0, 24.0 * 33.0);
    assert_eq!(depth(front, ground), nearness(batch.anchors[4 * front]));
    let edge = Vec2::new(-384.0, 24.0 * 33.0 - h + 20.0);
    assert!(depth(front, edge) > depth(floor, edge));
}

/// Where `world` shows on the original's screen at zoom 1.
fn on_screen(world: Vec3) -> Vec2 {
    let forward = iso::forward();
    let ground = world + forward * (world.y / -forward.y);
    let (cx, cy) = (ground.x / iso::CELL, ground.z / iso::CELL);
    Vec2::new(48.0 * (cx - cy), 24.0 * (cx + cy))
}

/// The depth that the models' shader gives a vertex at `world` of a model anchored at
/// `anchor`, standing on `floor` ([`Floor::under`], zero on none), as [`nearness`] has it
/// (`models.wesl`).
fn model_depth(world: Vec3, anchor: Vec4, floor: Vec4) -> f64 {
    let models = include_str!("../models.wesl");
    let back = -iso::forward();
    let own = f64::from((world - anchor.truncate()).dot(back));
    let depth = nearness([anchor.x, 0.0, anchor.z, anchor.w])
        + f64::from(shader_constant(models, "SQUEEZE")) * own;
    if floor.w < 0.5 {
        return depth;
    }
    let plane = world + back * ((floor.x - world.y) / back.y);
    let under = Vec3::new(plane.x, 0.0, plane.z) - back * floor.y;
    let on_floor = nearness([under.x, under.y, under.z, 0.0])
        + f64::from(shader_constant(models, "ON_FLOOR_SQUEEZE")) * own;
    depth.max(on_floor)
}

#[test]
fn a_model_on_a_floor_lies_over_it_whole() {
    // On the floor, a model keeps its parts half a unit apart a step of the depth buffer (a
    // thousandth of a unit) apart; one 80 units deep, its root anywhere in its cell, stays in
    // front of the floor's own place in its cell's chain, 32 places at most.
    let squeeze = shader_constant(include_str!("../models.wesl"), "ON_FLOOR_SQUEEZE");
    assert!(squeeze * 0.5 >= 0.001);
    assert!(f64::from(ON_FLOOR - squeeze * (40.0 + 33.0)) > CHAIN * 32.0);
    let (statics, h) = floor_house("model-floor");
    let part = ((8, 8), 4);
    let batch = statics
        .batches
        .iter()
        .find(|b| b.part == Some(part))
        .unwrap();
    let floor = statics.floors.iter().find(|f| f.part == part).unwrap();
    // A model on the floor at the cell (9, 9), drawn after the carpet and before the bed of
    // its diagonal, its anchor the centre of its cell at the floor's height.
    let lift = iso::height(h);
    let centre = iso::ground(9.5, 9.5);
    let anchor = Vec4::new(centre.x, lift, centre.z, crate::models::PLACE);
    let on = floor.under(crate::models::place_of(centre));
    assert_eq!((on.x, on.w), (lift, 1.0));
    // Its vertices from a little behind its cell's centre to a cell forward of it, on the
    // floor and above.
    let (mut cut, mut over, mut under) = (0, 0, 0);
    for i in 0..=7u8 {
        for j in 0..=7u8 {
            for up in [0.0, 10.0, 40.0] {
                let (du, dv) = (f32::from(i) / 5.0 - 0.4, f32::from(j) / 5.0 - 0.4);
                let world = iso::ground(9.5 + du, 9.5 + dv) + Vec3::Y * (lift + up);
                let p = on_screen(world);
                let plane = quad_depth(batch, FLOOR, p);
                let alone = model_depth(world, anchor, Vec4::ZERO);
                let depth = model_depth(world, anchor, on);
                // At its place alone, the floor's plane hides the vertices past its cell's
                // front corner; standing on the floor, it lies in front of the plane.
                if alone < plane {
                    cut += 1;
                }
                assert!(depth > plane, "({du}, {dv}) {up}: {depth} {plane}");
                // Where the plane brings it forward, over the carpet drawn before it and under
                // the bed drawn after it, as the original draws them.
                if depth > alone {
                    if covers(batch, CARPET, p) {
                        assert!(depth > quad_depth(batch, CARPET, p), "({du}, {dv}) {up}");
                        over += 1;
                    }
                    if covers(batch, BED, p) {
                        assert!(depth < quad_depth(batch, BED, p), "({du}, {dv}) {up}");
                        under += 1;
                    }
                }
            }
        }
    }
    assert!(cut > 0 && over > 0 && under > 0, "{cut} {over} {under}");
}

#[test]
fn a_buildings_parts_are_found_by_their_flag_and_cell() {
    let cell = |flags| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags,
        ground: 0,
    };
    let part = |flags, type_flags, mask| StaticObject {
        cell: 0,
        kind: 1,
        flags,
        x: 0,
        y: 0,
        record: 0,
        type_flags,
        mask,
        sprite: 1,
        animation: None,
        miniature: None,
        shadow: None,
        floor: None,
        children: Vec::new(),
    };
    let sector = |flags| Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell(flags); SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    // A room's candle and the shell's wall, of the building at their cell's offsets (none
    // here); a part outside a building, an ordinary static.
    assert_eq!(part_of(&part(0x8, 0x9, 2), &sector(0x3)), Some(((0, 0), 2)));
    assert_eq!(part_of(&part(0x8, 0x9, 1), &sector(0x1)), Some(((0, 0), 1)));
    assert_eq!(part_of(&part(0x8, 0x9, 4), &sector(0x0)), None);
    assert_eq!(part_of(&part(0x0, 0x1_0009, 2), &sector(0x1)), None);
    // In a building's cell the objects of lists 0, 2 and 4 are parts whatever their flags: a
    // slab's miniature of mask 0 under the chapel's stairs, which no state shows (#82), a
    // flower of mask 1 and an object over the sprites; outside a building, none.
    assert_eq!(
        part_of(&part(0x20, 0xC, 0), &sector(0x1)),
        Some(((0, 0), 0))
    );
    assert_eq!(part_of(&part(0x0, 0xD, 1), &sector(0x1)), Some(((0, 0), 1)));
    assert_eq!(
        part_of(&part(0x0, 0x80_0009, 2), &sector(0x1)),
        Some(((0, 0), 2))
    );
    assert_eq!(part_of(&part(0x20, 0xC, 0), &sector(0x0)), None);
}

#[test]
fn a_sprites_image_is_read_over_its_rectangle_and_packed_at_its_levels() {
    let dir = std::env::temp_dir().join(format!("opensacred-game-pieces-{}", std::process::id()));
    let images = dir.join(opensacred_data::world::SPRITES_DIR);
    fs::create_dir_all(&images).unwrap();
    // The image of a sprite of 10 × 5 from its pieces' smallest corner at (2, 1), red, as the
    // converter writes it: repeated to 16 × 8, with its levels.
    let red = [255, 0, 0, 255];
    fs::write(
        images.join("00001.ktx2"),
        sprite_file(10, 5, &red.repeat(50)),
    )
    .unwrap();
    let sprite = Sprite {
        width: 10,
        height: 5,
        rect: [2, 1, 12, 6],
    };
    let image = read_sprite(&dir, 1, &sprite).unwrap();
    assert_eq!(
        (image.rect, image.width, image.height, image.stride),
        ([2, 1, 12, 6], 10, 5, (16, 8))
    );
    assert_eq!(
        image.levels.iter().map(Vec::len).collect::<Vec<_>>(),
        [4 * 16 * 8, 4 * 8 * 4, 4 * 4 * 2, 4 * 2]
    );
    // An image of another size than its rectangle does not draw, nor one without its levels.
    let other = Sprite {
        rect: [0, 0, 8, 4],
        ..sprite
    };
    let error = read_sprite(&dir, 1, &other).err().unwrap().to_string();
    assert!(error.contains("16 × 8 texels of 4 levels"), "{error}");
    let single = texture::write(texture::Encoding::Rgba8, 16, 8, &[red.repeat(16 * 8)]);
    fs::write(images.join("00002.ktx2"), single.unwrap()).unwrap();
    let error = read_sprite(&dir, 2, &sprite).err().unwrap().to_string();
    assert!(error.contains("of 1 levels"), "{error}");
    fs::remove_dir_all(&dir).unwrap();
    // Two of them on a page, at multiples of the alignment and whole at every level.
    let grey = Assembled {
        rect: [0, 0, 3, 3],
        width: 3,
        height: 3,
        stride: (8, 8),
        levels: (0..SPRITE_LEVELS)
            .map(|n| vec![7; 4 * (8 >> n) * (8 >> n)])
            .collect(),
    };
    let sprites = BTreeMap::from([(1, image), (2, grey)]);
    let (pages, placed) = pack(&sprites, Spread::Wide);
    assert_eq!(pages.len(), 1);
    let page = &pages[0];
    assert_eq!((page.width, page.height), (PAGE, SPRITE_ALIGN));
    let expected_bytes: usize = (0..SPRITE_LEVELS)
        .map(|n| 4 * (page.width >> n) * (page.height >> n))
        .sum();
    assert_eq!(page.pixels.len(), expected_bytes);
    for n in 0..SPRITE_LEVELS {
        assert_eq!(
            page.level(n).len(),
            4 * (page.width >> n) * (page.height >> n)
        );
    }
    let (_, x1, y1) = placed[&1];
    let (_, x2, y2) = placed[&2];
    assert!([x1, y1, x2, y2].iter().all(|v| v % SPRITE_ALIGN == 0));
    assert!(x1 + 16 <= x2 || x2 + 8 <= x1 || y1 != y2);
    let at = |n: usize, x: usize, y: usize| {
        let at = 4 * (y * (page.width >> n) + x);
        &page.level(n)[at..at + 4]
    };
    for n in 0..SPRITE_LEVELS {
        assert_eq!(at(n, (x1 + 15) >> n, (y1 + 7) >> n), red, "level {n}");
        assert_eq!(at(n, x2 >> n, y2 >> n), [7; 4], "level {n}");
    }
}

#[test]
fn a_lamps_miniature_glows_three_times_its_size_about_it() {
    let dir = std::env::temp_dir().join(format!("opensacred-game-glow-{}", std::process::id()));
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world").join("mini.ktx2"), 256, 256, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["mini.ktx2".into()],
        assembled_from: Vec::new(),
    };
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    // Two miniatures of 32 pixels in cell (5, 5): a lamp's and another's.
    let object = |type_flags| StaticObject {
        cell: 5 * u16::try_from(SIDE).unwrap() + 5,
        kind: 1053,
        flags: MINIATURE,
        x: 0,
        y: 240,
        record: 0,
        type_flags,
        mask: 0,
        sprite: 0,
        animation: None,
        miniature: Some(opensacred_data::world::Miniature {
            atlas: 0,
            params: [0, 0, 32, 0, 0],
        }),
        shadow: None,
        floor: None,
        children: Vec::new(),
    };
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: vec![object(LIGHT | 0x8), object(0x8)],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(
        &dir,
        &world,
        &Sprites {
            sprites: Vec::new(),
        },
        None,
        &sector,
        Spread::Alone,
    )
    .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let [glow] = &statics.glows[..] else {
        panic!("{} glows", statics.glows.len());
    };
    assert_eq!(glow.positions.len(), 4);
    let mini: Vec<Vec3> = statics.batches[0].positions[..4]
        .iter()
        .map(|&p| Vec3::from(p))
        .collect();
    let lit: Vec<Vec3> = glow.positions.iter().map(|&p| Vec3::from(p)).collect();
    let across = |q: &[Vec3]| (q[1] - q[0]).dot(iso::right());
    let centre = |q: &[Vec3]| (q[0] + q[2]) / 2.0;
    assert!((across(&lit) - 3.0 * across(&mini)).abs() < 1e-3);
    let off = centre(&lit) - centre(&mini);
    assert!(off.dot(iso::right()).abs() < 1e-3 && off.dot(iso::up()).abs() < 1e-3);
    // In front of its lamp.
    assert!((off.dot(iso::forward()) + GLOW_FORWARD).abs() < 1e-3);
}

#[test]
fn a_liquid_cells_miniatures_lie_between_the_ground_and_the_surface() {
    let dir = std::env::temp_dir().join(format!("opensacred-game-liquid-{}", std::process::id()));
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world").join("mini.ktx2"), 256, 256, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["mini.ktx2".into()],
        assembled_from: Vec::new(),
    };
    // Water in cell (5, 5), the bank in (6, 5) at height 0.
    let cell = |ground, heights| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights,
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    // An underlay's miniature of `size` pixels with its top left corner at `(x, y)`.
    let object = |column: usize, x, y, size| StaticObject {
        cell: u16::try_from(5 * SIDE + column).unwrap(),
        kind: 1053,
        flags: MINIATURE,
        x,
        y,
        record: 0,
        type_flags: UNDERLAY,
        mask: 0,
        sprite: 0,
        animation: None,
        miniature: Some(opensacred_data::world::Miniature {
            atlas: 0,
            params: [0, 0, size, 0, 0],
        }),
        shadow: None,
        floor: None,
        children: Vec::new(),
    };
    // How far behind a vertex along the line of sight a surface lies at the vertex's place on
    // screen: a surface `back` behind a bed at height `bed` pixels. The shader moves a sprite
    // a few units at most.
    let behind = |p: Vec3, back: f32, bed: f32| back + (p.y - iso::height(bed)) / -iso::forward().y;
    let shift = 5.0;
    // The water's cell at height 0 and at either end of the heights counted, where the
    // anchors at height 0 take its miniatures furthest from the cell's height.
    for lift in [0_i8, -68, 25] {
        let mut cells = vec![cell(0x40, [0; 4]); SIDE * SIDE];
        cells[5 * SIDE + 5] = cell(0x90, [lift; 4]);
        // The centres of the two cells are at (0, 264 - lift) and (48, 288) on screen. In
        // the water, the tallest reach counted: from 68 pixels above the centre to 139 below;
        // on the bank, 124 below.
        let top = 264 - 68 - i32::from(lift);
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: vec![object(5, -103, top, 207), object(6, 0, 288, 124)],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let statics = build(
            &dir,
            &world,
            &Sprites {
                sprites: Vec::new(),
            },
            None,
            &sector,
            Spread::Alone,
        )
        .unwrap();
        // Blended with the liquids' layers on either side of the surfaces.
        let layer = |layer| -> Vec<Vec3> {
            let [batch] = &statics
                .batches
                .iter()
                .filter(|b| b.layer == layer)
                .collect::<Vec<_>>()[..]
            else {
                panic!("one batch of {layer:?}");
            };
            batch.positions.iter().map(|&p| Vec3::from(p)).collect()
        };
        let (wet, dry) = (layer(Layer::UnderLiquids), layer(Layer::Underlays));
        assert_eq!((wet.len(), dry.len()), (4, 4));
        // A bed up to 61 pixels off the cell's height; the surface flat at height 0
        // (`liquids::build`).
        let lift = f32::from(lift);
        for &p in &wet {
            for bed in [lift - 61.25, lift + 61.25] {
                assert!(
                    behind(p, iso::GROUND_BEHIND, bed) > shift,
                    "the ground over {p} at {lift}"
                );
            }
            assert!(
                behind(p, liquids::BACK, 0.0) < -shift,
                "the water under {p} at {lift}"
            );
        }
        for &p in &dry {
            assert!(
                behind(p, liquids::BACK, 0.0) > shift,
                "the water over {p} at {lift}"
            );
        }
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn sprites_at_one_depth_come_forward_in_the_original_order() {
    // An atlas of 8 × 8 pixels, and a sprite of one piece of it.
    let dir = std::env::temp_dir().join(format!("opensacred-game-order-{}", std::process::id()));
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["atlas.ktx2".into()],
        assembled_from: Vec::new(),
    };
    let sprites = Sprites {
        sprites: vec![None, Some(whole(8, 8))],
    };
    write_sprites(&dir, &sprites);
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    let object = |column: u16, row: u16| StaticObject {
        cell: row * u16::try_from(SIDE).unwrap() + column,
        kind: 1,
        flags: 0,
        x: 48 * (i32::from(column) - i32::from(row)),
        y: 24 * (i32::from(column) + i32::from(row)),
        record: 0,
        type_flags: 0,
        mask: 0,
        sprite: 1,
        animation: None,
        miniature: None,
        shadow: None,
        floor: None,
        children: Vec::new(),
    };
    // Two objects in the chain of cell (5, 5), one in the next cell of its diagonal, and one
    // of the diagonal behind. The cell (5, 5) lies 5 pixels higher than the next, as the
    // chapel's wall beside its cabinet (#112), and the cell behind as high as a cell goes:
    // neither height changes the order. The second and the one behind of a fading type.
    let fading = |object: StaticObject| StaticObject {
        type_flags: FADES,
        ..object
    };
    let mut cells = vec![cell; SIDE * SIDE];
    cells[5 * SIDE + 5].heights = [5; 4];
    cells[4 * SIDE + 4].heights = [i8::MAX; 4];
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: vec![
            object(5, 5),
            fading(object(5, 5)),
            object(6, 4),
            fading(object(4, 4)),
        ],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let batch = &statics.batches[0];
    let anchors: Vec<[f32; 4]> = batch.anchors.iter().step_by(4).copied().collect();
    let [first, second, next, behind] = anchors[..] else {
        panic!("{anchors:?}");
    };
    // Its quads go far to near, the one behind first.
    let quads: Vec<u32> = batch.indices.chunks(6).map(|q| q[0] / 4).collect();
    assert_eq!(quads, [3, 0, 1, 2]);
    assert!(nearness(behind) < nearness(first) && nearness(second) < nearness(next));
    // Its fading sprites in their order, each at its anchor, over its 8 pixels square.
    let fading: Vec<[f32; 4]> = batch.fading.iter().map(|faded| faded.anchor).collect();
    assert_eq!(fading, [behind, second]);
    // Their quads each a sprite of its own, far to near, and the translucent pass of the
    // batch the others alone (#3866).
    assert_eq!(batch.sprites, [vec![12], vec![4]]);
    let fringe: Vec<u32> = batch.fringe.chunks(6).map(|q| q[0] / 4).collect();
    assert_eq!(fringe, [0, 2]);
    // A sprite's own mesh keeps its quad's positions in the screen plane through its anchor.
    let mesh = sprite_mesh(batch, &batch.sprites[1]);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    assert_eq!(positions, &batch.positions[4..8]);
    let Some(bevy::mesh::Indices::U32(indices)) = mesh.indices() else {
        panic!("no indices");
    };
    assert_eq!(indices, &[0, 2, 1, 0, 3, 2]);
    assert!(batch.fading.iter().all(|faded| {
        let [x0, y0, x1, y1] = faded.rect;
        (x1 - x0, y1 - y0) == (8.0, 8.0) && faded.near == nearness(faded.anchor)
    }));
    for (name, value) in [("ACROSS", ACROSS), ("CHAIN", CHAIN)] {
        let shader = f64::from(shader_constant(ORDER, name));
        assert!(
            (shader - value).abs() < 1e-9,
            "{name}: {shader} in the shader"
        );
    }
    let at = |a: [f32; 4]| Vec3::new(a[0], a[1], a[2]);
    // In one cell, the same anchor, and the place in the chain.
    assert_eq!(at(first), at(second));
    assert_eq!((first[3], second[3]), (0.0, 1.0));
    // Along a diagonal, the same depth, and the cell of greater cx further right.
    assert_eq!(next[3], 0.0);
    let between = at(next) - at(first);
    assert!(between.dot(iso::forward()).abs() < 1e-2);
    let step = between.dot(iso::right());
    assert!(step > 70.0);
    // The 32 places of the longest chain stay within the step to the next cell.
    assert!(31.0 * shader_constant(ORDER, "CHAIN") < shader_constant(ORDER, "ACROSS") * step);
    assert_eq!(shader_constant(ORDER, "DISTANCE"), iso::DISTANCE);
}

#[test]
fn a_tree_fades_about_the_hero() {
    // `TransSize` and `TransValu` of the balance table.
    let dir = std::env::temp_dir().join(format!("opensacred-game-fade-{}", std::process::id()));
    fs::create_dir_all(dir.join("tables")).unwrap();
    let variable = |name: &str, value: f32| opensacred_data::tables::BalanceVariable {
        name: name.to_owned(),
        offset: 0,
        value: opensacred_data::tables::BalanceValue::F32(value),
    };
    let balance = opensacred_data::tables::Balance {
        variables: vec![variable("TransSize", 190.0), variable("TransValu", 50.0)],
        ..Default::default()
    };
    fs::write(
        dir.join("tables").join(opensacred_data::tables::BALANCE),
        ron::to_string(&balance).unwrap(),
    )
    .unwrap();
    let size = TreeFade::read(&crate::tables::Tables::new(&dir)).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        size,
        TreeFade {
            radius: 190.0,
            alpha: 50.0
        }
    );
    let alpha = |x: f32, y: f32| (size.at(Vec2::new(x, y), 0.0) * 255.0).round();
    // 50 out of 255 at the hero, half way at 95 pixels, whole at 190 and beyond, and past the
    // radius' distance within its box.
    assert_eq!(alpha(0.0, 0.0), 50.0);
    assert_eq!(alpha(95.0, 0.0), 153.0);
    assert_eq!(alpha(0.0, -190.0), 255.0);
    assert_eq!(alpha(150.0, 150.0), 255.0);
    // So the original's alpha test drops the faded texels within 13 pixels of the hero.
    assert!(size.at(Vec2::new(13.0, 0.0), 0.0) * 255.0 < 64.5);
    assert!(size.at(Vec2::new(14.0, 0.0), 0.0) * 255.0 > 64.5);
    // Deeper, a fifth of it at the point, and a hole of 50 pixels.
    let deeper = |x: f32, y: f32| size.at(Vec2::new(x, y), FADE_DEEPER) * 255.0;
    assert!((deeper(0.0, 0.0) - 10.0).abs() < 1e-3);
    assert!(deeper(50.0, 0.0) < 64.5 && deeper(51.0, 0.0) > 64.5);
    // Within 126 pixels across and down its k whole; over the box's outer 64 its part fades
    // out, past the radius' distance from 215 to 255 at the box's edge.
    assert!((deeper(95.0, 0.0) - (10.0 + 102.5)).abs() < 1e-3);
    assert!((deeper(150.0, 150.0) - (255.0 - 40.0 * 40.0 / 64.0)).abs() < 1e-3);
    assert!(deeper(189.9, 0.0) > 254.5);
    assert_eq!(
        FADE_EDGE,
        shader_constant(include_str!("../sprites.wesl"), "FADE_EDGE")
    );
}

#[test]
fn a_faded_texel_comes_in_from_nothing_past_the_cutoff() {
    let size = TreeFade {
        radius: 190.0,
        alpha: 50.0,
    };
    // An opaque texel about a point: dropped within the hole, as the original's test drops
    // it, then rising from nothing where the original's steps to a quarter at once.
    let opaque = |x: f32, k: f32| TreeFade::shown(1.0, size.at(Vec2::new(x, 0.0), k));
    assert_eq!(opaque(12.9, 0.0), 0.0);
    assert_eq!(opaque(50.0, FADE_DEEPER), 0.0);
    assert!(opaque(13.5, 0.0) * 255.0 < 2.0);
    assert!(opaque(50.5, FADE_DEEPER) * 255.0 < 2.0);
    // Whole again past the band's 30 pixels: the fade's own alpha.
    let faded = size.at(Vec2::new(85.0, 0.0), FADE_DEEPER);
    assert!(faded > CUTOFF + FADE_IN);
    assert_eq!(TreeFade::shown(1.0, faded), faded);
    // Each of the atlases' alphas that the test keeps shows whole where nothing fades it,
    // and nothing at the alpha at which the test drops it.
    for level in 4..=15u8 {
        let texel = f32::from(level * 17) / 255.0;
        assert_eq!(TreeFade::shown(texel, 1.0), texel);
        assert!(TreeFade::shown(texel, CUTOFF / texel) < 1e-5);
    }
    assert_eq!(TreeFade::shown(51.0 / 255.0, 1.0), 0.0);
    assert_eq!(
        CUTOFF,
        shader_constant(include_str!("../sprites.wesl"), "CUTOFF")
    );
    assert_eq!(
        FADE_IN,
        shader_constant(include_str!("../sprites.wesl"), "FADE_IN")
    );
}

#[test]
fn a_sprite_fades_to_the_least_of_the_points_drawn_before_it() {
    let size = TreeFade {
        radius: 190.0,
        alpha: 50.0,
    };
    let a = (Vec2::ZERO, 1.0, None);
    let b = (Vec2::new(100.0, 0.0), 2.0, None);
    let alpha = |order: f64, at: Vec2| (size.about(&[a, b], order, at) * 255.0).round();
    // Drawn before both points, it stays whole; after the first, it fades about it alone.
    assert_eq!(alpha(0.5, Vec2::ZERO), 255.0);
    assert_eq!(alpha(1.5, Vec2::ZERO), 50.0);
    assert_eq!(alpha(1.5, Vec2::new(100.0, 0.0)), 158.0);
    // After both, each point's hole whole within the other's box: the least of the two.
    assert_eq!(alpha(2.5, Vec2::ZERO), 50.0);
    assert_eq!(alpha(2.5, Vec2::new(100.0, 0.0)), 50.0);
    assert_eq!(alpha(2.5, Vec2::new(150.0, 0.0)), 104.0);
    assert_eq!(alpha(2.5, Vec2::new(-120.0, 0.0)), 179.0);
    // No step at the later point's box's edge, 90 pixels left of the first, where the
    // original's last point's alpha would step from the first's 147 to its own 255.
    let across = |x: f32| size.about(&[a, b], 2.5, Vec2::new(x, 0.0)) * 255.0;
    assert!((across(-89.9) - across(-90.1)).abs() < 0.5);
    assert!((across(-90.0) - 147.1).abs() < 0.1);
    // Past the point's first fading sprite, at 1.2, deeper: that sprite and those before it
    // to 50 at the point, those after it to 10.
    let first = (Vec2::ZERO, 1.0, Some(1.2));
    let deeper = |order: f64| (size.about(&[first], order, Vec2::ZERO) * 255.0).round();
    assert_eq!((deeper(0.5), deeper(1.1), deeper(1.5)), (255.0, 50.0, 10.0));
    // The buffer's layout: the radius, the alpha, the count and the deeper fade's k, then
    // each point with whether it has a first sprite, its place and its first sprite's place.
    let place = Vec4::new(1.0, 2.0, 3.0, 4.0);
    let data = Fade::data(
        size,
        &[
            (Vec2::new(5.0, 6.0), place, None),
            (Vec2::new(7.0, 8.0), place, Some([9.0, 10.0, 11.0, 12.5])),
        ],
    );
    assert_eq!(
        data,
        vec![
            [190.0, 50.0, 2.0, FADE_DEEPER],
            [5.0, 6.0, 0.0, 0.0],
            [1.0, 2.0, 3.0, 4.0],
            [0.0; 4],
            [7.0, 8.0, 1.0, 0.0],
            [1.0, 2.0, 3.0, 4.0],
            [9.0, 10.0, 11.0, 12.5]
        ]
    );
    let many = vec![(Vec2::ZERO, place, None); FADE_POINTS + 5];
    assert_eq!(Fade::data(size, &many).len(), 1 + 3 * FADE_POINTS);
    // A sprite fades, for the veil, where some point has a first fading sprite.
    let fade = |points: &[(Vec2, Vec4, Option<[f32; 4]>)]| Fade {
        buffer: Handle::default(),
        last: Fade::data(size, points),
    };
    assert!(!fade(&[]).fades());
    assert!(!fade(&many).fades());
    assert!(
        fade(&[
            (Vec2::ZERO, place, None),
            (Vec2::ONE, place, Some([0.0; 4]))
        ])
        .fades()
    );
    // The GPU storage buffer keeps a constant byte size regardless of active point count.
    let fixed = u64::try_from((1 + 3 * FADE_POINTS) * size_of::<[f32; 4]>()).unwrap();
    assert_eq!(fade_buffer(Fade::data(size, &[])).buffer_size(), fixed);
    assert_eq!(fade_buffer(Fade::data(size, &many)).buffer_size(), fixed);
}

#[test]
fn a_points_first_fading_sprite_is_the_earliest_after_it_that_meets_its_box() {
    let sprite = |near: f64, x: f32| Faded {
        near,
        anchor: [x, 0.0, 0.0, 3.0],
        rect: [x, -50.0, x + 100.0, 50.0],
    };
    // Two batches of sprites in their order, far right and near the point.
    let one = Fading::of(vec![sprite(1.0, 0.0), sprite(3.0, 0.0), sprite(5.0, 400.0)]).unwrap();
    let two = Fading::of(vec![sprite(2.0, 400.0), sprite(4.0, -150.0)]).unwrap();
    assert_eq!(one.bounds, [0.0, -50.0, 500.0, 50.0]);
    let first = |after: f64| first_fading(after, Vec2::ZERO, 190.0, [&one, &two]);
    // The earliest after the point whose rectangle meets the box, its place raised a half.
    assert_eq!(first(0.5), Some([0.0, 0.0, 0.0, 3.5]));
    assert_eq!(first(1.0), Some([0.0, 0.0, 0.0, 3.5]));
    assert_eq!(first(3.0), Some([-150.0, 0.0, 0.0, 3.5]));
    // None after the last that meets it, and none whose rectangle stays out of the box.
    assert_eq!(first(4.0), None);
    assert_eq!(
        first_fading(0.0, Vec2::new(0.0, 300.0), 190.0, [&one, &two]),
        None
    );
    // A rectangle's edge on the box's edge does not meet it.
    let edge = Fading::of(vec![sprite(1.0, 190.0)]).unwrap();
    assert_eq!(first_fading(0.0, Vec2::ZERO, 190.0, [&edge]), None);
    assert!(Fading::of(Vec::new()).is_none());
}

#[test]
fn abutting_sprites_meet_on_the_screen() {
    let dir = std::env::temp_dir().join(format!("opensacred-game-abut-{}", std::process::id()));
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["atlas.ktx2".into()],
        assembled_from: Vec::new(),
    };
    let sprites = Sprites {
        sprites: vec![None, Some(whole(8, 8))],
    };
    write_sprites(&dir, &sprites);
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    // Two sprites of cells far apart in the start's sector, the second's left edge on the
    // first's right edge, where the chapel's two floors meet (#113).
    let object = |cell: u16, x: i32| StaticObject {
        cell,
        kind: 1,
        flags: 0,
        x,
        y: 137_827,
        record: 0,
        type_flags: 0,
        mask: 0,
        sprite: 1,
        animation: None,
        miniature: None,
        shadow: None,
        floor: None,
        children: Vec::new(),
    };
    let side = u16::try_from(SIDE).unwrap();
    let sector = Sector {
        x: 50,
        y: 39,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: vec![object(5 * side + 5, 34_806), object(side + 9, 34_814)],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let screens = &statics.batches[0].screens;
    // Corners top-left, top-right, bottom-right, bottom-left: the first's right edge is the
    // second's left edge, to the bit.
    assert_eq!((screens[1], screens[2]), (screens[4], screens[7]));
    assert_eq!(screens[4], [34_814.0, 137_827.0]);
    let shader = shader_constant(include_str!("../sprites.wesl"), "PIXELS_PER_UNIT");
    assert!((shader - iso::PIXELS_PER_UNIT).abs() < 1e-6);
}

#[test]
fn a_shadow_is_a_rectangle_or_leans_right_over_its_cell() {
    // `Bench 2`'s: cell 74, the foot at (78, 100), 80 tall, a rectangle.
    let bench = shadow_quad(&Shadow {
        cell: 74,
        foot: [78, 100],
        size: 80,
        leaning: false,
    });
    assert_eq!(
        bench.corners,
        [
            Vec2::new(-2.0, 20.0),
            Vec2::new(158.0, 20.0),
            Vec2::new(158.0, 100.0),
            Vec2::new(-2.0, 100.0),
        ]
    );
    // Row 4, column 10 of the atlas's 32-texel cells.
    assert_eq!(bench.source, [320.0, 128.0, 352.0, 160.0]);
    // `Tree17`'s: cell 2, the foot at (190, 440), 240 tall, its top edge shifted right by 240.
    let tree = shadow_quad(&Shadow {
        cell: 2,
        foot: [190, 440],
        size: 240,
        leaning: true,
    });
    assert_eq!(
        tree.corners,
        [
            Vec2::new(190.0, 200.0),
            Vec2::new(670.0, 200.0),
            Vec2::new(430.0, 440.0),
            Vec2::new(-50.0, 440.0),
        ]
    );
    assert_eq!(tree.source, [64.0, 0.0, 96.0, 32.0]);
}

#[test]
fn a_shadow_goes_to_list_1_or_with_its_sprite() {
    let dir = std::env::temp_dir().join(format!("opensacred-game-shadows-{}", std::process::id()));
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
    write_atlas(&dir.join("shadows.ktx2"), 512, 512, [0, 0, 0, 170]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["atlas.ktx2".into()],
        assembled_from: Vec::new(),
    };
    let sprites = Sprites {
        sprites: vec![None, Some(whole(8, 8))],
    };
    write_sprites(&dir, &sprites);
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0,
    };
    let shadow = Shadow {
        cell: 74,
        foot: [4, 8],
        size: 8,
        leaning: false,
    };
    // In cell (5, 5): a bench of mask 1 without a sprite, one of mask 2 with its sprite, one
    // without a shadow by its flag, and one of mask 0.
    let object = |mask, sprite, flags| StaticObject {
        cell: 5 * u16::try_from(SIDE).unwrap() + 5,
        kind: 9181,
        flags,
        x: 0,
        y: 264,
        record: 0,
        type_flags: CASTS_SHADOW | 9,
        mask,
        sprite,
        animation: None,
        miniature: None,
        shadow: Some(shadow),
        floor: None,
        children: Vec::new(),
    };
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: vec![
            object(1, 0, 0),
            object(2, 1, 0),
            object(1, 1, NO_SHADOW),
            object(0, 1, 0),
        ],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(
        &dir,
        &world,
        &sprites,
        Some("shadows.ktx2"),
        &sector,
        Spread::Alone,
    )
    .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let shadows: Vec<&Batch> = statics
        .batches
        .iter()
        .filter(|b| matches!(b.texture, BatchTexture::Shadows))
        .collect();
    let [list1, with_sprite] = shadows[..] else {
        panic!("two batches of shadows");
    };
    assert_eq!(
        (list1.layer, with_sprite.layer),
        (Layer::StaticShadows, Layer::Shadows)
    );
    assert_eq!((list1.quads.len(), with_sprite.quads.len()), (1, 1));
    // List 1's in place 0 of the cell, which the first static, without a sprite, leaves to
    // the second's sprite; that one's shadow half a place before its sprite.
    let sprite = statics
        .batches
        .iter()
        .find(|b| matches!(b.texture, BatchTexture::Page(_)))
        .unwrap();
    assert_eq!(
        (list1.anchors[0][3], with_sprite.anchors[0][3]),
        (0.0, -0.5)
    );
    assert_eq!(sprite.anchors[0][3], 0.0);
    assert_eq!(
        Vec3::from_slice(&with_sprite.anchors[0]),
        Vec3::from_slice(&sprite.anchors[0])
    );
    // List 1's depth.
    let back = |b: &Batch| -Vec3::from_slice(&b.anchors[0]).dot(-iso::forward());
    let ground = -iso::ground(5.5, 5.5).dot(-iso::forward());
    assert!((back(list1) - ground - LIST_1_BACK).abs() < 1e-2);
    // The rectangle about the foot, over the whole of its cell.
    assert_eq!(
        list1.screens[..4],
        [[-4.0, 264.0], [12.0, 264.0], [12.0, 272.0], [-4.0, 272.0]]
    );
    assert_eq!(list1.uvs[0], [320.0 / 512.0, 128.0 / 512.0]);
}

#[test]
fn fading_sort_key_matches_nearness_across_sectors_diagonals_and_chains() {
    let back = -iso::forward().as_dvec3();
    let right = iso::right().as_dvec3();
    let looked_at = iso::ground(3479.5, 2426.5).as_dvec3();
    let cam_pos = looked_at + back * f64::from(iso::DISTANCE);
    let sprite_key = |cx: f32, cy: f32, chain: f32| {
        let g = iso::ground(cx, cy);
        let anchor = [g.x, g.y, g.z, chain];
        let info = TransparentSortingInfo3d::Sorted {
            mesh_center: g,
            depth_bias: Layer::Objects.bias(),
        };
        (
            nearness(anchor),
            sort_key(info, Some(anchor), cam_pos, back, right),
        )
    };
    // Same diagonal across a sector boundary (54,38 vs 54,37): the sprite further right
    // sorts later, matching `nearness` (`order.wesl`).
    let (left_near, left_key) = sprite_key(3481.5, 2433.5, 0.0);
    let (right_near, right_key) = sprite_key(3483.5, 2431.5, 0.0);
    assert!(left_near < right_near);
    assert!(left_key < right_key);
    // Adjacent cells on the same diagonal within one sector: `f64` keeps the 0.152-unit step
    // that `f32` quantisation at `Layer::Objects.bias()` rounded to a tie.
    let (adj_left_near, adj_left_key) = sprite_key(3494.5, 2444.5, 0.0);
    let (adj_right_near, adj_right_key) = sprite_key(3495.5, 2443.5, 0.0);
    assert!(adj_left_near < adj_right_near);
    assert!(adj_left_key < adj_right_key);
    // Same cell, consecutive chain slots: `CHAIN` (0.0045) is preserved.
    let (chain0_near, chain0_key) = sprite_key(3483.5, 2431.5, 0.0);
    let (chain1_near, chain1_key) = sprite_key(3483.5, 2431.5, 1.0);
    assert!(chain0_near < chain1_near);
    assert!(chain0_key < chain1_key);
    // Layers stay strictly separated and `AlwaysOnTop` stays first.
    let shadow_key = sort_key(
        TransparentSortingInfo3d::Sorted {
            mesh_center: iso::ground(3483.5, 2431.5),
            depth_bias: Layer::Shadows.bias(),
        },
        None,
        cam_pos,
        back,
        right,
    );
    let glow_key = sort_key(
        TransparentSortingInfo3d::Sorted {
            mesh_center: iso::ground(3483.5, 2431.5),
            depth_bias: Layer::Glows.bias(),
        },
        None,
        cam_pos,
        back,
        right,
    );
    let top_key = sort_key(
        TransparentSortingInfo3d::AlwaysOnTop,
        None,
        cam_pos,
        back,
        right,
    );
    assert!(top_key < shadow_key);
    assert!(shadow_key < left_key);
    assert!(right_key < glow_key);
    // Non-sprite meshes in `Layer::Objects` interleave by row depth with fading sprites.
    let earlier_row = sort_key(
        TransparentSortingInfo3d::Sorted {
            mesh_center: iso::ground(3481.5, 2432.5),
            depth_bias: Layer::Objects.bias(),
        },
        None,
        cam_pos,
        back,
        right,
    );
    let later_row = sort_key(
        TransparentSortingInfo3d::Sorted {
            mesh_center: iso::ground(3481.5, 2434.5),
            depth_bias: Layer::Objects.bias(),
        },
        None,
        cam_pos,
        back,
        right,
    );
    assert!(earlier_row < left_key && right_key < later_row);
}

#[test]
fn fringe_shadow_applies_only_to_non_shadow_object_fringes() {
    let make = |pass, shadow| {
        SpriteKey::from(&SpriteMaterial {
            atlas: Handle::default(),
            tint: Vec4::ONE,
            fade: Handle::default(),
            shadow_coverage: crate::shadows::FRINGE_COVERAGE,
            shadow_depth: crate::shadows::FRINGE_DEPTH,
            frame_offset: Vec4::ZERO,
            pass,
            alpha_test: true,
            on_floor: false,
            shadow,
        })
    };
    assert!(make(Pass::Fringe(Layer::Objects), false).fringe_shadow);
    assert!(!make(Pass::Fringe(Layer::Objects), true).fringe_shadow);
    assert!(!make(Pass::Body, false).fringe_shadow);
    assert!(!make(Pass::Veil, false).fringe_shadow);
    for layer in [
        Layer::UnderLiquids,
        Layer::Underlays,
        Layer::StaticShadows,
        Layer::LateUnderlayShadows,
        Layer::LateUnderlays,
        Layer::Shadows,
        Layer::OverlayShadows,
        Layer::Overlays,
    ] {
        assert!(!make(Pass::Fringe(layer), false).fringe_shadow, "{layer:?}");
    }
}

#[test]
fn overlay_statics_and_kind_0x11_shadows_use_their_lists_layers() {
    // docs/re/drawing.md, "The rows" & "The statics' shadows" (`0x62AE90`, `0x62FF60`):
    // list-4 `OVERLAY` statics use `Layer::Overlays`; mask-2 kind-`0x11` shadows sort at/before
    // their sprite's own list (`Layer::LateUnderlayShadows` for list 2, `Layer::OverlayShadows`
    // after `Layer::Glows` for list 4).
    let dir =
        std::env::temp_dir().join(format!("opensacred-statics-layers-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("shadows.ktx2"), 512, 512, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: Vec::new(),
        assembled_from: Vec::new(),
    };
    let sprites = Sprites {
        sprites: vec![None, Some(whole(8, 8))],
    };
    write_sprites(&dir, &sprites);
    let shadow = Shadow {
        foot: [0, 0],
        size: 8,
        cell: 0,
        leaning: false,
    };
    let object = |type_flags, mask| StaticObject {
        kind: 1,
        type_flags,
        cell: 5 * u16::try_from(SIDE).unwrap() + 5,
        x: 0,
        y: 0,
        record: 0,
        flags: 0,
        mask,
        sprite: 1,
        animation: None,
        miniature: None,
        shadow: Some(shadow),
        floor: None,
        children: Vec::new(),
    };
    let cell = opensacred_data::world::Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: vec![
            object(OVERLAY, 1),
            object(UNDERLAY | CASTS_SHADOW, 2),
            object(OVERLAY | CASTS_SHADOW, 2),
        ],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(
        &dir,
        &world,
        &sprites,
        Some("shadows.ktx2"),
        &sector,
        Spread::Alone,
    )
    .unwrap();
    fs::remove_dir_all(&dir).unwrap();

    let sprite_layers: Vec<Layer> = statics
        .batches
        .iter()
        .filter(|b| matches!(b.texture, BatchTexture::Page(_)))
        .map(|b| b.layer)
        .collect();
    assert!(sprite_layers.contains(&Layer::Overlays));
    assert!(sprite_layers.contains(&Layer::LateUnderlays));
    assert!(!sprite_layers.contains(&Layer::Objects));

    let shadow_layers: Vec<Layer> = statics
        .batches
        .iter()
        .filter(|b| matches!(b.texture, BatchTexture::Shadows))
        .map(|b| b.layer)
        .collect();
    assert!(shadow_layers.contains(&Layer::LateUnderlayShadows));
    assert!(shadow_layers.contains(&Layer::OverlayShadows));
    assert!(!shadow_layers.contains(&Layer::Shadows));
    assert!(Layer::LateUnderlayShadows < Layer::LateUnderlays);
    assert!(Layer::Glows < Layer::OverlayShadows && Layer::OverlayShadows < Layer::Overlays);
}

#[test]
fn drained_material_13_miniature_builds_wet_and_dry_batches() {
    // docs/re/drawing.md, "The liquid cells" (`0x62B4A1`–`0x62B550`): material-13 miniatures
    // build both a wet (`Layer::UnderLiquids`, `drain = Some(false)`) and a dry
    // (`Layer::Underlays`, `drain = Some(true)`) batch so loaded sectors switch live.
    let dir =
        std::env::temp_dir().join(format!("opensacred-statics-drain13-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world/mini.ktx2"), 64, 64, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["mini.ktx2".to_owned()],
        assembled_from: Vec::new(),
    };
    let sprites = Sprites {
        sprites: Vec::new(),
    };
    let cell = opensacred_data::world::Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x90,
    };
    let sector = Sector {
        x: 29,
        y: 72,
        id: 0,
        liquids: [liquids::DRAINED, 0],
        cells: vec![cell; SIDE * SIDE],
        statics: vec![StaticObject {
            kind: 1,
            type_flags: UNDERLAY,
            cell: 0,
            x: 0,
            y: 0,
            record: 0,
            flags: MINIATURE,
            mask: 1,
            sprite: 0,
            animation: None,
            miniature: Some(opensacred_data::world::Miniature {
                atlas: 0,
                params: [0, 0, 16, 0, 0],
            }),
            shadow: None,
            floor: None,
            children: Vec::new(),
        }],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let got: Vec<(Layer, Option<bool>)> =
        statics.batches.iter().map(|b| (b.layer, b.drain)).collect();
    assert!(got.contains(&(Layer::UnderLiquids, Some(false))), "{got:?}");
    assert!(got.contains(&(Layer::Underlays, Some(true))), "{got:?}");
}

#[test]
fn miniature_quad_never_sets_fades_even_with_fades_type_flag() {
    // docs/re/drawing.md, "Blending" & "The trees about the heroes" (`0x62FF60`, `0x630400`,
    // `0x630F2C`): miniatures do not fade even when their type carries bit `0x10` (`FADES`).
    let object = StaticObject {
        kind: 1,
        type_flags: FADES,
        cell: 0,
        x: 0,
        y: 0,
        record: 0,
        flags: MINIATURE,
        mask: 1,
        sprite: 0,
        animation: None,
        miniature: Some(opensacred_data::world::Miniature {
            atlas: 0,
            params: [0, 0, 16, 0, 0],
        }),
        shadow: None,
        floor: None,
        children: Vec::new(),
    };
    let q = quad(&object, &BTreeMap::new(), &HashMap::new()).expect("miniature quad");
    assert!(!q.fades);
}

#[test]
fn animated_miniature_frame_and_offset_follow_original_formula() {
    let atlas = Vec2::splat(MINIATURE_ATLAS);
    // 4×4 `timing=2, frames=16`: full cycle = 250 * 2 * 4 = 2,000 ms (`0x630B8E`–`0x630BF8`).
    let flame = MiniatureAnim {
        cols: 4,
        rows: 4,
        timing: 2,
        frames: 16,
    };
    assert_eq!(flame.frame_at(0), 0);
    assert_eq!(flame.frame_at(125), 0);
    assert_eq!(flame.frame_at(126), 1);
    assert_eq!(flame.offset(1, atlas), Vec4::new(0.25, 0.0, 64.0, 0.0));
    assert_eq!(flame.frame_at(500), 4);
    assert_eq!(flame.offset(4, atlas), Vec4::new(0.0, 0.25, 0.0, 64.0));
    assert_eq!(flame.frame_at(1000), 8);
    assert_eq!(flame.offset(8, atlas), Vec4::new(0.0, 0.5, 0.0, 128.0));
    assert_eq!(flame.frame_at(1998), 15);
    assert_eq!(flame.offset(15, atlas), Vec4::new(0.75, 0.75, 192.0, 192.0));
    assert_eq!(flame.frame_at(2000), 0);

    // 2×2 `timing=2, frames=4`: 1,000 ms cycle.
    let waterfall = MiniatureAnim {
        cols: 2,
        rows: 2,
        timing: 2,
        frames: 4,
    };
    for (ms, expected) in [(0, 0), (250, 1), (500, 2), (750, 3), (1000, 0)] {
        assert_eq!(waterfall.frame_at(ms), expected, "ms={ms}");
    }

    // 2×2 `timing=1, frames=4`: 500 ms cycle.
    let fast = MiniatureAnim {
        cols: 2,
        rows: 2,
        timing: 1,
        frames: 4,
    };
    for (ms, expected) in [(0, 0), (125, 1), (250, 2), (375, 3), (500, 0)] {
        assert_eq!(fast.frame_at(ms), expected, "ms={ms}");
    }

    // Zero timing, zero cols, or <= 1 frames never divide by zero and stay on frame 0.
    for degenerate in [
        MiniatureAnim {
            cols: 0,
            rows: 4,
            timing: 2,
            frames: 16,
        },
        MiniatureAnim {
            cols: 4,
            rows: 4,
            timing: 0,
            frames: 16,
        },
        MiniatureAnim {
            cols: 4,
            rows: 4,
            timing: 2,
            frames: 0,
        },
        MiniatureAnim {
            cols: 4,
            rows: 4,
            timing: 2,
            frames: 1,
        },
    ] {
        assert_eq!(degenerate.frame_at(1234), 0);
    }
}

#[test]
fn animated_miniature_batches_update_material_frame_offset_and_pause_with_virtual_time() {
    use bevy::asset::AssetApp;
    use std::time::Duration;

    let dir = std::env::temp_dir().join(format!(
        "opensacred-statics-anim-mini-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("world/mini.ktx2"), 256, 256, [255; 4]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: vec!["mini.ktx2".to_owned()],
        assembled_from: Vec::new(),
    };
    let sprites = Sprites {
        sprites: Vec::new(),
    };
    let dry_cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x00,
    };
    let mut cells = vec![dry_cell.clone(); SIDE * SIDE];
    // Cell 1 is drainable material-13 water (`0x62E410` wet + `0x62FF60` dry).
    cells[1].ground = 0x90;
    let sector = Sector {
        x: 29,
        y: 72,
        id: 0,
        liquids: [liquids::DRAINED, 0],
        cells,
        statics: vec![
            // Dry 4×4 `timing=2, frames=16` animated flame.
            StaticObject {
                kind: 1053,
                type_flags: 0,
                cell: 0,
                x: 0,
                y: 0,
                record: 0,
                flags: MINIATURE | ANIMATED,
                mask: 1,
                sprite: 0,
                animation: None,
                miniature: Some(opensacred_data::world::Miniature {
                    atlas: 0,
                    params: [4, 4, 0, 2, 16],
                }),
                shadow: None,
                floor: None,
                children: Vec::new(),
            },
            // Drainable liquid-cell 2×2 `timing=1, frames=4` animated swirl.
            StaticObject {
                kind: 1038,
                type_flags: UNDERLAY,
                cell: 1,
                x: 0,
                y: 0,
                record: 1,
                flags: MINIATURE | ANIMATED,
                mask: 1,
                sprite: 0,
                animation: None,
                miniature: Some(opensacred_data::world::Miniature {
                    atlas: 0,
                    params: [2, 2, 0, 1, 4],
                }),
                shadow: None,
                floor: None,
                children: Vec::new(),
            },
            // Still miniature on the same atlas must stay separate with `frame_offset == ZERO`.
            StaticObject {
                kind: 1000,
                type_flags: 0,
                cell: 0,
                x: 10,
                y: 0,
                record: 2,
                flags: MINIATURE,
                mask: 1,
                sprite: 0,
                animation: None,
                miniature: Some(opensacred_data::world::Miniature {
                    atlas: 0,
                    params: [0, 0, 32, 0, 0],
                }),
                shadow: None,
                floor: None,
                children: Vec::new(),
            },
        ],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
    fs::remove_dir_all(&dir).unwrap();

    let flame = MiniatureAnim {
        cols: 4,
        rows: 4,
        timing: 2,
        frames: 16,
    };
    let swirl = MiniatureAnim {
        cols: 2,
        rows: 2,
        timing: 1,
        frames: 4,
    };
    assert_eq!(statics.batches.len(), 4);
    assert!(statics.batches.iter().any(|b| b.anim.is_none()));
    assert!(
        statics
            .batches
            .iter()
            .any(|b| b.anim == Some(flame) && b.layer == Layer::Objects)
    );
    assert!(
        statics
            .batches
            .iter()
            .any(|b| b.anim == Some(swirl) && b.layer == Layer::UnderLiquids)
    );
    assert!(
        statics
            .batches
            .iter()
            .any(|b| b.anim == Some(swirl) && b.layer == Layer::Underlays)
    );

    let mut app = App::new();
    app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<SpriteMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<Fade>()
        .add_systems(Update, animate_miniatures);

    let world = app.world_mut();
    world.resource_scope(|world, assets: bevy::prelude::Mut<AssetServer>| {
        world.resource_scope(|world, mut images: bevy::prelude::Mut<Assets<Image>>| {
            world.resource_scope(|world, mut meshes: bevy::prelude::Mut<Assets<Mesh>>| {
                world.resource_scope(
                    |world, mut materials: bevy::prelude::Mut<Assets<SpriteMaterial>>| {
                        world.resource_scope(|world, fade: bevy::prelude::Mut<Fade>| {
                            let mut commands = world.commands();
                            spawn(
                                &mut commands,
                                statics,
                                &assets,
                                &mut images,
                                &mut meshes,
                                &mut materials,
                                Common {
                                    fade: &fade,
                                    shadows: None,
                                },
                            );
                        });
                    },
                );
            });
        });
    });
    app.world_mut().flush();

    let offsets = |app: &mut App, target: Option<MiniatureAnim>| -> Vec<Vec4> {
        let mut out = Vec::new();
        let mut query = app
            .world_mut()
            .query::<(Option<&AnimatedMiniature>, &MeshMaterial3d<SpriteMaterial>)>();
        let pairs: Vec<_> = query
            .iter(app.world())
            .filter(|(anim, _)| anim.map(|a| a.anim) == target)
            .map(|(_, mat)| mat.0.clone())
            .collect();
        let materials = app.world().resource::<Assets<SpriteMaterial>>();
        for handle in pairs {
            out.push(materials.get(&handle).unwrap().frame_offset);
        }
        out
    };

    // Prime `TimePlugin` (its first update initializes the clock with delta 0).
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::ZERO,
    ));
    app.update();

    // Advance 500 ms in two 250 ms steps (within `Time<Virtual>`'s default 250 ms max delta):
    // flame reaches frame 4 `(0.0, 0.25, 0.0, 64.0)` and swirl wraps back to frame 0.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(250),
    ));
    app.update();
    app.update();
    assert_eq!(
        offsets(&mut app, Some(flame)),
        vec![Vec4::new(0.0, 0.25, 0.0, 64.0); 2]
    );
    assert_eq!(offsets(&mut app, Some(swirl)), vec![Vec4::ZERO; 4]);
    assert_eq!(offsets(&mut app, None), vec![Vec4::ZERO; 2]);

    // At 626 ms (`+126 ms`): flame reaches frame 5 `(0.25, 0.25, 64.0, 64.0)` and both wet and
    // dry swirl batches reach frame 1 `(0.5, 0.0, 128.0, 0.0)`.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(126),
    ));
    app.update();
    assert_eq!(
        offsets(&mut app, Some(flame)),
        vec![Vec4::new(0.25, 0.25, 64.0, 64.0); 2]
    );
    assert_eq!(
        offsets(&mut app, Some(swirl)),
        vec![Vec4::new(0.5, 0.0, 128.0, 0.0); 4]
    );
    assert_eq!(offsets(&mut app, None), vec![Vec4::ZERO; 2]);

    // While virtual time is paused, real time advancing leaves miniature frames frozen.
    app.world_mut()
        .resource_mut::<Time<bevy::time::Virtual>>()
        .pause();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(250),
    ));
    app.update();
    assert_eq!(
        offsets(&mut app, Some(flame)),
        vec![Vec4::new(0.25, 0.25, 64.0, 64.0); 2]
    );
    assert_eq!(
        offsets(&mut app, Some(swirl)),
        vec![Vec4::new(0.5, 0.0, 128.0, 0.0); 4]
    );
}

#[test]
fn animated_sprite_frame_follows_delay_and_loops() {
    // 50 frames at delay 10 (100 ms/frame, 5,000 ms loop; `WAFA_*` waterfalls).
    assert_eq!(sprite_frame(0, 50, 10), Some(0));
    assert_eq!(sprite_frame(99, 50, 10), Some(0));
    assert_eq!(sprite_frame(100, 50, 10), Some(1));
    assert_eq!(sprite_frame(199, 50, 10), Some(1));
    assert_eq!(sprite_frame(4_900, 50, 10), Some(49));
    assert_eq!(sprite_frame(4_999, 50, 10), Some(49));
    assert_eq!(sprite_frame(5_000, 50, 10), Some(0));
    // 50 frames at delay 15 (150 ms/frame, 7,500 ms loop; spray waterfalls).
    assert_eq!(sprite_frame(149, 50, 15), Some(0));
    assert_eq!(sprite_frame(150, 50, 15), Some(1));
    assert_eq!(sprite_frame(7_350, 50, 15), Some(49));
    assert_eq!(sprite_frame(7_500, 50, 15), Some(0));
    // Non-animated or degenerate delay returns None.
    assert_eq!(sprite_frame(0, 0, 10), None);
    assert_eq!(sprite_frame(0, 1, 10), None);
    assert_eq!(sprite_frame(0, 50, 0), None);
}

#[test]
fn animated_static_sprite_packs_all_frames_and_advances_on_virtual_time() {
    let dir = std::env::temp_dir().join(format!("opensacred-statics-anim-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("world")).unwrap();
    write_atlas(&dir.join("shadows.ktx2"), 512, 512, [0, 0, 0, 170]);
    let world = World {
        sectors: Vec::new(),
        sheets: Vec::new(),
        atlases: Vec::new(),
        assembled_from: Vec::new(),
    };
    // Three frames with distinct bounding rects (as 44 of the 90 animated types have).
    let sprites = Sprites {
        sprites: vec![
            None,
            Some(Sprite {
                width: 16,
                height: 16,
                rect: [0, 0, 16, 16],
            }),
            Some(Sprite {
                width: 24,
                height: 32,
                rect: [2, 4, 24, 32],
            }),
            Some(Sprite {
                width: 32,
                height: 20,
                rect: [4, 0, 32, 20],
            }),
        ],
    };
    write_sprites(&dir, &sprites);
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let shadow = Shadow {
        cell: 74,
        foot: [8, 16],
        size: 16,
        leaning: false,
    };
    let sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: vec![StaticObject {
            cell: 5 * u16::try_from(SIDE).unwrap() + 5,
            kind: 15_487,
            flags: 0,
            x: 100,
            y: 200,
            record: 1,
            type_flags: CASTS_SHADOW | 9,
            mask: 1,
            sprite: 1,
            animation: Some(SpriteAnimation {
                frames: 3,
                delay: 10,
            }),
            miniature: None,
            shadow: Some(shadow),
            floor: None,
            children: Vec::new(),
        }],
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    let mut built = build(
        &dir,
        &world,
        &sprites,
        Some("shadows.ktx2"),
        &sector,
        Spread::Alone,
    )
    .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    // Counted once in `drawn`, shadow emitted in list 1, animated sprite in `animated`.
    assert_eq!(built.drawn, 1);
    assert_eq!(built.batches.len(), 1);
    assert!(matches!(built.batches[0].texture, BatchTexture::Shadows));
    assert_eq!(built.animated.len(), 1);
    let group = built.animated.pop().unwrap();
    assert_eq!(group.slots.len(), 3);
    assert_eq!(group.cycles, vec![(3, 10)]);
    // Frame 1's quad uses its own rect `[2, 4, 24, 32]` offset from `(100, 200)`.
    let frame1 = group.slots.iter().find(|s| s.frame == 1).unwrap().first as usize;
    assert_eq!(group.batch.screens[frame1], [102.0, 204.0]);
    assert_eq!(group.batch.screens[frame1 + 2], [124.0, 232.0]);
    // Degenerate triangle when no frame is active on a page.
    assert_eq!(active_indices(&group.slots, &[99]), vec![0, 0, 0]);

    // Drive `animate_sprites` through a Bevy `App` on virtual time, including a pause.
    let mut app = App::new();
    app.insert_resource(Time::<()>::default())
        .insert_resource(Assets::<Mesh>::default())
        .add_systems(Update, animate_sprites);
    let initial = group.batch.indices.clone();
    let mesh = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(batch_mesh(
            &group.batch,
            initial,
            RenderAssetUsages::default(),
        ));
    let slots = group.slots.clone();
    app.world_mut().spawn(AnimatedSprites {
        mesh: mesh.clone(),
        slots: group.slots,
        cycles: group.cycles,
        shown: Vec::new(),
    });
    let current_first = |app: &App| -> u32 {
        let Some(Indices::U32(indices)) = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&mesh)
            .and_then(Mesh::indices)
        else {
            panic!("missing u32 indices");
        };
        indices[0]
    };
    let frame_first = |frame: u16| slots.iter().find(|s| s.frame == frame).unwrap().first;
    // t = 0 -> frame 0.
    app.update();
    assert_eq!(current_first(&app), frame_first(0));
    // Advance 100 ms -> frame 1.
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(100));
    app.update();
    assert_eq!(current_first(&app), frame_first(1));
    // Pause (advance by 0) -> stays on frame 1.
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::ZERO);
    app.update();
    assert_eq!(current_first(&app), frame_first(1));
    // Advance 100 ms -> frame 2, then another 100 ms -> wraps to frame 0.
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(100));
    app.update();
    assert_eq!(current_first(&app), frame_first(2));
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(100));
    app.update();
    assert_eq!(current_first(&app), frame_first(0));
}
