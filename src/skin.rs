use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Skin {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: u8,
    pub kind: String,
    pub accent: u32,
    pub background: u32,
    pub border: u32,
    pub text: u32,
    pub opacity: i32,
    pub thickness: i32,
    pub radius: i32,
    pub padding: i32,
    pub heading: bool,
    pub pointer: bool,
    pub font: String,
    pub size: i32,
    pub typing: bool,
    pub entrance: bool,
    pub exit: bool,
    pub speed: i32,
    pub intensity: i32,
    pub sweep: bool,
}
pub fn root() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
        .join("Sentinel")
        .join("skins")
}
pub fn built() -> Vec<Skin> {
    serde_json::from_str(include_str!("../assets/skins.json")).unwrap()
}
pub(crate) fn plain(path: &Path) -> bool {
    let Ok(m) = fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 1024 != 0 {
            return false;
        }
    }
    !m.is_symlink()
}
pub fn image(path: &Path) -> Option<(usize, usize, Vec<u8>)> {
    if !plain(path) || fs::metadata(path).ok()?.len() > 4194304 {
        return None;
    }
    let mut r = png::Decoder::new(fs::File::open(path).ok()?)
        .read_info()
        .ok()?;
    let i = r.info();
    if i.color_type != png::ColorType::Rgba
        || i.bit_depth != png::BitDepth::Eight
        || i.animation_control.is_some()
        || i.width > 2048
        || i.height > 2048
        || i.width.max(i.height) > i.width.min(i.height) * 8
    {
        return None;
    }
    let mut bytes = vec![0; r.output_buffer_size()];
    let frame = r.next_frame(&mut bytes).ok()?;
    r.finish().ok()?;
    if !bytes.chunks_exact(4).any(|p| p[3] != 0) {
        return None;
    }
    Some((frame.width as usize, frame.height as usize, bytes))
}
pub(crate) fn valid(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !matches!(id, "con" | "aux" | "nul" | "prn")
        && !id.starts_with("com")
        && !id.starts_with("lpt")
}
pub fn package(dir: &Path) -> Option<Skin> {
    if !plain(dir) {
        return None;
    }
    let mut names = vec![];
    for item in fs::read_dir(dir).ok()? {
        let f = item.ok()?;
        let name = f.file_name().into_string().ok()?;
        if !matches!(
            name.as_str(),
            "skin.json" | "emblem.png" | "thumbnail.png" | "glow.png"
        ) || !plain(&f.path())
            || !f.file_type().ok()?.is_file()
            || f.metadata().ok()?.len() > if name == "skin.json" { 8192 } else { 4194304 }
        {
            return None;
        }
        names.push(name);
    }
    let s: Skin = serde_json::from_slice(&fs::read(dir.join("skin.json")).ok()?).ok()?;
    if !valid(&s.id)
        || s.version != 1
        || built().iter().any(|v| v.id == s.id)
        || ![&s.name, &s.author, &s.font]
            .iter()
            .all(|v| !v.trim().is_empty() && v.len() <= 48 && !v.chars().any(char::is_control))
        || [s.accent, s.background, s.text, s.border]
            .iter()
            .any(|v| *v > 0xffffff)
        || !(40..=100).contains(&s.opacity)
        || !(0..=4).contains(&s.thickness)
        || !(0..=30).contains(&s.radius)
        || !(8..=28).contains(&s.padding)
        || !(10..=24).contains(&s.size)
        || !(10..=250).contains(&s.speed)
        || !(0..=150).contains(&s.intensity)
    {
        return None;
    }
    match s.kind.as_str() {
        "emblem" => {
            let (w, h, _) = image(&dir.join("emblem.png"))?;
            image(&dir.join("thumbnail.png"))?;
            if names.iter().any(|n| n == "glow.png") {
                let (a, b, _) = image(&dir.join("glow.png"))?;
                if (w, h) != (a, b) {
                    return None;
                }
            }
        }
        "dialogue" if names.len() == 1 => {}
        _ => return None,
    }
    Some(s)
}
pub fn load(id: &str, kind: &str) -> Skin {
    let list = built();
    let mut group = list.into_iter().filter(|s| s.kind == kind);
    let fallback = group.next().unwrap();
    if id.is_empty() || fallback.id == id {
        return fallback;
    }
    group
        .find(|s| s.id == id)
        .or_else(|| {
            if valid(id) {
                package(&root().join(id)).filter(|s| s.id == id && s.kind == kind)
            } else {
                None
            }
        })
        .unwrap_or(fallback)
}
pub fn catalog() -> Vec<Skin> {
    let mut v = built();
    if let Ok(entries) = fs::read_dir(root()) {
        for d in entries.flatten().take(64) {
            if let Some(s) = package(&d.path()) {
                if d.file_name() == s.id.as_str() {
                    v.push(s)
                }
            }
        }
    }
    v
}
pub fn import() -> usize {
    let inbox = root().with_file_name("Import");
    let _ = fs::create_dir_all(&inbox);
    let _ = fs::create_dir_all(root());
    let mut n = 0;
    if let Ok(entries) = fs::read_dir(inbox) {
        for d in entries.flatten().take(32) {
            if let Some(s) = package(&d.path()) {
                let dest = root().join(&s.id);
                if fs::create_dir(&dest).is_err() {
                    continue;
                }
                for name in ["skin.json", "emblem.png", "thumbnail.png", "glow.png"] {
                    let src = d.path().join(name);
                    if plain(&src) {
                        let _ = fs::copy(src, dest.join(name));
                    }
                }
                if package(&dest).is_some() {
                    n += 1
                } else {
                    let _ = fs::remove_dir_all(dest);
                }
            }
        }
    }
    n
}
pub fn remove(id: &str) {
    if valid(id) {
        let d = root().join(id);
        if package(&d).is_some_and(|s| s.id == id) {
            for f in ["skin.json", "thumbnail.png", "glow.png", "emblem.png"] {
                let _ = fs::remove_file(d.join(f));
            }
            let _ = fs::remove_dir(d);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Config, Emblem, Mode};
    #[test]
    fn declarations_and_bounds() {
        assert_eq!(built().len(), 8);
        for k in ["..", "a/b", "c:\\", "../x", "aux", "CRIMSON", ""] {
            assert!(!valid(k))
        }
        let d = std::env::temp_dir().join(format!("sentinel-test-{}", std::process::id()));
        fs::create_dir(&d).unwrap();
        let mut s = built()[4].clone();
        s.id = "trial".into();
        let write =
            |s: &Skin| fs::write(d.join("skin.json"), serde_json::to_vec(s).unwrap()).unwrap();
        write(&s);
        assert!(package(&d).is_some());
        fs::write(d.join("bad.dll"), "not valid").unwrap();
        assert!(package(&d).is_none());
        fs::remove_file(d.join("bad.dll")).unwrap();
        for id in ["../bad", "crimson", "rog-tactical"] {
            s.id = id.into();
            write(&s);
            assert!(package(&d).is_none());
        }
        s.id = "trial".into();
        s.version = 2;
        write(&s);
        assert!(package(&d).is_none());
        s.kind = "emblem".into();
        s.version = 1;
        write(&s);
        fs::write(d.join("emblem.png"), "broken").unwrap();
        fs::write(d.join("thumbnail.png"), "broken").unwrap();
        assert!(package(&d).is_none());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn selection_roundtrip() {
        let mut c = Config {
            profile: 3,
            emblem: "azure".into(),
            dialogue_skin: "minimal".into(),
            ..Config::default()
        };
        c.awareness.0.insert("Personality".into(), 2);
        let r: Config = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(r.emblem, "azure");
        assert_eq!(r.dialogue_skin, "minimal");
        assert_eq!(r.awareness.get("Personality"), 2);
        let mut mode = Mode::default();
        mode.update(&r, 0, false);
        for skin in built().into_iter().take(4) {
            let mut a = Emblem::styled(120, skin, false);
            let mut pixels = vec![0; (a.w * a.h * 4) as usize];
            assert!(a.paint(&r, mode, 0, &mut pixels));
            assert!(!a.paint(&r, mode, 5420, &mut pixels));
            assert!(pixels
                .chunks_exact(4)
                .all(|v| v[..3].iter().all(|b| *b <= v[3])))
        }
        assert_eq!(load("../broken", "emblem").id, "crimson");
    }
    #[test]
    fn example_packages() {
        if std::path::Path::new("examples/Jade").exists() {
            assert!(package(Path::new("examples/Jade")).is_some());
            assert!(package(Path::new("examples/Midnight")).is_some());
        }
    }
}
