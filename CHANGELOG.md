# Sentinel 0.3.4 — Stability & Refinement

- Seasonal previews and live effects follow the overlay's monotonic 24 or 12 FPS schedule. Input and settings changes no longer insert extra particle frames. Missed frames are skipped.
- Emblem and tray menus use a temporary foreground owner and dismiss on focus loss. Emblem click-through remains unchanged.
- Monitoring now includes high thresholds, calculated rearm levels, hold times, cooldowns and optional recovery messages. RAM defaults to 80% high and 50% rearm. CPU defaults to 90% and 50%. Existing saved settings take priority.
- Muted metric alerts no longer trigger seasonal effects. Automation rules and automatic protection remain independent.

Use the installer for an installed copy or the portable ZIP for portable use. Verify downloads against SHA256SUMS.txt. See the repository performance report for Wine measurements and outstanding Windows checks.
