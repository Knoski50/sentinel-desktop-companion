// Activity is a short-lived classification. No input history or titles.
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub enabled: bool,
    pub keyboard: bool,
    pub minutes: [u32; 7],
    pub grace: u32,
    pub games: String,
    pub motion: u32,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            enabled: true,
            keyboard: false,
            minutes: [5, 60, 15, 20, 30, 30, 30],
            grace: 45,
            games: String::new(),
            motion: 55,
        }
    }
}
pub const LABELS: [&str; 7] = [
    "Gaming",
    "Extended gaming",
    "Fullscreen media",
    "Windowed media",
    "Productivity",
    "Return after",
    "Extended inactivity",
];
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    #[default]
    Desktop,
    Game,
    Fullscreen,
    Windowed,
    Work,
    Away,
}
impl Activity {
    pub fn media(self) -> bool {
        matches!(self, Self::Fullscreen | Self::Windowed)
    }
}
pub fn classify(exe: &str, source: &str, full: bool, games: &str) -> Activity {
    use Activity::*;
    if exe.is_empty() {
        return Desktop;
    }
    if matches!(
        exe,
        "cs2"
            | "valorant-win64-shipping"
            | "fortniteclient-win64-shipping"
            | "eldenring"
            | "minecraft.windows"
            | "league of legends"
            | "gta5"
            | "gta5_enhanced"
            | "r5apex"
            | "overwatch"
            | "dota2"
            | "cyberpunk2077"
            | "rocketleague"
            | "robloxplayerbeta"
            | "genshinimpact"
            | "zenlesszonezero"
            | "helldivers2"
            | "witcher3"
            | "baldursgate3"
            | "bg3"
            | "hollow_knight"
            | "terraria"
            | "stardew valley"
            | "warframe.x64"
            | "destiny2"
            | "osu"
    ) || games
        .split(',')
        .any(|g| g.trim().trim_end_matches(".exe").eq_ignore_ascii_case(exe))
    {
        return Game;
    }
    if matches!(
        exe,
        "vlc"
            | "mpv"
            | "wmplayer"
            | "mpc-hc64"
            | "potplayermini64"
            | "chrome"
            | "msedge"
            | "firefox"
            | "opera"
            | "brave"
            | "vivaldi"
            | "netflix"
            | "music.ui"
            | "video.ui"
            | "mediaplayer"
    ) && source.split(|c: char| !c.is_ascii_alphanumeric()).any(|s| {
        s.eq_ignore_ascii_case(exe) || exe == "msedge" && s.eq_ignore_ascii_case("microsoftedge")
    }) {
        return if full { Fullscreen } else { Windowed };
    }
    if matches!(
        exe,
        "winword"
            | "excel"
            | "powerpnt"
            | "onenote"
            | "code"
            | "devenv"
            | "notepad"
            | "notepad++"
            | "obsidian"
            | "soffice"
            | "sublime_text"
            | "idea64"
            | "pycharm64"
            | "rider64"
            | "windowsterminal"
            | "typora"
            | "notion"
    ) {
        return Work;
    }
    Desktop
}
#[derive(Default)]
pub struct Tracker {
    pub current: Activity,
    last: Option<u64>,
    stable: Activity,
    away_since: Option<u64>,
    spent: u64,
    said: bool,
    long: bool,
    pub returning: bool,
    away: bool,
    pub waiting: bool,
    work_until: u64,
    transition: bool,
}
impl Tracker {
    pub fn cancel_playback(&mut self) {
        if self.stable.media() {
            self.spent = 0;
            self.waiting = false;
            self.said = false;
            self.transition = false;
        }
    }
    pub fn sample(
        &mut self,
        o: &Options,
        now: u64,
        app: Activity,
        idle_ms: u64,
        typing: bool,
        gesture: bool,
    ) -> Vec<&'static str> {
        use Activity::*;
        let mut events = Vec::new();
        if !o.enabled {
            *self = Self::default();
            return events;
        }
        let limit = |i: usize| o.minutes[i].clamp(1, 1440) as u64 * 60000;
        let dt = now
            .saturating_sub(self.last.replace(now).unwrap_or(now))
            .min(3000);
        if idle_ms >= limit(5) && !app.media() {
            self.returning = true
        }
        if idle_ms < 3000 && self.returning && gesture {
            self.returning = false;
            events.push("returning")
        }
        if idle_ms < 3000 {
            self.away = false
        }
        let app = if !app.media() && idle_ms >= limit(6) {
            if !self.away {
                events.push("away");
                self.away = true
            }
            Away
        } else {
            app
        };
        self.current = app;
        if app != self.stable {
            self.waiting = false;
            let since = *self.away_since.get_or_insert(now);
            if self.stable != Desktop && now - since < o.grace.clamp(5, 300) as u64 * 1000 {
                return events;
            }
            self.transition = self.stable == Game && self.long && app.media();
            if self.stable == Game && self.said && !self.transition {
                events.push("game_end")
            }
            self.stable = app;
            self.spent = 0;
            self.said = false;
            self.long = false;
            self.work_until = 0;
        }
        let resumed = self.away_since.take().is_some();
        if typing && app == Work {
            self.work_until = now + 6000
        }
        if !resumed
            && (app.media()
                || app == Game && idle_ms < 15000
                || app == Work && now < self.work_until)
        {
            self.spent += dt;
        }
        match app {
            Game if !self.said && self.spent >= limit(0) => {
                self.said = true;
                events.push("game")
            }
            Game if self.said && !self.long && self.spent >= limit(1) => {
                self.long = true;
                events.push("long_game")
            }
            Work if !self.said && self.spent >= limit(4) => {
                self.said = true;
                events.push("typing")
            }
            Fullscreen | Windowed => {
                if self.waiting && gesture && !events.contains(&"returning") {
                    if self.transition {
                        events.push("game_media");
                        self.transition = false;
                    } else {
                        events.push(if app == Fullscreen {
                            "full_media"
                        } else {
                            "window_media"
                        });
                        self.said = true;
                    }
                    self.waiting = false
                } else if !self.said
                    && (self.transition
                        || self.spent >= limit(if app == Fullscreen { 2 } else { 3 }))
                {
                    self.waiting = true
                }
            }
            _ => {}
        }
        events
    }
    pub fn relevant(&self, k: &str) -> bool {
        use Activity::*;
        match k {
            "game" | "long_game" => self.current == Game,
            "game_end" => self.current != Game,
            "typing" => self.current == Work,
            "full_media" => self.current == Fullscreen,
            "window_media" => self.current == Windowed,
            "game_media" => self.current.media(),
            "away" => self.current == Away,
            "returning" => !self.returning,
            _ => true,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use Activity::*;
    #[test]
    fn foreground_and_playback() {
        assert_eq!(classify("chrome", "", true, ""), Desktop);
        assert_eq!(classify("chrome", "Spotify.exe", true, ""), Desktop);
        assert_eq!(classify("chrome", "Chrome.exe", true, ""), Fullscreen);
        assert_eq!(classify("vlc", "vlc.exe", false, ""), Windowed);
        assert_eq!(classify("cs2", "", false, ""), Game);
        assert_eq!(classify("custom", "", true, "custom.exe"), Game);
    }
    #[test]
    fn interruption_and_gesture() {
        let o = Options {
            minutes: [1; 7],
            grace: 5,
            ..Default::default()
        };
        let mut t = Tracker::default();
        let mut history = vec![];
        for i in 0..70 {
            history.extend(t.sample(
                &o,
                i * 1000,
                if i == 50 { Desktop } else { Game },
                100,
                false,
                false,
            ));
        }
        assert_eq!(history, ["game", "long_game"]);
        for i in 70..77 {
            assert!(t.sample(&o, i * 1000, Windowed, 0, false, false).is_empty())
        }
        assert!(t.waiting);
        assert_eq!(
            t.sample(&o, 77000, Windowed, 0, false, true),
            ["game_media"]
        );
        for i in 78..145 {
            t.sample(&o, i * 1000, Windowed, 0, false, false);
        }
        assert_eq!(
            t.sample(&o, 145000, Windowed, 0, false, true),
            ["window_media"]
        );
        assert!(t.sample(&o, 146000, Windowed, 0, false, true).is_empty());
        t.sample(&o, 147000, Desktop, 0, false, true);
        assert!(!t.relevant("window_media"));
    }
    #[test]
    fn work_game_end_and_media_cancel() {
        let o = Options {
            minutes: [1; 7],
            grace: 5,
            ..Default::default()
        };
        let mut t = Tracker::default();
        let mut seen = vec![];
        for i in 0..150 {
            seen.extend(t.sample(
                &o,
                i * 1000,
                if i < 70 { Game } else { Work },
                10,
                true,
                false,
            ))
        }
        assert_eq!(seen, ["game", "long_game", "game_end", "typing"]);
        for i in 150..220 {
            assert!(t
                .sample(&o, i * 1000, Fullscreen, 0, false, false)
                .is_empty())
        }
        assert!(t.waiting);
        assert!(t.sample(&o, 220000, Desktop, 0, false, true).is_empty());
        assert!(!t.waiting);
    }
    #[test]
    fn away_and_return() {
        let mut t = Tracker::default();
        let o = Options::default();
        assert_eq!(t.sample(&o, 0, Desktop, 1800000, false, false), ["away"]);
        assert!(t.sample(&o, 500, Desktop, 10, false, false).is_empty());
        assert_eq!(t.sample(&o, 1000, Desktop, 20, false, true), ["returning"]);
        assert!(t.sample(&o, 2000, Desktop, 20, false, false).is_empty());
    }
}
