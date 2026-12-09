<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/128x128@2x.png">
    <img src="src-tauri/icons/dock-light.png" width="112" alt="Top Frame app icon">
  </picture>
</p>

<h1 align="center">Top Frame</h1>

<p align="center">
  <b>The free, open-source macOS menu bar app: hide menu bar icons, monitor your Mac, watch your network.</b><br>
  Rust + Tauri 2 · Native macOS design · about 21 MB of memory while idle · zero web view until you open the dashboard.
</p>

<p align="center">
  <a href="https://github.com/OLLAMA123/top-frame/releases/latest"><img alt="Download the latest release" src="https://img.shields.io/github/v/release/OLLAMA123/top-frame?label=download&color=0a84ff"></a>
  <a href="https://github.com/OLLAMA123/top-frame/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/OLLAMA123/top-frame/total?color=30d158"></a>
  <a href="https://github.com/OLLAMA123/top-frame/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/OLLAMA123/top-frame?style=flat&color=ff9f0a"></a>
  <a href="https://github.com/OLLAMA123/top-frame/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/OLLAMA123/top-frame/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="macOS 12+" src="https://img.shields.io/badge/macOS-12%2B-blue">
  <img alt="Apple Silicon and Intel" src="https://img.shields.io/badge/Apple%20Silicon%20%2B%20Intel-universal-8e8e93">
  <img alt="License GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-green">
</p>

<p align="center">
  <a href="#install"><b>Install</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#feature-parity">Compared with Stats, Dimble, PingBar</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="ROADMAP.md"><b>Roadmap</b></a>
</p>

<p align="center">
  <img src="docs/screenshots/demo.gif" width="340" alt="Top Frame dashboard: Activity Rings, spring animations, the command palette and the simple view, on macOS">
</p>

**Top Frame is a free alternative to Bartender, Ice, iStat Menus, Stats, Amphetamine and AlDente in one tiny native app.** It hides menu bar icons on macOS 27 and later, shows CPU, GPU, memory, disk, network, Wi-Fi, battery and temperatures in the menu bar, pings your hosts, measures DNS and packet loss, keeps your Mac awake, caps battery charge and can power off when you close the lid. No account, no telemetry, no subscription.

### Quick install

```bash
brew tap OLLAMA123/top-frame https://github.com/OLLAMA123/top-frame
brew trust ollama123/top-frame
brew install --cask OLLAMA123/top-frame/top-frame
```

Or one line with the install script (it checks the SHA-256, clears quarantine and keeps the app up to date):

```bash
curl -fsSL https://raw.githubusercontent.com/OLLAMA123/top-frame/main/scripts/install.sh | bash
```

### Why Top Frame?

| | Bartender + iStat Menus + Amphetamine + AlDente | Top Frame |
|---|---|---|
| **Cost** | ~$35+ in licences | **Free, GPL-3.0 open source** |
| **Memory** | ~250+ MB across four apps | **~21 MB idle** |
| **Privacy** | Separate accounts and telemetry settings | **Zero telemetry, no account** |

It also replaces PingBar: hide icons, stats, ping, keep awake and charge limiting in one app, with native macOS 26.4+ charge limiting and AI-agent keep-awake.

### New in 0.17.1

- **A new theme: String Lights**, plus **Christmas lights** — a switchable string of twinkling bulbs across the top of the window, on top of any theme (Settings › Appearance, or the *Christmas lights* command in ⌘K). That makes **23 themes**. Every Christmas theme is written out palette by palette in [docs/THEMES.md](docs/THEMES.md).
- **Fixes:** the *time for a restart* alert now fires with the dashboard closed (it read an `uptime` that was only filled in while a window was open); the power-bank heat limit can no longer be set below 50 °C, where it ended the session on the first tick; the Wi-Fi band no longer reads "2 GHz" (it is *2.4 GHz*); the battery estimate no longer reads "0h 47m"; the Wi-Fi tile matches the Wi-Fi card below −85 dBm; the usage chart no longer says "Last 1 days"; exported CSV/JSON files use the local date instead of UTC; and changing Temperature or Network speed units applies to an open dashboard at once.

### New in 0.17

- **Four Christmas themes:** Candy Cane (red and white), Snowfall (icy blue), Evergreen (pine and gold) and Midnight Gold (near-black and gold) in Settings › Appearance — 22 themes in all.
- **Fixes:** the Welcome sheet stays open and explains a failed save, a removed theme falls back to System, the dashboard's Pause button reports an error instead of failing silently, and the UI no longer logs a missing-favicon 404.

### New in 0.16

- **Themes:** 18 themes in Settings › Appearance, plus follow-the-Mac or forced Light / Dark, an accent colour, text size (90–125%), a compact density, and custom colours you export, edit and apply as JSON.
- **Menu bar:** a Pie style, a PingBar-style status dot for Ping, and Date, Today, Load average and Privacy (● CAM / MIC) modules. Nine chevron styles.
- **Pomodoro:** work and break rounds with notifications, `topframe pomodoro 25 5 4`.
- **Shortcuts you can change:** every global shortcut can be re-recorded or switched off in Settings › Shortcuts. Middle click can reveal Always hidden icons too.
- **Keep awake on calls, audio and a weekly schedule**, and new alerts for quiet hours, data caps, swap, VPN, Wi-Fi changes, thermal throttling and break reminders.
- **Power bank mode now watches the CPU temperature** while quiet and stops at 85 °C by default, so a closed Mac in a bag has an overheat guard (0.15.1).
- **Homebrew:** `brew install --cask` (see [Install](#install)).

### New in 0.14

- **Activity Rings:** CPU, memory, disk and battery as Apple Watch-style rings, with a one-word verdict ("All good", "CPU high").
- **Command palette (⌘K):** jump to any tab or setting, start a timer, keep the Mac awake, hide or reveal icons, run a speed test, flush DNS. Type a few letters, press Return.
- **A resizable dashboard:** drag any edge, up to the whole screen; wide windows lay the cards out in columns, and the size is remembered.
- **Apple's system colours and spring motion everywhere:** cards rise into place, icons pop, tabs and switches move on real spring curves. Reduce Motion, Reduce Transparency and Increase Contrast are respected.

<p align="center">
  <img src="docs/screenshots/overview-dark.png" width="260" alt="Top Frame Overview: Activity Rings, CPU and memory cards in dark mode">
  <img src="docs/screenshots/command-palette-dark.png" width="260" alt="Top Frame command palette (⌘K) searching for keep awake">
  <img src="docs/screenshots/network-dark.png" width="260" alt="Top Frame Network tab: ping latency, packet loss, jitter and DNS latency">
</p>
<p align="center">
  <img src="docs/screenshots/overview-light.png" width="260" alt="Top Frame Overview in light mode">
  <img src="docs/screenshots/processes-dark.png" width="260" alt="Top Frame Processes tab: top CPU, memory and disk processes">
  <img src="docs/screenshots/tools-dark.png" width="260" alt="Top Frame Tools: keep awake, timer, speed test, battery charge limit">
</p>
<p align="center">
  <img src="docs/screenshots/wide-dark.png" width="800" alt="Top Frame dashboard resized wide, cards in two columns">
</p>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/settings-dark.png">
    <img src="docs/screenshots/settings-light.png" width="800" alt="Top Frame Settings window with System Settings-style sidebar icons">
  </picture>
</p>
<p align="center"><em>Screenshots use sample data.</em></p>

Top Frame merges three open-source menu bar apps into one lean native-feeling tool and adds a lot on top:

| Idea | From | In Top Frame |
| --- | --- | --- |
| A calm menu bar that hides icons until you ask | [Dimble](https://github.com/fif7y/dimble) | **Hide**: per-app sections, hotkeys, hover reveal, chevron |
| Network and DNS monitoring at a glance | [PingBar](https://github.com/jedisct1/pingbar) | **Ping**: latency, loss, jitter, DNS, captive portals |
| System monitor in the menu bar | [Stats](https://github.com/exelban/Stats) | **Stats**: CPU, GPU, memory, disks, network, Wi-Fi, battery, sensors |
| A configurable action when you close the lid | [Lidkill](https://github.com/samckaplan/lidkill) | **Lid action**: power off or restart on lid close, countdown, conditions |

A **Keep awake** cup can live in the menu bar too (click it, or press ⌥⌘A), and the Network tab keeps 30 days of data usage. Every Stats module becomes its own menu bar item with a tiny live graph and a value, like Stats. Click one for the dashboard. ⌥⌘P pauses and resumes sampling from anywhere.


## Why it is light

- **The menu bar process never loads a web view.** It is Rust plus AppKit status items. Measured on an M3 Max, macOS 27.2: **21-22 MB physical footprint**, 9 threads, about 2% of one core with three live graph items at a 2 s interval (about 0.3% with a single text item).
- **The dashboard is a second, short-lived process.** Click an item and `topframe --ui popover` starts; close the window and the process, its WebKit helpers and every byte they held are gone. The tray process stays at 21 MB no matter how often you open it. (Open: about 31 MB for the window process plus about 60 MB of WebKit helpers; closed: 0.)
- Sampling is selective: sensors, Wi-Fi, Bluetooth and the process table are only read while the dashboard is open. History lives in fixed-size ring buffers. The heap is trimmed back to the OS after start-up and after every close.
- Status item graphs are 36 px template images drawn in plain Rust (no font, image or chart library), redrawn at most every 6 s; titles update every tick.
- No telemetry, no account. See [Privacy](#privacy).

Details and the measurement method: [docs/RAM.md](docs/RAM.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Install

### Homebrew (recommended)

```bash
brew tap OLLAMA123/top-frame https://github.com/OLLAMA123/top-frame
brew trust ollama123/top-frame
brew install --cask OLLAMA123/top-frame/top-frame
```

Homebrew is the recommended way to install and update Top Frame. Homebrew 7 requires you to trust a third-party tap before it will run its cask, so the `brew trust` line does that once; updates keep working after it. The cask clears the download quarantine in a postflight step, so there is no "Open Anyway" detour. (Homebrew 7 also removed the old `--no-quarantine` flag; if you are on an older version that still supports it, adding it does the same thing.)

### Quick script install

```bash
curl -fsSL https://raw.githubusercontent.com/OLLAMA123/top-frame/main/scripts/install.sh | bash
```

It downloads the latest release, checks its SHA-256, puts Top Frame in Applications, clears the download quarantine and opens it. After that Top Frame keeps itself up to date: it checks every 6 hours and installs new versions on its own while you are not using it (Settings › General). Every release and its notes are in **[CHANGELOG.md](CHANGELOG.md)**.

Or download the latest `.dmg` from [Releases](https://github.com/OLLAMA123/top-frame/releases), drag **Top Frame** to Applications and open it.

### About Gatekeeper

Top Frame is free and open source (GPL-3.0) and **not notarized yet**: notarization needs a $99/year Apple Developer account, which the project does not have. The build is ad-hoc signed, so the first launch may show **"Top Frame is damaged"** or **"cannot be opened"**. That is Gatekeeper's download check, not a problem with the app.

Installing with Homebrew (the cask clears the quarantine attribute) handles it; if you installed another way, run this once:

```bash
xattr -dr com.apple.quarantine "/Applications/Top Frame.app"
```

macOS 26 and later also ask you to allow every app's menu bar items under **System Settings › Menu Bar**. If nothing appears, that is the reason (Settings › Top Frame has a shortcut button).

**Trouble on another Mac?** "Top Frame is damaged" or "cannot be opened" means the download quarantine: use the install command above, or run `xattr -dr com.apple.quarantine "/Applications/Top Frame.app"`. No icons: allow Top Frame under System Settings › Menu Bar, and make room (a full menu bar hides the newest icons). Hiding other apps' icons needs macOS 27; everything else runs on macOS 12 or later, Apple silicon or Intel.

Automatic updates replace the app in place, so an existing copy may still be named `Barwatch.app` in Finder. Run the installer above to switch to `Top Frame.app`. If you move the app manually, toggle **Launch at login** off and back on to refresh its path.

Optional, to set up the `topframe` command in a terminal (the executable inside the app is still named `barwatch`, so older symlinks keep working):

```bash
ln -sf "/Applications/Top Frame.app/Contents/MacOS/barwatch" /opt/homebrew/bin/topframe
```

Maintainers: run **Actions › Release › Run workflow** (or push a `v*` tag) to build the universal `.dmg` and attach it to a GitHub release.

Build from source:

```bash
git clone https://github.com/OLLAMA123/top-frame && cd top-frame
npm install && npm run tauri build      # needs Rust (rustup) and Xcode command line tools
```

## Features

### Stats (menu bar monitor)

- **CPU**: total, user / system / idle, per core grouped into efficiency and performance cores, load average, uptime, temperature, top processes.
- **Memory**: App / Wired / Compressed / Cached / Free exactly as Activity Monitor counts them, swap, pressure level, top processes.
- **GPU**: utilization (and temperature where the Mac exposes a GPU sensor).
- **Disks**: every volume with usage bars, read / write speed, SMART health, top disk-activity processes.
- **Network**: download / upload speed with history, usage today and since launch, interface and addresses, optional public IP, **Wi-Fi** on/off switch, signal quality, noise, link speed, channel and band (the network name needs a one-time Location Services permission: click **Show name**), top network processes.
- **Battery**: level, state, time left, power draw, charger wattage, maximum capacity, cycles, temperature, top energy users. **Cycle care** adds the exact cycle count against the pack's rated life, an estimate of the cycles avoided by running from the adapter (from the controller's accumulated system energy), the measured AC energy behind it, and a 30-day projection assuming 8 hours a day on the adapter. The totals persist in `battery_cycles.json`; only observed time on AC counts.
- **Sensors**: grouped temperatures (CPU cores, SSD, battery, power management) with a "show all" list. **Bluetooth** peripheral batteries. **Clocks** for any time zones.
- **Menu bar widgets** per module: history bars, history line, bar, ring, pie or number only, and a global **Numbers only** switch (also in the right-click menu) for just the percentages. Choose modules, order and labels. One item per module or a single combined item.
- **Date** (weekday and date, week number in the tooltip), **Today** (data moved today), **Load average** and a **Privacy indicator** that shows ● CAM or ● MIC only while the camera or microphone is in use. Separator opacity and a 12-hour clock.
- **Dashboard**: **Simple** view (large or compact number tiles that turn orange or red when high, no graphs; click one for its details, or copy them all as text) or **Detailed** cards; pick the tiles and cards in Settings › Dashboard.

### Ping (network monitor)

- ICMP latency to up to four hosts, **no root needed**; optional `tcp:host:443` probes for hosts that drop ping.
- Packet loss, jitter, min / avg / max, a quality grade, a sparkline with loss marks. Loss is **passive** (regular probes) or **active** (short bursts, like PingBar).
- Latency of your DNS resolvers plus 1.1.1.1 / 8.8.8.8 / 9.9.9.9. **One-click DNS** presets (Cloudflare, Google, Quad9, 114DNS, **dnscrypt-proxy**), custom servers, flush cache.
- **Captive portal** detection with an "Open login" button and optional DNS auto-revert.
- **Outage log** that survives restarts, a warning marker in the menu bar above your latency threshold.
- **Status dot** (PingBar-style): the centre colour is latency against your warn threshold and the ring is packet loss, with amber and red loss thresholds. The ring stays grey until enough probes are in; the centre is purple behind a captive portal and grey when offline.
- The right-click menu can show a **Ping graph** (sparkline with avg, min and max) and a **Loss** row; choose which items it shows.

### Hide (menu bar manager)

macOS 27 only. **Experimental**: see [limits](#limits-and-honest-notes).

- Three sections like Dimble: **Visible** (never hidden), **Hidden** (back on a reveal) and **Always hidden** (only on "reveal all"), assigned per app, plus the system items that stay visible.
- Reveal with the **chevron** (click: reveal or hide, double-click: everything), **⌥⌘,** and **⌃⌥⌘,**, **hover** in the right part of the menu bar, or the menu. Hide again after a delay or when you click elsewhere.
- Middle click can reveal everything, Always hidden included. Icons hide again after 1 s or 2 s.
- Nine chevron styles, including grid, panel and two dots. Experimental tighter icon spacing.

### More than the originals

Alerts (CPU, memory pressure, swap, disk space, battery and charge level, temperature, thermal throttling, latency, loss, outage, captive portal, daily data cap, Wi-Fi or VPN change, break reminders; quiet hours) · **keep awake** · **timer** with menu bar countdown · **speed test** (Apple `networkQuality`) · **traceroute** · Wi-Fi on / off · per-process network and energy · diagnostics report · settings export, import and reset · update check · Dock icon option · launch at login · a **command line and `topframe://` URLs** for Shortcuts, Raycast or BetterTouchTool:

```bash
topframe toggle | hide | reveal | reveal-all | open | settings
topframe awake on | off          topframe timer 25 | stop
topframe charge 80 | off | full  (battery charge limit)
topframe pause | resume | status | stats | quit
topframe pomodoro [work [break [rounds]]] | off   (e.g. topframe pomodoro 25 5 4)
topframe search <text>           topframe separator add | remove
open "topframe://toggle"         open "topframe://timer?minutes=25"
```

Any web page can open a `topframe://` link, so links cannot arm the lid action or change the charge limit (disarming, skipping and cancelling work); use the menu or the command line for those.

### Keep awake (Amphetamine-style)

- Sessions of any length up to 24 h, until a clock time (type `18:30`) or open-ended, from the dashboard, the menu (**Keep awake for…**), `topframe awake 30` or `topframe://awake?minutes=30`.
- Option to let the display sleep while the Mac stays awake; notifications when a session starts or ends; start a session at launch.
- **Triggers**: stay awake while on the power adapter, while the battery is above a level, while the CPU is busy, while chosen apps run, on chosen Wi-Fi networks, while an external display is connected, while a download or upload runs (held a minute after it slows), during a call (camera or microphone in use), while audio plays, or on a weekly schedule (days and hours; overnight windows work). Stopping by hand pauses the trigger until its condition clears. The dashboard says which trigger keeps the Mac awake.
- **AI agents**: stays awake while Claude Code, OpenCode, Kilo Code, Codex, Gemini CLI, Aider (or any command you list) is working, and lets the Mac sleep once it is done. "Working" is output in its terminal (they all animate a spinner while busy) or 2% CPU or more from the agent and everything it started (builds, tests); "done" is quiet for 1-30 minutes. Then a notification ("Claude Code finished"), and optionally the display or the whole Mac goes to sleep. Agents can keep working with the lid closed (power helper). The screen may sleep while an agent works. One process scan every 5 s, in-process (no `pgrep`), about 2 ms.
- **End on low battery**, countdown, and session count / time since launch.

### Power bank mode (charge a phone in a bag)

- One switch for charging a phone from the Mac while it sits lid-closed in a bag: the Mac stays awake with the lid shut (the USB ports keep power), the screen sleeps, and macOS Low Power Mode goes on.
- It quiets Top Frame itself too: network probes, icon scans and process scans stop, its windows close, and the sampler reads only the battery and CPU temperature, so it adds as little heat as it can. The lid action is held off so a closed lid charges instead of powering off.
- Stops on its own at a battery floor you choose (15% by default, 0 = never) or when the CPU reaches 85 °C (configurable, 0 = never), so the Mac is never run flat or cooked in a bag. Saved settings are untouched and Low Power Mode is put back when it stops.
- Settings › Power bank, the tray menu, the dashboard's Keep awake card, or `topframe powerbank on|off`. Low Power Mode needs the power helper (`topframe helper install` updates it).

### Charge limit (from AlDente)

- Stop charging at 80, 85, 90 or 95% (Tools tab, or `topframe charge 80`), or charge to 100% once before a trip (`topframe charge full`).
- Uses macOS's own charge limit (macOS 26.4 or later on Mac laptops): recent firmware dropped the SMC keys AlDente-style tools write, and the limit now lives in macOS's power daemon. So it holds while the Mac sleeps and while Top Frame is not running, and needs no administrator password or helper. The private framework is only loaded by a short-lived child process, never by the menu bar process.

### Lid action (from Lidkill)

- Arm it from the menu bar (**Lid Action**), Settings › Lid action, the dashboard's Tools tab or `topframe lid on` (`lid 60` for an hour, `lid off`, `lid skip`, `lid cancel`, `lid status`).
- While armed, closing the lid powers the Mac off, restarts it, or does a hard shut down / hard restart (no app save prompts).
- The lid must stay shut for the delay (0-60 s); opening it cancels. Cancel a countdown from the menu, or skip the next close.
- Only on battery or only on the adapter, ignore while an external display is connected, notification, dry run, presets (Default, Safe, Desk, Guard, Battery), activity log.
- Lid events come straight from IOKit (no polling), and the lid and conditions are checked again at the moment of action.
- The first arm asks for the administrator password once: it installs a small root helper that switches sleep off (so the Mac stays on with the lid shut) and runs only the allow-listed actions. From then on the lid action arms itself every time Top Frame starts, with no password and a notification; disarm it from the menu, or remove the helper to stop that. Disarming needs no password; sleep comes back when nothing needs it, when Top Frame quits or if it crashes. Optional hook script (off by default): runs a script of yours, as you and never as administrator, right before the action, with a 1-30 s limit and ownership/permission checks before every run.
- Also from Lidkill: **cut power** (`halt -nq`, no disk flush), keep counting when the lid reopens (option), notification sound, **Lid Page** (a website with the countdown and Cancel, locked to that site), **preview countdown**, **lid test** (`topframe lid test 30`, logs only) and a **diagnostic report** (`topframe lid report`). Everything stays off until you arm it.

### Newer extras

- Dashboard opens on the card of the menu bar item you clicked; `⌘1`–`⌘4` switch tabs, `⌘,` opens Settings, `Esc` closes.
- The dashboard is always solid: the Liquid Glass and frosted materials were removed in 0.9 (about 200 MB more graphics memory while open).
- **Power & fans** (Stats' Sensors): fan speeds, Mac power draw, adapter / battery / GPU watts, voltages, currents, CPU cluster and GPU clocks. Menu bar modules **Power draw** and **Fan speed** read three SMC keys per tick and cost no measurable CPU.
- **Extras** (Dimble): app launchers with the app's icon, Shortcut buttons, separators, AirDrop and Lock screen items. `topframe layout [set JSON|FILE]`, `topframe move <app> visible|hidden|always-hidden`, `topframe://move?icon=X&to=hidden`.
- **Quit** a process from the Processes tab (asks twice).
- **Sleep display** and **Sleep Mac** buttons.
- Temperature in °C or °F, network speeds in bytes or bits.
- **Speed test** measures download and upload one after the other, shows latency while each runs, grades bufferbloat (A+ to F), and explains what limits you: the Wi-Fi link (compared with its link speed, signal and band), the internet line, or latency under load. History of recent results, and click-to-copy for IP addresses.
- **Data usage per app**: today, 7 or 30 days, from `nettop`'s per-connection counters every 5 s while traffic flows and once a minute when idle (about 20 ms of CPU each; the system's own per-socket statistics need an Apple-private entitlement). Helpers count for their app (Chrome's helpers as Chrome, WebKit's networking process as Safari). Local (loopback) traffic is ignored; connections that open and close between two readings show as "Other". Export it as CSV, or a full snapshot as JSON, to Downloads.

### Tools

- **Pomodoro**: work and break rounds with notifications, from the dashboard, the command palette or `topframe pomodoro`. The timer sound can be switched off.
- **Mac toolbox**: toggle Dark Mode, desktop icons and hidden files in Finder; restart Finder or the Dock; start the screen saver; mute the microphone; eject all external disks; Time Machine status.
- **Now Playing**: track and artist from Music or Spotify, with play/pause, next and previous. It never launches either app.
- **Network tools**: port check (TCP connect time), DNS lookup (addresses and time) and a Wake-on-LAN magic packet. The Network tab shows the router (default gateway) and an active VPN.
- **Sensors** shows the macOS thermal state and Low Power Mode. **Processes** can filter by name.
- **Command palette** (⌘K) has aliases (`bt`, `wifi`, `dns`, `vpn`…), lists the most-used commands first, and press **?** in the dashboard for the keyboard shortcut cheat sheet.
- An optional **beta update channel** installs pre-releases.

## Themes

Settings › Appearance has 23 themes: System, Graphite, High Contrast, Midnight, Nord, Dracula, Solarized Light, Solarized Dark, Catppuccin Latte, Catppuccin Mocha, Tokyo Night, Gruvbox, Rosé Pine, Monokai, Ocean, Forest, Sunset, Paper, Candy Cane, Snowfall, Evergreen, Midnight Gold and String Lights. Each one recolours the dashboard and settings (cards, rings, graphs and chips). The command palette has a `Theme: …` command for each one.

- **Appearance**: follow the Mac, or force Light or Dark for Top Frame's windows.
- **Accent colour**: the theme's default, nine swatches, or any colour.
- **Text size** (90–125%) and a **compact** density.
- **Custom themes**: export the current colours as JSON, edit them, and apply them in the same pane, on top of any theme.
- **Christmas lights**: a string of twinkling bulbs across the top of the window, off by default.

## Feature parity

Legend: ✅ done, 🟡 partly, ❌ not implemented.

<details>
<summary><b>Dimble</b></summary>

| Dimble feature | Top Frame |
| --- | --- |
| Hide and reveal menu bar icons on macOS 27 | ✅ same system mechanism |
| Visible / Hidden / Always hidden sections | ✅ per app |
| Layout editor with app icons and drag and drop | ✅ three sections with app icons; drag, the › button or ← → |
| Reveal: hotkeys ⌥⌘, and ⌃⌥⌘, | ✅ |
| Reveal on hover with delay | ✅ |
| Reveal by clicking empty menu bar space, middle click | ✅ both (empty-space click is opt-in; clicks that open a menu or hit an icon are ignored) |
| Auto-hide after a delay or on click elsewhere | ✅ |
| Animation styles (instant, smooth, fade) | ❌ macOS' own animation |
| Panel or row with hidden icons, type to find | 🟡 type-to-find list of menu bar apps (Tools tab); picking one reveals its icon |
| Search the menu bar (⌥⌘K) | 🟡 ⌥⌘K opens that finder |
| Keep Live Activities | ❌ |
| Shortcuts actions, `dimble://` links | ✅ CLI and `topframe://` links incl. `layout` get / set and `move` (use them from Shortcuts with "Open URLs" or "Run Shell Script") |
| Per-display behavior | ❌ |
| Built-in replacements (media, AirDrop, camera pill, focus...) | 🟡 AirDrop, Lock screen, Shortcut buttons, keep-awake and timer, Now Playing (Music, Spotify), a ● CAM / MIC privacy indicator (text, not a notch pill); no Focus (private API) |
| Separators, app launchers | ✅ |
| Menu bar icon styles | ✅ nine chevron styles |
| Tighter icon spacing | 🟡 experimental, with a "Restart menu bar" button to apply it to the system's icons |
| Update checks | ✅ daily check with a notification (can be switched off), plus a one-line installer |
</details>

<details>
<summary><b>PingBar</b></summary>

| PingBar feature | Top Frame |
| --- | --- |
| Latency in the menu bar, loss ring | ✅ ring widget and a status dot (centre: latency, ring: loss) |
| Packet loss passive / active, window, thresholds | ✅ |
| Sparkline with avg / min / max | ✅ plus jitter and grade |
| Interface addresses, DNS resolvers | ✅ plus resolver latency |
| One-click DNS presets incl. dnscrypt-proxy | ✅ plus custom servers and flush |
| Captive portal detection, DNS auto-revert | ✅ |
| Preferences (interval, host, thresholds, login item) | ✅ |
| HTTP HEAD probes of a URL | ✅ `https://` targets: time to first byte of a HEAD reply, 5xx counts as down |
</details>

<details>
<summary><b>Stats</b></summary>

| Stats feature | Top Frame |
| --- | --- |
| CPU (usage, split, cores, load, uptime, top processes) | ✅ |
| CPU frequency | ✅ per cluster, plus GPU clock (IOReport, no privileges) |
| GPU utilization | ✅ |
| Memory (breakdown, swap, pressure, top processes) | ✅ |
| Disk (usage, I/O, SMART, top processes) | ✅ |
| Network (speed, totals, Wi-Fi, public IP, top processes) | ✅ |
| Battery (health, cycles, power, adapter, top energy) | ✅ |
| Sensors: temperatures | ✅ |
| Sensors: voltage, power, fans | ✅ SMC + IOReport, menu bar modules for power and fans |
| Fan control | ❌ needs a root helper writing the SMC (unmaintained in Stats too) |
| Bluetooth device batteries | 🟡 Apple HID peripherals |
| Multiple time zone clock | ✅ |
| Widgets: mini, line, bar, pie, text, speed, battery | ✅ bars, line, gauge, ring, pie, text (monochrome) |
| Notifications and thresholds | ✅ |
| Update interval, Dock icon, launch at login | ✅ |
| Remote dashboard, macOS desktop widgets | ❌ by design: no account, no server |
</details>

## Privacy

Everything stays on your Mac. The only traffic Top Frame generates:

- ICMP / TCP probes and DNS queries to the hosts and resolvers you configure (defaults 1.1.1.1, 8.8.8.8, 9.9.9.9 and your system resolver);
- an HTTP request to `captive.apple.com` once a minute for portal detection (switch off in Settings);
- `api.ipify.org` every 10 minutes **only if** you turn on "Show public IP";
- `api.github.com` **only when** you press "Check for updates".

Changing DNS or flushing the cache goes through macOS's own administrator dialog. Top Frame never stores a password. The tray and UI processes talk over a Unix socket (mode 0600) in your per-user temp folder.

The optional root helper is installed only when you explicitly enable Lid Action or Power Bank mode, and it is never required for monitoring, ping or icon hiding.

## Limits and honest notes

- **Hiding uses a private macOS 27 API** (`MenuBarClientCore` assessment mode, the same mechanism Dimble relies on). The call is accepted on macOS 27.2.1 and the Hidden / Revealed / All switching works, but the author could not look at the screen while developing (no screen-recording or accessibility access), so the visual result, including whether Top Frame's own items stay visible while others are hidden, is **unverified**. Hotkeys, `topframe reveal` and `topframe://reveal-all` always work even if the icons are gone. Apple may change the API in any point release, and it cannot be offered on older systems (the old "push icons off screen" trick no longer works on macOS 27). Hiding can only work per app, as in Dimble. Run from a bundled `.app`: an unbundled dev binary has no bundle id and hides its own items too.
- Some Control Center extras (AirDrop, Focus, a running timer) are removed by macOS itself while hiding is active and return when it ends.
- Notifications are delivered with `osascript`, so macOS attributes them to *Script Editor*.
- Wi-Fi network names need a one-time Location Services permission (macOS rule); Top Frame never reads your location. Fan control is not offered. On macOS 27 the CPU / Neural Engine / DRAM energy counters read zero for apps; GPU power and all clocks work.
- Apple Silicon first. Release builds are universal but only tested on arm64. Not notarized yet.
- Menu bar space is finite: macOS silently drops items that do not fit. Show fewer modules or use the Hide feature.

## Roadmap

| Release | Theme | What lands |
| --- | --- | --- |
| **0.17** | Christmas | Candy Cane, Snowfall, Evergreen and Midnight Gold themes, plus a small batch of fixes. |
| **Big ideas** | Next | Modes, a local system DVR, Shortcuts/URL automation and a read-only MCP server. No dates; shipped when they are good. |
| **1.0** | Platform | Menu bar folders, an xbar/SwiftBar-compatible plugin runtime and an agent bridge. |

The big one is **1.0**: folders for the menu bar, plugins that already exist, and a local MCP bridge so agents can ask your Mac how it is doing. The ideas in between have no version numbers yet. Principles, scope and the parking lot: **[ROADMAP.md](ROADMAP.md)**.

## Development

```bash
cargo test --manifest-path src-tauri/Cargo.toml --features custom-protocol
cargo run  --manifest-path src-tauri/Cargo.toml --features custom-protocol          # tray process
TOPFRAME_DEBUG=1 cargo run ... -- --show                                           # + settings, logs status items
python3 -m http.server -d ui 8000   # then open http://localhost:8000/#mock to design the UI with fake data
```

See [CONTRIBUTING.md](CONTRIBUTING.md). `scripts/measure-ram.sh` reproduces the memory numbers above.

## FAQ

**How do I hide menu bar icons on a Mac for free?** Install Top Frame, open Settings › Hide icons, switch hiding on and drag each app into Visible, Hidden or Always hidden. Reveal with the chevron, ⌥⌘, or the command palette (⌘K). Needs macOS 27.

**Is Top Frame a Bartender or Ice alternative?** For hiding icons, yes: per-app sections, hotkeys, hover reveal and auto-hide. It also replaces a system monitor (like Stats or iStat Menus), a ping and DNS monitor (like PingBar), a keep-awake app (like Amphetamine) and a charge limiter (like AlDente).

**How much memory and battery does it use?** About 21 MB and roughly 2% of one core with three live graphs in the menu bar. The dashboard is a separate process that exits when you close it. See [docs/RAM.md](docs/RAM.md).

**Does it work on Apple Silicon and Intel?** Yes, every release is a universal app. Monitoring works on macOS 12 and later; hiding icons needs macOS 27.

**Does it collect data?** No. No telemetry and no account. The only traffic is the probes, checks and downloads listed under [Privacy](#privacy).

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). Top Frame contains no code from Dimble (GPL-3.0), PingBar (MIT) or Stats (MIT); it reimplements their ideas in Rust. Thanks to their authors.

Top Frame was called **Barwatch** until 0.14.1. The old `barwatch://` links, `barwatch` command symlinks, `BARWATCH_LID_*` variables and `github.com/OLLAMA123/barwatch` links keep working.
