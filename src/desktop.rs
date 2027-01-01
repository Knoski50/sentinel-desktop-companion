use sentinel::*;
use std::{fs, mem::*, path::PathBuf, ptr::*};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::*, Registry::*, SystemInformation::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn file() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
        .join("Sentinel")
        .join("emblem.json")
}
fn save(c: &Config) {
    let f = file();
    let _ = fs::create_dir_all(f.parent().unwrap());
    let tmp = f.with_extension("tmp");
    if fs::write(&tmp, serde_json::to_vec_pretty(c).unwrap()).is_ok() {
        let _ = fs::rename(tmp, f);
    }
}
struct Surface {
    dc: HDC,
    b: HBITMAP,
    old: HGDIOBJ,
    p: *mut u8,
    w: i32,
    h: i32,
}
impl Surface {
    unsafe fn new(w: i32, h: i32) -> Self {
        let dc = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = zeroed();
        let i = &mut info.bmiHeader;
        i.biSize = size_of::<BITMAPINFOHEADER>() as _;
        i.biWidth = w;
        i.biHeight = -h;
        i.biPlanes = 1;
        i.biBitCount = 32;
        let mut bits = null_mut();
        let b = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        assert!(!bits.is_null() && !dc.is_null());
        Self {
            dc,
            b,
            old: SelectObject(dc, b),
            p: bits.cast(),
            w,
            h,
        }
    }
    unsafe fn bytes(&mut self) -> &mut [u8] {
        std::slice::from_raw_parts_mut(self.p, (self.w * self.h * 4) as usize)
    }
    unsafe fn present(&self, h: HWND, x: i32, y: i32) {
        UpdateLayeredWindow(
            h,
            null_mut(),
            &POINT { x, y },
            &SIZE {
                cx: self.w,
                cy: self.h,
            },
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend(),
            ULW_ALPHA,
        );
    }
}
fn blend() -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: 1,
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.b);
            DeleteDC(self.dc);
        }
    }
}
unsafe fn fullscreen() -> bool {
    let h = GetForegroundWindow();
    if h.is_null()
        || GetAncestor(h, GA_ROOT) != h
        || GetWindowLongW(h, GWL_EXSTYLE) as u32 & (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) != 0
        || IsWindowVisible(h) == 0
        || h == GetDesktopWindow()
        || h == GetShellWindow()
        || IsIconic(h) != 0
    {
        return false;
    }
    let mut name = [0; 80];
    let n = GetClassNameW(h, name.as_mut_ptr(), 80);
    if matches!(
        String::from_utf16_lossy(&name[..n as usize]).as_str(),
        "WorkerW"
            | "Progman"
            | "SHELLDLL_DefView"
            | "Shell_SecondaryTrayWnd"
            | "WallpaperUI"
            | "LivelyWallpaper"
            | "Shell_TrayWnd"
            | "SentinelEmblem"
    ) {
        return false;
    }
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of_val(&m) as _;
    let mut r = zeroed();
    if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m) == 0
        || GetWindowRect(h, &mut r) == 0
    {
        return false;
    }
    let mut client: RECT = zeroed();
    if GetClientRect(h, &mut client) == 0 {
        return false;
    }
    let a = m.rcMonitor;
    if client.right < a.right - a.left || client.bottom < a.bottom - a.top {
        return false;
    }
    r.left <= a.left
        && r.right >= a.right
        && r.top <= a.top
        && r.bottom >= a.bottom
        && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION
}
const BASE: u32 = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    match m {
        WM_POWERBROADCAST if w as u32 == PBT_POWERSETTINGCHANGE && l != 0 => {
            // lParam expires when this callback returns. Copy only the validated DWORD.
            let setting = l as *const windows_sys::Win32::System::Power::POWERBROADCAST_SETTING;
            let id = std::ptr::addr_of!((*setting).PowerSetting).read_unaligned();
            if id.data1 == 0x5d3e9a59
                && id.data2 == 0xe9d5
                && id.data3 == 0x4b00
                && id.data4 == [0xa6, 0xbd, 0xff, 0x34, 0xff, 0x51, 0x65, 0x48]
                && std::ptr::addr_of!((*setting).DataLength).read_unaligned() == 4
            {
                let source = std::ptr::addr_of!((*setting).Data)
                    .cast::<u32>()
                    .read_unaligned();
                PostMessageW(h, WM_APP + 6, source as usize, 0);
            } else {
                PostMessageW(h, WM_APP + 5, m as _, w as _);
            }
            1
        }
        WM_TIMECHANGE | WM_DEVICECHANGE | WM_POWERBROADCAST => {
            PostMessageW(h, WM_APP + 5, m as _, w as _);
            1
        }
        WM_SIZE => {
            if w != SIZE_MINIMIZED as usize {
                PostMessageW(h, WM_APP + 8, w, l);
            }
            0
        }
        WM_DPICHANGED => {
            if l != 0 && GetWindowTextLengthW(h) == 17 {
                let r = *(l as *const RECT);
                SetWindowPos(
                    h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                PostMessageW(h, WM_APP + 9, w, 0);
            } else {
                PostMessageW(h, WM_APP + 1, m as usize, 0);
            }
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as _,
        WM_APP | WM_DISPLAYCHANGE | WM_CLOSE => {
            if m == WM_APP && l as u32 == WM_RBUTTONUP {
                EndMenu();
            }
            PostMessageW(h, WM_APP + 1, m as usize, l);
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
unsafe extern "system" fn menu_proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if (m == WM_ACTIVATE && w & 0xffff == WA_INACTIVE as usize)
        || (m == WM_ACTIVATEAPP && w == 0)
        || m == WM_CANCELMODE
    {
        EndMenu();
    }
    DefWindowProcW(h, m, w, l)
}
unsafe fn window(title: &str) -> HWND {
    CreateWindowExW(
        BASE,
        w!("SentinelEmblem"),
        wide(title).as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    )
}
unsafe fn place(c: &mut Config) {
    let mut r: RECT = zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0);
    c.pos = Some((r.right - c.width * 2 - 10, r.bottom - c.width - 15))
}
unsafe fn startup(on: bool) -> bool {
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = w!("SentinelEmblem");
    if !on {
        return matches!(RegDeleteKeyValueW(HKEY_CURRENT_USER, key, name), 0 | 2);
    }
    let Ok(path) = std::env::current_exe() else {
        return false;
    };
    let data = wide(&format!("\"{}\"", path.display()));
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        key,
        name,
        REG_SZ,
        data.as_ptr().cast(),
        (data.len() * 2) as _,
    ) == 0
}
unsafe fn brand(size: i32) -> HICON {
    LoadImageW(
        GetModuleHandleW(null()),
        101usize as _,
        IMAGE_ICON,
        size,
        size,
        LR_SHARED,
    )
}
pub unsafe fn run() {
    let lock = CreateMutexW(null(), 0, w!("Local\\SentinelEmblem"));
    if lock.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
        return;
    }
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let mut class: WNDCLASSW = zeroed();
    class.hInstance = GetModuleHandleW(null());
    class.lpszClassName = w!("SentinelEmblem");
    class.lpfnWndProc = Some(proc);
    class.hIcon = brand(GetSystemMetrics(SM_CXICON));
    class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    RegisterClassW(&class);
    class.lpszClassName = w!("SentinelMenuOwner");
    class.lpfnWndProc = Some(menu_proc);
    RegisterClassW(&class);
    let h = window("Sentinel");
    if h.is_null() {
        return;
    }
    let mut c: Config = fs::read(file())
        .ok()
        .and_then(|v| serde_json::from_slice(&v).ok())
        .unwrap_or_default();
    c.clamp();
    let mut launch = [0u16; 1024];
    let mut length = size_of_val(&launch) as u32;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
        w!("SentinelEmblem"),
        RRF_RT_REG_SZ,
        null_mut(),
        launch.as_mut_ptr().cast(),
        &mut length,
    ) == 0
    {
        c.startup = std::env::current_exe().is_ok_and(|p| {
            String::from_utf16_lossy(&launch)
                .trim_end_matches('\0')
                .trim_matches('"')
                .eq_ignore_ascii_case(&p.to_string_lossy())
        });
    }
    let active_skin = skin::load(&c.emblem, "emblem");
    c.emblem = active_skin.id.clone();
    c.dialogue_skin = skin::load(&c.dialogue_skin, "dialogue").id;
    if c.pos.is_none() {
        place(&mut c)
    }
    let ico = brand(GetSystemMetrics(SM_CXSMICON));
    let mut tray: NOTIFYICONDATAW = zeroed();
    tray.cbSize = size_of_val(&tray) as _;
    tray.hWnd = h;
    tray.uID = 1;
    tray.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    tray.uCallbackMessage = WM_APP;
    tray.hIcon = if ico.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        ico
    };
    tray.szTip[..8].copy_from_slice(&wide("Sentinel")[..8]);
    Shell_NotifyIconW(NIM_ADD, &tray);
    let restart = RegisterWindowMessageW(w!("TaskbarCreated"));
    let mut drag = None;
    let mut dirty = true;
    let mut mode = Mode::default();
    let mut usb = monitor::Monitor::register(h);
    let (sub, mut ac_registered) = monitor::subscriptions(h);
    let mut monitor = monitor::Monitor::default();
    monitor.ac_registered = ac_registered;
    monitor.usb_registered = !usb.is_null();
    let mut power_sub = Some(sub);
    let mut profile = 255;
    let mut events = Vec::<String>::new();
    let mut speeches = Vec::<String>::new();
    let mut shortcut = 255;
    let mut bound = true;
    let mut updates = update::Updates::default();
    let mut extra = companion::Data::load();
    let mut runner = automation::Runner::default();
    let mut ac_on = false;
    let mut greeted = false;
    let mut stage = 0u8;
    let mut show = awakening::Show::default();
    let mut input = activity::ActivityInput::default();
    let mut session_on = false;
    let mut calendar_check = 0;
    let mut occasion: Option<usize> = None;
    let mut last_date = None;
    let mut startup_occasion = false;
    let mut particle_requested = false;
    let mut special_request = None;
    let mut effect_key = String::new();
    let mut history_line = false;
    let mut preview_line = false;
    let mut engine = Engine::deferred(GetTickCount64());
    engine.pack = extra.pack().cloned();
    let mut bubble: Option<bubble::Bubble> = None;
    let mut test = std::env::args().any(|a| a == "--test-dialogue");
    let mut ram = 0;
    let mut next = 0;
    let mut full = fullscreen();
    let mut logo = Emblem::styled(c.width, active_skin, false);
    let mut surface = Surface::new(logo.w, logo.h);
    let mut width = c.width;
    let mut m: MSG = zeroed();
    SetTimer(h, 1, 500, None);
    let mut panel: Option<Panel> = None;
    if std::env::args().any(|a| a == "--settings") {
        panel = Some(Panel::open(&c))
    }
    let mut simulation: Option<String> = None;
    let mut heartbeat = 500;
    let epoch = std::time::Instant::now();
    let mut frames = pacing::Pacer::default();
    let mut repaint = false;
    let mut notice: Option<panel::Badge> = None;
    let mut dot: Option<panel::Badge> = None;
    let mut last_status = "";
    let mut until = 0;

    let mut particles = season::Effects::default();
    let mut interaction = Interaction::default();
    let mut pass = c.pass;
    let mut shown_key = String::new();
    let mut clock = 0u64;
    let mut prev = 0;
    let mut chat = idle::Schedule::default();
    loop {
        let now = GetTickCount64();
        if extra.wants_ac() != ac_on {
            ac_on = extra.wants_ac();
            profile = 255;
            runner.next = 0;
        }
        if profile != c.profile {
            profile = c.profile;
            dirty = true;
            next = 0;
            monitor.reset(&mut engine);
            monitor = monitor::Monitor::default();
            if (profile >= 2 || !c.awareness.on("monitor-usb")) && !usb.is_null() {
                UnregisterDeviceNotification(usb);
                usb = null_mut()
            }
            if profile < 2 && c.awareness.on("monitor-usb") && usb.is_null() {
                usb = monitor::Monitor::register(h)
            }
            if !ac_on && (profile == 3 || !c.awareness.on("monitor-power")) {
                power_sub.take();
            } else if power_sub.is_none() {
                let (s, r) = monitor::subscriptions(h);
                ac_registered = r;
                power_sub = Some(s);
                monitor.ac_registered = r;
            } else {
                monitor.ac_registered = ac_registered;
            }
            monitor.usb_registered = !usb.is_null();
        }
        if shortcut != c.shortcut {
            shortcut = c.shortcut;
            UnregisterHotKey(h, 22);
            bound = shortcut == 0
                || RegisterHotKey(
                    h,
                    22,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    64 + shortcut as u32,
                ) != 0;
        }
        let need_ram = profile != 3
            && (c.protection.enabled
                || (profile < 2
                    && c.visible
                    && !(full && c.fullscreen == 2)
                    && c.awareness.on("Monitoring")
                    && c.awareness.on("monitor-usage")));
        if !need_ram {
            next = 0;
            ram = 0
        }
        if need_ram && now >= next {
            let mut mem: MEMORYSTATUSEX = zeroed();
            mem.dwLength = size_of_val(&mem) as _;
            if GlobalMemoryStatusEx(&mut mem) != 0 {
                ram = mem.dwMemoryLoad
            }
            next = now + 5000;
        }
        let prior = c.pass;
        let effective = interaction.apply(&mut c, full);
        if prior != c.pass {
            save(&c)
        }
        dirty |= effective != pass;
        pass = effective;
        let old = mode;
        mode.update(&c, ram, full);
        if logo.skin.intensity == 0 && logo.skin.id == c.emblem {
            mode.interval = 0;
        }
        dirty |= old != mode;
        let cadence = if !c.visible && !ac_on && !extra.master && extra.reminders.is_empty() {
            5000
        } else {
            500
        };
        if cadence != heartbeat {
            heartbeat = cadence;
            SetTimer(h, 1, cadence, None);
        }
        let o = &c.awareness;
        if old.hidden != mode.hidden {
            monitor.reset(&mut engine);
        }
        let safe = profile != 3 && !mode.no_updates && !mode.full && !mode.hidden;
        if (stage >= 4 && show.boot.is_none() || updates.action != 0)
            && updates.step(&c, safe, h, &mut dirty)
        {
            break;
        }
        monitor.poll(h, &mut engine, o, mode, now, ram, stage);
        if stage == 1 && profile != 3 && o.on("Dialogue") || simulation.is_some() {
            engine.ensure_lines();
        }
        let enabled = stage >= 3
            && extra.sessions.enabled
            && profile < 2
            && !mode.hidden
            && o.on("monitor-activity")
            && o.on("Monitoring");
        if enabled && (m.message == WM_TIMER && m.wParam == 1 || !session_on) {
            input.sample(h, &extra.sessions, mode, &monitor.source, now, &mut engine)
        } else if !enabled && session_on {
            input.reset(h);
            engine.clear_context();
        }
        session_on = enabled;
        let idle_due = chat.due(now, full, o);
        let animated = profile <= 1 && mode.interval != 0 && !mode.hidden;
        let reactive = animated && !mode.no_reactions && !full;
        if stage == 0 && animated && extra.awake.enabled {
            show.boot = Some(epoch.elapsed().as_millis() as u64);
        }
        if stage >= 2
            && (extra.changed
                || extra.calendar.enabled && (now >= calendar_check || old.full != full))
        {
            calendar_check = now + 60000;
            let today = chrono::Local::now().date_naive();
            let next_day = extra.calendar.today(today, full);
            let rollover = last_date.is_some_and(|d| d != today);
            if next_day != occasion || rollover {
                engine.clear_occasion();
            }
            occasion = next_day;
            last_date = Some(today);
            if rollover && greeted {
                if let Some(i) = occasion.filter(|&i| extra.calendar.due(i, today, false)) {
                    engine.events.push((
                        "occasion",
                        extra.calendar.days[i].greeting(
                            i,
                            o.get("Personality") as usize,
                            &extra.calendar.person,
                        ),
                    ));
                }
            }
        }
        let mut trigger = false;
        if old.full != mode.full {
            extra.event(
                if mode.full { "fullscreen" } else { "desktop" },
                now,
                companion::now(),
                false,
            );
            if now < runner.lock {
                for r in &mut extra.rules {
                    if companion::feedback(&r.trigger, now, runner.lock) {
                        r.due = 0;
                    }
                }
            }
            runner.next = 0;
        }
        for &(k, _) in &engine.events {
            extra.event(k, now, companion::now(), false);
            runner.next = 0
        }
        runner.tick(h, &mut extra, &mut c, mode, &monitor, now, &mut dirty);
        if engine.pack.as_ref().map_or("", |p| p.name.as_str()) != extra.active {
            engine.pack = extra.pack().cloned();
        }
        if c.profile != profile || (!mode.full && c.visible == mode.hidden) {
            engine.events.clear();
            continue;
        }
        let o = &c.awareness;
        if extra.dismiss {
            extra.dismiss = false;
            if bubble
                .as_ref()
                .is_some_and(|b| matches!(b.key, "urgent" | "reminder"))
            {
                bubble.take();
            }
        }
        if !greeted && stage >= 2 && show.boot.is_none() {
            greeted = true;
            if profile == 0 && !test {
                let date = chrono::Local::now().date_naive();
                if let Some(i) = occasion.filter(|&i| {
                    extra.calendar.startup && extra.calendar.due(i, date, true) && o.on("occasion")
                }) {
                    startup_occasion = true;
                    engine.events.push((
                        "occasion",
                        extra.calendar.days[i].greeting(
                            i,
                            o.get("Personality") as usize,
                            &extra.calendar.person,
                        ),
                    ));
                } else if extra.awake.greeting && o.on("startup") {
                    use chrono::Timelike;
                    let greeting = extra
                        .pack()
                        .filter(|p| !p.greeting.is_empty())
                        .map(|p| format!("!{}", p.greeting))
                        .unwrap_or_else(|| {
                            awakening::salutation(
                                chrono::Local::now().hour(),
                                monitor.readings[5],
                                o.get("Battery %"),
                            )
                            .into()
                        });
                    engine.events.push(("startup", greeting));
                }
            }
        }
        if !animated
            || mode.no_reactions
            || full
                && !matches!(
                    extra.reaction_key.as_str(),
                    "game" | "long_game" | "game_media" | "full_media"
                )
        {
            extra.reaction = None
        }
        let serial = engine.serial;
        // Inactivity still drives automation. Chatter has a single independent schedule.
        engine.events.retain(|e| !matches!(e.0, "resumed" | "idle"));
        if idle_due
            && allowed(o, mode, "idle")
            && !test
            && simulation.is_none()
            && extra.speak.is_none()
            && bubble.is_none()
            && engine.events.is_empty()
        {
            engine.events.push(("idle", String::new()));
        }
        let speech = extra.speak.take();
        let preview =
            test || simulation.is_some() || speech.as_ref().is_some_and(|v| v.0 == "preview");
        let speech = speech.map(|(k, s)| (if k == "preview" { "test" } else { k }, s));
        if !engine.events.is_empty() {
            engine.ensure_lines();
        }
        let pending = engine.next(
            o,
            mode,
            now,
            if speech.is_some() || test || simulation.is_some() {
                Some("test")
            } else {
                bubble.as_ref().map(|b| b.key)
            },
        );
        let message = speech.or(pending);
        let mut simulated = None;
        let message = if let Some(key) = simulation.take().filter(|_| profile != 3) {
            extra.log("Simulation", &key);
            if reactive {
                extra.pulse(&key, now)
            }
            let result = engine.simulate(&key, o, mode);
            simulated = Some(key);
            result
        } else {
            message
        };
        if serial != engine.serial
            && (engine.decision.contains(':') || engine.decision.contains("queue full"))
        {
            extra.log("Suppressed", &engine.decision);
        }
        if serial != engine.serial {
            events.insert(
                0,
                format!("{}    /    {}", engine.last_event, engine.decision),
            );
            events.truncate(8)
        }
        if serial != engine.serial && o.on("Logging") {
            use std::io::Write;
            let path = file().with_file_name("events.log");
            let row = format!("{} {} {}\n", now, engine.last_event, engine.decision);
            if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
                if f.metadata()
                    .map_or(true, |m| m.len() + row.len() as u64 > 65536)
                {
                    let _ = f.set_len(0);
                }
                if row.len() <= 65536 {
                    let _ = f.write_all(row.as_bytes());
                }
            }
        }
        let message = if std::mem::take(&mut test) && profile != 3 && !mode.hidden && !mode.full {
            Some((
                "test",
                [
                    "Ready up. All systems in position!",
                    "Yes, the bubble works. Impressive.",
                    "Dialogue test successful.",
                ][o.get("Personality") as usize]
                    .to_owned(),
            ))
        } else {
            message
        };
        if let Some((k, mut line)) = message {
            if let Some(p) = extra.pack() {
                if !matches!(k, "reminder" | "urgent") {
                    if let Some(lines) = p.lines.get(k).filter(|_| {
                        k != "idle"
                            && k != "test"
                            && !(k == "occasion"
                                && occasion
                                    .is_some_and(|i| !extra.calendar.days[i].text.is_empty()))
                    }) {
                        let i = engine.pick(k, lines.len());
                        line = lines[i].clone();
                    }
                    if !p.heading.is_empty() {
                        line = format!("{}\n{}", p.heading, line)
                    }
                    let val = |i: usize| {
                        monitor.readings[i].map_or("Unavailable".into(), |n| n.to_string())
                    };
                    line = line
                        .replace("{time}", &chrono::Local::now().format("%H:%M").to_string())
                        .replace("{battery}", &val(5))
                        .replace("{network}", engine.state("wifi"))
                        .replace("{temperature}", &val(if k == "gpu_hot" { 4 } else { 3 }));
                }
            }
            history_line = false;
            preview_line = preview;
            shown_key = simulated.unwrap_or_else(|| {
                if k == "urgent" {
                    "reminder".into()
                } else {
                    k.into()
                }
            });
            bubble.take();
            bubble = Some(bubble::Bubble::new(h, k, line, &c, now));
        }
        if dirty {
            if let Some(b) = &mut bubble {
                if b.style() != c.dialogue_skin {
                    let key = b.key;
                    let text = b.content();
                    bubble.take();
                    bubble = Some(bubble::Bubble::new(h, key, text, &c, now));
                }
            }
        }
        if let Some(b) = &mut bubble {
            if profile == 3
                || mode.hidden
                || b.key == "test" && mode.full
                || matches!(b.key, "reminder" | "urgent") && mode.no_reminders
                || b.key == "reminder" && mode.full
                || !matches!(b.key, "test" | "urgent" | "reminder") && !allowed(o, mode, b.key)
                || (dirty || m.message == WM_TIMER && m.wParam == 3 || m.message == WM_MOUSEMOVE)
                    && !b.update(&c, now)
            {
                bubble = None
            } else if let Some(line) = b.displayed() {
                if !history_line {
                    if !preview_line {
                        extra.log("Dialogue", line);
                    }
                    if (reactive
                        || (animated
                            && !mode.no_reactions
                            && matches!(b.key, "game" | "long_game" | "game_media" | "full_media")))
                        && !preview_line
                        && b.key != "test"
                    {
                        extra.pulse(b.key, now);
                    }
                    if !preview_line {
                        special_request = occasion.filter(|&i| {
                            extra.calendar.days.get(i).is_some_and(|day| {
                                if b.key == "occasion" {
                                    !startup_occasion || extra.calendar.startup
                                } else {
                                    day.frequency == 2
                                        && (b.key != "startup" || extra.calendar.startup)
                                }
                            })
                        });
                        if b.key == "occasion" {
                            startup_occasion = false;
                            if let Some(day) = occasion.and_then(|i| extra.calendar.days.get_mut(i))
                            {
                                day.seen = chrono::Local::now().date_naive().to_string();
                                extra.save();
                            }
                        }
                        particle_requested = true;
                        effect_key.clone_from(&shown_key);
                    }
                    trigger |= !preview_line && extra.seasonal.allows(&shown_key);
                    history_line = true;
                }
                if b.key != "test" {
                    engine.displayed(b.key, now, o);
                }
                if !preview_line && engine.last_line != line {
                    speeches.insert(0, line.into());
                    speeches.truncate(5);
                    engine.last_line = line.into()
                }
            }
        }

        let tick = mode.interval;
        let (x, y) = c.pos.unwrap();
        let status = extra.status();
        let changed_status = status != last_status;
        if changed_status {
            last_status = status;
            dirty = true;
            let tip = wide(&format!("Sentinel • Automation {status}"));
            tray.szTip.fill(0);
            tray.szTip[..tip.len()].copy_from_slice(&tip);
            Shell_NotifyIconW(NIM_MODIFY, &tray);
        }
        let msg = take(&mut extra.notice);
        if notice.is_some()
            && (mode.hidden || !extra.notices || mode.full && !extra.notify_full || now >= until)
        {
            notice = None
        }
        if !msg.is_empty() {
            dirty = true;
            if !mode.hidden && extra.notices && (!mode.full || extra.notify_full) {
                notice = Some(panel::Badge::new(&msg, status, x, y, false));
                until = now + extra.seconds.clamp(1, 15) as u64 * 1000;
            }
        }
        if !extra.indicator || mode.hidden {
            dot = None
        } else if changed_status
            || dot.is_none()
            || dirty && dot.as_ref().is_some_and(|v| v.pos != (x, y))
        {
            dot = Some(panel::Badge::new("", status, x, y, true))
        }
        if dirty {
            if width != c.width || logo.skin.id != c.emblem {
                width = c.width;
                logo = Emblem::styled(width, skin::load(&c.emblem, "emblem"), false);
                c.emblem = logo.skin.id.clone();
                surface = Surface::new(logo.w, logo.h)
            }
            if (pass || mode.hidden) && drag.take().is_some() {
                ReleaseCapture();
            }
            SetWindowLongW(
                h,
                GWL_EXSTYLE,
                (BASE | if pass { WS_EX_TRANSPARENT } else { 0 }) as _,
            );
            SetWindowPos(
                h,
                if c.top { HWND_TOPMOST } else { HWND_NOTOPMOST },
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
            if mode.hidden {
                ShowWindow(h, SW_HIDE);
            }
        }
        let ns = epoch.elapsed().as_nanos() as u64;
        let frame_ms = ns / 1_000_000;
        if tick > 0 {
            clock += frame_ms - prev;
        }
        prev = frame_ms;
        let due = frames.due(ns, tick);
        if show
            .exit
            .is_some_and(|t| !animated || frame_ms - t >= extra.awake.exit_ms as u64)
        {
            break;
        }
        let can_draw = animated && !mode.no_particles;
        if std::mem::take(&mut particle_requested) && can_draw {
            show.trigger(&extra, &effect_key, special_request.take(), frame_ms);
        }
        if extra.seasonal.preview {
            show.sample = None;
        }
        if extra.effects.preview.is_some() {
            particles.cancel_preview();
        }
        if show.live.is_some() {
            particles.cancel_live();
            trigger = false;
        }
        repaint |= show.advance(&mut extra, frame_ms, animated, reactive, can_draw, full);
        let particle_frame = particles.advance(
            &mut extra.seasonal,
            frame_ms,
            animated && !mode.no_particles,
            trigger,
        );
        repaint |= particle_frame || dirty;
        if !mode.hidden && (due || tick == 0 && repaint) {
            let refresh = std::mem::take(&mut repaint);
            let effect = extra.reaction.as_ref().and_then(|(at, p)| {
                let f = now.saturating_sub(*at) as f32 / p.duration.clamp(200, 5000) as f32;
                (f < 1.).then(|| {
                    (
                        p.color,
                        ((f * std::f32::consts::PI).sin() * p.strength.min(100) as f32) as u32,
                    )
                })
            });
            if effect.is_none() {
                extra.reaction = None
            }
            let changed = logo.react(&c, mode, clock, surface.bytes(), effect);
            let season_preview = particles.previewing() && show.sample.is_none();
            let overlay = show.overlay(
                &extra,
                frame_ms,
                now,
                logo.w,
                logo.h,
                surface.bytes(),
                season_preview,
            );
            if let Some(burst) = particles.visible().filter(|_| {
                show.exit.is_none()
                    && (season_preview || show.live.is_none() && show.sample.is_none())
            }) {
                burst.draw(frame_ms, logo.w, logo.h, surface.bytes());
                surface.present(h, x, y);
                burst.restore(surface.bytes());
            } else if changed || refresh || overlay {
                surface.present(h, x, y)
            }
            if overlay {
                show.restore(surface.bytes())
            }
            if refresh && IsWindowVisible(h) == 0 {
                ShowWindow(h, SW_SHOWNOACTIVATE);
            }
        }
        if let Some(p) = &mut panel {
            let refresh = dirty
                || monitor.changed
                || serial != engine.serial
                || m.message == WM_TIMER && m.wParam == 1;
            if p.page == 5 && refresh {
                let reg = |ok| if ok { "registered" } else { "unavailable" };
                let ac = match engine.ac.mains {
                    Some(true) => "AC",
                    Some(false) => "battery",
                    None => "unknown",
                };
                let suspended = profile == 3 || mode.hidden || !o.on("Monitoring");
                let polling = if profile == 2 && !suspended {
                    "AC 5s + network".into()
                } else if suspended {
                    "paused".into()
                } else {
                    format!(
                        "{}s • heat {}s • AC 5s",
                        if mode.slow || profile == 1 {
                            30
                        } else {
                            o.get("Sample seconds")
                        },
                        if mode.slow || profile == 1 {
                            60
                        } else {
                            o.get("Sensor seconds")
                        }
                    )
                };
                let state = |k| match engine.state(k) {
                    "" => "disconnected",
                    v => v,
                };
                p.diagnostics = vec![
                    format!(
                        "{}   •   Samples {polling}",
                        if mode.hidden {
                            "Hidden"
                        } else if mode.full {
                            "Gaming"
                        } else if mode.high {
                            "RAM saver"
                        } else {
                            "Desktop"
                        }
                    ),
                    format!(
                        "Timers (ms)   Mode {heartbeat}   Logo {tick}   Text {}",
                        bubble.as_ref().map_or("off", |b| b.timer())
                    ),
                    format!(
                        "Power {}   •   USB {}",
                        reg(monitor.ac_registered),
                        reg(monitor.usb_registered)
                    ),
                    format!(
                        "Source {ac} {}   •   Windows {}",
                        engine.ac.source,
                        state("mode")
                    ),
                    format!("Plan {}", state("plan")),
                    format!("Wi-Fi {}   •   Internet {}", state("wifi"), state("net")),
                    format!("Playing {}   •   ASUS unavailable", state("media")),
                    "Network verified by user • other hardware unverified".into(),
                    format!("Activity   {:?}", input.tracker.current),
                    format!("Event   {}", engine.last_event),
                    format!(
                        "Decision   {}",
                        engine.decision.chars().take(49).collect::<String>()
                    ),
                    engine.decision.chars().skip(49).collect(),
                    format!(
                        "Shown   {}",
                        engine.last_line.chars().take(48).collect::<String>()
                    ),
                    engine.last_line.chars().skip(48).collect(),
                ];
            }
            if dirty {
                p.bound = bound;
                if matches!(p.page, 0 | 6) {
                    p.info = updates.info(&c)
                }
            }
            if p.serial != engine.serial || p.history.len() != events.len() {
                p.serial = engine.serial;
                p.history = events.clone();
            }
            if p.speech.first() != speeches.first() {
                p.speech = speeches.clone();
            }
            p.draw(
                &c,
                mode,
                now,
                dirty
                    || refresh && matches!(p.page, 5 | 8 | 9 | 10)
                    || (monitor.changed || serial != engine.serial) && matches!(p.page, 0 | 2),
                &monitor,
                &extra,
            );
        }
        if due || tick == 0 || stage == 0 {
            stage = (stage + 1).min(4);
        }
        dirty = false;
        // Sleep until the absolute frame deadline or input, whichever comes first.
        loop {
            if tick != 0 {
                loop {
                    let wait = frames
                        .next
                        .saturating_sub(epoch.elapsed().as_nanos() as u64);
                    if wait == 0 {
                        if PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                            break;
                        }
                        m = zeroed();
                        m.hwnd = h;
                        m.message = WM_TIMER;
                        m.wParam = 2;
                        break;
                    }
                    if MsgWaitForMultipleObjectsEx(
                        0,
                        null(),
                        wait.div_ceil(1_000_000) as u32,
                        QS_ALLINPUT,
                        MWMO_INPUTAVAILABLE,
                    ) == WAIT_FAILED
                    {
                        return;
                    }
                    if PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        break;
                    }
                }
                if m.message == WM_QUIT {
                    break;
                }
            } else if GetMessageW(&mut m, null_mut(), 0, 0) <= 0 {
                m.message = WM_QUIT;
                break;
            }
            if m.message != WM_INPUT {
                break;
            }
            input.input(m.lParam);
            DispatchMessageW(&m);
            if tick > 0 && epoch.elapsed().as_nanos() as u64 >= frames.next {
                m = zeroed();
                m.hwnd = h;
                m.message = WM_TIMER;
                m.wParam = 2;
                break;
            }
        }
        if m.message == WM_QUIT {
            break;
        }
        let pt = m.pt;
        if m.message == WM_APP + 5 && m.wParam == WM_TIMECHANGE as usize {
            calendar_check = 0
        }
        if m.message == WM_TIMER && m.wParam == 68 {
            KillTimer(h, 68);
            runner.next = 0;
            continue;
        }
        if m.message == WM_APP + 5 && m.wParam == WM_TIMECHANGE as usize
            || m.message == WM_APP + 5
                && m.wParam == WM_POWERBROADCAST as usize
                && matches!(m.lParam as u32, PBT_APMSUSPEND | PBT_APMRESUMEAUTOMATIC)
        {
            runner.cancel(&mut extra);
            dirty = true;
        }
        if ac_on
            && m.message == WM_APP + 5
            && m.wParam == WM_POWERBROADCAST as usize
            && m.lParam as u32 == PBT_APMPOWERSTATUSCHANGE
        {
            runner.ac_poll = 0;
            runner.next = 0;
        }
        if m.message == WM_APP + 6 && ac_on {
            if m.wParam < 2 {
                runner.source(&mut extra, m.wParam == 0, GetTickCount64());
            } else {
                runner.cancel(&mut extra)
            }
        }
        if m.message == WM_HOTKEY && m.wParam >= 100 {
            runner.hotkey(h, &mut extra, m.wParam as i32);
            dirty = true;
            continue;
        }
        if m.message == WM_HOTKEY && m.wParam == 22 {
            c.profile = if c.profile == 3 { 0 } else { 3 };
            save(&c);
            continue;
        }
        if m.hwnd == h && profile != 3 && c.awareness.on("Monitoring") && !mode.hidden {
            if (m.message == WM_APP + 5
                && matches!(m.lParam as u32, PBT_APMSUSPEND | PBT_APMRESUMEAUTOMATIC))
                || (m.message != WM_APP + 6
                    && !(m.message == WM_APP + 5 && m.wParam == WM_POWERBROADCAST as usize))
                || c.awareness.on("monitor-power")
            {
                monitor.notice(&m, GetTickCount64(), &mut engine);
            }
        }
        if m.message >= WM_APP + 3 && m.message <= WM_APP + 6 {
            continue;
        }
        if m.message == restart {
            Shell_NotifyIconW(NIM_ADD, &tray);
            continue;
        }
        if let Some(p) = &mut panel {
            if m.hwnd == p.h || p.editing(m.hwnd) {
                let close = p.handle(&m, &mut c, &mut extra);
                if extra.changed {
                    runner.next = 0;
                    engine.pack = extra.pack().cloned();
                }

                if std::mem::take(&mut p.restart) {
                    profile = 255;
                }
                test |= std::mem::take(&mut p.test);
                simulation = p.simulate.take();
                if p.action != 0 {
                    updates.action = std::mem::take(&mut p.action);
                }
                if close {
                    particles.cancel_preview();
                    show.sample = None;
                    show.demo = None;
                    show.preview = None;
                    repaint = true;
                    panel = None
                }
                dirty = m.message != WM_MOUSEMOVE || m.wParam & 1 != 0;
                continue;
            }
        }
        match m.message {
            WM_TIMER => {
                if m.wParam == 1 {
                    full = fullscreen();
                }
            }
            WM_LBUTTONDOWN if !pass => {
                SetCapture(h);
                drag = Some((pt.x - x, pt.y - y));
            }
            WM_MOUSEMOVE if drag.is_some() => {
                if m.wParam & 1 == 0 {
                    drag = None;
                    ReleaseCapture();
                    continue;
                }
                let (dx, dy) = drag.unwrap();
                c.pos = Some((pt.x - dx, pt.y - dy));
                SetWindowPos(
                    h,
                    null_mut(),
                    pt.x - dx,
                    pt.y - dy,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            WM_LBUTTONUP => {
                drag = None;
                ReleaseCapture();
                save(&c);
            }
            id if id == WM_APP + 1 && m.wParam != WM_APP as usize => {
                if m.wParam == WM_CLOSE as usize {
                    break;
                }
                dirty = true
            }
            id if id == WM_APP || id == WM_APP + 1 || id == WM_RBUTTONUP || id == WM_CLOSE => {
                if id == WM_CLOSE {
                    break;
                }
                let action = if id == WM_RBUTTONUP {
                    WM_RBUTTONUP
                } else {
                    m.lParam as u32
                };
                let selection = if action == WM_LBUTTONUP {
                    1
                } else if action == WM_RBUTTONUP {
                    let menu = CreatePopupMenu();
                    for (i, label) in [
                        "Settings",
                        if c.visible { "Hide" } else { "Show" },
                        "Click-through",
                        "Move to primary display",
                        "Exit",
                    ]
                    .iter()
                    .enumerate()
                    {
                        AppendMenuW(
                            menu,
                            if i == 2 && c.pass { MF_CHECKED } else { 0 },
                            i + 1,
                            wide(label).as_ptr(),
                        );
                    }
                    AppendMenuW(
                        menu,
                        if extra.master { MF_CHECKED } else { 0 },
                        6,
                        wide(&format!("Automation  •  {}", extra.status())).as_ptr(),
                    );
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                    for i in [0usize, 3] {
                        let label = PROFILES[i];
                        AppendMenuW(
                            menu,
                            if i == profile as usize { MF_CHECKED } else { 0 },
                            10 + i,
                            wide(label).as_ptr(),
                        );
                    }
                    let mut p = zeroed();
                    GetCursorPos(&mut p);
                    // Use a transient activatable tool window even when the emblem is hidden.
                    drag = None;
                    if GetCapture() == h {
                        ReleaseCapture();
                    }
                    let owner = CreateWindowExW(
                        WS_EX_TOOLWINDOW,
                        w!("SentinelMenuOwner"),
                        null(),
                        WS_POPUP,
                        p.x,
                        p.y,
                        0,
                        0,
                        null_mut(),
                        null_mut(),
                        GetModuleHandleW(null()),
                        null(),
                    );
                    if owner.is_null() {
                        DestroyMenu(menu);
                        continue;
                    }
                    ShowWindow(owner, SW_SHOWNOACTIVATE);
                    SetForegroundWindow(owner);
                    let id = TrackPopupMenu(
                        menu,
                        TPM_RETURNCMD | TPM_RIGHTBUTTON,
                        p.x,
                        p.y,
                        0,
                        owner,
                        null(),
                    );
                    PostMessageW(h, WM_NULL, 0, 0);
                    DestroyWindow(owner);
                    DestroyMenu(menu);
                    id
                } else {
                    continue;
                };
                match selection {
                    1 => {
                        if panel.is_none() {
                            panel = Some(Panel::open(&c))
                        }
                    }
                    2 => c.visible = !c.visible,
                    3 => c.pass = !c.pass,
                    4 => place(&mut c),
                    5 if animated && extra.awake.exit && show.exit.is_none() => {
                        show.exit = Some(epoch.elapsed().as_millis() as u64);
                        continue;
                    }
                    5 => break,
                    6 => {
                        extra.master(!extra.master);
                        runner.next = 0;
                    }
                    10..=13 => c.profile = (selection - 10) as u8,
                    _ => continue,
                }
                dirty = true;
                save(&c);
            }
            _ => {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
    save(&c);
    extra.store();
    drop(updates);
    UnregisterHotKey(h, 22);
    drop(power_sub);
    drop(bubble);
    UnregisterDeviceNotification(usb);
    drop(panel);
    Shell_NotifyIconW(NIM_DELETE, &tray);

    DestroyWindow(h);
    CloseHandle(lock);
}
mod panel;
use panel::Panel;
mod activity;
mod automation;
mod bubble;
mod monitor;
use sentinel::dialogue::*;

mod update;
