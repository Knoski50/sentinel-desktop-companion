pub mod companion;
pub mod dialogue;
pub mod season;
pub mod skin;
pub const PROFILES: [&str; 4] = ["Active", "Balanced (legacy)", "Eco (legacy)", "Silent"];
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct Protection {
    pub enabled: bool,
    pub activate: u32,
    pub recover: u32,
    pub cadence: bool,
    pub speech: bool,
    pub particles: bool,
    pub monitoring: bool,
    pub reminders: bool,
    pub updates: bool,
    pub reactions: bool,
    pub auto_pass: bool,
    pub restore: bool,
    pub cap: bool,
    pub quiet_particles: bool,
    pub reduced: bool,
}
impl Default for Protection {
    fn default() -> Self {
        Self {
            enabled: false,
            activate: 80,
            recover: 75,
            cadence: true,
            speech: true,
            particles: true,
            monitoring: true,
            reminders: true,
            updates: true,
            reactions: true,
            auto_pass: true,
            restore: true,
            cap: true,
            quiet_particles: false,
            reduced: false,
        }
    }
}
#[derive(Default)]
pub struct Interaction {
    previous: Option<bool>,
}
impl Interaction {
    pub fn apply(&mut self, c: &mut Config, full: bool) -> bool {
        if full && c.protection.auto_pass {
            self.previous.get_or_insert(c.pass);
            true
        } else {
            if let Some(before) = self.previous.take() {
                c.pass = if c.protection.restore || full {
                    before
                } else {
                    true
                }
            }
            c.pass
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub protection: Protection,
    pub emblem: String,
    pub dialogue_skin: String,
    pub panel: Option<[i32; 4]>,
    pub intensity: i32,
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
            protection: Protection::default(),
            emblem: "crimson".into(),
            dialogue_skin: "rog-tactical".into(),
            panel: None,
            intensity: 100,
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
        self.awareness.validate_metrics();
        self.profile = self.profile.min(3);
        self.protection.activate = self.protection.activate.clamp(2, 100);
        self.protection.recover = self
            .protection
            .recover
            .clamp(1, self.protection.activate - 1);
        self.shortcut = self.shortcut.min(26);
        if let Some(v) = self.awareness.0.remove("Quiet seconds") {
            self.awareness
                .0
                .entry("Repeat cooldown".into())
                .or_insert(v);
        }
        self.intensity = self.intensity.clamp(0, 100);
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
    pub slow: bool,
    pub mute: bool,
    pub no_particles: bool,
    pub no_reactions: bool,
    pub no_reminders: bool,
    pub no_updates: bool,
    pub capped: bool,
    pub full: bool,
    pub hidden: bool,
    pub interval: u32,
}
impl Mode {
    pub fn update(&mut self, c: &Config, ram: u32, full: bool) {
        self.profile = c.profile;
        let p = c.protection;
        self.high = p.enabled && (ram >= p.activate || self.high && ram >= p.recover);
        self.mute = self.high && p.speech;
        self.no_particles = self.high && p.particles || full && p.quiet_particles;
        self.no_reactions = self.high && p.reactions;
        self.no_reminders = self.high && p.reminders;
        self.no_updates = self.high && p.updates;
        self.slow = self.high && p.monitoring || full && p.reduced;
        self.capped = self.high && p.cadence || full && p.cap;
        self.full = full;
        self.hidden = !c.visible || full && c.fullscreen == 2;
        self.interval = if c.profile == 3
            || self.hidden
            || !c.animate
            || c.glow == 0
            || c.intensity == 0
            || full && c.fullscreen == 1
        {
            0
        } else if c.profile == 2 {
            167
        } else if c.profile == 1 || self.capped {
            84
        } else {
            42
        };
    }
}
pub struct Emblem {
    pub skin: skin::Skin,
    pub colors: Vec<[u8; 3]>,
    pub w: i32,
    pub h: i32,
    coverage: Vec<(u32, u16, u8, u8)>,
    sweep: Vec<u8>,
    last: Option<(u32, i32, i32, u32)>,
}
impl Emblem {
    pub fn new(width: i32) -> Self {
        Self::styled(width, skin::load("crimson", "emblem"), false)
    }
    pub fn styled(width: i32, skin: skin::Skin, thumb: bool) -> Self {
        let dir = skin::root().join(&skin.id);
        if !skin::built().iter().any(|s| s.id == skin.id) {
            if let Some((iw, ih, data)) =
                skin::image(&dir.join(if thumb { "thumbnail.png" } else { "emblem.png" }))
            {
                let w = width as usize;
                let h = (w * ih / iw).max(1);
                let mask = if thumb {
                    None
                } else {
                    skin::image(&dir.join("glow.png")).filter(|v| v.0 == iw && v.1 == ih)
                };
                let mut colors = Vec::new();
                let mut coverage = Vec::new();
                for y in 0..h {
                    for x in 0..w {
                        let mut a = [0u64; 5];
                        let mut n = 0;
                        for j in y * ih / h..((y + 1) * ih / h).max(y * ih / h + 1) {
                            for i in x * iw / w..((x + 1) * iw / w).max(x * iw / w + 1) {
                                let k = 4 * (j * iw + i);
                                let alpha = data[k + 3] as u64;
                                for b in 0..3 {
                                    a[b] += data[k + 2 - b] as u64 * alpha / 255
                                }
                                a[3] += alpha;
                                a[4] += mask
                                    .as_ref()
                                    .map_or(alpha * (255 - alpha) / 255, |v| v.2[k + 3] as u64);
                                n += 1;
                            }
                        }
                        if a[3] + a[4] > 0 {
                            colors.push([(a[0] / n) as u8, (a[1] / n) as u8, (a[2] / n) as u8]);
                            coverage.push((
                                ((y * w + x) * 4) as u32,
                                (x + y / 3) as u16,
                                (a[3] / n) as u8,
                                (a[4] / n) as u8,
                            ));
                        }
                    }
                }
                return Self {
                    skin,
                    colors,
                    w: w as i32,
                    h: h as i32,
                    coverage,
                    sweep: vec![0; w + h],
                    last: None,
                };
            }
            return Self::new(width);
        }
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
            skin,
            colors: vec![],
            coverage,
            sweep: vec![0; (w + h) as usize],
            last: None,
        }
    }
    // The caller retains the last BGRA surface until a visual parameter changes.
    pub fn paint(&mut self, c: &Config, mode: Mode, ms: u64, dst: &mut [u8]) -> bool {
        self.react(c, mode, ms, dst, None)
    }
    pub fn react(
        &mut self,
        c: &Config,
        mode: Mode,
        ms: u64,
        dst: &mut [u8],
        effect: Option<(u32, u32)>,
    ) -> bool {
        let effect = effect.filter(|_| {
            mode.profile <= 1
                && !mode.full
                && !mode.no_reactions
                && !mode.hidden
                && mode.interval > 0
        });
        let phase = if mode.interval == 0 {
            0.5
        } else {
            (ms % 7200000) as f64 * c.speed as f64 * self.skin.speed as f64 / 60000000.
        };
        let pulse = (1. - (phase * std::f64::consts::TAU).cos()) * 0.5;
        let strength = (c.glow as f64 * self.skin.intensity as f64 / 100.
            * (1.0 - 0.67 * (1. - pulse) * c.intensity as f64 / 100.)
            * 2.55)
            .round()
            .min(255.) as u32;
        let t = phase % 3.;
        let center = if self.skin.sweep
            && mode.interval != 0
            && c.glow > 0
            && mode.profile == 0
            && !mode.full
            && !mode.capped
            && t > 2.68
        {
            ((t - 2.68) * 4.2 * self.w as f64) as i32
        } else {
            -1000
        };
        let (accent, boost) = effect.unwrap_or((self.skin.accent, 0));
        let strength = (strength + boost * 2).min(255);
        let key = (strength, center, c.brightness, accent);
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
        for (index, &(at, i, core, halo)) in self.coverage.iter().enumerate() {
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
            if self.skin.id != "crimson" || effect.is_some() {
                let base = self.colors.get(index).copied().unwrap_or([core; 3]);
                for channel in 0..3 {
                    let component = (accent >> (8 * channel)) & 255;
                    px[channel] = (base[channel] as u32 * c.brightness as u32 / 100
                        + red * (component + sweep).min(255) / 255)
                        .min(a as u32) as u8
                }
                px[3] = a;
                continue;
            }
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
        c.protection.enabled = true;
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
    assert!(newer("v0.4.10"));
    assert!(!newer("v0.3.10"));
    assert!(!newer("v0.4.0"));
    for tag in ["0.3", "v0.2.2", "v0.2.2+build", "v0.3.0-rc.1", "v0.2.1"] {
        assert!(!newer(tag))
    }
}

#[test]
fn independent_protection() {
    let mut c: Config =
        serde_json::from_str(r#"{"width":162,"profile":0,"pass":false,"awareness":{"RAM %":81}}"#)
            .unwrap();
    let mut m = Mode::default();
    m.update(&c, 99, false);
    assert_eq!(m.interval, 42);
    assert!(!m.high && !m.no_particles && !m.mute && !m.slow && !m.no_updates && !m.no_reminders);
    m.update(&c, 99, true);
    assert!(dialogue::allowed(&c.awareness, m, "plug"));
    assert_eq!(m.interval, 84);
    assert!(!m.no_particles && !m.slow);
    c.protection.cap = false;
    c.protection.enabled = true;
    c.protection.activate = 90;
    c.protection.recover = 70;
    c.protection.cadence = false;
    m.update(&c, 89, true);
    assert_eq!(m.interval, 42);
    m.update(&c, 90, true);
    assert!(m.high && m.mute && m.no_particles && m.slow);
    assert_eq!(m.interval, 42);
    assert!(dialogue::allowed(&c.awareness, m, "ram"));
    m.update(&c, 70, false);
    assert!(m.high);
    m.update(&c, 69, false);
    assert!(!m.high);
    let saved: Config = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert_eq!(saved.width, 162);
    assert_eq!(saved.protection.recover, 70);
    assert_eq!(saved.awareness.get("RAM %"), 81);
    c.profile = 3;
    m.update(&c, 99, true);
    assert_eq!(m.interval, 0);
}
#[test]
fn fullscreen_restore() {
    for initial in [false, true] {
        let mut c = Config {
            pass: initial,
            ..Config::default()
        };
        let mut i = Interaction::default();
        assert!(i.apply(&mut c, true));
        assert!(i.apply(&mut c, true));
        assert_eq!(i.apply(&mut c, false), initial);
        c.protection.auto_pass = false;
        assert_eq!(i.apply(&mut c, true), initial);
        c.protection.auto_pass = true;
        c.protection.restore = false;
        assert!(i.apply(&mut c, true));
        assert!(i.apply(&mut c, false));
    }
}
pub mod awakening;
pub mod calendar;
pub mod effects;
pub mod idle;
pub mod pacing;
pub mod session;
