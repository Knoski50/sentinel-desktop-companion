use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DAYS: [(&str, &str, &str); 15] = [
    ("Birthday", "", "Balloons"),
    ("New Year's Eve", "12-31", "Countdown"),
    ("New Year's Day", "01-01", "Fireworks"),
    ("Valentine's Day", "02-14", "Hearts"),
    ("Lunar New Year", "", "Red lanterns"),
    ("Holi", "", "Powder"),
    ("Easter", "", "Eggs"),
    ("Eid al-Fitr", "", "Crescents"),
    ("Eid al-Adha", "", "Gold lanterns"),
    ("Earth Day", "04-22", "Leaves"),
    ("International Women's Day", "03-08", "Flowers"),
    ("Halloween", "10-31", "Bats"),
    ("Diwali", "", "Diyas"),
    ("Christmas Eve", "12-24", "Lights"),
    ("Christmas Day", "12-25", "Snow stars"),
];
pub const FREQUENCIES: [&str; 3] = ["Once per date", "Each startup", "With dialogue"];
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub name: String,
    pub date: String,
    pub text: String,
    pub enabled: bool,
    pub effect: String,
    pub frequency: usize,
    pub seen: String,
}
impl Default for Day {
    fn default() -> Self {
        Self {
            name: "Anniversary".into(),
            date: String::new(),
            text: String::new(),
            enabled: true,
            effect: "Fireworks".into(),
            frequency: 0,
            seen: String::new(),
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Calendar {
    pub enabled: bool,
    pub effects: bool,
    pub fullscreen: bool,
    pub startup: bool,
    pub intensity: u8,
    pub duration: u8,
    pub person: String,
    pub days: Vec<Day>,
}
impl Default for Calendar {
    fn default() -> Self {
        Self {
            enabled: false,
            effects: true,
            fullscreen: false,
            startup: true,
            intensity: 50,
            duration: 5,
            person: String::new(),
            days: DAYS
                .iter()
                .map(|(name, _, fx)| Day {
                    name: (*name).into(),
                    effect: (*fx).into(),
                    ..Day::default()
                })
                .collect(),
        }
    }
}
pub fn valid(s: &str, annual: bool) -> bool {
    s.is_empty()
        || s.len() == 5 && NaiveDate::parse_from_str(&format!("2000-{s}"), "%Y-%m-%d").is_ok()
        || !annual && s.len() == 10 && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
}
fn easter(y: i32) -> NaiveDate {
    let (a, b, c) = (y % 19, y / 100, y % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let p = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    NaiveDate::from_ymd_opt(y, (p / 31) as u32, (p % 31 + 1) as u32).unwrap()
}
impl Day {
    pub fn matches(&self, i: usize, date: NaiveDate) -> bool {
        if !self.enabled {
            return false;
        }
        let iso = date.to_string();
        if self.date.len() == 5 {
            return iso.ends_with(&self.date);
        }
        if !self.date.is_empty() && (i >= DAYS.len() || self.date.get(..4) == iso.get(..4)) {
            return self.date == iso;
        }
        let Some(&(name, fixed, _)) = DAYS.get(i) else {
            return false;
        };
        if !fixed.is_empty() {
            return iso.ends_with(fixed);
        }
        if name == "Easter" {
            return date == easter(date.year());
        }
        if i == 0 {
            return false;
        }
        static DATES: std::sync::OnceLock<BTreeMap<String, Vec<String>>> =
            std::sync::OnceLock::new();
        DATES
            .get_or_init(|| serde_json::from_str(include_str!("../assets/movable.json")).unwrap())
            .get(name)
            .is_some_and(|list| list.contains(&iso))
    }
    pub fn greeting(&self, i: usize, voice: usize, person: &str) -> String {
        if !self.text.is_empty() {
            return self.text.replace("{name}", person);
        }
        let lines = [
            [
                "Happy birthday! Another level unlocked.",
                "Happy birthday. The cake has been formally requested.",
                "Happy birthday. Wishing you a wonderful year ahead.",
            ],
            [
                "Here's to one last save this year.",
                "The calendar is down to its last page.",
                "Wishing you a peaceful New Year's Eve.",
            ],
            [
                "Happy New Year! New map, fresh start.",
                "Happy New Year. Time to practice writing the date.",
                "Wishing you health and happiness in the new year.",
            ],
            [
                "Happy Valentine's Day, teammate!",
                "A little extra heart in the corner today.",
                "Warm wishes for a lovely Valentine's Day.",
            ],
            [
                "Happy Lunar New Year! May good fortune join you.",
                "Wishing you joy and good luck this Lunar New Year.",
                "May the new year bring peace and prosperity to your family.",
            ],
            [
                "Happy Holi! Let the colors fly.",
                "A splash of color for your Holi celebrations.",
                "Wishing you a joyful Holi with those you love.",
            ],
            [
                "Happy Easter! Enjoy the egg hunt.",
                "A few painted eggs have found their way here.",
                "Peace and joy to you this Easter.",
            ],
            [
                "Eid Mubarak! Wishing you a joyful gathering.",
                "Warm wishes to you and yours this Eid al-Fitr.",
                "May Eid al-Fitr bring peace and happiness to your home.",
            ],
            [
                "Eid Mubarak! Wishing you and your family joy.",
                "May your Eid al-Adha be filled with kindness.",
                "Wishing you a peaceful and blessed Eid al-Adha.",
            ],
            [
                "Happy Earth Day! Our favorite open world.",
                "Earth Day. A fine day to appreciate the original graphics.",
                "Happy Earth Day. Here's to caring for our shared home.",
            ],
            [
                "Celebrating the women on every team today.",
                "Here's to the women who change the rules for the better.",
                "Honoring women's achievements this International Women's Day.",
            ],
            [
                "Happy Halloween! The bats are friendly.",
                "Boo. That's the entire scare budget.",
                "Wishing you a fun and festive Halloween.",
            ],
            [
                "Happy Diwali! May your path be bright.",
                "A little extra light for your Diwali celebrations.",
                "Wishing you and your loved ones a joyful Diwali.",
            ],
            [
                "A little Christmas Eve magic for your party.",
                "Christmas Eve. The stockings are on standby.",
                "Wishing you a peaceful Christmas Eve.",
            ],
            [
                "Merry Christmas! Enjoy the holiday loot.",
                "Merry Christmas. I've managed to wrap a few pixels.",
                "Merry Christmas. Wishing you warmth and good company.",
            ],
        ];
        let text = lines
            .get(i)
            .map(|v| v[voice.min(2)].to_string())
            .unwrap_or_else(|| format!("Celebrating {} today!", self.name));
        if i == 0 && !person.is_empty() {
            format!("{person}, {text}")
        } else {
            text
        }
    }
}
impl Calendar {
    pub fn today(&self, date: NaiveDate, full: bool) -> Option<usize> {
        if !self.enabled || full && !self.fullscreen {
            return None;
        }
        // Birthdays and personal dates outrank the public calendar.
        std::iter::once(0)
            .chain(DAYS.len()..self.days.len())
            .chain(1..DAYS.len())
            .find(|&i| self.days.get(i).is_some_and(|d| d.matches(i, date)))
    }
    pub fn due(&self, index: usize, date: NaiveDate, launch: bool) -> bool {
        let day = &self.days[index];
        match day.frequency {
            1 | 2 => launch,
            _ => day.seen != date.to_string(),
        }
    }
}
#[test]
fn local_calendar() {
    let mut c = Calendar {
        enabled: true,
        ..Default::default()
    };
    let date = NaiveDate::from_ymd_opt(2026, 4, 5).unwrap();
    assert_eq!(c.today(date, false), Some(6));
    assert!(c.days[4].matches(4, NaiveDate::from_ymd_opt(2026, 2, 17).unwrap()));
    assert!(!c.days[4].matches(4, NaiveDate::from_ymd_opt(2040, 2, 17).unwrap()));
    c.days[4].date = "2026-04-05".into();
    assert_eq!(c.today(date, false), Some(4));
    c.days[0].date = "04-05".into();
    assert_eq!(c.today(date, false), Some(0));
    assert!(valid("02-29", true) && !valid("02-30", true) && !valid("2020-04-05", true));
    c.days[0].seen = date.to_string();
    let mut c: Calendar = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert!(!c.due(0, date, true));
    c.days[0].frequency = 1;
    assert!(c.due(0, date, true) && !c.due(0, date, false));
}
