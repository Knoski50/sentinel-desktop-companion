# Phase 1 release measurements

The bundled x64 release ran under Wine 10 on Debian Linux with Xvfb at 1280 × 800 and a two-CPU cgroup quota. The 120 px logo used default settings with the panel closed. Each scenario started a fresh process and warmed up for three seconds. A fullscreen fixture opened after warmup and settled for two more seconds. Each sample period lasted 12 seconds. Linux /proc process times were divided by elapsed wall time and the two-CPU quota. Mean RSS was sampled once per second. The separate Wine server, X server and desktop compositor are excluded.

| Scenario | Mean RSS, MiB | CPU, % of quota |
| --- | ---: | ---: |
| Desktop | 19.18 | 1.21 |
| Borderless fullscreen | 19.20 | 0.67 |
| Hidden from launch | 19.07 | 0.00 |

Hidden CPU was below the counter resolution for this interval. The desktop and fullscreen CPU samples exceed the preferred 0.5% target in this environment. The runs are brief compatibility measurements. Windows GPU usage, GTX 1650 game performance, native CPU utilization and mixed-DPI behavior remain unverified. The fullscreen fixture was a monitor-sized Win32 popup. It verified the visible flag and WS_EX_TRANSPARENT on the emblem. No game or exclusive fullscreen was tested.

The application samples RAM every five seconds and checks the foreground monitor every 500 ms. Pressure starts at 80% and remains latched until below 75%. Desktop animation uses 42 ms ticks. Pressure and fullscreen use 84 ms ticks and omit sweeps. Static and hidden modes stop the frame timer. Identical visual parameters skip pixel updates. These are caps, not measured frame rates. Unit tests cover RAM transitions, fullscreen policies, transparent pixels, white core, repeated-frame suppression and the six-second cycle at 50, 120 and 300 px. No physical RAM stress test was performed.

## Native verification still needed

Run the EXE on Windows 10 and 11 with the panel closed. Record Task Manager process CPU, memory and GPU engine over at least two minutes each during idle, high RAM, a borderless game, static fullscreen and hidden operation. Compare game frame times with Sentinel on and off. Check focus, tray recovery, launch at sign-in, negative monitor coordinates and restart persistence. There can be a detection delay of roughly half a second when entering fullscreen. Exclusive fullscreen may obscure the logo. The panel uses fixed physical dimensions and mouse controls. Move to primary display recovers an off-screen position. The release is unsigned and may trigger SmartScreen.
