use std::collections::HashMap;
use std::rc::Rc;

use anyhow::{Result, bail};
use image::imageops::FilterType;

use crate::assets::PetSheet;

const CACHE_BYTE_LIMIT: usize = 32 * 1024 * 1024;

type Frame = Rc<[u8]>;
type FrameCache = HashMap<(u32, u32), Frame>;

/// Software renderer: crop one cell from the sprite sheet, scale it, and
/// premultiply it into BGRA for UpdateLayeredWindow.
pub struct CpuRenderer {
    sheet: PetSheet,
    width: u32,
    height: u32,
    cache: FrameCache,
    cache_bytes: usize,
}

impl CpuRenderer {
    pub fn new(width: u32, height: u32, sheet: PetSheet) -> Result<Self> {
        if sheet.crop.width == 0 || sheet.crop.height == 0 {
            bail!("pet spritesheet has an empty crop");
        }
        Ok(Self {
            sheet,
            width,
            height,
            cache: HashMap::new(),
            cache_bytes: 0,
        })
    }

    pub fn bubble_origin(
        &self,
        row: u32,
        window_width: u32,
        sprite_top: i32,
        bubble: &crate::bubble::BubbleImage,
    ) -> (i32, i32) {
        // Use the topmost ear across the entire pose. Shorter poses like
        // sleeping leave a lot of unused space above the head.
        let top = self.sheet.top_inset.get(row as usize).copied().unwrap_or(0) * self.height
            / self.sheet.crop.height;
        let gap = (self.height / 28).max(2);
        let x = (window_width.saturating_sub(bubble.width) / 2) as i32;
        let y = sprite_top + top as i32 - gap as i32 - bubble.height as i32;
        (x, y.max(0))
    }

    pub fn crop(&self) -> crate::assets::Rect {
        self.sheet.crop
    }

    /// The atlas is immutable. Only cached frames depend on the display size.
    pub fn resize(&mut self, width: u32, height: u32) {
        if (width, height) != (self.width, self.height) {
            self.width = width;
            self.height = height;
            self.cache.clear();
            self.cache_bytes = 0;
        }
    }

    pub fn render_frame(&mut self, column: u32, row: u32) -> Result<Rc<[u8]>> {
        let key = (row, column);
        if let Some(cached) = self.cache.get(&key) {
            return Ok(Rc::clone(cached));
        }

        let cropped = self.sheet.frame(column, row)?;
        let scaled =
            image::imageops::resize(&cropped, self.width, self.height, FilterType::Triangle);

        let mut out = vec![0u8; (self.width * self.height * 4) as usize];
        for (source, target) in scaled.pixels().zip(out.as_chunks_mut::<4>().0) {
            let [r, g, b, a] = source.0;
            let alpha = a as u32;
            target[0] = (b as u32 * alpha / 255) as u8;
            target[1] = (g as u32 * alpha / 255) as u8;
            target[2] = (r as u32 * alpha / 255) as u8;
            target[3] = a;
        }

        let frame_bytes = out.len();
        let frame: Rc<[u8]> = out.into();
        if frame_bytes > CACHE_BYTE_LIMIT {
            return Ok(frame);
        }
        if self.cache_bytes + frame_bytes > CACHE_BYTE_LIMIT {
            self.cache.clear();
            self.cache_bytes = 0;
        }
        self.cache.insert(key, Rc::clone(&frame));
        self.cache_bytes += frame_bytes;
        Ok(frame)
    }
}
