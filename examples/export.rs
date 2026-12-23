// Reproduce the optional reference folders and the Jade sample from the same
// compiled coverage data used by the overlay. No runtime export dependency.
use sentinel::{skin::built, Config, Emblem, Mode};
use std::{fs, path::Path};
fn write(p: &Path, w: u32, h: u32, data: &[u8]) {
    let mut enc = png::Encoder::new(fs::File::create(p).unwrap(), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(data).unwrap();
}
fn main() {
    let masks = include_bytes!(concat!(env!("OUT_DIR"), "/mask"));
    let mut skins = built();
    let mut jade = skins[1].clone();
    jade.name = "Jade".into();
    jade.id = "jade".into();
    jade.accent = 0x24ff94;
    skins.push(jade);
    for mut s in skins {
        let dir = if s.id == "jade" {
            Path::new("examples/Jade").to_owned()
        } else {
            Path::new("skins").join(&s.id)
        };
        fs::create_dir_all(&dir).unwrap();
        if s.kind == "emblem" {
            for (i, name) in ["emblem.png", "glow.png"].into_iter().enumerate() {
                write(
                    &dir.join(name),
                    591,
                    295,
                    &masks
                        .chunks_exact(2)
                        .flat_map(|p| [255, 255, 255, p[i]])
                        .collect::<Vec<_>>(),
                )
            }
            let mut thumb = s.clone();
            if s.id == "jade" {
                thumb.id = "azure".into()
            }
            let mut e = Emblem::styled(120, thumb, true);
            let mut bytes = vec![0; (e.w * e.h * 4) as usize];
            e.paint(&Config::default(), Mode::default(), 0, &mut bytes);
            for p in bytes.chunks_exact_mut(4) {
                p.swap(0, 2);
                let alpha = p[3] as u32;
                if alpha != 0 {
                    for x in &mut p[..3] {
                        *x = (*x as u32 * 255 / alpha) as u8
                    }
                }
            }
            write(&dir.join("thumbnail.png"), e.w as u32, e.h as u32, &bytes);
        }
        if s.id != "jade" {
            s.id = format!("example-{}", s.id)
        }
        fs::write(
            dir.join("skin.json"),
            serde_json::to_vec_pretty(&s).unwrap(),
        )
        .unwrap()
    }
}
