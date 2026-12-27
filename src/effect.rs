/// A cheap, CPU-only sprite post-process used by random acts and forms.
/// Buffers are premultiplied BGRA with the same dimensions as the sprite.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SpriteEffect {
    /// Per-channel multipliers; `None` is identity.
    pub tint: Option<[u8; 3]>,
    /// Horizontal/vertical scale in percent; 100 is identity.
    pub squash_x: u8,
    pub squash_y: u8,
}

impl Default for SpriteEffect {
    fn default() -> Self {
        Self {
            tint: None,
            squash_x: 100,
            squash_y: 100,
        }
    }
}

impl SpriteEffect {
    pub fn is_identity(self) -> bool {
        self.tint.is_none() && self.squash_x == 100 && self.squash_y == 100
    }

    pub fn tinted(color: [u8; 3]) -> Self {
        Self {
            tint: Some(color),
            ..Self::default()
        }
    }

    pub fn squashed(x: u8, y: u8) -> Self {
        Self {
            squash_x: x,
            squash_y: y,
            ..Self::default()
        }
    }
}

pub fn apply_effect(source: &[u8], width: u32, height: u32, effect: SpriteEffect) -> Vec<u8> {
    let mut out = vec![0u8; source.len()];
    if width == 0 || height == 0 {
        return out;
    }

    let draw_w = (width * effect.squash_x as u32 / 100).clamp(1, width);
    let draw_h = (height * effect.squash_y as u32 / 100).clamp(1, height);
    let offset_x = (width - draw_w) / 2;
    let offset_y = height - draw_h;

    for y in 0..draw_h {
        let src_y = (y as u64 * height as u64 / draw_h as u64) as u32;
        for x in 0..draw_w {
            let src_x = (x as u64 * width as u64 / draw_w as u64) as u32;
            let src = ((src_y * width + src_x) * 4) as usize;
            let dst = (((offset_y + y) * width + offset_x + x) * 4) as usize;
            out[dst..dst + 4].copy_from_slice(&source[src..src + 4]);
        }
    }

    if let Some(tint) = effect.tint {
        for pixel in out.as_chunks_mut::<4>().0 {
            pixel[0] = (pixel[0] as u32 * tint[2] as u32 / 255) as u8;
            pixel[1] = (pixel[1] as u32 * tint[1] as u32 / 255) as u8;
            pixel[2] = (pixel[2] as u32 * tint[0] as u32 / 255) as u8;
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        // 2x1 BGRA: opaque red, fully transparent.
        vec![0, 0, 255, 255, 0, 0, 0, 0]
    }

    #[test]
    fn identity_keeps_alpha_and_size() {
        let source = sample();
        let out = apply_effect(&source, 2, 1, SpriteEffect::default());
        assert_eq!(out, source);
    }

    #[test]
    fn tint_preserves_alpha() {
        let source = sample();
        let out = apply_effect(&source, 2, 1, SpriteEffect::tinted([255, 128, 0]));
        assert_eq!(out[3], 255);
        assert_eq!(out[7], 0);
        assert_eq!(out.len(), source.len());
    }

    #[test]
    fn squash_keeps_buffer_size_and_bottom_anchor() {
        let source = vec![255u8; 4 * 4 * 4];
        let out = apply_effect(&source, 4, 4, SpriteEffect::squashed(100, 50));
        assert_eq!(out.len(), source.len());
        assert!(out[..32].iter().all(|byte| *byte == 0));
        assert!(out[32..].iter().any(|byte| *byte != 0));
    }
}
