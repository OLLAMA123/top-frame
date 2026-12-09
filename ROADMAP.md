# Roadmap

Top Frame is deliberately small: one menu bar process, about 20 MB of memory while idle, no web
view until the dashboard opens, and no account or telemetry. The roadmap keeps that shape.

These are candidates, not commitments. Priorities can change when a release uncovers a better use
of the time. Last updated: 2026-12-08 (0.16.0).

## Guiding rules

- Keep the idle footprint around 20–25 MB and the whole app under ~150 MB with windows open.
- Features must work offline and keep data on the Mac.
- No new background daemons. The single root power helper stays the only exception, and only for
  `pmset`.
- Prefer one clear switch over a page of knobs.

## Shipped in 0.16.0

- ~~**Custom global hotkeys**~~ Done: every global shortcut can be changed or switched off in
  Settings › Shortcuts.
- ~~**Homebrew cask**~~ Done: `Casks/top-frame.rb`, installed with the tap command in the README.

## Now — 0.16

### Finish power bank mode

- **Stop when the lid opens** (small; optional, on by default). The mode is for a closed Mac in a
  bag; opening the lid should hand the Mac back. A checkbox keeps desk charging with the lid open
  working.
- **Time-left estimate** (small). While the mode runs, show “about 4 h 10 min at 8.7 W until 15%”
  on the Keep awake card, using the battery estimate the app already reads. No extra sensors.
- **Low Power Mode self-check** (small). Re-assert LPM once if the helper or macOS drops it while
  the mode is on, and log it. Testing showed one transient drop; the mode should heal itself.
- **Thermal-pressure fallback** (small/medium). Keep the 85 °C CPU limit; if a Mac cannot read the
  SMC temperature, stop on `NSProcessInfo.thermalState == serious` instead.

### Trust and support

- **Native notifications** (medium). Replace `osascript` so notifications come from Top Frame, not
  Script Editor, and can offer a “Turn off power bank” action.
- **Diagnostic report** (small). One button in About: version, macOS, helper and permission state,
  power-bank settings and the last log lines, copied to the clipboard. No upload.
- **Export / import settings** (small). One JSON file for backups and moving to a new Mac; refuse
  values the sanitizer would reject.

## Next — 0.17–0.18

- **Per-display hide/reveal** (medium/large). On multi-monitor Macs, choose which displays hide
  icons and which reveal on hover. Depends on what the macOS 27 menu bar API allows.
- **Battery health trend** (medium). A small cycles/health history chart and the current
  charge-limit state on the battery card. The cycle accounting already exists.
- **Bluetooth device batteries** (medium). AirPods, Beats and other Apple HID peripherals in the
  dashboard. Today only some HID devices report.
- **Shortcuts / App Intents** (medium). Native actions for power bank, awake, hide and charge limit,
  plus `topframe://powerbank`. Today Shortcuts must run the CLI or open a URL.
- **Modes** (medium). One-click Gaming / Work / Meeting / Battery profiles that overlay settings
  and restore them on exit, with optional auto-triggers (an app, the power source, a call, a weekly
  schedule). Full plan: [`docs/MODES.md`](docs/MODES.md).

## Later — bigger or external

- **Developer ID signing and notarization** (large; needs an Apple Developer Program membership).
  Removes the “Open Anyway” step and makes the DMG trusted. No code risk, only cost.
- **SMAppService helper** (large). Install and update the root power helper through Apple's
  supported mechanism instead of the login-time install script.
- **Accessibility pass** (medium). VoiceOver labels for the dashboard and settings, visible keyboard
  focus, Reduce Motion, Increase Contrast, 200% text.
- **Local metrics export** (small/medium). CSV/JSON of ping, battery, CPU and power-bank sessions for
  debugging; local file only.
- **Menu bar spacing refinement** (medium). Keep the experimental “Restart menu bar” button; make
  the spacing survive sleep and display changes if macOS allows.

## Not planned

- Fan control: root SMC writes, too risky for the benefit.
- Accounts, cloud sync, telemetry, a remote dashboard or desktop widgets.
- Kernel extensions or extra launch daemons.
- Media, Focus or camera-pill replacements that depend on private APIs.
- App Store or iOS builds: the hide feature uses a private macOS API.

## Maintenance

- Close #30 if the reveal fix is confirmed on macOS 27; add a regression note.
- Add a headless Playwright smoke test for the mock Settings pages to CI.
- Measure memory after each release; keep zero WebKit processes while the dashboard is closed.
- Keep the tag/`tauri.conf.json` version check and SHA256SUMS verification in the release workflow.
