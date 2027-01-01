use super::*;
use sentinel::{calendar::*, season::NAMES, session::LABELS};
impl Editor {
    pub(super) unsafe fn options(
        &self,
        b: &mut Canvas,
        d: &Data,
        page: usize,
        x: i32,
        y: &mut i32,
        w: i32,
    ) {
        macro_rules! toggle {
            ($k:expr,$title:expr,$v:expr) => {
                b.row(x, y, w, concat!("exz", $k), $title, yes($v))
            };
        }
        macro_rules! btn{($k:expr,$($v:tt)*)=>{{b.button((x,*y,w,32),&format!("exz{}",$k),&format!($($v)*),false);*y+=37}}}
        macro_rules! label {
            ($v:expr) => {{
                b.text($v, x, *y, w, 14, DIM, false, 0);
                *y += 26
            }};
        }
        match page {
            2 => {
                let s = &d.sessions;
                b.section(x, y, w, "Session awareness");
                toggle!("Track", "Classify activity", s.enabled);
                toggle!("Keys", "Keyboard can reveal media dialogue", s.keyboard);
                btn!(
                    "Games",
                    "Additional games  •  {}",
                    if s.games.is_empty() {
                        "game.exe, …"
                    } else {
                        &s.games
                    }
                );
                btn!("Motion", "Mouse motion threshold   {}", s.motion);
                btn!("Grace", "Confirm transitions after   {} s", s.grace);
                label!("Active minutes   /   Configure event cooldowns under Dialogue");
                for (i, name) in LABELS.iter().enumerate() {
                    btn!(i, "{}     {} min", name, s.minutes[i])
                }
            }
            11 => {
                let c = &d.calendar;
                b.section(x, y, w, "Celebrations & occasions");
                toggle!("Calendar", "Local calendar", c.enabled);
                toggle!("Festive", "Occasion particles", c.effects);
                toggle!("First", "Celebrate at startup", c.startup);
                toggle!("Full", "Allow in fullscreen", c.fullscreen);
                btn!("Power", "Intensity   {}%", c.intensity);
                btn!("Length", "Duration   {} s", c.duration);
                b.section(x, y, w, "Occasion details");
                let index = self.occasion.min(c.days.len() - 1);
                let a = &c.days[index];
                btn!("Day", "{}    ▾", a.name);
                toggle!("On", "Enabled", a.enabled);
                if index == 0 {
                    btn!("Who", "Optional name   {}", c.person)
                }
                if index >= DAYS.len() {
                    btn!("Title", "Name   {}", a.name)
                }
                btn!(
                    "Date",
                    "Date   {}",
                    if !a.date.is_empty() {
                        a.date.as_str()
                    } else if index == 0 {
                        "MM-DD"
                    } else if index >= 15 {
                        "MM-DD or YYYY-MM-DD"
                    } else {
                        "Calendar default"
                    }
                );
                btn!(
                    "Text",
                    "Greeting   {}",
                    if a.text.is_empty() {
                        "Automatic"
                    } else {
                        &a.text
                    }
                );
                btn!("Often", "Frequency   {}    ▾", FREQUENCIES[a.frequency]);
                btn!(
                    "Look",
                    "Effect   {}    ▾",
                    d.effects.occasion(&a.name, &a.effect)
                );
                btn!("Sample", "Preview effect");
                if index >= 15 {
                    btn!("Remove", "Remove custom occasion")
                }
                btn!("Add", "+ Annual occasion or single date");
            }
            _ => {
                let a = &d.awake;
                b.section(x, y, w, "Awakening");
                toggle!("Wake", "Startup animation", a.enabled);
                btn!("Duration", "Duration   {} ms", a.duration);
                btn!("Intensity", "Intensity   {}%", a.intensity);
                btn!("Preview", "Preview ignition");
                toggle!("Exit", "Dissolve on exit", a.exit);
                btn!("Dissolve", "Dissolve   {} ms", a.exit_ms);
                b.section(x, y, w, "Custom particle packs");
                label!("Use Import to add a folder or ZIP with effect.json and particle.png.");
                if let Some(p) = d.effects.items.get(self.effect) {
                    btn!("Pack", "{}    ▾", p.name);
                    label!(&p.author);
                    label!(&p.description);
                    toggle!("Enabled", "Enabled", p.enabled);
                    btn!("Try", "Preview particles");
                    btn!("Emit", "Movement   {}    ▾", p.emission);
                    btn!(
                        "Shape",
                        "Size min, max, count   {}, {}, {}",
                        p.size[0],
                        p.size[1],
                        p.count
                    );
                    btn!(
                        "Travel",
                        "Speed, gravity, drift   {}, {}, {}",
                        p.speed,
                        p.gravity,
                        p.drift
                    );
                    btn!("Spin", "Rotation, opacity   {}, {}", p.rotation, p.opacity);
                    btn!(
                        "Time",
                        "Duration, fade in, out (ms)   {}, {}, {}",
                        p.duration,
                        p.fade[0],
                        p.fade[1]
                    );
                    btn!("Events", "Events   {} selected   ▾", p.events.len());
                    btn!("Seasons", "Seasons   {} selected   ▾", p.seasons.len());
                    btn!("Holidays", "Occasions   {} selected   ▾", p.occasions.len());
                }
            }
        }
    }
    pub(super) unsafe fn customize(
        &mut self,
        h: HWND,
        k: &str,
        d: &mut Data,
        events: &[String],
        input: Option<String>,
    ) -> String {
        macro_rules! edit {
            ($v:expr) => {
                if let Some(s) = input {
                    s.trim().to_owned()
                } else {
                    self.open(h, &format!("z{k}"), &$v.to_string());
                    return "Enter to save   /   Esc to cancel".into();
                }
            };
        }
        macro_rules! number {
            ($v:expr,$min:expr,$max:expr) => {{
                let Ok(v) = edit!($v).parse() else {
                    return "Enter a whole number".into();
                };
                if !($min..=$max).contains(&v) {
                    return format!("Use {} to {}", $min, $max);
                }
                $v = v;
            }};
        }
        macro_rules! pick {
            ($v:expr) => {
                match choose(h, $v) {
                    Some(i) => i,
                    None => return String::new(),
                }
            };
        }
        let a = &mut d.awake;
        let s = &mut d.sessions;
        let c = &mut d.calendar;
        self.occasion = self.occasion.min(c.days.len() - 1);
        let i = self.occasion;
        match k {
            "Wake" => a.enabled ^= true,
            "Greet" => a.greeting ^= true,
            "Exit" => a.exit ^= true,
            "Duration" => number!(a.duration, 500, 5000),
            "Intensity" => number!(a.intensity, 1, 100),
            "Dissolve" => number!(a.exit_ms, 100, 500),
            "Preview" => a.preview = true,
            "Demo" | "Wait" => {
                if let Some(id) = d.pulses.keys().nth(self.pulse) {
                    if k == "Demo" {
                        a.demo = id.clone()
                    } else {
                        let mut v = *a.cooldown.get(id).unwrap_or(&0);
                        number!(v, 0, 86400);
                        a.cooldown.insert(id.clone(), v);
                    }
                }
            }
            "Track" => s.enabled ^= true,
            "Keys" => s.keyboard ^= true,
            "Games" => s.games = edit!(s.games).to_ascii_lowercase(),
            "Grace" => number!(s.grace, 5, 300),
            "Motion" => number!(s.motion, 1, 2000),
            _ if k.parse::<usize>().is_ok_and(|j| j < 7) => {
                number!(s.minutes[k.parse::<usize>().unwrap()], 1, 1440)
            }
            "Calendar" => c.enabled ^= true,
            "Festive" => c.effects ^= true,
            "First" => c.startup ^= true,
            "Full" => c.fullscreen ^= true,
            "Power" => number!(c.intensity, 1, 100),
            "Length" => number!(c.duration, 1, 15),
            "Day" => {
                self.occasion = pick!(&c.days.iter().map(|v| v.name.as_str()).collect::<Vec<_>>())
            }
            "On" => c.days[i].enabled ^= true,
            "Who" => c.person = edit!(c.person).chars().take(40).collect(),
            "Title" => {
                let title = edit!(c.days[i].name);
                if title.is_empty() || title.len() > 100 {
                    return "Use 1–100 bytes".into();
                }
                c.days[i].name = title
            }
            "Date" => {
                let date = edit!(c.days[i].date);
                if !valid(&date, i == 0) {
                    return "Invalid date • MM-DD or YYYY-MM-DD".into();
                }
                if date != c.days[i].date {
                    c.days[i].date = date;
                    c.days[i].seen.clear()
                }
            }
            "Text" => c.days[i].text = edit!(c.days[i].text).chars().take(160).collect(),
            "Often" => c.days[i].frequency = pick!(&FREQUENCIES),
            "Look" => {
                let mut names = vec!["Off".to_string()];
                names.extend(DAYS.iter().map(|v| v.2.to_string()));
                names.extend(d.effects.items.iter().map(|p| format!("@{}", p.id)));
                let j = pick!(&names.iter().map(String::as_str).collect::<Vec<_>>());
                c.days[i].effect = names.swap_remove(j);
                for p in &mut d.effects.items {
                    p.occasions.retain(|v| v != &c.days[i].name)
                }
            }
            "Sample" => {
                d.effects.preview = Some(format!(
                    "#{}",
                    d.effects.occasion(&c.days[i].name, &c.days[i].effect)
                ))
            }
            "Remove" if i >= DAYS.len() => {
                c.days.remove(i);
                self.occasion = 0
            }
            "Add" => {
                if c.days.len() >= 47 {
                    return "32 custom occasions maximum".into();
                }
                self.occasion = c.days.len();
                c.days.push(Day::default())
            }
            "Pack" => {
                self.effect = pick!(&d
                    .effects
                    .items
                    .iter()
                    .map(|p| p.name.as_str())
                    .collect::<Vec<_>>())
            }
            _ => {
                if let Some(item) = d.effects.items.get_mut(self.effect) {
                    let mut p = item.clone();
                    macro_rules! tuple{($($v:expr),*)=>{{let text=edit!([$($v.to_string()),*].join(", "));let mut parts=text.split(',');$(let Some(n)=parts.next().and_then(|v|v.trim().parse().ok())else{return "Enter comma-separated numbers".into()};$v=n;)*if parts.next().is_some(){return "Too many values".into()}}}}
                    match k {
                        "Enabled" => p.enabled ^= true,
                        "Try" => d.effects.preview = Some(format!("@{}", p.id)),
                        "Emit" => {
                            let names = ["fall", "rise", "burst"];
                            p.emission = names[pick!(&names)].into()
                        }
                        "Shape" => tuple!(p.size[0], p.size[1], p.count),
                        "Travel" => tuple!(p.speed, p.gravity, p.drift),
                        "Spin" => tuple!(p.rotation, p.opacity),
                        "Time" => tuple!(p.duration, p.fade[0], p.fade[1]),
                        "Events" | "Seasons" | "Holidays" => {
                            let (choices, selected): (Vec<&str>, _) = match k {
                                "Events" => {
                                    (events.iter().map(String::as_str).collect(), &mut p.events)
                                }
                                "Seasons" => (NAMES[1..].to_vec(), &mut p.seasons),
                                _ => (
                                    c.days.iter().map(|v| v.name.as_str()).collect(),
                                    &mut p.occasions,
                                ),
                            };
                            let labels = choices
                                .iter()
                                .map(|v| {
                                    format!(
                                        "{}  {v}",
                                        if selected.iter().any(|s| s == v) {
                                            "✓"
                                        } else {
                                            " "
                                        }
                                    )
                                })
                                .collect::<Vec<_>>();
                            let key = choices
                                [pick!(&labels.iter().map(String::as_str).collect::<Vec<_>>())];
                            if selected.iter().any(|v| v == key) {
                                selected.retain(|v| v != key)
                            } else {
                                selected.push(key.into())
                            }
                        }
                        _ => {}
                    }
                    if !p.valid() {
                        return "Outside pack limits • unchanged".into();
                    }
                    *item = p;
                }
            }
        }
        "Saved".into()
    }
}
