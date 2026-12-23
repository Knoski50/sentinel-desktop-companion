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
    ("Repeat cooldown", 15, 5, 120, 5),
    ("Personality", 0, 0, 2, 1),
    ("Fullscreen dialogue", 1, 0, 1, 1),
    ("Fullscreen warnings", 0, 0, 1, 1),
    ("Logging", 0, 0, 1, 1),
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
    m.profile != 3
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
        && (!m.full || o.on("Fullscreen dialogue") || important(k) && o.on("Fullscreen warnings"))
}
#[derive(Default)]
pub struct Engine {
    pub pack: Option<crate::companion::Pack>,
    pub db: Map<String, Vec<String>>,
    pub events: Vec<(&'static str, String)>,
    states: Map<&'static str, String>,
    counts: Map<&'static str, u8>,
    history: Map<&'static str, (usize, u64)>,
    queue: Vec<(u8, &'static str, String, u64)>,
    pending: Option<(&'static str, usize)>,
    seed: u64,

    pub last_event: String,
    pub decision: String,
    pub last_line: String,
    pub serial: u64,
    pub ac: AcState,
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
            self.queue.retain(|v| v.1 != k);
            *count = 0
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
    pub fn displayed(&mut self, k: &str, now: u64, o: &Options) {
        if let Some((id, i)) = self.pending.take() {
            if id == k {
                self.history.insert(
                    id,
                    (
                        i,
                        now + self
                            .pack
                            .as_ref()
                            .and_then(|p| p.cooldown.get(k))
                            .copied()
                            .unwrap_or(o.get("Repeat cooldown") as u32)
                            as u64
                            * 1000,
                    ),
                );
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
        self.queue
            .retain(|(_, k, _, until)| now < *until && allowed(o, m, k));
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
            } else if !o.on(key)
                || self
                    .pack
                    .as_ref()
                    .is_some_and(|p| p.disabled.iter().any(|v| v == key))
            {
                "event off"
            } else if !allowed(o, m, key) {
                if m.full {
                    "fullscreen policy"
                } else {
                    "profile"
                }
            } else if self.history.get(key).is_some_and(|e| now < e.1) {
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
        if k == "ambient" {
            self.pending = Some((k, 0));
            return Some((
                k,
                [
                    "Still here. Ready when you are.",
                    "Another quiet minute. Suspicious.",
                    "Standing by.",
                ][o.get("Personality") as usize]
                    .into(),
            ));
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
        self.ac = AcState::default();
        self.queue.clear();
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
