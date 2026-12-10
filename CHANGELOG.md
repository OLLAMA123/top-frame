# Changelog

Every release, newest first. The history is consolidated into **three big eras**; the granular
per-version notes for 0.1.0–0.20.0 are kept in
[docs/CHANGELOG-ARCHIVE.md](docs/CHANGELOG-ARCHIVE.md).

## 0.20.0 — The platform era (0.10 – 0.20)

The app became a platform: folders, plugins, modes and a local MCP bridge, on top of everything from
the 0.10–0.19 releases.

- **Release numbering:** 0.20.0 supersedes the premature 1.0.0 release. If you installed 1.0.0,
  replace it with this build to return to the 0.x track; your settings carry over.
- **Menu bar folders:** drag icons into named folders with native menus; show templates or threshold
  markers; save and restore layouts manually or when an external display connects.
- **Plugins and themes:** install local xbar-style packages or the checksum-verified gallery; scripts
  start disabled, run in a restricted process group, and expose run health; ten new built-in themes.
- **Modes:** Gaming, Work, Meeting, Battery Saver and Cooldown, with optional automatic switching and
  an undo window; power bank and an armed lid action take precedence.
- **Local history and MCP:** an opt-in 24-hour DVR, incident export, battery and disk history and agent
  resource tracking; a local MCP bridge with five read tools by default, writes gated by a token and
  approval on the Mac.
- **Network and processes:** compare monitoring targets, inspect active connections, benchmark DNS,
  check certificate expiry on HTTPS targets, and manage the priority and signals of eligible
  processes; metered Wi-Fi rules, per-app quotas and Bluetooth battery alerts.
- **Dashboard:** keyboard navigation, sortable cards and tiles, settings diffs and section reset,
  configurable alerts, reduced motion, and timestamped chart scrubbing.
- **From 0.10–0.19:** Simple view and Activity Rings, 23 themes plus twinkling Christmas lights, power
  bank, native charge limit, speed test, sensors, and the two-process design at about 21 MB idle.
- **Reliability:** fixed configured warning levels, timer expiry, midnight quiet hours, battery and
  charge-limit edge cases, signed SMC readings, outage caps, version ordering and display-aware
  menu-bar hit testing.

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