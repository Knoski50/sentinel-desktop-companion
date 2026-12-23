//! Run with cargo run --release --example season_cost on the benchmark host.
use sentinel::{season::*, Config, Emblem, Mode};
use std::{hint::black_box, time::Instant};
fn main() {
    let c = Config::default();
    let mut m = Mode::default();
    m.update(&c, 25, false);
    for intensity in [50, 100] {
        for season in 0..=4 {
            let mut logo = Emblem::new(120);
            let mut pixels = vec![0; (logo.w * logo.h * 4) as usize];
            let s = Settings {
                season,
                intensity,
                ..Default::default()
            };
            let mut values = Vec::new();
            for rep in 0..11 {
                let start = Instant::now();
                for cycle in 0..20 {
                    let base = (cycle + rep * 20) * 5000;
                    let mut burst = (season > 0).then(|| Burst::new(&s, 1, base + 1));
                    for frame in 0..120 {
                        let ms = base + 1 + frame * 1000 / 24;
                        logo.paint(&c, m, ms, &mut pixels);
                        if let Some(v) = &mut burst {
                            v.draw(ms, logo.w, logo.h, &mut pixels);
                            black_box(&pixels);
                            v.restore(&mut pixels);
                        }
                        black_box(&pixels);
                    }
                }
                values.push(start.elapsed().as_secs_f64() * 1e6 / 2400.);
            }
            values.sort_by(f64::total_cmp);
            println!(
                "{}  {}  {:.2} us/frame",
                s.count(),
                if season == 0 {
                    "Baseline"
                } else {
                    NAMES[season]
                },
                values[5]
            );
        }
    }
}
