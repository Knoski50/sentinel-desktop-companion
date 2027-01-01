# Customizing Sentinel dialogue

![The default test message](dialogue.png)

Open Settings → Dialogue. Enable Typewriter to reveal one character at a time. The default timing is 180 ms in, 25 ms per character, a four-second hold after the last character and 250 ms out. Each event direction inherits 15 seconds unless you have a saved preference or custom pack setting. Test dialogue bypasses the automatic cooldown but stays hidden while the emblem is hidden or the foreground app is fullscreen. You can also launch a fresh instance with `Sentinel.exe --test-dialogue`.

The bubble uses a separate click-through, nonactivating layered window. Its position is relative to the center of the emblem. It changes sides near work-area edges. The selected font and drawing surface live only for the message. No animation timer remains for the bubble after dismissal.

See [session dialogue and startup greetings](awakening.md) for the 0.4.0 categories.

## Event cooldowns

![Dialogue settings under Wine](ui/dialogue-335-wine.png)

Scroll to Event dialogue. Use the switch beside an event to control speech. Click the number to pick a preset or restore inheritance. Use the adjacent unit menu to apply the displayed number in seconds, minutes or hours, and − or + to fine-tune. Durations are capped at 24 hours. For example, choose 2 and Hours for Wi-Fi connected, then 0 for Wi-Fi disconnected. Zero removes the time restriction. A bubble already on screen is never duplicated.

An explicit event setting takes precedence over a custom personality cooldown. Otherwise the old Repeat cooldown value supplies the initial default for each independent clock. There is no shared wait. Metric latches and sensor debouncing still apply. Recovery speech also requires the matching metric dialogue and recovery switch. Manual previews do not advance automatic selection or cooldowns. Seasonal bursts for dialogue begin only when text appears.

## Idle conversation

In Active, the default desktop interval is 15 minutes and the fullscreen interval is 45 minutes. Both accept 1 to 1440 minutes. Turn on Vary idle interval for a random adjustment of up to 10% in either direction. Disable Fullscreen idle to silence only idle conversation during games. The broader fullscreen dialogue policy, monitoring, activity, idle and dialogue switches still apply. Silent, hidden and applicable RAM restrictions take priority. Switching fullscreen state resets the deadline. Busy or suppressed intervals are skipped. The inactivity threshold in Monitoring continues to drive automation independently.

The three assets/idle-*.txt files add 52 lines per personality. Local-time tags @M, @A, @E and @N cover 05–11, 12–16, 17–21 and 22–04 respectively. Untagged lines are always eligible. Standby lines remain available and inactivity-specific remarks require an inactivity reading. Selection draws without replacement from the eligible pool. A custom personality can supply its own idle array. Selection history is in memory for the current run. The existing activity check schedules no additional timers.

## Editing the database

Edit assets/dialogue.json in the source tree and rebuild. The file is compiled into the executable so the distributed app remains standalone. Preserve all 35 keys. Each array has nine distinct strings in this order.

| Array positions | Style |
| --- | --- |
| 1–3 | Gamer |
| 4–6 | Sarcastic |
| 7–9 | Professional |

Use short plain-text lines. The literal token `{value}` inserts the current profile name for wifi_on and wifi_change, the Windows mode or friendly plan name for mode and plan, and a formatted reading with units for cpu, gpu, ram, cpu_hot, gpu_hot and low. Keep room for 32 extra characters. Very long words may be clipped. Network names are local and are never written to the settings file.

To change the three manual preview messages, edit src/desktop.rs. To add a new event, implement its source in src/desktop/monitor.rs and supply its array. Event switches are built from the database keys. Run `cargo test --release --locked` after editing.

## Event behavior

The manager compares changes against a silent baseline. Network changes settle for 1.5 seconds. AC notifications copy the DWORD while Windows owns the buffer. Source 0 denotes AC and 1 denotes battery. UPS and unknown values are ignored. A 350 ms debounce merges bouncing edges. Stale polling is ignored for two seconds. GetSystemPowerStatus samples every five seconds while active and uses the opposite encoding. The highest priority eligible message displays first.

Up to five pending entries expire after 30 seconds. Newer changes replace queued changes in the same family. Warnings can interrupt idle or ambient speech. Heat and low battery rank first, then charger, RAM, Wi-Fi and wake, then routine speech. The cooldown starts on the first successfully rendered visible text. Opposite directions and unrelated keys have independent clocks. Profile changes and protection boundaries clear pending speech. Changes suppressed by policy are discarded. Source-specific timing still applies, including inactivity intervals and sustained resource thresholds. Idle speech never waits in the queue.

Fullscreen dialogue defaults on. Existing explicit choices persist. To hear only important warnings during games, suppress ordinary dialogue in Performance and enable Fullscreen warnings in Dialogue. Hidden and Silent mute automatic speech. Optional RAM speech protection allows high RAM alerts through. Normal monitor and cooldown rules still apply.

## Metric alerts

Open Monitoring and scroll to CPU and memory or GPU and temperatures. Turn on the monitor and the Dialogue switch for each metric you want to hear. This switch mirrors the event setting on Dialogue. High is inclusive. Rearm gap is measured in percentage points or degrees Celsius. The section header shows the calculated recovery level.

| Metric | High | Gap | Rearm at or below |
|---|---:|---:|---:|
| RAM | 80% | 30 | 50% |
| CPU | 90% | 40 | 50% |
| GPU | 95% | 30 | 65% |
| CPU temperature | 90 °C | 12 °C | 78 °C |
| GPU temperature | 85 °C | 10 °C | 75 °C |

Existing saved thresholds take precedence. The gap is limited to 1 through the high threshold. Hold (0–300 seconds) defaults to immediate qualification on the first high sample. A lower or missing sample breaks an unfinished hold. A missing sample cannot rearm an alert. Each metric latches independently after qualification, even if delivery is suppressed. A new high alert needs both recovery and a new crossing. For example, RAM readings of 80, 82, 79 and 83 produce one alert. A reading of 50 rearms it.

Cooldown (0–86400 seconds) starts on display. Monitoring and Dialogue edit the same metric cooldown. Each recovery direction has its own setting in Dialogue. A cooldown expiring never releases the latch. Recovery messages are off by default and require an earlier displayed warning. These settings use the existing sample schedule. They do not change automation thresholds or RAM protection.
