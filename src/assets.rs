use anyhow::{Context, Result, bail};
use image::RgbaImage;

use crate::species::PetKind;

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

/// Load one of the built-in CC0 pets. The sheets are generated from the
/// original source files by `tools/prepare_assets.ps1` so the executable can
/// embed only a compact, uniform grid.
pub fn load_pet(kind: PetKind) -> Result<PetSheet> {
    match kind {
        PetKind::GumBot => {
            const SHEET: &[u8] = include_bytes!("../assets/pets/gumbot/sprites.png");
            load_sheet(SHEET, "gumbot/sprites", 6, 6, 32, 32)
        }
        PetKind::Mimic => {
            const SHEET: &[u8] = include_bytes!("../assets/pets/mimic/sprites.png");
            let mut sheet = load_sheet(SHEET, "mimic/sprites", 14, 14, 146, 146)?;
            // The attack tongue reaches the edge of the source frame; use a
            // tighter viewport so the mimic body stays readable on the desktop.
            sheet.crop = Rect {
                x: 24,
                y: 34,
                width: 96,
                height: 64,
            };
            Ok(sheet)
        }
        PetKind::LastTick => {
            const SHEET: &[u8] = include_bytes!("../assets/pets/lasttick64/black.png");
            load_sheet(SHEET, "lasttick64/black", 14, 72, 64, 64)
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_sheets_load_with_body_sized_crops() {
        for kind in [PetKind::GumBot, PetKind::Mimic, PetKind::LastTick] {
            let sheet = load_pet(kind).unwrap();
            eprintln!("{kind:?}: crop={:?}", sheet.crop);
            assert!(sheet.crop.width > 0);
            assert!(sheet.crop.height > 0);
        }
    }
}
