# 0.3.3 verification

- Upgrade from 0.3.2. Confirm RAM protection starts off. Check reminders, AC actions, custom commands and skins. Restart after saving custom thresholds and verify recovery below the lower limit.
- Test both initial interaction states across two borderless games and desktop. Toggle each fullscreen restriction individually and verify the saved preference.
- Restart Preview during fade-in, steady motion, fade-out and after completion. Change seasons mid-preview, trigger dialogue and check the breathing phase. Compare both retrigger policies, Silent and static.
- Record sustained native CPU, private memory and GDI handles across 100 full previews, then close settings and check recovery.

# Windows 10 and 11 verification sheet

Record version, commit, OS build, laptop model, CPU and logical count, GPU and driver, display layout and scale, battery level, firmware profile, power plan and settings. Record actual state, event, decision, displayed text and pass, fail or unavailable for each row. Run as a standard user. Back up emblem.json with Sentinel closed. Restore preferences after testing.

Open Diagnostics. Registration confirms a Windows subscription only. SIM previews exercise the database and bubble without changing cooldowns or hardware state. Enable Event log temporarily for rapid transitions. Inspect %LOCALAPPDATA%\Sentinel\events.log for uptime milliseconds, event and decision. Disable logging when finished. Wait out cooldowns between unrelated tests.

- [ ] Start once on battery and once on AC. Check the silent initial state against the Windows battery indicator. Unplug, wait ten seconds, reconnect, repeat during unrelated dialogue and within 45 seconds. Expect one unplug and one plug per stable cycle. Record notification versus poll promptly. Check a brief cable bounce and an always-powered desktop. Check that disabling each event, Monitoring or Dialogue prevents speech.
- [ ] On battery, raise the low threshold above current charge if safe. Verify a falling crossing, recovery and AC cancellation. Compare percentages. Never deep-discharge to test.
- [ ] Toggle Wi-Fi, roam between two networks and test a connected network without internet. Check Ethernet separately. Verify separate Wi-Fi and internet decisions.
- [ ] Insert and safely remove a USB peripheral. Check for composite device duplicates and cooldowns.
- [ ] Switch Windows power plan, energy saver and power mode individually. Compare against Windows Settings. Change Armoury Crate separately. Never infer a vendor profile from a Windows change.
- [ ] Play and pause in a Windows media-session player, allowing two minutes between repeats. Leave input idle past the chosen delay and resume. Check morning/night at local 07 and 23.
- [ ] Sleep and wake on both power sources. Verify resume, no delayed sleep message, resumed sampling and click-through. A pre-suspend bubble may be invisible.
- [ ] Compare CPU, RAM and busiest GPU engine to Task Manager across several intervals. Check temperatures against a trusted existing readout on the same adapter. Record unavailable providers. Avoid deliberate overheating.
- [ ] Check desktop, animated wallpaper, maximized browser, borderless game and alt-tab on each monitor. Check animated, static and hidden fullscreen settings, mouse access and restoration. Trigger changes during play and confirm no replay. Repeat with warnings enabled. Observe normal recovery after RAM falls below 75%.
- [ ] Check existing preferences after upgrade and restart. Reopen settings repeatedly and observe GDI Objects and Handles in Task Manager for sustained growth.

## Native benchmark

From the project root with exactly one Sentinel.exe running, use Windows PowerShell.

```powershell
.\tools\Measure-Sentinel.ps1 -Scenario Desktop
.\tools\Measure-Sentinel.ps1 -Scenario Dialogue -DurationSeconds 8 -IntervalSeconds 1
.\tools\Measure-Sentinel.ps1 -Scenario Borderless
.\tools\Measure-Sentinel.ps1 -Scenario Static
.\tools\Measure-Sentinel.ps1 -Scenario Hidden
```

Each label describes a manually prepared scenario. The script waits five seconds for switching focus and measures for 120 seconds by default. Set a 12-second hold and trigger Test dialogue near the end of the countdown for the short test. Close settings. For Borderless keep the game foreground throughout. For Static turn off Animation on the desktop. For Hidden restore animation and hide via tray. Use the same game scene with Sentinel running and exited to compare frame-time percentiles separately. Repeat at least three times. Preserve CSV files and report run-to-run variation. The script normalizes process CPU seconds by elapsed time and total logical processors. Working set includes shared resident pages. Other processes, compositor cost and GPU time are excluded.

## 0.2.2 additions

- [ ] Repeat the benchmark using Full, Balanced, Eco, Silent, Settings, Borderless and Hidden labels. Select each manually. Test all profiles with panel closed and open. Log GPU engines and frame times independently.
- [ ] Compare process tree, thread count, loaded modules, GDI objects, service starts and outbound requests in Process Explorer, Resource Monitor or Windows Performance Recorder. Repeat with a check, cancellation, normal close and approved installation. Confirm no Sentinel worker or PowerShell helper survives completion.
- [ ] Switch via tray, sidebar and Ctrl+Alt shortcut. Check conflicts, mixed DPI resizing, scroll, restart, preferences and Silent restrictions. Verify independent charger and network directions, warning priority, duplicate filtering and expiry.
- [ ] On a disposable Windows account run setup twice with Sentinel active, check graceful close and sign-in, uninstall with both retention choices and test both update paths. Exercise no credential, expired token, missing asset, corrupt hash, interrupted transfer, full disk, declined setup, previous-file restoration and mode transitions during requests.

## 0.3.0 additions

- [ ] Open all eight pages at 100, 125, 150 and 200 percent. Drag continuously between mixed-DPI monitors and resize to 710 × 516. Confirm reflow, scroll, movement and saved geometry on restart.
- [ ] Compare Crimson with 0.2.2. Switch all four emblems and dialogue styles, then change personality. Check readability, animation, Silent behavior, click-through, foreground protection and recovery.
- [ ] Import both sample folders. Try duplicate imports, malformed PNGs, oversized input and extra files. Remove a custom skin and confirm built-ins remain. Check fallback after deleting a selected package with Sentinel closed.
- [ ] Repeat opening and closing the gallery. Compare GDI handle counts and working set after closing. Verify idle CPU and GPU on physical hardware. Verify anonymous stable update discovery.

## 0.3.1 physical verification pending

- [ ] Back up the entire local folder. Check anonymous release discovery, cancel a download, test interruption and recovery in disposable installed and portable copies. Verify retained files and no helper left after completion.
- [ ] Inspect all eleven pages at 100–200% DPI. Create, preview, export and reimport a personality. Reject duplicates and unsafe archives. Check retention, clear and restart with persistence off.
- [ ] Exercise once, daily, weekdays, interval, missed wake, DST and manual clock edits. Snooze and dismiss. Check fullscreen opt-in and Silent suppression.
- [ ] With a safe internal display and Win+P available, manually test each supported topology. Test unavailable external output, attached but unpowered display, and redundant requests. Record actual topology after failure.
- [ ] First use harmless Show actions. Enable both AC templates and master. Unplug for two seconds and reverse. Confirm cancellation. Then hold each state beyond three seconds and check one action per stable transition. Repeat in Silent with Monitoring off. Disable master and each individual switch during waits. Re-enable and check for replay.
- [ ] Confirm unavailable sensor suspension, hotkey conflicts and emergency stop. Test benign launches, disabled command rejection, timeout, overlap prevention and clean exit. Inspect history for argument leakage.
- [ ] Compare desktop, idle rules, pending action, reminder, pulse, open settings and Silent with AC rules using the process sampler and native GPU counters.

## 0.3.2 refinement checks

- [ ] Upgrade an installation with legacy profiles, custom packs, a reminder and an AC rule. Check Active and Silent, old profile actions, fullscreen and RAM protection.
- [ ] Try the four editors at minimum and default window sizes at 100%, 125%, 150% and 200% scaling. Confirm Enter commits and Esc cancels.
- [ ] Assign a summary key, duplicate it, check the conflict and clear one binding. Check legacy Ctrl+Shift bindings after restart.
- [ ] Toggle master and rule from the tray, settings and registered shortcuts. Verify tooltip, indicator, waiting state and cancellation history. Check disabled notices and fullscreen behavior separately.
- [ ] Run benign commands with exit 0 and exit 1. Check status and redaction. Repeatedly dismiss notices and check handles. Verify no idle animation in Silent.
- [ ] Check the public upgrade from 0.3.1, including download and relaunch. Repeat physical AC tests in Silent.

## 0.3.4

- In Active, run Preview twice per cadence, including while a borderless app holds focus. Restart in each fade and mid-motion. Confirm no blank one-second lead-in and no breathing reset. Check Silent and both protection policies.
- Open each menu repeatedly. Try Escape, outside clicks on the desktop and another app, Alt+Tab, opening the other menu, and selecting a command. Test tray access with the emblem hidden and with click-through on. Verify input returns to the chosen app.
- Try each Monitoring alert with Hold and Recovery on and off. Let the cooldown expire while usage stays high. Verify only genuine recovery rearms and no muted warning produces particles. Restart to check persistence and compare automation history.
