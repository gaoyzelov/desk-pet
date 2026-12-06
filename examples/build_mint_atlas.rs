use image::{Rgba, RgbaImage};

const CELL: u32 = 144;
const COLS: u32 = 6;

struct RowSpec {
    source: u32,
    top: i32,
    width: u32,
    height: u32,
    centers: &'static [i32],
}

fn trim(tile: RgbaImage) -> Option<RgbaImage> {
    let (w, h) = tile.dimensions();
    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0;
    let mut max_y = 0;
    for y in 0..h {
        for x in 0..w {
            if tile.get_pixel(x, y)[3] > 128 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return None;
    }
    Some(
        image::imageops::crop_imm(&tile, min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
            .to_image(),
    )
}

fn place(tile: RgbaImage) -> RgbaImage {
    let (w, h) = tile.dimensions();
    let mut cell = RgbaImage::from_pixel(CELL, CELL, Rgba([0, 0, 0, 0]));
    let x = ((CELL - w) / 2) as i64;
    let y = (CELL as i64 - h as i64 - 4).max(0);
    for ty in 0..h {
        for tx in 0..w {
            let p = *tile.get_pixel(tx, ty);
            if p[3] < 128 {
                continue;
            }
            let dx = x + tx as i64;
            let dy = y + ty as i64;
            if dx >= 0 && dy >= 0 && dx < CELL as i64 && dy < CELL as i64 {
                cell.put_pixel(dx as u32, dy as u32, p);
            }
        }
    }
    cell
}

fn main() {
    let sheet1 = image::open("assets/pets/mintdango/source/source-sheet-1.png")
        .expect("sheet1")
        .to_rgba8();
    let sheet2 = image::open("assets/pets/mintdango/source/source-sheet-2.png")
        .expect("sheet2")
        .to_rgba8();
    let sources = [&sheet1, &sheet2];
    let rows = [
        RowSpec {
            source: 0,
            top: 30,
            width: 104,
            height: 130,
            centers: &[151, 256, 365, 475, 580],
        },
        RowSpec {
            source: 0,
            top: 165,
            width: 104,
            height: 130,
            centers: &[151, 266, 376, 482, 590],
        },
        RowSpec {
            source: 0,
            top: 0,
            width: 1,
            height: 1,
            centers: &[],
        },
        RowSpec {
            source: 0,
            top: 545,
            width: 120,
            height: 120,
            centers: &[164, 296, 442, 574],
        },
        RowSpec {
            source: 0,
            top: 415,
            width: 96,
            height: 130,
            centers: &[157, 270, 386, 496, 593],
        },
        RowSpec {
            source: 0,
            top: 0,
            width: 1,
            height: 1,
            centers: &[],
        },
        RowSpec {
            source: 0,
            top: 785,
            width: 104,
            height: 120,
            centers: &[151, 270],
        },
        RowSpec {
            source: 0,
            top: 665,
            width: 104,
            height: 130,
            centers: &[158, 274, 386, 494, 593],
        },
        RowSpec {
            source: 1,
            top: 220,
            width: 84,
            height: 135,
            centers: &[645, 740, 835, 930],
        },
        RowSpec {
            source: 0,
            top: 480,
            width: 84,
            height: 115,
            centers: &[947, 1048, 1137, 1232, 1334, 1435],
        },
        RowSpec {
            source: 0,
            top: 905,
            width: 108,
            height: 115,
            centers: &[155, 270, 388, 501],
        },
        RowSpec {
            source: 0,
            top: 30,
            width: 84,
            height: 130,
            centers: &[947, 1053, 1157, 1262, 1367, 1470],
        },
    ];
    let mut atlas =
        RgbaImage::from_pixel(CELL * COLS, CELL * rows.len() as u32, Rgba([0, 0, 0, 0]));
    for (row, spec) in rows.iter().enumerate() {
        for (col, center) in spec.centers.iter().enumerate() {
            if spec.width <= 1 {
                continue;
            }
            let src = sources[spec.source as usize];
            let x = center - spec.width as i32 / 2;
            let src_crop = image::imageops::crop_imm(
                src,
                x.max(0) as u32,
                spec.top.max(0) as u32,
                spec.width,
                spec.height,
            )
            .to_image();
            let Some(cropped) = trim(src_crop) else {
                continue;
            };
            let cell = place(cropped);
            image::imageops::overlay(
                &mut atlas,
                &cell,
                (col as u32 * CELL) as i64,
                (row as u32 * CELL) as i64,
            );
        }
    }
    for (src_row, dst_row) in [(1usize, 2usize), (4, 5)] {
        for col in 0..COLS {
            let tile =
                image::imageops::crop_imm(&atlas, col * CELL, src_row as u32 * CELL, CELL, CELL)
                    .to_image();
            let mirrored = image::imageops::flip_horizontal(&tile);
            image::imageops::overlay(
                &mut atlas,
                &mirrored,
                (col * CELL) as i64,
                (dst_row as u32 * CELL) as i64,
            );
        }
    }
    std::fs::create_dir_all("assets/pets/mintdango").unwrap();
    atlas.save("assets/pets/mintdango/sprites.png").unwrap();
    println!("wrote {}x{}", atlas.width(), atlas.height());
}
