use super::*;
use sentinel::dialogue::*;
use std::sync::mpsc::*;
use windows::{Media::Control::*, Networking::Connectivity::*, Win32::System::WinRT::*};
use windows_sys::Win32::System::{Memory::*, Performance::*, Power::*};
#[derive(Default)]
struct Status {
    wifi: Option<String>,
    net: Option<bool>,
    media: Option<bool>,
    source: String,
}
struct Worker {
    tx: SyncSender<u64>,
    rx: Receiver<(u64, Status)>,
}
impl Worker {
    fn new(h: usize, eco: bool, net: bool) -> Self {
        let (tx, rx) = sync_channel(1);
        let (send, recv) = channel();
        std::thread::spawn(move || unsafe {
            if RoInitialize(RO_INIT_MULTITHREADED).is_err() {
                return;
            }
            let token = if net {
                NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(
                    move |_| {
                        PostMessageW(h as HWND, WM_APP + 4, 0, 0);
                        Ok(())
                    },
                ))
                .ok()
            } else {
                None
            };
            let manager = if eco {
                None
            } else {
                GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                    .and_then(|a| a.get())
                    .ok()
            };
            while let Ok(epoch) = rx.recv() {
                let mut s = Status::default();
                if net {
                    if let Ok(profiles) = NetworkInformation::GetConnectionProfiles() {
                        s.wifi = Some(String::new());
                        s.net = Some(false);
                        for p in profiles {
                            if let Ok(level) = p.GetNetworkConnectivityLevel() {
                                if level == NetworkConnectivityLevel::InternetAccess {
                                    s.net = Some(true)
                                }
                                if level != NetworkConnectivityLevel::None
                                    && p.IsWlanConnectionProfile().unwrap_or(false)
                                {
                                    s.wifi = p.ProfileName().ok().map(|n| n.to_string())
                                }
                            }
                        }
                    }
                }
                if let Some(m) = &manager {
                    s.media = Some(
                        m.GetCurrentSession()
                            .and_then(|session| {
                                s.source = session
                                    .SourceAppUserModelId()
                                    .map(|v| v.to_string())
                                    .unwrap_or_default();
                                session.GetPlaybackInfo()
                            })
                            .and_then(|i| i.PlaybackStatus())
                            .is_ok_and(|v| {
                                v==GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
                            }),
                    )
                }
                if send.send((epoch, s)).is_err() {
                    break;
                }
                PostMessageW(h as HWND, WM_APP + 3, 0, 0);
            }
            if let Some(t) = token {
                let _ = NetworkInformation::RemoveNetworkStatusChanged(t);
            }
            drop(manager);
            RoUninitialize();
        });
        Self { tx, rx: recv }
    }
}
#[derive(Default)]
struct Gpu {
    query: isize,
    counter: isize,
    tried: bool,
    buf: Vec<u64>,
}
impl Gpu {
    unsafe fn sample(&mut self) -> Option<i32> {
        if !self.tried {
            self.tried = true;
            if PdhOpenQueryW(null(), 0, &mut self.query) == 0 {
                PdhAddEnglishCounterW(
                    self.query,
                    w!(r"\GPU Engine(*)\Utilization Percentage"),
                    0,
                    &mut self.counter,
                );
            }
        }
        if self.counter == 0 || PdhCollectQueryData(self.query) != 0 {
            return None;
        }
        let (mut size, mut count) = (0, 0);
        PdhGetFormattedCounterArrayW(
            self.counter,
            PDH_FMT_DOUBLE,
            &mut size,
            &mut count,
            null_mut(),
        );
        if size == 0 || size > 2097152 {
            return None;
        }
        self.buf.resize(size.div_ceil(8) as usize, 0);
        let p = self.buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut count, p) != 0
        {
            return None;
        }
        // Sum per-process instances sharing the adapter LUID and physical engine.
        let mut totals = std::collections::BTreeMap::new();
        for item in std::slice::from_raw_parts(p, count as usize) {
            if item.FmtValue.CStatus > 1 || item.szName.is_null() {
                continue;
            }
            let val = item.FmtValue.Anonymous.doubleValue;
            if !val.is_finite() || val < 0. {
                continue;
            }
            let mut len = 0;
            while len < 512 && *item.szName.add(len) != 0 {
                len += 1
            }
            let name = String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len));
            if let Some((_, suffix)) = name.split_once("_luid_") {
                let engine = suffix.split("_engtype_").next()?;
                if engine.contains("_eng_") {
                    *totals.entry(engine.to_owned()).or_insert(0.) += val
                }
            }
        }
        totals
            .into_values()
            .reduce(f64::max)
            .map(|v| v.round().min(100.) as i32)
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        if self.query != 0 {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }
}
unsafe fn gpu_temp() -> Option<i32> {
    use windows_sys::Wdk::Graphics::Direct3D::*;
    let mut a: D3DKMT_OPENADAPTERFROMHDC = zeroed();
    a.hDc = GetDC(null_mut());
    if a.hDc.is_null() {
        return None;
    }
    let status = D3DKMTOpenAdapterFromHdc(&mut a);
    ReleaseDC(null_mut(), a.hDc);
    if status < 0 {
        return None;
    }
    let mut data: D3DKMT_ADAPTER_PERFDATA = zeroed();
    let mut q = D3DKMT_QUERYADAPTERINFO {
        hAdapter: a.hAdapter,
        Type: KMTQAITYPE_ADAPTERPERFDATA,
        pPrivateDriverData: (&mut data as *mut D3DKMT_ADAPTER_PERFDATA).cast(),
        PrivateDriverDataSize: size_of_val(&data) as _,
    };
    let result = D3DKMTQueryAdapterInfo(&mut q);
    D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
        hAdapter: a.hAdapter,
    });
    (result >= 0 && (10..=1300).contains(&data.Temperature))
        .then_some((data.Temperature / 10) as i32)
}
// Optional read-only snapshot from a running Core Temp provider.
unsafe fn cpu_temp() -> Option<i32> {
    #[repr(C)]
    struct Snapshot {
        loads: [u32; 256],
        tj: [u32; 128],
        cores: u32,
        sockets: u32,
        temperature: [f32; 256],
        clocks: [f32; 4],
        name: [u8; 100],
        fahrenheit: u8,
        delta: u8,
    }
    let mapping = OpenFileMappingW(FILE_MAP_READ, 0, w!("CoreTempMappingObject"));
    if mapping.is_null() {
        return None;
    }
    let view = MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, size_of::<Snapshot>());
    CloseHandle(mapping);
    if view.Value.is_null() {
        return None;
    }
    let data = read_volatile(view.Value.cast::<Snapshot>());
    UnmapViewOfFile(view);
    if data.fahrenheit != 0
        || data.delta != 0
        || data.sockets != 1
        || !(1..=256).contains(&data.cores)
    {
        return None;
    }
    data.temperature[..data.cores as usize]
        .iter()
        .copied()
        .filter(|v| (1.0..=130.0).contains(v))
        .reduce(f32::max)
        .map(|n| n.round() as i32)
}
unsafe fn power(e: &mut Engine, o: &Options, now: u64, plans: bool) -> Option<i32> {
    if plans {
        let mut plan = null_mut();
        if PowerGetActiveScheme(null_mut(), &mut plan) == 0 && !plan.is_null() {
            let mut name = [0u16; 128];
            let mut size = 256;
            if PowerReadFriendlyName(
                null_mut(),
                plan,
                null(),
                null(),
                name.as_mut_ptr().cast(),
                &mut size,
            ) == 0
            {
                e.edge(
                    "plan",
                    String::from_utf16_lossy(&name)
                        .trim_end_matches('\0')
                        .to_owned(),
                    "plan",
                )
            }
            LocalFree(plan.cast());
        }
        if let Some(f) = GetProcAddress(
            GetModuleHandleW(w!("powrprof.dll")),
            c"PowerGetEffectiveOverlayScheme".as_ptr().cast(),
        ) {
            let get: unsafe extern "system" fn(*mut windows_sys::core::GUID) -> u32 = transmute(f);
            let mut id = zeroed();
            if get(&mut id) == 0 {
                let mode = match id.data1 {
                    0 => "Balanced",
                    0xdede0223 => "Best performance",
                    0x961cc777 => "Best efficiency",
                    _ => "Custom",
                };
                e.edge("mode", mode.into(), "mode")
            }
        }
    }
    let mut p: SYSTEM_POWER_STATUS = zeroed();
    if GetSystemPowerStatus(&mut p) == 0 {
        return None;
    }
    e.power_sample(Some(p.ACLineStatus), now);
    e.edge(
        "saving",
        if p.SystemStatusFlag == 1 {
            "Energy saver"
        } else {
            "Energy saver off"
        }
        .into(),
        "mode",
    );
    let value = (p.BatteryLifePercent <= 100).then_some(p.BatteryLifePercent as i32);
    let low = value.is_some_and(|v| v <= o.get("Battery %")) && p.ACLineStatus == 0;
    e.edge("low", low.to_string(), if low { "low" } else { "" });
    if let Some(("low", v)) = e.events.last_mut() {
        *v = format!("{}%", p.BatteryLifePercent)
    }
    value
}
#[derive(Default)]
pub struct Monitor {
    pub ac_registered: bool,
    pub usb_registered: bool,
    pub success: [Option<(i32, u64)>; 6],
    worker: Option<Worker>,
    pub source: String,
    epoch: u64,
    prev: Option<(u64, u64)>,
    gpu: Gpu,
    next: u64,
    sensors: u64,
    network: u64,
    power_due: u64,
    idle: u64,
    pub readings: [Option<i32>; 6],
    pub available: [bool; 3],
    pub changed: bool,
}
impl Monitor {
    pub unsafe fn register(h: HWND) -> HDEVNOTIFY {
        let mut filter: DEV_BROADCAST_DEVICEINTERFACE_W = zeroed();
        filter.dbcc_size = size_of_val(&filter) as _;
        filter.dbcc_devicetype = 5;
        filter.dbcc_classguid =
            windows_sys::core::GUID::from_u128(0xa5dcbf10_6530_11d2_901f_00c04fb951ed);
        RegisterDeviceNotificationW(
            h,
            (&filter as *const DEV_BROADCAST_DEVICEINTERFACE_W).cast(),
            0,
        )
    }
    pub fn notice(&mut self, m: &MSG, now: u64, e: &mut Engine) {
        if m.message == WM_APP + 6 {
            e.ac.notify(m.wParam as u32, now);
            return;
        }
        if m.message == WM_APP + 4 {
            self.network = now + 1500;
            self.epoch += 1
        }
        if m.message != WM_APP + 5 {
            return;
        }
        match m.wParam as u32 {
            WM_DEVICECHANGE => match m.lParam as u32 {
                DBT_DEVICEARRIVAL => e.events.push(("usb_in", String::new())),
                DBT_DEVICEREMOVECOMPLETE => e.events.push(("usb_out", String::new())),
                _ => {}
            },
            WM_POWERBROADCAST => {
                self.power_due = self.power_due.min(now + 600);
                match m.lParam as u32 {
                    PBT_APMSUSPEND => e.events.push(("sleep", String::new())),
                    PBT_APMRESUMEAUTOMATIC => {
                        self.next = 0;
                        e.events.push(("wake", String::new()))
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    pub unsafe fn poll(
        &mut self,
        h: HWND,
        e: &mut Engine,
        o: &Options,
        m: Mode,
        now: u64,
        ram: u32,
        stage: u8,
    ) {
        self.changed = false;
        if m.profile == 3 || !o.on("Monitoring") || m.hidden {
            if self.worker.is_some() || self.readings.iter().any(Option::is_some) {
                self.worker = None;
                self.gpu = Gpu::default();
                self.readings = [None; 6];
                self.available = [false; 3];
                self.reset(e);
                self.changed = true;
            }
            return;
        }
        e.power_sample(None, now);

        let slow = m.slow || m.profile == 1;
        let interval = if slow {
            30000
        } else {
            o.get("Sample seconds") as u64 * 1000
        };
        if stage >= 1 && (o.on("monitor-network") || m.profile != 2 && o.on("monitor-media")) {
            let worker = self.worker.get_or_insert_with(|| {
                Worker::new(
                    h as usize,
                    m.profile == 2 || !o.on("monitor-media"),
                    o.on("monitor-network"),
                )
            });
            if now >= self.network {
                let _ = worker.tx.try_send(self.epoch);
                self.network = now + interval;
            }
            while let Ok((epoch, v)) = worker.rx.try_recv() {
                if epoch != self.epoch {
                    continue;
                }
                self.available = [v.wifi.is_some(), v.net.is_some(), v.media.is_some()];
                if let Some(name) = v.wifi {
                    e.wifi(name)
                }
                if let Some(a) = v.net {
                    e.edge("net", a.to_string(), if a { "online" } else { "offline" })
                }
                if v.media.is_none() {
                    self.source.clear()
                }
                if let Some(a) = v.media {
                    self.source = if a { v.source } else { String::new() };
                    e.edge("media", a.to_string(), if a { "music" } else { "pause" })
                }
                self.changed = true;
            }
        } else {
            self.available = [false; 3];
            self.readings[0] = None;
            self.readings[2] = None;
        }
        if now >= self.power_due && o.on("monitor-power") {
            self.readings[5] = power(e, o, now, m.profile != 2);
            self.power_due = now + interval.min(5000);
            if let Some(v) = self.readings[5] {
                self.success[5] = Some((v, now))
            }
            self.changed = true;
        }
        if m.profile == 2 || stage < 2 {
            return;
        }
        if now >= self.next {
            self.next = now + interval;
            self.changed = true;
            self.readings[1] = o.on("monitor-usage").then_some(ram as i32);
            {
                self.readings[0] = None;
                let mut t: [FILETIME; 3] = zeroed();
                if o.on("monitor-usage") && GetSystemTimes(&mut t[0], &mut t[1], &mut t[2]) != 0 {
                    let [idle, k, u] =
                        t.map(|t| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64);
                    if let Some((i, n)) = self.prev.replace((idle, k + u)) {
                        self.readings[0] = Some(
                            (100.
                                - 100. * idle.saturating_sub(i) as f64
                                    / (k + u).saturating_sub(n).max(1) as f64)
                                .clamp(0., 100.)
                                .round() as i32,
                        )
                    }
                }

                self.readings[2] = if o.on("monitor-graphics") {
                    self.gpu.sample()
                } else {
                    None
                };
                for i in 0..3 {
                    if let Some(v) = self.readings[i] {
                        self.success[i] = Some((v, now))
                    }
                    e.sample(i, self.readings[i], now, o)
                }
                if o.on("monitor-activity") {
                    let mut li = LASTINPUTINFO {
                        cbSize: size_of::<LASTINPUTINFO>() as _,
                        dwTime: 0,
                    };
                    if GetLastInputInfo(&mut li) != 0 {
                        let elapsed = GetTickCount().wrapping_sub(li.dwTime) as u64;
                        e.inactive = elapsed >= o.get("Idle minutes") as u64 * 60000;
                        if !e.inactive {
                            if self.idle != 0 {
                                e.events.push(("resumed", String::new()));
                            }
                            self.idle = 0
                        } else if now >= self.idle {
                            if self.idle != 0
                                || elapsed < o.get("Idle minutes") as u64 * 60000 + interval
                            {
                                e.events.push(("idle", String::new()))
                            }
                            self.idle = now + 900000 + now % 300000;
                        }
                    }
                    let mut t = zeroed();
                    GetLocalTime(&mut t);
                    let hour = t.wHour;
                    e.edge(
                        "clock",
                        hour.to_string(),
                        match hour {
                            23 => "night",
                            7 => "morning",
                            _ => "",
                        },
                    );
                }
            }
        }
        if stage >= 4 && now >= self.sensors && o.on("monitor-graphics") {
            self.sensors = now
                + if slow {
                    60000
                } else {
                    o.get("Sensor seconds") as u64 * 1000
                };
            self.readings[3] = cpu_temp();
            self.readings[4] = gpu_temp();
            self.changed = true;
            for i in 3..5 {
                if let Some(v) = self.readings[i] {
                    self.success[i] = Some((v, now))
                }
                e.sample(i, self.readings[i], now, o)
            }
        }
    }
}
impl Monitor {
    pub fn reset(&mut self, e: &mut Engine) {
        self.source.clear();
        self.epoch += 1;
        self.next = 0;
        self.power_due = 0;
        self.network = 0;
        self.sensors = 0;
        self.idle = 0;
        e.baseline();
        self.prev = None;
    }
}

pub unsafe fn subscriptions(h: HWND) -> (impl Drop, bool) {
    struct Subscriptions(Vec<HPOWERNOTIFY>);
    impl Drop for Subscriptions {
        fn drop(&mut self) {
            for p in self.0.drain(..) {
                unsafe {
                    UnregisterPowerSettingNotification(p);
                }
            }
        }
    }
    let mut items = Vec::new();
    let mut ac = false;
    for guid in [
        0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548,
        0xa7ad8041_b45a_4cae_87a3_eecbb468a9e1,
        0x245d8541_3943_4422_b025_13a784f679b7,
    ] {
        let p = RegisterPowerSettingNotification(h, &windows_sys::core::GUID::from_u128(guid), 0);
        if p != 0 {
            ac |= guid == 0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548;
            items.push(p)
        }
    }
    (Subscriptions(items), ac)
}
