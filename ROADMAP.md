# Roadmap

Top Frame stays small on purpose: one menu bar process, about 20 MB of memory while idle, no web view
until the dashboard opens, and no account or telemetry.

> These are candidates, not commitments. Last updated: 2026-12-09 (0.19.0).

## Principles

- Keep the idle footprint around 20–25 MB and the whole app under ~150 MB with windows open.
- Work offline; keep data on the Mac.
- No new background daemons. The single root power helper stays the only exception (for `pmset`).
- Prefer one clear switch over a page of knobs.
- Every new surface has to earn its memory. Nothing needs a browser engine at idle.

## Shipped recently

| Release | What |
| --- | --- |
| **2.5.0** | The reliability release: the audit backlog fixed, four community PRs merged, new tiles, one-click DNS, and preview Windows and Linux builds. |
| **2.0.0** | The platform (0.18–0.20): menu bar folders, plugins + gallery, modes, a local MCP bridge, Simple view, Activity Rings, themes, Christmas lights, power bank, charge limit, speed test, and the docs/trust overhaul. |
| **1.2.0** | Themes and Christmas (0.16–0.17): 23 themes, live modules, more tools and alerts, the Christmas lights. |
| **1.1.0** | Power bank (0.15): charge a phone from a Mac in a bag, with heat and battery stops. |
| **1.0.0** | The refined dashboard (0.14): Activity Rings, command palette, resizable dashboard, native charge limit, themes. |
| **Before 1.0** | 0.1–0.13: the one-app start (Dimble + PingBar + Stats), layout editor, AI-agent keep-awake, sensors, and the performance pass. |

## 3.0 — Next: the platform, refined  🚀

The platform shipped in **2.0** (folders, plugins, modes, the MCP bridge). 3.0 is the next major:
polish, hardening, and the remaining pieces that make Top Frame a first-class surface for other people
to build on.

The full spec — features, acceptance criteria, phases and the quality bar — is the **build brief**:
**[docs/1.0-BRIEF.md](docs/1.0-BRIEF.md)** (paste-ready as a prompt for Claude/Cursor).

In one screen, the six pillars are:

1. **Menu bar folders** — drag icons into named folders (AI, Work, VPN…), shown as an icon/count/dot,
   with a shelf, hover peek, a cycle shortcut and the palette finding any item. Per-display where macOS
   allows.
2. **Plugin runtime (xbar / SwiftBar compatible)** — run existing community scripts as menu bar items or
   cards, with a manifest, a sandboxed runner (timeout, no network unless asked, cache-only writes) and
   a validated gallery.
3. **Agent bridge (MCP server)** — scoped read tools (`system_snapshot`, `thermal_state`,
   `battery_history`, `network_summary`, `agent_sessions`), opt-in write actions with confirmation and
   an audit log, and an agent session timeline. Local only.
4. **Theme & plugin gallery** — `topframe theme install <url>`, a static index in this repo, CI-validated
   submissions. No server, no telemetry.
5. **App-wide overhaul** — a native visual refresh, simpler settings, an accessibility pass
   (VoiceOver, focus, Reduce Motion, Increase Contrast, 200 % text) and honest onboarding.
6. **Reliability** — clear the bug backlog in **[docs/KNOWN-BUGS.md](docs/KNOWN-BUGS.md)**.

> 1.0 is not: accounts, cloud sync, telemetry, subscriptions, an iOS/App Store build, a remote
> dashboard, kernel extensions or extra launch daemons. It stays one menu bar process plus one optional
> `pmset` helper.

## Big ideas (after 1.0)

Short list; not assigned to a version.

- **Modes** — one switch each for Gaming, Work, Meeting, Battery saver; apply on entry, restore on exit.
  Design: [`docs/MODES.md`](docs/MODES.md).
- **Local system DVR** — a rolling 24 h record of CPU/GPU/memory/disk/network/battery/temps, sparklines,
  and a one-click "what happened at 14:32?" report. SQLite, ~50 MB cap.
- **Battery health over time** — cycles/health/charge-limit over months.
- **Menu bar layout snapshots** — desk / travel / presentation.
- **Bluetooth device batteries** — AirPods and other Apple HID peripherals.

## Beyond 1.0

- Developer ID signing and notarization (removes the "Open Anyway" step).
- `SMAppService` for the root helper.
- A full accessibility audit; per-display hide/reveal refinement.

## Not planned

Fan control (root SMC writes) · accounts, cloud, telemetry, subscriptions · a remote dashboard or cloud
relay · desktop widgets or an iOS app · kernel extensions or extra daemons · App Store builds (private
API).

## Known bugs

Open, reproducible issues to fix in 1.0 — **[docs/KNOWN-BUGS.md](docs/KNOWN-BUGS.md)**.

## Maintenance

- Close #30 once the reveal fix is confirmed on macOS 27; add a regression note.
- Add a headless Playwright smoke test for the mock Settings pages to CI.
- Measure memory after each release; keep zero WebKit processes while the dashboard is closed.
- Keep the tag/version check and SHA256SUMS verification in the release workflow.
- Keep `Casks/top-frame.rb` version and SHA updated by the workflow; run `brew style` before tagging.