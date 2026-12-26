use crate::dialogue::Options;

const LIBRARY: [&str; 3] = [
    include_str!("../assets/idle-gamer.txt"),
    include_str!("../assets/idle-sarcastic.txt"),
    include_str!("../assets/idle-professional.txt"),
];

fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[derive(Default)]
pub struct Schedule {
    settings: Option<(bool, i32, bool, bool)>,
    next: u64,
    seed: u64,
}
impl Schedule {
    pub fn due(&mut self, now: u64, full: bool, o: &Options) -> bool {
        let minutes = o.get(if full {
            "Fullscreen idle minutes"
        } else {
            "Desktop idle minutes"
        });
        let enabled = o.on("idle") && (!full || o.on("Fullscreen idle"));
        let varied = o.on("Vary idle interval");
        let state = Some((full, minutes, enabled, varied));
        let stable = self.settings == state;
        if stable && now < self.next {
            return false;
        }
        self.settings = state;
        if self.seed == 0 {
            self.seed = now | 1
        }
        let scale = if varied {
            90 + random(&mut self.seed) % 21
        } else {
            100
        };
        self.next = now + minutes as u64 * 600 * scale;
        stable && enabled
    }
}

// Pick uniformly among eligible, unused indices. Keep unused greetings until
// their time window opens, without preventing a refill at another hour.
#[derive(Default)]
pub(crate) struct Bag {
    used: u64,
    last: Option<usize>,
}
impl Bag {
    fn draw(&mut self, eligible: u64, seed: &mut u64) -> usize {
        let mut pool = eligible & !self.used;
        if pool == 0 {
            self.used &= !eligible;
            pool = eligible;
        }
        if pool.count_ones() > 1 {
            if let Some(n) = self.last {
                pool &= !(1 << n);
            }
        }
        let skip = random(seed) % pool.count_ones() as u64;
        for _ in 0..skip {
            pool &= pool - 1
        }
        let i = pool.trailing_zeros() as usize;
        self.used |= 1 << i;
        self.last = Some(i);
        i
    }
    pub fn custom(&mut self, lines: &[String], seed: &mut u64) -> String {
        lines[self.draw((1u64 << lines.len().min(24)) - 1, seed)].clone()
    }
    pub fn built_in(
        &mut self,
        voice: usize,
        hour: u32,
        inactive: bool,
        legacy: &[String],
        seed: &mut u64,
    ) -> String {
        let tag = match hour {
            5..=11 => "@M",
            12..=16 => "@A",
            17..=21 => "@E",
            _ => "@N",
        };
        let mut choices = [""; 64];
        let mut mask = 0u64;
        for (i, line) in LIBRARY[voice].lines().enumerate() {
            let text = match line.split_once(' ') {
                Some((prefix @ ("@M" | "@A" | "@E" | "@N"), text)) if prefix == tag => text,
                Some(("@M" | "@A" | "@E" | "@N", _)) => continue,
                _ => line,
            };
            choices[i] = text;
            mask |= 1 << i;
        }
        if inactive {
            for (i, s) in legacy.iter().skip(voice * 3).take(3).enumerate() {
                choices[60 + i] = s;
                mask |= 1 << (60 + i);
            }
        }
        choices[63] = [
            "Still here. Ready when you are.",
            "Another quiet minute. Suspicious.",
            "Standing by.",
        ][voice];
        choices[self.draw(mask | 1 << 63, seed)].to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn distinct_and_time_appropriate() {
        let mut lines = BTreeSet::new();
        for (i, text) in LIBRARY.iter().enumerate() {
            assert!(text.lines().count() <= 60);
            for s in text.lines() {
                let body = match s.split_once(' ') {
                    Some(("@M" | "@A" | "@E" | "@N", b)) => b,
                    _ => s,
                };
                assert!(lines.insert(body));
            }
            let mut seed = 33;
            for hour in [8, 14, 19, 23] {
                let mut bag = Bag::default();
                let mut cycle = BTreeSet::new();
                for _ in 0..47 {
                    let s = bag.built_in(i, hour, false, &[], &mut seed);
                    for (prefix, window) in [("@M ", 8), ("@A ", 14), ("@E ", 19), ("@N ", 23)] {
                        if hour != window {
                            assert!(!text
                                .lines()
                                .any(|l| l.strip_prefix(prefix) == Some(s.as_str())));
                        }
                    }
                    assert!(cycle.insert(s));
                }
            }
        }
        assert!(lines.len() >= 150)
    }
    #[test]
    fn no_catch_up_on_switch() {
        let mut s = Schedule::default();
        let mut o = Options::default();
        assert!(!s.due(0, false, &o));
        assert!(s.due(900000, false, &o));
        assert!(!s.due(1900000, true, &o));
        assert!(!s.due(4599999, true, &o));
        assert!(s.due(4600000, true, &o));
        assert!(!s.due(9000000, false, &o));
        assert!(!s.due(9000001, false, &o));
        o.0.insert("Fullscreen idle".into(), 0);
        assert!(!s.due(9100000, true, &o));
        assert!(!s.due(12100000, true, &o));
    }
}
