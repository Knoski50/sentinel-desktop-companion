use crate::{companion::Data, effects::Clip};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub greeting: bool,
    pub exit: bool,
    pub duration: u32,
    pub intensity: u32,
    pub exit_ms: u32,
    pub cooldown: BTreeMap<String, u32>,
    #[serde(skip)]
    pub preview: bool,
    #[serde(skip)]
    pub demo: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            greeting: true,
            exit: true,
            duration: 2500,
            intensity: 80,
            exit_ms: 250,
            cooldown: Default::default(),
            preview: false,
            demo: String::new(),
        }
    }
}
#[derive(Default)]
pub struct Show {
    pub boot: Option<u64>,
    pub preview: Option<u64>,
    pub exit: Option<u64>,
    pub live: Option<Clip>,
    pub sample: Option<Clip>,
    pub demo: Option<(u64, String)>,
    scratch: Vec<u8>,
}
fn ease(v: f32) -> f32 {
    let x = v.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub fn phase(start: u64, now: u64, duration: u32) -> f32 {
    (now.saturating_sub(start) as f32 / duration.max(1) as f32).min(1.)
}
impl Show {
    pub fn trigger(&mut self, d: &Data, key: &str, special: Option<usize>, now: u64) {
        let c = &d.calendar;
        if let Some(day) = special.and_then(|i| c.days.get(i)).filter(|_| c.effects) {
            let id = d.effects.occasion(&day.name, &day.effect);
            if let Some(clip) =
                Clip::new(&id, &d.effects, now, c.intensity, c.duration, true, false)
            {
                self.live = Some(clip);
                return;
            }
        }
        if self
            .live
            .as_ref()
            .is_some_and(|a| !a.expired(now) && (a.special || !d.seasonal.restart))
        {
            return;
        }
        use chrono::Datelike;
        let season = if d.seasonal.allows(key) {
            crate::season::NAMES[d.seasonal.resolve(chrono::Local::now().month())]
        } else {
            ""
        };
        if let Some(pack) = d
            .effects
            .items
            .iter()
            .find(|s| s.enabled && s.events.iter().any(|v| v == key))
            .or_else(|| d.effects.items.iter().find(|s| s.applies(key, season)))
        {
            self.live = Clip::new(
                &format!("@{}", pack.id),
                &d.effects,
                now,
                100,
                0,
                false,
                false,
            );
        }
    }
    pub fn advance(
        &mut self,
        d: &mut Data,
        ms: u64,
        animated: bool,
        fx: bool,
        particles: bool,
        full: bool,
    ) -> bool {
        let mut redraw = false;
        let a = &mut d.awake;
        if std::mem::take(&mut a.preview) && animated {
            self.preview = Some(ms)
        }
        let demo = std::mem::take(&mut a.demo);
        if !demo.is_empty() && fx {
            self.demo = Some((ms, demo))
        }
        if self.demo.as_ref().is_some_and(|(t, k)| {
            !fx || d
                .pulses
                .get(k)
                .is_none_or(|p| phase(*t, ms, p.duration) >= 1.)
        }) {
            self.demo = None;
            redraw = true
        }
        for time in [&mut self.boot, &mut self.preview] {
            if time.is_some_and(|t| !animated || phase(t, ms, a.duration) >= 1.) {
                *time = None;
                redraw = true
            }
        }
        if let Some(k) = d.effects.preview.take().filter(|_| particles) {
            let special = k.starts_with('#');
            if !special || !full || d.calendar.fullscreen {
                self.sample = Clip::new(
                    k.trim_start_matches('#'),
                    &d.effects,
                    ms,
                    d.calendar.intensity,
                    d.calendar.duration,
                    special,
                    true,
                );
            }
        }
        for c in [&mut self.live, &mut self.sample] {
            if c.as_ref().is_some_and(|v| {
                v.expired(ms) || !particles || v.special && full && !d.calendar.fullscreen
            }) {
                *c = None;
                redraw = true
            }
        }
        redraw
    }
    pub fn overlay(
        &mut self,
        d: &Data,
        ms: u64,
        now: u64,
        w: i32,
        h: i32,
        p: &mut [u8],
        season_preview: bool,
    ) -> bool {
        let intro = self
            .preview
            .or(self.boot)
            .map(|t| phase(t, ms, d.awake.duration));
        let end = self.exit.map(|t| phase(t, ms, d.awake.exit_ms));
        let demo = self.demo.as_ref().and_then(|(t, k)| {
            Some((
                k.as_str(),
                phase(*t, ms, d.pulses.get(k)?.duration),
                d.pulses.get(k)?.strength,
                d.pulses.get(k)?.color,
            ))
        });
        let reaction = demo.or_else(|| {
            d.reaction.as_ref().map(|(at, s)| {
                (
                    d.reaction_key.as_str(),
                    phase(*at, now, s.duration),
                    s.strength,
                    s.color,
                )
            })
        });
        let layer = if season_preview {
            None
        } else {
            self.sample.as_mut().or(self.live.as_mut())
        };
        if intro.is_none() && end.is_none() && reaction.is_none() && layer.is_none() {
            return false;
        }
        self.scratch.clear();
        self.scratch.extend_from_slice(p);
        if intro.is_some() || end.is_some() || reaction.is_some() {
            let intensity = d.awake.intensity.min(100) as f32 / 100.;
            let scale = intro.map_or(1., |f| 1. - 0.36 * intensity * (1. - ease(f / 0.75)));
            for (i, px) in p.chunks_exact_mut(4).enumerate() {
                let x = i as i32 % w;
                let y = i as i32 / w;
                let u = (x as f32 + 0.5) / w as f32 - 0.5;
                let v = (y as f32 + 0.5) / h as f32 - 0.5;
                let r = u.hypot(v);
                let mut opacity = 1.;
                let mut light = 0.;
                let mut color = 0xffffff;
                let mut dx = 0;
                let mut dy = 0;
                if let Some(t) = intro {
                    opacity = ease((t - r * 0.46) / 0.46);
                    light = intensity
                        * ((1. - r * 10.).max(0.) * (1. - (t - 0.12).abs() * 6.).max(0.)
                            + (1. - (u + 1.86 - t * 2.75).abs() * 8.).max(0.) * 0.48);
                } else if let Some((k, t, s, c)) = reaction {
                    let f = (t * std::f32::consts::PI).sin() * s.min(100) as f32 / 100.;
                    color = c;
                    light = f * match k {
                        "plug" => {
                            (1. - (u + 0.65 - t * 1.3 + 0.04 * (v * 36.).sin()).abs() * 7.).max(0.)
                        }
                        "unplug" => {
                            opacity = 1. - f * (v + 0.5);
                            0.12
                        }
                        "offline" => {
                            if (y / 4 + (t * 23.) as i32) % 5 == 0 {
                                dx = (f * 6.) as i32
                            }
                            0.16
                        }
                        "full_media" | "window_media" | "game_media" => {
                            dy = (f * (u * 8. + t * 7.).sin() * 3.) as i32;
                            0.16
                        }
                        "game" | "long_game" => (t * 9.).sin().abs() * 0.68,
                        "returning" => 1. - r,
                        "online" | "cpu_hot" | "gpu_hot" | "ram" | "low" => {
                            (1. - (r - t * 0.64).abs() * 16.).max(0.)
                        }
                        _ => 0.12,
                    };
                }
                let sx = ((u / scale + 0.5) * w as f32).floor() as i32 + dx;
                let sy = ((v / scale + 0.5) * h as f32).floor() as i32 + dy;
                if sx >= 0 && sx < w && sy >= 0 && sy < h {
                    let at = ((sy * w + sx) * 4) as usize;
                    px.copy_from_slice(&self.scratch[at..at + 4])
                } else {
                    px.fill(0)
                }
                if let Some(t) = end {
                    let noise = (i as u32).wrapping_mul(2654435761) as f32 / u32::MAX as f32;
                    opacity *= ease((noise - t * 1.3 + 0.3) / 0.3)
                }
                let tint = color.to_le_bytes();
                if intro.is_some_and(|f| f > 0.28) || reaction.is_some() {
                    light *= px[3] as f32 / 255.
                }
                for j in 0..4 {
                    px[j] = (px[j] as f32 * opacity * (1. - light)
                        + (if j == 3 { 255 } else { tint[j] }) as f32 * light)
                        as u8;
                }
            }
        }
        if let Some(clip) = layer.filter(|_| end.is_none()) {
            clip.draw(ms, w, h, p)
        }
        true
    }
    pub fn restore(&self, p: &mut [u8]) {
        p.copy_from_slice(&self.scratch)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_clocks_and_priority() {
        let mut d = Data::default();
        d.calendar.enabled = true;
        let mut show = Show {
            boot: Some(0),
            ..Default::default()
        };
        d.awake.preview = true;
        show.advance(&mut d, 1000, true, true, true, false);
        assert_eq!(show.preview, Some(1000));
        assert_eq!(show.boot, Some(0));
        show.trigger(&d, "occasion", Some(0), 1000);
        show.trigger(&d, "plug", None, 1200);
        assert!(show.live.as_ref().unwrap().special);
        let mut p = vec![90; 64 * 32 * 4];
        let copy = p.clone();
        assert!(show.overlay(&d, 1200, 1200, 64, 32, &mut p, false));
        assert_ne!(p, copy);
        show.restore(&mut p);
        assert_eq!(p, copy);
        show.advance(&mut d, 2600, true, true, true, false);
        assert!(show.boot.is_none() && show.preview.is_some());
        show.advance(&mut d, 7000, true, true, true, false);
        assert!(show.live.is_none());
    }
}

pub fn salutation(hour: u32, battery: Option<i32>, low: i32) -> &'static str {
    if battery.is_some_and(|n| n > 0 && n <= low) {
        return "A little battery left.";
    }
    match hour {
        5..=11 => "Good morning.",
        12..=16 => "Good afternoon.",
        17..=21 => "Good evening.",
        _ => "Hello, night owl.",
    }
}
