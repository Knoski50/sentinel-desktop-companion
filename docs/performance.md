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
