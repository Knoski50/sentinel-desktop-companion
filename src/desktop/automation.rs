use super::*;
use companion::*;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use windows_sys::Win32::{Devices::Display::*, System::Power::*};
pub const MODES: [&str; 4] = [
    "PC screen only",
    "Duplicate",
    "Extend",
    "Second screen only",
];
unsafe fn topology() -> Option<u32> {
    let (mut a, mut b, mut id) = (0, 0, 0);
    if GetDisplayConfigBufferSizes(QDC_DATABASE_CURRENT, &mut a, &mut b) != 0
        || a == 0
        || a > 512
        || b > 4096
    {
        return None;
    }
    let mut paths = vec![zeroed(); a as usize];
    let mut modes = vec![zeroed(); b as usize];
    (QueryDisplayConfig(
        QDC_DATABASE_CURRENT,
        &mut a,
        paths.as_mut_ptr(),
        &mut b,
        modes.as_mut_ptr(),
        &mut id,
    ) == 0)
        .then_some(id as u32)
}
unsafe fn project(name: &str) -> Result<&'static str, &'static str> {
    let flag = 1u32
        << MODES
            .iter()
            .position(|n| *n == name)
            .ok_or("Unknown topology")?;
    let old = topology().ok_or("Topology unavailable")?;
    if flag == old {
        return Ok("Already selected");
    }
    if SetDisplayConfig(0, null(), 0, null(), flag | SDC_VALIDATE) != 0 {
        return Err("Topology unavailable");
    }
    if SetDisplayConfig(0, null(), 0, null(), flag | SDC_APPLY) != 0 {
        return Err("Windows rejected change");
    }
    if topology() != Some(flag) {
        if matches!(old, 1 | 2 | 4 | 8) {
            SetDisplayConfig(0, null(), 0, null(), old | SDC_APPLY);
        }
        return Err("Could not confirm • recovery attempted");
    }
    Ok("Applied")
}
unsafe fn mains() -> Option<bool> {
    let mut p: SYSTEM_POWER_STATUS = zeroed();
    if GetSystemPowerStatus(&mut p) == 0 || p.ACLineStatus > 1 {
        None
    } else {
        Some(p.ACLineStatus == 1)
    }
}
#[derive(Default)]
pub struct Runner {
    keys: Vec<(i32, u64, bool)>,
    jobs: Vec<(u64, Child, u64)>,
    pub next: u64,
    pub ac_poll: u64,
    deadline: i64,
    last: u64,
    pub lock: u64,
}
impl Drop for Runner {
    fn drop(&mut self) {
        for (_, p, _) in &mut self.jobs {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}
impl Runner {
    pub unsafe fn hotkey(&mut self, h: HWND, d: &mut Data, id: i32) {
        if let Some(&(_, rule, run)) = self.keys.iter().find(|k| k.0 == id) {
            if rule == 0 {
                d.master(!run && !d.master)
            } else if let Some(i) = d.rules.iter().position(|r| r.id == rule) {
                if !run {
                    d.toggle_rule(i)
                } else if d.master && d.rules[i].enabled {
                    d.rules[i].schedule(GetTickCount64(), now());
                }
            }
            self.next = 0;
        }
        let _ = h;
    }
    unsafe fn keys(&mut self, h: HWND, d: &mut Data) {
        for (id, _, _) in self.keys.drain(..) {
            UnregisterHotKey(h, id);
        }
        d.conflicts.clear();
        let mut entries = vec![(d.emergency, 0, true), (d.toggle, 0, false)];
        for r in &d.rules {
            entries.extend([(r.toggle, r.id, false), (r.run, r.id, true)])
        }
        let mut used = 0;
        for (i, (k, r, b)) in entries.into_iter().enumerate() {
            if !(1..=26).contains(&k) {
                continue;
            }
            let id = 100 + i as i32;
            if conflict(&mut used, k)
                || RegisterHotKey(h, id, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, 64 + k as u32) == 0
            {
                d.conflicts.push((64 + k) as char)
            } else {
                self.keys.push((id, r, b))
            }
        }
        d.keys_dirty = false;
    }
    pub fn cancel(&mut self, d: &mut Data) {
        for r in &mut d.rules {
            r.due = 0;
            r.high = None
        }
        self.next = 0;
        self.deadline = 0;
        self.ac_poll = 0;
        d.ac = None;
        d.pending_test = None;
    }
    pub fn source(&mut self, d: &mut Data, ac: bool, ms: u64) {
        let old = d.ac;
        d.source(ac, ms, now());
        if old.is_some() && old != Some(ac) {
            d.log(
                "Power",
                if ac {
                    "AC connected"
                } else {
                    "AC disconnected"
                },
            )
        }
        self.next = 0;
        self.ac_poll = ms + 5000;
    }
    pub unsafe fn tick(
        &mut self,
        h: HWND,
        d: &mut Data,
        c: &mut Config,
        m: Mode,
        mon: &monitor::Monitor,
        ms: u64,
        dirty: &mut bool,
    ) {
        if ms < self.next && !d.keys_dirty && !d.changed && d.pending_test.is_none() && !mon.changed
        {
            return;
        }
        if d.keys_dirty {
            self.keys(h, d)
        }
        if d.changed {
            self.deadline = 0;
            d.save();
            d.changed = false
        }
        let t = now();
        let safe = !m.full && !m.hidden && !m.high && c.profile <= 1;
        if ms > self.last + 30000 && self.last != 0 {
            self.cancel(d)
        }
        self.last = ms;
        self.next = ms + 1000;
        if d.flush != 0 && t >= d.flush as i64 {
            d.store()
        }
        if d.wants_ac() && ms >= self.ac_poll && (m.profile != 3 || self.ac_poll == 0) {
            if let Some(ac) = mains() {
                self.source(d, ac, ms);
                self.next = ms + 1000;
            } else {
                self.ac_poll = ms + 5000
            }
        }
        if !d.wants_ac() {
            d.ac = None;
            self.ac_poll = 0
        }
        if self.deadline == 0 || t >= self.deadline {
            self.deadline = t + 60;
            let old = d.history.len();
            d.prune(t);
            if old != d.history.len() && d.persist {
                d.store()
            }
            let mut first = true;
            let mut save = false;
            for i in 0..d.reminders.len() {
                let r = &mut d.reminders[i];
                let due = r.due();
                if due == 0 {
                    continue;
                }
                if due <= t {
                    let line = format!("{}   •   {}", r.name, r.message);
                    let full = r.full;
                    r.advance(t);
                    save = true;
                    d.log("Reminder", &line);
                    d.event("reminder", ms, t, safe);
                    if first && m.profile != 3 && !m.high && !m.hidden && (!m.full || full) {
                        d.selected = Some(i);
                        d.speak = Some((if full { "urgent" } else { "reminder" }, line));
                        first = false
                    } else {
                        d.log("Suppressed", "Reminder • mode restriction or missed batch")
                    }
                    *dirty = true;
                }
                let next = d.reminders[i].due();
                if next > t {
                    self.deadline = self.deadline.min(next)
                }
            }
            if save {
                d.save()
            }
        }
        self.jobs.retain_mut(|(id, p, until)| {
            let result = match p.try_wait() {
                Ok(Some(s)) => {
                    if s.success() {
                        "Command completed"
                    } else {
                        "Command failed"
                    }
                }
                Ok(None) if ms < *until => return true,
                _ => {
                    let _ = p.kill();
                    let _ = p.wait();
                    "Command timed out"
                }
            };
            if let Some(r) = d.rules.iter_mut().find(|r| r.id == *id) {
                r.result = result.into()
            }
            d.log(
                if result == "Command completed" {
                    "Action"
                } else {
                    "Failure"
                },
                &format!("Rule {id} • {result}"),
            );
            d.save();
            false
        });
        d.suspended.clear();
        let test = d.pending_test.take();
        for i in 0..d.rules.len() {
            let r = &mut d.rules[i];
            let manual = test == Some(r.id);
            let available = match r.trigger.as_str() {
                "plug" | "unplug" => d.ac.is_some() || mon.ac_registered,
                "manual" | "fullscreen" | "desktop" | "reminder" => true,
                "wake" => m.profile != 3 && c.awareness.on("Monitoring") && !m.hidden,
                "wifi_change" | "wifi_on" | "wifi_off" => mon.available[0],
                "online" | "offline" => mon.available[1],
                "usb_in" | "usb_out" => {
                    mon.usb_registered && c.awareness.on("Monitoring") && !m.hidden
                }
                "idle" | "resumed" => {
                    c.awareness.on("monitor-activity")
                        && c.awareness.on("Monitoring")
                        && m.profile < 2
                        && !m.hidden
                        && !m.full
                }
                _ => r.metric().is_some_and(|j| mon.readings[j].is_some()),
            };
            if !available {
                d.suspended.push(r.id);
                r.high = None;
                r.due = 0
            }
            if !manual {
                if !d.master || !r.enabled || !available {
                    r.due = 0;
                    continue;
                }
                if let Some(j) = r.metric() {
                    if mon.changed {
                        r.sample(mon.readings[j], ms, t)
                    }
                }
                if r.due == 0 {
                    continue;
                }
                if r.due > ms {
                    self.next = self.next.min(r.due);
                    continue;
                }
                r.due = 0;
                if r.ac() && mains() != Some(r.trigger == "plug") {
                    r.result = "Cancelled • AC not confirmed".into();
                    continue;
                }
            }
            let id = r.id;
            if !manual
                && !match r.condition.as_str() {
                    "AC" => d.ac == Some(true),
                    "Battery" => d.ac == Some(false),
                    "Desktop" => !m.full,
                    "Fullscreen" => m.full,
                    _ => true,
                }
            {
                r.result = "Condition unmet".into();
                continue;
            }
            if !manual && feedback(&r.trigger, ms, self.lock) {
                r.result = "Loop prevented".into();
                continue;
            }
            let actions = r.actions.clone();
            r.last = t;
            let mut summary = vec![];
            for a in actions {
                let result = self.apply(d, c, m, ms, id, &a);
                if result.is_ok()
                    && matches!(
                        a.op.as_str(),
                        "Projection" | "Profile" | "Launch" | "Command"
                    )
                {
                    self.lock = ms + 5000
                }
                let msg = format!("{} • {}", a.op, result.unwrap_or_else(|e| e));
                d.log(
                    if result.is_ok() { "Action" } else { "Failure" },
                    &format!("Rule {id} • {msg}"),
                );
                summary.push(msg)
            }
            d.rules[i].result = summary.join(" | ");
            d.save();
            super::save(c);
            *dirty = true;
        }
        if self.next < ms + 1000 {
            SetTimer(h, 68, (self.next.saturating_sub(ms)).max(10) as u32, None);
        }
    }
    unsafe fn apply(
        &mut self,
        d: &mut Data,
        c: &mut Config,
        m: Mode,
        ms: u64,
        id: u64,
        a: &Action,
    ) -> Result<&'static str, &'static str> {
        let v = a.value.as_str();
        match a.op.as_str() {
            "Projection" => return project(v),
            "Profile" => {
                c.profile = PROFILES
                    .iter()
                    .position(|x| *x == v)
                    .ok_or("Unknown profile")? as u8
            }
            "Emblem" | "Dialogue skin" => {
                let emblem = a.op == "Emblem";
                let s = skin::load(v, if emblem { "emblem" } else { "dialogue" });
                if s.id != v {
                    return Err("Missing skin");
                }
                if emblem {
                    c.emblem = s.id
                } else {
                    c.dialogue_skin = s.id
                }
            }
            "Personality" => {
                if let Some(n) = ["Gamer", "Sarcastic", "Professional"]
                    .iter()
                    .position(|x| *x == v)
                {
                    d.active.clear();
                    c.awareness.0.insert("Personality".into(), n as i32);
                } else if d.packs.iter().any(|p| p.name == v) {
                    d.active = v.into()
                } else {
                    return Err("Unknown personality");
                }
            }
            "Say" | "Pulse" => {
                if c.profile == 3 || m.full || m.high || m.hidden {
                    return Err("Mode restriction");
                }
                if a.op == "Pulse" {
                    if c.profile > 1
                        || m.interval == 0
                        || !d.pulses.get("manual").is_some_and(|v| v.enabled)
                    {
                        return Err("Reaction disabled");
                    }
                    d.pulse("manual", ms)
                } else {
                    d.speak = Some(("test", v.into()))
                }
            }
            "Hide" => c.visible = false,
            "Show" => c.visible = true,
            "Launch" | "Command" => {
                let cmd = a.op == "Command";
                if cmd && !d.commands {
                    return Err("Commands disabled");
                }
                if self.jobs.iter().any(|j| j.0 == id) {
                    return Err("Already running");
                }
                let p = std::path::Path::new(v);
                if !p.is_absolute()
                    || !v.to_lowercase().ends_with(".exe")
                    || v.starts_with("\\\\")
                    || !p.is_file()
                {
                    return Err("Choose a local .exe");
                }
                let mut child = Command::new(p);
                child
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                if cmd {
                    child.creation_flags(0x08000000);
                    if !a.args.is_empty() {
                        child.raw_arg(&a.args);
                    }
                }
                let proc = child.spawn().map_err(|_| "Launch failed")?;
                if cmd {
                    self.jobs.push((id, proc, ms + 30000));
                    return Ok("Started");
                }
            }
            _ => return Err("Unknown action"),
        }
        Ok("Done")
    }
}
