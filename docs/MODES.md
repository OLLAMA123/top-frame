# Modes — gaming, work, meeting, battery

A design sketch for named, one-click modes that reconfigure Top Frame (and a few system knobs) and
are trivially undone. Nothing here is implemented yet; it is a plan to argue with.

Written: 2026-12-08, for the 0.17 cycle. Related: `ROADMAP.md`, `ARCHITECTURE.md`.

## The idea in one line

A **mode** is a named bundle of settings that Top Frame applies when you switch it on and puts back
exactly as it was when you switch it off — like power bank mode, generalised.

Gaming mode quiets monitoring, clears the menu bar and turns Low Power Mode off. Work mode keeps the
clock, ping and your build agent awake. Meeting mode makes the bar clean for a screen share. Battery
saver mode turns on Low Power Mode and stops the probes. One switch each, and leaving restores
everything.

## Principles

- **Overlay, never overwrite.** A mode is applied at runtime. It never rewrites your saved settings
  and it restores the previous values on exit. This is exactly how `powerbank_set` already works.
- **One mode at a time.** Two modes fighting over Low Power Mode is a bug factory. v1 keeps a single
  active mode.
- **Precedence is explicit.** Power bank mode and an armed Lid action are safety-critical and win.
  A mode never cancels them. Order: **power bank > armed lid action > active mode > normal**.
- **The app's footprint is the lever, not other apps' memory.** A mode can free Top Frame's own
  memory (close the dashboard, stop keeping it warm). It cannot "optimise RAM" for other apps. Be
  honest about that in the UI (see Memory below).
- **Surprise-free.** Auto-entering a mode notifies with an undo, like the lid countdown, or waits a
  few seconds. A mode must never silently change your Mac under you.
- **Offline, local, one helper.** No new daemon. Any system change goes through the existing root
  power helper, whose command allow-list we extend deliberately.

## What a mode can change

Each mode is a set of *channels*. A channel the mode does not mention is left alone.

| Channel | Examples | Notes |
| --- | --- | --- |
| **Appearance** | theme, accent, text size, density | 0.16.0 already has themes and density |
| **Menu bar** | which modules show, `items`/`single`, text-only, interval, 12 h, separators | a mode can leave one clean item |
| **Hiding icons** | on/off, which apps are visible / hidden / always hidden, hover, click-away, chevron | reuses the existing hide sections |
| **Monitoring cost** | one dial: `normal` / `reduced` / `minimal` | maps onto the sampler's per-field gates (see below) |
| **Alerts** | on / muted / only-critical | quiet hours already exist; this is a manual layer |
| **Keep awake** | on/off, triggers, lid keep-awake, timer, floors | reuses the awake machinery and its triggers |
| **System (helper)** | Low Power Mode, `disablesleep`, display-sleep seconds | `lowpowermode 0|1`, `nosleep`/`sleep` already exist |
| **Feedback / sys** | keyboard backlight? no — not portable. Skip private APIs. | keep to what we can do |
| **Toolbox toggles** | Dark Mode, desktop icons, Finder hidden files, mute mic, screen saver, eject disks | all reversible; 0.16.0 toolbox already does these |
| **Other apps** | hide every other app (“Hide Others”, ⌥⌘H); optionally minimise their windows; quit a named list | hiding and minimising are free and reversible; quitting is not — opt-in |
| **Optional, off by default** | quit a named list of apps; run `purge` | see Risks — never on by default |

Deliberately **not** in a mode: the battery charge limit (consequential and system-wide), the lid
action (safety), and anything needing a private API.

### The monitoring dial

The sampler already gates each piece of work behind a flag — `battery`, `temps`, `wifi`, `ifaces`,
`detail`, `net_apps`, `sensors`, `disk`, `privacy` — and power bank mode already forces a `quiet`
state that switches most of them off and slows the tick to ≥10 s. Generalise that:

- `normal` — exactly today's behaviour.
- `reduced` — pause the active ping bursts, DNS, captive and public-IP probes; keep passive loss;
  battery interval to 30 s.
- `minimal` — everything `power bank quiet` does: no probes, no icon scan, no process scan, no
  history, sampler ≥10 s. (This is the most common mode setting, so it is the least new code.)

`effective_quiet(st)` returns the strictest of { mode, power bank } so the two never conflict.

## The modes

Concrete first drafts. Every row is a *default*; each is editable.

### Gaming

- **Appearance:** dark, compact, small text.
- **Menu bar:** CPU, GPU, memory, temperature only.
- **Hiding icons:** on; reveal on hover; tuck the rest away.
- **Monitoring:** `minimal`.
- **Alerts:** muted except thermal.
- **Keep awake:** display awake (don't sleep mid-game); no agent trigger.
- **System:** Low Power Mode **off** (it throttles); `disablesleep` on.
- **Other apps:** **hide every other app** so the game has the screen (macOS “Hide Others”; bring them
  back with one click, or when the mode ends). Optionally **minimise their windows** instead, if you
  would rather keep them in the Dock.
- **Quit (opt-in):** a list of apps you name (e.g. Dropbox, Chrome) get a *polite quit* — Top Frame
  asks them to close, never force-kills — so a game gets real RAM back. Off by default.
- **Auto:** enter when a chosen app runs (e.g. `com.valvesoftware.steam`), exit when it quits.
- **Optional:** warn on thermal `serious` (0.16.0 already knows the thermal state).

### Work

- **Appearance:** your theme, normal density.
- **Menu bar:** clock, timer, ping, CPU, memory, battery.
- **Hiding icons:** tidy — hide social and media, keep work apps visible.
- **Monitoring:** `normal`.
- **Alerts:** on (CPU, memory, network).
- **Keep awake:** agent trigger (builds, Claude Code) with a battery floor, so long jobs never sleep
  the Mac.
- **System:** Low Power Mode off on the adapter, on on battery.
- **Auto:** a weekly schedule (Mon–Fri, 09–18) or when a work app runs.

### Meeting / Present

- **Menu bar:** clock only — a clean bar for a screen share.
- **Hiding icons:** hide everything (hover still reveals for you).
- **Monitoring:** `minimal`; probes paused.
- **Alerts:** muted.
- **Keep awake:** on during the call.
- **System:** display sleep off.
- **Auto:** 0.16.0's new "during calls (camera or microphone)" and "while audio plays" triggers —
  enter when a call starts, leave when it ends. This is the most natural auto-mode of the set.

### Battery saver

- **Appearance:** dark (matches a dimmed screen).
- **Menu bar:** minimal.
- **Monitoring:** `minimal`; battery interval 60 s.
- **Alerts:** only battery-low.
- **Keep awake:** off.
- **System:** Low Power Mode **on**; display sleep 2 min; `disablesleep` off.
- **Auto:** on battery (enter the moment the adapter is unplugged, leave when plugged back in).

### Optional later: Cooldown

A reactive mode, not a user-facing one: when macOS reports thermal state `serious`, drop monitoring
to `minimal` and end keep-awake sessions until it clears. Reuses the 0.16.0 thermal alert.

## Triggers and auto-switching

Modes can be manual or automatic. All triggers read data the app already has; none add a polling
loop of its own.

- **Manual:** menu bar submenu, dashboard switcher, command palette (`⌘K`), optional global
  shortcut, CLI, `topframe://`.
- **App running / frontmost:** bundle-id list (ambient-trigger detection already exists).
- **Power source:** on battery / on adapter.
- **Wi-Fi SSID** (already used by awake triggers).
- **External display** connected.
- **Call active:** camera or microphone in use (0.16.0).
- **Audio playing** (0.16.0).
- **Weekly schedule:** days and hours (0.16.0).
- **Thermal state** `serious` (0.16.0).

**Exiting:** the trigger clears, a timer ends, you switch off, or power bank mode starts (a mode
defers and restores afterwards).

**Auto-entry etiquette:** notify and either wait ~3 s with a cancel or apply at once with an undo.
Never silent.

## Settings, menu bar, CLI, URL

- **Settings › Modes** (new section): each mode with an on/off switch, a one-line summary, an
  "Auto: …" row, and an Edit sheet for the channels. A note that one mode runs at a time.
- **Menu bar:** `Modes ▸` with a checkmark on the active one and "Off".
- **Dashboard:** a small segmented switcher in the header or on the Tools tab.
- **Command palette:** `Mode: Gaming`, `Mode: Work`, `Mode: Off`.
- **CLI:** `topframe mode <name>|off|status|list`.
- **URL:** `topframe://mode?name=gaming`. Because a web page can open it, allow it **only for modes
  whose channels are safe** (appearance, menu bar, hiding, monitoring) and never for a mode that
  changes Low Power Mode, `disablesleep` or quits apps — the same rule that already stops a URL from
  arming the lid or changing the charge limit.

## Data model

Modes are definitions in `settings.json`; the active one is runtime-only.

```jsonc
"modes": {
  "gaming": {
    "name": "Gaming",
    "appearance": { "theme": "midnight", "density": "compact", "text": 95 },
    "bar": ["cpu", "gpu", "temp", "mem"],
    "quiet": "minimal",
    "alerts": "mute",
    "awake": { "on": true, "display": true, "lid": true },
    "system": { "low_power": false, "nosleep": true, "display_sleep_s": 0 },
    "hide": { "on": true, "visible": ["com.apple.Safari"], "always_hidden": [] },
    "toolbox": { "dark_mode": true },
    "quit_apps": [],
    "purge": false,
    "trigger": { "app": ["com.valvesoftware.steam"], "exit": "app_quit" }
  },
  "meeting": { "trigger": { "call": true } },
  "battery":  { "trigger": { "on_battery": true } }
}
```

## Implementation sketch

Small, because most of it already exists.

- **`Settings.modes: BTreeMap<String, Mode>`** where `Mode` mirrors the channels above. Sanitised
  like every other setting.
- **`AppState.mode: Mutex<Option<ActiveMode>>`** where `ActiveMode { id, restore: Vec<(Key, Value)>, entered }`
  keeps the pre-mode values of exactly the fields the mode touches.
- **`mode_set(app, id | off)`** mirrors `powerbank_set`: capture, apply, log; on exit, restore. If
  another mode is active, exit it first. Then call `sync_nosleep`, the awake/LPM paths and the
  sampler as power bank mode already does.
- **Precedence:** one `effective(st)` function computes sleep, Low Power Mode and quiet from
  `powerbank_on(st)`, `lock(&st.lid).armed` and the active mode. One place to read, one place to
  test.
- **Triggers:** lift the awake trigger evaluator into a general conditions pass; modes subscribe to
  the app, power-source, Wi-Fi, display, call, audio and schedule signals it already gathers.
- **UI:** a new `modesGroups()` builder plus a menu-bar submenu and two palette commands.

## Memory — what a mode really does and does not do

Be straight with the user in the UI:

- Top Frame idles around 20 MB. Each open window is a WebKit child, far heavier. The biggest lever a
  mode has over **Top Frame's** memory is `ui_keep_s = 0` (free the dashboard the moment it closes)
  and closing windows — gaming and battery modes should set it.
- **A mode cannot free other apps' RAM.** Optional, off-by-default extras that genuinely help:
  quitting a named list of apps (risks unsaved work — always confirm) and `purge` (a brief system
  stall — bad in a game; off by default).
- **Hiding or minimising other apps frees no memory** — those windows stay in RAM. It is a *focus*
  aid (the game gets the screen), not a memory one. Only the opt-in quit actually frees RAM, which is
  why gaming mode hides by default and quits only a list you name.

## Risks and honest notes

- `purge` and quitting apps are blunt; keep both opt-in, warn plainly, never automatic by surprise.
- Toolbox toggles (Dark Mode, Finder options) change system state; keep the reversible subset and
  always restore on exit.
- Auto-switching can surprise people; notify with undo, and let any trigger be switched off.
- A mode must never mask a safety action: power bank's heat and battery floors and an armed lid
  action always win.

## Effort and milestones

- **v1 — medium.** Four fixed modes (Gaming, Work, Meeting, Battery), manual switching only, all
  channels, full restore, menu bar + CLI + palette. Reuses the power-bank overlay and the sampler
  gates. This is the useful 80%.
- **v2 — medium.** Auto triggers: app, power source, call, schedule, thermal. Notification + undo.
- **v3 — medium/large.** User-edited modes, import/export, per-display behaviour, URL for safe
  modes only.

**Suggested MVP cut for 0.17:** Gaming, Work and Battery saver, manual plus one trigger each (app
running, weekly schedule, on battery), hide-others yes but **no app-quitting**, no purge, no URL.
Small enough to fit beside the power-bank polish already planned for this cycle.

## Open questions

1. **Name:** Modes, Profiles, Scenes or Presets? "Presets" already means lid-action presets.
2. **Should power bank become a mode?** Leaning no — it is safety-critical and should stay its own
   switch. It can still be *listed* among the modes as a shortcut.
3. **One at a time, or layers** (Meeting + Battery)? One at a time for v1; layers later if asked.
4. **Persist the active mode across relaunch?** Leaning no for v1, matching power bank.
5. **Frontmost vs merely running** for the app trigger? Frontmost is more accurate but needs the
   frontmost app; "running" is cheap and already done.
6. **Do modes need per-display behaviour** on multi-monitor Macs? Ties into the per-display roadmap
   item.
