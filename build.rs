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
    // Approximate a Gaussian halo once, with three separable box passes.
    let mut blur: Vec<f32> = masks.chunks_exact(2).map(|p| p[0] as f32).collect();
    for _ in 0..3 {
        for stride in [1, 591] {
            let input = blur.clone();
            for (i, val) in blur.iter_mut().enumerate() {
                let coord = if stride == 1 { i % 591 } else { i / 591 };
                let end = if stride == 1 { 590 } else { 294 };
                *val = (coord.saturating_sub(16)..=(coord + 16).min(end))
                    .map(|k| input[i - coord * stride + k * stride])
                    .sum::<f32>()
                    / 33.;
            }
        }
    }
    for (i, p) in masks.chunks_exact_mut(2).enumerate() {
        let fade = (i / 591).min(294 - i / 591).min(12) as f32 / 12.;
        p[1] = ((p[1] as f32 * 1.25 + blur[i] * 0.98) * fade)
            .round()
            .min((255 - p[0]) as f32) as u8;
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("mask"),
        masks,
    )
    .unwrap();
}
