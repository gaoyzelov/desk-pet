use anyhow::{Context, Result, bail};
use image::RgbaImage;

use crate::clips;

#[derive(Copy, Clone, Debug)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub struct PetSheet {
    rgba: RgbaImage,
    /// Shared within each animation, so head bobbing cannot shake the text.
    pub top_inset: [u32; clips::ALL.len()],
    /// Common bounds keep the sprite anchored as the pose changes.
    pub crop: Rect,
}

impl PetSheet {
    pub fn frame(&self, column: u32, row: u32) -> Result<RgbaImage> {
        if column >= clips::COLUMNS || row >= clips::ALL.len() as u32 {
            bail!("sprite frame {column},{row} outside the atlas");
        }
        Ok(image::imageops::crop_imm(
            &self.rgba,
            self.crop.x + column * clips::CELL,
            self.crop.y + row * clips::CELL,
            self.crop.width,
            self.crop.height,
        )
        .to_image())
    }
}

pub fn load_pet() -> Result<PetSheet> {
    let rgba = image::load_from_memory(include_bytes!("../assets/sprites.png"))
        .context("decode assets/sprites.png")?
        .into_rgba8();
    let rows = clips::ALL.len() as u32;
    let expected = (clips::COLUMNS * clips::CELL, rows * clips::CELL);
    if rgba.dimensions() != expected {
        bail!(
            "sprite sheet has size {:?}, expected {expected:?}",
            rgba.dimensions()
        );
    }
    for clip in clips::ALL {
        if clip.row >= rows || clip.frames == 0 || clip.frames > clips::COLUMNS {
            bail!("invalid sprite clip {clip:?}");
        }
    }
    let (crop, top_inset) = visible_bounds(&rgba).context("sprite sheet is fully transparent")?;
    Ok(PetSheet {
        rgba,
        crop,
        top_inset,
    })
}

fn visible_bounds(rgba: &RgbaImage) -> Option<(Rect, [u32; clips::ALL.len()])> {
    let mut tops = [clips::CELL; clips::ALL.len()];
    let (mut min_x, mut min_y) = (clips::CELL, clips::CELL);
    let (mut max_x, mut max_y) = (0, 0);
    for (x, y, pixel) in rgba.enumerate_pixels() {
        if pixel[3] <= 8 {
            continue;
        }
        let x = x % clips::CELL;
        let row = (y / clips::CELL) as usize;
        let y = y % clips::CELL;
        tops[row] = tops[row].min(y);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if min_x > max_x || min_y > max_y {
        return None;
    }
    let crop = Rect {
        x: min_x,
        y: min_y,
        width: max_x - min_x + 1,
        height: max_y - min_y + 1,
    };
    Some((crop, tops.map(|y| y - min_y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_atlas_has_no_crop() {
        assert!(visible_bounds(&RgbaImage::new(8, 8)).is_none());
    }

    #[test]
    fn every_animation_has_a_unique_row_and_visible_frames() {
        let sheet = load_pet().unwrap();
        assert!(sheet.frame(clips::COLUMNS, 0).is_err());
        let mut renderer = crate::render::CpuRenderer::new(64, 64, sheet).unwrap();
        let mut rows = std::collections::HashSet::new();
        for clip in clips::ALL {
            assert!(rows.insert(clip.row), "duplicate row {}", clip.row);
            for frame in 0..clip.frames {
                let pixels = renderer.render_frame(frame, clip.row).unwrap();
                let visible = pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[3] > 128)
                    .count();
                assert!(visible > 512, "empty or partial frame {clip:?}/{frame}");
            }
        }
    }

    #[test]
    fn resizing_reuses_the_atlas_and_invalidates_scaled_frames() {
        let mut renderer = crate::render::CpuRenderer::new(64, 64, load_pet().unwrap()).unwrap();
        let idle = renderer.render_frame(0, clips::IDLE.row).unwrap();
        renderer.resize(64, 64);
        let cached = renderer.render_frame(0, clips::IDLE.row).unwrap();
        assert!(std::rc::Rc::ptr_eq(&idle, &cached));
        renderer.resize(96, 96);
        let resized = renderer.render_frame(0, clips::IDLE.row).unwrap();
        assert_eq!(resized.len(), 96 * 96 * 4);
        assert_eq!(idle.len(), 64 * 64 * 4);
    }
}
