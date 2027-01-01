mod controls;
use super::super::automation::MODES;
use super::*;
use sentinel::companion::*;
const CATS: [&str; 9] = [
    "All",
    "Event",
    "Dialogue",
    "Suppressed",
    "Action",
    "Failure",
    "Reminder",
    "Power",
    "Simulation",
];
const CONDITIONS: [&str; 5] = ["", "AC", "Battery", "Desktop", "Fullscreen"];
#[derive(Default)]
pub(super) struct Editor {
    tab: usize,
    pub detail: bool,
    pub seasons: bool,
    pub input: Option<(HWND, String)>,
    search: String,
    cat: usize,
    rule: usize,
    action: usize,
    rem: usize,
    pack: usize,
    event: usize,
    pulse: usize,
    occasion: usize,
    effect: usize,
}
fn step(n: usize, z: i32, len: usize) -> usize {
    (n as i32 + z).rem_euclid(len.max(1) as i32) as usize
}
fn key(k: u16) -> String {
    shortcut_name(k)
}
pub(super) unsafe fn choose(h: HWND, list: &[&str]) -> Option<usize> {
    let menu = CreatePopupMenu();
    for (i, v) in list.iter().enumerate() {
        AppendMenuW(
            menu,
            0,
            i + 1,
            wide(if v.is_empty() { "None" } else { v }).as_ptr(),
        );
    }
    let mut pt = zeroed();
    GetCursorPos(&mut pt);
    let n = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        h,
        null(),
    );
    DestroyMenu(menu);
    (n as usize).checked_sub(1)
}
impl Editor {
    pub(super) unsafe fn draw(
        &self,
        b: &mut Canvas,
        d: &Data,
        page: usize,
        x: i32,
        y: &mut i32,
        w: i32,
        events: &[String],
    ) {
        if matches!(page, 2 | 11 | 13) {
            return self.options(b, d, page, x, y, w);
        }
        let top = *y;
        let mut left = top;
        let lx = x;
        let lw = (w / 3).min(220);
        let split = matches!(page, 1 | 3 | 9 | 10);
        let (x, w) = if split {
            (x + lw + 12, w - lw - 12)
        } else {
            (x, w)
        };
        macro_rules! item {
            ($id:expr,$title:expr,$on:expr) => {{
                b.button((lx, left, lw, 32), $id, $title, $on);
                left += 37;
            }};
        }
        macro_rules! row {
            ($k:expr,$t:expr,$v:expr) => {{
                let v = $v.to_string();
                let key = concat!("ex", $k);
                if matches!(
                    $k,
                    "trigger"
                        | "season"
                        | "again"
                        | "hemi"
                        | "condition"
                        | "action"
                        | "op"
                        | "mode"
                        | "event"
                        | "cat"
                        | "toggle"
                        | "run"
                        | "all"
                        | "stop"
                        | "summary"
                ) {
                    let a = (x, *y, w, 32);
                    b.tile(a, key, false);
                    b.text($t, x + 9, *y + 5, w / 2 - 10, 13, DIM, false, 0);
                    b.text(
                        &format!("{}  ›", v),
                        x + w / 2 - 6,
                        *y + 5,
                        w / 2,
                        13,
                        WHITE,
                        true,
                        DT_RIGHT,
                    );
                    *y += 37;
                } else {
                    b.row(x, y, w, key, $t, &v)
                }
            }};
        }
        macro_rules! btn {
            ($k:expr,$t:expr) => {{
                b.button((x, *y, w, 32), $k, $t, false);
                *y += 37
            }};
        }
        macro_rules! line {
            ($t:expr) => {{
                b.text($t, x, *y, w, 14, DIM, false, 0);
                *y += 26
            }};
        }
        macro_rules! sec {
            ($t:expr) => {
                b.section(x, y, w, $t)
            };
        }
        match page {
            12 => {
                let s = &d.seasonal;
                sec!("Seasonal Effects");
                row!("flakes", "Enable seasonal effects", yes(s.enabled));
                row!("season", "Season", season::NAMES[s.season.min(4)]);
                row!(
                    "hemi",
                    "Hemisphere",
                    if s.south { "Southern" } else { "Northern" }
                );
                row!(
                    "amount",
                    "Intensity",
                    format!("{}%  ·  {}", s.intensity, s.count())
                );
                row!("length", "Duration", format!("{} seconds", s.seconds));
                row!(
                    "again",
                    "Overlapping events",
                    if s.restart {
                        "Restart"
                    } else {
                        "Finish current"
                    }
                );
                btn!("exsnowtest", "Preview effect");
                line!("Preview requires Active mode with animation enabled.");
                sec!("Trigger on alerts and displayed dialogue");
                for k in events
                    .iter()
                    .map(String::as_str)
                    .chain(["ambient", "reminder", "test"])
                {
                    let name = match k {
                        "test" => "Preview, greeting and custom speech".into(),
                        "ambient" => "Standby dialogue".into(),
                        _ => k.replace('_', " "),
                    };
                    b.row(
                        x,
                        y,
                        w,
                        &format!("exfx{k}"),
                        &name,
                        yes(!s.muted.iter().any(|a| a == k)),
                    );
                }
            }

            1 => {
                for (i, k) in d.pulses.keys().enumerate() {
                    item!(&format!("exrx{i}"), &k.replace('_', " "), self.pulse == i)
                }
                if let Some((k, p)) = d.pulses.iter().nth(self.pulse) {
                    sec!(&format!("{k}  /  Reaction"));
                    row!("on", "Enabled", yes(p.enabled));
                    row!("dur", "Duration • ms", p.duration);
                    row!("strength", "Intensity • %", p.strength);
                    btn!("excolor", &format!("Glow color   #{:06X}", p.color));
                    btn!(
                        "exzWait",
                        &format!("Cooldown   {} s", d.awake.cooldown.get(k).unwrap_or(&0))
                    );
                    btn!("exzDemo", "Preview reaction");
                }
            }
            3 => {
                item!("exnewpack", "+ Personality", false);
                item!("import", "Import", false);
                for (i, p) in d.packs.iter().enumerate() {
                    item!(&format!("expk{i}"), &p.name, i == self.pack)
                }
                if let Some(p) = d.packs.get(self.pack) {
                    btn!(
                        "exuse",
                        if d.active == p.name {
                            "Active personality"
                        } else {
                            "Use personality"
                        }
                    );
                    for (id, t, s) in [
                        ("expname", "Name", &p.name),
                        ("exauthor", "Author", &p.author),
                        ("exdescription", "Description", &p.description),
                        ("exheading", "Heading", &p.heading),
                        ("exgreeting", "Greeting", &p.greeting),
                    ] {
                        btn!(id, &format!("{t}   •   {s}"))
                    }
                    let k = &events[self.event];
                    row!("event", "Event", k);
                    row!("allow", "Enabled", yes(!p.disabled.contains(k)));
                    line!("Use | between responses. Example: Ready at {time}.");
                    btn!(
                        "exlines",
                        &p.lines
                            .get(k)
                            .map(|a| a.join(" | "))
                            .unwrap_or("Add responses".into())
                    );
                    row!(
                        "cool",
                        "Cooldown • seconds",
                        p.cooldown
                            .get(k)
                            .map(|v| v.to_string())
                            .unwrap_or("Inherit".into())
                    );
                    btn!("expreview", "Preview response");
                    btn!("exexport", "Export personality.json");
                    btn!("exdrop", "Remove personality");
                }
            }
            7 => {
                sec!("Automation feedback");
                row!("notices", "Status notifications", yes(d.notices));
                row!("seconds", "Duration in seconds", d.seconds);
                row!("nf", "Show during fullscreen", yes(d.notify_full));
                row!("dot", "Emblem indicator", yes(d.indicator));
            }
            6 => btn!("cancel", "Cancel transfer"),
            8 => {
                row!("cat", "Activity", CATS[self.cat]);
                btn!("exsearch", &format!("Search   •   {}", self.search));
                row!("persist", "Save history locally", yes(d.persist));
                row!("days", "Retention • days", d.retention);
                row!("limit", "Maximum entries", d.capacity);
                btn!("exout", "Export history-export.json");
                btn!("exclear", "Clear history");
                sec!("Recent activity");
                let q = self.search.to_lowercase();
                for Entry(t, k, s) in &d.history {
                    if (self.cat == 0 || CATS[self.cat] == k) && s.to_lowercase().contains(&q) {
                        if *y > b.height() {
                            *y += 66;
                            continue;
                        }
                        line!(&format!("{}    /    {k}", time(*t)));
                        b.text(s, x, *y, w, 15, WHITE, false, 0);
                        *y += 40;
                    }
                }
            }
            9 => {
                item!("exnewrem", "+ Reminder", false);
                if d.selected.is_some() {
                    item!("exsnooze", "Snooze 5 min", false);
                    item!("exdismiss", "Dismiss", false);
                }
                for (i, r) in d.reminders.iter().enumerate() {
                    item!(
                        &format!("exrem{i}"),
                        &format!("{} {}", if r.enabled { "●" } else { "○" }, r.name),
                        i == self.rem
                    );
                    b.text(&time(r.due()), lx + 6, left, lw - 6, 12, DIM, false, 0);
                    left += 24;
                }
                if let Some(r) = d.reminders.get(self.rem) {
                    sec!("Schedule   /   local time");
                    row!("enable", "Enabled", yes(r.enabled));
                    btn!("exname", &format!("Name   •   {}", r.name));
                    btn!("exmessage", &format!("Message   •   {}", r.message));
                    btn!("exdate", &format!("Date and time   •   {}", time(r.next)));
                    line!("Mon–Sun = 1–7  •  Blank = once");
                    btn!("exweek", &format!("Weekdays   •   {}", r.days));
                    btn!(
                        "exinterval",
                        &format!("Interval  •  {} min (0 = off)", r.interval)
                    );
                    row!("full", "Allow in fullscreen", yes(r.full));
                    btn!("exdelete", "Delete reminder");
                }
            }
            10 => {
                item!(
                    "exmaster",
                    &format!("Master  •  {}", yes(d.master)),
                    d.master
                );
                item!("exnew", "+ Rule", false);
                if !d.rules.is_empty() {
                    item!("extest", "Test selected", false);
                }
                for (i, r) in d.rules.iter().enumerate() {
                    b.button(
                        (lx, left, lw - 46, 32),
                        &format!("exrule{i}"),
                        &r.name,
                        i == self.rule,
                    );
                    b.button(
                        (lx + lw - 43, left, 43, 32),
                        &format!("exswitch{i}"),
                        yes(r.enabled),
                        r.enabled,
                    );
                    left += 34;
                    b.text(
                        d.state(r),
                        lx + 5,
                        left,
                        lw - 6,
                        12,
                        if r.failed { RED } else { DIM },
                        false,
                        0,
                    );
                    left += 25;
                }
                sec!(&format!("Automation   /   {}", d.status()));
                let col = w / 3;
                for (i, name) in ["Trigger", "Actions", "Shortcuts"].iter().enumerate() {
                    b.button(
                        (x + i as i32 * col, *y, col - 4, 33),
                        &format!("extab{i}"),
                        name,
                        self.tab == i,
                    )
                }
                *y += 39;
                if let Some(r) = d.rules.get(self.rule) {
                    if self.tab == 0 {
                        sec!(&format!("Rule {}   /   {}", r.id, r.name));
                        if d.suspended.contains(&r.id) {
                            line!(
                            "Trigger unavailable with current sensor, monitor or profile settings."
                        )
                        }
                        btn!("exrname", &r.name);
                        let label = match r.trigger.as_str() {
                            "unplug" => "AC disconnected",
                            "plug" => "AC connected",
                            "low" => "Low battery",
                            "wifi_change" => "Wi-Fi changed",
                            "usb_in" => "USB connected",
                            "usb_out" => "USB removed",
                            "desktop" => "Exit fullscreen",
                            "fullscreen" => "Enter fullscreen",
                            "cpu_hot" => "CPU temperature",
                            "gpu_hot" => "GPU temperature",
                            "wifi_on" => "Wi-Fi connected",
                            "wifi_off" => "Wi-Fi lost",
                            s => s,
                        };
                        row!("trigger", "Trigger", label);
                        if r.metric().is_some() {
                            row!("threshold", "Threshold • % or °C", r.threshold)
                        }
                        row!(
                            "condition",
                            "Condition",
                            if r.condition.is_empty() {
                                "None"
                            } else {
                                &r.condition
                            }
                        );
                        row!("stable", "Continuous state • seconds", r.stable);
                        row!("delay", "Extra delay • seconds", r.delay);
                        row!("wait", "Cooldown • seconds", r.cooldown);
                        btn!("exremove", "Remove rule");
                    } else if self.tab == 1 {
                        if let Some(a) = r.actions.get(self.action) {
                            row!(
                                "action",
                                "Action",
                                format!("{} / {}", self.action + 1, r.actions.len())
                            );
                            row!("op", "Operation", a.op);
                            match a.op.as_str() {
                                "Projection" | "Profile" => row!("mode", "Target", a.value),
                                "Show" | "Hide" | "Pulse" => {}
                                _ => {
                                    line!(match a.op.as_str() {
                                        "Launch" | "Command" => "Absolute local .exe path",
                                        "Say" => "Dialogue message",
                                        "Personality" => "Personality name",
                                        _ => "Skin ID",
                                    });
                                    btn!("exvalue", &format!("Edit   •   {}", a.value));
                                    if a.op == "Command" {
                                        btn!(
                                            "exargs",
                                            "Edit arguments   •   stored locally in plain text"
                                        )
                                    }
                                }
                            }
                            if r.actions.len() > 1 {
                                btn!("exminus", "Remove this action")
                            }
                        }
                        btn!("explus", "Add action");
                        line!(&format!("Last run  •  {}", time(r.last)));
                        for v in r.result.split(" | ") {
                            line!(v)
                        }
                    } else {
                        row!("toggle", "Toggle this rule", key(r.toggle));
                        row!("run", "Run this rule", key(r.run));
                    }
                }
                if self.tab == 2 {
                    sec!("Global shortcuts and permissions");
                    row!("summary", "Status summary", key(d.summary));
                    row!("all", "Toggle automation", key(d.toggle));
                    row!("stop", "Emergency disable", key(d.emergency));
                    row!("commands", "Permit local commands", yes(d.commands));
                    if !d.conflicts.is_empty() {
                        line!(&format!("Unavailable shortcuts   •   {}", d.conflicts))
                    }
                }
            }
            _ => {}
        }
        *y = (*y).max(left);
    }
    pub(super) unsafe fn close(&mut self) {
        if let Some((h, _)) = self.input.take() {
            DestroyWindow(h);
        }
    }
    pub(super) unsafe fn change(
        &mut self,
        h: HWND,
        k: &str,
        z: i32,
        d: &mut Data,
        events: &[String],
        input: Option<String>,
    ) -> String {
        if let Some(key) = k.strip_prefix('z') {
            return self.customize(h, key, d, events, input);
        }
        let mut note = String::new();
        macro_rules! edit {
            ($v:expr) => {
                if let Some(s) = input {
                    $v = s
                } else {
                    self.open(h, k, &$v.clone());
                    return "Unsaved • Enter to save   /   Esc to cancel".into();
                }
            };
        }
        let idx = |i: usize| k[i..].parse::<usize>().unwrap();
        let adjust = |v: u32, max: i32| (v as i32 + z).clamp(0, max) as u32;
        if matches!(k, "toggle" | "run" | "all" | "stop" | "summary") {
            let slot = match k {
                "all" => &mut d.toggle,
                "stop" => &mut d.emergency,
                "summary" => &mut d.summary,
                "run" => &mut d.rules[self.rule].run,
                _ => &mut d.rules[self.rule].toggle,
            };
            let Some(s) = input else {
                self.open(h, k, &key(*slot));
                return "Unsaved • Ctrl+Alt+K, Alt+F5 or None • Enter to save".into();
            };
            let Some(v) = shortcut_code(&s) else {
                return "Invalid shortcut • use Ctrl, Shift, Alt or Win with A–Z, 0–9 or F1–F11"
                    .into();
            };
            *slot = v;
            d.keys_dirty = true;
            return "Saved".into();
        }
        macro_rules! pick {
            ($list:expr) => {{
                let Some(i) = choose(h, $list) else {
                    return String::new();
                };
                i
            }};
        }

        let confirm = |s: &str| {
            MessageBoxW(
                h,
                wide(s).as_ptr(),
                w!("Sentinel"),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            ) == IDYES
        };
        let e = &events[self.event];
        let save = |ok: bool, file: &str| {
            if ok {
                format!("Saved %LOCALAPPDATA%\\Sentinel\\{file}")
            } else {
                "Export failed".into()
            }
        };
        match k {
            "flakes"=>d.seasonal.enabled=!d.seasonal.enabled,
 "again"=>d.seasonal.restart=pick!(&["Finish current and ignore new triggers","Restart current effect"])==1,
 "season"=>{d.seasonal.season=pick!(&season::NAMES);d.seasonal.switched=true;},
 "hemi"=>{d.seasonal.south=pick!(&["Northern","Southern"])==1;d.seasonal.switched=true;},
 "amount"=>d.seasonal.intensity=(d.seasonal.intensity as i32+z*10).clamp(0,100)as u8,
 "length"=>d.seasonal.seconds=(d.seasonal.seconds as i32+z).clamp(1,15)as u8,
 "snowtest"=>{d.seasonal.preview=true;return "Preview requested • requires visible animated Active mode".into()},
 _ if k.starts_with("fx")=>{let v=&mut d.seasonal.muted;let id=&k[2..];if v.iter().any(|s|s==id){v.retain(|s|s!=id)}else{v.push(id.into())}},
 _ if k.starts_with("tab")=>self.tab=idx(3),"notices"=>d.notices=!d.notices,"nf"=>d.notify_full=!d.notify_full,"seconds"=>d.seconds=adjust(d.seconds,15).max(1),"dot"=>d.indicator=!d.indicator,
 _ if k.starts_with("rx")=>self.pulse=idx(2),_ if k.starts_with("pk")=>self.pack=idx(2),
 "cat"=>self.cat=pick!(&CATS),
            "search" => edit!(self.search),
            "days" => d.retention = (d.retention + z as i64).clamp(1, 365),
            "limit" => d.capacity = (d.capacity as i32 + 50 * z).clamp(50, 5000) as usize,
            "persist" => {
                d.persist = !d.persist;
                d.store()
            }
            "out" => note = save(companion::write("history-export.json", &d.history), "history-export.json"),
            "clear" => {
                if confirm("Clear local history?") {
                    d.history.clear();
                    d.store()
                }
            }
            "pulse" => self.pulse = step(self.pulse, z, d.pulses.len()),
            "on" | "dur" | "strength" | "color" => {
                if let Some(p) = d.pulses.values_mut().nth(self.pulse) {
                    match k {
                        "on" => p.enabled = !p.enabled,
                        "dur" => p.duration = (p.duration as i32 + 100 * z).clamp(200, 5000) as u32,
                        "strength" => p.strength = (p.strength as i32 + 5 * z).clamp(0, 100) as u32,
                        _ => {
                            let mut s = format!("{:06X}", p.color);
                            edit!(s);
                            if let Some(n) = u32::from_str_radix(&s, 16).ok().filter(|_| s.len() == 6) {
                                p.color = n
                            } else {
                                return "Use hexadecimal RGB".into();
                            }
                        }
                    }
                }
            }
            "newpack" => {
                self.pack = d.packs.len();
                let mut i = self.pack + 1;
                while d.packs.iter().any(|p| p.name == format!("Custom {i}")) {
                    i += 1
                }
                d.packs.push(Pack {
                    name: format!("Custom {i}"),
                    ..Default::default()
                })
            }
            "pack" => self.pack = step(self.pack, z, d.packs.len()),
            "event" => self.event=pick!(&events.iter().map(String::as_str).collect::<Vec<_>>()),
            "use" | "pname" | "author" | "description" | "heading" | "greeting" | "lines" | "allow" | "cool" | "preview" | "export" | "drop" => {
                let mut p = d.packs[self.pack].clone();
                let old = p.name.clone();
                match k {
                    "use" => d.active = p.name.clone(),
                    "pname" => edit!(p.name),
                    "author" => edit!(p.author),
                    "description" => edit!(p.description),
                    "heading" => edit!(p.heading),
                    "greeting" => edit!(p.greeting),
                    "lines" => {
                        let mut s = p.lines.get(e).map(|v| v.join(" | ")).unwrap_or_default();
                        edit!(s);
                        if s.is_empty() {
                            p.lines.remove(e);
                        } else {
                            p.lines.insert(e.clone(), s.split('|').map(|v| v.trim().into()).collect());
                        }
                    }
                    "allow" => {
                        if p.disabled.contains(e) {
                            p.disabled.retain(|a| a != e)
                        } else {
                            p.disabled.push(e.clone())
                        }
                    }
                    "cool" => {
                        let n = p.cooldown.get(e).map_or(-1, |v| *v as i32) + z;
                        if n < 0 {
                            p.cooldown.remove(e);
                        } else {
                            p.cooldown.insert(e.clone(), n as u32);
                        }
                    }
                    "preview" => d.speak = Some(("preview", p.lines.get(e).map_or_else(|| p.greeting.clone(), |v| v[0].clone()))),
                    "export" => note = save(companion::write("personality.json", &p), "personality.json"),
                    "drop" => {
                        if confirm("Remove this personality?") {
                            if old == d.active {
                                d.active.clear()
                            }
                            d.packs.remove(self.pack);
                            self.pack = 0;
                        }
                        return note;
                    }
                    _ => {}
                }
                if !p.valid() || old != p.name && d.packs.iter().any(|a| a.name == p.name) {
                    return "Invalid or duplicate personality".into();
                }
                if d.active == old {
                    d.active = p.name.clone()
                }
                d.packs[self.pack] = p;
            }
            "newrem" => {
                self.rem = d.reminders.len();
                d.reminders.push(Reminder {
                    name: "Reminder".into(),
                    message: "Time is up".into(),
                    next: (now() / 60 + 60) * 60,
                    ..Default::default()
                })
            }
            "snooze" | "dismiss" => {
                if let Some(i) = d.selected.take() {
                    if k == "snooze" {
                        d.reminders[i].snooze = now() + 300
                    }
                    d.dismiss = true
                }
            }
            "delete" => {
                if confirm("Delete reminder?") {
                    d.reminders.remove(self.rem);
                    self.rem = 0;
                    d.selected = None
                }
            }
            _ if k.starts_with("rem") && k != "remove" => self.rem = idx(3),
            "enable" | "name" | "message" | "date" | "week" | "interval" | "full" => {
                let r = &mut d.reminders[self.rem];
                match k {
                    "enable" => {
                        r.enabled = !r.enabled;
                        r.snooze = 0
                    }
                    "name" => edit!(r.name),
                    "message" => edit!(r.message),
                    "full" => r.full = !r.full,
                    "date" => {
                        let mut s = time(r.next);
                        edit!(s);
                        if let Some(t) = parse(&s) {
                            r.next = t;
                            r.snooze = 0
                        } else {
                            return "Use YYYY-MM-DD HH:MM".into();
                        }
                    }
                    "week" => {
                        let mut s = r.days.clone();
                        edit!(s);
                        if !s.bytes().all(|v| matches!(v, b'1'..=b'7')) {
                            return "Use digits 1–7".into();
                        }
                        r.days = s;
                        r.interval = 0;
                        if !r.days.is_empty() && !r.days.contains(&weekday(r.next)) {
                            let enabled = r.enabled;
                            r.advance(r.next);
                            r.enabled = enabled;
                        }
                    }
                    _ => {
                        let mut s = r.interval.to_string();
                        edit!(s);
                        if let Ok(n) = s.parse() {
                            r.interval = n;
                            if n > 0 {
                                r.days.clear()
                            }
                        } else {
                            return "Use minutes".into();
                        }
                    }
                }
            }
            "master" => d.master(!d.master),
            "commands" => {
                if d.commands || confirm("Allow local commands? Arguments are stored in plain text.") {
                    d.commands = !d.commands;d.log("Action",if d.commands{"Commands enabled"}else{"Commands disabled"})
                }
            }
            "new" => {
                self.tab=0;self.rule = d.rules.len();
                self.action = 0;
                let id = d.rules.iter().map(|r| r.id).max().unwrap_or(0) + 1;
                d.rules.push(Rule {
                    id,
                    name: format!("Rule {id}"),
                    trigger: "manual".into(),
                    threshold: 80,
                    actions: vec![Action { op: "Show".into(), ..Default::default() }],
                    ..Default::default()
                })
            }
            _ if k.starts_with("rule") => {
                self.rule = idx(4);
                self.action = 0
            }
            _ if k.starts_with("switch") => d.toggle_rule(idx(6)),
            "remove" => {
                if confirm("Remove this rule?") {
                    d.rules.remove(self.rule);
                    self.rule = 0;
                    self.action = 0
                }
            }
            "test" => {
                if confirm("Run now regardless of switches or conditions? This can change displays or launch apps.") {
                    d.pending_test = Some(d.rules[self.rule].id)
                }
            }
            _ => {
                if let Some(r) = d.rules.get_mut(self.rule) {
                    match k {
                        "action" => {
                            self.action=pick!(&r.actions.iter().map(|a|a.op.as_str()).collect::<Vec<_>>());
                            return note;
                        }
                        "rname" => edit!(r.name),
                        "trigger" => r.trigger = TRIG[pick!(&TRIG)].into(),
                        "condition" => r.condition = CONDITIONS[pick!(&CONDITIONS)].into(),
                        "stable" => r.stable = adjust(r.stable, 3600),
                        "delay" => r.delay = adjust(r.delay, 3600),
                        "wait" => r.cooldown = adjust(r.cooldown, 86400),
                        "threshold" => r.threshold = (r.threshold + z).clamp(0, 150),
                        "plus" => {
                            self.action = r.actions.len();
                            r.actions.push(Action { op: "Show".into(), ..Default::default() })
                        }
                        "minus" => {
                            r.actions.remove(self.action);
                            self.action = 0
                        }
                        _ => {
                            if let Some(a) = r.actions.get_mut(self.action) {
                                match k {
                                    "op" => {
                                        let op=ACTIONS[pick!(&ACTIONS)];if a.op==op{return note}a.op=op.into();
                                        a.args.clear();
                                        a.value = match a.op.as_str() {
                                            "Projection" => MODES[1],
                                            "Profile" => "Active",
                                            _ => "",
                                        }
                                        .into()
                                    }
                                    "mode" => a.value = {let list:&[&str]=if a.op=="Projection"{&MODES}else{&["Active","Silent"]};list[pick!(list)].into()},
                                    "value" => edit!(a.value),
                                    "args" => edit!(a.args),
                                    _ => {}
                                }
                            }
                        }
                    }
                    r.due = 0;
                    r.high = None;
                }
            }
        }
        if matches!(k, "toggle" | "run" | "all" | "stop" | "remove") {
            d.keys_dirty = true
        }
        if matches!(k, "days" | "limit") {
            d.prune(now());
            d.store()
        }
        note
    }
    unsafe fn open(&mut self, h: HWND, k: &str, s: &str) {
        self.close();
        let mut r: RECT = zeroed();
        GetWindowRect(h, &mut r);
        let edit = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_CLIENTEDGE,
            w!("EDIT"),
            wide(s).as_ptr(),
            WS_POPUP | WS_VISIBLE | ES_AUTOHSCROLL as u32,
            r.left + 60,
            (r.top + r.bottom) / 2,
            r.right - r.left - 120,
            36,
            h,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if !edit.is_null() {
            self.input = Some((edit, k.into()));
            SendMessageW(edit, 0xc5, if k == "lines" { 6300 } else { 256 }, 0);
            SetForegroundWindow(edit);
            SetFocus(edit);
            SendMessageW(edit, 0xb1, 0, -1);
        }
    }
}
fn weekday(t: i64) -> String {
    use chrono::{Datelike, TimeZone};
    chrono::Local
        .timestamp_opt(t, 0)
        .single()
        .map(|v| v.weekday().number_from_monday().to_string())
        .unwrap_or_default()
}
