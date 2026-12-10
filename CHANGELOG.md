# Changelog

Every release, newest first. The history is consolidated into **three big eras**; the granular
per-version notes for 0.1.0–0.19.1 are kept in
[docs/CHANGELOG-ARCHIVE.md](docs/CHANGELOG-ARCHIVE.md).

## 0.19.1 — The platform era (0.10 – 0.19)

Dozens of small releases became one app: a fast dashboard, themes, tools, and a menu bar you can shape.

- **Dashboard:** Simple view with number tiles, compact tiles, copy-as-text, a resizable window,
  Activity Rings, sparklines, and a command palette (⌘K).
- **Themes:** 23 themes, accent colour, text size, custom themes, and twinkling **Christmas lights**
  (toggleable) including the **String Lights** theme.
- **Power:** power bank mode, native charge limit, lid action with presets, hook script and helper.
- **Network:** per-app data usage, speed test, DNS presets, captive portal, ping over TCP when ICMP is
  blocked, outage log.
- **System:** battery cycle care, sensors, power/fans, clocks, Bluetooth batteries, privacy indicator.
- **Menu bar:** nine chevron styles, icon spacing, layout editor, Date / Today / Load / Privacy modules.
- **Tools:** Pomodoro, Mac toolbox, Now Playing, port check, DNS lookup, Wake-on-LAN.
- **Performance:** the two-process design kept the tray at about 21 MB with no web view at idle.
- **Docs:** a flagship README, `docs/COMPARISON.md`, `docs/SECURITY_ARCHITECTURE.md`, the 1.0 brief,
  and a `topframe status` JSON snapshot as 1.0 groundwork.

## 0.9.1 — The monitor era (0.5 – 0.9)

From a neat menu bar to a full monitor: Dimble-style layout, AI-aware keep-awake, charge limit, sensors.

- Menu bar layout editor with app icons and drag/drop, middle-click reveal, and a find-a-menu-bar-app list.
- Keep-awake triggers for apps, the power adapter, CPU, downloads, calls, audio and a weekly schedule;
  stays awake while an AI coding agent works and sleeps when it finishes.
- Charge limit, first through the SMC and then through macOS's own limit.
- Sensors like Stats: fans, power draw, voltages, currents, and CPU/GPU clocks.
- Lid action grew: cut power, Lid Page, preview, lid test and a diagnostic report; one password, then
  it arms itself at launch.
- PingBar parity: a TCP fallback for VPNs that block ICMP, a Wi-Fi card, and data usage totals.
- Fixed: the Wi-Fi memory leak (82 leaked objects in 24 s, then none), the dashboard freeze, settings
  saves being dropped, and the macOS 27 hide ordering.

## 0.4.0 — The one-app era (0.1 – 0.4)

The start: one menu bar app that replaced Dimble, PingBar and Stats.

- Merged the three ideas: hide menu bar icons, monitor CPU/GPU/memory/disk/network/battery/sensors,
  and ping/DNS with captive-portal detection.
- Menu bar widgets, a native-feeling dashboard, Settings, and a first-run welcome.
- Liquid Glass look with an optional see-through material; keep awake with timers, triggers and a
  menu bar cup.
- Lid action with a one-password root helper, presets and an activity log.
- A styled universal DMG built and published by the release workflow.