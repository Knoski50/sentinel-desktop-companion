use super::*;
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::mpsc::*,
    time::*,
};
use windows_sys::Win32::Networking::WinHttp::*;
#[derive(Default)]
pub struct Updates {
    pub action: u8,
    worker: Option<std::thread::JoinHandle<()>>,
    rx: Option<Receiver<String>>,
    status: String,
    latest: String,
    details: Vec<String>,
    last: u64,
    due: u64,
    init: bool,
    cancel: Option<Sender<bool>>,
}
fn stamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
impl Updates {
    pub fn info(&self, c: &Config) -> Vec<String> {
        let mut v = vec![
            format!(
                "Installed {}     Stable {}",
                env!("CARGO_PKG_VERSION"),
                self.latest
            ),
            self.status.clone(),
            if self.last == 0 {
                "No successful check".into()
            } else {
                format!(
                    "Last success   {} min ago",
                    stamp().saturating_sub(self.last) / 60
                )
            },
        ];
        v.extend(self.details.clone());
        if self.latest.is_empty() {
            v.push("GitHub   /   Stable releases".into());
            v.push("Knoski50 / sentinel-desktop-companion".into());
        }
        if c.profile == 3 {
            v.push("Checks paused in Silent".into())
        }
        v
    }
    pub fn step(&mut self, c: &Config, safe: bool, h: HWND, dirty: &mut bool) -> bool {
        if !self.init {
            self.init = true;
            self.last = read("success");
            self.due = read("attempt").saturating_add(86400)
        }
        if let Some(rx) = &self.rx {
            if !safe || self.action == 3 {
                if let Some(cancel) = self.cancel.take() {
                    let _ = cancel.send(true);
                }
            }
            self.action = 0;
            match rx.try_recv() {
                Ok(line) => {
                    *dirty = true;
                    if line == "READY" {
                        if safe {
                            save(c);
                            if let Some(tx) = self.cancel.take() {
                                return tx.send(false).is_ok()
                                    && rx.recv_timeout(Duration::from_secs(2)).as_deref()
                                        == Ok("GO");
                            }
                        }
                    } else if let Some(data) = line.strip_prefix("META ") {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                            if let (Some(tag), Some(date), Some(size)) =
                                (v["tag"].as_str(), v["date"].as_str(), v["size"].as_u64())
                            {
                                if let Ok(ver) = semver::Version::parse(tag.trim_start_matches('v'))
                                {
                                    if ver.pre.is_empty() {
                                        self.latest = tag.into();
                                        self.status = if sentinel::newer(tag) {
                                            "Update available"
                                        } else {
                                            "Up to date"
                                        }
                                        .into();
                                        self.details =
                                            vec![format!("{}   •   {} KiB", date, size / 1024)];
                                        let notes = v["notes"]
                                            .as_str()
                                            .unwrap_or("")
                                            .split_whitespace()
                                            .collect::<Vec<_>>()
                                            .join(" ");
                                        self.details.extend(
                                            notes
                                                .chars()
                                                .collect::<Vec<_>>()
                                                .chunks(48)
                                                .take(7)
                                                .map(|a| a.iter().collect::<String>()),
                                        );
                                        self.last = stamp();
                                        record("success", self.last);
                                    }
                                }
                            }
                        }
                    } else {
                        self.status = line;
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.cancel = None;
                }
                _ => {}
            }
            return false;
        }
        if self.action == 0 && (c.manual_updates || !safe || stamp() < self.due) {
            return false;
        }
        if self.action == 3 {
            self.action = 0;
            return false;
        }
        let install = std::mem::take(&mut self.action) == 2;
        *dirty = true;
        if !safe {
            self.status = "Paused by operating mode".into();
            return false;
        }
        if install && !sentinel::newer(&self.latest) {
            self.status = "Check for a newer stable version first".into();
            return false;
        }
        if install
            && unsafe {
                MessageBoxW(h,w!("Back up Sentinel and install this update? Sentinel will close after verification."),w!("Sentinel update"),MB_YESNO|MB_DEFBUTTON2)!=IDYES
            }
        {
            return false;
        }
        let now = stamp();
        self.due = now + 86400;
        record("attempt", now);

        self.status = if install {
            "Downloading…"
        } else {
            "Checking… "
        }
        .into();
        let tag = if install {
            self.latest.clone()
        } else {
            String::new()
        };
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let (send, stop) = channel();
        self.cancel = Some(send);
        self.worker = Some(std::thread::spawn(move || {
            if run(tag, &tx, stop).is_err() {
                let _ = tx.send("Update failed or cancelled • retry later".into());
            }
        }));
        false
    }
}
fn read(k: &str) -> u64 {
    fs::read_to_string(file().with_file_name(k))
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0)
}
fn record(k: &str, t: u64) {
    let f = file().with_file_name(k);
    let _ = fs::create_dir_all(f.parent().unwrap());
    let _ = fs::write(f, t.to_string());
}
fn run(tag: String, tx: &Sender<String>, stop: Receiver<bool>) -> Result<(), ()> {
    let path = std::env::current_exe().map_err(|_| ())?;
    let installed = path.to_string_lossy().eq_ignore_ascii_case(
        &file()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(r"Programs\Sentinel\Sentinel.exe")
            .to_string_lossy(),
    );
    let name = if installed {
        "Sentinel-Setup-x64.exe"
    } else {
        "Sentinel-Portable-x64.zip"
    };
    let metadata = fetch(
        "/repos/Knoski50/sentinel-desktop-companion/releases/latest",
        2097152,
        None,
        &stop,
    )?;
    let meta = sentinel::companion::release(&metadata, name).ok_or(())?;
    if tag.is_empty() {
        tx.send(format!("META {meta}")).map_err(|_| ())?;
        return Ok(());
    }
    if meta["tag"] != tag || !sentinel::newer(&tag) {
        return Err(());
    }
    let get = |id: &str, limit, show| {
        fetch(
            &format!(
                "/repos/Knoski50/sentinel-desktop-companion/releases/assets/{}",
                meta[id].as_u64().ok_or(())?
            ),
            limit,
            show,
            &stop,
        )
    };
    let manifest = get("hashes", 8192, None)?;
    let size = meta["size"].as_u64().ok_or(())? as usize;
    let bytes = get("id", size, Some(tx))?;
    if bytes.len() != size || !sentinel::companion::check(&bytes, &manifest, name) {
        return Err(());
    }
    let stage =
        path.parent()
            .ok_or(())?
            .join(format!("Sentinel-{}-{}", std::process::id(), stamp()));
    fs::create_dir(&stage).map_err(|_| ())?;
    struct Stage(PathBuf);
    impl Drop for Stage {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let guard = Stage(stage.clone());
    fs::write(stage.join(name), bytes).map_err(|_| ())?;
    let mut child = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").ok_or(())?)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    )
    .args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        include_str!("../../tools/update.ps1"),
    ])
    .creation_flags(0x08000000)
    .env("SENTINEL_STAGE", &stage)
    .env("SENTINEL_SIZE", size.to_string())
    .env("SENTINEL_NAME", name)
    .env(
        "SENTINEL_SUMS",
        std::str::from_utf8(&manifest).map_err(|_| ())?,
    )
    .env("SENTINEL_PATH", path)
    .env("SENTINEL_PID", std::process::id().to_string())
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .map_err(|_| ())?;
    let mut input = child.stdin.take().unwrap();

    let (out, lines) = channel();
    let stdout = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for l in BufReader::new(stdout).lines().map_while(Result::ok) {
            if out.send(l).is_err() {
                break;
            }
        }
    });
    let start = Instant::now();
    loop {
        if !matches!(stop.try_recv(), Err(TryRecvError::Empty)) || start.elapsed().as_secs() > 180 {
            let _ = child.kill();
            let _ = child.wait();
            return Err(());
        }
        match lines.recv_timeout(Duration::from_millis(150)) {
            Ok(l) => {
                let ready = l == "READY";
                let _ = tx.send(l);
                if ready {
                    if stop.recv_timeout(Duration::from_secs(10)) == Ok(false) {
                        writeln!(input, "GO").map_err(|_| ())?;
                        std::mem::forget(guard);
                        let _ = tx.send("GO".into());
                        return Ok(());
                    }
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(());
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                return child
                    .wait()
                    .ok()
                    .filter(|s| s.success())
                    .map(|_| ())
                    .ok_or(())
            }
            _ => {}
        }
    }
}
impl Drop for Updates {
    fn drop(&mut self) {
        if let Some(tx) = self.cancel.take() {
            let _ = tx.send(true);
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn fetch(
    route: &str,
    limit: usize,
    progress: Option<&Sender<String>>,
    stop: &Receiver<bool>,
) -> Result<Vec<u8>, ()> {
    use std::ffi::c_void;
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
    fn handle(p: *mut c_void) -> Result<Handle, ()> {
        if p.is_null() {
            Err(())
        } else {
            Ok(Handle(p))
        }
    }
    unsafe {
        let session = handle(WinHttpOpen(
            w!("Sentinel/0.3.2"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 8000);
        let host = handle(WinHttpConnect(session.0, w!("api.github.com"), 443, 0))?;
        let req = handle(WinHttpOpenRequest(
            host.0,
            w!("GET"),
            wide(route).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let accept = if route.ends_with("latest") {
            w!("Accept: application/vnd.github+json")
        } else {
            w!("Accept: application/octet-stream")
        };
        if WinHttpSendRequest(req.0, accept, u32::MAX, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, null_mut()) == 0
        {
            return Err(());
        }
        let mut code = 0u32;
        let mut size = 4;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut code as *mut u32).cast(),
            &mut size,
            null_mut(),
        ) == 0
            || code != 200
        {
            return Err(());
        }
        let mut bytes = Vec::new();
        let mut buf = [0u8; 32768];
        let mut last = 0;
        let start = Instant::now();
        loop {
            if !matches!(stop.try_recv(), Err(TryRecvError::Empty))
                || start.elapsed().as_secs() > 120
            {
                return Err(());
            }
            let mut got = 0;
            if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut got) == 0 {
                return Err(());
            }
            if got == 0 {
                break;
            }
            if bytes.len() + got as usize > limit {
                return Err(());
            }
            bytes.extend_from_slice(&buf[..got as usize]);
            let pct = bytes.len() * 100 / limit;
            if let Some(tx) = progress {
                if pct >= last + 5 {
                    last = pct;
                    let _ = tx.send(format!("Downloading   {pct}%"));
                }
            }
        }
        Ok(bytes)
    }
}
