use super::*;
use sentinel::dialogue::*;
pub struct Bubble {
    pub key: &'static str,
    skin: skin::Skin,
    start: u64,
    hold: Option<(u64, i32, i32, i32, i32)>,
    h: HWND,
    font: HFONT,
    s: Surface,
    unit: i32,
    text: String,
    last: Option<(usize, u8, i32, i32, bool)>,
    owner: HWND,
}
impl Bubble {
    pub fn style(&self) -> &str {
        &self.skin.id
    }
    pub fn content(&self) -> String {
        if self.skin.heading {
            self.text.trim_start_matches("SENTINEL\n").into()
        } else {
            self.text.clone()
        }
    }
    pub fn timer(&self) -> &str {
        if self.hold.is_some() {
            "hold"
        } else {
            "25 ms"
        }
    }
    pub fn displayed(&self) -> Option<&str> {
        self.last
            .filter(|k| k.1 > 0 && k.0 > 0)
            .map(|_| self.text.as_str())
    }
    pub unsafe fn new(owner: HWND, key: &'static str, text: String, c: &Config, now: u64) -> Self {
        let o = &c.awareness;
        let skin = skin::load(&c.dialogue_skin, "dialogue");
        let text = if skin.heading {
            format!("SENTINEL\n{text}")
        } else {
            text
        };
        let h = window("Sentinel dialogue");
        SetWindowLongW(h, GWL_EXSTYLE, (BASE | WS_EX_TRANSPARENT) as _);
        let dpi = GetDpiForWindow(owner).max(96) as i32;
        let unit = (dpi * 10 + 48) / 96;
        let font = CreateFontW(
            -(o.get("Font size") + skin.size - 16).clamp(10, 32) * dpi / 96,
            0,
            0,
            0,
            500,
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            wide(&skin.font).as_ptr(),
        );
        let dc = GetDC(h);
        let old = SelectObject(dc, font);
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 24 * unit,
            bottom: 0,
        };
        DrawTextW(
            dc,
            wide(&text).as_ptr(),
            -1,
            &mut rect,
            DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX | DT_EDITCONTROL,
        );
        SelectObject(dc, old);
        ReleaseDC(h, dc);
        let width = (rect.right + 2 * skin.padding * unit / 10).clamp(12 * unit, 31 * unit);
        let height = (rect.bottom + 4 * unit).min(20 * unit);
        SetTimer(owner, 3, 25, None);
        Self {
            skin,
            key,
            start: now,
            hold: None,
            h,
            font,
            s: Surface::new(width, height),
            unit,
            text,
            last: None,
            owner,
        }
    }
    pub unsafe fn update(&mut self, c: &Config, now: u64) -> bool {
        let mut opts;
        let o = if self.skin.typing {
            &c.awareness
        } else {
            opts = c.awareness.clone();
            opts.0.insert("Typewriter".into(), 0);
            &opts
        };
        let s = &self.skin;
        let rgb = |n: u32| n.swap_bytes() >> 8;
        let Some((n, alpha, shift)) = animation(now - self.start, self.text.chars().count(), o)
        else {
            return false;
        };
        let (x, y) = c.pos.unwrap();
        let u = self.unit;
        let (w, h) = (self.s.w, self.s.h);
        let mut bounds: RECT = zeroed();
        GetWindowRect(self.owner, &mut bounds);
        let cx = x + (bounds.right - bounds.left) / 2;
        let cy = y + (bounds.bottom - bounds.top) / 2;
        // Sleep until fade-out while the anchor and the fully typed text are stable.
        let step = if o.on("Typewriter") {
            o.get("Typing ms")
        } else {
            0
        };
        let len = self.text.chars().count();
        let exit =
            self.start + 180 + step as u64 * len as u64 + o.get("Hold seconds") as u64 * 1000;
        let (alpha, shift) = if (!s.entrance && now < exit) || (!s.exit && now >= exit) {
            (255, 0)
        } else {
            (alpha, shift)
        };
        let hold = (exit, cx, cy, o.get("Position"), o.get("Opacity %"));
        if self.hold == Some(hold) && now < exit {
            return true;
        }
        if n == len && alpha == 255 && now < exit {
            SetTimer(self.owner, 3, (exit - now) as u32, None);
            self.hold = Some(hold);
        } else if self.hold.take().is_some() {
            SetTimer(self.owner, 3, 25, None);
        }
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of_val(&mi) as _;
        GetMonitorInfoW(
            MonitorFromPoint(POINT { x: cx, y: cy }, MONITOR_DEFAULTTONEAREST),
            &mut mi,
        );
        let r = mi.rcWork;
        let (bx, _, below) = position(
            [r.left, r.top, r.right, r.bottom],
            (cx, cy),
            (w, h + c.width / 3),
            o.get("Position"),
        );
        let by = (cy + if below { c.width / 3 } else { -h - c.width / 3 } + shift * u / 10)
            .clamp(r.top, (r.bottom - h).max(r.top));
        let key = (n, alpha, bx, by, below);
        if self.last == Some(key) {
            return true;
        }
        let dc = self.s.dc;
        if self
            .last
            .is_none_or(|old| old.0 != n || old.4 != below || old.2 != bx)
        {
            GdiFlush();
            self.s.bytes().fill(0);
            let top = if below { u } else { 0 };
            let t = s.thickness * u / 10;
            let radius = s.radius * u / 5;
            if t > 0 {
                panel::block(dc, 0, top, w, h - u, rgb(s.border), radius)
            }
            panel::block(
                dc,
                t,
                top + t,
                w - 2 * t,
                h - u - 2 * t,
                rgb(s.background).max(1),
                radius,
            );
            if s.pointer {
                let tip = (cx - bx).clamp(2 * u, w - 2 * u);
                let base = if below { u + 1 } else { h - u - 2 };
                let brush = CreateSolidBrush(rgb(s.background));
                let old = SelectObject(dc, brush);
                let pen = SelectObject(dc, GetStockObject(NULL_PEN));
                Polygon(
                    dc,
                    [
                        POINT {
                            x: tip - u,
                            y: base,
                        },
                        POINT {
                            x: tip + u,
                            y: base,
                        },
                        POINT {
                            x: tip,
                            y: if below { 0 } else { h - 1 },
                        },
                    ]
                    .as_ptr(),
                    3,
                );
                SelectObject(dc, old);
                SelectObject(dc, pen);
                DeleteObject(brush);
            }
            panel::block(
                dc,
                u,
                top + u,
                (u / 4).max(2),
                h - 3 * u,
                rgb(s.accent),
                u / 4,
            );
            let old = SelectObject(dc, self.font);
            SetTextColor(dc, rgb(s.text));
            SetBkMode(dc, TRANSPARENT as _);
            let shown: String = self.text.chars().take(n).collect();
            DrawTextW(
                dc,
                wide(&shown).as_ptr(),
                -1,
                &mut RECT {
                    left: s.padding * u / 10,
                    top: top + u * 3 / 2,
                    right: w - s.padding * u / 10,
                    bottom: top + h - u,
                },
                DT_WORDBREAK | DT_NOPREFIX | DT_EDITCONTROL | DT_END_ELLIPSIS,
            );
            SelectObject(dc, old);
            GdiFlush();
            for p in self.s.bytes().chunks_exact_mut(4) {
                if p[..3] != [0, 0, 0] {
                    let a = (o.get("Opacity %") * 255 * s.opacity / 10000).max(p[2] as i32);
                    for v in &mut p[..3] {
                        *v = (*v as i32 * a / 255) as u8
                    }
                    p[3] = a as u8
                }
            }
        }
        let mut b = blend();
        b.SourceConstantAlpha = alpha;
        if UpdateLayeredWindow(
            self.h,
            null_mut(),
            &POINT { x: bx, y: by },
            &SIZE { cx: w, cy: h },
            dc,
            &POINT { x: 0, y: 0 },
            0,
            &b,
            ULW_ALPHA,
        ) == 0
        {
            return false;
        }
        if self.last.is_none() {
            SetWindowPos(
                self.h,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_SHOWWINDOW | SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
            );
        }
        self.last = Some(key);
        true
    }
}
impl Drop for Bubble {
    fn drop(&mut self) {
        unsafe {
            KillTimer(self.owner, 3);
            DeleteObject(self.font);
            DestroyWindow(self.h);
        }
    }
}
