//! A sector's sprite pages put together by the browser's worker (`web/atlas/`): a [`Job`] asks for
//! them and takes them over once they are done.
use super::*;
use std::result::Result as BridgeResult;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = sacredAtlasBegin)]
    fn begin(x: u32, y: u32, plan: &[u32]) -> BridgeResult<u32, JsValue>;
    #[wasm_bindgen(catch, js_name = sacredAtlasPoll)]
    fn poll(token: u32) -> BridgeResult<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = sacredAtlasCancel)]
    fn cancel(token: u32) -> BridgeResult<(), JsValue>;
}

pub(super) struct Job {
    token: u32,
    heights: Vec<usize>,
    pub(super) assembled: BTreeMap<u32, Assembled>,
    pub(super) packed: (Vec<Page>, Placed),
    pixels: Vec<u8>,
}

impl Job {
    pub(super) fn new(at: (u32, u32), ids: &[u32], sprites: &Sprites) -> Option<Self> {
        if ids.is_empty() {
            return None;
        }
        let mut assembled = BTreeMap::new();
        for &id in ids {
            let rect = sprites
                .sprites
                .get(id as usize)?
                .as_ref()?
                .rect
                .map(i32::from);
            let width = usize::try_from(rect[2] - rect[0]).ok()?;
            let height = usize::try_from(rect[3] - rect[1]).ok()?;
            let stride = (
                width.next_multiple_of(SPRITE_ALIGN),
                height.next_multiple_of(SPRITE_ALIGN),
            );
            assembled.insert(
                id,
                Assembled {
                    rect,
                    width,
                    height,
                    stride,
                    levels: vec![],
                },
            );
        }
        // Verify baked coordinates against the actual sector, including modded worlds.
        let (plans, placed) = layout_pages(&assembled);
        let mut plan = Vec::new();
        let mut heights = Vec::new();
        for (height, mut entries) in plans {
            heights.push(height);
            plan.extend([height as u32, entries.len() as u32]);
            entries.sort_unstable();
            for (id, x, y) in entries {
                plan.extend([id, x as u32, y as u32]);
            }
        }
        let token = begin(at.0, at.1, &plan).ok()?;
        if token == 0 {
            return None;
        }
        Some(Self {
            token,
            heights,
            assembled,
            packed: (vec![], placed),
            pixels: vec![],
        })
    }

    pub(super) fn step(&mut self, urgent: bool) -> Option<Stepped> {
        let data = poll(self.token).ok()?;
        // A synchronous visible-sector build cannot wait for browser events.
        if data.is_null() {
            return (!urgent).then_some(Stepped::Waiting);
        }
        let part = data.dyn_into::<js_sys::Uint8Array>().ok()?;
        let height = *self.heights.get(self.packed.0.len())?;
        let size = PAGE * height * 4 * 85 / 64;
        let start = self.pixels.len();
        let end = start.checked_add(part.length() as usize)?;
        if end <= start || end > size {
            return None;
        }
        if start == 0 {
            self.pixels.try_reserve_exact(size).ok()?;
        }
        self.pixels.resize(end, 0);
        part.copy_to(&mut self.pixels[start..]);
        if end == size {
            self.packed.0.push(Page {
                width: PAGE,
                height,
                pixels: std::mem::take(&mut self.pixels),
            });
        }
        Some(if self.packed.0.len() == self.heights.len() {
            Stepped::Done
        } else {
            Stepped::On
        })
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let _ = cancel(self.token);
    }
}
