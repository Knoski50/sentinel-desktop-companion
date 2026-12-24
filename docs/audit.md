# 0.3.4

Cargo.lock changes only the application version. The main thread replaces the periodic logo timer with a deadline-based Windows message wait. Static and hidden operation block on messages. No timer-resolution changes, global input hooks, new workers, services, dependencies or polling intervals. Metric latches use five fixed records. The foreground menu owner exists only during a native popup.

# 0.3.3 dependency changes

No new runtime dependencies, services, threads or timers. The existing scheduler draws one seasonal layer. Live and preview state reuse bounded buffers and cached sprites. RAM pressure sampling shares the monitor read and skips it when neither policy nor monitoring needs it. CI downloads the previous public installer and verifies its pinned SHA-256 before upgrade testing.

# 0.3.2 dependency audit

The lockfile changes only Sentinel’s version. The sorted DLL import lists from objdump on the 0.3.1 and 0.3.2 Windows GNU release binaries match. These lists establish static dependencies only. A native runtime module trace remains outstanding.

The new controls use existing Win32 menus, EDIT fields, GDI and RegisterHotKey. No new worker, service, keyboard hook, network destination or polling timer was added. Feedback uses a separate nonactivating, click-through layered window so showing a status does not displace speech. The app releases the draw surface and font cache after submitting pixels. The existing message loop drops the window on expiry, hiding or suppression. An optional second marker persists while enabled and visible. Windows composition and tray costs are external.

The status summary checks local rule state. Large rule sets can add work. Supervised commands report the direct process exit code where available. Independent applications and process descendants retain their earlier lifecycle. Keep sensitive data out of arguments and configuration.

# 0.3.1 dependency and activity changes

Comparison of GNU x64 PE imports with the 0.3.0 binary using objdump showed one new unique library, winhttp.dll. Kernel32 also occurs under different casing. ZIP with deflate, chrono and SHA-256 link into the executable. No new installer prerequisite, WMI polling, service, keyboard hook or persistent worker. Windows runtime module and service traces remain outstanding.

The existing UI loop compares shared deadlines on the foreground heartbeat. Delayed actions can briefly arm timer 68 for a closer deadline. Reactions share the overlay clock. The hidden heartbeat uses 500 ms when rules or reminders need scheduling. Opted-in Silent AC rules retain power notifications, take initial and event-driven readings and recheck before projection. SetDisplayConfig and RegisterHotKey use Windows APIs on the existing thread. Short actions and import validation can briefly occupy that thread.

A public check uses one temporary WinHTTP worker. No token lookup or subprocess for discovery. WinHTTP may use OS proxy, DNS and TLS services. A confirmed, verified install adds a temporary pipe reader and a local PowerShell helper. The helper can outlive Sentinel to perform replacement or launch NSIS. Cancellation can wait on network timeouts. User-configured Launch actions start independent apps. Explicit commands discard output and the immediate child is stopped at timeout or clean exit. Descendants are outside this guarantee. No native post-exit trace has been collected.

History persistence is off initially. Rule configuration, plain-text command arguments and reminder schedules use companion.json. History stores displayed content locally when enabled. No analytics.

# 0.3.0 dependency audit

Compared with 0.2.2 and the [0.2.1 baseline](baseline.md). The x64 GNU PE import list is unchanged byte-for-byte as reported by objdump DLL Name lines. Runtime module enumeration on Windows remains pending. The semver Rust crate is linked statically. No renderer replacement, new Windows service, WMI query, hook, independent scheduler, driver or analytics was added. RegisterHotKey is optional. Credentials use Advapi32. Normal idle operation still has one process, one UI thread and up to one active monitoring worker, excluding OS-managed threads. Workers may overlap briefly while WinRT calls finish during profile changes.

The original Power, PDH, WDDM, WinRT, shell and COM caveats still apply. Balanced reduces hardware sampling. Eco omits USB subscription, media manager, CPU, GPU and thermal sampling. Silent unregisters optional notifications and drops the monitoring worker and PDH query. Its only regular app timer is foreground protection every 500 ms, 5 s when manually hidden. Full/Balanced/Eco use 42/84/167 ms logo timers at most, with 84 ms minimum for animated gaming. Bubble timing is unchanged. Settings allocate separate temporary surfaces. The preview shares existing timers. See [measurements](performance.md).

During an eligible update check there are temporarily two extra Rust threads for subprocess supervision and pipe reads, and one Windows PowerShell process. It can incur substantial transient .NET, TLS, DNS, network, console-host, antivirus and OS resource costs outside Sentinel. No app HTTP traffic is intended otherwise. A confirmed install can run NSIS and relaunch Sentinel. The installer and uninstaller may spawn temporary NSIS helpers. The monitor thread ends with process exit. Normal close cancels and joins update supervision. The approved replacement helper intentionally outlives the old process until replacement or installer completion. No persistent updater is registered. Forced termination can leave a helper until timeout. Native process-tree and service traces, authentication, rollback after real installation, and post-exit verification remain outstanding.

## Settings and skin costs

The existing png 0.17 build dependency is now statically linked at runtime for validated RGBA skins. No native import-library changes were found in the two GNU binaries. No new monitoring thread, child process, hook or account requirement. The previous WinRT worker can skip the media manager or network queries independently. The settings window owns a native-resolution DIB, cached GDI fonts, a bounded recent history view and active preview textures. The catalog validates custom packages when opening settings, including transient decoding. Repeated gallery scans may be noticeable with many large skins. Only active artwork stays decoded outside settings. Built-ins share one embedded emblem mask.

The preview uses the logo clock and limits updates to one per 160 ms. Hover transitions use three temporary 24 ms timer ticks. Closing destroys the window and drops its surface, font and preview caches. Tray controls and fullscreen protection remain. UI uses the existing GDI path plus CPU edge coverage for rounded elements and icons. Public checks can now run without a credential. Disable daily checks for an offline configuration.

## Known limitations

Wine font substitution differs from Segoe UI on Windows. Long text or custom names can end in ellipses. Full animated dialogue is shown via Preview dialogue, while the inline preview shows style and personality. Settings use a custom bottom-right resize grip and mouse wheel. Thumbnails are static. Multimonitor transitions, real game behavior, signing, live authenticated and public updates and physical sensor compatibility remain unverified. Monitoring availability depends on drivers and permissions. Very large DPI surfaces consume more memory while settings are open. Folder imports only. The executable is unsigned and the local Wine installation lacks the 32-bit runtime for NSIS.

## Windows runner

[0.3.0 source workflow](https://github.com/Knoski50/sentinel-desktop-companion/actions/runs/51279947504) passed for commit 4e0dc86. It tested Rust, the PowerShell checksum and failed-swap cases, and two silent installations on a Windows runner with unchanged settings. No production tag was pushed. These checks do not prove that every hardware monitor, live update or cross-version migration works. The attached local GNU executable and NSIS installer were built from the same Rust and installer sources. CI uses MSVC.
