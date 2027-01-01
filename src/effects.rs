// Fixed filenames, bounded metadata and one decoded image per selected clip.
use crate::{calendar::DAYS, companion::path, skin};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Spec {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub enabled: bool,
    pub size: [u8; 2],
    pub count: u8,
    pub speed: f32,
    pub gravity: f32,
    pub drift: f32,
    pub rotation: f32,
    pub opacity: f32,
    pub emission: String,
    pub fade: [u32; 2],
    pub duration: u32,
    pub events: Vec<String>,
    pub seasons: Vec<String>,
    pub occasions: Vec<String>,
}
impl Default for Spec {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            description: String::new(),
            author: String::new(),
            enabled: true,
            size: [6, 15],
            count: 16,
            speed: 0.23,
            gravity: 0.,
            drift: 0.07,
            rotation: 1.3,
            opacity: 0.9,
            emission: "fall".into(),
            fade: [450, 900],
            duration: 5000,
            events: vec![],
            seasons: vec![],
            occasions: vec![],
        }
    }
}
impl Spec {
    pub fn valid(&self) -> bool {
        let bounded = |v: &Vec<String>| {
            v.len() <= 64
                && v.iter()
                    .all(|s| !s.is_empty() && s.len() <= 100 && !s.chars().any(char::is_control))
        };
        skin::valid(&self.id)
            && !self.name.trim().is_empty()
            && self.name.len() <= 64
            && self.author.len() <= 100
            && self.description.len() <= 400
            && ![&self.name, &self.description, &self.author]
                .iter()
                .any(|s| s.chars().any(char::is_control))
            && (1..=24).contains(&self.count)
            && self.size[0] >= 3
            && self.size[0] <= self.size[1]
            && self.size[1] <= 32
            && (0.01..=2.).contains(&self.speed)
            && self.gravity.abs() <= 1.
            && self.drift.abs() <= 0.5
            && self.rotation.abs() <= 10.
            && (0.01..=1.).contains(&self.opacity)
            && matches!(self.emission.as_str(), "rise" | "fall" | "burst")
            && (500..=15000).contains(&self.duration)
            && self.fade[0].saturating_add(self.fade[1]) <= self.duration
            && bounded(&self.events)
            && self.events.iter().all(|k| {
                crate::dialogue::known_event(k)
                    || crate::dialogue::RECOVER.contains(&k.as_str())
                    || matches!(k.as_str(), "reminder" | "ambient")
            })
            && bounded(&self.seasons)
            && bounded(&self.occasions)
            && self
                .seasons
                .iter()
                .all(|s| crate::season::NAMES[1..].contains(&s.as_str()))
    }
    pub fn applies(&self, key: &str, season: &str) -> bool {
        self.enabled
            && (self.events.iter().any(|s| s == key) || self.seasons.iter().any(|s| s == season))
    }
}
struct Sprite {
    w: usize,
    h: usize,
    p: Vec<u8>,
}
fn decode(bytes: &[u8]) -> Option<Sprite> {
    if bytes.len() > 262144 {
        return None;
    }
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_limits(png::Limits { bytes: 524288 });
    let mut reader = decoder.read_info().ok()?;
    let i = reader.info();
    if i.width > 128
        || i.height > 128
        || i.animation_control.is_some()
        || i.color_type != png::ColorType::Rgba
        || i.bit_depth != png::BitDepth::Eight
    {
        return None;
    }
    let mut p = vec![0; reader.output_buffer_size()];
    let f = reader.next_frame(&mut p).ok()?;
    reader.finish().ok()?;
    if !p.chunks_exact(4).any(|c| c[3] > 0) || !p.chunks_exact(4).any(|c| c[3] < 255) {
        return None;
    }
    Some(Sprite {
        w: f.width as _,
        h: f.height as _,
        p,
    })
}
fn package(dir: &Path) -> Option<(Spec, Vec<u8>)> {
    if !skin::plain(dir) || fs::read_dir(dir).ok()?.count() != 2 {
        return None;
    }
    let read = |name: &str, cap: u64| {
        let f = dir.join(name);
        if !skin::plain(&f) || !f.is_file() || fs::metadata(&f).ok()?.len() > cap {
            return None;
        }
        fs::read(f).ok()
    };
    let spec: Spec = serde_json::from_slice(&read("effect.json", 16384)?).ok()?;
    if !spec.valid() {
        return None;
    }
    let img = read("particle.png", 262144)?;
    decode(&img)?;
    Some((spec, img))
}
pub fn import(dir: &Path, items: &mut Vec<Spec>) -> Option<()> {
    if items.len() >= 32 {
        return None;
    }
    let (s, img) = package(dir)?;
    if items.iter().any(|a| a.id == s.id) {
        return None;
    }
    let folder = path("effects");
    fs::create_dir_all(&folder).ok()?;
    if !skin::plain(&folder) {
        return None;
    }
    let file = folder.join(format!("{}.png", s.id));
    use std::io::Write;
    let mut target = fs::File::create_new(&file).ok()?;
    if target.write_all(&img).is_err() {
        drop(target);
        let _ = fs::remove_file(file);
        return None;
    }
    items.push(s);
    Some(())
}
fn load(s: &Spec) -> Option<Sprite> {
    if !s.valid() {
        return None;
    }
    let dir = path("effects");
    let p = dir.join(format!("{}.png", s.id));
    if !skin::plain(&dir)
        || !skin::plain(&p)
        || !p.is_file()
        || fs::metadata(&p).ok()?.len() > 262144
    {
        return None;
    }
    decode(&fs::read(p).ok()?)
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub items: Vec<Spec>,
    #[serde(skip)]
    pub preview: Option<String>,
}
impl Library {
    pub fn occasion(&self, name: &str, base: &str) -> String {
        if base == "Off" || base.starts_with('@') {
            return base.into();
        }
        self.items
            .iter()
            .find(|s| s.enabled && s.occasions.iter().any(|k| k == name))
            .map(|s| format!("@{}", s.id))
            .unwrap_or_else(|| base.into())
    }
}
// Small analytic silhouettes rasterized once per effect, including their alpha.
fn tile(shape: &str, color: u32) -> Sprite {
    let mut p = vec![0; 24 * 24 * 4];
    for y in 0..24 {
        for x in 0..24 {
            let a = (x as f32 - 11.5) / 11.5;
            let b = (y as f32 - 11.5) / 11.5;
            let u = a.abs();
            let r = a.hypot(b);
            let theta = b.atan2(a);
            let oval = |x: f32, y: f32, w: f32, h: f32| ((a - x) / w).hypot((b - y) / h) < 1.;
            let painted = match shape {
                "heart" => {
                    oval(a.signum() * 0.37, -0.33, 0.48, 0.48)
                        || b >= -0.33 && u < (0.91 - b) * 0.69
                }
                "moon" => r < 0.87 && !oval(0.34, -0.22, 0.75, 0.75),
                "egg" => oval(0., 0., 0.64 + b * 0.12, 0.91) && (b.abs() > 0.21 || a.abs() < 0.07),
                "flower" => r < 0.63 + 0.27 * (5. * theta).cos(),
                "leaf" => u < 0.54 * (1. - b.abs().powf(1.6)) && (u > 0.07 || b < 0.),
                "bat" => {
                    (b > -0.55 + u * 0.2 && b < 0.34 - 0.28 * (u * 9.).sin().abs() && r < 1.)
                        || u < 0.19 && b.abs() < 0.68
                }
                "pumpkin" => {
                    (oval(0., 0.1, 0.9, 0.71)
                        && !(b.abs() < 0.13 && (u - 0.34).abs() < 0.12)
                        && !(b > 0.3 && b < 0.47 && u < 0.41))
                        || u < 0.09 && b < -0.52
                }
                "lantern" => {
                    oval(0., 0., 0.71, 0.72) && u > 0.07
                        || u < 0.4 && (0.69..0.84).contains(&b.abs())
                        || u < 0.08 && b > 0.76
                }
                "lamp" => b > 0.12 && oval(0., 0., 0.95, 0.73) || b < 0. && u < 0.36 * (1. + b),
                "balloon" => oval(0., -0.17, 0.68, 0.75) || b > 0.54 && u < 0.09,
                "confetti" => u < 0.31 && b.abs() < 0.72,
                "snow" => r < 0.9 && (r * (theta * 3.).sin()).abs() < 0.16,
                "light" => r < 0.6 || u < 0.23 && b < 0. && b > -0.9,
                "dust" => r < 1.,
                _ => r < 0.55 + 0.34 * (theta * 5.).cos(),
            };
            if painted {
                let c = color.to_be_bytes();
                let i = (y * 24 + x) * 4;
                p[i..i + 4].copy_from_slice(&[
                    c[1],
                    c[2],
                    c[3],
                    if shape == "dust" {
                        ((1. - r) * 220.) as u8
                    } else {
                        255
                    },
                ])
            }
        }
    }
    Sprite { w: 24, h: 24, p }
}
fn theme(name: &str) -> Vec<Sprite> {
    let gold = 0xffcc56;
    let shapes = match name {
        "Balloons" => [
            ("balloon", 0xfd668f),
            ("confetti", 0x64dbff),
            ("star", gold),
        ],
        "Fireworks" => [("star", gold), ("confetti", 0xff7184), ("star", 0x8deaff)],
        "Hearts" => [
            ("heart", 0xff4080),
            ("heart", 0xff8abc),
            ("heart", 0xe52041),
        ],
        "Red lanterns" => [("lantern", 0xff3939), ("star", gold), ("dust", gold)],
        "Powder" => [("dust", 0xff47a6), ("dust", 0x39cfee), ("dust", 0xffad31)],
        "Eggs" => [("egg", 0xffbae2), ("egg", 0xa7ffbf), ("star", 0xc4b5ff)],
        "Crescents" => [("moon", gold), ("star", gold), ("star", 0xfff2aa)],
        "Gold lanterns" => [("lantern", gold), ("star", gold), ("star", 0xfff4be)],
        "Leaves" => [("leaf", 0x7ee17c), ("leaf", 0x4ac57c), ("dust", 0xafef85)],
        "Flowers" => [
            ("flower", 0xc7a1ff),
            ("flower", 0xf0b6ff),
            ("star", 0xb497ff),
        ],
        "Bats" => [("bat", 0x9b7edb), ("pumpkin", 0xfa8421), ("bat", 0xbb94fc)],
        "Diyas" => [("lamp", 0xff9329), ("dust", gold), ("star", gold)],
        "Lights" => [("light", 0xf15855), ("light", 0x5ee6a4), ("snow", 0xe0f2ff)],
        "Snow stars" => [("star", gold), ("snow", 0xabdbff), ("snow", 0xffffff)],
        _ => [("star", gold), ("star", 0xffeb96), ("dust", gold)],
    };
    shapes.into_iter().map(|(k, c)| tile(k, c)).collect()
}
pub struct Clip {
    spec: Spec,
    sprites: Vec<Sprite>,
    start: u64,
    last: u64,
    motion: u64,
    pub special: bool,
}
impl Clip {
    pub fn new(
        id: &str,
        lib: &Library,
        now: u64,
        amount: u8,
        seconds: u8,
        special: bool,
        preview: bool,
    ) -> Option<Self> {
        let (mut spec, sprites) = if let Some(k) = id.strip_prefix('@') {
            let s = lib
                .items
                .iter()
                .find(|v| v.id == k && (v.enabled || preview))?;
            (s.clone(), vec![load(s)?])
        } else {
            if !DAYS.iter().any(|x| x.2 == id) {
                return None;
            }
            let mut s = Spec::default();
            s.emission = match id {
                "Hearts" | "Balloons" | "Diyas" | "Red lanterns" | "Gold lanterns" => "rise",
                "Fireworks" | "Powder" => "burst",
                _ => "fall",
            }
            .into();
            s.rotation = if matches!(
                id,
                "Bats" | "Red lanterns" | "Gold lanterns" | "Balloons" | "Diyas" | "Lights"
            ) {
                0.22
            } else {
                1.2
            };
            s.count = 24;
            s.size = [7, 19];
            (s, theme(id))
        };
        if special {
            spec.count =
                ((spec.count as u32 * (40 + amount.min(100) as u32 * 60 / 100)) / 100).max(1) as u8;
            let duration = seconds.clamp(1, 15) as u32 * 1000;
            spec.fade = spec.fade.map(|v| v * duration / spec.duration);
            spec.duration = duration;
        }
        Some(Self {
            spec,
            sprites,
            start: now,
            last: now,
            motion: 0,
            special,
        })
    }
    pub fn expired(&self, now: u64) -> bool {
        now.saturating_sub(self.start) >= self.spec.duration as u64
    }
    pub fn draw(&mut self, now: u64, w: i32, h: i32, p: &mut [u8]) {
        let s = &self.spec;
        self.motion += (now - self.last).min(125);
        self.last = now;
        let t = self.motion as f32 / 1000.;
        let age = (now - self.start) as f32;
        let ease = |x: f32| {
            let v = x.clamp(0., 1.);
            v * v * (3. - 2. * v)
        };
        let fade = ease(age / s.fade[0].max(1) as f32)
            * ease((s.duration as f32 - age) / s.fade[1].max(1) as f32);
        for n in 0..s.count {
            let image = &self.sprites[n as usize % self.sprites.len()];
            let a = n as f32 * 2.4 + (self.start % 1000) as f32 * 0.002;
            let f = 0.5 + 0.5 * a.sin();
            let d = (t * s.speed * (0.75 + 0.55 * f) + ((n as f32 * 0.618).fract())).fract();
            let drift = (a + t * 1.6).sin() * s.drift;
            let (cx, cy) = if s.emission == "burst" {
                (
                    0.5 + d * a.cos() * 0.47 + drift,
                    0.5 + d * a.sin() * 0.46 + s.gravity * d * d,
                )
            } else {
                (
                    (n as f32 + 0.5) / s.count as f32 + drift,
                    (if s.emission == "rise" { 1. - d } else { d }) + s.gravity * d * d,
                )
            };
            let (cx, cy) = (cx * w as f32, cy * h as f32);
            let r = (s.size[0] as f32 + (s.size[1] - s.size[0]) as f32 * f) * 0.5;
            let (sn, cs) = (s.rotation * (t + a) * a.cos()).sin_cos();
            let alpha = fade
                * s.opacity
                * ease(d * 9.)
                * ease((1. - d) * 9.)
                * (0.84 + 0.16 * (a + 4. * t).cos());
            for y in ((cy - 1.42 * r) as i32).max(0)..((cy + 1.42 * r).ceil() as i32).min(h) {
                for x in ((cx - 1.42 * r) as i32).max(0)..((cx + 1.42 * r).ceil() as i32).min(w) {
                    let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                    let (u, v) = ((dx * cs + dy * sn) / r, (-dx * sn + dy * cs) / r);
                    if u.abs() >= 1. || v.abs() >= 1. {
                        continue;
                    }
                    let i = (((1. + v) * 0.5 * image.h as f32) as usize * image.w
                        + ((1. + u) * 0.5 * image.w as f32) as usize)
                        * 4;
                    let Some(src) = image.p.get(i..i + 4) else {
                        continue;
                    };
                    let at = ((y * w + x) * 4) as usize;
                    let px = &mut p[at..at + 4];
                    let a = (src[3] as f32 * alpha * (1. - px[3] as f32 / 370.)) as u32;
                    for j in 0..4 {
                        let c = if j == 3 { 255 } else { src[2 - j] as u32 };
                        px[j] = ((c * a + px[j] as u32 * (255 - a) + 127) / 255) as u8
                    }
                }
            }
        }
    }
}
#[test]
fn bounded_pack() {
    use std::io::Write;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/fireflies");
    let (mut item, png) = package(&dir).unwrap();
    assert!(item.applies("returning", "") && item.applies("unused", "Summer"));
    item.count = 25;
    assert!(!item.valid());
    item.count = 5;
    item.id = "../outside".into();
    assert!(!item.valid());
    assert!(decode(&png[..24]).is_none());
    assert!(serde_json::from_str::<Spec>(r#"{"script":"run"}"#).is_err());
    let tmp = std::env::temp_dir().join(format!("sentinel-pack-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    for (n, ok) in [
        ("particle.png", true),
        ("../particle.png", false),
        ("a.dll", false),
    ] {
        let zip = tmp.join("sample.zip");
        let dest = tmp.join("out");
        fs::create_dir(&dest).unwrap();
        let mut writer = zip::ZipWriter::new(fs::File::create(&zip).unwrap());
        for (file, data) in [
            ("effect.json", fs::read(dir.join("effect.json")).unwrap()),
            (n, png.clone()),
        ] {
            writer
                .start_file(file, zip::write::FileOptions::default())
                .unwrap();
            writer.write_all(&data).unwrap();
        }
        drop(writer.finish().unwrap());
        assert_eq!(crate::companion::unzip(&zip, &dest).is_some(), ok);
        assert_eq!(package(&dest).is_some(), ok);
        fs::remove_dir_all(dest).unwrap();
    }
    fs::remove_dir_all(tmp).unwrap();
}
