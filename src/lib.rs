pub mod dialogue;
pub const PROFILES: [&str; 4] = ["Full Awareness", "Balanced", "Eco", "Silent"];
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub profile: u8,
    pub shortcut: u8,
    pub manual_updates: bool,
    pub awareness: dialogue::Options,
    pub pos: Option<(i32, i32)>,
    pub width: i32,
    pub brightness: i32,
    pub glow: i32,
    pub speed: i32,
    pub animate: bool,
    pub top: bool,
    pub pass: bool,
    pub fullscreen: u8,
    pub startup: bool,
    pub visible: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            profile: 0,
            shortcut: 0,
            manual_updates: false,
            awareness: Default::default(),
            pos: None,
            width: 120,
            brightness: 100,
            glow: 85,
            speed: 100,
            animate: true,
            top: true,
            pass: false,
            fullscreen: 0,
            startup: false,
            visible: true,
        }
    }
}
impl Config {
    pub fn clamp(&mut self) {
        self.profile = self.profile.min(3);
        self.shortcut = self.shortcut.min(26);
        if let Some(v) = self.awareness.0.remove("Quiet seconds") {
            self.awareness
                .0
                .entry("Repeat cooldown".into())
                .or_insert(v);
        }
        self.width = self.width.clamp(50, 300);
        self.brightness = self.brightness.clamp(10, 100);
        self.glow = self.glow.clamp(0, 100);
        self.speed = self.speed.clamp(25, 200);
        self.fullscreen = self.fullscreen.min(2);
        self.pos = self
            .pos
            .filter(|(x, y)| x.unsigned_abs() < 1000000 && y.unsigned_abs() < 1000000)
    }
}
#[derive(Default, Copy, Clone, PartialEq)]
pub struct Mode {
    pub profile: u8,
    pub high: bool,
    pub full: bool,
    pub hidden: bool,
    pub interval: u32,
}
impl Mode {
    pub fn update(&mut self, c: &Config, ram: u32, full: bool) {
        self.profile = c.profile;
        self.high = ram >= 80 || self.high && ram >= 75;
        self.full = full;
        self.hidden = !c.visible || full && c.fullscreen == 2;
        self.interval = if c.profile == 3
            || self.hidden
            || !c.animate
            || c.glow == 0
            || full && c.fullscreen == 1
        {
            0
        } else if c.profile == 2 {
            167
        } else if c.profile == 1 || self.high || full {
            84
        } else {
            42
        };
    }
}
pub struct Emblem {
    pub w: i32,
    pub h: i32,
    coverage: Vec<(u32, u16, u8, u8)>,
    sweep: Vec<u8>,
    last: Option<(u32, i32, i32)>,
}
impl Emblem {
    pub fn new(width: i32) -> Self {
        let mask = include_bytes!(concat!(env!("OUT_DIR"), "/mask"));
        let w = width * 591 / 382;
        let h = w / 2;
        let mut coverage = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let (mut a, mut b, mut n) = (0, 0, 0);
                for j in y * 295 / h..(y + 1) * 295 / h {
                    for i in x * 591 / w..(x + 1) * 591 / w {
                        let at = ((j * 591 + i) * 2) as usize;
                        a += mask[at] as u32;
                        b += mask[at + 1] as u32;
                        n += 1;
                    }
                }
                if a >= n || b >= n {
                    coverage.push((
                        ((y * w + x) * 4) as u32,
                        (x + y / 3) as u16,
                        (a / n) as u8,
                        (b / n) as u8,
                    ))
                }
            }
        }
        Self {
            w,
            h,
            coverage,
            sweep: vec![0; (w + h) as usize],
            last: None,
        }
    }
    // The caller retains the last BGRA surface until a visual parameter changes.
    pub fn paint(&mut self, c: &Config, mode: Mode, ms: u64, dst: &mut [u8]) -> bool {
        let phase = if mode.interval == 0 {
            0.5
        } else {
            (ms % 7200000) as f64 * c.speed as f64 / 600000.
        };
        let pulse = (1. - (phase * std::f64::consts::TAU).cos()) * 0.5;
        let strength = (c.glow as f64 * (0.33 + 0.67 * pulse) * 2.55).round() as u32;
        let t = phase % 3.;
        let center = if c.glow > 0 && mode.profile == 0 && !mode.full && !mode.high && t > 2.68 {
            ((t - 2.68) * 4.2 * self.w as f64) as i32
        } else {
            -1000
        };
        let key = (strength, center, c.brightness);
        if self.last == Some(key) {
            return false;
        }
        let refresh = self.last.is_none_or(|k| k.2 != c.brightness);
        if self.last.is_none() {
            dst.fill(0)
        }
        self.last = Some(key);
        for (i, k) in self.sweep.iter_mut().enumerate() {
            let v = (1. - (i as i32 - center).abs() as f32 / (self.w as f32 * 0.085)).max(0.);
            *k = (v * v * 60.) as u8;
        }
        let mut color = [[0u32; 2]; 256];
        for (v, pair) in color.iter_mut().enumerate() {
            let red = v as u32 * strength * c.brightness as u32 / 25500;
            *pair = [red, red * 6 / 255];
        }
        for &(at, i, core, halo) in &self.coverage {
            if !refresh && halo == 0 {
                continue;
            }
            let px = &mut dst[at as usize..at as usize + 4];
            let white = core as u32 * c.brightness as u32 / 100;
            let sweep = self.sweep[i as usize] as u32;
            let [red, tint] = if sweep == 0 {
                color[halo as usize]
            } else {
                let red = halo as u32 * (strength + sweep).min(255) * c.brightness as u32 / 25500;
                [red, red * (6 + sweep) / 255]
            };
            let a = (white + red).min(255) as u8;
            px.copy_from_slice(&[(white + tint) as u8, (white + tint / 2) as u8, a, a]);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modes() {
        let mut c = Config::default();
        let mut m = Mode::default();
        for (ram, i) in [(79, 42), (80, 84), (75, 84), (74, 42)] {
            m.update(&c, ram, false);
            assert_eq!(m.interval, i)
        }
        for v in 0..3 {
            c.fullscreen = v;
            m.update(&c, 60, true);
            assert_eq!(m.interval, [84, 0, 0][v as usize]);
            assert_eq!(m.hidden, v == 2)
        }
    }
    #[test]
    fn pixels() {
        for w in [50, 120, 300] {
            let mut e = Emblem::new(w);
            let mut dst = vec![0; (e.w * e.h * 4) as usize];
            let c = Config::default();
            let mut m = Mode::default();
            m.update(&c, 0, false);
            assert!(e.paint(&c, m, 0, &mut dst));
            let base = dst.clone();
            assert!(!e.paint(&c, m, 0, &mut dst));
            e.paint(&c, m, 3000, &mut dst);
            assert_ne!(base, dst);
            assert_eq!(dst[3], 0);
            assert!(dst.chunks_exact(4).any(|p| p[0] > 245));
            e.paint(&c, m, 6000, &mut dst);
            assert_eq!(dst, base)
        }
    }
}
pub fn newer(tag: &str) -> bool {
    tag.strip_prefix('v')
        .and_then(|s| semver::Version::parse(s).ok())
        .is_some_and(|v| {
            v.pre.is_empty()
                && v.cmp_precedence(&semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap())
                    .is_gt()
        })
}
#[test]
fn profiles_and_migration() {
    let mut c: Config = serde_json::from_str(r#"{"awareness":{"Quiet seconds":25}}"#).unwrap();
    c.clamp();
    assert_eq!(c.awareness.get("Repeat cooldown"), 25);
    let mut m = Mode::default();
    for (p, t) in [(0, 42), (1, 84), (2, 167), (3, 0), (0, 42)] {
        c.profile = p;
        m.update(&c, 20, false);
        assert_eq!(m.interval, t);
        m.update(&c, 90, true);
        assert!(m.interval == 0 || m.interval >= t.max(84));
        assert!(c.animate);
        assert_eq!(
            serde_json::from_slice::<Config>(&serde_json::to_vec(&c).unwrap())
                .unwrap()
                .profile,
            p
        )
    }
}
#[test]
fn stable_versions() {
    assert!(newer("v0.2.10"));
    for tag in ["0.3", "v0.2.2", "v0.2.2+build", "v0.3.0-rc.1", "v0.2.1"] {
        assert!(!newer(tag))
    }
}
