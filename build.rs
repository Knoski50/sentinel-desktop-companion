use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=assets/emblem.png");
    let mut r = png::Decoder::new(fs::File::open("assets/emblem.png").unwrap())
        .read_info()
        .unwrap();
    let mut b = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut b).unwrap();
    assert_eq!(
        (info.width, info.height, info.color_type),
        (1774, 887, png::ColorType::Rgba)
    );
    let mut masks = Vec::new();
    // Reduce at compile time. Each texel stores independent premultiplied coverages.
    for y in 0..295 {
        for x in 0..591 {
            let (mut core, mut glow) = (0., 0.);
            for row in 3 * y..3 * y + 3 {
                for col in 3 * x..3 * x + 3 {
                    let i = (row * 1774 + col) * 4;
                    let a = b[i + 3] as f32 / 255.;
                    let white = ((b[i + 1] as f32 - 80.) / 165.).clamp(0., 1.);
                    core += a * white;
                    glow += a * (1. - white);
                }
            }
            masks.push((core * 255. / 9.).round() as u8);
            masks.push((glow * 255. / 9.).round() as u8)
        }
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("mask"),
        masks,
    )
    .unwrap();
}
