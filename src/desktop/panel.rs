use super::*;
const RED: u32 = 0x4333f5;
const TEXT: u32 = 0xf7f6f6;
const MUTED: u32 = 0xaaa4a6;
const W: i32 = 698;
const H: i32 = 548;
const NAV: [usize; 7] = [0, 1, 2, 7, 5, 8, 9];
pub(super) unsafe fn block(dc: HDC, x: i32, y: i32, w: i32, h: i32, col: u32, r: i32) {
    let b = CreateSolidBrush(col);
    let old = SelectObject(dc, b);
    let pen = SelectObject(dc, GetStockObject(NULL_PEN));
    RoundRect(dc, x, y, x + w, y + h, r, r);
    SelectObject(dc, old);
    SelectObject(dc, pen);
    DeleteObject(b);
}
unsafe fn label(
    dc: HDC,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    size: i32,
    color: u32,
    style: u32,
) {
    let f = CreateFontW(
        -size,
        0,
        0,
        0,
        if size >= 20 || size <= 12 { 650 } else { 450 },
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        w!("Segoe UI"),
    );
    let old = SelectObject(dc, f);
    SetBkMode(dc, TRANSPARENT as _);
    SetTextColor(dc, color);
    DrawTextW(
        dc,
        wide(text).as_ptr(),
        -1,
        &mut RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + 28,
        },
        style | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
    SelectObject(dc, old);
    DeleteObject(f);
}
pub struct Panel {
    pub page: usize,
    pub action: u8,
    pub info: Vec<String>,
    pub bound: bool,
    preview_at: u64,
    zoom: i32,
    view: Surface,
    scroll: i32,
    resizing: bool,
    pub diagnostics: Vec<String>,
    pub simulate: Option<String>,
    pub test: bool,
    events: Vec<String>,
    pub h: HWND,
    x: i32,
    y: i32,
    base: Surface,
    frame: Surface,
    logo: Emblem,
    sprite: Surface,
    drag: Option<(i32, i32)>,
    slider: Option<i32>,
    failed: bool,
}
impl Panel {
    pub unsafe fn open() -> Self {
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of_val(&mi) as _;
        GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi);
        let a = mi.rcWork;
        let logo = Emblem::new(154);
        let h = window("Sentinel settings");
        SetWindowPos(
            h,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
        );
        let zoom = (GetDpiForWindow(h) as i32 * 110 / 96)
            .min((a.right - a.left) * 100 / W)
            .max(85);
        let vw = W * zoom / 100;
        let vh = (H * zoom / 100).min(a.bottom - a.top);
        Self {
            preview_at: 0,
            zoom,
            view: Surface::new(vw, vh),
            scroll: 0,
            resizing: false,
            bound: true,
            info: vec![],
            action: 0,
            page: 0,
            diagnostics: vec![],
            simulate: None,
            test: false,
            events: lines().into_keys().collect(),
            h,
            x: (a.left + a.right - vw) / 2,
            y: (a.top + a.bottom - vh) / 2,
            base: Surface::new(W, H),
            frame: Surface::new(W, H),
            sprite: Surface::new(logo.w, logo.h),
            logo,
            slider: None,
            drag: None,
            failed: false,
        }
    }
    unsafe fn layout(&mut self, c: &Config, mode: Mode, mon: &monitor::Monitor) {
        let d = self.base.dc;
        block(d, 0, 0, W, H, 0x191718, 26);
        block(d, 12, 12, 252, H - 24, 0x100e10, 20);
        block(d, 32, 37, 6, 22, RED, 3);
        label(d, "SENTINEL", 49, 34, 165, 21, TEXT, 0);
        label(d, "EMBLEM    /    01", 33, 67, 200, 12, MUTED, 0);
        block(d, 30, 101, 217, 120, 0x161316, 14);
        for (i, name) in [
            "Overlay",
            "System Awareness",
            "Dialogue",
            "Performance",
            "Diagnostics",
            "Updates",
            "About",
        ]
        .iter()
        .enumerate()
        {
            let y = 232 + 30 * i as i32;
            let active = self.page == NAV[i] || matches!(self.page, 3 | 4) && i == 1;
            if active {
                block(d, 30, y, 217, 29, 0x292028, 9);
                block(d, 31, y + 5, 4, 18, RED, 4);
            }
            label(
                d,
                name,
                46,
                y,
                197,
                14,
                if active { TEXT } else { MUTED },
                0,
            );
        }
        block(d, 31, 446, 214, 42, 0x211f22, 12);
        block(d, 47, 463, 9, 9, RED, 10);
        label(
            d,
            if mode.hidden {
                "Hidden"
            } else if mode.full {
                "Fullscreen"
            } else if mode.high {
                "Memory saver"
            } else if !c.animate {
                "Static"
            } else {
                "Desktop"
            },
            68,
            452,
            149,
            14,
            TEXT,
            0,
        );
        label(
            d,
            [
                "Overlay settings",
                "System Awareness",
                "Dialogue",
                "Event switches",
                "Sensor status",
                "Diagnostics",
                "Simulate event",
                "Performance",
                "Updates",
                "About",
            ][self.page],
            292,
            28,
            320,
            24,
            TEXT,
            0,
        );
        label(d, "×", 639, 20, 42, 23, MUTED, DT_CENTER);
        if self.page != 0 {
            self.extra(c, mon)
        } else {
            for (i, (name, v, min, max, unit)) in [
                ("Logo width", c.width, 50, 300, " px"),
                ("Brightness", c.brightness, 10, 100, "%"),
                ("Glow intensity", c.glow, 0, 100, "%"),
                ("Animation speed", c.speed, 25, 200, "%"),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 83 + 42 * i as i32;
                label(d, name, 293, y, 141, 15, TEXT, 0);
                let n = 158 * (v - min) / (max - min);
                block(d, 438, y + 12, 159, 5, 0x494446, 6);
                block(d, 438, y + 12, n + 1, 5, RED, 6);
                block(d, 431 + n, y + 7, 15, 15, TEXT, 15);
                label(d, &format!("{v}{unit}"), 603, y, 64, 14, MUTED, DT_RIGHT);
            }
            block(d, 293, 254, 374, 2, 0x383334, 0);
            for (i, (name, on)) in [
                ("Animation", c.animate),
                ("Always on top", c.top),
                ("Click-through", c.pass),
                ("Launch with Windows", c.startup),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 265 + i as i32 * 32;
                label(d, name, 293, y, 255, 15, TEXT, 0);
                block(d, 628, y + 4, 40, 21, if on { RED } else { 0x484345 }, 22);
                block(d, if on { 649 } else { 631 }, y + 7, 15, 15, TEXT, 16);
            }
            label(d, "Fullscreen", 293, 400, 110, 15, TEXT, 0);
            for (i, name) in ["Animated", "Static", "Hidden"].iter().enumerate() {
                let x = 414 + i as i32 * 85;
                let active = i == c.fullscreen as usize;
                block(
                    d,
                    x,
                    398,
                    83,
                    33,
                    if active { 0x382136 } else { 0x252325 },
                    10,
                );
                label(
                    d,
                    name,
                    x,
                    400,
                    83,
                    14,
                    if active { 0x8170ff } else { MUTED },
                    DT_CENTER,
                );
            }
            label(
                d,
                if self.failed {
                    "Startup change failed"
                } else {
                    "Reset settings"
                },
                293,
                438,
                256,
                13,
                if self.failed { RED } else { MUTED },
                0,
            );
        }
        block(d, 31, 493, 214, 36, 0x38202a, 9);
        label(
            d,
            &format!("{}    ›", PROFILES[c.profile as usize]),
            31,
            497,
            214,
            15,
            TEXT,
            DT_CENTER,
        );
        label(
            d,
            "Drag corner to resize     •     Wheel to scroll",
            292,
            503,
            366,
            13,
            MUTED,
            0,
        );
        GdiFlush();
        for px in self.base.bytes().chunks_exact_mut(4) {
            if px[..3] != [0, 0, 0] {
                px[3] = 255
            }
        }
    }
    pub unsafe fn draw(
        &mut self,
        c: &Config,
        mode: Mode,
        clock: u64,
        dirty: bool,
        mon: &monitor::Monitor,
    ) {
        if dirty {
            self.layout(c, mode, mon)
        }
        if !dirty && (mode.hidden || clock < self.preview_at) {
            return;
        }
        let changed = self.logo.paint(c, mode, clock, self.sprite.bytes());
        if !dirty && !changed {
            return;
        }
        self.preview_at = clock + 120;
        let d = self.frame.dc;
        if dirty {
            BitBlt(d, 0, 0, W, H, self.base.dc, 0, 0, SRCCOPY);
        } else {
            BitBlt(d, 28, 100, 220, 122, self.base.dc, 28, 100, SRCCOPY);
        }
        let width = (c.width * 591 / 382).min(216);
        if !mode.hidden {
            GdiAlphaBlend(
                d,
                138 - width / 2,
                161 - width / 4,
                width,
                width / 2,
                self.sprite.dc,
                0,
                0,
                self.sprite.w,
                self.sprite.h,
                blend(),
            );
        }
        GdiFlush();
        if !dirty {
            let z = self.zoom;
            StretchBlt(
                self.view.dc,
                28 * z / 100,
                100 * z / 100 - self.scroll,
                220 * z / 100,
                122 * z / 100,
                self.frame.dc,
                28,
                100,
                220,
                122,
                SRCCOPY,
            );
        } else {
            StretchBlt(
                self.view.dc,
                0,
                -self.scroll,
                self.view.w,
                H * self.zoom / 100,
                self.frame.dc,
                0,
                0,
                W,
                H,
                SRCCOPY,
            );
            GdiFlush();
            for i in [7, 12, 17] {
                for j in 3..i {
                    let x = self.view.w - j;
                    let y = self.view.h - i + j - 2;
                    let a = ((y * self.view.w + x) * 4) as usize;
                    self.view.bytes()[a..a + 4].copy_from_slice(&[95, 92, 155, 255])
                }
            }
        }
        self.view.present(self.h, self.x, self.y);
        if dirty {
            ShowWindow(self.h, SW_SHOWNOACTIVATE);
        }
    }
    pub unsafe fn handle(&mut self, m: &MSG, c: &mut Config) -> bool {
        let (px, py) = (m.pt.x - self.x, m.pt.y - self.y);
        let (x, y) = (px * 100 / self.zoom, (py + self.scroll) * 100 / self.zoom);
        if m.message == WM_MOUSEWHEEL {
            self.scroll = (self.scroll - ((m.wParam >> 16) as i16 as i32) / 2)
                .clamp(0, (H * self.zoom / 100 - self.view.h).max(0));
            return false;
        }
        if m.message == WM_LBUTTONDOWN && px >= self.view.w - 24 && py >= self.view.h - 24 {
            SetCapture(self.h);
            self.resizing = true;
            return false;
        }
        if m.message == WM_LBUTTONUP {
            self.resizing = false;
        }
        if self.resizing && m.message == WM_MOUSEMOVE {
            self.zoom = (px * 100 / W).clamp(85, 250);
            self.view = Surface::new(W * self.zoom / 100, py.clamp(350, H * self.zoom / 100));
            self.scroll = 0;
            return false;
        }
        match m.message {
            WM_CLOSE => return true,
            id if id == WM_APP + 1 => return m.wParam == WM_CLOSE as usize,
            WM_LBUTTONDOWN => {
                self.failed = false;
                if y < 65 {
                    if x > 630 {
                        return true;
                    }
                    self.drag = Some((px, py));
                    SetCapture(self.h);
                } else if (30..247).contains(&x) && (232..442).contains(&y) {
                    self.page = NAV[((y - 232) / 30) as usize];
                } else if (31..245).contains(&x) && (493..529).contains(&y) {
                    c.profile = (c.profile + 1) % 4;
                } else if self.page != 0 {
                    self.change(x, y, c);
                } else if (78..246).contains(&y) && x >= 424 {
                    self.slider = Some((y - 78) / 42);
                    SetCapture(self.h);
                } else if x >= 288 && (263..391).contains(&y) {
                    match (y - 263) / 32 {
                        0 => c.animate = !c.animate,
                        1 => c.top = !c.top,
                        2 => c.pass = !c.pass,
                        _ => {
                            if startup(!c.startup) {
                                c.startup = !c.startup
                            } else {
                                self.failed = true
                            }
                        }
                    }
                } else if (398..431).contains(&y) && (414..669).contains(&x) {
                    c.fullscreen = ((x - 414) / 85) as u8
                } else if (436..470).contains(&y) && (288..418).contains(&x) {
                    let pos = c.pos;
                    let keep = c.startup && !startup(false);
                    *c = Config::default();
                    c.pos = pos;
                    c.startup = keep;
                    self.failed = keep
                }
            }
            WM_MOUSEMOVE if m.wParam & 1 != 0 => {
                if let Some((dx, dy)) = self.drag {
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
            WM_LBUTTONUP => {
                self.slider = None;
                self.drag = None;
                ReleaseCapture();
                save(c)
            }
            _ => {
                TranslateMessage(m);
                DispatchMessageW(m);
                return false;
            }
        }
        if let Some(i) = self.slider {
            let n = (x - 438).clamp(0, 158);
            match i {
                0 => c.width = 50 + n * 250 / 158,
                1 => c.brightness = 10 + n * 90 / 158,
                2 => c.glow = n * 100 / 158,
                _ => c.speed = 25 + n * 175 / 158,
            }
        }
        false
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.h);
        }
    }
}
impl Panel {
    unsafe fn extra(&self, c: &Config, mon: &monitor::Monitor) {
        let d = self.base.dc;
        let o = &c.awareness;
        let button = |x, w, title: &str| {
            block(d, x, 422, w, 35, 0x332329, 10);
            label(d, title, x, 425, w, 14, 0x9082ff, DT_CENTER);
        };
        if self.page == 7 {
            for (i, n) in PROFILES.iter().enumerate() {
                let y = 80 + i as i32 * 72;
                block(
                    d,
                    292,
                    y,
                    374,
                    64,
                    if i == c.profile as usize {
                        0x38202a
                    } else {
                        0x252325
                    },
                    10,
                );
                label(d, n, 306, y + 4, 345, 16, TEXT, 0);
                label(
                    d,
                    [
                        "All sensors and full animation",
                        "Slower sensors and simplified glow",
                        "Battery, AC and network only",
                        "Static emblem and no dialogue",
                    ][i],
                    306,
                    y + 30,
                    345,
                    14,
                    MUTED,
                    0,
                )
            }
            label(
                d,
                "Cycle shortcut     Ctrl + Alt     •     Click to change",
                292,
                379,
                374,
                14,
                MUTED,
                0,
            );
            button(
                292,
                374,
                &if !self.bound {
                    "Unavailable • click to change".into()
                } else if c.shortcut == 0 {
                    "Off".into()
                } else {
                    format!("Ctrl + Alt + {}", (64 + c.shortcut) as char)
                },
            );
            return;
        }
        if self.page == 8 {
            for (i, t) in self.info.iter().take(11).enumerate() {
                label(d, t, 292, 71 + i as i32 * 27, 374, 14, TEXT, 0)
            }
            label(
                d,
                if c.manual_updates {
                    "Daily checks     Off"
                } else {
                    "Daily checks     On"
                },
                292,
                379,
                374,
                15,
                TEXT,
                0,
            );
            button(292, 180, "Check for updates");
            button(484, 182, "Download & install");
            return;
        }
        if self.page == 9 {
            label(
                d,
                "Sentinel    /    0.2.2    •    Windows x64",
                292,
                90,
                375,
                18,
                TEXT,
                0,
            );
            label(
                d,
                "Knoski50 / sentinel-desktop-companion",
                292,
                136,
                375,
                15,
                MUTED,
                0,
            );
            return;
        }
        if self.page == 5 {
            for (i, t) in self.diagnostics.iter().enumerate() {
                label(d, t, 292, 65 + i as i32 * 24, 375, 14, TEXT, 0)
            }
            block(d, 292, 382, 374, 30, 0x252325, 8);
            label(
                d,
                if o.on("Logging") {
                    "Event log   •   On"
                } else {
                    "Event log   •   Off"
                },
                292,
                383,
                374,
                14,
                TEXT,
                DT_CENTER,
            );
            button(292, 180, "Sensor status");
            button(484, 182, "Simulate event");
            return;
        }
        if self.page == 3 || self.page == 6 {
            for (i, k) in self.events.iter().enumerate() {
                let x = 291 + (i / 12) as i32 * 191;
                let y = 70 + (i % 12) as i32 * 28;
                block(d, x, y, 184, 26, 0x252325, 8);
                label(d, &k.replace('_', " "), x + 9, y - 1, 132, 14, TEXT, 0);
                label(
                    d,
                    if self.page == 6 {
                        "Run"
                    } else if o.on(k) {
                        "On"
                    } else {
                        "Off"
                    },
                    x + 140,
                    y - 1,
                    40,
                    13,
                    if o.on(k) { 0x9185ff } else { MUTED },
                    DT_CENTER,
                );
            }
            button(
                292,
                180,
                if self.page == 6 {
                    "Diagnostics"
                } else {
                    "Back to awareness"
                },
            );
            return;
        }
        if self.page == 4 {
            for (i, name) in [
                "CPU",
                "RAM",
                "GPU engine",
                "CPU temperature",
                "GPU temperature",
                "Battery",
                "Wi-Fi profiles",
                "Internet status",
                "Media session",
                "ASUS profile",
            ]
            .iter()
            .enumerate()
            {
                let y = 75 + i as i32 * 33;
                let v = if i < 6 {
                    mon.success[i].map(|(v, t)| {
                        format!(
                            "{}{} {} · {}s ago",
                            if mon.readings[i].is_none() {
                                "Last "
                            } else {
                                ""
                            },
                            v,
                            if i == 3 || i == 4 { "°C" } else { "%" },
                            GetTickCount64().saturating_sub(t) / 1000
                        )
                    })
                } else if i < 9 && mon.available[i - 6] {
                    Some("Available".to_string())
                } else {
                    None
                };
                label(d, name, 292, y, 210, 15, TEXT, 0);
                label(
                    d,
                    v.as_deref().unwrap_or("Unavailable"),
                    480,
                    y,
                    186,
                    14,
                    MUTED,
                    DT_RIGHT,
                );
            }
            button(292, 180, "Back to awareness");
            button(484, 182, "Diagnostics");
            return;
        }
        let start = if self.page == 1 { 0 } else { 10 };
        for (row, &(k, _, _, max, _)) in ROWS
            .iter()
            .skip(start)
            .take(if start == 0 { 10 } else { 11 })
            .enumerate()
        {
            let y = 74 + 31 * row as i32;
            let v = o.get(k);
            let text = match k {
                "Personality" => ["Gamer", "Sarcastic", "Professional"][v as usize].into(),
                "Position" => {
                    ["Above left", "Above right", "Below left", "Below right"][v as usize].into()
                }
                _ if max == 1 => {
                    if v == 1 {
                        "On".into()
                    } else {
                        "Off".into()
                    }
                }
                _ => v.to_string(),
            };
            label(d, k, 292, y, 202, 15, TEXT, 0);
            block(d, 500, y, 166, 27, 0x282527, 10);
            if max > 1 {
                label(d, "−", 500, y, 30, 17, MUTED, DT_CENTER);
                label(d, "+", 636, y, 30, 17, MUTED, DT_CENTER);
            }
            label(
                d,
                &text,
                530,
                y,
                106,
                14,
                if max == 1 && v == 0 { MUTED } else { 0x9891ff },
                DT_CENTER,
            );
        }
        if self.page == 1 {
            button(292, 180, "Individual events");
            button(484, 182, "Sensor status")
        } else {
            button(292, 374, "Test dialogue")
        }
    }
    fn change(&mut self, x: i32, y: i32, c: &mut Config) {
        if !(291..667).contains(&x) {
            return;
        }
        if self.page == 7 {
            if (80..368).contains(&y) {
                c.profile = ((y - 80) / 72) as u8
            } else if (422..457).contains(&y) {
                c.shortcut = (c.shortcut + 1) % 27
            }
            return;
        }
        if self.page == 8 {
            if (379..410).contains(&y) {
                c.manual_updates = !c.manual_updates
            } else if (422..457).contains(&y) {
                self.action = if x < 480 { 1 } else { 2 }
            }
            return;
        }
        if (422..457).contains(&y) {
            match self.page {
                1 => self.page = if x < 480 { 3 } else { 4 },
                2 => self.test = true,
                4 => self.page = if x < 480 { 1 } else { 5 },
                5 => self.page = if x < 480 { 4 } else { 6 },
                6 => self.page = 5,
                _ => self.page = 1,
            }
            return;
        }
        let o = &mut c.awareness;
        if self.page == 5 && (382..412).contains(&y) {
            o.0.insert("Logging".into(), 1 - o.get("Logging"));
        }
        if matches!(self.page, 3 | 6) && (70..406).contains(&y) {
            let i = ((y - 70) / 28 + 12 * ((x - 291) / 191)) as usize;
            if let Some(k) = self.events.get(i) {
                if self.page == 6 {
                    self.simulate = Some(k.clone());
                } else {
                    o.0.insert(k.clone(), 1 - o.get(k));
                }
            }
        }
        if self.page <= 2 && (74..415).contains(&y) {
            let row = ((y - 74) / 31) as usize;
            if self.page == 1 && row >= 10 {
                return;
            }
            let i = row + if self.page == 2 { 10 } else { 0 };
            if x >= 500 || ROWS[i].3 == 1 {
                o.adjust(i, if x < 583 { -1 } else { 1 })
            }
        }
    }
}
