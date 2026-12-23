# Companion controls in 0.3.3

Open Sentinel from the tray. Scroll with the wheel. Select a text field, type, then press Enter to save or Esc to cancel. The new pages use the existing native settings window.

## History and reactions

History starts in memory with a 500-entry, 14-day limit. Adjust between 50 and 5,000 entries and 1–365 days. Search the message text and select a category. Saving locally batches entries for roughly five seconds. Disabling persistence removes history.json. Clear removes the live list too. Export writes history-export.json. Exports remain until you remove them.

Files live under `%LOCALAPPDATA%\Sentinel`. Dialogue and reminders can include names, Wi-Fi information and other personal text. Keep sensitive information out of message templates and arguments. History records action types, rule numbers and results without command arguments or command output. Event log in Diagnostics is separate.

Appearance → Event reactions controls each pulse independently. Choose six hexadecimal RGB digits, intensity and duration. Manual is the action pulse. Pulses have their own start times in Active and legacy Balanced. Static, Eco, Silent, hidden, fullscreen and selected RAM restrictions suppress them. Diagnostic simulations never execute automation.

## Personality packs

Choose Custom personalities in the Dialogue header. Create a pack, set a unique name, optionally add a heading and startup greeting, then choose an event. Separate up to 24 responses with |. Use the minus control below zero to inherit the global repeat setting. Unspecified events use the built-in voice. Use personality activates the pack. Selecting a built-in personality leaves it. The greeting requires normal active animation and dialogue on startup.

Export writes personality.json. For import place a folder containing just personality.json or a flat .zip directly in the Import directory. Choose Import on Appearance or Dialogue. The same ZIP layout works with the files in the [skin guide](skins.md). Use one package per archive, no directory entries. Stored and deflated files are supported. Archive limit 16 MiB, JSON 128 KiB, PNG 4 MiB each. Use ordinary local files. Duplicate names and unknown personality fields are rejected. Import never installs automation rules.

Example personality.json

```json
{
  "name": "Flight desk",
  "author": "Local",
  "description": "Short status reports",
  "heading": "Dispatch",
  "greeting": "Ready at {time}.",
  "lines": {
    "plug": ["Power restored.", "Charging at {battery}%."],
    "wifi_on": ["Joined {network}."],
    "gpu_hot": ["GPU at {temperature} °C."]
  },
  "cooldown": {"plug": 20},
  "disabled": ["night"]
}
```

Use event keys shown in the editor. A missing reading can show Unavailable. Keep each field under 256 UTF-8 bytes and messages short enough to fit the selected bubble. Preview uses a sample response. Activate the pack to see substitutions and its heading.

## Reminders

Add a reminder, set name, message and local date using YYYY-MM-DD HH:MM, then enable. An empty weekday field and zero interval mean once. Use 1234567 for daily, 135 for Monday, Wednesday and Friday, or a positive interval in minutes. Setting a nonzero interval replaces the weekday selection. Check the first date after editing weekdays. A past due date fires on enable. The next time appears in the list. Open Reminders to dismiss or snooze the latest delivered reminder for five minutes.

The scheduler coalesces missed occurrences and presents at most one bubble from a due batch. Silent, hidden and optional reminder protection suppress delivery. Fullscreen requires explicit permission. Suppressed occurrences advance without replay. A reminder trigger can run automation even when its bubble is suppressed. Sentinel must be running for timely delivery. It does not wake Windows. Local time uses the first occurrence of an ambiguous time and skips nonexistent repeating wall times.

## Automation

Both the tray master and individual rule switches must be on for automatic actions. Select a rule to edit it. Choose Trigger to edit conditions, Actions for targets and results, or Shortcuts for rule and global bindings and command permission. Click a binding and type a combination like Ctrl+Alt+9 or Shift+F5. Use Ctrl, Alt, Shift or Win with letters, digits or F1–F11. Function keys also work alone. Enter saves, Esc cancels and None clears. Old Ctrl+Shift bindings still work. Status summary reports the current state. Registration conflicts appear on the page. Emergency disable cancels pending actions. It cannot reverse completed effects or close already launched apps. Test selected requires confirmation and runs real actions immediately even when rules are disabled. Test with Show first.

- The two power templates are disabled initially. AC loss requests Duplicate and restoration requests Second screen only after three continuous seconds. Confirm visibility with Win+P before enabling either. Unknown AC state or a reversal cancels the wait. An initial reading establishes state without firing. Silent uses AC notifications and verification when opted in. No subscription guarantees that a particular firmware reports a short transition.
- Select a trigger, optional condition checked at execution, stability window, added delay and cooldown in seconds. Thresholds fire on a crossing, below or equal for battery and above or equal for other readings. Stability is limited by sensor cadence and observed inverse events. For discrete events without a matching inverse, stability adds waiting time. A long pause, sleep or clock change cancels pending actions. Disabled or unavailable sensors stay suspended.
- Actions run in list order. Profile and projection use selectable targets. Enter a skin ID such as azure or frost-glass, an exact personality name or a short Say message. Simultaneous Say actions share a single bubble. Successful projection, profile or process actions briefly guard against fullscreen feedback. A failed display change is recorded without retries. Windows may reject a configuration if the external monitor has lost power. Recovery is best effort.
- Launch takes an absolute local .exe path. Command also accepts raw Windows arguments and requires explicit permission. No shell is added. Run only trusted applications. Arguments are plain text in companion.json. Never include secrets. Sentinel limits the immediate command process to 30 seconds and rejects another command for the same rule while running. Programs launched with Launch and independent descendants can outlive Sentinel. No elevation is requested.

Back up the entire Sentinel user folder before changing machines. Preferences stay in emblem.json. Rules, reminders, personalities, pulse preferences and history options live in companion.json. Pending rule deadlines are transient. Reset preferences leaves companion data intact.

## Status feedback

Settings → Automation feedback controls temporary notifications, display time (1–15 seconds), fullscreen permission and the optional emblem indicator. These confirmations bypass personality settings. History records actions and failures even when notices are off. Hidden mode hides feedback too. The tray tooltip and Overview summarize automation. Individual rule states appear on Automation. Master On and an enabled rule are both required for automatic execution.

Green means armed, gray disabled, amber suspended or waiting for stability, blue executing and red failed. A waiting rule can be cancelled by disabling its switch. Executing tracks supervised commands. A launch confirmation only means Windows started the command. Check History for completion and the exit code. Zero normally means success. A burst can show up to three recent results in one notice. Review History for the full sequence.

The two primary profiles are Active (formerly Full Awareness) and Silent. Existing Balanced and Eco files retain their original behavior. New profile actions use the two primary modes.
