# Customizing Sentinel dialogue

![The default test message](dialogue.png)

Open Settings → Dialogue. Enable Typewriter to reveal one character at a time. The default timing is 180 ms in, 25 ms per character, a four-second hold after the last character and 250 ms out. Quiet seconds controls the global interval between starts. Test dialogue bypasses the automatic cooldown but stays hidden while the emblem is hidden or the foreground app is fullscreen. You can also launch a fresh instance with `Sentinel.exe --test-dialogue`.

The bubble uses a separate click-through, nonactivating layered window. Its position is relative to the center of the emblem. It changes sides near work-area edges. The selected font and drawing surface live only for the message. No animation timer remains for the bubble after dismissal.

## Editing the database

Edit assets/dialogue.json in the source tree and rebuild. The file is compiled into the executable so the distributed app remains standalone. Preserve all 24 keys. Each array has nine distinct strings in this order.

| Array positions | Style |
| --- | --- |
| 1–3 | Gamer |
| 4–6 | Sarcastic |
| 7–9 | Professional |

Use short plain-text lines. The literal token `{value}` inserts the current profile name for wifi_on and wifi_change, the Windows mode or friendly plan name for mode and plan, and a formatted reading with units for cpu, gpu, ram, cpu_hot, gpu_hot and low. Keep room for 32 extra characters. Very long words may be clipped. Network names are local and are never written to the settings file.

To change the three manual preview messages, edit src/desktop.rs. To add a new event, implement its source in src/desktop/monitor.rs and supply its array. Event switches are built from the database keys. Run `cargo test --release --locked` after editing.

## Event behavior

The manager compares changes against a silent baseline. Network changes settle for 1.5 seconds. AC notifications copy the DWORD while Windows owns the buffer. Source 0 denotes AC and 1 denotes battery. UPS and unknown values are ignored. A 350 ms debounce merges bouncing edges. Stale polling is ignored for two seconds. GetSystemPowerStatus samples every five seconds while active and uses the opposite encoding. The highest priority eligible message wins each batch. There is no playback queue. Critical heat and low battery warnings outrank charger changes, then RAM, Wi-Fi and wake, then routine events. Confirmed charger transitions bypass both quiet periods and per-event cooldowns. Simultaneous critical warnings can still win. An important warning may interrupt routine speech. Two important warnings still respect the global gap.

Cooldowns are 45 seconds for routine events, two minutes for media, five minutes for sustained resource warnings, 15 minutes for inactivity and four hours for clock events. Inactivity reminders are spaced about 15–20 minutes apart after the initial delay. Morning and night transitions use local hours 07 and 23. The last line of a given event is excluded on its next appearance.

Fullscreen dialogue enables all eligible events. Leave it off and enable only Fullscreen warnings to allow low battery, CPU/GPU heat and RAM warnings. Both options default off. At 80% RAM or while hidden, automatic dialogue is always suppressed. Recovery starts below 75%. Thresholds for warnings do not change these operating limits. A RAM warning set at 80% or above will be suppressed.
