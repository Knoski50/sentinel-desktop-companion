use super::*;
use sentinel::session::*;
use windows_sys::Win32::UI::Input::*;

unsafe fn foreground() -> String {
    let mut pid = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
    if pid == 0 {
        return String::new();
    }
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return String::new();
    }
    let mut path = [0; 1024];
    let mut len = path.len() as u32;
    let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
    CloseHandle(process);
    if ok == 0 {
        return String::new();
    }
    let file = path[..len as usize]
        .rsplit(|c| *c == 92)
        .next()
        .unwrap_or_default();
    String::from_utf16_lossy(file)
        .to_ascii_lowercase()
        .trim_end_matches(".exe")
        .into()
}

#[derive(Default)]
pub struct ActivityInput {
    pub tracker: Tracker,
    keys: bool,
    mouse: bool,
    hits: u8,
    movement: u32,
    limit: u32,
    gesture: bool,
    previous: HWND,
    app: String,
}
unsafe fn listen(h: HWND, usage: u16, on: bool) -> bool {
    let dev = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: usage,
        dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if on { h } else { null_mut() },
    };
    RegisterRawInputDevices(&dev, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0
}
impl ActivityInput {
    unsafe fn subscribe(&mut self, h: HWND, keys: bool, mouse: bool) {
        if keys != self.keys && listen(h, 6, keys) {
            self.keys = keys
        }
        if mouse != self.mouse && listen(h, 2, mouse) {
            self.mouse = mouse
        }
    }
    // Never request a keyboard payload. Only count device notifications.
    pub unsafe fn input(&mut self, l: isize) {
        let mut head: RAWINPUTHEADER = zeroed();
        let header = size_of::<RAWINPUTHEADER>() as u32;
        let mut len = header;
        if GetRawInputData(
            l as _,
            RID_HEADER,
            (&mut head as *mut RAWINPUTHEADER).cast(),
            &mut len,
            header,
        ) != header
        {
            return;
        }
        if head.dwType == RIM_TYPEKEYBOARD && self.keys {
            self.hits = self.hits.saturating_add(1)
        }
        if self.mouse && head.dwType == RIM_TYPEMOUSE && !self.gesture {
            let mut packet: RAWINPUT = zeroed();
            len = size_of::<RAWINPUT>() as u32;
            if GetRawInputData(
                l as _,
                RID_INPUT,
                (&mut packet as *mut RAWINPUT).cast(),
                &mut len,
                header,
            ) == u32::MAX
            {
                return;
            }
            let m = packet.data.mouse;
            if m.usFlags & 1 == 0 {
                self.movement = self
                    .movement
                    .saturating_add(m.lLastX.unsigned_abs())
                    .saturating_add(m.lLastY.unsigned_abs());
            }
            self.gesture = m.Anonymous.Anonymous.usButtonFlags != 0 || self.movement >= self.limit;
        }
    }
    pub unsafe fn reset(&mut self, h: HWND) {
        self.subscribe(h, false, false);
        self.tracker = Tracker::default();
        self.previous = null_mut();
        self.hits = 0;
        self.movement = 0;
        self.gesture = false;
    }
    pub unsafe fn sample(
        &mut self,
        h: HWND,
        o: &sentinel::session::Options,
        mode: Mode,
        source: &str,
        now: u64,
        engine: &mut Engine,
    ) {
        let front = GetForegroundWindow();
        if self.previous != front || self.app.is_empty() {
            self.previous = front;
            self.app = foreground();
        }
        let app = classify(&self.app, source, mode.full, &o.games);
        if self.tracker.current.media() && source.is_empty() {
            self.tracker.cancel_playback();
        }
        let mut li = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut li) == 0 {
            return;
        }
        let idle = GetTickCount().wrapping_sub(li.dwTime) as u64;
        let gesture = self.gesture
            || (o.keyboard || self.tracker.returning) && self.hits > 0
            || self.tracker.returning && !self.keys && !self.mouse && idle < 1000;
        let typing = self.hits >= 2 || app == Work && !self.keys && idle < 1000;
        let events = self.tracker.sample(o, now, app, idle, typing, gesture);
        self.limit = o.motion.clamp(1, 2000);
        self.subscribe(
            h,
            app == Work || self.tracker.returning || self.tracker.waiting && o.keyboard,
            self.tracker.waiting || self.tracker.returning,
        );
        self.hits = 0;
        self.movement = 0;
        self.gesture = false;
        for k in events {
            engine.events.push((k, String::new()))
        }
        engine.retain_context(&self.tracker)
    }
}
use Activity::Work;
impl Drop for ActivityInput {
    fn drop(&mut self) {
        unsafe { self.subscribe(null_mut(), false, false) }
    }
}
