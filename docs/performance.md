# 0.3.4 verification

## Frame pacing

Instrumented GNU release builds under Wine logged a monotonic timestamp and dispatch message immediately before each particle draw, retaining the trace in memory until shutdown. Two five-second Preview clicks per cadence, a borderless test window for the cap, Xvfb at 1600 × 1000. Exclude gaps between runs. This measures scheduling at draw time, not display refresh or native Windows frame times.

In 0.3.3, mouse down and mouse up each bypassed the repeating 42 or 84 ms timer through a dirty flag. The trace showed four extra input-driven frames at each cadence. The timer also rounded the target interval upward on every tick. No evidence showed a one-second asset load. Native timer coalescing may add variability. The new message wait uses absolute deadlines, skips overdue frames and merges requests. Seasonal state initializes immediately, with its own monotonic timeline. Cached particles move during both fades.

| Target | Version | Frames | Mean ms | Sample SD ms | Range ms |
|---|---|---:|---:|---:|---:|
| 24 FPS | 0.3.3 | 242 | 41.42 | 3.83 | 9.04–43.02 |
| 24 FPS | 0.3.4 | 240 | 41.63 | 1.62 | 29.09–53.12 |
| 12 FPS | 0.3.3 | 123 | 82.05 | 9.13 | 22.64–85.08 |
| 12 FPS | 0.3.4 | 120 | 83.34 | 2.00 | 72.08–93.49 |

One final desktop frame coincided with a mouse event when a deadline was due. The cap controls the scheduled rate. Late OS dispatch can still produce individual shorter or longer intervals.

## Resources

Short Wine samples of GNU builds. The two desktop runs used the same isolated prefix, six seconds each. CPU is process time divided by elapsed time and the two-CPU quota. RSS uses Linux process samples every 250 ms, excluding Wine services. A concurrent compiler ran during part of the benchmark. Small differences are inconclusive.

| Scenario | CPU % | RSS MiB |
|---|---:|---:|
| 0.3.3 desktop | 0.915 | 24.86 |
| 0.3.4 desktop | 0.915 | 24.73 |
| Borderless, 8 s | 0.685 | 24.73 |
| Silent, 6 s | 0.083 | 23.53 |
| Overview, 6 s | 3.411 | 30.19 |
| Seasonal controls, 4 s | 1.494 | 30.94 |
| Preview, 4 s | 1.869 | 30.94 |
| 100 rapid preview clicks, 16 s | 8.004 | 30.94 |
| After previews, 10 s | 0.897 | 30.94 |
| Before 12 menu interactions | 1.493 | 30.23 |
| After 12 menu interactions | 1.619 | 30.48 |

Wine tests sent emblem and notification-area callback messages to the real application and checked Windows menu mode before and after Escape, outside clicks, switching foreground windows and keyboard selection. Both interaction preferences were tested. The real Explorer notification area and physical input still need Windows verification. The small RSS change during menu use is not proof of a leak or of long-term stability. Native CPU, GPU, RAM and game impact remain unmeasured. The user's 6–9 MB and rounded zero utilization readings are earlier snapshots.

# 0.3.3 compatibility benchmark

Wine, Xvfb 1600 × 1000, GNU release, two CPU quota. Sentinel process CPU normalized to two CPUs, Linux RSS sampled every 250 ms. These short windows include UI input during the click test. They exclude separate Wine processes.

| Scenario | Seconds | CPU % | Mean RSS MiB |
|---|---:|---:|---:|
| Previous main 71133e2 desktop | 6 | 1.00 | 24.46 |
| Desktop | 6 | 1.00 | 24.70 |
| Borderless test window | 8 | 0.50 | 24.70 |
| Silent | 6 | 0.00 | 23.48 |
| Overview | 6 | 2.91 | 30.46 |
| Seasonal page idle | 4 | 0.87 | 30.91 |
| Playing | 4 | 1.50 | 30.91 |
| 100 rapid preview clicks | 16 | 7.71 | 30.91 |
| Six seconds after clicks stopped | 10 | 0.90 | 30.91 |

Separate Rust tests replayed 100 complete cycles with buffer reuse and pixel restoration checks. Neither test establishes long-term Windows stability. User Windows snapshots of about 6 MB idle and 9 MB with settings, with CPU and GPU rounding to zero, are historical observations. Native sustained load, GPU and game frame times remain unmeasured.

## Historical results

# Seasonal rendering • development build

Run `cargo run --locked --release --example season_cost` on the host. Results below are median microseconds per simulated frame on the Linux x86-64 development host with a two-CPU quota. The harness uses the release Rust renderer, default 120 px Crimson emblem and 24 fps timestamps. Each of 11 batches runs 20 five-second cycles (2,400 frames) without sleeping. The baseline uses the same emblem and timestamps. Burst timing includes tile construction, draw, pixel restoration and dropping the burst, but excludes Windows presentation.

| Effect | 16 particles | Extra vs baseline | 24 particles | Extra vs baseline |
|---|---:|---:|---:|---:|
| No burst | 34.99 | — | 38.34 | — |
| Winter | 119.14 | 84.15 | 151.17 | 112.83 |
| Spring | 117.67 | 82.68 | 145.88 | 107.54 |
| Summer | 106.87 | 71.88 | 150.04 | 111.70 |
| Autumn | 120.98 | 85.99 | 141.71 | 103.37 |

These are short host-side timings, not Windows process CPU percentages or GPU measurements. While particles are visible, Windows receives a frame even if the underlying glow is unchanged. A final clean frame removes the last particles. When inactive there is no burst allocation or particle draw. The existing animation timer remains the only frame source. Native gaming frame times and DWM costs need separate testing.

# 0.3.2 performance report

The user observed about 5 MB at idle and 8 MB with settings open on the previous native Windows build. CPU and GPU showed no noticeable activity in Task Manager. These snapshots do not measure sustained usage or establish 0.3.2 results. The user also confirmed working updates, AC projection and commands on that system.

| GNU Windows build under Wine | CPU % of two-CPU quota | Mean Linux RSS MiB |
|---|---:|---:|
| 0.3.1 Full Awareness | 0.92 | 24.40 |
| 0.3.2 Active | 0.67 | 24.39 |
| 0.3.1 Silent | 0.00 | 23.18 |
| 0.3.2 Silent | 0.00 | 23.08 |

One fresh process per case on Linux, Xvfb 1600 × 1000, default emblem, settings closed, manual updates, no enabled rules. Two-second warmup followed by twelve half-second /proc samples. CPU time divided by elapsed time and two CPUs. Zero means no observed CPU ticks during the short interval. These samples cannot establish a speedup. Windows working sets, GPU, settings-open costs and gaming frame times need native retesting.

Separate Wine smoke runs exercised all four editors, the status overlay and history. With visual notifications disabled a reminder scheduled three actions. Disabling the delayed rule logged cancellation. Two benign commands produced separate launch and exit events with codes 0 and 1. No external monitor changes were attempted.

# 0.3.1 compatibility measurements

Windows x64 GNU release candidates on Linux with Wine and Xvfb at 1600 × 1000, 96 DPI. Same two-CPU quota, manual updates and default 120 px Crimson. Each fresh process warmed up for two seconds, with 1.2 extra seconds for scheduled cases. Eight half-second Linux /proc samples per run. CPU is process CPU time divided by elapsed time and two CPUs. RSS is mean Linux resident memory. [Raw output](wine-031.txt).

| Case | CPU % of quota | RSS MiB |
|---|---:|---:|
| 0.3.0 desktop | 1.00 | 23.63 |
| 0.3.1 desktop, automation off | 0.75 | 24.52 |
| 0.3.1 idle AC rule | 0.75 | 24.30 |
| 0.3.1 pending 30 s Show action, Silent | 0.00 | 23.23 |
| 0.3.1 reminder and speech | 1.25 | 24.45 |
| 0.3.1 same with 5 s reaction | 1.12 | 24.63 |
| 0.3.0 Silent | 0.00 | 22.35 |
| 0.3.1 Silent with AC automation | 0.00 | 23.15 |
| 0.3.0 Overview open | 2.75 | 29.08 |
| 0.3.1 Overview open | 3.00 | 29.81 |

All other cases closed settings. Reminder cases also scheduled a delayed Show rule. The pending window ended before execution. Wine history confirmed delivery and suppression. A separate test ran a delayed Balanced profile action after a reminder and verified editing through a Win32 EDIT field. No display or command actions were executed. Measurements precede final sidebar icon, availability and scheduler refinements. Short samples resolve approximately 0.125 percentage points, so zero indicates no observed ticks and differences do not establish a speedup. Wine server and desktop composition costs are excluded.

Native laptop CPU, GPU, memory, sleep behavior, hardware notifications, projection and game frame times remain unverified. Run tools/Measure-Sentinel.ps1 on Windows for at least 120 seconds per steady state. Record the version, profile, settings visibility, trigger state and display configuration. Repeat short reaction trials separately.

# 0.3.0 candidate performance

Release x64 Windows GNU executable under Wine on Debian Linux, Xvfb 2200 × 1500 at 96 DPI, 120 px Crimson, two-CPU quota. Each fresh process warmed up for two seconds plus two extra for the borderless test. Nine one-second Linux /proc samples per scenario. Mean process RSS and CPU time divided by elapsed wall time and two CPUs. The settings case used Overview at 960 × 640. Other cases closed settings. No update download was measured. [Raw output](wine-measurements.txt).

| Scenario | CPU % of quota | RSS MiB |
| --- | ---: | ---: |
| Full Awareness | 0.89 | 23.49 |
| Balanced | 0.78 | 23.88 |
| Eco | 0.44 | 23.34 |
| Silent | 0.00 | 22.51 |
| Full Awareness with settings | 3.50 | 29.10 |
| Borderless fixture | 0.50 | 23.75 |
| Hidden | 0.00 | 22.04 |

Zero means no observed CPU tick. The 0.2.2 Wine run used a smaller display. Desktop and Balanced CPU were higher in this short run. Open settings used less RSS but more CPU. These observations do not demonstrate performance parity. Another process with custom Jade and Midnight selected fell from 30.0 to 25.1 MiB RSS two seconds after closing settings. Measurements exclude compositor, graphics driver, helper processes and other OS costs. The user's previous native snapshot around 9.5 MB and near-zero CPU/GPU is not a sustained benchmark. Native Windows CPU, GPU, memory, long-run leak behavior and gaming frame times remain unmeasured. Use [the verification checklist](windows-checklist.md).

Twenty Rust tests passed on the host and in the Windows test binary under Wine. The Wine UI run opened every sidebar page directly at 960 × 640 and 1200 × 810. Separate starts at 120, 144 and 192 DPI produced 1200 × 800, 1440 × 960 and 1920 × 1280 buffers. Dragging to 710 × 516 changed the gallery to two columns. Both sample folders imported, a dialogue window appeared and both selections persisted through restart. The borderless test reported visible and click-through. These runs did not exercise a live monitor DPI transition.

## Historical 0.2.2 results


Same Wine protocol as the historical report below. The test prefix had no GitHub credential. Fresh processes used default settings except the scenario change. Full Awareness was used for the settings, borderless and hidden cases. The profile series preceded a settings-only redraw optimization and updater shutdown join. Settings were then remeasured with the packaged build.

| Mode | CPU % of two-CPU quota | Mean Linux RSS MiB |
| --- | ---: | ---: |
| Full Awareness, panel closed | 0.78 | 23.35 |
| Balanced | 0.39 | 23.25 |
| Eco | 0.22 | 23.06 |
| Silent | 0.00 | 21.95 |
| Borderless test | 0.50 | 23.32 |
| Hidden | 0.00 | 21.64 |
| Full Awareness, panel open | 2.55 | 32.13 |

Short runs cannot establish sustained savings. The first open-panel run measured 6.27%. Limiting the preview to roughly eight updates per second and scaling only the changed area reduced that overhead. The desktop logo retains its own cadence. No CPU tick was observed in Silent or hidden during the sample. Real game performance, native Windows process metrics, GPU use and transient updater cost remain unmeasured. See [audit](audit.md) and the [native checklist](windows-checklist.md).

## Archived 0.2.1 measurements


The packaged 64-bit Windows GNU release ran under Wine 10 on Debian Linux with Xvfb at 1280 × 800. The container allowed two logical CPUs. Each scenario used a new process with a 120 px emblem, normal monitoring and settings closed. After two seconds of warm-up, nine one-second Linux /proc samples measured mean resident memory and elapsed process CPU time divided by wall time and the two-CPU quota. The monitor-sized borderless popup had two additional seconds for detection. The dialogue case used --test-dialogue with Hold seconds set to 12 so the measurement covered a visible, steady bubble. It did not benchmark continuous typing.

| Scenario | Mean RSS (MiB) | CPU (% of quota) | 0.2 rerun CPU (%) |
| --- | ---: | ---: | ---: |
| Desktop | 22.93 | 0.83 | 0.72 |
| Dialogue | 23.32 | 0.78 | 0.78 |
| Borderless fixture | 23.34 | 0.50 | 0.61 |
| Hidden | 21.71 | 0.00 | 0.06 |
| Static | 23.02 | 0.00 | 0.06 |
| Animated, monitoring off | 21.69 | 0.78 | 1.00 |

Zero means no observable process CPU tick during this short sample. Original 0.2 results were 1.55%, 1.66%, 1.28% and 0.06% for the first four scenarios. Repeating the old build showed large variation. Desktop CPU rose relative to the fresh baseline and fullscreen CPU fell. Neither difference proves a sustained improvement. Both active scenarios exceed the requested CPU targets in Wine. No native Windows, PowerShell, hardware GPU or game frame-time measurements were available. RSS excludes Wine server, compositor and GPU costs and differs from Windows working set.

## Investigation

The static versus monitoring-off comparison isolated animation and presentation as the main recurring cost here. It did not separate GDI from Wine window updates. The renderer still uses the same GDI surfaces, frame limits, glow and sweep math. Sparse coverage omits empty pixels, caches glow colors per frame and skips unchanged cores. Existing surfaces and PDH buffers are reused. Zero glow stops the frame timer. Dialogue updates on its own timer or geometry changes and sleeps through holds. The tray bitmap is deselected before icon creation and released immediately. GDI resource lifetime still needs a long Windows soak test.

## Verification

All 14 release tests passed on the host and as a Windows binary under Wine. Historical logs are in the 0.2.1 tag. A separate Wine run opened Diagnostics, enabled logging, ran a CPU preview and observed its SIM line, decision and log entry. The borderless fixture observed a visible click-through overlay.  The user reported network dialogue working on Windows 0.2. Charger transitions are covered by logic tests only. Use [the hardware checklist](windows-checklist.md).

## Limits and native checks

- No actual network, charger, power profile, USB, standby or temperature transitions were induced. Verify those on Windows. Network status uses Windows connection profiles, so VPNs, captive portals, several adapters and permission restrictions can affect the result. Wi-Fi profile names may differ from SSIDs. Very short transitions can be intentionally missed.
- The GPU percentage is the busiest PDH engine after summing process instances by adapter LUID, physical adapter and engine index. Counter driver support and instance naming vary. Temperature is for the display DC adapter, which may differ from the busiest GPU. Some hardware lacks readable temperature data. The sensor page labels missing readings unavailable. No reliable documented profile reader was identified for Armoury Crate. Silent, Performance and Turbo remain unavailable. No EC access, driver installation or inferred vendor labels are used. Windows power overlay labels are independent of ASUS firmware profiles.
- Media detection uses Windows' current media session, including video. Some players do not publish one. Sleep notifications may arrive too late to draw before suspension. USB interface events can represent several functions of one device.
- Hidden mode stops overlay and dialogue rendering and drops optional sensor monitoring. Default fullscreen pauses optional queries, discards stale worker responses and starts new baselines on return. Warnings-only keeps battery, RAM and thermal checks. Opting into all fullscreen dialogue enables regular sampling. High RAM slows desktop metrics to 30 seconds and temperatures to 60 seconds. Foreground checks run every 500 ms or five seconds when hidden via tray. RAM protection checks every five seconds. Borderless detection is heuristic. Exclusive fullscreen can cover the logo. Check real games, Windows startup, mixed-DPI movement, tray behavior, battery-only operation and focus restoration on Windows 10 and 11.
- The GDI settings panel is a fixed physical size. The bubble scales from the emblem monitor DPI when opened. The binary is unsigned. No administrator privileges are required.
