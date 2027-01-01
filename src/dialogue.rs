use crate::Mode;
use std::collections::BTreeMap as Map;
#[derive(Default, Clone, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct Options(pub Map<String, i32>);
pub const ROWS: &[(&str, i32, i32, i32, i32)] = &[
    ("Monitoring", 1, 0, 1, 1),
    ("CPU %", 90, 50, 100, 5),
    ("RAM %", 80, 50, 100, 1),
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
    ("Repeat cooldown", 15, 5, 120, 5),
    ("Personality", 0, 0, 2, 1),
    ("Fullscreen dialogue", 1, 0, 1, 1),
    ("Fullscreen warnings", 0, 0, 1, 1),
    ("Logging", 0, 0, 1, 1),
    ("CPU gap", 40, 1, 110, 1),
    ("CPU hold", 0, 0, 300, 5),
    ("CPU cooldown", 15, 0, 86400, 5),
    ("CPU recovery", 0, 0, 1, 1),
    ("RAM gap", 30, 1, 110, 1),
    ("RAM hold", 0, 0, 300, 5),
    ("RAM cooldown", 15, 0, 86400, 5),
    ("RAM recovery", 0, 0, 1, 1),
    ("GPU gap", 30, 1, 110, 1),
    ("GPU hold", 0, 0, 300, 5),
    ("GPU cooldown", 15, 0, 86400, 5),
    ("GPU recovery", 0, 0, 1, 1),
    ("CPU heat gap", 12, 1, 110, 1),
    ("CPU heat hold", 0, 0, 300, 5),
    ("CPU heat cooldown", 15, 0, 86400, 5),
    ("CPU heat recovery", 0, 0, 1, 1),
    ("GPU heat gap", 10, 1, 110, 1),
    ("GPU heat hold", 0, 0, 300, 5),
    ("GPU heat cooldown", 15, 0, 86400, 5),
    ("GPU heat recovery", 0, 0, 1, 1),
    ("Desktop idle minutes", 15, 1, 1440, 1),
    ("Fullscreen idle minutes", 45, 1, 1440, 1),
    ("Fullscreen idle", 1, 0, 1, 1),
    ("Vary idle interval", 0, 0, 1, 1),
];
pub const METRICS: [&str; 5] = ["cpu", "ram", "gpu", "cpu_hot", "gpu_hot"];
pub const RECOVER: [&str; 5] = ["cpu_ok", "ram_ok", "gpu_ok", "cpu_cool", "gpu_cool"];
pub fn metric_index(k: &str) -> Option<usize> {
    METRICS
        .iter()
        .position(|&v| v == k)
        .or_else(|| RECOVER.iter().position(|&v| v == k))
}
#[derive(Default, Clone, Copy)]
struct Alert {
    since: Option<u64>,
    latched: bool,
    announced: bool,
}
pub fn toggle_key(k: &str) -> &str {
    RECOVER
        .iter()
        .position(|v| *v == k)
        .map_or(k, |i| ROWS[25 + 4 * i].0)
}
pub fn cooldown_key(k: &str) -> String {
    if let Some(i) = METRICS.iter().position(|&v| v == k) {
        ROWS[24 + i * 4].0.to_owned()
    } else {
        format!("wait:{k}")
    }
}
impl Options {
    pub fn cooldown(&self, k: &str, pack: Option<&crate::companion::Pack>) -> i32 {
        self.0
            .get(&cooldown_key(k))
            .copied()
            .or_else(|| pack?.cooldown.get(k).map(|v| *v as i32))
            .unwrap_or_else(|| self.get("Repeat cooldown"))
            .clamp(0, 86400)
    }
    pub fn unit(&self, k: &str) -> i32 {
        match self.0.get(&format!("unit:{k}")) {
            Some(60) => 60,
            Some(3600) => 3600,
            _ => 1,
        }
    }
    pub fn change_wait(&mut self, k: &str, seconds: i32, unit: i32) {
        self.0.insert(cooldown_key(k), seconds.clamp(0, 86400));
        self.0.insert(format!("unit:{k}"), unit);
    }

    pub fn rearm(&self, i: usize) -> i32 {
        self.get(ROWS[1 + i].0) - self.get(ROWS[22 + i * 4].0)
    }
    pub fn validate_metrics(&mut self) {
        for i in 0..5 {
            let key = ROWS[22 + 4 * i].0;
            let high = self.get(ROWS[1 + i].0);
            if let Some(g) = self.0.get_mut(key) {
                *g = (*g).clamp(1, high);
            }
        }
    }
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
        let current = if i >= 22 && (i - 22) % 4 == 2 && !self.0.contains_key(k) {
            self.get("Repeat cooldown")
        } else {
            self.get(k)
        };
        let n = current + dir * step;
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
pub fn known_event(key: &str) -> bool {
    static NAMES: std::sync::OnceLock<std::collections::BTreeSet<String>> =
        std::sync::OnceLock::new();
    NAMES
        .get_or_init(|| lines().into_keys().collect())
        .contains(key)
}
pub fn important(k: &str) -> bool {
    matches!(k, "low" | "cpu_hot" | "gpu_hot" | "ram")
}
pub fn allowed(o: &Options, m: Mode, k: &str) -> bool {
    let enabled = metric_index(k)
        .is_none_or(|i| o.on(METRICS[i]) && (k == METRICS[i] || o.on(ROWS[25 + 4 * i].0)));
    enabled
        && m.profile != 3
        && (m.profile != 2
            || matches!(
                k,
                "plug"
                    | "unplug"
                    | "wifi_on"
                    | "wifi_off"
                    | "wifi_change"
                    | "online"
                    | "offline"
                    | "low"
            ))
        && (m.profile == 0 || !matches!(k, "idle" | "ambient"))
        && !m.hidden
        && (!m.mute || k == "ram")
        && o.on("Monitoring")
        && o.on("Dialogue")
        && o.on(k)
        && (k != "idle" || o.on("monitor-activity") && (!m.full || o.on("Fullscreen idle")))
        && (!m.full || o.on("Fullscreen dialogue") || important(k) && o.on("Fullscreen warnings"))
}
#[derive(Default)]
pub struct Engine {
    pub pack: Option<crate::companion::Pack>,
    pub db: Map<String, Vec<String>>,
    pub events: Vec<(&'static str, String)>,
    states: Map<&'static str, String>,
    alerts: [Alert; 5],
    history: Map<&'static str, (usize, u64)>,
    queue: Vec<(u8, &'static str, String, u64)>,
    pending: Option<(&'static str, usize)>,
    seed: u64,
    bags: [crate::idle::Bag; 4],
    custom_name: String,
    pub inactive: bool,

    pub last_event: String,
    pub decision: String,
    pub last_line: String,
    pub serial: u64,
    pub ac: AcState,
}
impl Engine {
    pub fn deferred(seed: u64) -> Self {
        Self {
            seed: seed | 1,
            ..Default::default()
        }
    }
    pub fn ensure_lines(&mut self) {
        if self.db.is_empty() {
            self.db = lines()
        }
    }
    pub fn clear_context(&mut self) {
        self.queue.retain(|v| {
            !matches!(
                v.1,
                "game"
                    | "long_game"
                    | "game_end"
                    | "typing"
                    | "full_media"
                    | "window_media"
                    | "game_media"
                    | "away"
                    | "returning"
            )
        });
    }
    pub fn clear_occasion(&mut self) {
        self.queue.retain(|v| v.1 != "occasion")
    }
    pub fn new(seed: u64) -> Self {
        Self {
            db: lines(),
            seed: seed | 1,
            ..Default::default()
        }
    }
    pub fn retain_context(&mut self, t: &crate::session::Tracker) {
        self.queue.retain(|v| t.relevant(v.1));
        self.events.retain(|v| t.relevant(v.0));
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
    // Only actual samples can rearm. Baselines and cooldown expiry cannot.
    pub fn sample(&mut self, i: usize, value: Option<i32>, now: u64, o: &Options) {
        let k = METRICS[i];
        let ok = RECOVER[i];
        let a = &mut self.alerts[i];
        let Some(n) = value else {
            a.since = None;
            self.queue.retain(|v| v.1 != k && v.1 != ok);
            return;
        };
        let unit = if i < 3 { "%" } else { " °C" };
        if n < o.get(ROWS[1 + i].0) {
            a.since = None;
            self.queue.retain(|v| v.1 != k);
            if a.latched && n <= o.rearm(i) {
                if a.announced && o.on(ROWS[25 + 4 * i].0) && o.on(k) {
                    let label = [
                        "CPU usage",
                        "Memory usage",
                        "GPU usage",
                        "CPU temperature",
                        "GPU temperature",
                    ][i];
                    self.events
                        .push((ok, format!("{label} recovered to {n}{unit}.")));
                }
                *a = Alert::default();
            }
            return;
        }
        self.queue.retain(|v| v.1 != ok);
        if !a.latched
            && now.saturating_sub(*a.since.get_or_insert(now))
                >= o.get(ROWS[23 + 4 * i].0) as u64 * 1000
        {
            a.latched = true;
            self.events.push((k, format!("{n}{unit}")));
        }
    }
    pub fn simulate(&mut self, key: &str, o: &Options, m: Mode) -> Option<(&'static str, String)> {
        let line = self.db.get(key)?.get(o.get("Personality") as usize * 3)?;
        self.serial += 1;
        self.last_event = format!("SIM {key}");
        self.decision = if m.hidden {
            "hidden"
        } else if m.full {
            "fullscreen policy"
        } else {
            "manual preview"
        }
        .into();
        (!m.hidden && !m.full).then(|| {
            (
                "test",
                format!("SIM · {}", line.replace("{value}", "Sample")),
            )
        })
    }
    pub fn pick(&mut self, k: &str, len: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let mut n = self.seed as usize % len;
        if self.history.get(k).is_some_and(|x| x.0 == n) {
            n = (n + 1) % len
        }
        if let Some((_, i)) = self.pending.as_mut() {
            *i = n
        }
        n
    }
    pub fn displayed(&mut self, k: &str, now: u64, _o: &Options) {
        if let Some((id, i)) = self.pending.take() {
            if id == k {
                if let Some(i) = METRICS.iter().position(|&v| v == k) {
                    self.alerts[i].announced = true;
                }
                self.history.insert(id, (i, now));
            }
        }
    }
    pub fn choose(&mut self, o: &Options, m: Mode, now: u64) -> Option<(&'static str, String)> {
        let v = self.next(o, m, now, None);
        if let Some((k, _)) = &v {
            self.displayed(k, now, o)
        }
        v
    }
    pub fn next(
        &mut self,
        o: &Options,
        m: Mode,
        now: u64,
        active: Option<&str>,
    ) -> Option<(&'static str, String)> {
        let pack = self.pack.as_ref();
        let disabled = |k: &str| {
            pack.is_some_and(|p| {
                p.disabled
                    .iter()
                    .any(|v| v == k || metric_index(k).is_some_and(|i| v == METRICS[i]))
            })
        };
        let cooling = |k: &str| {
            self.history
                .get(k)
                .is_some_and(|e| now.saturating_sub(e.1) < o.cooldown(k, pack) as u64 * 1000)
        };
        self.queue.retain(|(_, k, _, until)| {
            now < *until && allowed(o, m, k) && !disabled(k) && !cooling(k) && *k != "idle"
        });
        if self.events.iter().any(|e| e.0 != "idle") || !self.queue.is_empty() || active.is_some() {
            self.events.retain(|e| e.0 != "idle");
        }
        if self.events.is_empty()
            && (self.queue.is_empty()
                || active.is_some()
                    && !(matches!(active, Some("idle" | "ambient")) && important(self.queue[0].1)))
        {
            return None;
        }
        self.serial += 1;
        self.last_event = self
            .events
            .iter()
            .map(|x| x.0)
            .collect::<Vec<_>>()
            .join(", ");
        self.decision.clear();
        fn family(k: &str) -> &str {
            match k {
                "plug" | "unplug" => "ac",
                "wifi_on" | "wifi_off" | "wifi_change" => "wifi",
                "online" | "offline" => "internet",
                "music" | "pause" => "media",
                "usb_in" | "usb_out" => "usb",
                "sleep" | "wake" => "sleep",
                "morning" | "night" => "clock",
                _ => k,
            }
        }
        for (key, val) in self.events.drain(..) {
            self.queue
                .retain(|(_, k, _, _)| family(k) != family(key) && !(key == "plug" && *k == "low"));
            let reason = if m.hidden {
                "hidden"
            } else if m.mute && key != "ram" {
                "RAM saver"
            } else if !o.on("Monitoring") {
                "monitoring off"
            } else if !o.on("Dialogue") {
                "dialogue off"
            } else if !o.on(key) || disabled(key) {
                "event off"
            } else if !allowed(o, m, key) {
                if m.full {
                    "fullscreen policy"
                } else {
                    "profile"
                }
            } else if cooling(key) {
                "event cooldown"
            } else if active == Some(key) {
                "already active"
            } else {
                ""
            };
            if !reason.is_empty() {
                self.decision += &format!("{key}: {reason} ");
                continue;
            }
            let priority = match key {
                "low" | "cpu_hot" | "gpu_hot" => 5,
                "plug" | "unplug" => 4,
                "occasion" => 3,
                "ram" => 3,
                "wifi_on" | "wifi_change" | "wifi_off" | "wake" => 2,
                _ => 1,
            };
            self.queue.push((priority, key, val, now + 30000));
            self.queue.sort_by_key(|a| std::cmp::Reverse(a.0));
            if let Some(drop) = self.queue.get(5) {
                self.decision += &format!("{} queue full ", drop.1)
            }
            self.queue.truncate(5);
        }
        if self.queue.is_empty() {
            return None;
        }
        if active.is_some()
            && !(matches!(active, Some("idle" | "ambient")) && important(self.queue[0].1))
        {
            self.decision += "queued";
            return None;
        }
        let (_, k, value, _) = self.queue.remove(0);
        if self.last_event.is_empty() {
            self.last_event = k.into()
        }
        self.decision += &format!("{k} selected");
        if RECOVER.contains(&k) || k == "occasion" || k == "startup" && value.starts_with("!") {
            self.pending = Some((k, 0));
            return Some((
                k,
                if k == "startup" {
                    value[1..].to_owned()
                } else {
                    value
                },
            ));
        }
        if k == "idle" {
            use chrono::Timelike;
            let voice = o.get("Personality") as usize;
            let text = if let Some((p, lines)) = self
                .pack
                .as_ref()
                .and_then(|p| Some((p, p.lines.get("idle")?)))
                .filter(|(_, l)| !l.is_empty())
            {
                if self.custom_name != p.name {
                    self.bags[3] = Default::default();
                    self.custom_name = p.name.clone();
                }
                self.bags[3].custom(lines, &mut self.seed)
            } else {
                self.bags[voice].built_in(
                    voice,
                    chrono::Local::now().hour(),
                    self.inactive,
                    self.db.get(k)?,
                    &mut self.seed,
                )
            };
            self.pending = Some((k, 0));
            return Some((k, text));
        }
        let options = self.db.get(k)?;
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        let offset = o.get("Personality") as usize * 3;
        let mut i = offset + self.seed as usize % 3;
        if self.history.get(k).is_some_and(|e| e.0 == i) {
            i = offset + (i + 1) % 3
        }
        self.pending = Some((k, i));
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
        assert_eq!(e.choose(&o, m, 500).unwrap().0, "wifi_on");
        e.wifi("C".into());
        assert_eq!(e.choose(&o, m, 20000).unwrap().0, "wifi_change");
        let mut o = o.clone();
        o.0.insert("Fullscreen dialogue".into(), 0);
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
        let mut o = Options::default();
        o.0.insert("CPU hold".into(), 10);
        for (i, v) in [Some(99), None, Some(92), Some(95)].into_iter().enumerate() {
            e.sample(0, v, i as u64 * 5000, &o)
        }
        assert!(e.events.is_empty());
        e.sample(0, Some(99), 20000, &o);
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
        self.inactive = false;
        self.ac = AcState::default();
        self.queue.clear();
        self.states.clear();
        for a in &mut self.alerts {
            a.since = None;
        }
        self.events.clear()
    }
}
#[cfg(test)]
mod regression {
    use super::*;
    #[test]
    fn urgent_overrides_chatter() {
        let mut e = Engine::new(41);
        let o = Options::default();
        let mut m = Mode::default();
        e.events.push(("music", String::new()));
        assert!(e.choose(&o, m, 1).is_some());
        e.events.push(("low", "12%".into()));
        assert!(e.choose(&o, m, 2).unwrap().1.contains("12%"));
        let mut o = o.clone();
        o.0.insert("Fullscreen dialogue".into(), 0);
        m.full = true;
        assert!(!allowed(&o, m, "low"));
        o.0.insert("Fullscreen warnings".into(), 1);
        assert!(allowed(&o, m, "low") && !allowed(&o, m, "wifi_on"));
        m.mute = true;
        assert!(!allowed(&o, m, "low"));
        m.mute = false;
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
            assert!(e.choose(&o, m, i * 50000 + 14000).is_none());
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

#[derive(Default)]
pub struct AcState {
    pub mains: Option<bool>,
    pending: Option<(bool, u64)>,
    ignore_poll_until: u64,
    pub source: &'static str,
}
impl AcState {
    pub fn notify(&mut self, raw: u32, now: u64) {
        // GUID_ACDC_POWER_SOURCE uses 0 for AC, 1 for battery and 2 for a short-term supply.
        if raw > 1 {
            return;
        }
        let ac = raw == 0;
        if self.pending.map(|p| p.0) != Some(ac) {
            self.pending = Some((ac, now + 350))
        }
        self.ignore_poll_until = now + 2000;
    }
    pub fn sample(&mut self, status: Option<u8>, now: u64) -> Option<&'static str> {
        let ac = match self.pending {
            Some((_, until)) if now < until => return None,
            Some((ac, _)) => {
                self.pending = None;
                self.source = "notification";
                ac
            }
            None if now >= self.ignore_poll_until => {
                let v = status.filter(|v| *v <= 1)?;
                self.source = "poll";
                v == 1
            }
            _ => return None,
        };
        self.mains
            .replace(ac)
            .filter(|old| *old != ac)
            .map(|_| if ac { "plug" } else { "unplug" })
    }
}
impl Engine {
    pub fn state(&self, k: &str) -> &str {
        self.states
            .get(k)
            .map(String::as_str)
            .unwrap_or("Unavailable")
    }
    pub fn power_sample(&mut self, status: Option<u8>, now: u64) {
        if let Some(k) = self.ac.sample(status, now) {
            self.events.push((k, String::new()))
        }
    }
}
#[cfg(test)]
mod ac_tests {
    use super::*;
    #[test]
    fn source_and_cooldowns() {
        let mut e = Engine::new(8);
        let o = Options::default();
        let m = Mode::default();
        e.power_sample(Some(0), 10);
        assert!(e.events.is_empty());
        e.events.push(("music", String::new()));
        e.choose(&o, m, 20).unwrap();
        for (t, raw, k) in [(100, 0, "plug"), (1100, 1, "unplug"), (2200, 0, "plug")] {
            e.ac.notify(raw, t);
            e.ac.notify(raw, t + 10);
            e.power_sample(None, t + 200);
            assert!(e.events.is_empty());
            e.power_sample(None, t + 400);
            assert_eq!(
                e.choose(&o, m, t + 400).map(|v| v.0),
                (t < 2200).then_some(k)
            );
            e.power_sample(Some(raw as u8), t + 500);
            assert!(e.events.is_empty())
        }
        e.power_sample(Some(255), 6000);
        e.power_sample(Some(1), 6100);
        assert!(e.events.is_empty());
        e.power_sample(Some(0), 7000);
        assert!(e.choose(&o, m, 7000).is_none());
    }
    #[test]
    fn bounce_and_suppression() {
        let mut e = Engine::new(3);
        let o = Options::default();
        let mut m = Mode::default();
        e.power_sample(Some(1), 0);
        e.ac.notify(1, 100);
        e.ac.notify(0, 230);
        e.power_sample(None, 650);
        assert!(e.events.is_empty());
        e.ac.notify(2, 800);
        e.ac.notify(1, 900);
        e.power_sample(None, 1400);
        let mut o = o.clone();
        o.0.insert("Fullscreen dialogue".into(), 0);
        m.full = true;
        assert!(e.choose(&o, m, 1400).is_none());
        assert!(e.decision.contains("fullscreen"));
        m.full = false;
        e.baseline();
        e.power_sample(Some(0), 5000);
        assert!(e.choose(&o, m, 5000).is_none())
    }
}
#[cfg(test)]
mod diagnostics_tests {
    use super::*;
    #[test]
    fn simulated_previews_are_isolated() {
        let mut e = Engine::new(17);
        let o = Options::default();
        for k in lines().keys() {
            assert!(e
                .simulate(k, &o, Mode::default())
                .unwrap()
                .1
                .starts_with("SIM"));
        }
        assert!(e.history.is_empty() && e.events.is_empty() && e.ac.mains.is_none());
        assert!(!o.on("Logging"));
    }
    #[test]
    fn fullscreen_does_not_defer_events() {
        let mut e = Engine::new(17);
        let mut o = Options::default();
        o.0.insert("Fullscreen dialogue".into(), 0);
        e.events.push(("plug", String::new()));
        assert!(e
            .choose(
                &o,
                Mode {
                    full: true,
                    ..Mode::default()
                },
                1000
            )
            .is_none());
        assert!(e.decision.contains("fullscreen policy"));
        assert!(e.choose(&o, Mode::default(), 2000).is_none());
    }
}
#[test]
fn queue_and_display_clock() {
    let mut e = Engine::new(11);
    let m = Mode::default();
    let o = Options::default();
    e.events
        .extend([("plug", String::new()), ("wifi_on", "A".into())]);
    assert_eq!(e.next(&o, m, 1, None).unwrap().0, "plug");
    assert!(e.history.is_empty());
    e.displayed("plug", 1000, &o);
    assert_eq!(e.next(&o, m, 1100, None).unwrap().0, "wifi_on");
    e.events.push(("plug", String::new()));
    assert!(e.next(&o, m, 15500, None).is_none());
    e.events.push(("unplug", String::new()));
    assert!(e.next(&o, m, 15501, Some("music")).is_none());
    e.events.push(("plug", String::new()));
    assert_eq!(e.next(&o, m, 16000, None).unwrap().0, "plug");
    assert!(e.queue.is_empty());
    for k in [
        "usb_in", "music", "night", "wifi_on", "online", "mode", "low",
    ] {
        e.events.push((k, String::new()))
    }
    e.next(&o, m, 17000, Some("plug"));
    assert_eq!(e.queue.len(), 5);
    assert_eq!(e.next(&o, m, 18000, Some("idle")).unwrap().0, "low");
    assert!(e.next(&o, m, 50000, None).is_none())
}

#[cfg(test)]
mod metric_tests {
    use super::*;
    #[test]
    fn independent_latches_survive_time_and_mode_changes() {
        let o = Options::default();
        let mut e = Engine::default();
        for (i, (cpu, ram)) in [(60, 80), (90, 82), (87, 79), (90, 83)]
            .into_iter()
            .enumerate()
        {
            e.sample(0, Some(cpu), i as u64 * 60_000, &o);
            e.sample(1, Some(ram), i as u64 * 60_000, &o);
        }
        assert_eq!(
            e.events.iter().map(|x| x.0).collect::<Vec<_>>(),
            ["ram", "cpu"]
        );
        e.baseline();
        e.sample(0, None, 300000, &o);
        e.sample(0, Some(95), 310000, &o);
        e.sample(1, Some(51), 310000, &o);
        e.sample(1, Some(85), 320000, &o);
        assert!(e.events.is_empty());
        e.sample(0, Some(45), 330000, &o);
        e.sample(0, Some(90), 340000, &o);
        e.sample(1, Some(50), 340000, &o);
        e.sample(1, Some(80), 350000, &o);
        assert_eq!(
            e.events.iter().map(|x| x.0).collect::<Vec<_>>(),
            ["cpu", "ram"]
        );
    }
    #[test]
    fn recovery_only_after_display_and_explicit_opt_in() {
        let mut o = Options::default();
        let mut e = Engine::new(123);
        let m = Mode::default();
        o.0.insert("RAM recovery".into(), 1);
        o.0.insert("RAM cooldown".into(), 60);
        e.sample(1, Some(82), 0, &o);
        assert_eq!(e.choose(&o, m, 0).unwrap().0, "ram");
        e.sample(1, Some(50), 5000, &o);
        assert_eq!(e.choose(&o, m, 5000).unwrap().0, "ram_ok");
        e.sample(1, Some(82), 20000, &o);
        assert!(e.choose(&o, m, 20000).is_none());
        e.sample(1, Some(82), 70000, &o);
        assert!(e.choose(&o, m, 70000).is_none());
        e.sample(1, Some(50), 80000, &o);
        assert!(e.choose(&o, m, 80000).is_none());
        e.sample(1, Some(80), 85000, &o);
        assert_eq!(e.choose(&o, m, 85000).unwrap().0, "ram");
    }
    #[test]
    fn saved_thresholds_and_thermal_gaps() {
        let mut c = crate::Config::default();
        let o = &mut c.awareness;
        o.0.insert("RAM %".into(), 78);
        o.0.insert("CPU gap".into(), 999);
        o.0.insert("GPU heat hold".into(), 10);
        c.clamp();
        let loaded: crate::Config =
            serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        let o = loaded.awareness;
        assert_eq!(
            (o.rearm(0), o.rearm(1), o.rearm(2), o.rearm(3), o.rearm(4)),
            (0, 48, 65, 78, 75)
        );
        let mut e = Engine::default();
        for i in 2..5 {
            let high = o.get(ROWS[i + 1].0);
            for (t, v) in [
                (0, high),
                (5000, high),
                (10000, high),
                (15000, high - 1),
                (20000, high),
                (30000, o.rearm(i)),
                (35000, high),
                (45000, high),
            ] {
                e.sample(i, Some(v), t, &o);
            }
            assert_eq!(e.events.iter().filter(|x| x.0 == METRICS[i]).count(), 2);
        }
    }
}

#[cfg(test)]
mod refinement {
    use super::*;
    #[test]
    fn wait_units_persist_and_directions_stay_independent() {
        let mut o = Options::default();
        o.change_wait("plug", 7200, 3600);
        o.change_wait("wifi_on", 60, 60);
        o.change_wait("unplug", 0, 1);
        let o: Options = serde_json::from_slice(&serde_json::to_vec(&o).unwrap()).unwrap();
        assert_eq!(o.unit("plug"), 3600);
        assert_eq!(o.unit("wifi_on"), 60);
        let mut e = Engine::new(3);
        for (time, key, show) in [
            (0, "plug", true),
            (1, "wifi_on", true),
            (2, "unplug", true),
            (3, "unplug", true),
            (4, "wifi_off", true),
            (60000, "wifi_on", false),
            (60001, "wifi_on", true),
            (7199999, "plug", false),
            (7200000, "plug", true),
        ] {
            e.events.push((key, String::new()));
            assert_eq!(
                e.choose(&o, Mode::default(), time).is_some(),
                show,
                "{key} {time}"
            );
        }
    }
    #[test]
    fn custom_idle_previews_and_suppression() {
        let mut e = Engine::new(7);
        let mut o = Options::default();
        let mut pack = crate::companion::Pack::default();
        pack.name = "Example".into();
        pack.lines.insert(
            "idle".into(),
            vec!["one".into(), "two".into(), "three".into()],
        );
        pack.cooldown.insert("idle".into(), 0);
        e.pack = Some(pack);
        let m = Mode::default();
        let mut seen = std::collections::BTreeSet::new();
        for n in 0..3 {
            let state = (e.seed, e.history.clone());
            e.simulate("idle", &o, m).unwrap();
            assert_eq!(state, (e.seed, e.history.clone()));
            e.events.push(("idle", String::new()));
            assert!(seen.insert(e.choose(&o, m, n).unwrap().1));
        }
        let full = Mode { full: true, ..m };
        assert!(allowed(&o, full, "idle"));
        o.0.insert("Fullscreen idle".into(), 0);
        assert!(!allowed(&o, full, "idle") && allowed(&o, full, "low"));
        e.events.push(("idle", String::new()));
        assert!(e.choose(&o, full, 120000).is_none());
        assert!(e.choose(&o, m, 120001).is_none());
    }
    #[test]
    fn stale_queue_cannot_survive_changes() {
        let mut e = Engine::new(1);
        let o = Options::default();
        let m = Mode::default();
        e.events.push(("wifi_on", "A".into()));
        assert!(e.next(&o, m, 0, Some("music")).is_none());
        e.events.push(("wifi_off", String::new()));
        assert!(e.next(&o, m, 500, Some("music")).is_none());
        e.pack = Some(crate::companion::Pack {
            disabled: vec!["wifi_off".into()],
            ..Default::default()
        });
        assert!(e.choose(&o, m, 1000).is_none());
        e.events.push(("idle", String::new()));
        assert!(e.next(&o, m, 2000, Some("plug")).is_none());
        assert!(e.choose(&o, m, 2001).is_none());
    }
}
#[test]
fn staged_context() {
    let mut e = Engine::deferred(2);
    assert!(e.db.is_empty());
    e.ensure_lines();
    let mut o = Options::default();
    o.change_wait("game", 3600, 60);
    let m = Mode::default();
    e.events.push(("startup", "Good morning.".into()));
    assert!(e.choose(&o, m, 0).unwrap().1.contains("Good morning."));
    for (now, k, show) in [
        (1, "game", true),
        (2, "game", false),
        (3, "long_game", true),
        (4, "window_media", true),
        (5, "full_media", true),
    ] {
        e.events.push((k, String::new()));
        assert_eq!(e.choose(&o, m, now).is_some(), show);
    }
    e.events.push(("game_media", String::new()));
    e.next(&o, m, 6, Some("idle"));
    e.retain_context(&Default::default());
    assert!(e.choose(&o, m, 7).is_none());
}
