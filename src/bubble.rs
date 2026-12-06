use std::cell::RefCell;
use std::collections::HashMap;

use anyhow::Result;
use cosmic_text::{Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache};

use crate::bubble_lines::LINES;
use crate::species::PetKind;

pub struct BubbleImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct BubbleBank {
    pub images: Vec<BubbleImage>,
    pub kinds: Vec<BubbleKind>,
    pub max_width: u32,
    pub max_height: u32,
    pub font_scale: f32,
    last_pick: RefCell<HashMap<BubbleKind, usize>>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BubbleKind {
    Moonwalk,
    Poke,
    Flirty,
    Cheeky,
    Angry,
    Drag,
    Fall,
    Sleep,
    Dead,
    Night,
    Onboard,
    Idle,
    Pet,
    Play,
    Act,
    Form,
    Prank,
    EnvCpu,
    EnvBattery,
    EnvTired,
    Perch,
}

impl BubbleKind {
    pub fn duration_secs(self) -> f32 {
        match self {
            Self::Moonwalk | Self::Night | Self::Onboard => 4.0,
            Self::Poke | Self::Angry => 2.5,
            Self::Flirty | Self::Cheeky | Self::Dead | Self::Idle | Self::Pet => 3.0,
            Self::Drag | Self::Fall | Self::Play => 2.2,
            Self::Act | Self::Perch => 3.0,
            Self::Form | Self::EnvCpu | Self::EnvBattery | Self::EnvTired => 4.5,
            Self::Prank => 2.5,
            Self::Sleep => 3.0,
        }
    }
}

const SMILEY_SANS: &[u8] = include_bytes!("../assets/fonts/SmileySans-Oblique.ttf");

const PAD: f32 = 16.0;
const TAIL: u32 = 12;
const RADIUS: u32 = 16;
const MARGIN_X: u32 = 8;
const MARGIN_TOP: u32 = 10;

impl BubbleBank {
    pub fn render(pet: PetKind, font_scale: f32) -> Result<Self> {
        let font_scale = font_scale.clamp(0.5, 2.5);
        let mut font_system = FontSystem::new();
        font_system.db_mut().load_font_data(SMILEY_SANS.to_vec());
        let family = font_system
            .db_mut()
            .faces()
            .find_map(|face| {
                face.families
                    .iter()
                    .find(|(name, _)| name.contains("Smiley"))
                    .map(|(name, _)| name.clone())
            })
            .unwrap_or_else(|| "Microsoft YaHei".to_string());
        crate::logging::info(&format!("bubble font: {family}"));

        let lines: Vec<_> = LINES
            .iter()
            .filter(|(line_pet, _, _)| *line_pet == pet)
            .collect();
        let mut cache = SwashCache::new();
        let mut images = Vec::with_capacity(lines.len());
        let mut kinds = Vec::with_capacity(lines.len());
        let mut max_width = 0;
        let mut max_height = 0;

        for (_, kind, text) in lines {
            let image = render_one(
                &mut font_system,
                &mut cache,
                *kind,
                text,
                &family,
                32.0 * font_scale,
                420.0 * font_scale,
            )?;
            max_width = max_width.max(image.width);
            max_height = max_height.max(image.height);
            images.push(image);
            kinds.push(*kind);
        }

        Ok(Self {
            images,
            kinds,
            max_width,
            max_height,
            font_scale,
            last_pick: RefCell::new(HashMap::new()),
        })
    }

    /// Pick a random line of the requested kind, avoiding an immediate repeat
    /// when the kind has more than one line.
    pub fn random_for(&self, kind: BubbleKind) -> Option<usize> {
        let mut last_pick = self.last_pick.borrow_mut();
        let previous = last_pick.get(&kind).copied();
        let index = pick_index(&self.kinds, kind, previous, |len| fastrand::usize(..len))?;
        last_pick.insert(kind, index);
        Some(index)
    }
}

fn pick_index(
    kinds: &[BubbleKind],
    kind: BubbleKind,
    previous: Option<usize>,
    mut random: impl FnMut(usize) -> usize,
) -> Option<usize> {
    let candidates: Vec<usize> = kinds
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| (*candidate == kind).then_some(index))
        .collect();
    if candidates.is_empty() {
        return None;
    }

    let filtered: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|index| Some(*index) != previous)
        .collect();
    let pool = if filtered.is_empty() {
        &candidates
    } else {
        &filtered
    };
    Some(pool[random(pool.len()).min(pool.len() - 1)])
}

#[allow(clippy::too_many_arguments)]
fn render_one(
    font_system: &mut FontSystem,
    cache: &mut SwashCache,
    kind: BubbleKind,
    text: &str,
    family: &str,
    font_size: f32,
    max_text_width: f32,
) -> Result<BubbleImage> {
    let line_height = (font_size * 1.25).ceil();
    let mut buffer = Buffer::new(font_system, Metrics::new(font_size, line_height));
    buffer.set_size(Some(max_text_width), None);
    buffer.set_text(
        text,
        &Attrs::new().family(Family::Name(family)),
        Shaping::Advanced,
        Some(Align::Left),
    );
    buffer.shape_until_scroll(font_system, false);

    let mut text_w = 0.0f32;
    let mut text_h = 0.0f32;
    for run in buffer.layout_runs() {
        text_w = text_w.max(run.line_w);
        text_h = text_h.max(run.line_top + run.line_height);
    }
    if text_w <= 0.0 {
        text_w = max_text_width;
    }

    let body_w = (text_w.ceil() + PAD * 2.0).max(140.0) as u32;
    let body_h = (text_h.ceil() + PAD * 2.0).max(48.0) as u32;
    let body_x = MARGIN_X;
    let body_y = MARGIN_TOP;
    let width = body_w + MARGIN_X * 2;
    let height = body_y + body_h + TAIL;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    let (paper, accent) = palette(kind);

    // Colored sticker shadow.
    fill_round_rect(
        &mut rgba,
        width,
        height,
        body_x + 3,
        body_y + 4,
        body_w,
        body_h,
        RADIUS,
        accent,
    );
    // Heavy comic border.
    fill_round_rect(
        &mut rgba,
        width,
        height,
        body_x,
        body_y,
        body_w,
        body_h,
        RADIUS,
        [26, 26, 26, 255],
    );
    // Paper.
    fill_round_rect(
        &mut rgba,
        width,
        height,
        body_x + 3,
        body_y + 3,
        body_w.saturating_sub(6),
        body_h.saturating_sub(6),
        RADIUS.saturating_sub(3),
        paper,
    );

    let cx = body_x as f32 + body_w as f32 * 0.5;
    let y0 = (body_y + body_h) as f32 - 3.0;
    if matches!(kind, BubbleKind::Cheeky | BubbleKind::Angry) {
        // Jagged lightning-ish tail.
        let outer = [
            (cx - 14.0, y0),
            (cx + 14.0, y0),
            (cx + 7.0, y0 + 5.0),
            (cx + 12.0, y0 + 5.0),
            (cx + 2.0, y0 + TAIL as f32),
            (cx - 3.0, y0 + 7.0),
            (cx - 10.0, y0 + 7.0),
        ];
        let inner = [
            (cx - 9.0, y0 + 2.0),
            (cx + 9.0, y0 + 2.0),
            (cx + 4.0, y0 + 7.0),
            (cx + 8.0, y0 + 7.0),
            (cx + 1.0, y0 + TAIL as f32 - 3.0),
            (cx - 2.0, y0 + 9.0),
            (cx - 5.0, y0 + 9.0),
        ];
        fill_polygon(&mut rgba, width, height, &outer, [26, 26, 26, 255]);
        fill_polygon(&mut rgba, width, height, &inner, paper);
    } else {
        fill_triangle(
            &mut rgba,
            width,
            height,
            (cx - 14.0, y0),
            (cx + 14.0, y0),
            (cx, (body_y + body_h + TAIL) as f32),
            [26, 26, 26, 255],
        );
        fill_triangle(
            &mut rgba,
            width,
            height,
            (cx - 10.0, y0),
            (cx + 10.0, y0),
            (cx, (body_y + body_h + TAIL - 3) as f32),
            paper,
        );
    }

    // A little sticker decoration in the top-right corner.
    let deco_x = body_x as f32 + body_w as f32 - 12.0;
    let deco_y = 6.0;
    if kind == BubbleKind::Flirty {
        draw_heart(&mut rgba, width, height, deco_x, deco_y, 6.0, accent);
    } else {
        draw_star4(&mut rgba, width, height, deco_x, deco_y, 5.5, accent);
    }
    if kind == BubbleKind::Sleep {
        draw_star4(
            &mut rgba,
            width,
            height,
            body_x as f32 + 10.0,
            body_y as f32 + body_h as f32 - 10.0,
            3.5,
            accent,
        );
    }

    // Text with a colored offset shadow.
    let base_x = (body_x as f32 + PAD) as i32;
    let base_y = (body_y as f32 + PAD) as i32;
    draw_text_pass(
        &mut buffer,
        font_system,
        cache,
        &mut rgba,
        width,
        height,
        base_x,
        base_y,
        2,
        2,
        Color::rgba(accent[0], accent[1], accent[2], 170),
    );
    draw_text_pass(
        &mut buffer,
        font_system,
        cache,
        &mut rgba,
        width,
        height,
        base_x,
        base_y,
        0,
        0,
        Color::rgb(28, 28, 28),
    );

    Ok(BubbleImage {
        width,
        height,
        rgba,
    })
}

fn palette(kind: BubbleKind) -> ([u8; 4], [u8; 4]) {
    match kind {
        BubbleKind::Moonwalk => ([255, 236, 140, 252], [255, 150, 50, 255]),
        BubbleKind::Poke => ([255, 250, 242, 252], [90, 170, 255, 255]),
        BubbleKind::Flirty => ([255, 214, 226, 252], [255, 90, 140, 255]),
        BubbleKind::Cheeky => ([235, 255, 150, 252], [255, 80, 140, 255]),
        BubbleKind::Angry => ([255, 185, 165, 252], [220, 30, 40, 255]),
        BubbleKind::Drag => ([205, 235, 255, 252], [40, 110, 255, 255]),
        BubbleKind::Fall => ([210, 245, 255, 252], [0, 150, 200, 255]),
        BubbleKind::Sleep => ([225, 215, 255, 252], [110, 90, 220, 255]),
        BubbleKind::Dead => ([232, 232, 226, 252], [120, 130, 150, 255]),
        BubbleKind::Night => ([225, 228, 255, 252], [90, 90, 210, 255]),
        BubbleKind::Onboard => ([255, 240, 180, 252], [255, 130, 50, 255]),
        BubbleKind::Idle => ([255, 250, 242, 252], [255, 160, 60, 255]),
        BubbleKind::Pet => ([255, 226, 236, 252], [230, 70, 120, 255]),
        BubbleKind::Play => ([220, 255, 230, 252], [40, 170, 110, 255]),
        BubbleKind::Act => ([230, 240, 255, 252], [80, 110, 230, 255]),
        BubbleKind::Form => ([245, 225, 255, 252], [150, 60, 200, 255]),
        BubbleKind::Prank => ([235, 255, 200, 252], [90, 170, 30, 255]),
        BubbleKind::EnvCpu => ([255, 230, 215, 252], [230, 100, 20, 255]),
        BubbleKind::EnvBattery => ([225, 255, 235, 252], [40, 160, 80, 255]),
        BubbleKind::EnvTired => ([225, 230, 255, 252], [90, 90, 200, 255]),
        BubbleKind::Perch => ([220, 245, 255, 252], [30, 130, 190, 255]),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text_pass(
    buffer: &mut Buffer,
    font_system: &mut FontSystem,
    cache: &mut SwashCache,
    rgba: &mut [u8],
    width: u32,
    height: u32,
    base_x: i32,
    base_y: i32,
    offset_x: i32,
    offset_y: i32,
    color: Color,
) {
    buffer.draw(font_system, cache, color, |x, y, w, h, color| {
        let (r, g, b, a) = color.as_rgba_tuple();
        for yy in 0..h {
            for xx in 0..w {
                let px = base_x + x + offset_x + xx as i32;
                let py = base_y + y + offset_y + yy as i32;
                blend_pixel(rgba, width, height, px, py, [r, g, b, a]);
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn fill_round_rect(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    x0: u32,
    y0: u32,
    w: u32,
    h: u32,
    radius: u32,
    color: [u8; 4],
) {
    if w == 0 || h == 0 {
        return;
    }
    let radius = radius.min(w / 2).min(h / 2);
    for y in 0..h {
        for x in 0..w {
            if !inside_round_rect(x, y, w, h, radius) {
                continue;
            }
            let px = x0 as i32 + x as i32;
            let py = y0 as i32 + y as i32;
            blend_pixel(rgba, width, height, px, py, color);
        }
    }
}

fn inside_round_rect(x: u32, y: u32, w: u32, h: u32, r: u32) -> bool {
    if x < r && y < r {
        let dx = r as f32 - (x as f32 + 0.5);
        let dy = r as f32 - (y as f32 + 0.5);
        dx * dx + dy * dy <= (r as f32) * (r as f32)
    } else if x >= w - r && y < r {
        let dx = (x as f32 + 0.5) - (w - r) as f32;
        let dy = r as f32 - (y as f32 + 0.5);
        dx * dx + dy * dy <= (r as f32) * (r as f32)
    } else if x < r && y >= h - r {
        let dx = r as f32 - (x as f32 + 0.5);
        let dy = (y as f32 + 0.5) - (h - r) as f32;
        dx * dx + dy * dy <= (r as f32) * (r as f32)
    } else if x >= w - r && y >= h - r {
        let dx = (x as f32 + 0.5) - (w - r) as f32;
        let dy = (y as f32 + 0.5) - (h - r) as f32;
        dx * dx + dy * dy <= (r as f32) * (r as f32)
    } else {
        true
    }
}

fn fill_triangle(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    color: [u8; 4],
) {
    fill_polygon(rgba, width, height, &[a, b, c], color);
}

fn fill_polygon(rgba: &mut [u8], width: u32, height: u32, points: &[(f32, f32)], color: [u8; 4]) {
    if points.len() < 3 {
        return;
    }
    let min_x = points
        .iter()
        .map(|p| p.0)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32;
    let max_x = points
        .iter()
        .map(|p| p.0)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32;
    let min_y = points
        .iter()
        .map(|p| p.1)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32;
    let max_y = points
        .iter()
        .map(|p| p.1)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            if point_in_polygon(p, points) {
                blend_pixel(rgba, width, height, x, y, color);
            }
        }
    }
}

fn point_in_polygon(p: (f32, f32), points: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let pi = points[i];
        let pj = points[j];
        if ((pi.1 > p.1) != (pj.1 > p.1))
            && (p.0 < (pj.0 - pi.0) * (p.1 - pi.1) / (pj.1 - pi.1) + pi.0)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn fill_circle(rgba: &mut [u8], width: u32, height: u32, cx: f32, cy: f32, r: f32, color: [u8; 4]) {
    let min_x = (cx - r).floor() as i32;
    let max_x = (cx + r).ceil() as i32;
    let min_y = (cy - r).floor() as i32;
    let max_y = (cy + r).ceil() as i32;
    let r2 = r * r;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            if dx * dx + dy * dy <= r2 {
                blend_pixel(rgba, width, height, x, y, color);
            }
        }
    }
}

fn draw_star4(rgba: &mut [u8], width: u32, height: u32, cx: f32, cy: f32, r: f32, color: [u8; 4]) {
    let inner = r * 0.28;
    let points = [
        (cx, cy - r),
        (cx + inner, cy - inner),
        (cx + r, cy),
        (cx + inner, cy + inner),
        (cx, cy + r),
        (cx - inner, cy + inner),
        (cx - r, cy),
        (cx - inner, cy - inner),
    ];
    fill_polygon(rgba, width, height, &points, color);
}

fn draw_heart(rgba: &mut [u8], width: u32, height: u32, cx: f32, cy: f32, r: f32, color: [u8; 4]) {
    let lobe = r * 0.62;
    fill_circle(
        rgba,
        width,
        height,
        cx - lobe * 0.55,
        cy - lobe * 0.1,
        lobe,
        color,
    );
    fill_circle(
        rgba,
        width,
        height,
        cx + lobe * 0.55,
        cy - lobe * 0.1,
        lobe,
        color,
    );
    fill_polygon(
        rgba,
        width,
        height,
        &[
            (cx - lobe * 1.1, cy),
            (cx + lobe * 1.1, cy),
            (cx, cy + r * 1.25),
        ],
        color,
    );
}

fn blend_pixel(rgba: &mut [u8], width: u32, height: u32, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return;
    }
    let index = ((y as u32 * width + x as u32) * 4) as usize;
    let sa = color[3] as f32 / 255.0;
    if sa <= 0.0 {
        return;
    }
    let da = rgba[index + 3] as f32 / 255.0;
    let oa = sa + da * (1.0 - sa);
    if oa <= 0.0 {
        return;
    }
    for channel in 0..3 {
        let src = color[channel] as f32;
        let dst = rgba[index + channel] as f32;
        rgba[index + channel] = ((src * sa + dst * da * (1.0 - sa)) / oa).round() as u8;
    }
    rgba[index + 3] = (oa * 255.0).round() as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_index_avoids_previous_line() {
        let kinds = [
            BubbleKind::Poke,
            BubbleKind::Poke,
            BubbleKind::Cheeky,
            BubbleKind::Poke,
        ];
        let picked = pick_index(&kinds, BubbleKind::Poke, Some(0), |_| 0).unwrap();
        assert_ne!(picked, 0);
        assert_eq!(kinds[picked], BubbleKind::Poke);
    }

    #[test]
    fn pick_index_handles_single_line_and_missing_kind() {
        let kinds = [BubbleKind::Sleep, BubbleKind::Sleep];
        assert_eq!(
            pick_index(&kinds, BubbleKind::Sleep, Some(0), |_| 0),
            Some(1)
        );
        assert_eq!(pick_index(&kinds, BubbleKind::Angry, None, |_| 0), None);
    }

    #[test]
    fn font_scale_changes_bubble_dimensions() {
        let small = BubbleBank::render(PetKind::GumBot, 1.0).unwrap();
        let large = BubbleBank::render(PetKind::GumBot, 1.25).unwrap();
        assert!(large.max_width > small.max_width);
        assert!(large.max_height > small.max_height);
        assert!(large.font_scale > small.font_scale);
    }

    #[test]
    fn symbol_lines_are_present_for_each_pet() {
        for pet in [
            PetKind::GumBot,
            PetKind::Mimic,
            PetKind::LastTick,
            PetKind::MintDango,
        ] {
            for (kind, symbol) in [
                (BubbleKind::Poke, "？"),
                (BubbleKind::Angry, "！"),
                (BubbleKind::Sleep, "Zzz"),
                (BubbleKind::Flirty, "♪"),
                (BubbleKind::Cheeky, "……"),
                (BubbleKind::Dead, "×_×"),
            ] {
                assert!(
                    crate::bubble_lines::LINES
                        .iter()
                        .any(|(line_pet, candidate, text)| {
                            *line_pet == pet && *candidate == kind && *text == symbol
                        }),
                    "missing symbol line {symbol:?} for {pet:?}/{kind:?}"
                );
            }
        }
    }
}
