# Sentinel 0.2 release measurements

The packaged 64-bit Windows GNU release ran under Wine 10 on Debian Linux with Xvfb at 1280 × 800. The container allowed two logical CPUs. Each scenario used a new process with a 120 px emblem, normal monitoring and settings closed. After two seconds of warm-up, nine one-second Linux /proc samples measured mean resident memory and elapsed process CPU time divided by wall time and the two-CPU quota. The monitor-sized borderless popup had two additional seconds for detection. The dialogue case used --test-dialogue with Hold seconds set to 12 so the measurement covered a visible, steady bubble. It did not benchmark continuous typing.

| Scenario | Mean RSS (MiB) | CPU (% of quota) |
| --- | ---: | ---: |
| Desktop | 23.59 | 1.55 |
| Dialogue | 23.67 | 1.66 |
| Fullscreen | 23.30 | 1.28 |
| Hidden | 21.64 | 0.06 |

The CPU target of 0.5% was missed during normal operation under Wine. Memory stayed below 40 MiB here. A separate initial test before suspending the fast timer during message holds measured 1.17% CPU on the desktop and 1.83% with dialogue visible. Test duration is short and baseline variation is large. These results cannot establish a native Windows performance improvement. The X server, Wine server, desktop compositor and GPU memory are excluded. No native Windows, discrete GPU or in-game frame-time measurements were available.

## Verification

The 10 release tests passed both as host tests and as a Windows test executable under Wine. See windows-tests.txt. They cover the existing pixel and operating-mode tests, simulated Wi-Fi transitions, power and charger edges, cooldowns, priority, missing readings, sustained thresholds, typing and fade timing, corner placement, suppression and JSON compatibility. A live Wine session opened both pages, persisted a 95% opacity change, displayed a test bubble and reported a visible, click-through overlay during the borderless fixture. The diagnostic text in wine-measurements.txt includes the emulated OS version. The hidden overlay's unshown 1 × 1 window is not a rendered logo.

## Limits and native checks

- No actual network, charger, power profile, USB, standby or temperature transitions were induced. Verify those on Windows. Network status uses Windows connection profiles, so VPNs, captive portals, several adapters and permission restrictions can affect the result. Wi-Fi profile names may differ from SSIDs. Very short transitions can be intentionally missed.
- The GPU percentage is the busiest individual PDH engine instance, not aggregate board usage. Some hardware lacks readable temperature data. The sensor page labels missing readings unavailable. Vendor-specific ASUS modes are unavailable. Windows power overlay labels are independent of ASUS firmware profiles.
- Media detection uses Windows' current media session, including video. Some players do not publish one. Sleep notifications may arrive too late to draw before suspension. USB interface events can represent several functions of one device.
- Hidden mode stops overlay and dialogue rendering and drops optional sensor monitoring. Fullscreen and high RAM slow nonessential sampling to 30 seconds for metrics and 60 seconds for temperatures unless fullscreen alerts require normal sampling. The existing foreground check runs every 500 ms. Borderless detection is heuristic. Exclusive fullscreen can cover the logo. Check real games, Windows startup, mixed-DPI movement, tray behavior, battery-only operation and focus restoration on Windows 10 and 11.
- The GDI settings panel is a fixed physical size. The bubble scales from the emblem monitor DPI when opened. The binary is unsigned. No administrator privileges are required.
