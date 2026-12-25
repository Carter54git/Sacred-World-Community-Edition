//! A save's picture (#1991, #4020; docs/re/saves.md, "The picture"): the frame as the game is
//! saved, 384 × 288 RGB8 PNG, which the saves' window shows in its rows at the size it draws it.
//!
//! The original takes it as the menu opens (`esc_menu::show`), on key S before the saves' window,
//! and before quick saves and autosaves, keeping the last taken. The game takes the window's frame
//! ([`take`]), its 4:3 middle (docs/decisions/interface.md, "Save's picture of the screen's
//! middle"), and box-filters it ([`Picture::sample`]) to three times the original's 128 × 96,
//! where `cEngine_captureInternal` (`0x613670`) averages up to four pixels 8 apart per output
//! pixel at 4 bits a channel (docs/decisions/interface.md, "Save's picture finer than the
//! original's"); readback arrives a frame or two later in [`Taken`], and [`Picture::shown`] scales
//! it to the window's pixels.

use std::io::Cursor;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{App, Commands, On, OnExit, Plugin, ResMut, Resource, World, warn};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use serde::{Deserialize, Serialize};

/// The picture's size: three times the original's 128 × 96 each way.
pub const WIDTH: u32 = 384;
pub const HEIGHT: u32 = 288;
/// The original's screen, whose shape the picture takes of a window's frame.
const SCREEN: (u32, u32) = (1024, 768);

/// A save's picture: the bytes of a PNG of [`WIDTH`] × [`HEIGHT`] pixels at eight bits a channel
/// of red, green and blue; non-PNG bytes fail decoding and show nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture(pub Vec<u8>);

impl Picture {
    /// The picture of a frame `width` × `height` of RGBA8 `rgba`, from the top: its middle of the
    /// original's screen's shape made [`WIDTH`] × [`HEIGHT`] by a box ([`boxed`]).
    pub fn sample(rgba: &[u8], width: u32, height: u32) -> Result<Self> {
        let (w, h) = (u64::from(width), u64::from(height));
        ensure!(
            w > 0 && h > 0 && u64::try_from(rgba.len())? >= w * h * 4,
            "a frame of {width} × {height} in {} bytes",
            rgba.len()
        );
        // The screen's shape in the frame, centred.
        let (sw, sh) = (u64::from(SCREEN.0), u64::from(SCREEN.1));
        let (cw, ch) = if w * sh > h * sw {
            (h * sw / sh, h)
        } else {
            (w, w * sh / sw)
        };
        let middle = Region {
            x: u32::try_from((w - cw) / 2)?,
            y: u32::try_from((h - ch) / 2)?,
            width: u32::try_from(cw)?,
            height: u32::try_from(ch)?,
        };
        let rgb = boxed(rgba, width, middle, (WIDTH, HEIGHT), 3);
        Ok(Self(png(&rgb, WIDTH, HEIGHT)?))
    }

    /// Its pixels as RGBA8 from the top, and its size.
    pub fn rgba(&self) -> Result<((u32, u32), Vec<u8>)> {
        let decoder = png::Decoder::new(Cursor::new(self.0.as_slice()));
        let mut reader = decoder.read_info().context("reading the picture's PNG")?;
        let size = reader
            .output_buffer_size()
            .context("the picture's PNG too large")?;
        let mut rgb = vec![0; size];
        let info = reader
            .next_frame(&mut rgb)
            .context("reading the picture's pixels")?;
        ensure!(
            info.color_type == png::ColorType::Rgb && info.bit_depth == png::BitDepth::Eight,
            "a picture of {:?} at {:?}, not RGB at eight bits",
            info.color_type,
            info.bit_depth
        );
        rgb.truncate(info.buffer_size());
        let rgba = rgb
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect();
        Ok(((info.width, info.height), rgba))
    }

    /// Its pixels as RGBA8 from the top for a place of `shown` pixels, and their size: made that
    /// small by a box where the place is smaller, as they are where it is not, which the GPU
    /// stretches.
    pub fn shown(&self, shown: (u32, u32)) -> Result<((u32, u32), Vec<u8>)> {
        let ((width, height), rgba) = self.rgba()?;
        if shown.0 == 0 || shown.1 == 0 || (shown.0 >= width && shown.1 >= height) {
            return Ok(((width, height), rgba));
        }
        let to = (shown.0.min(width), shown.1.min(height));
        let whole = Region {
            x: 0,
            y: 0,
            width,
            height,
        };
        Ok((to, boxed(&rgba, width, whole, to, 4)))
    }
}

/// A rectangle of a frame's pixels.
#[derive(Clone, Copy, Debug)]
struct Region {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

/// The pixels of `region` of an RGBA8 frame `width` wide made `to` by a box, from the top, each
/// pixel the mean of each channel of the frame's pixels it covers, at least one; of the first
/// `channels` channels, 3 for RGB and 4 for RGBA.
fn boxed(rgba: &[u8], width: u32, region: Region, to: (u32, u32), channels: usize) -> Vec<u8> {
    // The frame's columns and rows that each pixel covers.
    let spans = |start: u32, length: u32, count: u32| -> Vec<(usize, usize)> {
        let (start, length, count) = (u64::from(start), u64::from(length), u64::from(count.max(1)));
        (0..count)
            .map(|i| {
                let first = start + i * length / count;
                let end = (start + (i + 1) * length / count).max(first + 1);
                (
                    usize::try_from(first).unwrap_or(usize::MAX),
                    usize::try_from(end).unwrap_or(usize::MAX),
                )
            })
            .collect()
    };
    let columns = spans(region.x, region.width, to.0);
    let rows = spans(region.y, region.height, to.1);
    let stride = usize::try_from(width).unwrap_or(0) * 4;
    let mut out = Vec::with_capacity(columns.len() * rows.len() * channels);
    for &(top, bottom) in &rows {
        for &(left, right) in &columns {
            let mut sums = [0u64; 4];
            let mut count = 0u64;
            for y in top..bottom {
                let Some(row) = rgba.get(y * stride + left * 4..y * stride + right * 4) else {
                    continue;
                };
                for pixel in row.as_chunks::<4>().0 {
                    for (sum, &value) in sums.iter_mut().zip(pixel) {
                        *sum += u64::from(value);
                    }
                    count += 1;
                }
            }
            let count = count.max(1);
            out.extend(
                sums.iter()
                    .take(channels)
                    .map(|&sum| u8::try_from((sum + count / 2) / count).unwrap_or(u8::MAX)),
            );
        }
    }
    out
}

/// The PNG of `rgb`, `width` × `height` at eight bits a channel.
fn png(rgb: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .context("writing the picture's header")?;
    writer
        .write_image_data(rgb)
        .context("writing the picture's pixels")?;
    writer.finish().context("ending the picture's PNG")?;
    Ok(bytes)
}

/// The last picture taken, how many captures have completed, how many have been requested in this
/// game, and the game's generation, which discards late captures from an exited game.
#[derive(Resource, Default)]
pub struct Taken {
    pub picture: Option<Picture>,
    pub count: u32,
    pub requested: u32,
    generation: u64,
}

impl Taken {
    /// Whether a capture requested in this game has not arrived yet.
    pub fn pending(&self) -> bool {
        self.requested > self.count
    }

    /// Clears the picture and invalidates any capture still in flight from an exited game.
    fn clear(&mut self) {
        self.picture = None;
        self.requested = self.count;
        self.generation = self.generation.wrapping_add(1);
    }

    /// Constructs [`Taken`] with an explicit completion count and picture for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test(count: u32, picture: Option<Picture>) -> Self {
        Self {
            picture,
            count,
            requested: count,
            generation: 0,
        }
    }
}

/// Takes the window's next frame as the save's picture ([`Taken`]).
pub fn take(commands: &mut Commands) {
    commands.queue(|world: &mut World| {
        take_in(world);
    });
}

/// Takes the window's next frame as the save's picture, from a system of the whole world,
/// returning the [`Taken::count`] target at which this capture completes.
pub fn take_in(world: &mut World) -> u32 {
    let (target, generation) = match world.get_resource_mut::<Taken>() {
        Some(mut taken) => {
            taken.requested += 1;
            (taken.requested, taken.generation)
        }
        None => (1, 0),
    };
    world.spawn(Screenshot::primary_window()).observe(
        move |captured: On<ScreenshotCaptured>, taken: Option<ResMut<Taken>>| {
            taken_of(captured, taken, generation);
        },
    );
    target
}

/// The frame captured, made the picture into [`Taken`] unless the game that requested it has
/// already been left.
fn taken_of(captured: On<ScreenshotCaptured>, taken: Option<ResMut<Taken>>, generation: u64) {
    let Some(mut taken) = taken else {
        return;
    };
    if taken.generation != generation {
        return;
    }
    let picture = captured
        .image
        .clone()
        .try_into_dynamic()
        .context("the frame's format")
        .and_then(|frame| {
            let frame = frame.to_rgba8();
            Picture::sample(frame.as_raw(), frame.width(), frame.height())
        });
    taken.picture = picture.inspect_err(|e| warn!("save picture: {e:#}")).ok();
    taken.count += 1;
}

/// Clears [`Taken`] as the game is left so no previous game's picture or late readback leaks into
/// the next game.
fn clear(mut taken: ResMut<Taken>) {
    taken.clear();
}

/// The saves' pictures.
pub struct SavePicturePlugin;

impl Plugin for SavePicturePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Taken>()
            .add_systems(OnExit(crate::game::AppState::InGame), clear);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of `width` × `height` whose pixel (x, y) is `paint(x, y)`.
    fn frame(width: u32, height: u32, paint: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let [r, g, b] = paint(x, y);
                rgba.extend([r, g, b, 255]);
            }
        }
        rgba
    }

    fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
        let at = usize::try_from((y * width + x) * 4).unwrap();
        rgba[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn a_pixel_is_the_mean_of_the_frames_pixels_it_covers() {
        // A 1152 × 864 frame, three of its pixels each way to one of the picture's: a checker of
        // single pixels black and white is grey throughout, and each pixel's own block of three
        // keeps its colour whole.
        let checker = frame(1152, 864, |x, y| {
            if (x + y) % 2 == 0 {
                [255, 255, 255]
            } else {
                [0, 0, 0]
            }
        });
        let ((width, height), rgba) = Picture::sample(&checker, 1152, 864)
            .unwrap()
            .rgba()
            .unwrap();
        assert_eq!((width, height), (WIDTH, HEIGHT));
        // Five whites of nine and four of nine by turns.
        assert_eq!(pixel(&rgba, width, 0, 0), [142, 142, 142, 255]);
        assert_eq!(pixel(&rgba, width, 1, 0), [113, 113, 113, 255]);
        let blocks = frame(1152, 864, |x, y| {
            [
                u8::try_from((x / 3) % 256).unwrap(),
                u8::try_from((y / 3) % 256).unwrap(),
                200,
            ]
        });
        let (_, rgba) = Picture::sample(&blocks, 1152, 864).unwrap().rgba().unwrap();
        assert_eq!(pixel(&rgba, WIDTH, 0, 0), [0, 0, 200, 255]);
        assert_eq!(pixel(&rgba, WIDTH, 20, 10), [20, 10, 200, 255]);
        assert_eq!(pixel(&rgba, WIDTH, 383, 287), [127, 31, 200, 255]);
    }

    #[test]
    fn a_wide_frame_gives_its_middle_of_the_screens_shape() {
        // A 1920 × 1080 frame: its middle 1440 wide is the screen, the sides apart.
        let wide = frame(1920, 1080, |x, _| {
            if (240..1680).contains(&x) {
                [255, 255, 255]
            } else {
                [0, 0, 0]
            }
        });
        let ((width, _), rgba) = Picture::sample(&wide, 1920, 1080).unwrap().rgba().unwrap();
        for x in [0, 64, 383] {
            assert_eq!(pixel(&rgba, width, x, 144), [255; 4], "{x}");
        }
        assert!(Picture::sample(&wide, 1920, 1081).is_err());
    }

    #[test]
    fn a_small_frame_gives_each_pixel_one_of_its_own() {
        // A frame smaller than the picture: each of the picture's pixels takes the frame's pixel
        // it falls on, none left black.
        let rgba = frame(128, 96, |x, y| {
            [u8::try_from(x).unwrap(), u8::try_from(y).unwrap(), 1]
        });
        let (_, picture) = Picture::sample(&rgba, 128, 96).unwrap().rgba().unwrap();
        assert_eq!(pixel(&picture, WIDTH, 0, 0), [0, 0, 1, 255]);
        assert_eq!(pixel(&picture, WIDTH, 5, 8), [1, 2, 1, 255]);
        assert_eq!(pixel(&picture, WIDTH, 383, 287), [127, 95, 1, 255]);
    }

    #[test]
    fn the_shown_picture_is_made_smaller_by_a_box_alone() {
        // Halves of red and blue: shown at half its size, each half keeps its colour.
        let halves = frame(
            1024,
            768,
            |x, _| if x < 512 { [255, 0, 0] } else { [0, 0, 255] },
        );
        let picture = Picture::sample(&halves, 1024, 768).unwrap();
        let ((width, height), rgba) = picture.shown((192, 144)).unwrap();
        assert_eq!((width, height), (192, 144));
        assert_eq!(rgba.len(), 192 * 144 * 4);
        assert_eq!(pixel(&rgba, width, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&rgba, width, 191, 143), [0, 0, 255, 255]);
        // Shown larger, or at no size, it stays the picture's own.
        for place in [(384, 288), (768, 576), (0, 0)] {
            assert_eq!(
                picture.shown(place).unwrap().0,
                (WIDTH, HEIGHT),
                "{place:?}"
            );
        }
    }

    #[test]
    fn a_picture_of_the_original_words_shows_none() {
        // Non-PNG bytes (such as raw 128 × 96 ARGB4444 words) fail decoding and show nothing.
        let words = Picture([0x0F, 0xF0].repeat(128 * 96));
        assert!(words.rgba().is_err());
        assert!(words.shown((360, 270)).is_err());
    }

    #[test]
    fn exiting_in_game_clears_taken_picture_and_ignores_late_captures() {
        use bevy::asset::RenderAssetUsages;
        use bevy::image::Image;
        use bevy::prelude::NextState;
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        use bevy::state::app::AppExtStates;

        let mut app = App::new();
        app.add_plugins((
            bevy::MinimalPlugins,
            bevy::state::app::StatesPlugin,
            SavePicturePlugin,
        ))
        .init_state::<crate::game::AppState>();
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::InGame);
        app.update();

        // Populate a picture and spawn a capture that has not completed yet before leaving InGame.
        let sample = Picture::sample(&frame(16, 12, |_, _| [10, 20, 30]), 16, 12).unwrap();
        app.world_mut().resource_mut::<Taken>().picture = Some(sample);
        let target = take_in(app.world_mut());
        assert_eq!(target, 1);
        assert!(app.world().resource::<Taken>().pending());
        let shot = app
            .world_mut()
            .query_filtered::<bevy::prelude::Entity, bevy::prelude::With<Screenshot>>()
            .single(app.world())
            .unwrap();

        // Transition InGame -> Menu: picture clears and pending capture is invalidated.
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::Menu);
        app.update();
        let after_exit = app.world().resource::<Taken>();
        assert!(after_exit.picture.is_none());
        assert!(!after_exit.pending());
        let count_after_exit = after_exit.count;

        // A late ScreenshotCaptured from the exited game must be ignored.
        let late = Image::new(
            Extent3d {
                width: 16,
                height: 12,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            frame(16, 12, |_, _| [200, 100, 50]),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        app.world_mut()
            .entity_mut(shot)
            .trigger(|entity| ScreenshotCaptured {
                entity,
                image: late,
            });
        let after_late = app.world().resource::<Taken>();
        assert!(after_late.picture.is_none());
        assert_eq!(after_late.count, count_after_exit);
    }
}
