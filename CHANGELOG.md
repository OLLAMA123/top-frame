# Changelog

Every release, newest first. The same notes are on the [Releases](https://github.com/OLLAMA123/top-frame/releases) page.

## 0.20.0

- **Release numbering:** 0.20.0 supersedes the premature 1.0.0 release. If you already installed
  1.0.0, replace the app with this build to return to the 0.x release track. Your settings carry over.
- **Menu bar:** create named folders with native menus, show templates or threshold markers, and save
  and restore layouts manually or when an external display connects.
- **Plugins and themes:** install local xbar-style packages or choose from the checksum-verified
  gallery. Scripts start disabled, run under a restricted process group, and expose run health and
  per-plugin environment settings. Includes ten new built-in themes.
- **Modes and monitoring:** switch between Gaming, Work, Meeting, Battery Saver, and Cooldown. Optional
  automatic modes offer an undo window. Power Bank and an armed lid action take precedence.
- **Local history and MCP:** opt in to a 24-hour DVR, incident export, battery and disk history, and
  agent resource tracking. The local MCP bridge defaults to five read tools. Writes require separate
  enablement, a bearer token, and approval on the Mac.
- **Network and processes:** compare monitoring targets, inspect active connections, benchmark DNS,
  check certificate expiry on configured HTTPS targets, and manage the priority and signals of
  eligible processes. Added metered Wi-Fi rules, per-app quotas, and Bluetooth battery alerts.
- **Dashboard:** keyboard navigation, sortable cards and tiles, settings diffs and section reset,
  configurable alerts, reduced motion, and timestamped chart scrubbing.
- **Reliability:** fixed configured warning levels, timer expiry, midnight quiet hours, battery and
  charge-limit edge cases, signed SMC readings, outage caps, version ordering, and display-aware
  menu-bar hit testing. Settings backups roll over before import and app updates.

## 0.19.1

- **"Check for updates" no longer fails behind GitHub's rate limit.** The check asked the GitHub API,
  which allows 60 requests an hour per IP and answers **403** when they are spent (shared IPs hit it
  easily). 0.19.0 showed that as "no public release found (or offline)" even when a release existed.
  The check now follows the `releases/latest` redirect, which is not rate-limited, and the installer
  builds the download URLs from the tag, so **checking and installing both work even when the API is
  refusing**. When it truly cannot reach GitHub, the message now says so plainly.

## 0.19.0

The flagship presentation release, plus one small piece of groundwork for 1.0.

- **Groundwork for 1.0 in the CLI.** `topframe status` now returns a machine-readable JSON snapshot —
  CPU, memory, disk, network, battery, Wi-Fi, VPN, thermal state and the first ping target — next to
  the existing modes. It is the `system_snapshot` primitive the planned agent bridge and MCP server
  will expose, with stable, additive-only field names.
- **A rewritten README.** A centered hero with the app icon, a one-line tagline and badges (release,
  license, macOS, universal, RAM, CI, downloads, stars); a light/dark screenshot grid and menu-bar
  strip placeholders; an architecture callout ("small by design"); five scannable module pillars
  (System & Sensor Monitor, Ping/DNS & Network, Smart Keep Awake, Menu Bar Manager, Power & Lid
  Utilities); streamlined install with Homebrew, script and source; and collapsible deep dives for the
  CLI, themes, full comparison and development. Release notes now live only in this changelog.
- **New docs.** [docs/COMPARISON.md](docs/COMPARISON.md) collects the full feature-parity tables
  (Dimble, PingBar, Stats, iStat Menus, Amphetamine, AlDente), and
  [docs/SECURITY_ARCHITECTURE.md](docs/SECURITY_ARCHITECTURE.md) describes the privilege model, the
  user-only Unix socket (mode 0600) and the audited root helper.
- **A readable roadmap and a 1.0 brief.** `ROADMAP.md` is now scannable (tables, short sections) and
  points to two new files: [`docs/1.0-BRIEF.md`](docs/1.0-BRIEF.md) — the full 1.0 "Menu Bar Platform"
  spec, paste-ready as a prompt for Claude or Cursor — and [`docs/KNOWN-BUGS.md`](docs/KNOWN-BUGS.md),
  a 31-entry bug backlog (confirmed, edge and review items) to clear in 1.0.
- **New and upgraded GitHub templates.** A structured *macOS 27 icon-hiding feedback* form, richer
  bug-report and feature-request forms (area, version, diagnostics, screenshots, duplicate check), a
  PR template with a testing and screenshot checklist, and clearer CONTRIBUTING.md and SECURITY.md.
- **Standardized metadata.** One description and the same repository / homepage / keywords across
  `package.json`, `src-tauri/Cargo.toml`, `tauri.conf.json` and the cask description. The internal
  `barwatch` identifiers (binary name, bundle id, zap paths) are deliberately unchanged, so updates
  and login items keep working.
- **Changelog order fixed**, so releases read newest-first.

## 0.18.0

- **The dashboard's Ping tile now uses your "warn above" threshold.** The tile had a hardcoded 150 ms
  amber limit while the menu bar used the configured `ping_warn_ms` (200 ms by default), so a latency
  of 160-200 ms showed amber on the dashboard but not in the menu bar, and the tile's number could not
  be changed. The dashboard now receives the threshold and colours the tile with it.


## 0.17.1

- **A new theme: String Lights.** A deep midnight-green theme with a string of lights strung across
  the top of the window. It is the 23rd theme, and the first with anything drawn besides colour.

- **Christmas lights.** Settings › Appearance has a **Christmas lights** switch (there is also a
  *Christmas lights* command in the ⌘K palette): a string of bulbs across the top of the window,
  each one twinkling out of phase, on top of whatever theme you like. Picking the String Lights
  theme turns it on for you. Reduce Motion holds the bulbs steady. Off until you ask for it.

- **The Christmas themes, written out.** Each of the four from 0.17.0 (Candy Cane, Snowfall,
  Evergreen, Midnight Gold) now has its full palette — every variable, not just a description — in
  **[docs/THEMES.md](docs/THEMES.md)**, next to String Lights:
  - **Candy Cane** — a light red-and-white theme. White panel over a blush background, a soft pink
    bar, a peppermint-red accent, and a pine-green and berry secondaries.
  - **Snowfall** — a light icy theme. A white panel over a cool blue background, a frost-blue bar
    and a deep winter-blue accent.
  - **Evergreen** — a dark pine theme. A near-black green background with a deeper panel, a warm
    gold accent and cream text.
  - **Midnight Gold** — a near-black theme with gold, cream text and a red secondary.
  - **String Lights** — midnight green with the bulbs; a red accent on gold and cyan secondaries.

- **Fixes**
  - **The "time for a restart" alert never fired.** With the window closed it always saw an `uptime` of 0; it is read on every tick now.
  - **Wi-Fi band said "2 GHz".** It is labelled **2.4 GHz** now, in the tile, the card and the speed test.
  - **Changing units did nothing until you reopened the window.** Temperature and Network speed are re-read every tick now.
  - …and the rest of the bug fixes.

## 0.17.0

- **Christmas themes.** Four new themes in Settings › Appearance:
  - **Candy Cane** — light red and white, with pine-green and berry accents.
  - **Snowfall** — light icy blue on a frost-white panel.
  - **Evergreen** — dark pine with warm gold.
  - **Midnight Gold** — near-black with gold, cream text and a red secondary.

  That makes 22 themes, and every one has a `Theme: …` command in the palette.
- **Fixes**
  - The Welcome sheet no longer closes when saving its settings fails; it shows the error and stays open.
  - A saved theme that no longer exists (or a mistyped id) falls back to System instead of leaving the gallery with nothing selected.
  - …and the rest of the bug fixes.

## Unreleased

- **Power bank diagnostics.** `scripts/pb-doctor.py` snapshots the Mac (version, battery, cycles, health, temperatures, Low Power Mode, memory) and compares two snapshots; `scripts/pb-watch.py` logs a session; `scripts/pb-test.sh` runs all three in one command. Read-only, so a real-Mac test can confirm the 0.15.1 heat guard.
- **Modes plan.** `docs/MODES.md` designs runtime modes (Gaming, Work, Battery saver) that apply on entry and restore on exit without rewriting saved settings; Gaming hides other apps by default.

## 0.16.0

- **Themes and appearance**
  - **18 themes** in Settings › Appearance: System, Graphite, High Contrast, Midnight, Nord, Dracula, Solarized Light, Solarized Dark, Catppuccin Latte, Catppuccin Mocha, Tokyo Night, Gruvbox, Rosé Pine, Monokai, Ocean, Forest, Sunset and Paper. Each one recolours the dashboard and settings (cards, rings, graphs and chips).
  - Appearance: follow the Mac, or force Light or Dark for Top Frame's windows.
  - Accent colour: the theme's default, nine swatches, or any colour.
  - Text size (90–125%) and a compact density.
  - Custom themes: export the current colours as JSON, edit them, and apply them on top of any theme.
  - Command palette: "Theme: …" commands.
- **Menu bar**
  - New styles: **Pie**, and a PingBar-style **Status dot** for Ping. The centre colour shows latency against your warn threshold, and the ring shows packet loss. The ring stays grey until enough probes are in; the centre turns purple behind a captive portal and grey when offline.
  - New modules: **Date** (weekday and date, week number in the tooltip), **Today** (data moved today), **Load average**, and **Privacy indicator** (shows ● CAM or MIC only while the camera or microphone is in use, and takes no space otherwise).
  - Separator opacity and a 12-hour clock.
  - Three more chevron styles: grid, panel and two dots.
  - The right-click menu lets you choose which items it shows. New rows: a **Ping graph** (sparkline with avg, min and max) and **Loss**.
  - Packet-loss thresholds (amber and red) for the status dot.
- **Hiding icons**
  - Middle click can reveal everything, Always hidden included.
  - Hide again after 1 s or 2 s.
  - Every global shortcut can be changed or switched off in Settings › Shortcuts, with a recorder: reveal or hide, reveal all, dashboard, find a menu bar app, keep awake, pause and timer.
- **Keep awake**
  - New triggers: during calls (camera or microphone in use), while audio plays, and on a weekly schedule (days and hours; overnight windows work).
- **Alerts**
  - Quiet hours: no notifications between two hours.
  - New alerts: daily data cap, swap usage above N GB, battery charged to N%, Wi-Fi network changed, VPN connected or disconnected, thermal throttling (macOS thermal state serious or worse), and a break reminder after N minutes at the Mac (5 minutes idle resets it).
- **Tools**
  - **Pomodoro**: work and break rounds with notifications, from the dashboard, the command palette or `topframe pomodoro 25 5 4`.
  - The timer sound can be switched off.
  - **Mac toolbox** card: toggle Dark Mode, desktop icons and hidden files in Finder; restart Finder or the Dock; start the screen saver; mute the microphone; eject all external disks; Time Machine status.
  - **Now Playing** card: track and artist from Music or Spotify, with play/pause, next and previous. It never launches either app.
  - **Network tools**: port check (TCP connect time), DNS lookup (addresses and time), and Wake-on-LAN magic packet.
  - The Network tab shows the router (default gateway) and an active VPN.
  - The Sensors card shows the macOS thermal state and Low Power Mode.
  - The Processes tab can filter by name.
  - **Command palette**: aliases (bt, wifi, dns, vpn…), most-used commands first, and more commands.
  - **Keyboard shortcut cheat sheet**: press ? in the dashboard.
  - **Export** data usage as CSV, and a full snapshot as JSON, saved to Downloads.
  - **Beta update channel** (pre-releases).
- **Command line and Homebrew**
  - `topframe pomodoro [work [break [rounds]]] | off`
  - `topframe search <text>` opens the menu bar app finder with the text filled in.
  - `topframe separator add | remove`
  - Homebrew cask in `Casks/top-frame.rb`; install steps are in the README.
- **Not planned** (each needs something Top Frame will not do)
  - Writing fan speeds (root SMC writes), cloud or remote dashboards, WidgetKit desktop widgets and Live Activities, App Intents (need a Swift app target), translations, Dimble's hidden-icon panel with live icon images, its animations and ⌘-drag rearranging (need Screen Recording or Accessibility), and Focus mode and fast user switching (private APIs).

## 0.15.1

- **Power bank mode now watches the CPU temperature.** The temperature cutoff was skipped while the
  mode was quiet, so a closed Mac in a bag had no overheat guard. It now samples the CPU temperature
  even while quiet and stops the mode at 85 °C by default; change it in Settings › Power bank
  (`max_temp_c`, 0 = never). The battery floor and Low Power Mode restore are unchanged.

## 0.15.0

- **Power bank mode: charge a phone from the Mac sitting in a bag.** One switch keeps the Mac awake
  with the lid shut (the USB ports stay powered), lets the screen sleep, and then makes the Mac as
  quiet as it can: macOS Low Power Mode goes on, Top Frame stops its own network probes, icon scans
  and process scans, closes its windows, and reads only the battery, spacing its own updates out so
  it is almost idle. It stops itself once the battery drops to a floor you choose (15% by default,
  0 = never) instead of running the Mac flat. While it runs, the lid action is held off too, so a
  closed lid charges instead of powering the Mac off. It never changes your saved settings, and Low
  Power Mode is put back when it stops. Switch it in Settings › Power bank, the tray menu, the
  dashboard's Keep awake card, or `topframe powerbank on|off`. Low Power Mode needs the power
  helper; `topframe helper install` updates it once.

## 0.14.1

- **Barwatch is now Top Frame everywhere**: the repository moves to `github.com/OLLAMA123/top-frame`, the command is `topframe` (`ln -sf "/Applications/Top Frame.app/Contents/MacOS/barwatch" /opt/homebrew/bin/topframe`), links are `topframe://…`, and lid scripts get `TOPFRAME_LID_ACTION` / `TOPFRAME_LID_TEST`.
- Nothing breaks: `barwatch://` links, `BARWATCH_LID_*` variables, existing `barwatch` symlinks, settings, the login item and permissions all keep working. The updater looks for releases under both repository names.
- `topframe://` and `barwatch://` links now open the app: the URL schemes were never registered with macOS before.

## 0.14.0

- **New**
  - **Activity Rings.** An "At a glance" card shows CPU, memory, disk and battery (or GPU) as Apple Watch-style rings, with a one-word verdict such as "All good" or "CPU high". Hide it in Settings › Dashboard.
  - **Command palette (⌘K, or the search button in the header).** Jump to any tab or Settings section, pause, keep the Mac awake, start or stop a timer, hide or reveal icons, run a speed test, flush DNS, copy stats or quit.
  - **The dashboard is resizable** from any edge, up to the whole screen, and opens slightly bigger (440 × 720). Wide windows lay the cards out in columns. The size is remembered. The Settings window opens bigger too.
- **Design**
  - Apple's system colours: every module has its own colour (CPU blue, memory purple, disk orange, network teal, battery green), and the card icons sit on coloured tiles like System Settings.
  - Spring motion: the dashboard materialises from the menu bar, cards rise into place one after another, icons pop when their tab or section is picked, and the tab lens, switches, buttons and toasts move on real spring curves. Animations run once and touch only transform and opacity, so an idle dashboard costs nothing extra.
  - Glass surfaces catch light on their top-left edge. Reduce Motion, Reduce Transparency and Increase Contrast turn the effects down.
- **Fixes**
  - **Reveal brings third-party menu bar icons back** (#30). macOS 27 does not re-place an app's icon when a new hiding assertion allows it again; a reveal now releases the assertion and hides only the Always Hidden apps again a moment later.
  - …and the rest of the bug fixes.
- **Updates keep a rollback copy** (#23): the app being replaced is zipped to `~/Library/Application Support/io.github.ollama123.barwatch/rollback/` first (newest copy only).

## 0.13.1

- **Fixes**
  - The Network card in the detailed Overview showed only the unit ("M/s"), never the number.
  - …and the rest of the bug fixes.
- **Polish**
  - Tabs slide in from the side of the tab you came from.
  - Content fades out under the tab bar instead of being cut off by a hard edge.
  - Buttons, sidebar rows, the pin and the ping pill respond the moment you press them.
  - The pin button is easier to see in light mode.
  - Increase Contrast (System Settings › Accessibility › Display) gives cards, buttons and bars solid backgrounds with a clear edge.

## 0.13.0

- **New icons.** The app, Dock and dashboard logos were redrawn on Apple's icon grid, with light and dark versions, so macOS no longer shrinks the icon into a grey square.
- **The dashboard opens about 6x faster** (2.2 s to 0.36 s): the first paint no longer waits for an animation frame that a hidden window never gets. The window process uses two worker threads instead of one per core, and its memory footprint fell from about 31 MB to 23 MB. An IOReport subscription that leaked on every dashboard open is released, and SMART status is read once an hour instead of on every open.
- **New**
  - **Pin the dashboard** (pin button or ⌘P), so clicking elsewhere does not close it.
  - **Search in Settings** (⌘F) across every section, advanced settings included.
  - **Network reliability:** the Network tab shows the share of time online over 24 h and 7 days and lists recent outages.
  - **Restart reminder:** Settings › Alerts can remind you after a chosen number of days without a restart.
  - **Extend a session:** "+15 min" on a timed keep-awake session and "+5 min" on a running timer, plus a Stop button for the timer.
  - **Pause from anywhere** with ⌥⌘P.
  - **Copy Stats** in the menu, and `barwatch stats` in the terminal, copy or print the menu's stats rows.
  - The ping pill in the dashboard header opens the Network tab.
  - The Processes tab has an "Open Activity Monitor" button.
  - Search fields are styled like the other text fields.
- **Fixes**
  - A save from an open Settings window could switch Pause, Hide, text-only mode or lid options back to an old value; closing Settings within a quarter second lost the last change.
  - Bluetooth devices disappeared from the dashboard four ticks out of five; the first Processes list showed lifetime totals instead of current use.
  - `barwatch://` links could quit the app or point `layout` at device files; they no longer can.
  - …and the rest of the bug fixes.

## 0.12.0

- **Battery cycle care is built in.** The Battery card shows the pack's exact cycle count against
  its rated life, the cycles the adapter has avoided since tracking began, the measured AC energy
  behind that figure, and a per-30-day projection. The tray menu gains an "Avoided" row.
- The estimate uses the battery controller's accumulated system-energy counter and the pack's
  design energy (4,629 mAh x 11.58 V ~ 53.6 Wh), so it measures energy that never passed through
  the battery. Charging energy is not counted, and time spent deliberately discharging above the
  charge limit counts as battery time.
- Totals persist in `battery_cycles.json` next to the settings, so they survive restarts and
  reboots. Gaps while the app was not running are never invented; a controller reset only
  rebaselines the counters.

## 0.11.4

- **The dashboard costs about half as much CPU while open.** One sampling tick took 35 ms on average and now takes 17 ms (median 21 → 6 ms, M3 Max, macOS 27.2). Wi-Fi details (about 4 ms per read) are read every 3 s instead of every second, and temperatures (45 ms per read) every 5 s instead of every 3 s.
- **Lighter menu bar sampling.** One menu bar tick takes a median 0.17 ms instead of 1.34 ms: network byte counts come from one system call per tick, battery and Bluetooth reads fetch only the values they show, and widget fonts are made once. The dashboard skips text and rows that did not change and does not update hidden cards or tabs.
- **Settings fit at the smallest window size.** "About" and the advanced settings switch were cut off at the bottom of the sidebar.
- **Highlights follow your accent colour.** The card flash, the focus ring on text fields and the drop area in the menu bar layout editor were always blue.
- **Reduce Motion is respected everywhere.** With it on (System Settings › Accessibility › Display), the dashboard and Settings switch tabs, toggles and cards without animating.
- **Fixes**
  - A CPU or memory value could read "-0%".
  - Latencies of 9.95-9.99 ms read "10.0ms", one character wider than the item reserves, and a missing value read "NaNms".
  - The Processes list was rebuilt every 2 s, so a click on Quit could miss.
  - …and the rest of the bug fixes.

## 0.11.3

- **Icon spacing is now a one-click choice.** Settings › Menu bar › Icon spacing offers Tight, Compact, Roomy and macOS default, with a preview of the gap. Picking one applies it and refreshes the system's menu bar icons straight away; other apps follow when they restart. It replaces the hidden 1-24 px slider, which always started at 6 px whatever the Mac was set to and needed Apply and then Restart.
- **Network speeds in the menu bar keep their width.** Rates between 1000 and 1023 KB/s read "1010K", and ones just under 10 read "10.0K": one character more than the item reserves, so the menu bar shifted. They now read "1.0M" and "10K".
- **Less work after closing the dashboard on the Processes tab.** It kept reading the process table every 2 s while closed and kept ready.
- **World clocks changed in Settings show up when the dashboard comes back,** instead of after it was fully closed.

## 0.11.2

- **Double-click on the chevron now reveals every icon.** The menu bar library Top Frame uses reports no double clicks on macOS, so a double click revealed and then hid the icons again. Top Frame now counts the second click itself, within your system's double-click time.
- **Turning Hide on no longer makes Top Frame's own icons vanish.** Hiding started before macOS had placed the new chevron, so Top Frame's icons could disappear until the watchdog rebuilt them up to 40 s later, all icons flashing. Hiding now waits until the icons are placed, as it does at launch. This applies to ⌥⌘,, the menu, the dashboard and Settings.
- **Click away, hover and middle click work right after turning Hide on** from ⌥⌘,, the menu or the dashboard. Before, they only started after a restart.
- **Reveal all says why when there is nothing to reveal.** With hiding off it did nothing at all. It now says hiding is off, and that missing icons are hidden by macOS (System Settings › Menu Bar) or do not fit next to the notch. The dashboard's Hide / Reveal buttons also show their errors now.

## 0.11.1

Fixes from a full error and performance review.

- **Security**
  - `barwatch://` links (which any web page can open) could arm the lid action, which powers the Mac off when the lid closes, and change the battery charge limit. Those links are now ignored with a notification; disarming, skipping and cancelling still work, and the menu and command line are unchanged.
  - Installing the power helper copied two files from your temporary folder into a root-owned location while the password dialog waited, so another program running as you could swap them and run code as root. The files now travel inside the administrator command itself.
  - Quitting a process from the Processes list sent the request's pid through a 32-bit cast: a crafted value of 4294967295 became -1, which signals every process you own. Out-of-range pids are refused.
  - A host starting with `-` (ping targets, traceroute) was passed to `traceroute` as an option. Refused now.
- **Fixes**
  - Hiding or revealing from the dashboard flashed every hidden icon each time; the rebuild now only happens when the first hide adds the chevron.
  - The "Mac is running hot" alert never fired unless the Temperature module or the keep-awake heat limit was set.
  - …and the rest of the bug fixes.
- **Performance** (measured on an M3 Max, macOS 27.2)
  - With the dashboard open, one sampling tick took 82 ms and now takes 29 ms: free disk space (25 ms per read, it asks macOS's purgeable-space service) is read when the dashboard opens and every 15 s instead of every second, and temperatures (45 ms per read, a round trip per sensor) every 3 s. Disk rates are still read every second (1 ms).
  - With the Temperature module in the menu bar, temperatures are read every 5th update instead of every one.
  - The process list (about 20 ms per refresh) no longer blocks one of the two async workers that run ping, DNS and every dashboard request.

## 0.11.0

- **About 40% less CPU in the menu bar** (measured on an M3 Max, macOS 27.2: 0.93 s instead of 1.53 s of CPU per 2 minutes, 19 MB):
  - Menu bar pictures go straight onto their items instead of through tray-icon, which PNG-encoded and decoded every update: 0.5 ms per redraw instead of 0.65-1.6 ms, same size and look.
  - Disk space is read every 30 s only when the Disk module or the free-space alert needs it (every 5 min otherwise, for the menu). Each read asked macOS's purgeable-space service, which also woke the system's cache daemon.
  - CPU usage comes from one read of the processor counters per tick, not two.
  - Per-app data usage samples `nettop` every 15 s while the dashboard is closed (5 s while open).
- **Tiles open their details**: click a tile in the simple view for its card (ping opens the Network tab). A menu bar click in the simple view highlights the tile.
- **Compact tiles**: three per row (Settings › Dashboard › Tile size).
- **Copy**: one click copies the simple view's numbers as a line of text.
- **Keep awake and the timer take any length or a clock time**: type `45` or `18:30` (or `6:30 pm`); a time that has passed means tomorrow.

## 0.10.0

- **Menu bar icons no longer vanish**: with Hide on, "hide again when I click elsewhere" also fired on clicks inside another app's menu or popover, so the icon (and its menu) disappeared while you used it. Only clicks on ordinary windows or the desktop count now. A watchdog also checks every 20 s that Top Frame's own icons are on the bar and puts them back if macOS dropped them (after sleep, a display change or a menu bar restart). Changing a widget style or "Numbers only" no longer rebuilds every icon (which briefly showed all hidden icons).
- **Simple view**: the dashboard's Overview can show just the numbers (CPU, memory, GPU, disk, battery, ping, download, upload, and optionally temperature, Wi-Fi, power, fans, load, uptime) as large tiles that turn orange or red when high, with no rings or graphs. Switch with **Simple / Detailed** at the top, and pick the tiles and the detailed cards in the new **Settings › Dashboard**. The simple view also skips drawing every graph.
- **Numbers only** for the menu bar is now the first option in Settings › Menu bar and a check item in the right-click menu: just the percentages and values, no graphs, bars or rings.
- **Keep awake fixed**: with "also with the lid closed" on, every session start asked for the administrator password, and a cancelled dialog left that session sleeping on lid close. Now the password is asked once, when you switch that option on (from Settings, the Tools tab or the menu); a cancelled dialog leaves it off and says so, and sessions never ask. An option that was on without the helper is switched off at launch, because it never worked.
- **Lid action: password once, then it arms itself**: the first arm installs the power helper (one password). From then on the lid action arms itself every time Top Frame starts, without a password, with a notification saying so; disarm from the menu bar, or remove the helper to stop it. A Top Frame update no longer asks for the password again unless the installed helper cannot run the chosen action.
- **"Find a menu bar app" list was blank**: its rows reused the dashboard window's class and drew the window background over their own text. Fixed. App lists (launcher picker, hide layout, finder) no longer include macOS background helpers such as loginwindow or coreautha.
- **Simpler settings**: rarely needed options sit behind **Show advanced settings** at the bottom of the sidebar; Backup is part of About; Ping & DNS is now Network; units moved to Dashboard. Widget style menus only offer the looks a module can draw, with plain names ("Number only", "Number + ring", "History bars"...).
- **Simpler dashboard**: the Tools tab keeps the everyday controls (keep awake with a lid switch, timer, menu bar icons, charge limit, lid action, power); speed test and traceroute moved to the Network tab, and Flush DNS into its DNS card.
- **Memory**: the tray process hands heap pages back right after the process list or app icons were read, not only every 5 minutes.

## 0.9.1

- **Top Frame looked like it never started** when Hide was on (macOS 27): the hiding was switched on before macOS had placed Top Frame's own menu bar items, and macOS then never shows items created under it, its own allow-list notwithstanding. Top Frame now creates its items first and hides two seconds later, and lifts the hiding while it rebuilds its items (adding a module, an extra or the chevron).

## 0.9.0

- **Sensors like Stats**: fan speeds (with min / max), whole-Mac power draw, power adapter / battery / GPU watts, voltages and currents from the SMC, plus average CPU clock per core cluster and GPU clock from the kernel's performance counters (no administrator access). New **Power & fans** dashboard card and two menu bar modules, **Power draw** and **Fan speed**, which only read three SMC keys (well under 1 ms) and cost no measurable CPU or memory. Fan control is left out (it needs a root helper writing the SMC; Stats no longer maintains it). On macOS 27 the CPU / Neural Engine / DRAM energy counters read zero for apps, so only blocks that report are shown.
- **Dimble extras**: app launchers (the app's icon in the menu bar, a click opens it), Shortcut buttons, separators, AirDrop and Lock screen items, each its own item even in the single-item layout. `barwatch layout` prints the Hide sections as JSON and `barwatch layout set <json|file>` applies them (Dimble's Get / Set Menu Bar Layout); `barwatch move <app> visible|hidden|always-hidden` and `barwatch://move?icon=Tailscale&to=hidden`.
- **Lidkill extras** (all off until you arm the lid action, as before): **cut power** mode (`halt -nq`, no disk flush), "opening the lid cancels" can be switched off, notification sound, **Lid Page** (a website with the countdown and a Cancel button, locked to that site, in its own short-lived process), **preview countdown**, **lid test** (`barwatch lid test 30`: logs lid changes, runs nothing) and a **diagnostic report** (`barwatch lid report`, or Copy in the menu). Arming installs the new power helper once if an older one is in place.
- **Cut for speed**: the Liquid Glass and frosted dashboard materials (about 200 MB more graphics memory while open; the dashboard is always solid now), the global mouse-move monitor when hover reveal is off (it woke the app on every mouse move just to watch for clicks; now only clicks wake it), and IOReport sampling for the menu bar (clocks and block power are read only while the dashboard is open).
- Measured on an M3 Max, macOS 27.2: tray process 14 MB (0.8.1: 15 MB), same or lower CPU.
- The CLI passes every word after the command (`barwatch lid test 30`, `barwatch move Little Snitch hidden`).

## 0.8.1

- **Ping through VPNs that block ICMP** (ProtonVPN and others): after 3 unanswered echoes, an ICMP target is measured over TCP port 443 instead of showing 100% loss and an outage, and the Network tab says "Measured by TCP 443 (ICMP blocked)". ICMP is tried again every 30 probes and takes over as soon as it answers. A real outage (TCP fails too) still shows as one.

## 0.8.0

- **AI agent keep-awake**: stays awake while Claude Code, OpenCode, Kilo Code, Codex, Gemini CLI, Aider or any command you list is working, and lets the Mac sleep once it is done, with a "finished" notification and optional display or Mac sleep. Working = terminal output or 2%+ CPU from the agent's process tree; done = quiet for 1-30 min. Optional lid-closed mode.
- **More keep-awake triggers**: external display connected, network faster than a threshold (downloads). The dashboard names the trigger that keeps the Mac awake. Download and agent sessions let the screen sleep.
- **Charge limit (AlDente)**: 80-95% through macOS's own charge limit, enforced while asleep or when Top Frame is closed; "charge to 100% once"; `barwatch charge`.
- **Data usage per app**: today / 7 / 30 days in the Network tab, attributed to apps (helpers to their app), loopback ignored.
- **Speed test**: sequential download/upload, latency under load per direction, bufferbloat grade, Wi-Fi vs. line diagnosis, data used.
- **Performance**: the Top network button used `nettop -L 2 -s 1`, about 1.4 s of CPU per press; now two snapshots, about 20 ms. The app trigger ran one `pgrep` per app name every 10 s; now one in-process scan.

## 0.7.1 (not released yet)

- **Dashboard never loaded its data (since 0.4.0)**: the request behind the dashboard locked the settings twice in one statement and froze, so the dashboard stayed on "Starting…" and each open tied up one of Top Frame's two background workers until ping and the other requests stopped too. Fixed; the dashboard now refreshes every second (about 0.4 s to first data).
- **Wi-Fi fixed**: the Wi-Fi menu bar module only got data while the dashboard was open, so it showed a dash; it is now read whenever the module is in the menu bar. It also says when Wi-Fi is off or not connected (it used to show 4 bars for "not connected").
- **Wi-Fi network name**: macOS only shares it with apps allowed to use Location Services, and the app never asked, so it could never appear (and the "on these Wi-Fi networks" keep-awake trigger never fired). The Wi-Fi card now has a **Show name** button that brings up the macOS prompt (or opens Location Services when it was refused), and adding a network trigger asks too. Top Frame never reads your location.
- **New Wi-Fi card**: on/off switch, signal bars with a quality rating, network name, band (2.4/5/6 GHz), channel, link speed, signal-to-noise. Wi-Fi on/off moved here from Tools.
- **Settings could silently drop changes**: after the first save in a section (Keep awake, Alerts, Hide icons, Lid action), later changes there were not saved. Fixed; Import and Reset now reload the page so it shows the new values.
- **Keep awake**: stopping a trigger-started session by hand while on the power adapter restarted it a second later. A manual stop now holds until the trigger clears; only the low-battery stop ends when you plug in.
- **Smoother, lighter dashboard**: the Network tab and the Wi-Fi, battery, disk, sensor, Bluetooth and clock cards are updated in place instead of rebuilt every second (no flicker, less work for WebKit); ticks no longer pile up when the menu bar app is slow to answer.
- **Less CPU in the menu bar**: an item whose content did not change is no longer redrawn every tick.
- **Status chips fixed**: "Good", "Pressure normal" and similar chips were drawn with the layout editor's style; the layout editor's app chips were white on white in dark mode.
- **GUI**: Settings sidebar with coloured icons like System Settings.
- **Multiple displays**: the dashboard opens on the display of the menu bar item you clicked.
- **Install script**: updates the copy you already have (also in ~/Applications) and always quits the running app first; Top Frame re-points its login item at itself at every start, so a moved app still launches at login.

## 0.7.0

- **Top Frame** is the new app name, with a monochrome keycap icon that follows light and dark appearance. Existing settings, CLI commands, and Shortcuts links carry over.

## 0.6.1

- **Automatic updates**: Barwatch now installs new releases by itself. It checks 2 minutes after launch and then every 6 hours; when a newer version is out it downloads the release zip, checks it against the release's SHA-256 and `codesign --verify`, makes sure it is Barwatch at the promised version, swaps it in place (the old app comes back if anything fails half way) and restarts. It waits while you use it (open window, keep-awake session, timer or lid countdown) and tries again hourly. On by default (Settings › General › Install updates automatically); `barwatch update` and "Install now" in About do it on demand.

## 0.6.0

- **Memory leak fixed**: every Wi-Fi reading (each second while the dashboard was open) left CoreWLAN request objects behind, because the sampler thread had no autorelease pool; a long-running Barwatch kept growing. Readings now reuse one Wi-Fi interface and run inside a pool (measured: 82 leaked objects in 24 s before, none after), and the tray hands freed memory back every 5 minutes. Idle footprint: about 14 MB.
- **Lighter dashboard**: a closed dashboard now stays ready for 5 s instead of 15 s before its memory (about 65 MB of WebKit) is freed.
- **Keep awake module**: add "Keep awake" to the menu bar (Settings › Menu bar): a cup that fills while the Mac is kept awake, shows the time left, and starts or stops a session on click. **⌥⌘A** does the same from anywhere.
- **Data usage**: the Network tab shows today's traffic, a 7-day bar chart and totals; Barwatch now keeps 30 days of daily totals.
- **Global shortcuts on every Mac**: ⌥⌘. (dashboard) and ⌥⌘A worked only where icon hiding is supported (macOS 27); they now work on every macOS version.
- **GUI**: the floating Settings / Pause / Quit bar is solid and the content fades out above it instead of showing through; the memory card shows how much is available and the pressure once instead of twice.

## 0.5.0

- **Lid action: password once, ever.** The power helper is now a small LaunchDaemon installed the first time you arm (one password), so arming never asks again, and "armed until stopped" survives restarts. It still runs only allow-listed commands, switches sleep back on at boot, when Barwatch quits or crashes, and can be removed from Settings › Lid action. Keep-awake-with-lid-closed uses it too.
- **Menu bar (Dimble parity)**: layout editor with app icons and drag and drop between Visible / Hidden / Always hidden; middle click in the menu bar reveals or hides; optional click on empty menu bar space; ⌥⌘K opens a type-to-find list of menu bar apps that reveals the one you pick; two new chevron styles (Line, Circle); "Restart menu bar" applies a new icon spacing to the system's icons.
- **HTTP(S) probes**: an `https://` (or `http://`) address in Ping hosts is measured as the time to the first byte of a HEAD reply, at most every 5 s; 5xx replies count as down. URLs used to be pinged as plain hosts.
- **Faster dashboard**: a closed dashboard stays ready (hidden) for 15 s by default, so opening it again is instant, then its memory is freed (Settings › General, Off is lightest). The first data and the settings now load in parallel.
- **More accurate memory**: the Processes tab shows each app's physical footprint, like Activity Monitor's Memory column, instead of resident size, which counts shared framework pages and read several times too high.
- **Lighter**: the tray process hands freed heap pages back to macOS every 10 minutes.
- **Updates**: a daily check notifies you of a new release (Settings › General); `scripts/install.sh` installs or updates Barwatch on any Mac in one line, verifying the download.

## 0.4.0

- **Lid hook script** (off by default): Settings › Lid action › Hook script runs a script of yours right before the lid action, as you (never as administrator), with no shell or arguments, a 1-30 s limit that stops its whole process group, and checks before every run that it belongs to you and nobody else can change it or swap it. "Run script now" tries it without powering anything off.
- **Lid action (merged from Lidkill)**: arm Barwatch to power off, restart, hard shut down or hard restart when you close the lid. Delay countdown (0-60 s, opening the lid cancels), only on battery / only on the adapter, ignore while an external display is connected, notification, dry run, skip the next close, cancel a pending action, arm for 1/4/8 h or any time from the command line, arm at launch, five presets (Default, Safe, Desk, Guard, Battery) and an activity log. Event driven through IOKit (no polling); conditions and the lid are checked again at the moment of action. Menu bar › Lid Action, Settings › Lid action, the dashboard's Tools tab and `barwatch lid on|off|<minutes>|skip|cancel|status`.
- **One root power helper** now backs both the lid action and keep-awake with the lid closed: one administrator password per Barwatch run (was one per session), disarming needs none, and normal sleep comes back when nothing needs it, when Barwatch quits or if it crashes.
- **Keep-awake timer**: type any length (1-1440 minutes) in the dashboard's Keep awake card, and the menu shows the time left ("Keep Mac awake · 25 min left").
- **Numbers only**: Settings › Menu bar › Numbers only hides every graph, capsule and ring and shows just the values (for example `RAM 33%`).
- **Keep awake with the lid closed**: new option (Settings › Keep awake, and the menu) keeps a session you start running with the lid shut. It asks for the administrator password once per session; a watcher restores normal sleep as soon as the session ends, times out, or Barwatch quits or crashes.
- **New settings**: default session length for the menu switch / `barwatch awake` / launch option; sleep the display or the Mac when a timed session ends; keep awake while the countdown timer runs; end a session when the CPU gets too hot; slower menu bar updates on battery.
- **Performance**: settings are shared behind an `Arc` instead of deep-cloned twice per tick; the ping view is no longer cloned per tick; the sensor list is kept and refreshed instead of re-enumerated every tick, and freed (with the GPU list) when nothing shows it; the running-app trigger runs `pgrep` at most every 10 s instead of every tick; `open` and `pmset` children are reaped instead of left as zombies.
- Fix: the Wi-Fi keep-awake trigger only worked while the dashboard was open.

## 0.3.0

- **Liquid Glass look**: glass capsule tab bar and dock, glass cards and switches, rounded panel. Optional see-through dashboard over real Liquid Glass (macOS 26+) or a frosted blur (Settings › General › Dashboard material); the default Solid is lightest (about 100 MB for the whole dashboard while open, versus about 330 MB see-through), and Barwatch itself idles at about 20 MB. Simple Apple-style colours: system accent, monochrome icons, no logos or gradients.
- **Keep awake** (Amphetamine feature set): timed or open-ended sessions (menu, dashboard, `barwatch awake 30`, `barwatch://awake?minutes=30`), display-sleep option, notifications, start at launch, end on low battery, triggers (power adapter, battery level, CPU, running apps, Wi-Fi networks), countdown and session stats.
- **New**: click a menu bar item to open its card; `⌘1`–`⌘4`, `⌘,`, `Esc` in the dashboard; quit a process from the Processes tab; Sleep display / Sleep Mac; °C / °F; bits / bytes; speed test history; click-to-copy addresses.
- Fixes: dashboard waits for its first frame before showing; first-run welcome; release pipeline builds a styled universal DMG.

## 0.2.0

- **Menu bar**: new compact widgets (fixed width, template images) with rings, capsules, bar and line graphs, drawn natively instead of wide image items.
- **Dashboard**: redesigned with icon tabs, ring and sparkline cards, light and dark, a rounded native panel that appears once its first frame is drawn.
- **Settings**: sidebar layout, first-run welcome, module list with a widget style per module.
- **Release**: styled DMG (universal, ad-hoc signed) built and published by the Release workflow.

## 0.1.0

First release: one menu bar app that merges Dimble, PingBar and Stats.

- **Stats**: CPU (split, efficiency / performance cores, load, temperature), memory breakdown and pressure, GPU, disks with I/O and SMART, network with totals and Wi-Fi details, battery, sensors, Bluetooth batteries, clocks, top processes (CPU, memory, disk, network, energy).
- **Ping**: ICMP and TCP probes, passive and active loss, jitter, resolver latency, DNS presets / custom / flush, captive portal detection with optional DNS revert, outage log.
- **Hide** (macOS 27): Visible / Hidden / Always hidden sections per app, chevron, hotkeys, hover reveal, auto-rehide, click-away.
- **Menu bar**: one item per module with bar, line, gauge, ring or text widgets, or a single combined item.
- **More**: alerts, keep awake, timer, speed test, traceroute, Wi-Fi switch, diagnostics, settings backup, command line and `barwatch://` URLs.
- **Architecture**: tray process without a web view (about 21 MB), dashboard in a short-lived second process.
