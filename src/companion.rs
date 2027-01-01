use chrono::{Datelike, Days, Local, NaiveDateTime, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap as Map, fs, io::Read, path::Path};
pub fn release(data: &[u8], name: &str) -> Option<Value> {
    let j: Value = serde_json::from_slice(data).ok()?;
    let tag = j["tag_name"].as_str()?;
    if j["draft"] != false
        || j["prerelease"] != false
        || !semver::Version::parse(tag.strip_prefix('v')?)
            .ok()?
            .pre
            .is_empty()
    {
        return None;
    }
    let asset = |n: &str| {
        let mut it = j["assets"].as_array()?.iter().filter(|a| a["name"] == n);
        let a = it.next()?;
        if it.next().is_some() {
            return None;
        }
        Some((a["id"].as_u64()?, a["size"].as_u64()?))
    };
    let (id, size) = asset(name)?;
    let (hashes, l) = asset("SHA256SUMS.txt")?;
    if size == 0 || size > 33554432 || l > 8192 || l == 0 {
        return None;
    }
    Some(
        json!({"tag":tag,"date":j["published_at"].as_str()?.get(..10)?,"notes":j["body"],"size":size,"id":id,"hashes":hashes}),
    )
}
pub fn check(b: &[u8], m: &[u8], name: &str) -> bool {
    use sha2::{Digest, Sha256};
    let row = format!("{:x}  {name}", Sha256::digest(b));
    std::str::from_utf8(m).is_ok_and(|s| s.lines().any(|l| l.eq_ignore_ascii_case(&row)))
}
pub const TRIG: [&str; 22] = [
    "unplug",
    "plug",
    "low",
    "online",
    "offline",
    "wifi_change",
    "usb_in",
    "usb_out",
    "cpu",
    "ram",
    "gpu",
    "cpu_hot",
    "gpu_hot",
    "fullscreen",
    "desktop",
    "wake",
    "idle",
    "resumed",
    "reminder",
    "manual",
    "wifi_on",
    "wifi_off",
];
pub const ACTIONS: [&str; 11] = [
    "Projection",
    "Profile",
    "Emblem",
    "Dialogue skin",
    "Personality",
    "Say",
    "Pulse",
    "Show",
    "Hide",
    "Launch",
    "Command",
];
pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}
pub fn time(t: i64) -> String {
    if t == 0 {
        return "—".into();
    }
    Local
        .timestamp_opt(t, 0)
        .single()
        .map(|v| v.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}
pub fn parse(t: &str) -> Option<i64> {
    Local
        .from_local_datetime(&NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M").ok()?)
        .earliest()
        .map(|v| v.timestamp())
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Pack {
    pub name: String,
    pub author: String,
    pub description: String,
    pub heading: String,
    pub greeting: String,
    pub lines: Map<String, Vec<String>>,
    pub cooldown: Map<String, u32>,
    pub disabled: Vec<String>,
}
impl Pack {
    pub fn valid(&self) -> bool {
        use crate::dialogue::known_event;
        let text = |v: &String| v.len() <= 256 && !v.chars().any(char::is_control);
        self.name == self.name.trim()
            && !matches!(
                self.name.as_str(),
                "" | "Gamer" | "Sarcastic" | "Professional"
            )
            && [
                &self.name,
                &self.heading,
                &self.author,
                &self.description,
                &self.greeting,
            ]
            .into_iter()
            .all(text)
            && self.lines.iter().all(|(k, v)| {
                known_event(k)
                    && !v.is_empty()
                    && v.len() <= 24
                    && v.iter().all(|s| text(s) && !s.trim().is_empty())
            })
            && self
                .cooldown
                .iter()
                .all(|(k, v)| known_event(k) && *v <= 86400)
            && self.disabled.iter().all(|k| known_event(k))
    }
}
pub fn unzip(src: &Path, dest: &Path) -> Option<()> {
    if src.is_symlink() || fs::metadata(src).ok()?.len() > 16_777_216 {
        return None;
    }
    let mut z = zip::ZipArchive::new(fs::File::open(src).ok()?).ok()?;
    if z.len() == 0 || z.len() > 4 {
        return None;
    }

    for i in 0..z.len() {
        let entry = z.by_index(i).ok()?;
        let n = entry.name().to_owned();
        if !matches!(
            n.as_str(),
            "skin.json"
                | "emblem.png"
                | "thumbnail.png"
                | "glow.png"
                | "personality.json"
                | "effect.json"
                | "particle.png"
        ) || entry.unix_mode().is_some_and(|m| m & 0o170000 == 0o120000)
        {
            return None;
        }
        let cap = if n == "particle.png" {
            262144
        } else if n == "effect.json" {
            16384
        } else if n.ends_with(".json") {
            131072
        } else {
            4194304
        };
        if entry.size() > cap {
            return None;
        }
        let mut f = fs::File::create_new(dest.join(n)).ok()?;
        if std::io::copy(&mut entry.take(cap + 1), &mut f).ok()? > cap {
            return None;
        }
    }
    Some(())
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Reminder {
    pub name: String,
    pub message: String,
    pub next: i64,
    pub days: String,
    pub interval: u32,
    pub enabled: bool,
    pub full: bool,
    pub snooze: i64,
}
impl Reminder {
    pub fn due(&self) -> i64 {
        if self.snooze != 0 {
            self.snooze
        } else if self.enabled {
            self.next
        } else {
            0
        }
    }
    pub fn advance(&mut self, t: i64) {
        if self.snooze != 0 {
            self.snooze = 0;
            if self.next > t || !self.enabled {
                return;
            }
        }
        if self.interval > 0 {
            let step = self.interval as i64 * 60;
            self.next = t + step - (t - self.next).rem_euclid(step);
            return;
        }
        if !self.days.is_empty() {
            if let (Some(base), Some(today)) = (
                Local.timestamp_opt(self.next, 0).single(),
                Local.timestamp_opt(t, 0).single(),
            ) {
                for delta in 0..=14 {
                    if let Some(day) = today.date_naive().checked_add_days(Days::new(delta)) {
                        if self
                            .days
                            .contains(&day.weekday().number_from_monday().to_string())
                        {
                            if let Some(at) = Local
                                .from_local_datetime(&day.and_time(base.time()))
                                .earliest()
                            {
                                if at.timestamp() > t {
                                    self.next = at.timestamp();
                                    return;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.enabled = false
    }
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Action {
    pub op: String,
    pub value: String,
    pub args: String,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Rule {
    pub id: u64,
    pub name: String,
    pub enabled: bool,
    pub trigger: String,
    pub condition: String,
    pub delay: u32,
    pub stable: u32,
    pub cooldown: u32,
    pub threshold: i32,
    pub actions: Vec<Action>,
    pub toggle: u16,
    pub run: u16,
    pub last: i64,
    pub result: String,
    pub failed: bool,
    #[serde(skip)]
    pub due: u64,
    #[serde(skip)]
    pub high: Option<bool>,
}
impl Rule {
    pub fn new(id: u64, k: &str, n: &str, v: &str) -> Self {
        Self {
            id,
            name: n.into(),
            trigger: k.into(),
            stable: 3,
            actions: vec![Action {
                op: "Projection".into(),
                value: v.into(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }
    pub fn schedule(&mut self, ms: u64, t: i64) {
        if self.enabled
            && self.due == 0
            && t >= self.last.saturating_add(self.cooldown.max(1) as i64)
        {
            self.due = ms
                .saturating_add((self.delay as u64 + self.stable as u64) * 1000)
                .max(1)
        }
    }
    pub fn ac(&self) -> bool {
        matches!(self.trigger.as_str(), "plug" | "unplug")
    }
    pub fn metric(&self) -> Option<usize> {
        ["cpu", "ram", "gpu", "cpu_hot", "gpu_hot", "low"]
            .iter()
            .position(|s| *s == self.trigger)
    }
    pub fn sample(&mut self, v: Option<i32>, ms: u64, t: i64) {
        let Some(x) = v else {
            self.high = None;
            self.due = 0;
            return;
        };
        let b = if self.trigger == "low" {
            x <= self.threshold
        } else {
            x >= self.threshold
        };
        if !b {
            self.due = 0
        }
        if self.high.replace(b) == Some(false) && b {
            self.schedule(ms, t)
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Entry(pub i64, pub String, pub String);
#[derive(Serialize, Deserialize, Clone)]
pub struct Pulse {
    pub enabled: bool,
    pub color: u32,
    pub duration: u32,
    pub strength: u32,
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub master: bool,
    pub commands: bool,
    pub summary: u16,
    pub notices: bool,
    pub seconds: u32,
    pub notify_full: bool,
    pub indicator: bool,
    #[serde(skip)]
    pub notice: String,
    #[serde(skip)]
    pub running: Vec<u64>,
    #[serde(skip)]
    pub save_error: bool,
    pub toggle: u16,
    pub emergency: u16,
    pub rules: Vec<Rule>,
    pub reminders: Vec<Reminder>,
    pub packs: Vec<Pack>,
    pub active: String,
    pub sessions: crate::session::Options,
    pub calendar: crate::calendar::Calendar,
    pub effects: crate::effects::Library,
    pub awake: crate::awakening::Settings,
    #[serde(skip)]
    pub reaction_key: String,
    #[serde(skip)]
    last_pulse: Map<String, u64>,
    pub seasonal: crate::season::Settings,
    pub pulses: Map<String, Pulse>,
    pub persist: bool,
    pub capacity: usize,
    pub retention: i64,
    #[serde(skip)]
    pub history: Vec<Entry>,
    #[serde(skip)]
    pub ac: Option<bool>,
    #[serde(skip)]
    pub flush: u64,
    #[serde(skip)]
    pub selected: Option<usize>,
    #[serde(skip)]
    pub speak: Option<(&'static str, String)>,
    #[serde(skip)]
    pub reaction: Option<(u64, Pulse)>,
    #[serde(skip)]
    pub pending_test: Option<u64>,
    #[serde(skip)]
    pub conflicts: String,
    #[serde(skip)]
    pub suspended: Vec<u64>,
    #[serde(skip)]
    pub keys_dirty: bool,
    #[serde(skip)]
    pub changed: bool,
    #[serde(skip)]
    pub dismiss: bool,
}
impl Default for Data {
    fn default() -> Self {
        Self {
            master: false,
            commands: false,
            summary: 0,
            notices: true,
            seconds: 3,
            notify_full: false,
            indicator: false,
            notice: String::new(),
            running: vec![],
            save_error: false,
            toggle: 0,
            emergency: 0,
            rules: vec![
                Rule::new(1, "unplug", "Power outage protection", "Duplicate"),
                Rule::new(2, "plug", "Power restored", "Second screen only"),
            ],
            reminders: vec![],
            packs: vec![],
            active: String::new(),
            sessions: Default::default(),
            calendar: Default::default(),
            effects: Default::default(),
            awake: Default::default(),
            reaction_key: String::new(),
            last_pulse: Default::default(),
            seasonal: Default::default(),
            pulses: [
                "plug",
                "unplug",
                "offline",
                "online",
                "cpu_hot",
                "gpu_hot",
                "reminder",
                "manual",
                "low",
                "ram",
                "game",
                "long_game",
                "returning",
                "full_media",
                "window_media",
                "game_media",
            ]
            .into_iter()
            .map(|k| {
                (
                    k.into(),
                    Pulse {
                        enabled: true,
                        color: match k {
                            "plug" | "online" => 0x48edaa,
                            "unplug" | "offline" => 0xffa536,
                            "reminder" | "full_media" | "window_media" | "game_media"
                            | "returning" => 0x70cbff,
                            _ => 0xff4556,
                        },
                        duration: 1200,
                        strength: 65,
                    },
                )
            })
            .collect(),
            persist: false,
            capacity: 500,
            retention: 14,
            history: vec![],
            ac: None,
            flush: 0,
            selected: None,
            speak: None,
            reaction: None,
            pending_test: None,
            conflicts: String::new(),
            suspended: vec![],
            keys_dirty: true,
            changed: false,
            dismiss: false,
        }
    }
}
pub fn path(n: &str) -> std::path::PathBuf {
    crate::skin::root().with_file_name(n)
}
pub fn write<T: Serialize>(n: &str, v: &T) -> bool {
    let dest = path(n);
    let tmp = dest.with_extension("tmp");
    let _ = fs::create_dir_all(dest.parent().unwrap());
    serde_json::to_vec_pretty(v)
        .is_ok_and(|b| fs::write(&tmp, b).is_ok() && fs::rename(tmp, dest).is_ok())
}
impl Data {
    pub fn load() -> Self {
        let mut d: Self = fs::read(path("companion.json"))
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .unwrap_or_default();
        d.normalize();
        d.capacity = d.capacity.clamp(50, 5000);
        d.retention = d.retention.clamp(1, 365);
        d.packs.retain(Pack::valid);
        d.keys_dirty = true;
        if d.pack().is_none() {
            d.active.clear()
        }
        if d.persist {
            d.history = fs::read(path("history.json"))
                .ok()
                .and_then(|v| serde_json::from_slice(&v).ok())
                .unwrap_or_default();
            d.prune(now())
        }
        d
    }
    pub fn normalize(&mut self) {
        for (k, v) in Self::default().pulses {
            self.pulses.entry(k).or_insert(v);
        }
        self.effects.items.retain(|v| v.valid());
        self.effects.items.truncate(32);
        self.calendar.days.truncate(47);
        if self.calendar.days.len() < crate::calendar::DAYS.len() {
            self.calendar.days.extend(
                crate::calendar::Calendar::default()
                    .days
                    .into_iter()
                    .skip(self.calendar.days.len()),
            )
        }
        for item in &mut self.calendar.days {
            item.frequency = item.frequency.min(2)
        }
        self.awake.duration = self.awake.duration.clamp(500, 5000);
        self.awake.exit_ms = self.awake.exit_ms.clamp(100, 500);
    }
    pub fn save(&mut self) {
        self.save_error = !write("companion.json", self);
    }
    pub fn prune(&mut self, t: i64) {
        self.history.retain(|e| e.0 >= t - self.retention * 86400);
        self.history.truncate(self.capacity)
    }
    pub fn log(&mut self, cat: &str, text: &str) {
        if matches!(cat, "Action" | "Failure") {
            if !self.notice.is_empty() {
                self.notice.push_str("  /  ")
            }
            self.notice.push_str(text);
        }
        let t = now();
        self.history
            .insert(0, Entry(t, cat.into(), text.chars().take(320).collect()));
        self.prune(t);
        if self.persist && self.flush == 0 {
            self.flush = (t + 5) as u64
        }
    }
    pub fn store(&mut self) {
        if self.persist {
            write("history.json", &self.history);
        } else {
            let _ = fs::remove_file(path("history.json"));
        }
        self.flush = 0
    }
    pub fn master(&mut self, on: bool) {
        self.master = on;
        self.log(
            "Action",
            if on {
                "Automation enabled"
            } else {
                "Automation disabled"
            },
        );
        self.pending_test = None;
        for r in &mut self.rules {
            r.due = 0;
            r.high = None;
        }
        self.changed = true
    }
    pub fn toggle_rule(&mut self, i: usize) {
        let r = &mut self.rules[i];
        r.enabled = !r.enabled;
        let msg = format!(
            "Rule {} • {}",
            r.id,
            if r.enabled { "Enabled" } else { "Disabled" }
        );
        r.due = 0;
        r.high = None;
        self.log("Action", &msg);
        self.pending_test = None;
        self.changed = true
    }
    pub fn wants_ac(&self) -> bool {
        self.master
            && self
                .rules
                .iter()
                .any(|r| r.enabled && (r.ac() || matches!(r.condition.as_str(), "AC" | "Battery")))
    }
    pub fn source(&mut self, ac: bool, ms: u64, t: i64) {
        if self.ac.replace(ac).is_some_and(|old| old != ac) && self.master {
            for r in &mut self.rules {
                if r.ac() {
                    if (r.trigger == "plug") == ac {
                        r.schedule(ms, t)
                    } else {
                        r.due = 0
                    }
                }
            }
        }
    }
    pub fn event(&mut self, k: &str, ms: u64, t: i64, safe: bool) {
        self.log("Event", k);
        if safe {
            self.pulse(k, ms)
        }
        if self.master {
            for r in &mut self.rules {
                if matches!(
                    (k, r.trigger.as_str()),
                    ("online", "offline")
                        | ("offline", "online")
                        | ("fullscreen", "desktop")
                        | ("desktop", "fullscreen")
                        | ("usb_in", "usb_out")
                        | ("usb_out", "usb_in")
                        | ("idle", "resumed")
                        | ("resumed", "idle")
                        | ("wifi_off", "wifi_on" | "wifi_change")
                        | ("wifi_on", "wifi_off")
                ) {
                    r.due = 0
                }
                if r.trigger == k && !r.ac() && r.metric().is_none() {
                    r.schedule(ms, t)
                }
            }
        }
    }
    pub fn pulse(&mut self, k: &str, ms: u64) {
        if let Some(v) = self.pulses.get(k).filter(|p| p.enabled) {
            let wait = self.awake.cooldown.get(k).copied().unwrap_or(0) as u64 * 1000;
            if self
                .last_pulse
                .get(k)
                .is_some_and(|last| ms.saturating_sub(*last) < wait)
            {
                return;
            }
            self.last_pulse.insert(k.into(), ms);
            self.reaction_key = k.into();
            self.reaction = Some((ms, v.clone()))
        }
    }
    pub fn pack(&self) -> Option<&Pack> {
        self.packs.iter().find(|p| p.name == self.active)
    }
    pub fn imports(&mut self) -> usize {
        let base = path("Import");
        let mut n = 0;
        if let Ok(items) = fs::read_dir(&base) {
            for i in items.flatten().take(32) {
                let mut dir = i.path();
                let temp = base.join(format!(".extract-{}-{n}", std::process::id()));
                let archive = dir.extension().is_some_and(|x| x == "zip");
                if archive {
                    if !crate::skin::plain(&dir) || fs::create_dir(&temp).is_err() {
                        continue;
                    }
                    if unzip(&dir, &temp).is_none() {
                        let _ = fs::remove_dir_all(&temp);
                        continue;
                    }
                    dir = temp.clone()
                }
                let f = dir.join("personality.json");
                if dir.join("effect.json").is_file() {
                    if crate::effects::import(&dir, &mut self.effects.items).is_some() {
                        n += 1
                    }
                } else if f.is_file()
                    && !f.is_symlink()
                    && !dir.is_symlink()
                    && fs::read_dir(&dir).is_ok_and(|v| v.count() == 1)
                    && fs::metadata(&f).is_ok_and(|m| m.len() <= 131072)
                {
                    if let Some(p) = fs::read(f)
                        .ok()
                        .and_then(|v| serde_json::from_slice::<Pack>(&v).ok())
                        .filter(|p| p.valid() && !self.packs.iter().any(|a| a.name == p.name))
                    {
                        self.packs.push(p);
                        n += 1
                    }
                } else if archive && crate::skin::package(&dir).is_some() {
                    n += crate::skin::import()
                }
                if archive {
                    let _ = fs::remove_dir_all(temp);
                }
            }
        }
        n += crate::skin::import();
        self.save();
        n
    }
}

pub fn conflict(keys: &mut u32, k: u8) -> bool {
    if !(1..=26).contains(&k) {
        return true;
    }
    let old = *keys;
    *keys |= 1 << k;
    *keys == old
}
pub fn feedback(k: &str, ms: u64, lock: u64) -> bool {
    ms < lock && matches!(k, "desktop" | "fullscreen")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_power_and_reversal() {
        let mut d = Data::default();
        assert!(!d.master && !d.commands && d.rules.iter().all(|r| !r.enabled));
        d.master(true);
        d.toggle_rule(0);
        d.toggle_rule(1);
        d.source(true, 10, 100);
        assert_eq!(d.rules[1].due, 0);
        d.source(false, 100, 100);
        assert_eq!(d.rules[0].due, 3100);
        d.source(false, 400, 101);
        assert_eq!(d.rules[0].due, 3100);
        d.source(true, 3099, 103);
        assert_eq!(d.rules[0].due, 0);
        assert_eq!(d.rules[1].due, 6099);
        d.source(false, 5000, 105);
        assert_eq!(d.rules[1].due, 0);
        assert_eq!(d.rules[0].due, 8000);
    }
    #[test]
    fn switches_cancel_without_replay() {
        let mut d = Data::default();
        d.master(true);
        d.toggle_rule(0);
        d.source(true, 100, 11);
        d.source(false, 200, 12);
        d.toggle_rule(0);
        assert_eq!(d.rules[0].due, 0);
        d.toggle_rule(1);
        assert!(!d.rules[0].enabled);
        d.source(true, 300, 13);
        assert!(d.rules[1].due > 0);
        d.master(false);
        d.master(true);
        d.source(true, 400, 14);
        assert!(d.rules.iter().all(|r| r.due == 0))
    }
    #[test]
    fn threshold_and_delay() {
        let mut r = Rule {
            enabled: true,
            trigger: "ram".into(),
            threshold: 70,
            stable: 1,
            delay: 2,
            ..Default::default()
        };
        r.sample(Some(40), 1, 2);
        r.sample(Some(70), 2, 3);
        assert_eq!(r.due, 3002);
        r.sample(Some(69), 3, 4);
        assert_eq!(r.due, 0);
        r.sample(Some(80), 4, 5);
        r.sample(None, 5, 6);
        assert_eq!(r.due, 0)
    }
    #[test]
    fn shortcuts_and_feedback() {
        let mut seen = 0;
        assert!(!conflict(&mut seen, 26));
        assert!(conflict(&mut seen, 26));
        assert!(!conflict(&mut seen, 1));
        assert!(feedback("fullscreen", 20, 90));
        assert!(!feedback("desktop", 90, 90));
        assert!(!feedback("plug", 20, 90));
    }
    #[test]
    fn missed_interval_and_weekdays() {
        let mut r = Reminder {
            enabled: true,
            next: 100,
            interval: 5,
            ..Default::default()
        };
        r.advance(999);
        assert_eq!(r.due(), 1000);
        r.interval = 0;
        r.advance(1000);
        assert_eq!(r.due(), 0);
        r.snooze = 1300;
        r.advance(1300);
        assert_eq!(r.due(), 0);
        r.enabled = true;
        r.days = "1".into();
        r.next = parse("2026-02-06 10:00").unwrap();
        r.advance(r.next);
        assert_eq!(time(r.due()), "2026-02-09 10:00");
    }
    #[test]
    fn packs_are_declarative() {
        assert!(serde_json::from_str::<Pack>(r#"{"name":"x","command":"foo"}"#).is_err());
        let mut p = Pack {
            name: "Demo".into(),
            ..Default::default()
        };
        p.lines.insert("plug".into(), vec!["Hi".into()]);
        assert!(p.valid());
        p.lines.insert("bogus".into(), vec![]);
        assert!(!p.valid());
    }
    #[test]
    fn reject_traversal() {
        use std::io::Write;
        let root =
            std::env::temp_dir().join(format!("sentinel-zip-{}-{}", std::process::id(), now()));
        fs::create_dir(&root).unwrap();
        let file = root.join("a.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&file).unwrap());
        z.start_file("../escape", zip::write::FileOptions::default())
            .unwrap();
        z.write_all(b"invalid").unwrap();
        drop(z.finish().unwrap());
        assert!(unzip(&file, &root).is_none());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn bounded_retention_and_upgrade() {
        let mut d = Data {
            capacity: 2,
            retention: 1,
            ..Default::default()
        };
        for _ in 0..4 {
            d.log("Event", "plug")
        }
        assert_eq!(d.history.len(), 2);
        d.prune(now() + 86401);
        assert!(d.history.is_empty());
        d.toggle_rule(1);
        d.rules[1].due = 400;
        d.reminders.push(Reminder {
            next: 30,
            ..Default::default()
        });
        let b: Data = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(b.rules[1].enabled);
        assert_eq!(b.rules[1].due, 0);
        assert_eq!(b.reminders[0].next, 30);
    }
    #[test]
    fn discover_stable_and_verify() {
        let name = "Sentinel-Setup-x64.exe";
        let mut j = json!({"tag_name":"v0.3.1","draft":false,"prerelease":false,"published_at":"2026-01-11","assets":[{"name":name,"size":3,"id":5},{"name":"SHA256SUMS.txt","size":90,"id":8}]});
        let parse = |v: &Value| release(v.to_string().as_bytes(), name);
        assert_eq!(parse(&j).unwrap()["id"], 5);
        j["prerelease"] = json!(true);
        assert!(parse(&j).is_none());
        j["prerelease"] = json!(false);
        j["assets"][0]["name"] = json!("Other.exe");
        assert!(parse(&j).is_none());
        let sum=b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  Sentinel-Setup-x64.exe\r\n";
        assert!(check(b"abc", sum, name));
        assert!(!check(b"bad", sum, name));
    }
}

// Legacy values 1..26 are Ctrl+Shift+A..Z. New bindings store MOD_* above the VK.
pub fn binding(k: u16) -> (u32, u32) {
    if (1..=26).contains(&k) {
        (6, 64 + k as u32)
    } else {
        ((k >> 8) as u32, (k & 255) as u32)
    }
}
pub fn shortcut_name(k: u16) -> String {
    if k == 0 {
        return "None".into();
    }
    let (m, v) = binding(k);
    let mut s = String::new();
    for (mask, name) in [(2, "Ctrl+"), (1, "Alt+"), (4, "Shift+"), (8, "Win+")] {
        if m & mask != 0 {
            s.push_str(name)
        }
    }
    s + &match v {
        112..=122 => format!("F{}", v - 111),
        48..=57 | 65..=90 => (v as u8 as char).to_string(),
        _ => "?".into(),
    }
}
pub fn shortcut_code(s: &str) -> Option<u16> {
    let t = s.trim().to_ascii_uppercase();
    if t == "NONE" || t.is_empty() {
        return Some(0);
    }
    let mut parts = t.split('+').map(str::trim);
    let k = parts.next_back()?;
    let mut m = 0;
    for p in parts {
        m |= match p {
            "CTRL" => 2,
            "ALT" => 1,
            "SHIFT" => 4,
            "WIN" => 8,
            _ => return None,
        }
    }
    let v = match k.as_bytes() {
        [v @ (b'A'..=b'Z' | b'0'..=b'9')] => *v as u16,
        _ => {
            let n = k.strip_prefix('F')?.parse::<u16>().ok()?;
            if !(1..=11).contains(&n) {
                return None;
            }
            111 + n
        }
    };
    if m == 0 && v < 112 {
        return None;
    }
    Some(m << 8 | v)
}
impl Data {
    pub fn state(&self, r: &Rule) -> &'static str {
        if self.running.contains(&r.id) {
            "Executing"
        } else if !self.master || !r.enabled {
            "Disabled"
        } else if r.due != 0 {
            "Waiting for stability"
        } else if self.suspended.contains(&r.id) {
            "Suspended"
        } else if r.failed {
            "Failed"
        } else {
            "Armed"
        }
    }
    pub fn status(&self) -> &'static str {
        if !self.running.is_empty() {
            return "Executing";
        }
        if !self.master {
            return "Disabled";
        }
        let mut suspended = false;
        let mut failed = false;
        for r in &self.rules {
            match self.state(r) {
                "Waiting for stability" => return "Waiting for stability",
                "Suspended" => suspended = true,
                "Failed" => failed = true,
                _ => {}
            }
        }
        if failed {
            "Failed"
        } else if suspended {
            "Suspended"
        } else {
            "Armed"
        }
    }
}
#[test]
fn compatibility32() {
    let mut d:Data=serde_json::from_str(r#"{"toggle":1,"rules":[{"id":1,"enabled":true,"actions":[{"op":"Profile","value":"Eco"}]}]}"#).unwrap();
    assert_eq!(shortcut_name(d.toggle), "Ctrl+Shift+A");
    assert_eq!(binding(shortcut_code("Ctrl+Shift+A").unwrap()), binding(1));
    for name in ["Alt+F3", "Win+Ctrl+7", "Shift+F11"] {
        let n = shortcut_code(name).unwrap();
        assert_eq!(shortcut_code(&shortcut_name(n)), Some(n))
    }
    assert!(shortcut_code("Q").is_none());
    assert!(shortcut_code("F12").is_none());
    assert_eq!(d.rules[0].actions[0].value, "Eco");
    d.notices = false;
    d.master(true);
    assert_eq!(d.status(), "Armed");
    d.rules[0].due = 10;
    assert_eq!(d.status(), "Waiting for stability");
    d.toggle_rule(0);
    assert_eq!(d.history.len(), 2);
    assert_eq!(d.rules[0].due, 0);
}

pub fn profile_target(name: &str) -> Option<u8> {
    match name {
        "Full Awareness" | "Active" => Some(0),
        "Balanced" => Some(1),
        "Eco" => Some(2),
        "Silent" => Some(3),
        _ => None,
    }
}
#[test]
fn legacy_targets_and_status() {
    for (i, name) in ["Full Awareness", "Balanced", "Eco", "Silent"]
        .iter()
        .enumerate()
    {
        assert_eq!(profile_target(name), Some(i as u8))
    }
    assert_eq!(profile_target("Active"), Some(0));
    assert_eq!(profile_target("unknown"), None);
    let mut d = Data::default();
    d.master(true);
    d.toggle_rule(0);
    d.rules[0].failed = true;
    assert_eq!(d.status(), "Failed");
    d.suspended.push(1);
    assert_eq!(d.status(), "Suspended");
    d.running.push(1);
    assert_eq!(d.status(), "Executing");
    d.running.clear();
    d.master(false);
    assert_eq!(d.status(), "Disabled");
}
#[test]
fn upgrade_awakening() {
    let mut data: Data =
        serde_json::from_str(r#"{"master":true,"pulses":{},"commands":true}"#).unwrap();
    data.normalize();
    assert!(data.master && data.commands && data.pulses.contains_key("game"));
    data.calendar.days[0].date = "01-28".into();
    data.sessions.minutes[0] = 12;
    data.awake.enabled = false;
    let next: Data = serde_json::from_slice(&serde_json::to_vec(&data).unwrap()).unwrap();
    assert_eq!(next.sessions.minutes[0], 12);
    assert!(!next.awake.enabled);
    assert_eq!(next.calendar.days[0].date, "01-28");
}
