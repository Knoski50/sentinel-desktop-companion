// Relative nanoseconds from one Instant. Deadlines stay on the original grid.
#[derive(Default)]
pub struct Pacer {
    pub next: u64,
    period: u64,
}
impl Pacer {
    pub fn due(&mut self, now: u64, interval: u32) -> bool {
        let period = match interval {
            42 => 1_000_000_000u64.div_ceil(24),
            84 => 1_000_000_000u64.div_ceil(12),
            167 => 1_000_000_000u64.div_ceil(6),
            _ => 0,
        };
        if self.period != period {
            self.period = period;
            self.next = now;
        }
        if period == 0 || now < self.next {
            return false;
        }
        // Skip missed frames and avoid a short catch-up frame after a stall.
        self.next += ((now - self.next) / period + 1) * period;
        if self.next - now < period / 2 {
            self.next += period;
        }
        true
    }
}
#[test]
fn cadence_survives_input_and_stalls() {
    for (tick, fps) in [(42, 24), (84, 12)] {
        let mut p = Pacer::default();
        let count = (0..5000).filter(|ms| p.due(ms * 1_000_000, tick)).count();
        assert_eq!(count, 5 * fps);
        assert!(p.due(7_100_000_000, tick));
        assert!(!p.due(7_101_000_000, tick));
        assert!(!p.due(8_000_000_000, 0));
    }
}
