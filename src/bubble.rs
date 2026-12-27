use std::cell::RefCell;
use std::collections::HashMap;

use anyhow::Result;
use cosmic_text::{Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache};

use crate::bubble_lines::LINES;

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
    Walk,
    Poke,
    Guard,
    Flirty,
    Cheeky,
    Angry,
    Drag,
    Fall,
    Sleep,
    Dead,
    Night,
    Onboard,
    Update,
    Idle,
    Pet,
    Play,
    Act,
    Flatten,
    Prank,
    EnvCpu,
    EnvBattery,
    EnvTired,
    Perch,
}

impl BubbleKind {
    pub fn direct_touch(self) -> bool {
        matches!(
            self,
            Self::Pet | Self::Poke | Self::Guard | Self::Angry | Self::Dead
        )
    }

    fn duration_secs(self) -> f32 {
        match self {
            Self::Walk | Self::Night | Self::Onboard | Self::Update => 4.0,
            Self::Poke | Self::Guard | Self::Angry => 1.8,
            Self::Flirty | Self::Cheeky | Self::Dead | Self::Idle | Self::Pet => 3.0,
            Self::Drag | Self::Fall | Self::Play => 2.2,
            Self::Act | Self::Perch => 3.0,
            Self::Flatten | Self::EnvCpu | Self::EnvBattery | Self::EnvTired => 4.5,
            Self::Prank => 2.5,
            Self::Sleep => 3.0,
        }
    }
}

const SMILEY_SANS: &[u8] = include_bytes!("../assets/fonts/SmileySans-Oblique.ttf");

const TEXT_SIZE: f32 = 19.0;
const TEXT_LIMIT: f32 = 178.0;

impl BubbleBank {
    pub fn render(font_scale: f32) -> Result<Self> {
        let font_scale = font_scale.clamp(0.85, 2.5);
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

        let mut cache = SwashCache::new();
        let mut images = Vec::with_capacity(LINES.len());
        let mut kinds = Vec::with_capacity(LINES.len());
        let mut max_width = 0;
        let mut max_height = 0;

        for (kind, text) in LINES {
            let image = render_one(
                &mut font_system,
                &mut cache,
                *kind,
                text,
                &family,
                TEXT_SIZE * font_scale,
                TEXT_LIMIT * font_scale,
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

    /// One-symbol reactions need only a glance. Keep longer reminders legible.
    pub fn lifetime(&self, index: usize) -> f32 {
        let (kind, text) = LINES[index];
        if text.chars().count() == 1 {
            1.4
        } else {
            kind.duration_secs()
        }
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

fn render_one(
    font_system: &mut FontSystem,
    cache: &mut SwashCache,
    kind: BubbleKind,
    text: &str,
    family: &str,
    font_size: f32,
    max_text_width: f32,
) -> Result<BubbleImage> {
    let scale = font_size / TEXT_SIZE;
    // Let short phrases share a line. Keep the author's breaks on longer replies.
    let compact;
    let label = if text.contains('\n') && text.chars().count() <= 9 {
        compact = text.replace('\n', "");
        compact.as_str()
    } else {
        text
    };
    let mut buffer = Buffer::new(
        font_system,
        Metrics::new(font_size, (font_size * 1.18).ceil()),
    );
    buffer.set_size(Some(max_text_width), None);
    buffer.set_text(
        label,
        &Attrs::new().family(Family::Name(family)),
        Shaping::Advanced,
        Some(Align::Center),
    );
    buffer.shape_until_scroll(font_system, false);

    // Oblique faces and full-width punctuation have generous side bearings.
    // Fit and center the ink, including the overhang, instead of the layout box.
    let mut pixels = Vec::new();
    let mut left = i32::MAX;
    let mut top = i32::MAX;
    let mut right = i32::MIN;
    let mut bottom = i32::MIN;
    let (paper, rim) = palette(kind);
    buffer.draw(
        font_system,
        cache,
        Color::rgb(68, 42, 34),
        |x, y, w, h, color| {
            let (r, g, b, a) = color.as_rgba_tuple();
            if a == 0 {
                return;
            }
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + w as i32);
            bottom = bottom.max(y + h as i32);
            pixels.push((x, y, w, h, [r, g, b, a]));
        },
    );
    anyhow::ensure!(!pixels.is_empty(), "empty speech bubble: {text:?}");
    let ink_w = (right - left) as u32;
    let ink_h = (bottom - top) as u32;
    let horizontal = (11.0 * scale).ceil() as u32;
    let vertical = (7.0 * scale).ceil() as u32;
    let pad = 1;
    let tail = (6.0 * scale).ceil() as u32;
    let body_w = (ink_w + 2 * horizontal).max((34.0 * scale).ceil() as u32);
    let body_h = (ink_h + 2 * vertical).max((32.0 * scale).ceil() as u32);
    let width = body_w + 2 * pad;
    let height = body_h + tail + 2 * pad;
    let mut rgba = vec![0; (width * height * 4) as usize];
    draw_shell(&mut rgba, width, height, body_h, scale, paper, rim);

    let origin_x = (pad + (body_w - ink_w) / 2) as i32 - left;
    let origin_y = (pad + (body_h - ink_h) / 2) as i32 - top;
    for (x, y, w, h, color) in pixels {
        for yy in 0..h {
            for xx in 0..w {
                blend_pixel(
                    &mut rgba,
                    width,
                    height,
                    origin_x + x + xx as i32,
                    origin_y + y + yy as i32,
                    color,
                );
            }
        }
    }
    Ok(BubbleImage {
        width,
        height,
        rgba,
    })
}

fn palette(kind: BubbleKind) -> ([u8; 4], [u8; 4]) {
    let (paper, edge) = match kind {
        BubbleKind::Pet | BubbleKind::Flirty => ([255, 241, 238], [181, 106, 93]),
        BubbleKind::Guard | BubbleKind::Angry | BubbleKind::EnvCpu | BubbleKind::Fall => {
            ([255, 236, 217], [190, 101, 60])
        }
        BubbleKind::Sleep | BubbleKind::Night | BubbleKind::EnvTired => {
            ([243, 243, 255], [131, 122, 158])
        }
        BubbleKind::Play | BubbleKind::Prank | BubbleKind::Perch | BubbleKind::EnvBattery => {
            ([232, 250, 241], [82, 140, 126])
        }
        _ => ([255, 249, 236], [162, 112, 82]),
    };
    (
        [paper[0], paper[1], paper[2], 255],
        [edge[0], edge[1], edge[2], 255],
    )
}

/// Rasterize the soft corners and short tapered tail together so there is no
/// seam across the join. The UI thread only has to blit the cached result.
fn draw_shell(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    body_h: u32,
    scale: f32,
    paper: [u8; 4],
    rim: [u8; 4],
) {
    let half_w = width as f32 * 0.5 - 1.0;
    let half_h = body_h as f32 * 0.5;
    let radius = (12.0 * scale).min(half_h).min(half_w);
    let stroke = (1.1 * scale).max(1.0);
    let tail = (height - body_h - 2) as f32;
    let right_slope = 1.5f32;
    let left_slope = 0.6f32;
    let right_norm = right_slope.hypot(1.0).recip();
    let left_norm = left_slope.hypot(1.0).recip();
    for y in 0..height {
        let dy = y as f32 + 0.5 - (half_h + 1.0);
        let qy = dy.abs() - half_h + radius;
        let below = dy - half_h;
        for x in 0..width {
            let dx = x as f32 + 0.5 - (half_w + 1.0);
            let qx = dx.abs() - half_w + radius;
            let rect = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius;
            // Distances to the two slopes of the small, slightly bent tail.
            let point = ((dx + below * right_slope - tail) * right_norm)
                .max((-dx + left_slope * below - tail) * left_norm);
            let d = rect.min(point.max(-below - stroke * 2.0));
            if d >= 0.5 {
                continue;
            }
            let border = (d + stroke + 0.5).clamp(0.0, 1.0);
            let i = ((y * width + x) * 4) as usize;
            for c in 0..3 {
                rgba[i + c] =
                    (paper[c] as f32 + (rim[c] as f32 - paper[c] as f32) * border).round() as u8;
            }
            rgba[i + 3] = ((0.5 - d).min(1.0) * 255.0).round() as u8;
        }
    }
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
    fn short_reactions_fit_their_ink_and_all_phrases_fit_two_lines() {
        for scale in [0.85, 1.0, 1.5, 2.5] {
            let bank = BubbleBank::render(scale).unwrap();
            // At 100% the old layout reserved 156 x 94 even for a punctuation mark.
            assert!(bank.max_width as f32 <= 174.0 * scale);
            assert!(bank.max_height as f32 <= 72.0 * scale);
            for (index, ((kind, label), image)) in LINES.iter().zip(&bank.images).enumerate() {
                if label.chars().count() == 1 {
                    assert!(bank.lifetime(index) < kind.duration_secs());
                    assert!(image.width as f32 <= 46.0 * scale, "{label}");
                }
                let stride = image.width as usize * 4;
                let pixels = image.rgba.as_chunks::<4>().0;
                assert!(pixels.iter().any(|p| p[3] > 200 && p[0] < 100), "{label}");
                assert!(image.rgba[..stride].iter().all(|a| *a == 0));
                assert!(
                    image.rgba[image.rgba.len() - stride..]
                        .iter()
                        .all(|a| *a == 0)
                );
                for row in image.rgba.chunks_exact(stride) {
                    assert_eq!(row[3], 0);
                    assert_eq!(row[stride - 1], 0);
                }
            }
        }
    }

    #[test]
    fn font_scale_changes_bubble_dimensions() {
        let small = BubbleBank::render(1.0).unwrap();
        let large = BubbleBank::render(1.25).unwrap();
        assert!(large.max_width > small.max_width);
        assert!(large.max_height > small.max_height);
        assert!(large.font_scale > small.font_scale);
    }

    #[test]
    fn symbol_lines_are_present() {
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
                    .any(|(candidate, text)| { *candidate == kind && *text == symbol }),
                "missing symbol line {symbol:?} for {kind:?}"
            );
        }
    }
}
