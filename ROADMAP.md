# Roadmap

> These are candidates, not commitments. Last updated: 2026-12-16 (3.0.1).

## The bet

**One calm, tiny app that replaces four.** Bartender's icon hiding, iStat Menus' stats, PingBar's
network view and Amphetamine's keep-awake — in one menu bar app at about 20 MB instead of ~250 MB
across four, running entirely on your Mac, with no account and no telemetry.

The constraint is the point: one menu bar process, no web view until the dashboard opens, and every
new surface has to earn its memory.

## Principles

- Keep the idle footprint around 20–25 MB and the whole app under ~150 MB with windows open.
- Work offline; keep data on the Mac.
- No new background daemons. The single root power helper stays the only exception (for `pmset`).
- Prefer one clear switch over a page of knobs.
- Nothing needs a browser engine at idle.

## What's shipped

| Release | What landed |
| --- | --- |
| **3.0.1** | Assistive-technology polish: the command palette and the shortcut sheet now behave as real modal dialogs — focus stays inside while open, and returns to the control that opened them. |
| **3.0.0** | **The roll-up** — every build from 2.3 to 2.6 in the one version to install. No features of its own. |
| **2.3–2.6** | The VPN (a menu bar stat and a dashboard card), the five-group **Battery** account, **plugins that describe and place themselves** (blurb, Guide/Open buttons, and plugins on the dashboard), keep-quit-apps in the hide-icons editor, a tidied Settings, and the new **website built from the app's own front end**. All folded into 3.0.0. |
| **2.1–2.2** | Icon hiding that hides **only** what you pick, and brings re-shown icons back. |
| **2.0.0** | Windows and Linux (preview), plus the reliability release: the audit backlog fixed, four community PRs merged, new tiles and one-click DNS. |
| **1.0.0–1.4.0** | **The platform** (released at the time as 2.0.0–2.4.0): menu bar folders, plugins + gallery, runtime modes (Gaming / Work / Meeting / Battery Saver / Cooldown), a local MCP bridge, Simple view, Activity Rings, 33 themes, Christmas lights, power bank, charge limit, speed test, one-word app install, System history, display-triggered layout snapshots. |
| **Before 1.0** | 0.1–0.20: the one-app start (Dimble + PingBar + Stats), the layout editor, AI-agent keep-awake, sensors (incl. Bluetooth peripheral batteries), the refined dashboard, themes and the performance pass. |

## What's next

The platform is **done** — folders, plugins, modes and the local MCP bridge all ship today. What is
left is the last mile that makes a small app feel finished: **trust, accessibility, and the long view.**

### 4.0 — the last mile 🚀

- **Signed and notarized.** A Developer ID and an Apple notarization pass would retire the "Top Frame is
  damaged" dance and the `xattr` line for good. The only blocker is the $99/year Apple Developer
  account — nothing technical.
- **`SMAppService` for the power helper.** Swap the legacy launch daemon for the modern, macOS-managed
  registration, so the one root helper is something the system itself shows and owns.
- **Finish the accessibility pass** (3.0.1 started it). A real VoiceOver sweep, full keyboard reach,
  Reduce Motion and Increase Contrast honoured everywhere, and 200 % text that never clips.
- **Per-display hide / reveal.** Hiding that follows the display you are looking at, not just the Mac.

### On the workbench 🌱

Ideas, not committed — listed so you can see where the app is heading.

- **Battery health over time** — cycles, capacity and charge-limit as a trend over months, not just a
  snapshot of today.
- **"What happened at 14:32?"** — grow System history into a small local DVR: a rolling day of
  CPU / GPU / memory / disk / network / battery / temps you can scrub, with a one-click report for any
  moment. SQLite, ~50 MB cap.
- **Layout presets** — build on the display-triggered snapshots with one-click **desk / travel /
  presentation** profiles.

## Not planned

Fan control (root SMC writes) · accounts, cloud, telemetry, subscriptions · a remote dashboard or cloud
relay · desktop widgets or an iOS app · kernel extensions or extra daemons · App Store builds (private
API).

## Where the bugs live

- **Open, reproducible issues** — the GitHub [issue tracker](https://github.com/top-frame/top-frame/issues).
- **The 0.19.0 audit backlog** — [docs/KNOWN-BUGS.md](docs/KNOWN-BUGS.md), the 31 issues audited before
  1.0, kept as a record of what it cost to make the app reliable.

## Maintenance

- Confirm the reveal regression on macOS 27, then close it with a note.
- Add a headless Playwright smoke test for the mock Settings pages to CI.
- Measure memory after each release; keep zero WebKit processes while the dashboard is closed.
- Keep the tag/version check and the SHA256SUMS verification in the release workflow.
- Keep `Casks/top-frame.rb` version and SHA updated by the workflow; run `brew style` before tagging.

## The build brief

The full spec behind the shipped platform — features, acceptance criteria, phases and the quality bar —
is **[docs/1.0-BRIEF.md](docs/1.0-BRIEF.md)**, the brief the 1.0 line was built from.
