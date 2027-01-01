# Sentinel identity and seasonal effects

Sentinel is an independent companion and automation utility. Its silver S with a crimson tip identifies the application. The ROG graphic remains selectable desktop artwork. Changing skins does not alter the tray, settings, shortcuts, installer or uninstaller icons. The emblem still stays out of the taskbar.

## Try an effect

1. Make the emblem visible and choose Active with animation on. Open Appearance → Seasonal Effects, just below the preview.
2. Choose Automatic and your hemisphere, or select a season directly. In the Northern hemisphere December through February means winter, March through May spring, June through August summer and September through November autumn. Southern seasons shift by six months. Automatic selection reads local time when the effect starts.
3. Adjust intensity to choose 8–24 particles. The default is 16 for five seconds. Duration ranges from 1 to 15 seconds. Preview effect works even with automatic triggers off.
4. Turn on Enable seasonal effects and scroll to the event switches. Each enabled event can trigger a burst when its dialogue appears. Low battery can trigger directly. CPU, GPU, RAM and temperature effects start only when their dialogue is shown. Diagnostics simulations use the simulated event key. Test includes greetings and custom speech. Automation status notices remain separate.
5. Choose Finish current to ignore overlapping events (default) or Restart to replace the current effect. Preview always starts fresh, as does changing season during a preview. It temporarily takes visual priority over live particles and never runs automation. The five-second default fades in over 0.5 s and out over the final second. Both phases scale with duration. Static, hidden, Silent and legacy Eco prevent animation. Suppressed events do not queue.

## Performance → Automatic Protection

RAM protection starts off, including after upgrades. Enable it to reveal thresholds. At 80% by default the selected limits apply until usage falls below 75%. Set recovery lower than activation. Choose frame rate, dialogue except RAM alerts, seasonal effects, reaction pulses, optional monitoring, reminder bubbles and updates separately. Check the current mode on Performance. Automation and your selected profile stay intact.

Fullscreen click-through, restoration of the previous interaction state and the 12 fps cap start enabled. Disabling restoration keeps click-through on after leaving a game. Ordinary speech, seasonal effects and regular optional sampling are allowed by default. Existing explicit dialogue choices carry over. Update checks still wait for desktop use.

Winter mixes six-point snow with sparkles. Spring rotates pink petals. Summer sends gold light upward. Autumn drops orange and amber leaves. Effects stay inside the existing padded overlay. Tightly cropped custom artwork leaves less space around the edges. Transparent margins give best results.

## Developer notes

The editable source is assets/Sentinel.svg. Run python tools/icon.py from the repository root on Linux with Pillow, cairo and librsvg to regenerate assets/Sentinel.ico. Regeneration is optional. The checked-in seven-image ICO uses 32-bit DIBs with alpha and AND masks. The x64 GNU build requires MinGW windres. The MSVC build uses Windows SDK rc.exe. NSIS embeds the same file. These tools are not installed with Sentinel.

The season module separates the style (two cached alpha tiles, palette and motion parameters) from particle state and compositing. See [local effect packs and celebrations](awakening.md) to associate a validated sprite with a season, event or date. One temporary burst borrows the emblem timer and restores touched BGRA pixels in reverse order after presentation. No new service, network request, graphics library, worker or timer is required.

## Preview and controls

![Four sample frames from the Rust particle renderer at 220 px](seasonal-preview.png)

[Appearance controls under Wine](ui/seasonal-wine.png) · [Benchmark results](performance.md)
