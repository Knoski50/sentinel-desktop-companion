use super::*;
const RED: u32 = 0x4333f5;
const TEXT: u32 = 0xf7f6f6;
const MUTED: u32 = 0xaaa4a6;
const W: i32 = 698;
const H: i32 = 476;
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
        Self {
            h,
            x: (a.left + a.right - W) / 2,
            y: (a.top + a.bottom - H) / 2,
            base: Surface::new(W, H),
            frame: Surface::new(W, H),
            sprite: Surface::new(logo.w, logo.h),
            logo,
            slider: None,
            drag: None,
            failed: false,
        }
    }
    unsafe fn layout(&mut self, c: &Config, mode: Mode) {
        let d = self.base.dc;
        block(d, 0, 0, W, H, 0x191718, 26);
        block(d, 12, 12, 252, 452, 0x100e10, 20);
        block(d, 32, 37, 6, 22, RED, 3);
        label(d, "SENTINEL", 49, 34, 165, 21, TEXT, 0);
        label(d, "EMBLEM    /    01", 33, 67, 200, 12, MUTED, 0);
        block(d, 30, 129, 217, 188, 0x161316, 14);
        label(d, "LIVE PREVIEW", 30, 324, 217, 11, MUTED, DT_CENTER);
        block(d, 31, 401, 214, 42, 0x211f22, 12);
        block(d, 47, 418, 9, 9, RED, 10);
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
            407,
            149,
            14,
            TEXT,
            0,
        );
        label(d, "Overlay settings", 292, 28, 320, 24, TEXT, 0);
        label(d, "×", 639, 20, 42, 23, MUTED, DT_CENTER);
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
        GdiFlush();
        for px in self.base.bytes().chunks_exact_mut(4) {
            if px[..3] != [0, 0, 0] {
                px[3] = 255
            }
        }
    }
    pub unsafe fn draw(&mut self, c: &Config, mode: Mode, clock: u64, dirty: bool) {
        if dirty {
            self.layout(c, mode)
        }
        let changed = self.logo.paint(c, mode, clock, self.sprite.bytes());
        if !dirty && !changed {
            return;
        }
        let d = self.frame.dc;
        BitBlt(d, 0, 0, W, H, self.base.dc, 0, 0, SRCCOPY);
        let width = (c.width * 591 / 382).min(216);
        GdiAlphaBlend(
            d,
            138 - width / 2,
            223 - width / 4,
            width,
            width / 2,
            self.sprite.dc,
            0,
            0,
            self.sprite.w,
            self.sprite.h,
            blend(),
        );
        GdiFlush();
        self.frame.present(self.h, self.x, self.y);
        if dirty {
            ShowWindow(self.h, SW_SHOWNOACTIVATE);
        }
    }
    pub unsafe fn handle(&mut self, m: &MSG, c: &mut Config) -> bool {
        let (x, y) = (m.pt.x - self.x, m.pt.y - self.y);
        match m.message {
            WM_CLOSE => return true,
            id if id == WM_APP + 1 => return m.wParam == WM_CLOSE as usize,
            WM_LBUTTONDOWN => {
                self.failed = false;
                if y < 65 {
                    if x > 630 {
                        return true;
                    }
                    self.drag = Some((x, y));
                    SetCapture(self.h);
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
