# Roadmap

Top Frame is deliberately small: one menu bar process, about 20 MB of memory while idle, no web
view until the dashboard opens, and no account or telemetry. The roadmap keeps that shape.

These are candidates, not commitments. Priorities can change when a release uncovers a better use
of the time. Last updated: 2026-12-09 (after 0.16.0).

## Guiding rules

- Keep the idle footprint around 20–25 MB and the whole app under ~150 MB with windows open.
- Features must work offline and keep data on the Mac.
- No new background daemons. The single root power helper stays the only exception, and only for
  `pmset`.
- Prefer one clear switch over a page of knobs.
- Every new surface has to earn its memory. A feature that needs a browser engine at idle does not
  ship.

## The next four releases

| Release | Theme | In one line |
| --- | --- | --- |
| **0.17** | Modes | One switch each for Gaming, Work, Meeting and Battery, with everything restored on exit. |
| **0.18** | Memory | A small local system DVR: history, sparklines and "what happened at 14:32?". |
| **0.19** | Automate | Shortcuts, URLs, a JSON status API and the first read-only MCP server. |
| **1.0** | Platform | Menu bar folders, a plugin runtime and an agent bridge. Top Frame becomes the place your menu bar lives. |

## Shipped in 0.16.0

- ~~**Custom global hotkeys**~~ Done: every global shortcut can be changed or switched off in
  Settings › Shortcuts.
- ~~**Homebrew cask**~~ Done: `Casks/top-frame.rb`, with a real checksum, a quarantine-clearing
  postflight step and release automation that keeps it current.
- 18 themes, Pie and PingBar menu bar styles, Pomodoro, per-shortcut editing, new alerts, and the
  power bank heat guard.

## 0.17 — Modes

The full design is in [`docs/MODES.md`](docs/MODES.md). The cut for this release:

- **Four modes** — Gaming, Work, Meeting, Battery saver — as overlays that restore every changed
  setting on exit. One active mode at a time; power bank and an armed lid action always win.
- **One trigger each** — app running, weekly schedule, call or audio, on battery — with a
  notification and an undo, never a silent switch.
- **Power bank polish** — stop when the lid opens (with a desk-charging checkbox), a time-left
  estimate, a Low Power Mode self-check, and a thermal-pressure fallback when the SMC temperature
  is unavailable.
- **Trust work** — native notifications with actions, a one-click diagnostic report, and
  export/import of settings as JSON.

## 0.18 — Memory

"Memory" as in the app's memory of what your Mac did, not RAM.

- **System DVR.** Sample CPU, GPU, memory, disk, network, battery and temperatures into a rolling
  24-hour record (7 days optional). SQLite, capped at roughly 50 MB and pruned in the background.
  It reuses the sampler tick, so there is no new daemon and no idle process.
- **Sparklines everywhere.** 60-second and 24-hour lines on the dashboard cards, plus a tiny trend
  in the menu bar for CPU, memory and temperature.
- **Battery health trend.** Cycles, health and the charge-limit state over months; mark the days
  the limit was active so the chart explains itself.
- **Incident report.** "It was slow at 14:32" becomes one click: a Markdown timeline of CPU,
  memory pressure, thermal state, top processes and network at that moment. Export only.
- **CSV and JSON export** of any range for debugging.

## 0.19 — Automate

- **Shortcuts and App Intents** for modes, power bank, keep awake, hide and charge limit.
- **`topframe://` URLs** for the safe actions. No URL can arm the lid action or change the charge
  limit without a confirmation.
- **CLI parity and `topframe status --json`** so scripts, bars and editors can consume the same
  state the app shows.
- **MCP server, read-only beta.** A local stdio server that lets Claude Code, Codex, Cursor or any
  MCP client ask honest questions: "Is the Mac thermal throttling?", "What used the battery
  between 13:00 and 14:00?", "Which agent is keeping it awake?" No network listener by default,
  no file access, tokens scoped to the tools they need.
- **Menu bar layout snapshots.** Save and restore which icons are visible for desk, travel and
  presentation, per display where macOS allows.

## 1.0 — The Menu Bar Platform

The big one. 1.0 is not "more settings"; it is the release where other people can build on Top
Frame. Everything below stays local, offline and free.

### Folders for the menu bar

Bartender's best idea, done natively and free. Drag any menu bar icon into a named folder — "AI",
"Work", "VPN", "Media" — and choose whether it shows as an icon, a count or a dot. Click to open a
shelf under the menu bar, hover to peek, and cycle folders with a shortcut. Folders, visibility and
order are saved per display and survive sleep, resolution changes and restarts.

The command palette learns the same trick: ⌘K finds and clicks any menu bar item, including ones
macOS is hiding, so you never hunt for a stray icon again.

This depends on what Accessibility and the macOS 27 menu bar API allow. If macOS blocks a piece,
the release ships the parts it can and says so.

### Plugins that already exist

A plugin runtime compatible with **xbar and SwiftBar**: any script that prints `title | dropdown`
lines becomes a menu bar item or a dashboard card. That instantly gives Top Frame thousands of
community plugins without asking anyone to rewrite them. On top of that:

- a small manifest (`plugin.json`) for refresh interval, timeout, environment and permissions;
- a sandboxed runner: no network unless the manifest asks, no writes outside its cache, a hard
  timeout and a kill switch;
- a built-in gallery with one-click install from an index in this repository that CI validates;
- native plugins in Rust for people who want more than a script (stretch goal for 1.0).

### An agent bridge, not an agent

Top Frame already knows when an AI coding agent is keeping your Mac awake. 1.0 makes that a
first-class idea:

- **MCP server (GA)** with scoped tools: `system_snapshot`, `thermal_state`, `battery_history`,
  `network_summary`, `agent_sessions`.
- **Opt-in actions** with confirmation: start or stop power bank, set a keep-awake timer, switch
  mode. Read-only by default; every write is logged and visible in the dashboard.
- **Agent session timeline**: which agent, how long, how much CPU and GPU, whether the Mac
  throttled, whether a battery floor stopped it.
- **Local only.** Loopback or a Unix socket, token auth, no cloud relay, no account.

### A theme and plugin gallery

- `topframe theme install <url>` and a gallery in Settings › Appearance.
- Community themes and plugins submitted as pull requests; CI validates JSON, manifests,
  screenshots and licences.
- The gallery is a static index in this repository — no server to run, no install telemetry.

### What 1.0 is not

No accounts, no cloud sync, no telemetry, no subscription, no iOS App Store build. The app stays
one menu bar process and one optional `pmset` helper.

## Beyond 1.0 — parking lot

- **Developer ID signing and notarization** — removes the "Open Anyway" step; needs an Apple
  Developer Program membership.
- **SMAppService helper** — install and update the root power helper through Apple's supported
  mechanism.
- **Accessibility pass** — VoiceOver labels for the dashboard and settings, visible keyboard focus,
  Reduce Motion, Increase Contrast, 200% text.
- **Per-display hide and reveal** — choose which displays hide icons and which reveal on hover.
- **Bluetooth device batteries** — AirPods and other Apple HID peripherals in the dashboard.
- **Menu bar spacing refinement** — keep the experimental "Restart menu bar" button; make the
  spacing survive sleep and display changes if macOS allows.

## Not planned

- Fan control: root SMC writes, too risky for the benefit.
- Accounts, cloud sync, telemetry, subscriptions.
- A remote dashboard or cloud relay: the menu bar should not need a server, and a safe remote is a
  bigger security surface than the benefit justifies today.
- macOS desktop widgets or an iOS app: a second UI stack for a menu bar utility.
- Kernel extensions or extra launch daemons.
- Media, Focus or camera-pill replacements that depend on private APIs.
- App Store builds: the hide feature uses a private macOS API.

## Maintenance

- Close #30 if the reveal fix is confirmed on macOS 27; add a regression note.
- Add a headless Playwright smoke test for the mock Settings pages to CI.
- Measure memory after each release; keep zero WebKit processes while the dashboard is closed.
- Keep the tag/`tauri.conf.json` version check and SHA256SUMS verification in the release workflow.
- Keep `Casks/top-frame.rb` version and SHA-256 updated by the release workflow, and run
  `brew style` on the cask before tagging.
