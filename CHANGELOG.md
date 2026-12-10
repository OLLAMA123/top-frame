# Changelog

Every release, newest first. The history is consolidated into **two major releases** plus a
pre-1.0 prehistory; the granular per-version notes for 0.1.0–0.20.0 are in
[docs/CHANGELOG-ARCHIVE.md](docs/CHANGELOG-ARCHIVE.md).

## 2.0.0

**The platform (0.18 – 0.20)**

Top Frame became a platform: folders, plugins, modes and a local MCP bridge, plus a full docs and
trust overhaul.

- **Release numbering:** 2.0 is the 0.18–0.20 line. A premature 1.0.0 was rolled back into 0.20 and is
  folded in here.
- **Menu bar folders:** named folders with native menus, templates or threshold markers, and saved
  layouts, applied manually or when an external display connects.
- **Plugins and themes:** local xbar-style packages or the checksum-verified gallery; scripts start
  disabled, run in a restricted process group, and expose run health; ten new built-in themes.
- **Modes:** Gaming, Work, Meeting, Battery Saver and Cooldown, with optional automatic switching and
  an undo window; power bank and an armed lid action take precedence.
- **Local history and MCP:** an opt-in 24-hour DVR, incident export, battery and disk history, agent
  resource tracking, and a local MCP bridge with five read tools by default; writes need a token and
  approval on the Mac.
- **Network and processes:** compare monitoring targets, inspect active connections, benchmark DNS,
  check certificate expiry on HTTPS targets, and manage the priority and signals of eligible
  processes; metered Wi-Fi rules, per-app quotas and Bluetooth battery alerts.
- **Dashboard:** keyboard navigation, sortable cards and tiles, settings diffs and section reset,
  configurable alerts, reduced motion, and timestamped chart scrubbing.
- **Docs and trust:** a flagship README, `docs/COMPARISON.md`, `docs/SECURITY_ARCHITECTURE.md`, the
  1.0 brief and bug backlog, a `topframe status` JSON snapshot, and an update check that survives
  GitHub's rate limit.

## 1.0.0

**The monitor, refined (0.14 – 0.17)**

The app grew up: rings, a command palette, a resizable dashboard, power bank, and themes.

- Activity Rings with a one-word verdict, a command palette (⌘K), and a resizable dashboard with
  spring motion and Apple's system colours.
- Power bank mode, and the native macOS charge limit.
- 18 themes, then four Christmas themes and the String Lights theme with twinkling, toggleable
  Christmas lights.
- Pomodoro, Mac toolbox, Now Playing, network tools, and new alerts.

## Before 1.0

**0.1 – 0.13**

The prehistory: one menu bar app that replaced Dimble, PingBar and Stats, then turned into a monitor.

- Merged icon hiding, system stats and ping/DNS into one app; menu bar widgets and a dashboard.
- Keep awake, lid action with a one-password helper, and liquid-glass looks.
- Layout editor, AI-agent keep-awake, charge limit, sensors, and a long performance pass.
- Activity data, themes and icons; the dashboard opened about 6x faster and memory fell.

Per-version notes: [docs/CHANGELOG-ARCHIVE.md](docs/CHANGELOG-ARCHIVE.md).