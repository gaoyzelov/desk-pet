use anyhow::{Context, Result, bail};
use image::RgbaImage;

#[derive(Copy, Clone, Debug)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub struct PetSheet {
    pub rgba: RgbaImage,
    pub cell_width: u32,
    pub cell_height: u32,
    /// Bounding box of the visible sprite, local to every cell.
    pub crop: Rect,
}

/// Last tick's "64x64 FREE Pixel Cats animated NPC" (black variant).
/// 14 columns x 72 rows, 64x64 cells. Embedded so the shipped exe does not
/// need to redistribute the raw asset file next to it.
pub fn load_lasttick64() -> Result<PetSheet> {
    const SHEET: &[u8] = include_bytes!("../assets/pets/lasttick64/black.png");
    load_sheet(SHEET, "lasttick64/black", 14, 72, 64, 64)
}

fn load_sheet(
    bytes: &[u8],
    label: &str,
    columns: u32,
    rows: u32,
    cell_width: u32,
    cell_height: u32,
) -> Result<PetSheet> {
    let rgba = image::load_from_memory(bytes)
        .with_context(|| format!("decode {label}"))?
        .to_rgba8();
    let (width, height) = rgba.dimensions();

    if width != columns * cell_width || height != rows * cell_height {
        bail!(
            "unexpected spritesheet size {width}x{height}; expected {}x{} ({columns}x{rows} cells of {cell_width}x{cell_height})",
            columns * cell_width,
            rows * cell_height
        );
    }

    let crop = visible_bounds(
        rgba.as_raw(),
        width,
        height,
        columns,
        rows,
        cell_width,
        cell_height,
    );

    Ok(PetSheet {
        rgba,
        cell_width,
        cell_height,
        crop,
    })
}

fn visible_bounds(
    rgba: &[u8],
    sheet_width: u32,
    sheet_height: u32,
    columns: u32,
    rows: u32,
    cell_width: u32,
    cell_height: u32,
) -> Rect {
    let mut min_x = cell_width;
    let mut min_y = cell_height;
    let mut max_x = 0;
    let mut max_y = 0;

    for row in 0..rows {
        for column in 0..columns {
            for y in 0..cell_height {
                for x in 0..cell_width {
                    let sx = column * cell_width + x;
                    let sy = row * cell_height + y;
                    let index = ((sy * sheet_width + sx) * 4 + 3) as usize;
                    if rgba[index] > 8 {
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
            }
        }
    }

    if min_x > max_x || min_y > max_y {
        return Rect {
            x: 0,
            y: 0,
            width: cell_width.min(sheet_width),
            height: cell_height.min(sheet_height),
        };
    }

    Rect {
        x: min_x,
        y: min_y,
        width: max_x - min_x + 1,
        height: max_y - min_y + 1,
    }
}
