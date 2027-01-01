# Sentinel 0.4.0 user guide and migration

## First launch

Appearance → Awakening controls the ignition, formation and sweep (default 2.5 seconds, range 500–5000 ms), intensity, preview and optional tray-exit dissolve (100–500 ms). Leave the emblem visible with animation enabled to preview changes. Silent, hidden and static modes skip animation. A normal Windows shutdown or external close bypasses the tray-exit effect.

Essential power notifications, hotkeys and the automation runner start without waiting for animation. The existing message loop stages the network/media worker, dialogue, sensors, calendar and session tracker. Automatic update work waits for the intro to settle. Settings open on demand. Startup, preview, live reaction, particles, dialogue and exit have separate timing state. The existing desktop and capped fullscreen schedules stay at 24 and 12 FPS respectively.

Dialogue → Startup greeting uses the time of day, available low battery reading and personality. A custom personality greeting takes precedence over ordinary built-in text. When enabled, a due occasion replaces the ordinary greeting. Dialogue → Event dialogue lets you switch off any category or set a cooldown independently. App visibility, profile, protection, monitoring and dialogue preferences still apply. Appearance → Event reactions configures color, duration, strength, cooldown and preview. Automatic reactions follow displayed messages.

## Monitoring → Session awareness

Enter values directly and press Enter to save or Escape to cancel. Activity monitoring and session classification must be enabled. See Diagnostics for the current classification. The interval settings accept 1–1440 minutes.

| Event | Default condition |
|---|---|
| game / long_game | 5 / 60 active minutes in a recognized game |
| game_end | Confirmed departure after a qualifying session |
| game_media | Extended game followed by supported media and interaction |
| full_media / window_media | 15 / 20 minutes of matching foreground playback, then interaction |
| typing | 30 minutes of keyboard activity in recognized work apps |
| away / returning | 30 minutes without input / meaningful activity after 30 minutes |

Additional games accepts comma-separated executable names such as game.exe, adventure.exe. Both windowed and fullscreen games qualify. Recent input counts toward gameplay for up to 15 seconds. A brief app switch pauses accumulation. The default transition confirmation is 45 seconds (5–300). Keyboard bursts count toward productivity for six seconds. Controller-only games, remote sessions, long held keys and unfamiliar apps may be missed.

Media requires a playing Windows media session with a recognizable source matching a supported foreground browser or player. The fullscreen state describes the foreground window. Windows may report audio, a different tab or no session. Sentinel cannot inspect the tab or infer the stream type. Playback changes arrive at the existing media sample interval. A stopped session clears its pending trigger. A button, wheel or sufficient relative movement (default 55 raw units within a heartbeat) can reveal the message. Enable the keyboard option to allow keys during playback.

Sentinel checks the foreground executable when the window changes. It uses Windows last-input age and temporary Raw Input subscriptions for keyboard notification counts and relative mouse motion while needed. No typed text, key identities, cursor positions, window titles or input histories are saved. Turn off Classify activity to stop this feature. The independent idle dialogue schedule remains available.

## Celebrations

Enable Local calendar, select an occasion and switch it on. Enter dates as MM-DD for annual dates or YYYY-MM-DD for one occurrence. Birthday accepts month and day only. Add an optional name and use {name} in custom text. Leave an override blank to restore a built-in date. A dated override replaces the built-in date in that year. Add up to 32 personal occasions and anniversaries. Switch off fullscreen celebrations or effects separately. Pick Off, a built-in effect or an imported pack and use Preview effect to test the visual without consuming a greeting.

- Once per date remembers a displayed greeting in companion.json. Sentinel checks on startup and local date change.
- Each startup allows a greeting on each launch that day.
- With dialogue also applies the celebration effect to eligible messages throughout the day.

Birthday wins same-day overlaps, followed by personal dates in list order, then the first matching built-in. A celebration replaces ordinary seasonal particles. Only one particle layer is shown at a time. The date uses the computer's local civil calendar.

Western Easter is calculated. [Offline dates](../assets/movable.json) for 2025–2035 use lunardate 0.3.1 for Lunar New Year, holidays 0.111 India (Delhi) for Holi and Diwali, and hijridate 2.7.0 Umm al-Qura projections for the two Eids. These tools were used to prepare data only. Regional traditions, lunar observations and evening starts vary. Set local overrides where appropriate. Outside the bundled years, those five occasions require manual dates.

## Local particle packs

Copy [the example folder](../examples/fireflies) or a ZIP with its two files directly at the archive root into %LOCALAPPDATA%\Sentinel\Import. Select Appearance → Import folders or ZIP. Under Custom particle packs, choose the pack and toggle associations in the event, season or occasion menus. Click a parameter group to enter its comma-separated values. Preview particles uses the selected sprite without raising a real event.

Use a unique lowercase ASCII identifier (letters, digits and hyphens, 1–40 characters, avoid Windows device names and com/lpt prefixes). Up to 32 packs are retained. Duplicate IDs are skipped. Archives are limited to 16 MiB. Paths, scripts, extra files, unknown JSON properties and malformed sprites are rejected.

| File or field | Limits |
|---|---|
| particle.png | Static 8-bit RGBA with transparency, up to 128 × 128 and 256 KiB |
| effect.json | UTF-8, 16 KiB. Supply id and name. Optional author and description |
| size / count | Minimum and maximum diameter 3–32 px, 1–24 particles |
| speed / gravity / drift | 0.01–2 cycles per second, −1 to 1, −0.5 to 0.5 |
| rotation / opacity | −10 to 10 radians per second, 0.01–1 |
| emission | fall, rise or burst |
| duration / fade | 500–15000 ms, two nonnegative fade lengths totaling at most duration |
| events / seasons / occasions | Arrays of [event keys](../assets/dialogue.json), English season names or exact occasion names |

Occasion intensity and duration scale the associated particles. Direct event assignments take precedence over season assignments, with the first enabled match winning. Season assignments follow Seasonal Effects controls. The sprite is decoded on demand and released with its clip.

## Upgrading from 0.3.5

Keep %LOCALAPPDATA%\Sentinel. The installer and portable executable use the same data. Back up that directory before downgrading. Existing emblem.json event preferences and protections remain in place. The new awareness keys use existing event toggles and wait/unit fields. Missing companion.json sections sessions, awake, calendar and effects receive defaults. New reaction keys are merged without replacing customized entries. Session awareness and startup visuals are enabled initially. Celebrations are opt-in and no birthday is assumed. Imported effect metadata and edits live in companion.json and validated sprites under effects. Session counters and active animation times are temporary.
