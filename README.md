# Sentinel 0.4.0 • Awakening & contextual awareness

A stationary notification-area companion for x64 Windows 10 and 11. The unsigned portable app runs offline without administrator privileges. A per-user NSIS installer is also available. Optional public updates use WinHTTP without credentials. PowerShell handles the verified local installation. Read [setup and recovery](docs/release.md).

![Sentinel settings and desktop emblem under Wine](docs/preview.png)

## New in 0.4.0

[Setup, privacy, pack format and migration](docs/awakening.md) · [Example particle pack](examples/fireflies)

Use Monitoring to adjust session detection and Dialogue to choose which greetings you hear. Enable Celebrations to add your birthday or local holiday dates. Appearance contains the startup sequence, reaction controls and particle pack editor. These features use local data and the existing frame scheduler.

## Independent branding and seasonal effects

Sentinel has its own [editable S icon](assets/Sentinel.svg). ASUS ROG artwork is an optional emblem skin. Choose Appearance → Seasonal Effects to preview snow, petals, glints or leaves and enable per-event triggers. See [controls and icon build requirements](docs/seasonal.md).

## Use

Download the installer or portable archive from [GitHub Releases](https://github.com/Knoski50/sentinel-desktop-companion/releases/latest). For portable use, extract and run **Sentinel.exe**. The embedded logo starts near the bottom right of the primary work area. Drag to reposition. Left-click the notification-area icon for settings. Right-click the icon or emblem for settings, visibility, click-through, return to primary display and exit. Windows may put the icon under hidden icons. Starting with `--settings` opens the panel on first launch. Only one instance runs per user session.

The charcoal panel is created on demand. Drag its header, adjust values with + and −, toggle switches, and close with ×. Preview width is capped to fit. The default white mark is 120 physical pixels wide plus transparent padding. A six-second pulse and a light sweep every third cycle affect only the glow. Speed is a percentage of the default rate.

Settings are stored in `%LOCALAPPDATA%\Sentinel\emblem.json`. See [the schema](settings.schema.json). Position is the top-left of the padded window in virtual desktop coordinates. Reset restores defaults while keeping position. The startup switch registers the quoted executable path under the current user's Windows Run key. Disable startup before moving or deleting the executable. Exit before manually editing settings.

## Companion features

[Read the 0.3.5 guide](docs/Sentinel-Guide.pdf) or [download the editable Word version](docs/Sentinel-Guide.docx).

Open [History](docs/ui/history-wine.png), [Reminders](docs/ui/reminders-wine.png) or [Automation](docs/ui/automation-wine.png) directly from the sidebar. These screenshots are Wine captures. See [the companion guide](docs/companion.md) for scheduling, reaction colors, local packs, hotkeys and display safety. History persistence, automation and command execution start disabled. The AC templates require explicit opt-in and physical testing.

## Skins and interface

Open Appearance to select an emblem and Dialogue to choose a bubble style and personality separately. Preview dialogue renders the real bubble. The skin gallery uses static thumbnails. To import, extract the included Jade and Midnight folders under `%LOCALAPPDATA%\Sentinel\Import` and select Import folders on either page. See the [skin guide](docs/skins.md) and [screenshots](docs/ui). The original Crimson mask remains embedded for offline operation.

## Profiles

Click the profile at the bottom of the sidebar to cycle, choose directly on Performance or right-click the tray. Click the shortcut control to cycle Off and Ctrl+Alt+A through Z. Registration conflicts are indicated. Drag the lower right grip to resize. The mouse wheel scrolls when the canvas exceeds the viewport. Settings draw at the window resolution using monitor DPI. The gallery switches between two and four columns. Settings position and size are saved locally. The profile and shortcut persist across restarts.

| Profile | Logo cap | Monitoring |
| --- | --- | --- |
| Active | 24 fps | All enabled sources, idle conversation every 15 minutes on desktop or 45 minutes in fullscreen by default |
| Silent | static | Foreground safety, controls and explicitly enabled automation |

Legacy Balanced and Eco configurations and automation targets continue to run. Active is the former Full Awareness. Profiles override preferences in memory. No Windows power plan or ASUS setting is changed. Fullscreen and RAM limits can reduce activity further. See the [baseline](docs/baseline.md), [final audit](docs/audit.md) and [changelog](CHANGELOG.md).

## Dialogue

Under **Dialogue**, set a separate cooldown for each event and direction. Choose seconds, minutes or hours beside its switch. Zero disables the repeat delay. Idle speech has 156 new local lines across the three personalities, with optional interval variation and separate desktop and fullscreen settings. [Dialogue setup](docs/dialogue.md)

## System awareness

![System awareness settings](docs/awareness.png)

Open **Monitoring** to choose categories, thresholds and sampling. Event speech switches live on Dialogue and sensor readings on Diagnostics. Defaults are five seconds for utilization and ten seconds for temperatures. Configure each metric’s high threshold, rearm gap, hold time, cooldown and optional recovery message in [Monitoring](docs/dialogue.md#metric-alerts). RAM protection is off on new installs and upgrades. Use Performance → Automatic Protection to set activation and recovery, select restrictions and adjust fullscreen behavior. High memory warnings remain independent. [Details](docs/seasonal.md)

Open **Dialogue** to select Gamer, Sarcastic or Professional, adjust position, opacity, text, timing and suppression, or send a local test message. See the [dialogue guide](docs/dialogue.md) for presets, event names and customization. All settings from Phase 1 are retained. Existing files without an awareness object load with defaults. Turn off Monitoring to stop the new sensor queries or Dialogue to keep readings while muting speech.

The Win32 message thread handles USB device-interface and power notifications. One worker requests WinRT connectivity profiles and media status, including network change notifications. Internet availability comes from Windows, without application network probes. Connected profile names can appear on screen. No telemetry is sent. Optional diagnostic logging defaults off. The application reads system idle time without capturing keys. It never requests track metadata.

The main monitor uses GlobalMemoryStatusEx, GetSystemTimes, PDH engine counters, GetSystemPowerStatus, power plan APIs and local time. Windows power overlay names are distinct from manufacturer performance profiles. ASUS Silent, Performance and Turbo are unavailable without a reliable vendor provider. GPU temperature uses read-only WDDM data when exposed by the display adapter. CPU temperature requires an existing compatible Core Temp shared-memory reading in absolute Celsius on a single socket. Nothing is installed.

## Reliability and diagnostics

Open Diagnostics for live timers, registration, AC source, Windows state, most recent event batch, selection or suppression reason and the last bubble successfully rendered. Sensor age is measured since the last valid reading. “Last” indicates a historical value with no current reading. Unavailable can also mean paused or warming up. A zero logo timer means static or hidden.

Simulate event offers all 24 manual previews. Each uses sample text and bypasses automatic filters except Silent, hidden and fullscreen restrictions. Simulations leave real event history untouched. Event log writes uptime milliseconds, keys and decisions locally to `%LOCALAPPDATA%\Sentinel\events.log`. At 64 KiB it starts over. The diagnostic file excludes names and rendered text. Optional History persistence separately saves displayed text. Long simultaneous decisions may be clipped in the panel. Enable logging before reproducing those cases.

See the [Windows verification checklist](docs/windows-checklist.md), [PowerShell sampler](tools/Measure-Sentinel.ps1) and [measurements](docs/performance.md).

## Build

Install stable x64 Rust via rustup and Visual Studio Build Tools with the C++ desktop workload and Windows SDK. Run these commands in PowerShell from the repository root.

```powershell
rustup target add x86_64-pc-windows-msvc
cargo fetch --locked
./build.ps1
```

The repository dist EXE was cross-compiled with Rust 1.88 and MinGW-w64 GCC 14 POSIX on Linux. To reproduce that target, install the x86_64-w64-mingw32-gcc linker and run the following.

```sh
rustup target add x86_64-pc-windows-gnu
cargo fetch --locked
cargo test --release --locked --offline
cargo build --release --locked --offline --target x86_64-pc-windows-gnu
```

The build uses png to convert assets/emblem.png to two coverage masks. The application uses serde and serde_json for preferences, and windows-sys for Win32. Cargo.lock records transitive dependencies. The Windows workflow builds release downloads with MSVC. Optional update checks contact GitHub. No telemetry, injection or graphics hooks.

## Implementation and asset provenance

src/lib.rs separates visual sampling from mode selection. src/desktop.rs owns the native message loop, reusable premultiplied BGRA surface, adaptive timers, tray and window lifecycle. src/desktop/panel.rs owns temporary settings resources. src/dialogue.rs implements selection and timing. src/desktop/monitor.rs and bubble.rs provide Windows integration using windows and windows-sys. The renderer uses UpdateLayeredWindow and GDI. This small overlay avoids a dedicated graphics device. There is no Direct2D or DirectComposition backend in this build.

The PNG is a transparent adaptation generated from the supplied ROG image visible in chat. The original JPEG or PNG was unavailable as a file and is absent from this repository. The shape and glow may differ slightly. The asset is embedded at build time. ASUS and ROG marks belong to their owners. No affiliation is implied.

See [measurements and limitations](docs/performance.md).
