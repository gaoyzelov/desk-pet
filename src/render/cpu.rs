use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use anyhow::{Result, bail};
use image::imageops::FilterType;

use crate::assets::PetSheet;

const CACHE_LIMIT: usize = 64;

type Frame = Rc<[u8]>;
type FrameCache = RefCell<HashMap<(u32, u32), Frame>>;

/// Software renderer: crop one cell from the sprite sheet, scale it, and
/// premultiply it into BGRA for UpdateLayeredWindow.
pub struct CpuRenderer {
    sheet: Rc<PetSheet>,
    width: u32,
    height: u32,
    cache: FrameCache,
}

impl CpuRenderer {
    pub fn new(width: u32, height: u32, sheet: Rc<PetSheet>) -> Result<Self> {
        if sheet.crop.width == 0 || sheet.crop.height == 0 {
            bail!("pet spritesheet has an empty crop");
        }
        Ok(Self {
            sheet,
            width,
            height,
            cache: RefCell::new(HashMap::new()),
        })
    }

    pub fn render_frame(&self, column: u32, row: u32) -> Result<Rc<[u8]>> {
        let key = (row, column);
        {
            let cache = self.cache.borrow();
            if let Some(cached) = cache.get(&key) {
                return Ok(Rc::clone(cached));
            }
        }

        let sx = self.sheet.crop.x + column * self.sheet.cell_width;
        let sy = self.sheet.crop.y + row * self.sheet.cell_height;
        let cropped = image::imageops::crop_imm(
            &self.sheet.rgba,
            sx,
            sy,
            self.sheet.crop.width,
            self.sheet.crop.height,
        )
        .to_image();

        let scaled =
            image::imageops::resize(&cropped, self.width, self.height, FilterType::Nearest);

        let mut out = vec![0u8; (self.width * self.height * 4) as usize];
        for (source, target) in scaled.pixels().zip(out.as_chunks_mut::<4>().0) {
            let [r, g, b, a] = source.0;
            let alpha = a as u32;
            target[0] = (b as u32 * alpha / 255) as u8;
            target[1] = (g as u32 * alpha / 255) as u8;
            target[2] = (r as u32 * alpha / 255) as u8;
            target[3] = a;
        }

        let frame: Rc<[u8]> = out.into();
        let mut cache = self.cache.borrow_mut();
        if cache.len() >= CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(key, Rc::clone(&frame));
        Ok(frame)
    }
}
