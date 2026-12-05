#![allow(clippy::too_many_arguments)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ParticleKind {
    Heart,
    Star,
    Zzz,
    Anger,
    Sweat,
    Dust,
}

struct Particle {
    kind: ParticleKind,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    size: f32,
    color: [u8; 3],
}

pub struct Particles {
    list: Vec<Particle>,
    scale: f32,
}

impl Particles {
    pub fn new() -> Self {
        Self {
            list: Vec::new(),
            scale: 1.0,
        }
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale.clamp(0.5, 2.5);
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn spawn_burst(&mut self, kind: ParticleKind, x: f32, y: f32, count: u32) {
        let color = color_for(kind);
        for _ in 0..count {
            let (life, vx, vy, size) = match kind {
                ParticleKind::Heart => (
                    1.2 + fastrand::f32() * 0.8,
                    rand_range(-26.0, 26.0),
                    rand_range(-70.0, -35.0),
                    rand_range(5.0, 8.0),
                ),
                ParticleKind::Star => (
                    0.8 + fastrand::f32() * 0.6,
                    rand_range(-45.0, 45.0),
                    rand_range(-75.0, -30.0),
                    rand_range(4.0, 7.0),
                ),
                ParticleKind::Zzz => (
                    1.8 + fastrand::f32() * 0.8,
                    rand_range(10.0, 30.0),
                    rand_range(-32.0, -16.0),
                    rand_range(7.0, 10.0),
                ),
                ParticleKind::Anger => (
                    0.6 + fastrand::f32() * 0.4,
                    rand_range(-16.0, 16.0),
                    rand_range(-24.0, -4.0),
                    rand_range(5.0, 8.0),
                ),
                ParticleKind::Sweat => (
                    0.6 + fastrand::f32() * 0.5,
                    rand_range(-35.0, 35.0),
                    rand_range(20.0, 60.0),
                    rand_range(4.0, 6.5),
                ),
                ParticleKind::Dust => (
                    0.4 + fastrand::f32() * 0.4,
                    rand_range(-85.0, 85.0),
                    rand_range(-42.0, -12.0),
                    rand_range(3.0, 6.0),
                ),
            };

            let jitter_x = match kind {
                ParticleKind::Zzz => rand_range(12.0, 34.0),
                ParticleKind::Dust => rand_range(-10.0, 10.0),
                _ => rand_range(-26.0, 26.0),
            };
            let jitter_y = match kind {
                ParticleKind::Dust => rand_range(-4.0, 4.0),
                ParticleKind::Sweat => rand_range(-12.0, 12.0),
                _ => rand_range(-16.0, 16.0),
            };

            self.list.push(Particle {
                kind,
                x: x + jitter_x * self.scale,
                y: y + jitter_y * self.scale,
                vx: vx * self.scale,
                vy: vy * self.scale,
                life,
                max_life: life,
                size: size * self.scale,
                color,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for particle in &mut self.list {
            particle.life -= dt;
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
            match particle.kind {
                ParticleKind::Sweat => particle.vy += 210.0 * self.scale * dt,
                ParticleKind::Dust => {
                    particle.vy += 24.0 * self.scale * dt;
                    particle.vx *= 0.985;
                }
                _ => {}
            }
        }
        self.list.retain(|particle| particle.life > 0.0);
    }

    pub fn render(&self, canvas: &mut [u8], width: u32, height: u32) {
        for particle in &self.list {
            let t = (particle.life / particle.max_life).clamp(0.0, 1.0);
            let alpha = (t * 235.0) as u8;
            if alpha == 0 {
                continue;
            }
            match particle.kind {
                ParticleKind::Heart => {
                    fill_heart(
                        canvas,
                        width,
                        height,
                        particle.x,
                        particle.y,
                        particle.size,
                        particle.color,
                        alpha,
                    );
                }
                ParticleKind::Star => {
                    fill_star(
                        canvas,
                        width,
                        height,
                        particle.x,
                        particle.y,
                        particle.size,
                        particle.color,
                        alpha,
                    );
                }
                ParticleKind::Zzz => {
                    draw_z(
                        canvas,
                        width,
                        height,
                        particle.x,
                        particle.y,
                        particle.size,
                        particle.color,
                        alpha,
                    );
                }
                ParticleKind::Anger => {
                    draw_anger(
                        canvas,
                        width,
                        height,
                        particle.x,
                        particle.y,
                        particle.size,
                        particle.color,
                        alpha,
                    );
                }
                ParticleKind::Sweat => {
                    fill_sweat(
                        canvas,
                        width,
                        height,
                        particle.x,
                        particle.y,
                        particle.size,
                        particle.color,
                        alpha,
                    );
                }
                ParticleKind::Dust => {
                    fill_circle(
                        canvas,
                        width,
                        height,
                        particle.x,
                        particle.y,
                        particle.size,
                        particle.color,
                        alpha,
                    );
                }
            }
        }
    }
}

fn color_for(kind: ParticleKind) -> [u8; 3] {
    match kind {
        ParticleKind::Heart => [255, 90, 140],
        ParticleKind::Star => [255, 210, 60],
        ParticleKind::Zzz => [160, 140, 240],
        ParticleKind::Anger => [230, 40, 40],
        ParticleKind::Sweat => [80, 170, 255],
        ParticleKind::Dust => [170, 160, 150],
    }
}

fn rand_range(min: f32, max: f32) -> f32 {
    min + fastrand::f32() * (max - min)
}

fn blend(canvas: &mut [u8], width: u32, height: u32, x: i32, y: i32, color: [u8; 3], alpha: u8) {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return;
    }
    let a = alpha as u32;
    let inv = 255 - a;
    let index = ((y as u32 * width + x as u32) * 4) as usize;
    canvas[index] = ((color[2] as u32 * a + canvas[index] as u32 * inv) / 255) as u8;
    canvas[index + 1] = ((color[1] as u32 * a + canvas[index + 1] as u32 * inv) / 255) as u8;
    canvas[index + 2] = ((color[0] as u32 * a + canvas[index + 2] as u32 * inv) / 255) as u8;
    canvas[index + 3] = (a + canvas[index + 3] as u32 * inv / 255) as u8;
}

fn fill_circle(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    r: f32,
    color: [u8; 3],
    alpha: u8,
) {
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
                blend(canvas, width, height, x, y, color, alpha);
            }
        }
    }
}

fn fill_polygon(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    points: &[(f32, f32)],
    color: [u8; 3],
    alpha: u8,
) {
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
                blend(canvas, width, height, x, y, color, alpha);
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

fn fill_heart(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    size: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let r = size * 0.58;
    fill_circle(
        canvas,
        width,
        height,
        cx - r * 0.55,
        cy - r * 0.15,
        r,
        color,
        alpha,
    );
    fill_circle(
        canvas,
        width,
        height,
        cx + r * 0.55,
        cy - r * 0.15,
        r,
        color,
        alpha,
    );
    fill_polygon(
        canvas,
        width,
        height,
        &[
            (cx - r * 1.05, cy),
            (cx + r * 1.05, cy),
            (cx, cy + size * 1.2),
        ],
        color,
        alpha,
    );
}

fn fill_star(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    size: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let inner = size * 0.28;
    let points = [
        (cx, cy - size),
        (cx + inner, cy - inner),
        (cx + size, cy),
        (cx + inner, cy + inner),
        (cx, cy + size),
        (cx - inner, cy + inner),
        (cx - size, cy),
        (cx - inner, cy - inner),
    ];
    fill_polygon(canvas, width, height, &points, color, alpha);
}

fn fill_sweat(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    size: f32,
    color: [u8; 3],
    alpha: u8,
) {
    fill_circle(
        canvas,
        width,
        height,
        cx,
        cy + size * 0.35,
        size * 0.62,
        color,
        alpha,
    );
    fill_polygon(
        canvas,
        width,
        height,
        &[
            (cx - size * 0.55, cy + size * 0.2),
            (cx + size * 0.55, cy + size * 0.2),
            (cx, cy - size * 0.9),
        ],
        color,
        alpha,
    );
}

fn draw_line(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    a: (f32, f32),
    b: (f32, f32),
    thickness: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let min_x = a.0.min(b.0).floor() as i32 - 1;
    let max_x = a.0.max(b.0).ceil() as i32 + 1;
    let min_y = a.1.min(b.1).floor() as i32 - 1;
    let max_y = a.1.max(b.1).ceil() as i32 + 1;
    let half = (thickness * 0.5).max(0.5);
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len2 = (dx * dx + dy * dy).max(1e-4);

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5 - a.0;
            let py = y as f32 + 0.5 - a.1;
            let t = ((px * dx + py * dy) / len2).clamp(0.0, 1.0);
            let ex = px - dx * t;
            let ey = py - dy * t;
            if ex * ex + ey * ey <= half * half {
                blend(canvas, width, height, x, y, color, alpha);
            }
        }
    }
}

fn draw_z(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    size: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let s = size * 0.7;
    let thickness = (size * 0.22).max(1.4);
    draw_line(
        canvas,
        width,
        height,
        (cx - s, cy - s),
        (cx + s, cy - s),
        thickness,
        color,
        alpha,
    );
    draw_line(
        canvas,
        width,
        height,
        (cx + s, cy - s),
        (cx - s, cy + s),
        thickness,
        color,
        alpha,
    );
    draw_line(
        canvas,
        width,
        height,
        (cx - s, cy + s),
        (cx + s, cy + s),
        thickness,
        color,
        alpha,
    );
}

fn draw_anger(
    canvas: &mut [u8],
    width: u32,
    height: u32,
    cx: f32,
    cy: f32,
    size: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let inner = size * 0.35;
    let outer = size;
    let thickness = (size * 0.28).max(1.5);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        draw_line(
            canvas,
            width,
            height,
            (cx + sx * inner, cy + sy * inner),
            (cx + sx * outer, cy + sy * outer),
            thickness,
            color,
            alpha,
        );
    }
}
