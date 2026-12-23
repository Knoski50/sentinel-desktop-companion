//! Transient particle pass over the existing premultiplied BGRA emblem.
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
pub const NAMES: [&str; 5] = ["Automatic", "Winter", "Spring", "Summer", "Autumn"];
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub season: usize,
    pub south: bool,
    pub intensity: u8,
    pub seconds: u8,
    pub muted: Vec<String>,
    #[serde(skip)]
    pub preview: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            season: 0,
            south: false,
            intensity: 50,
            seconds: 5,
            muted: vec![],
            preview: false,
        }
    }
}
impl Settings {
    pub fn resolve(&self, month: u32) -> usize {
        if (1..=4).contains(&self.season) {
            return self.season;
        }
        1 + ((month as usize % 12) / 3 + if self.south { 2 } else { 0 }) % 4
    }
    pub fn allows(&self, key: &str) -> bool {
        self.enabled && !self.muted.iter().any(|s| s == key)
    }
    pub fn count(&self) -> usize {
        8 + self.intensity.min(100) as usize * 16 / 100
    }
}
// Each style supplies two small alpha tiles, a palette and motion parameters.
const N: usize = 24;
type Tile = [u8; N * N];
struct Style {
    tiles: [Tile; 2],
    colors: [u32; 2],
    drift: f32,
    spin: f32,
    rise: bool,
}
impl Style {
    fn new(kind: usize) -> Self {
        let (colors, drift, spin) = match kind {
            1 => ([0xc8eeff, 0xf4fcff], 0.55, 0.8),
            2 => ([0xff8fb5, 0xffc7d9], 1.15, 2.3),
            3 => ([0xffb136, 0xffec94], 0.45, 0.4),
            _ => ([0xff752c, 0xffbd43], 1.0, 2.7),
        };
        let mut tiles = [[0; N * N]; 2];
        for (i, tile) in tiles.iter_mut().enumerate() {
            for (j, a) in tile.iter_mut().enumerate() {
                let x = (j % N) as f32 / 12. - 0.95833;
                let y = (j / N) as f32 / 12. - 0.95833;
                let r = x.hypot(y);
                let star = (1. - (x * y).abs() * 12. - r).max(0.);
                let opacity = match (kind, i) {
                    (1, 0) => {
                        let theta = y.atan2(x) * 3.;
                        let arm = theta.sin().abs() * r;
                        ((0.245 - arm).min(0.89 - r) * 12.).max((0.25 - r) * 6.)
                    }
                    (1, _) | (3, 1) => star.sqrt(),
                    (3, _) => (-5. * r * r).exp(),
                    (2, _) => {
                        let tip = (0.16 - x.abs()).max(0.) * y.max(0.) * 3.;
                        (1. - ((x + 0.12 * y * y) / (0.54 + 0.17 * y)).powi(2)
                            - (y / 0.88).powi(2)
                            - tip)
                            * 4.
                    }
                    _ => {
                        let u = x + 0.09 * y * y;
                        let edge = (0.9 - y.abs()) * (0.68 + 0.1 * (14. * y).cos());
                        ((edge - u.abs()) * 10.).min(if u.abs() < 0.05 { 0.55 } else { 1. })
                    }
                };
                *a = (255. * opacity.clamp(0., 1.)) as u8;
            }
        }
        Self {
            tiles,
            colors,
            drift,
            spin,
            rise: kind == 3,
        }
    }
}
struct Particle {
    x: f32,
    phase: f32,
    speed: f32,
    size: f32,
    opacity: f32,
    spin: f32,
}
pub struct Burst {
    start: u64,
    duration: f32,
    style: Style,
    items: Vec<Particle>,
    undo: Vec<(u32, [u8; 4])>,
}
impl Burst {
    pub fn new(s: &Settings, month: u32, ms: u64) -> Self {
        let mut seed = ms as u32 | 1;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f32 / u32::MAX as f32
        };
        let n = s.count();
        let items = (0..n)
            .map(|i| Particle {
                x: (i as f32 + rnd()) / n as f32,
                phase: rnd(),
                speed: 0.13 + rnd() * 0.19,
                size: 0.54 + rnd() * 0.46,
                opacity: 0.5 + rnd() * 0.42,
                spin: rnd() * 2. - 1.,
            })
            .collect();
        Self {
            start: ms,
            duration: s.seconds.clamp(1, 15) as f32,
            style: Style::new(s.resolve(month)),
            items,
            undo: Vec::with_capacity(n * 128),
        }
    }
    pub fn expired(&self, ms: u64) -> bool {
        ms.saturating_sub(self.start) >= self.duration as u64 * 1000
    }
    pub fn draw(&mut self, ms: u64, w: i32, h: i32, pixels: &mut [u8]) {
        debug_assert!(self.undo.is_empty());
        let time = ms.saturating_sub(self.start) as f32 * 0.001;
        let fade = |x: f32| {
            let t = x.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let opacity = fade(time / 0.45) * fade((self.duration - time) / 0.85);
        let s = &self.style;
        for (i, p) in self.items.iter().enumerate() {
            let phase = p.phase * TAU;
            let t = (p.phase + time * p.speed).fract();
            let cx = w as f32 * (0.07 + p.x * 0.86)
                + s.drift * (phase + time * (1.4 + p.spin)).sin() * 9.;
            let cy = h as f32 * if s.rise { 1. - t } else { t };
            let radius = (w as f32 * 0.041).clamp(5., 10.) * p.size;
            let (sn, cs) = (phase + time * p.spin * s.spin).sin_cos();
            let alpha = opacity
                * p.opacity
                * fade(t * 9.)
                * fade((1. - t) * 9.)
                * (0.83 + 0.17 * (phase + time * 4.).sin());
            let tile = if i % 3 == 0 { 1 } else { 0 };
            let color = s.colors[tile].to_le_bytes();
            for y in ((cy - radius) as i32).max(0)..((cy + radius).ceil() as i32).min(h) {
                for x in ((cx - radius) as i32).max(0)..((cx + radius).ceil() as i32).min(w) {
                    let dx = (x as f32 + 0.5 - cx) * 12. / radius;
                    let dy = (y as f32 + 0.5 - cy) * 12. / radius;
                    let u = dx * cs + dy * sn + 11.5;
                    let v = dy * cs - dx * sn + 11.5;
                    if !(0.0..23.).contains(&u) || !(0.0..23.).contains(&v) {
                        continue;
                    }
                    let j = v as usize * N + u as usize;
                    let mask = &s.tiles[tile];
                    let lerp = |a: u8, b: u8, f: f32| a as f32 + (b as f32 - a as f32) * f;
                    let a = lerp(mask[j], mask[j + 1], u.fract());
                    let b = lerp(mask[j + N], mask[j + N + 1], u.fract());
                    let pos = ((y * w + x) * 4) as usize;
                    let px = &mut pixels[pos..pos + 4];
                    let coverage =
                        ((a + (b - a) * v.fract()) * alpha * (1. - px[3] as f32 / 360.)) as u32;
                    if coverage == 0 {
                        continue;
                    }
                    self.undo.push((pos as u32, [px[0], px[1], px[2], px[3]]));
                    for k in 0..4 {
                        let src = if k == 3 { 255 } else { color[k] as u32 };
                        px[k] =
                            ((src * coverage + px[k] as u32 * (255 - coverage) + 127) / 255) as u8
                    }
                }
            }
        }
    }
    // Reverse order also restores overlapping particles without copying the whole surface.
    pub fn restore(&mut self, pixels: &mut [u8]) {
        for (pos, rgba) in self.undo.drain(..).rev() {
            pixels[pos as usize..pos as usize + 4].copy_from_slice(&rgba)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        let mut s = Settings::default();
        for m in 1..=12 {
            assert_eq!(
                s.resolve(m),
                [1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 1][m as usize - 1]
            )
        }
        s.south = true;
        assert_eq!(s.resolve(12), 3);
        s.season = 2;
        assert_eq!(s.resolve(6), 2);
        assert!(!s.allows("plug"));
        s.enabled = true;
        s.muted.push("plug".into());
        assert!(!s.allows("plug"));
        assert!(s.allows("online"))
    }
    #[test]
    fn restore() {
        for season in 1..=4 {
            let s = Settings {
                season,
                intensity: 100,
                ..Default::default()
            };
            let mut burst = Burst::new(&s, 1, 111);
            assert_eq!(burst.items.len(), 24);
            let mut px = vec![0; 185 * 92 * 4];
            burst.draw(111, 185, 92, &mut px);
            assert!(burst.undo.is_empty());
            burst.draw(1111, 185, 92, &mut px);
            assert!(!burst.undo.is_empty());
            assert!(px
                .chunks_exact(4)
                .all(|p| p[..3].iter().all(|c| *c <= p[3])));
            burst.restore(&mut px);
            assert!(px.iter().all(|v| *v == 0));
            assert!(burst.expired(5111));
        }
    }
}
