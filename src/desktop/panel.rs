use super::*;
pub(super) unsafe fn block(dc: HDC, x: i32, y: i32, w: i32, h: i32, col: u32, r: i32) {
    let b = CreateSolidBrush(col);
    let old = SelectObject(dc, b);
    let pen = SelectObject(dc, GetStockObject(NULL_PEN));
    RoundRect(dc, x, y, x + w, y + h, r, r);
    SelectObject(dc, old);
    SelectObject(dc, pen);
    DeleteObject(b);
}
use sentinel::dialogue::{lines, ROWS};
use std::collections::HashMap;
mod extra;
const PAGES: [&str; 12] = [
    "Overview",
    "Appearance",
    "Monitoring",
    "Dialogue",
    "Performance",
    "Diagnostics",
    "Updates",
    "Settings",
    "History",
    "Reminders",
    "Automation",
    "Celebrations",
];
const WHITE: u32 = 0xf6f6fa;
const DIM: u32 = 0xa3a4b1;
const RED: u32 = 0xff4759;
const CARD: u32 = 0x1d1e24;
const EDGE: u32 = 0x303139;
const BG: u32 = 0x111216;
type Area = (i32, i32, i32, i32);
fn inside(a: Area, x: i32, y: i32) -> bool {
    x >= a.0 && x < a.0 + a.2 && y >= a.1 && y < a.1 + a.3
}
struct Canvas {
    buf: Surface,
    d: i32,
    fonts: HashMap<(i32, bool, String), HFONT>,
    hits: Vec<(Area, String)>,
    mouse: (i32, i32),
    fade: i32,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            for f in self.fonts.values() {
                DeleteObject(*f);
            }
        }
    }
}
impl Canvas {
    fn px(&self, x: i32) -> i32 {
        (x * self.d).div_euclid(96)
    }
    fn width(&self) -> i32 {
        self.buf.w * 96 / self.d
    }
    fn height(&self) -> i32 {
        self.buf.h * 96 / self.d
    }
    unsafe fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        let (l, t, b, e) = (self.px(x), self.px(y), self.px(x + w), self.px(y + h));
        if e <= 0 || t >= self.buf.h || b <= l || e <= t {
            return;
        }
        let r = self.px(r).min((b - l) / 2).min((e - t) / 2);
        let stride = self.buf.w;
        let height = self.buf.h;
        GdiFlush();
        let p =
            std::slice::from_raw_parts_mut(self.buf.p.cast::<u32>(), (stride * height) as usize);
        for j in t.max(0)..e.min(height) {
            let dy = (r - (j - t).min(e - 1 - j)).max(0);
            let dx = if dy == 0 {
                0.
            } else {
                r as f32 - ((r * r) as f32 - (dy as f32 - 0.5).powi(2)).sqrt()
            };
            let a = l + dx.ceil() as i32;
            let z = b - dx.ceil() as i32;
            let row = &mut p[(j * stride) as usize..((j + 1) * stride) as usize];
            if a.max(0) < z.min(stride) {
                row[a.max(0) as usize..z.min(stride) as usize].fill(color)
            }
            if dx.fract() > 0. {
                for k in [a - 1, z] {
                    if let Some(v) = row.get_mut(k as usize) {
                        *v = mix(color, *v, (dx.fract() * 100.) as u32)
                    }
                }
            }
        }
    }
    unsafe fn text(
        &mut self,
        s: &str,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        col: u32,
        bold: bool,
        align: u32,
    ) {
        self.face(s, x, y, w, size, col, bold, align, "Segoe UI")
    }
    unsafe fn face(
        &mut self,
        s: &str,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        col: u32,
        bold: bool,
        align: u32,
        family: &str,
    ) {
        if y + size + 10 < 0 || y > self.height() || w <= 0 {
            return;
        }
        let sz = self.px(size);
        let f = *self
            .fonts
            .entry((sz, bold, family.into()))
            .or_insert_with(|| {
                CreateFontW(
                    -sz,
                    0,
                    0,
                    0,
                    if bold { 650 } else { 400 },
                    0,
                    0,
                    0,
                    1,
                    7,
                    0,
                    4,
                    0,
                    wide(family).as_ptr(),
                )
            });
        let dc = self.buf.dc;
        let old = SelectObject(dc, f);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, col.swap_bytes() >> 8);
        DrawTextW(
            dc,
            wide(s).as_ptr(),
            -1,
            &mut RECT {
                left: self.px(x),
                top: self.px(y),
                right: self.px(x + w),
                bottom: self.px(y + size + 9),
            },
            DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | align,
        );
        SelectObject(dc, old);
    }
    fn hit(&mut self, a: Area, id: &str) -> bool {
        self.hits.push((a, id.into()));
        inside(a, self.mouse.0, self.mouse.1)
    }
    unsafe fn tile(&mut self, a: Area, id: &str, on: bool) {
        let (x, y, w, h) = a;
        let hover = self.hit(a, id);
        let bg = if on { 0x301d25 } else { CARD };
        self.rect(x, y, w, h, 10, if on { RED } else { EDGE });
        self.rect(
            x + 1,
            y + 1,
            w - 2,
            h - 2,
            9,
            if hover {
                mix(bg, 0x484751, self.fade as u32)
            } else {
                bg
            },
        );
    }
    unsafe fn button(&mut self, a: Area, id: &str, t: &str, on: bool) {
        self.tile(a, id, on);
        self.text(
            t,
            a.0 + 5,
            a.1 + (a.3 - 23) / 2,
            a.2 - 10,
            14,
            if on { RED } else { WHITE },
            true,
            DT_CENTER,
        )
    }
    unsafe fn section(&mut self, x: i32, y: &mut i32, w: i32, t: &str) {
        *y += 10;
        self.text(t, x, *y, w, 15, WHITE, true, 0);
        *y += 33;
    }
    unsafe fn row(&mut self, x: i32, y: &mut i32, w: i32, id: &str, t: &str, v: &str) {
        let a = (x, *y, w, 44);
        let hot = !id.is_empty() && self.hit(a, id);
        self.rect(
            x,
            *y,
            w,
            44,
            8,
            if hot {
                mix(CARD, 0x454651, self.fade as u32)
            } else {
                CARD
            },
        );
        let select = matches!(id, "opt11" | "opt18" | "full" | "key");
        let toggle = matches!(v, "On" | "Off");
        let space = if toggle {
            70
        } else if id.is_empty() {
            w / 2
        } else {
            (w / 2).min(220)
        };
        self.text(t, x + 16, *y + 10, w - space - 20, 14, WHITE, false, 0);
        if toggle {
            let on = v == "On";
            self.rect(
                x + w - 56,
                *y + 12,
                38,
                20,
                10,
                if on { RED } else { 0x494b55 },
            );
            self.rect(x + w - if on { 35 } else { 53 }, *y + 15, 14, 14, 7, WHITE)
        } else if select {
            self.text(
                &format!("{v}   ›"),
                x + w - space,
                *y + 10,
                space - 16,
                14,
                WHITE,
                true,
                DT_RIGHT,
            )
        } else if !id.is_empty() {
            self.text("−", x + w - space, *y + 6, 28, 19, DIM, false, DT_CENTER);
            self.text(
                v,
                x + w - space + 29,
                *y + 10,
                space - 74,
                14,
                WHITE,
                true,
                DT_CENTER,
            );
            self.text("+", x + w - 40, *y + 6, 28, 19, DIM, false, DT_CENTER);
            self.hits
                .push(((x + w - space, *y, space / 2, 44), format!("-{id}")));
        } else {
            self.text(
                v,
                x + w - space,
                *y + 10,
                space - 14,
                14,
                DIM,
                false,
                DT_RIGHT,
            )
        }
        *y += 48;
    }
    unsafe fn icon(&mut self, i: usize, x: i32, y: i32, c: u32) {
        let lines: &[(i32, i32, i32, i32)] = match i {
            0 => {
                for a in [0, 10] {
                    for b in [0, 10] {
                        self.rect(x + a, y + b, 7, 7, 2, c)
                    }
                }
                return;
            }
            1 => &[
                (1, 13, 13, 1),
                (13, 1, 17, 5),
                (17, 5, 5, 17),
                (5, 17, 1, 17),
                (1, 17, 1, 13),
                (10, 4, 14, 8),
            ],
            2 => &[
                (0, 9, 4, 9),
                (4, 9, 7, 2),
                (7, 2, 11, 16),
                (11, 16, 14, 9),
                (14, 9, 18, 9),
            ],
            3 => &[
                (1, 2, 17, 2),
                (17, 2, 17, 13),
                (17, 13, 8, 13),
                (8, 13, 3, 17),
                (3, 17, 3, 13),
                (3, 13, 1, 13),
                (1, 13, 1, 2),
                (6, 7, 12, 7),
            ],
            4 => &[
                (1, 15, 1, 8),
                (1, 8, 5, 3),
                (5, 3, 13, 3),
                (13, 3, 17, 8),
                (17, 8, 17, 15),
                (17, 15, 1, 15),
                (8, 12, 13, 7),
            ],
            5 => &[(2, 16, 2, 10), (8, 16, 8, 2), (14, 16, 14, 6)],
            6 => &[
                (9, 1, 9, 12),
                (4, 7, 9, 12),
                (9, 12, 14, 7),
                (1, 13, 1, 17),
                (1, 17, 17, 17),
                (17, 17, 17, 13),
            ],
            8 => &[
                (1, 7, 5, 7),
                (1, 7, 1, 3),
                (1, 7, 6, 2),
                (6, 2, 13, 2),
                (13, 2, 17, 6),
                (17, 6, 17, 12),
                (17, 12, 13, 16),
                (13, 16, 6, 16),
                (6, 16, 3, 13),
                (9, 5, 9, 10),
                (9, 10, 12, 11),
            ],
            9 => &[
                (2, 14, 4, 11),
                (4, 11, 4, 6),
                (4, 6, 7, 3),
                (7, 3, 11, 3),
                (11, 3, 14, 6),
                (14, 6, 14, 11),
                (14, 11, 16, 14),
                (16, 14, 2, 14),
                (8, 17, 10, 17),
                (9, 1, 9, 3),
            ],
            10 => &[
                (10, 1, 3, 10),
                (3, 10, 9, 10),
                (9, 10, 7, 17),
                (7, 17, 16, 7),
                (16, 7, 10, 7),
                (10, 7, 10, 1),
            ],
            _ => {
                for (a, b) in [(4, 3), (12, 9), (7, 15)] {
                    self.rect(x, y + b, 18, 2, 1, c);
                    self.rect(x + a, y + b - 2, 5, 6, 2, c)
                }
                return;
            }
        };
        let scale = self.d as f32 / 96.;
        let sx = self.px(x);
        let sy = self.px(y);
        let stride = self.buf.w;
        GdiFlush();
        let pixels = self.buf.bytes();
        for &(a, b, u, v) in lines {
            let (dx, dy) = ((u - a) as f32, (v - b) as f32);
            for j in -2..(20. * scale) as i32 {
                for k in -2..(20. * scale) as i32 {
                    let (xx, yy) = (k as f32 / scale - a as f32, j as f32 / scale - b as f32);
                    let t = ((xx * dx + yy * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
                    let alpha = (0.5
                        + scale * (0.85 - ((xx - dx * t).powi(2) + (yy - dy * t).powi(2)).sqrt()))
                    .clamp(0., 1.);
                    if alpha > 0. {
                        let pos = (((sy + j) * stride + sx + k) * 4) as usize;
                        if let Some(p) = pixels.get_mut(pos..pos + 4) {
                            let m = mix(
                                u32::from_le_bytes(p.try_into().unwrap()),
                                c,
                                (alpha * 100.) as u32,
                            );
                            p.copy_from_slice(&m.to_le_bytes())
                        }
                    }
                }
            }
        }
    }
}
fn mix(a: u32, b: u32, t: u32) -> u32 {
    let mut v = 0;
    for k in [0, 8, 16] {
        v |= ((((a >> k) & 255) * (100 - t) + ((b >> k) & 255) * t) / 100) << k
    }
    v
}
struct Art {
    logo: Emblem,
    s: Surface,
}
impl Art {
    unsafe fn new(k: skin::Skin, w: i32, thumb: bool) -> Self {
        let logo = Emblem::styled(w, k, thumb);
        let s = Surface::new(logo.w, logo.h);
        Self { logo, s }
    }
    unsafe fn draw(&mut self, b: &Canvas, a: Area, c: &Config, m: Mode, t: u64) {
        self.logo.paint(c, m, t, self.s.bytes());
        let k = (a.2 as f32 / self.s.w as f32).min(a.3 as f32 / self.s.h as f32);
        let w = b.px((self.s.w as f32 * k) as i32);
        let h = b.px((self.s.h as f32 * k) as i32);
        GdiAlphaBlend(
            b.buf.dc,
            b.px(a.0 + a.2 / 2) - w / 2,
            b.px(a.1 + a.3 / 2) - h / 2,
            w,
            h,
            self.s.dc,
            0,
            0,
            self.s.w,
            self.s.h,
            blend(),
        );
    }
}
pub struct Panel {
    editor: extra::Editor,
    pub restart: bool,
    pub h: HWND,
    pub page: usize,
    pub diagnostics: Vec<String>,
    pub info: Vec<String>,
    pub action: u8,
    pub simulate: Option<String>,
    pub test: bool,
    pub bound: bool,
    pub serial: u64,
    pub history: Vec<String>,
    pub speech: Vec<String>,
    b: Canvas,
    x: i32,
    y: i32,
    drag: Option<(i32, i32)>,
    resize: bool,
    scroll: i32,
    max: i32,
    skins: Vec<skin::Skin>,
    thumbs: HashMap<String, Art>,
    live: Option<Art>,
    next: u64,
    note: String,
    events: Vec<String>,
    hover: String,
}
fn yes(v: bool) -> &'static str {
    if v {
        "On"
    } else {
        "Off"
    }
}
fn state(m: Mode) -> &'static str {
    if m.high && m.full {
        "Fullscreen + RAM"
    } else if m.hidden {
        "Hidden"
    } else if m.full {
        "Fullscreen"
    } else if m.high {
        "Memory saver"
    } else if m.interval == 0 {
        "Static"
    } else {
        "Desktop"
    }
}
impl Panel {
    pub unsafe fn open(c: &Config) -> Self {
        let h = window("Sentinel settings");
        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt);
        if let Some([x, y, _, _]) = c.panel {
            pt = POINT { x, y }
        }
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of_val(&mi) as _;
        GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi);
        let a = mi.rcWork;
        SetWindowPos(h, HWND_TOPMOST, a.left, a.top, 1, 1, SWP_NOACTIVATE);
        let d = GetDpiForWindow(h).clamp(96, 384) as i32;
        let [x, y, w, hg] = c.panel.unwrap_or([
            a.left + (a.right - a.left - 960 * d / 96) / 2,
            a.top + (a.bottom - a.top - 640 * d / 96) / 2,
            960,
            640,
        ]);
        let w = (w.clamp(660, 2560) * d / 96).min(a.right - a.left);
        let hg = (hg.clamp(500, 1600) * d / 96).min(a.bottom - a.top);
        let x = x.clamp(a.left, a.right - w);
        let y = y.clamp(a.top, a.bottom - hg);
        SetWindowPos(h, HWND_TOPMOST, x, y, w, hg, SWP_NOACTIVATE);
        let _ = fs::create_dir_all(skin::root().with_file_name("Import"));
        Self {
            restart: false,
            editor: Default::default(),
            h,
            page: 0,
            x,
            y,
            b: Canvas {
                buf: Surface::new(w, hg),
                d,
                fonts: HashMap::new(),
                hits: vec![],
                mouse: (-1, -1),
                fade: 0,
            },
            serial: 0,
            history: vec![],
            speech: vec![],
            info: vec![],
            diagnostics: vec![],
            action: 0,
            simulate: None,
            test: false,
            bound: true,
            scroll: 0,
            max: 0,
            drag: None,
            resize: false,
            skins: skin::catalog(),
            thumbs: HashMap::new(),
            live: None,
            next: 0,
            note: String::new(),
            events: lines().into_keys().collect(),
            hover: String::new(),
        }
    }
    pub unsafe fn draw(
        &mut self,
        c: &Config,
        m: Mode,
        clock: u64,
        dirty: bool,
        mon: &monitor::Monitor,
        d: &companion::Data,
    ) {
        let preview = !self.editor.detail && matches!(self.page, 0 | 1) && self.scroll < 170;
        if !dirty && (self.scroll > 0 || !preview || m.interval == 0 || clock < self.next) {
            return;
        }
        self.next = clock + 160;
        let b = &mut self.b;
        let (w, h) = (b.width(), b.height());
        let side = if w < 800 { 176 } else { 208 };
        let x = side + 28;
        let width = w - x - 28;
        let mut y = 92 - self.scroll;
        let o = &c.awareness;
        let page = self.page;
        let reading = |i: usize| {
            mon.readings[i]
                .map(|v| format!("{v}{}", if i == 3 || i == 4 { " °C" } else { "%" }))
                .unwrap_or_else(|| "Unavailable".into())
        };
        let current = self
            .skins
            .iter()
            .find(|s| s.id == c.emblem)
            .unwrap_or(&self.skins[0]);
        let style = self
            .skins
            .iter()
            .find(|s| s.id == c.dialogue_skin)
            .unwrap_or(&self.skins[4]);
        let hero = |b: &mut Canvas| {
            b.rect(x, y, width, 146, 14, EDGE);
            b.rect(x + 1, y + 1, width - 2, 144, 13, 0x1b1b21);
            let a = width * 43 / 100;
            for i in 0..18 {
                b.rect(x + 9 + i * 8, y + 14, 1, 118, 0, 0x222127);
            }
            b.text(
                &current.name,
                x + a,
                y + 23,
                width - a - 12,
                24,
                WHITE,
                true,
                0,
            );
            b.text(
                &format!("{}   /   {} px", state(m), c.width),
                x + a,
                y + 61,
                width - a - 10,
                14,
                DIM,
                false,
                0,
            );
            b.rect(
                x + a,
                y + 102,
                8,
                8,
                4,
                if c.visible { 0x63d6a2 } else { DIM },
            );
            b.text(
                if c.visible {
                    "Emblem enabled"
                } else {
                    "Emblem hidden"
                },
                x + a + 16,
                y + 95,
                width - a - 20,
                13,
                WHITE,
                false,
                0,
            );
        };
        if dirty {
            b.hits.clear();
            b.rect(0, 0, w + 2, h + 2, 0, BG);
            if page == 0 || page == 1 && !self.editor.detail {
                hero(b);
            }
        }
        if preview {
            if self
                .live
                .as_ref()
                .is_none_or(|a| a.logo.skin.id != current.id)
            {
                self.live = Some(Art::new(current.clone(), 200, false))
            }
            if !dirty {
                hero(b)
            }
            self.live.as_mut().unwrap().draw(
                b,
                (x + 8, y + 8, width * 43 / 100 - 18, 130),
                c,
                m,
                clock,
            )
        } else {
            self.live = None
        }
        if page != 1 {
            self.thumbs.clear()
        }
        if dirty {
            macro_rules! row {
                ($id:expr,$title:expr,$val:expr) => {
                    b.row(x, &mut y, width, $id, $title, $val)
                };
            }
            macro_rules! sec {
                ($title:expr) => {
                    b.section(x, &mut y, width, $title)
                };
            }
            macro_rules! opt {
                ($i:expr) => {{
                    let i = $i;
                    let (k, _, _, max, _) = ROWS[i];
                    let n = o.get(k);
                    let v = match k {
                        "Personality" if !d.active.is_empty() => d.active.clone(),
                        "Personality" => ["Gamer", "Sarcastic", "Professional"][n as usize].into(),
                        "Position" => ["Above left", "Above right", "Below left", "Below right"]
                            [n as usize]
                            .into(),
                        _ if max == 1 => yes(n != 0).into(),
                        _ => n.to_string(),
                    };
                    row!(&format!("opt{i}"), k, &v);
                }};
            }
            let cols = if width >= 590 { 4 } else { 2 };
            if page <= 1 && !self.editor.detail {
                y += 154;
            }
            if page == 0 {
                sec!("Performance profile");
                let cw = (width + 8) / cols;
                for (j, i) in [0usize, 3].into_iter().enumerate() {
                    let n = PROFILES[i];
                    let cw = (width + 8) / 2;
                    b.button(
                        (x + j as i32 * cw, y, cw - 8, 40),
                        &format!("p{i}"),
                        n,
                        c.profile as usize == i,
                    )
                }
                y += 46;
                row!("", "Automation", d.status());
                sec!("System readings");
                for (i, n) in ["CPU load", "Memory", "GPU engine", "Battery"]
                    .iter()
                    .enumerate()
                {
                    let u = x + i as i32 % cols * cw;
                    let v = y + i as i32 / cols * 94;
                    b.rect(u, v, cw - 8, 86, 10, CARD);
                    b.text(n, u + 14, v + 10, cw - 26, 13, DIM, false, 0);
                    let r = reading([0, 1, 2, 5][i]);
                    b.text(
                        &r,
                        u + 14,
                        v + 36,
                        cw - 25,
                        if r == "Unavailable" { 15 } else { 23 },
                        WHITE,
                        true,
                        0,
                    );
                }
                y += 94 * 4 / cols;
                sec!("Recent activity");
                for t in [
                    self.history
                        .first()
                        .map_or("No events this session", String::as_str),
                    self.speech
                        .first()
                        .map_or("No recent dialogue", String::as_str),
                ] {
                    b.text(t, x, y, width, 14, DIM, false, 0);
                    y += 24
                }
                b.text(
                    &format!(
                        "Version 0.4.0    /    {}",
                        self.info
                            .get(1)
                            .filter(|s| !s.is_empty())
                            .map_or("No update data", String::as_str)
                    ),
                    x,
                    y,
                    width,
                    13,
                    DIM,
                    false,
                    0,
                );
                y += 23;
            }
            if (page == 1 || page == 3) && !self.editor.detail {
                let emblem = page == 1;
                if emblem {
                    b.button(
                        (x, y, width, 36),
                        "seasons",
                        "Seasonal Effects   ›",
                        self.editor.seasons,
                    );
                    y += 44;
                }
                if !emblem {
                    let s = style;
                    b.rect(x, y, width, 110, 14, CARD);
                    let bx = x + 18;
                    let bw = width - 36;
                    let t = s.thickness;
                    if t > 0 {
                        b.rect(bx, y + 16, bw, 76, s.radius, s.border);
                    }
                    b.rect(
                        bx + t,
                        y + 16 + t,
                        bw - 2 * t,
                        76 - 2 * t,
                        s.radius,
                        mix(
                            CARD,
                            s.background,
                            (s.opacity * o.get("Opacity %") / 100) as u32,
                        ),
                    );
                    b.rect(bx + 12, y + 30, 3, 46, 1, s.accent);
                    if s.heading {
                        b.text("SENTINEL", bx + 24, y + 21, bw - 40, 11, s.accent, true, 0)
                    }
                    b.face(
                        [
                            "Ready up. All systems in position!",
                            "Yes, the bubble works. Impressive.",
                            "Dialogue test successful.",
                        ][o.get("Personality") as usize],
                        bx + 24,
                        y + if s.heading { 44 } else { 38 },
                        bw - 36,
                        (o.get("Font size") + s.size - 16).clamp(10, 24),
                        s.text,
                        false,
                        0,
                        &s.font,
                    );
                    y += 120;
                    opt!(18);
                    b.button((x, y, width, 38), "test", "Preview dialogue", false);
                    y += 49;
                }
                sec!(if emblem {
                    "Emblem skins"
                } else {
                    "Dialogue skins"
                });
                let cw = (width + 8) / cols;
                let mut n = 0;
                for (i, s) in self
                    .skins
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.kind == if emblem { "emblem" } else { "dialogue" })
                {
                    let u = x + n % cols * cw;
                    let v = y + n / cols * 128;
                    n += 1;
                    if v > h || v + 121 < 70 {
                        continue;
                    }
                    let sel = s.id == if emblem { &c.emblem } else { &c.dialogue_skin }.as_str();
                    b.tile((u, v, cw - 8, 120), &format!("skin{i}"), sel);
                    if emblem {
                        let art = self
                            .thumbs
                            .entry(s.id.clone())
                            .or_insert_with(|| Art::new(s.clone(), 110, true));
                        art.draw(
                            b,
                            (u + 10, v + 5, cw - 28, 60),
                            &Config::default(),
                            Mode::default(),
                            0,
                        )
                    } else {
                        b.rect(u + 17, v + 15, cw - 42, 41, s.radius.min(16), s.border);
                        b.rect(u + 18, v + 16, cw - 44, 39, s.radius.min(16), s.background);
                        b.rect(u + 28, v + 27, 4, 17, 2, s.accent);
                        b.face("Aa", u + 39, v + 20, cw - 68, 18, s.text, true, 0, &s.font)
                    }
                    b.text(&s.name, u + 6, v + 62, cw - 20, 14, WHITE, true, DT_CENTER);
                    b.text(
                        if i >= 8 { "CUSTOM" } else { "BUILT-IN" },
                        u + 6,
                        v + 86,
                        cw - 20,
                        11,
                        if sel { RED } else { DIM },
                        true,
                        DT_CENTER,
                    );
                }
                y += (n + cols - 1) / cols * 128;
                b.button(
                    (x, y, width / 2 - 4, 37),
                    "import",
                    "Import folders or ZIP",
                    false,
                );
                let id = if emblem { &c.emblem } else { &c.dialogue_skin };
                if self.skins.iter().skip(8).any(|s| s.id == *id) {
                    b.button(
                        (x + width / 2 + 4, y, width / 2 - 4, 37),
                        "remove",
                        "Remove selected",
                        false,
                    )
                }
                y += 44;
                b.text(
                    "Source    %LOCALAPPDATA%\\Sentinel\\Import",
                    x,
                    y,
                    width,
                    13,
                    DIM,
                    false,
                    0,
                );
                y += 30;
                if emblem {
                    sec!("Placement and light");
                    row!("width", "Logo width", &format!("{} px", c.width));
                    let (l, t) = c.pos.unwrap();
                    row!("x", "Horizontal position", &l.to_string());
                    row!("y", "Vertical position", &t.to_string());
                    for (k, t, v) in [
                        ("brightness", "Brightness", c.brightness),
                        ("glow", "Glow", c.glow),
                        ("speed", "Animation speed", c.speed),
                        ("intensity", "Breathing intensity", c.intensity),
                    ] {
                        row!(k, t, &format!("{v}%"))
                    }
                    row!("animate", "Animation", yes(c.animate));
                    row!("top", "Always on top", yes(c.top));
                    row!("pass", "Click-through", yes(c.pass));
                    row!(
                        "full",
                        "Fullscreen",
                        ["Animated", "Static", "Hidden"][c.fullscreen as usize]
                    );
                    self.editor.draw(b, d, 13, x, &mut y, width, &self.events);
                } else {
                    sec!("Delivery");
                    row!("exzGreet", "Startup greeting", yes(d.awake.greeting));
                    for i in (10..=20).filter(|i| *i != 18 && *i != 17) {
                        opt!(i);
                    }
                    sec!("Idle conversation");
                    for i in 42..46 {
                        opt!(i);
                    }
                    sec!("Event dialogue   •   independent cooldowns");
                    for k in self
                        .events
                        .iter()
                        .map(String::as_str)
                        .chain(dialogue::RECOVER)
                    {
                        let label = if let Some(i) = dialogue::RECOVER.iter().position(|v| *v == k)
                        {
                            format!("{} recovery", ROWS[i + 1].0)
                        } else {
                            k.replace('_', " ")
                        };
                        let toggle = dialogue::toggle_key(k);
                        let wait = o.cooldown(k, d.pack());
                        let unit = o.unit(k);
                        let name = match unit {
                            60 => "Minutes",
                            3600 => "Hours",
                            _ => "Seconds",
                        };
                        let mut line = y;
                        let wide = width >= 508;
                        b.row(
                            x,
                            &mut line,
                            if wide { width - 288 } else { width },
                            &format!("event{toggle}"),
                            &label,
                            yes(o.on(toggle)),
                        );
                        if !wide {
                            y = line;
                        }
                        let left = x + width - 280;
                        for (off, w, id, text) in [
                            (0, 38, "less", "−".to_owned()),
                            (42, 76, "value", (wait / unit).to_string()),
                            (122, 38, "more", "+".to_owned()),
                            (166, 114, "unit", format!("{name}  ›")),
                        ] {
                            b.button((left + off, y, w, 44), &format!("{id}:{k}"), &text, false);
                        }
                        y += 48;
                    }
                }
            }
            if page == 2 {
                opt!(0);
                for (title, group, availability, indices) in [
                    (
                        "Network",
                        "network",
                        mon.available[0] || mon.available[1],
                        &[][..],
                    ),
                    (
                        "Power and battery",
                        "power",
                        mon.ac_registered || mon.readings[5].is_some(),
                        &[6][..],
                    ),
                    (
                        "CPU and memory",
                        "usage",
                        mon.readings[1].is_some(),
                        &[1, 2, 4][..],
                    ),
                    (
                        "GPU and temperatures",
                        "graphics",
                        mon.readings[2].is_some(),
                        &[3, 5][..],
                    ),
                    ("USB devices", "usb", mon.usb_registered, &[][..]),
                    ("Media", "media", mon.available[2], &[][..]),
                    ("User activity", "activity", c.profile < 2, &[7][..]),
                ] {
                    let key = format!("monitor-{group}");
                    row!(
                        &key,
                        &format!(
                            "{title}    ·    {}",
                            if availability {
                                "Available"
                            } else {
                                "Unavailable"
                            }
                        ),
                        yes(o.on(&key))
                    );
                    for &i in indices {
                        if i > 5 {
                            opt!(i);
                            continue;
                        }
                        let j = i - 1;
                        let base = 22 + 4 * j;
                        let key = dialogue::METRICS[j];
                        let unit = if j < 3 { "%" } else { " °C" };
                        sec!(&format!(
                            "{}    •    Rearm at {}{}",
                            ROWS[i].0,
                            o.rearm(j),
                            unit
                        ));
                        for (left, right) in [(0, 1), (2, 3), (4, 5)] {
                            let mut bottom = y;
                            for n in [left, right] {
                                let mut line = y;
                                let (id, label, value) = match n {
                                    0 => (
                                        format!("event{key}"),
                                        "Dialogue",
                                        yes(o.on(key)).to_string(),
                                    ),
                                    1 => (format!("opt{i}"), "High", o.get(ROWS[i].0).to_string()),
                                    _ => {
                                        let idx = base + n - 2;
                                        let k = ROWS[idx].0;
                                        let v = if n == 5 {
                                            yes(o.on(k)).to_string()
                                        } else if n == 4 {
                                            o.cooldown(key, d.pack()).to_string()
                                        } else {
                                            o.get(k).to_string()
                                        };
                                        (
                                            format!("opt{idx}"),
                                            ["Rearm gap", "Hold (s)", "Cooldown (s)", "Recovery"]
                                                [n - 2],
                                            v,
                                        )
                                    }
                                };
                                if width < 670 {
                                    b.row(x, &mut y, width, &id, label, &value);
                                    bottom = y;
                                } else {
                                    b.row(
                                        x + (n % 2) as i32 * ((width + 8) / 2),
                                        &mut line,
                                        (width - 8) / 2,
                                        &id,
                                        label,
                                        &value,
                                    );
                                    bottom = line;
                                }
                            }
                            y = bottom;
                        }
                    }
                }
                sec!("Sampling");
                opt!(8);
                opt!(9);
            }
            if page == 4 {
                for (i, desc) in [
                    "24 fps   •   All enabled sensors, dialogue and idle chatter",
                    "12 fps   •   Slower hardware checks, no idle chatter",
                    "6 fps   •   Network, battery and charger alerts only",
                    "Static   •   No dialogue, optional sensors or update checks",
                ]
                .iter()
                .enumerate()
                {
                    if i == 1 || i == 2 {
                        continue;
                    }
                    let on = c.profile as usize == i;
                    b.tile((x, y, width, 86), &format!("p{i}"), on);
                    b.text(
                        PROFILES[i],
                        x + 20,
                        y + 12,
                        width - 40,
                        18,
                        if on { RED } else { WHITE },
                        true,
                        0,
                    );
                    b.text(desc, x + 20, y + 45, width - 32, 14, DIM, false, 0);
                    y += 98;
                }
                row!("", "Operating mode", state(m));
                sec!("Automatic Protection");
                let p = c.protection;
                row!("guard", "RAM protection", yes(p.enabled));
                row!(
                    "",
                    "Protection status",
                    if m.high {
                        "Active"
                    } else if p.enabled {
                        "Standby"
                    } else {
                        "Off"
                    }
                );
                if p.enabled {
                    row!("enter", "Activate at", &format!("{}%", p.activate));
                    row!("recover", "Recover below", &format!("{}%", p.recover));
                    sec!("When RAM protection is active");
                    for (k, t, v) in [
                        ("ramfps", "Limit animation to 12 fps", p.cadence),
                        ("ramtalk", "Suppress dialogue except RAM alerts", p.speech),
                        ("ramsnow", "Suppress seasonal effects", p.particles),
                        ("ramreact", "Disable event pulses", p.reactions),
                        ("rammon", "Slow optional monitoring", p.monitoring),
                        ("ramrem", "Suppress reminder bubbles", p.reminders),
                        ("ramupdates", "Pause update checks", p.updates),
                    ] {
                        row!(k, t, yes(v))
                    }
                }
                sec!("Fullscreen • independent of RAM protection");
                for (k, t, v) in [
                    ("fpass", "Enable click-through", p.auto_pass),
                    (
                        "frestore",
                        "Restore previous click-through on exit",
                        p.restore,
                    ),
                    ("ffps", "Limit animation to 12 fps", p.cap),
                    (
                        "ftalk",
                        "Suppress ordinary dialogue",
                        !o.on("Fullscreen dialogue"),
                    ),
                    ("fsnow", "Suppress seasonal effects", p.quiet_particles),
                    ("fmon", "Slow optional monitoring", p.reduced),
                ] {
                    row!(k, t, yes(v))
                }
            }
            if page == 5 {
                sec!("Runtime");
                for v in self.diagnostics.iter().take(7) {
                    b.text(v, x, y, width, 14, DIM, false, 0);
                    y += 26
                }
                sec!("System sensors");
                for (i, n) in [
                    "CPU",
                    "RAM",
                    "GPU engine",
                    "CPU temperature",
                    "GPU temperature",
                    "Battery",
                ]
                .iter()
                .enumerate()
                {
                    let v = mon.success[i].map_or_else(
                        || reading(i),
                        |(v, t)| {
                            format!(
                                "{}{}{}   •   {}s ago",
                                if mon.readings[i].is_none() {
                                    "Last "
                                } else {
                                    ""
                                },
                                v,
                                if i == 3 || i == 4 { " °C" } else { "%" },
                                GetTickCount64().saturating_sub(t) / 1000
                            )
                        },
                    );
                    row!("", n, &v)
                }
                sec!("Events and suppression");
                if self.history.is_empty() {
                    b.text("Waiting for events", x, y, width, 14, DIM, false, 0);
                    y += 32
                }
                for t in self.history.iter().chain(self.speech.iter()) {
                    b.text(t, x, y, width, 14, DIM, false, 0);
                    y += 26
                }
                opt!(21);
                sec!("Simulate an event");
                for (i, k) in self.events.iter().enumerate() {
                    b.button(
                        (
                            x + i as i32 % 2 * (width / 2),
                            y + i as i32 / 2 * 46,
                            width / 2 - 8,
                            39,
                        ),
                        &format!("sim{k}"),
                        &k.replace('_', " "),
                        false,
                    )
                }
                y += ((self.events.len() as i32 + 1) / 2) * 46;
            }
            if page == 6 {
                row!("", "Installed version", "0.4.0");
                row!("", "Channel", "GitHub stable");
                row!("auto", "Check daily", yes(!c.manual_updates));
                sec!("Release information");
                for v in &self.info {
                    if !v.is_empty() {
                        b.text(v, x, y, width, 14, DIM, false, 0);
                        y += 27
                    }
                }
                y += 18;
                b.button(
                    (x, y, width / 2 - 5, 44),
                    "check",
                    "Check for updates",
                    true,
                );
                b.button(
                    (x + width / 2 + 5, y, width / 2 - 5, 44),
                    "install",
                    "Download and install",
                    false,
                );
                y += 55;
            }
            if page == 7 {
                sec!("Application");
                row!("visible", "Show emblem", yes(c.visible));
                row!("startup", "Start with Windows", yes(c.startup));
                row!(
                    "key",
                    "Cycle profiles",
                    &if !self.bound {
                        "Unavailable".into()
                    } else if c.shortcut == 0 {
                        "Off".into()
                    } else {
                        format!("Ctrl + Alt + {}", (64 + c.shortcut) as char)
                    }
                );
                sec!("Configuration");
                b.text(
                    "%LOCALAPPDATA%\\Sentinel\\emblem.json",
                    x,
                    y,
                    width,
                    14,
                    DIM,
                    false,
                    0,
                );
                y += 34;
                b.button(
                    (x, y, width, 42),
                    "reset",
                    "Restore default preferences",
                    false,
                );
                y += 60;
                sec!("About");
                row!("", "Sentinel", "0.4.0   /   Windows x64");
                row!("", "Rendering", "Native GDI");
                row!("", "Project", "Knoski50 / Sentinel");
            }
            if !matches!(page, 1 | 3) || self.editor.detail {
                self.editor.draw(
                    b,
                    d,
                    if self.editor.seasons { 12 } else { page },
                    x,
                    &mut y,
                    width,
                    &self.events,
                );
            }
            self.max = (y + self.scroll - h + 44).max(0);
            if self.scroll > self.max {
                self.scroll = self.max;
                PostMessageW(self.h, WM_APP + 1, 0, 0);
            }
            b.rect(0, 0, side, h + 2, 0, 0x17181e);
            b.rect(side, 0, 1, h, 0, EDGE);
            b.rect(0, 0, w + 2, 72, 0, 0x17181e);
            b.rect(0, 71, w, 1, 0, EDGE);
            let size = b.px(26);
            DrawIconEx(
                b.buf.dc,
                b.px(18),
                b.px(22),
                brand(size),
                size,
                size,
                0,
                null_mut(),
                DI_NORMAL,
            );
            b.text("SENTINEL", 54, 20, side - 62, 21, WHITE, true, 0);
            b.text(PAGES[page], x, 17, width - 38, 25, WHITE, true, 0);
            if matches!(page, 1 | 3) {
                b.button(
                    (w - 243, 17, 180, 36),
                    "detail",
                    if self.editor.detail {
                        "Back to preferences"
                    } else if page == 1 {
                        "Event reactions"
                    } else {
                        "Custom personalities"
                    },
                    self.editor.detail,
                )
            }
            b.text("×", w - 53, 14, 38, 26, DIM, false, DT_CENTER);
            let gap = ((h - 178) / 12).clamp(24, 43);
            for (i, n) in PAGES.iter().enumerate() {
                let v = 87 + gap * i as i32;
                let hot = b.hit((12, v, side - 24, gap - 4), &format!("nav{i}"));
                let selected = page == i;
                if selected || hot {
                    b.rect(
                        12,
                        v,
                        side - 24,
                        gap - 4,
                        8,
                        if selected {
                            0x372128
                        } else {
                            mix(0x17181e, EDGE, b.fade as u32)
                        },
                    )
                }
                if selected {
                    b.rect(12, v + 7, 3, gap - 18, 1, RED)
                }
                b.icon(i, 28, v + gap / 2 - 11, if selected { RED } else { DIM });
                b.text(
                    n,
                    57,
                    v + gap / 2 - 14,
                    side - 71,
                    15,
                    if selected { WHITE } else { DIM },
                    selected,
                    0,
                );
            }
            b.button(
                (12, h - 90, side - 24, 41),
                "cycle",
                &format!("{}   ›", PROFILES[c.profile as usize]),
                false,
            );
            if self.max > 0 {
                let len = ((h - 120) * (h - 120) / (h - 120 + self.max)).max(25);
                b.rect(
                    w - 10,
                    80 + self.scroll * (h - 120 - len) / self.max,
                    4,
                    len,
                    2,
                    0x52535d,
                )
            }
            b.rect(0, h - 36, w + 2, 40, 0, 0x18191f);
            b.rect(0, h - 36, w, 1, 0, EDGE);
            b.rect(22, h - 21, 8, 8, 4, 0x66d7a6);
            b.text(state(m), 38, h - 29, side - 42, 13, DIM, false, 0);
            b.text(
                if d.save_error {
                    "Error • Could not save companion settings"
                } else if self.note.is_empty() {
                    "Saved   /   Sentinel 0.4.0"
                } else {
                    &self.note
                },
                x,
                h - 29,
                width - 28,
                13,
                DIM,
                false,
                0,
            );
            for i in 0..3 {
                b.rect(w - 10 - 5 * i, h - 10, 3, 3, 1, DIM);
                b.rect(w - 10, h - 10 - 5 * i, 3, 3, 1, DIM)
            }
        }
        GdiFlush();
        for a in b.buf.bytes().iter_mut().skip(3).step_by(4) {
            *a = 255
        }
        b.buf.present(self.h, self.x, self.y);
        if dirty {
            ShowWindow(self.h, SW_SHOWNOACTIVATE);
        }
    }
    pub fn editing(&self, h: HWND) -> bool {
        self.editor.input.as_ref().is_some_and(|v| v.0 == h)
    }
    pub unsafe fn handle(&mut self, m: &MSG, c: &mut Config, d: &mut companion::Data) -> bool {
        if self.editing(m.hwnd) {
            if m.message == WM_KEYDOWN && matches!(m.wParam, 13 | 27) {
                let mut buf = [0; 6400];
                let n = GetWindowTextW(m.hwnd, buf.as_mut_ptr(), 6400);
                let k = self.editor.input.as_ref().unwrap().1.clone();
                self.editor.close();
                self.note.clear();
                if m.wParam == 13 {
                    self.note = self.editor.change(
                        self.h,
                        &k,
                        1,
                        d,
                        &self.events,
                        Some(String::from_utf16_lossy(&buf[..n as usize])),
                    );
                    d.changed = true;
                }
            } else {
                TranslateMessage(m);
                DispatchMessageW(m);
            }
            return false;
        }
        if m.message == WM_LBUTTONDOWN {
            self.editor.close()
        }

        let (px, py) = (m.pt.x - self.x, m.pt.y - self.y);
        let b = &mut self.b;
        let (x, y) = (px * 96 / b.d, py * 96 / b.d);
        let (w, h) = (b.width(), b.height());
        let id = b
            .hits
            .iter()
            .rev()
            .find(|a| inside(a.0, x, y))
            .map(|v| v.1.clone())
            .unwrap_or_default();
        match m.message {
            WM_CLOSE => return true,
            z if z == WM_APP + 1 => return m.wParam == WM_CLOSE as usize,
            z if z == WM_APP + 8 || z == WM_APP + 9 => {
                let mut r: RECT = zeroed();
                GetWindowRect(self.h, &mut r);
                let (a, d) = (r.right - r.left, r.bottom - r.top);
                if a >= 320 && d >= 240 && a <= 6000 && d <= 4000 {
                    self.x = r.left;
                    self.y = r.top;
                    b.d = GetDpiForWindow(self.h).clamp(96, 384) as i32;
                    if a != b.buf.w || d != b.buf.h {
                        b.buf = Surface::new(a, d);
                        self.scroll = 0;
                    }
                }
            }
            WM_MOUSEWHEEL => {
                self.scroll =
                    (self.scroll - (m.wParam >> 16) as i16 as i32 * 3 / 4).clamp(0, self.max)
            }
            WM_LBUTTONDOWN => {
                self.note.clear();
                if y < 72 && id == "detail" {
                    self.editor.seasons = false;
                    self.editor.detail = !self.editor.detail;
                    self.scroll = 0;
                } else if y < 72 {
                    if x > w - 55 {
                        return true;
                    }
                    self.drag = Some((px, py));
                    SetCapture(self.h);
                } else if x > w - 26 && y > h - 26 {
                    self.resize = true;
                    SetCapture(self.h);
                } else if y < h - 36 {
                    let delta = if id.starts_with('-') { -1 } else { 1 };
                    let key = id.trim_start_matches('-');
                    let num = |at: usize| key[at..].parse::<usize>().unwrap_or_default();
                    match key {
                        _ if key.split_once(':').is_some_and(|(cmd, _)| {
                            matches!(cmd, "less" | "more" | "unit" | "value")
                        }) =>
                        {
                            let (cmd, k) = key.split_once(':').unwrap();
                            let o = &mut c.awareness;
                            let unit = o.unit(k);
                            let wait = o.cooldown(k, d.pack());
                            match cmd {
                                "unit" => {
                                    let n = wait / unit;
                                    let options = [
                                        format!("{n} seconds"),
                                        format!("{} minutes", n.min(1440)),
                                        format!("{} hours", n.min(24)),
                                    ];
                                    if let Some(i) = extra::choose(
                                        self.h,
                                        &[&options[0], &options[1], &options[2]],
                                    ) {
                                        let scale = [1, 60, 3600][i];
                                        o.change_wait(k, n * scale, scale);
                                    }
                                }
                                "value" => {
                                    let choices: Vec<_> =
                                        [0, 1, 2, 3, 5, 10, 15, 20, 24, 30, 45, 60, 90, 120]
                                            .into_iter()
                                            .filter(|n| n * unit <= 86400)
                                            .map(|v| v.to_string())
                                            .collect();
                                    let mut labels = vec!["Use inherited cooldown"];
                                    labels.extend(choices.iter().map(String::as_str));
                                    if let Some(i) = extra::choose(self.h, &labels) {
                                        if i == 0 {
                                            o.0.remove(&dialogue::cooldown_key(k));
                                            o.0.remove(&format!("unit:{k}"));
                                        } else {
                                            o.change_wait(
                                                k,
                                                choices[i - 1].parse::<i32>().unwrap() * unit,
                                                unit,
                                            );
                                        }
                                    }
                                }
                                _ => o.change_wait(
                                    k,
                                    wait + if cmd == "less" { -unit } else { unit },
                                    unit,
                                ),
                            }
                        }
                        "seasons" => {
                            self.editor.seasons = true;
                            self.editor.detail = true;
                            self.scroll = 0
                        }
                        "guard" => c.protection.enabled ^= true,
                        "enter" => {
                            c.protection.activate =
                                (c.protection.activate as i32 + delta).clamp(2, 100) as u32
                        }
                        "recover" => {
                            c.protection.recover =
                                (c.protection.recover as i32 + delta).clamp(1, 99) as u32
                        }
                        "ramfps" => c.protection.cadence ^= true,
                        "ramtalk" => c.protection.speech ^= true,
                        "ramsnow" => c.protection.particles ^= true,
                        "ramreact" => c.protection.reactions ^= true,
                        "rammon" => c.protection.monitoring ^= true,
                        "ramrem" => c.protection.reminders ^= true,
                        "ramupdates" => c.protection.updates ^= true,
                        "fpass" => c.protection.auto_pass ^= true,
                        "frestore" => c.protection.restore ^= true,
                        "ffps" => c.protection.cap ^= true,
                        "ftalk" => c.awareness.adjust(19, 1),
                        "fsnow" => c.protection.quiet_particles ^= true,
                        "fmon" => c.protection.reduced ^= true,
                        "cancel" => self.action = 3,
                        _ if key.starts_with("ex") => {
                            self.note =
                                self.editor
                                    .change(self.h, &key[2..], delta, d, &self.events, None);
                            if key != "exsnowtest" {
                                d.changed = true;
                            }
                        }
                        "opt18" => {
                            if let Some(i) =
                                extra::choose(self.h, &["Gamer", "Sarcastic", "Professional"])
                            {
                                d.active.clear();
                                d.changed = true;
                                c.awareness.0.insert("Personality".into(), i as i32);
                            }
                        }
                        "visible" => c.visible = !c.visible,
                        "animate" => c.animate = !c.animate,
                        "pass" => c.pass = !c.pass,
                        "top" => c.top = !c.top,
                        "auto" => c.manual_updates = !c.manual_updates,
                        "cycle" => c.profile = if c.profile == 3 { 0 } else { 3 },
                        "test" => self.test = true,
                        "check" => self.action = 1,
                        "install" => self.action = 2,
                        "startup" => {
                            if startup(!c.startup) {
                                c.startup = !c.startup
                            } else {
                                self.note = "Startup change failed".into()
                            }
                        }
                        "key" => {
                            let mut keys = vec!["None".to_string()];
                            keys.extend(('A'..='Z').map(|c| format!("Ctrl+Alt+{c}")));
                            if let Some(i) = extra::choose(
                                self.h,
                                &keys.iter().map(String::as_str).collect::<Vec<_>>(),
                            ) {
                                c.shortcut = i as u8
                            }
                        }
                        "full" => {
                            if let Some(i) =
                                extra::choose(self.h, &["Animated", "Static", "Hidden"])
                            {
                                c.fullscreen = i as u8
                            }
                        }
                        "opt11" => {
                            if let Some(i) = extra::choose(
                                self.h,
                                &["Above left", "Above right", "Below left", "Below right"],
                            ) {
                                c.awareness.0.insert("Position".into(), i as i32);
                            }
                        }
                        "width" => c.width += delta * 5,
                        "brightness" => c.brightness += delta * 5,
                        "glow" => c.glow += delta * 5,
                        "speed" => c.speed += delta * 5,
                        "intensity" => c.intensity += delta * 5,
                        "x" | "y" => {
                            let p = c.pos.as_mut().unwrap();
                            if key == "x" {
                                p.0 = (p.0 + delta * 5).clamp(-999999, 999999)
                            } else {
                                p.1 = (p.1 + delta * 5).clamp(-999999, 999999)
                            }
                        }
                        "reset" => {
                            if MessageBoxW(
                                self.h,
                                w!("Reset preferences and keep installed skins?"),
                                w!("Sentinel"),
                                MB_YESNO | MB_DEFBUTTON2,
                            ) == IDYES
                            {
                                *c = Config {
                                    pos: c.pos,
                                    panel: c.panel,
                                    startup: c.startup && !startup(false),
                                    ..Default::default()
                                };
                            }
                        }
                        "import" => {
                            let n = d.imports();
                            self.note =
                                format!("{n} imported   •   Existing or invalid folders skipped");
                            self.skins = skin::catalog();
                            self.scroll = 0;
                        }
                        "remove" => {
                            if MessageBoxW(
                                self.h,
                                w!("Remove selected custom skin?"),
                                w!("Sentinel"),
                                MB_YESNO | MB_DEFBUTTON2,
                            ) == IDYES
                            {
                                let id = if self.page == 1 {
                                    &mut c.emblem
                                } else {
                                    &mut c.dialogue_skin
                                };
                                skin::remove(id);
                                *id = if self.page == 1 {
                                    "crimson"
                                } else {
                                    "rog-tactical"
                                }
                                .into();
                                self.skins = skin::catalog();
                                self.thumbs.clear();
                                self.scroll = 0;
                            }
                        }
                        _ if key.starts_with("nav") => {
                            self.editor.seasons = false;
                            self.editor.detail = false;
                            self.page = num(3);
                            self.hover.clear();
                            self.scroll = 0
                        }
                        _ if key.starts_with("skin") => {
                            let s = &self.skins[num(4)];
                            if s.kind == "emblem" {
                                c.emblem = s.id.clone()
                            } else {
                                c.dialogue_skin = s.id.clone()
                            }
                        }
                        _ if key.starts_with("sim") => self.simulate = Some(key[3..].into()),
                        _ if key.starts_with("opt") => {
                            let idx = num(3);
                            if (24..42).contains(&idx) && (idx - 24) % 4 == 0 {
                                let k = dialogue::METRICS[(idx - 24) / 4];
                                let secs = c.awareness.cooldown(k, d.pack());
                                c.awareness.change_wait(k, secs + 5 * delta, 1);
                            } else {
                                c.awareness.adjust(idx, delta)
                            }
                        }
                        _ if key.starts_with("event") || key.starts_with("monitor-") => {
                            if key.starts_with("monitor-") {
                                self.restart = true;
                            }
                            let k = key.strip_prefix("event").unwrap_or(key);
                            c.awareness.0.insert(k.into(), 1 - c.awareness.get(k));
                        }
                        _ if key.starts_with('p') => c.profile = num(1) as u8,
                        _ => {}
                    }
                    c.clamp();
                }
            }
            WM_MOUSEMOVE => {
                b.mouse = (x, y);
                if self.hover != id {
                    self.hover = id;
                    b.fade = 0;
                    SetTimer(self.h, 77, 24, None);
                }
                if self.resize {
                    let a = px.clamp(b.px(660), b.px(2000));
                    let z = py.clamp(b.px(500), b.px(1200));
                    if a != b.buf.w || z != b.buf.h {
                        b.buf = Surface::new(a, z);
                        self.scroll = 0;
                    }
                } else if let Some((dx, dy)) = self.drag {
                    self.x = m.pt.x - dx;
                    self.y = m.pt.y - dy;
                    SetWindowPos(
                        self.h,
                        null_mut(),
                        self.x,
                        self.y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                }
            }
            WM_TIMER => {
                b.fade = (b.fade + 16).min(48);
                if b.fade >= 48 {
                    KillTimer(self.h, 77);
                }
            }
            WM_LBUTTONUP => {
                self.drag = None;
                self.resize = false;
                ReleaseCapture();
                let bounds = Some([self.x, self.y, w, h]);
                if c.panel != bounds || !id.starts_with("ex") {
                    c.panel = bounds;
                    save(c);
                }
            }
            _ => {
                TranslateMessage(m);
                DispatchMessageW(m);
            }
        }
        false
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        unsafe {
            self.editor.close();
            KillTimer(self.h, 77);
            DestroyWindow(self.h);
        }
    }
}

// Independent click-through feedback. Windows retains the submitted DIB.
pub(super) struct Badge {
    h: HWND,
    pub pos: (i32, i32),
}
impl Drop for Badge {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.h);
        }
    }
}
impl Badge {
    pub unsafe fn new(msg: &str, status: &str, x: i32, y: i32, dot: bool) -> Self {
        let h = window("Sentinel status");
        SetWindowLongW(h, GWL_EXSTYLE, (BASE | WS_EX_TRANSPARENT) as _);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of_val(&mi) as _;
        GetMonitorInfoW(
            MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
            &mut mi,
        );
        let r = mi.rcWork;
        SetWindowPos(h, HWND_TOPMOST, x, y, 1, 1, SWP_NOACTIVATE);
        let scale = GetDpiForWindow(h).clamp(96, 384) as i32;
        let lines: Vec<_> = msg.rsplit("  /  ").take(3).collect();
        let (w, t) = if dot {
            (14, 14)
        } else {
            (369, 14 + 24 * lines.len() as i32)
        };
        let (pw, ph) = (w * scale / 96, t * scale / 96);
        let mut b = Canvas {
            buf: Surface::new(pw, ph),
            d: scale,
            fonts: HashMap::new(),
            hits: vec![],
            mouse: (-1, -1),
            fade: 0,
        };
        b.buf.bytes().fill(0);
        b.rect(0, 0, w, t, 7, CARD);
        let color = match status {
            "Failed" => RED,
            "Armed" => 0x53dfa0,
            "Executing" => 0x66c4ff,
            "Disabled" => DIM,
            _ => 0xffba57,
        };
        if dot {
            b.rect(2, 2, 10, 10, 5, color)
        } else {
            b.rect(4, 7, 3, t - 14, 1, color);
            for (i, v) in lines.iter().rev().enumerate() {
                b.text(v, 15, 7 + 24 * i as i32, w - 22, 14, WHITE, true, 0)
            }
        }
        GdiFlush();
        for px in b.buf.bytes().chunks_exact_mut(4) {
            if px[..3] != [0, 0, 0] {
                px[3] = 255
            }
        }
        b.buf.present(
            h,
            (x - if dot { 0 } else { pw / 3 })
                .max(r.left)
                .min((r.right - pw).max(r.left)),
            (y - ph - 4).max(r.top).min((r.bottom - ph).max(r.top)),
        );
        ShowWindow(h, SW_SHOWNOACTIVATE);
        Self { h, pos: (x, y) }
    }
}
