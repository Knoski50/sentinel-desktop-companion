use crate::Mode;
use std::collections::BTreeMap as Map;
#[derive(Default, Clone, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct Options(pub Map<String, i32>);
pub const ROWS: &[(&str, i32, i32, i32, i32)] = &[
    ("Monitoring", 1, 0, 1, 1),
    ("CPU %", 90, 50, 100, 5),
    ("RAM %", 78, 50, 100, 1),
    ("GPU %", 95, 50, 100, 5),
    ("CPU °C", 90, 50, 110, 5),
    ("GPU °C", 85, 50, 110, 5),
    ("Battery %", 20, 5, 50, 5),
    ("Idle minutes", 5, 1, 60, 1),
    ("Sample seconds", 5, 5, 30, 5),
    ("Sensor seconds", 10, 10, 60, 5),
    ("Dialogue", 1, 0, 1, 1),
    ("Position", 0, 0, 3, 1),
    ("Opacity %", 90, 50, 100, 5),
    ("Font size", 16, 12, 24, 1),
    ("Hold seconds", 4, 1, 12, 1),
    ("Typing ms", 25, 10, 80, 5),
    ("Typewriter", 1, 0, 1, 1),
    ("Quiet seconds", 15, 5, 120, 5),
    ("Personality", 0, 0, 2, 1),
    ("Fullscreen dialogue", 0, 0, 1, 1),
    ("Fullscreen warnings", 0, 0, 1, 1),
];
impl Options {
    pub fn get(&self, k: &str) -> i32 {
        if let Some(&(_, v, a, b, _)) = ROWS.iter().find(|r| r.0 == k) {
            self.0.get(k).copied().unwrap_or(v).clamp(a, b)
        } else {
            self.0.get(k).copied().unwrap_or(1).clamp(0, 1)
        }
    }
    pub fn on(&self, k: &str) -> bool {
        self.get(k) > 0
    }
    pub fn adjust(&mut self, i: usize, dir: i32) {
        let (k, _, a, b, step) = ROWS[i];
        let n = self.get(k) + dir * step;
        self.0.insert(
            k.into(),
            if b == 1 {
                1 - self.get(k)
            } else {
                n.clamp(a, b)
            },
        );
    }
}
pub fn lines() -> Map<String, Vec<String>> {
    serde_json::from_str(include_str!("../assets/dialogue.json")).unwrap()
}
pub fn important(k: &str) -> bool {
    matches!(k, "low" | "cpu_hot" | "gpu_hot" | "ram")
}
pub fn allowed(o: &Options, m: Mode, k: &str) -> bool {
    !m.hidden
        && !m.high
        && o.on("Monitoring")
        && o.on("Dialogue")
        && o.on(k)
        && (!m.full || o.on("Fullscreen dialogue") || important(k) && o.on("Fullscreen warnings"))
}
#[derive(Default)]
pub struct Engine {
    pub db: Map<String, Vec<String>>,
    pub events: Vec<(&'static str, String)>,
    states: Map<&'static str, String>,
    counts: Map<&'static str, u8>,
    history: Map<&'static str, (usize, u64)>,
    quiet: u64,
    seed: u64,
    warning_until: u64,
}
impl Engine {
    pub fn new(seed: u64) -> Self {
        Self {
            db: lines(),
            seed: seed | 1,
            ..Default::default()
        }
    }
    pub fn edge(&mut self, id: &'static str, value: String, k: &'static str) {
        if self
            .states
            .insert(id, value.clone())
            .is_some_and(|old| old != value)
            && !k.is_empty()
        {
            self.events.push((k, value))
        }
    }
    pub fn wifi(&mut self, v: String) {
        let k = if v.is_empty() {
            "wifi_off"
        } else if self.states.get("wifi").is_some_and(|w| !w.is_empty()) {
            "wifi_change"
        } else {
            "wifi_on"
        };
        self.edge("wifi", v, k)
    }
    pub fn warning(&mut self, k: &'static str, v: Option<i32>, limit: i32, unit: &str) {
        let count = self.counts.entry(k).or_default();
        if let Some(n) = v.filter(|&n| n >= limit) {
            *count = count.saturating_add(1);
            if *count == 3 {
                self.events.push((k, format!("{n}{unit}")))
            }
        } else {
            *count = 0
        }
    }
    pub fn choose(&mut self, o: &Options, m: Mode, now: u64) -> Option<(&'static str, String)> {
        let (k, value) = self
            .events
            .drain(..)
            .filter(|(k, _)| {
                allowed(o, m, k)
                    && self.history.get(*k).is_none_or(|e| now >= e.1)
                    && (now >= self.quiet || important(k) && now >= self.warning_until)
            })
            .max_by_key(|(k, _)| match *k {
                "low" | "gpu_hot" | "cpu_hot" => 4,
                "ram" => 3,
                "wifi_on" | "wifi_change" | "wifi_off" | "plug" | "unplug" => 2,
                _ => 1,
            })?;
        let options = self.db.get(k)?;
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let offset = o.get("Personality") as usize * 3;
        let mut i = offset + self.seed as usize % 3;
        if self.history.get(k).is_some_and(|e| e.0 == i) {
            i = offset + (i + 1) % 3
        }
        let cooldown = match k {
            "idle" => 900,
            "music" | "pause" => 120,
            "cpu" | "gpu" | "ram" | "cpu_hot" | "gpu_hot" => 300,
            "night" | "morning" => 14400,
            _ => 45,
        };
        self.history.insert(k, (i, now + cooldown * 1000));
        self.quiet = now + o.get("Quiet seconds") as u64 * 1000;
        if important(k) {
            self.warning_until = self.quiet;
        }
        Some((
            k,
            options.get(i)?.replace(
                "{value}",
                &value
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(32)
                    .collect::<String>(),
            ),
        ))
    }
}
pub fn animation(age: u64, n: usize, o: &Options) -> Option<(usize, u8, i32)> {
    let step = if o.on("Typewriter") {
        o.get("Typing ms") as u64
    } else {
        0
    };
    let exit = 180 + step * n as u64 + o.get("Hold seconds") as u64 * 1000;
    if age >= exit + 250 {
        return None;
    }
    let smooth = |t: f64| t * t * (3. - 2. * t);
    let enter = smooth(age.min(180) as f64 / 180.);
    let fade = smooth((exit + 250 - age).min(250) as f64 / 250.);
    Some((
        age.saturating_sub(180)
            .checked_div(step)
            .map_or(n, |i| n.min(i as usize)),
        (enter * fade * 255.) as u8,
        ((1. - enter) * 6.).round() as i32,
    ))
}
pub fn position(
    area: [i32; 4],
    anchor: (i32, i32),
    size: (i32, i32),
    pos: i32,
) -> (i32, i32, bool) {
    let [l, t, r, b] = area;
    let (x, y) = anchor;
    let (w, h) = size;
    let below = if pos >= 2 {
        y + h <= b || y - h < t
    } else {
        y - h < t && y + h <= b
    };
    let left = if pos % 2 == 0 {
        x - w >= l || x + w > r
    } else {
        x + w > r && x - w >= l
    };
    (
        (if left { x - w } else { x }).clamp(l, (r - w).max(l)),
        (if below { y } else { y - h }).clamp(t, (b - h).max(t)),
        below,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn network() {
        let mut e = Engine::new(1);
        let o = Options::default();
        let mut m = Mode::default();
        e.wifi("A".into());
        assert!(e.events.is_empty());
        e.wifi("".into());
        e.wifi("".into());
        assert_eq!(e.events.len(), 1);
        assert_eq!(e.choose(&o, m, 100).unwrap().0, "wifi_off");
        e.wifi("B".into());
        assert!(e.choose(&o, m, 500).is_none());
        e.wifi("C".into());
        assert_eq!(e.choose(&o, m, 20000).unwrap().0, "wifi_change");
        m.full = true;
        e.wifi("".into());
        assert!(e.choose(&o, m, 90000).is_none());
        m.full = false;
        assert!(e.choose(&o, m, 110000).is_none());
        e.wifi("A".into());
        assert_eq!(e.choose(&o, m, 120000).unwrap().0, "wifi_on")
    }
    #[test]
    fn power() {
        let mut e = Engine::new(3);
        for (k, id) in [("mode", "mode"), ("plug", "ac")] {
            e.edge(id, "a".into(), k);
            e.edge(id, "b".into(), k);
            e.edge(id, "b".into(), k)
        }
        assert_eq!(e.events.len(), 2);
        assert_eq!(
            e.choose(&Options::default(), Mode::default(), 1).unwrap().0,
            "plug"
        )
    }
    #[test]
    fn sensors() {
        let mut e = Engine::new(3);
        for v in [Some(99), None, Some(92), Some(95)] {
            e.warning("cpu", v, 90, "%")
        }
        assert!(e.events.is_empty());
        e.warning("cpu", Some(99), 90, "%");
        assert_eq!(e.events.len(), 1);
        assert!(e.db.values().all(|v| v.len() == 9))
    }
    #[test]
    fn timing() {
        let o = Options::default();
        assert_eq!(animation(0, 4, &o), Some((0, 0, 6)));
        assert_eq!(animation(280, 4, &o), Some((4, 255, 0)));
        assert_eq!(animation(4530, 4, &o), None);
        for x in [-990, -20] {
            for y in [5, 790] {
                let (a, b, _) = position([-1000, 0, 0, 800], (x, y), (280, 100), 0);
                assert!(a >= -1000 && a <= -280 && b >= 0 && b <= 700)
            }
        }
    }
    #[test]
    fn persistence() {
        let mut c: crate::Config = serde_json::from_str(r#"{"width":150}"#).unwrap();
        c.awareness.adjust(0, 1);
        let d: crate::Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(!d.awareness.on("Monitoring"));
        assert_eq!(d.width, 150)
    }
}
impl Engine {
    pub fn baseline(&mut self) {
        self.states.clear();
        self.counts.clear();
        self.events.clear()
    }
}
#[cfg(test)]
mod regression {
    use super::*;
    #[test]
    fn urgent_overrides_chatter() {
        let mut e = Engine::new(41);
        let mut o = Options::default();
        let mut m = Mode::default();
        e.events.push(("music", String::new()));
        assert!(e.choose(&o, m, 1).is_some());
        e.events.push(("low", "12%".into()));
        assert!(e.choose(&o, m, 2).unwrap().1.contains("12%"));
        m.full = true;
        assert!(!allowed(&o, m, "low"));
        o.0.insert("Fullscreen warnings".into(), 1);
        assert!(allowed(&o, m, "low") && !allowed(&o, m, "wifi_on"));
        m.high = true;
        assert!(!allowed(&o, m, "low"));
        m.high = false;
        m.hidden = true;
        assert!(!allowed(&o, m, "low"));
    }
    #[test]
    fn no_repeat_or_stale() {
        let mut e = Engine::new(80);
        let o = Options::default();
        let m = Mode::default();
        let mut last = String::new();
        for i in 1..20 {
            e.events.push(("usb_in", String::new()));
            let v = e.choose(&o, m, i * 50000).unwrap().1;
            assert_ne!(last, v);
            last = v;
            e.events.push(("usb_in", String::new()));
            assert!(e.choose(&o, m, i * 50000 + 16000).is_none());
        }
        e.events.push(("wake", String::new()));
        e.baseline();
        assert!(e.events.is_empty());
    }
    #[test]
    fn disabled_typing() {
        let mut o = Options::default();
        o.0.insert("Typewriter".into(), 0);
        assert_eq!(animation(180, 30, &o), Some((30, 255, 0)));
        assert!(animation(4430, 30, &o).is_none())
    }
}
