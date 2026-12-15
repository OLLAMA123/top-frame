# Changelog

Every release, newest first. **2.x is the current line**, starting with the first Windows and Linux builds. 1.x
is the macOS-only line (released at the time as 2.0.0–2.4.0 and renumbered). Everything before it is
one block of 0.x releases.

## 2.6.2

### Changed

- **The project lives at `github.com/top-frame/top-frame`.** The repository moved from OLLAMA123's
  account to the `top-frame` organisation. Every address the app hands out now names the new home:
  the update checker, the Homebrew cask, `install.sh`, the `brew tap` lines, the README, the docs
  and the website. `github.com/OLLAMA123/top-frame` still redirects, so copies already installed
  keep updating — this release just stops relying on the redirect.
- **The website moved to `top-frame.github.io/top-frame`.** The first build after the transfer still
  used the old account's host for every stylesheet, image and link, so the pages rendered
  unstyled; they are correct again.
- **The website catches up with every release by itself.** Releases are created by the release
  workflow with `GITHUB_TOKEN`, and GitHub does not let events raised by that token start other
  workflows — so the `release: published` trigger on the Pages workflow never fired, and the site
  kept offering the previous version's download. The Pages build now also runs when the Release
  workflow finishes.

### Note

- Homebrew users can rename their tap, though the old name keeps working through the redirect:
  `brew untap OLLAMA123/top-frame` then
  `brew tap top-frame/top-frame https://github.com/top-frame/top-frame`.

## 2.6.1

### Fixed

- **Automatic updates work again.** 2.6.0 shipped the app under its new internal names, but every
  installed copy checks the old ones before it replaces itself: the ZIP had to contain
  `Barwatch.app`, the bundle ID had to stay `io.github.ollama123.barwatch`, and the executable had
  to stay `Contents/MacOS/barwatch`. A 2.6.0 download failed all three, so 2.5.x reported "the
  downloaded app failed its signature check" and never updated. 2.6.1 restores the three names; the
  app is still Top Frame everywhere you see it, and settings, plugins and the login item keep their
  existing files. **Anyone already on 2.6.0 has to install this one by hand once**: the 2.6.0
  updater looks for the new names and no later release can carry them.
- A failed update now says what actually went wrong — no app inside the download, a different app,
  or the wrong version — instead of blaming the signature for all of them.
- `barwatch://` links work again alongside `topframe://`: 2.6.0 registered `topframe://` twice and
  dropped the old scheme.

### Added

- The build refuses to package an app whose bundle ID, executable or ZIP entry name no longer match
  what installed copies require, and the release workflow checks the finished ZIP, so this cannot
  ship silently again.

## 2.6.0

### Fixed

- Fixed the update checker’s version comparison for padded semantic versions and prereleases.
- Fixed Unix privileged helper writes so the base64 decoder works with both macOS BSD and Linux/GNU
  base64 implementations.
- Removed zero-only duration units and made uptime and timer formatting safe for invalid values.
- Meeting mode's bare menu bar was replaced by the normal icon hiding about a second after the
  meeting started, and any rebuild during it (a settings change, waking the Mac) dropped it. It now
  holds until the meeting ends.
- Moving an app that was not running into Visible did not take effect until a later reveal, so the
  app started hidden and flashed back. Every change to the lists is applied at once now.
- The automatic hide after a reveal no longer closes the menu you opened from a revealed icon: it
  waits while a menu is open, for up to a minute.
- The daily data-limit alert waited 24 hours after the last one, so a limit reached earlier the next
  day stayed silent. It now fires once each day the limit is crossed.
- The dashboard's low-battery level fell back to the keep-awake "end at" level when the battery
  alert was off, and the Battery page's bar used a fixed 20 % and missed a charge-limited Mac
  draining while plugged in. Both use the alert level and the real on-battery state now.
- Sizes just under a unit boundary read `1024 KB` instead of `1.0 MB`.

### Added

- Plugins can describe themselves. Three optional manifest fields — `description`, `guide` and
  `open` — make a plugin friendlier in **Settings › Plugins**: a one-line blurb under its name, a
  **Guide** button that opens the plugin's own README or guide, and an **Open** button that launches
  the thing the plugin drives. When `open` is absent, the first dropdown row that carries an `href`
  is used, so a plugin with a linked menu gets the button for free. All three follow the same rules
  as the dropdown itself — `http(s)`, or the one scheme the plugin declared in `urlScheme` — so the
  button can never open anything a click on the row could not. The same target is reachable from the
  command line with `topframe plugin open <id>`.
- The same plugins can appear on the dashboard. Two switches at the top of **Settings › Plugins**,
  both off by default, add a **Plugins card on the Overview** (each enabled plugin with its Open and
  Guide buttons) and **Plugins rows in the Tools tab** (with Run now beside the other tools). Both
  show only enabled plugins and reuse the Settings targets, so nothing new can be opened from them.
  **Manage plugins** on either one opens this page.
- **Settings › Hide icons** keeps the apps you sorted that are not running in the layout editor,
  dimmed, so a quit app can still be moved between sections, and a **×** forgets it.
- A filter box above the layout editor once it holds more than eight apps.
- `topframe move <app> forget` takes an app out of every section.

### Changed

- The Settings sidebar is grouped: the everyday sections first, then Power, Monitoring and More.
- **Hide icons** is shorter: Hide now / Reveal / Reveal all sit at the top, the experimental note is
  one line, and the two rarely used click options moved under **Show advanced settings**.
- The Input Monitoring hint sits in the Reveal group, next to the options that need it.
- The Network tab's ping badge follows your packet-loss levels: it no longer says Good while the
  menu bar warns about loss.

## 2.5.4

### Fixed

- A plugin set to `render: "menu-bar"` (or `"both"`) drew nothing in the menu bar: the status
  item was created but never placed, so the only sign of the plugin was an empty gap next to Top
  Frame's own CPU, memory and ping items. The item is now created the way macOS expects — before
  Top Frame's built-ins, and with icon hiding lifted for the moment it is made — so its first
  output line shows in both light and dark menu bars, clipped to the item's width, and clicking it
  opens the plugin's dropdown rows. A plugin title that is only whitespace is treated as empty
  instead of producing an invisible item.
- Plugin menu-bar items are only rebuilt when what they draw actually changes. Run timings and
  other non-visual fields no longer count as a change, so the items are not torn down and
  re-created on every refresh (which also moved them under the overflow chevron).
- `topframe move` now accepts a plugin's id or name as well as an application, so
  `topframe move <plugin> visible` brings a plugin's own menu bar item into the visible section.
  Only that one item is removed and re-created — Top Frame's built-in items are left alone — and
  disabling it or pointing it somewhere other than `visible` is reported instead of silently
  doing nothing.

## 2.5.3

### Fixed

- Restore folder creation, renaming and layout saving with in-app dialogs that work in the macOS webview.
- Apply Alerts, quiet hours and Meeting mode settings consistently to notifications.
- Checkpoint daily network totals on graceful quit and avoid redundant daily disk-health checks.
- Verify the latest published download assets before building the website and check the Homebrew cask checksum in CI.
- Update plugin, privacy, theme and installation guidance.

## 2.5.2

### Fixed

- The developer guide, as `topframe guide` prints it, still told you to "put its binary on `PATH`" in
  the reference table and to install it "on PATH" in the checklist. The generated bridge does not
  search `PATH`: it looks in `/usr/local/bin`, `/opt/homebrew/bin` and `~/.local/bin`, and nowhere
  else. The table and both checklists name those three now, so a binary in `~/bin` is explained
  instead of silently not found. `TOP-BAR-COMPATIBLE.md` said the same and is fixed too.
- The sample data the settings screenshots are taken from showed a 96 W charger with an 18.4 W
  system draw while the pack took 38.6 W, and 27.1 hours on AC against a 6.6 h/day average over 41
  days. Neither adds up; the sample now reads 58.4 W in (18.4 + 38.6 + loss) and 266.2 h over 40
  logged days, so every figure divides out of the others.

## 2.5.1

### Fixed

- The Charge group called the pack's own power flow "System power", so a Mac on the charger holding
  the charge limit read "System power 0.0 W" next to a 60 W charger and a 60 W "headroom". System
  power is now the Mac's whole draw from the SMC, the headroom is measured against that, and the
  pack's flow is labelled for what it is: "Battery charging at" or "Battery draw", and it is left
  out when the pack is neither charging nor discharging.
- The pack temperature comes from the battery temperature sensor when macOS does not publish one on
  the battery itself, instead of the row going missing.
- Plugins that shell out to `curl` could not run at all: the sandbox's read list left out
  `/private/etc/ssl`, so curl died loading `openssl.cnf` before it ever reached the network. The
  system TLS config is readable now, which is what the network permission has been promising.
- `2>/dev/null` failed with "Operation not permitted" in every plugin, because only the cache
  directory was writable. `/dev/null` is writable now, so the usual shell idiom works.
- The sandbox test that was supposed to prove the network permission blocks a plugin only proved
  that curl had failed to start: it grepped for "Operation not permitted" and got it from the TLS
  loader, not from the socket. It now runs a loopback server the test owns, asserts a plugin
  without the permission never reaches it, and a plugin with it gets the server's reply.

## 2.5.0 — the battery

**The battery is the whole of 2.5: one page with the charge, the health, what charging gently saved
and the time on AC, and the numbers behind each of them.**

### Added

- Settings → Battery is now the full account of the pack — five groups instead of three.
  **Charge** adds the charger's headroom over what the Mac is drawing, the charge or drain rate
  macOS's minutes imply, how long a top-up to 80% or a stretch to empty takes at that rate, and the
  watt-hours still needed to fill the pack. **Health** adds the rated charge cycles used so far with
  a bar for it, the cycles left of the rated life, and which voltage the wear figures were computed
  with.
- **Saved by charging gently** opens out the estimate the Overview only summed up: the band's low
  and high ends, the wear avoided, the calendar wear a high charge costs, today's saving, and the
  projected rate per 30 days.
- **Time on AC** lists the measured hours on AC, the daily average over the days that logged
  samples, the average watts while on AC, the energy logged, how long it has been tracked, and how
  many samples and counter resets the figures rest on.
- The pack now reports the rated voltage it itself holds when macOS exposes it, so the wear model
  uses the real figure instead of a nominal 11.4 V, and says which one it used.
- The dashboard's Battery card drops to what a glance needs — charge, status, time, power,
  temperature — and points at the page for the rest.

The three groups this replaces shipped in 2.4.0; 2.5.0 is that page opened out, and the card that
duplicated it cut back to the glance.

### Also fixed

- The charge limit controls no longer repeat the active limit twice.
- Menu bar: running background helpers and Apple app-owned items stay in the allowlist when hiding
  other apps, so picking one icon no longer hides unrelated ones. Folder members stay hidden even
  when an older layout listed them as visible. Settings saves are serialized, so an older slow save
  cannot overwrite a newer change. Explicitly hidden apps appear in command search.
- A macOS-only interface test is no longer compiled on Windows and Linux.

The macOS 27 hiding backend uses a private allowlist API. Items without identifiable bundle IDs
may still disappear, newly launched items can briefly disappear before the next scan, and Always
hidden items can briefly appear when macOS needs to restore other icons. This needs verification
on macOS 27; the changes do not guarantee behavior for every menu bar item.

## 2.3.0 – 2.4.1 — Full Frame

**The VPN, from a menu bar stat to a dashboard card, with every fix in between.** Six builds — the
stat, the move to the dashboard, and the fixes each one needed — rolled into the version to install.

### Added

- The `VPN` menu bar module: `ON` with the exit country code while a tunnel carries the default
  route, `OFF` when none does. The tooltip names the interface, its address and the approximate city.
- The VPN card in the dashboard Overview, right after Network: the state, the interface, the tunnel
  address, the exit location, the public IP, the tunnel's MTU and how long it has been connected.
  All of it comes from data already read — the address and MTU from the interface list, the city and
  public IP from the lookup that already ran — so the card costs no new requests and no new
  permissions.
- Settings › Network › VPN exit location (on by default): while a tunnel is up and the VPN stat or the
  dashboard is visible, asks ipinfo.io for the approximate city and country every 15 minutes. The
  value is dropped when the tunnel ends.

### Changed

- The VPN is on the dashboard by default, not in the menu bar. The module still exists for anyone who
  adds it, and the simple view's default numbers include `VPN`.

### Fixed

- The VPN module showed `OFF` on every Mac: the tunnel list was read only when the VPN alert was on,
  so the stat had nothing to draw.
- The card could say `Off` with a tunnel up, because the snapshot only carried the tunnels when the
  dashboard's heavy sampling ran. They are read on every sample now, so the card, the number and
  `topframe status` all agree with the system — under Battery Saver, Cooldown and power bank mode
  too.
- The dashboard could freeze on "Starting…" and the menu bar stop updating after the card shipped:
  the reply and the sampler each waited on a lock the other held. Every lock is now read and released
  before the reply is built, and the sampler uses `try_lock` so it can never be parked.
- The VPN card's MTU row now actually appears, read once per interface in the host's byte order
  (`utun4` reads 1420, `en0` 1500).
- The uptime row tolerates a missing number instead of waiting for one.

There are more fixes in this run than fit here — the exit lookup that only ran while the dashboard
was open, the card's misleading hint, and the rest. The full list is in the
[release history](https://github.com/OLLAMA123/top-frame/releases).

2.4.0 was withdrawn (marked prerelease, then superseded by the build after it); nothing else changed.
The battery page that shipped beside all this grew into 2.5.0, and is told there.

## 2.2.0

**Scheduled power.** Power off or restart at a clock time, like the lid action but on a schedule.

### Added

- Settings › Scheduled power, the menu bar submenu, and `topframe schedule …`: a local time, an action
  (power off or restart), and a repeat (every day, weekdays, weekends, once).
- The action goes through the same power helper as the lid action: one password the first time, none after.
- A warning countdown before the action, with Cancel in the menu, so a restart that was not meant can be stopped.
- `Skip next` steps over one occurrence without turning the schedule off.
- A missed time (the Mac was asleep or Top Frame was closed) is logged and skipped, never run late. `Once`
  switches itself off after it runs, is skipped or is missed.
- Dry run logs and notifies instead of powering off.
- Schedule state is kept in `schedule-state.json`: an occurrence cannot fire twice, and a `once` schedule
  cannot be re-armed by a restart.

### Changed

- While a schedule countdown is running, automatic updates wait for it to finish or be cancelled.

## 2.1.6

**Small fixes.** The last findings from the 2.1.3 audit.

### Fixed

- The menu bar socket is owner-only from the moment it is created, not a moment later.
- Installing a plugin from a file checks its size before reading it.
- A clock or time zone that goes back a day no longer files network usage twice or out of order.
- Battery cycle tracking starts over after the clock steps back instead of skipping readings until
  it catches up.

## 2.1.5

**A robustness release.** Three gaps found in the 2.1.3 audit.

### Fixed

- One wrong-typed setting (`"bar_interval_s": "2"`, or `null`) no longer resets every setting. Only that
  key goes back to its default; the file is still kept as `settings.json.bad`.
- The DNS latency probe now reaches a link-local IPv6 resolver (`fe80::…%en0`): the interface scope
  is kept instead of being dropped, so the probe no longer always failed for those servers.
- Update recovery: if an update is interrupted after the old app was moved aside, the previous app is
  put back at the next launch from its bundle.

## 2.1.4

**An accessibility pass on the dashboard.** Screen readers follow the command palette and name the
shortcut buttons.

### Fixed

- The command palette is a real combobox: its input names the highlighted command as the arrow keys
  move, and each command reports whether it is selected. Before, arrow-key selection was silent to
  VoiceOver.
- Each shortcut button in Settings › Shortcuts is named with its action and current keys, not just
  the keys.

### Checked

- Every icon-only button already has a name, focus rings show on every control, and Reduce Motion,
  Increase Contrast and 200 % text keep the tabs and controls reachable.

## 2.1.3

**A bug-fix release.** A calmer reveal, honest action results, safer saves and a plugin run that
cannot hang.

### Fixed

- A reveal no longer lets Always Hidden icons flash when nothing hidden is on screen to come
  back: Top Frame swaps its hiding rule in place instead of releasing every icon first (#67). It
  still has to release, and Always Hidden can still flash for a moment, when a running app's icon
  must come back, because macOS 27 does not re-place an icon that a new rule allows again (#30).
- Moving an app that is not running out of Hidden no longer releases every icon: it shows when it
  starts.
- One-click actions (Dark Mode, eject, media keys) checked only that the command ran, not that it
  worked: a refused Automation prompt said "Light Mode on" and a stuck eject said "Ejected". They
  now report the failure.
- "VPN connected" picked the first tunnel and then checked the route, so a VPN listed after another
  tunnel (Tailscale, say) read as disconnected and fired the alert.
- A `tcp:[IPv6]:port` ping target never resolved (the brackets were kept) and counted as an outage.
- A plugin that leaves a background process in its own session could hang its run forever.
- Settings, battery cycles and network history are flushed to disk before they replace the old
  file, so a power cut cannot leave an empty file that resets them.
- The menu bar timer read `60:00` for a one-hour timer; it now reads `1:00:00`.
- A failed first read of the fan count no longer hides the fans until restart.
- Dashboard tiles: turning on a tile after reordering them showed every value on the wrong tile, and
  the tiles were re-ordered every second, which dropped keyboard focus.
- Closing Settings right after a change could switch Pause or Hide back to an older value.
- Sleep, Stop keep-awake and the timer buttons now say why when they fail; Copy diagnostics shows the
  real error.
- Accessibility: names for the Now Playing, reorder and move buttons; IP addresses can be copied
  from the keyboard.
- A lid hook's timeout message gives the real limit.

### Updated

- serde 1.0.230, serde_json 1.0.157, getrandom 0.4.3, windows-sys 0.101.0.

## 2.1.2

**Easier to find.** No changes to the app itself.

- The website has a clearer title and description, a canonical URL, Open Graph and Twitter cards,
  structured data, a full icon set, a web manifest, a sitemap, robots.txt and llms.txt.
- Three new pages on the site: a free Bartender alternative, a free iStat Menus and Stats
  alternative, and keeping your Mac awake. Each says plainly what Top Frame does not do.
- The README opens with a plain description, links the website, and has a visible FAQ.
  docs/COMPARISON.md is titled for the apps it compares.
- Package metadata (Cargo, npm, Homebrew cask) describes the app the same way.

## 2.1.1

**A new website.** No changes to the app itself.

- The project site at ollama123.github.io/top-frame is rebuilt from the best of sixteen design
  variations: the Alpine layout and mountain artwork, Aurora's alpenglow closing scene, a ⌘K quick
  navigation, a hands-on menu bar demo, a platform matrix and a list of every connection the app
  makes.
- Lots of motion, kept cheap: scroll-linked effects run on the compositor, reveals use one
  IntersectionObserver, nothing animates off screen, and reduced motion is respected. No
  animation libraries; images are AVIF with WebP fallback.
- Windows and Linux visitors get their own download button.

## 2.1.0

**Hide exactly the icons you pick.** Turning hiding on no longer empties your menu bar: every app
stays visible until you put it in Hidden or Always hidden, and an app you make visible again
actually comes back.

### New

- **Keep other apps visible** (Settings › Hide icons, on by default): only the apps you put in
  Hidden or Always hidden disappear; apps you have not sorted, and apps you install later, stay.
  Switch it off for the old way, where every app not in Visible hides.
- Settings from earlier versions with a Visible list keep the old way. With an empty Visible list
  (which hid every icon), unsorted apps now stay visible.
- **System items that stay visible** (clock, Wi-Fi, battery, Control Center...) is no longer
  tucked under Advanced.
- With nothing picked to hide yet, the hide shortcut, chevron and middle click open
  Settings › Hide icons instead of silently doing nothing.

### Fixed

- Moving an app to Visible (or out of Hidden) brought nothing back: macOS 27 does not re-place an
  icon that a new hiding rule allows again (#30). Top Frame now releases hiding, waits for the
  icons to return, and hides the rest again.
- The menu bar was re-laid out every time any app launched or quit, even when nothing had to
  change, which could close a menu you had open. Hiding is now re-applied only when the list of
  hidden apps actually changes.
- A normal reveal now also brings back the system items you hid.
- While nothing is picked to hide, Top Frame holds no hiding rule at all, so an app it has not
  seen before can never vanish.

## 2.0.1

**Hiding icons you can rely on.** Hide icons no longer gives up after one failed try, and nothing
undoes a reveal you just made.

### Fixed

- A hide that macOS refused, or dropped later, is applied again with a back-off (2 s up to 60 s)
  instead of silently leaving icons visible.
- A delayed hide (after startup, the auto re-hide timer, Always Hidden after a reveal) can no longer
  land over a reveal or hide you made in the meantime.
- After the Mac wakes or a display is connected or rearranged, the menu bar items are rebuilt and
  hidden again.
- Granting Input Monitoring now turns on hover, middle click and click-away right away, without a
  restart (#114).
- Revealing everything no longer makes icons flash when hiding resumes.

### New

- A showcase website: https://ollama123.github.io/top-frame/

### Known limits

- Always Hidden icons can still flash during an ordinary reveal on macOS 27 (#67, #30).

## 2.0.0

**Windows and Linux, and the reliability release.** The whole open bug backlog — about 60 issues from the audit — is fixed or
answered, four open pull requests are merged, and the dashboard gets a few small features that use
data Top Frame already had.

### New

- **Simple view tiles:** Swap, Thermal state, Disk I/O and VPN (Settings › Dashboard).
- **One-click DNS switch:** hover a public resolver in the Network tab's DNS latency card and press
  **Use**; the fastest one is marked.
- **Speed test:** a **Cancel** button, **Run anyway** when the network is marked metered, readable
  failures (timeouts, networkQuality errors with their own message), and a 150 s limit instead of 120 s.
- **Honest battery wear (#135):** "cycles saved on AC" is now a band, net of the calendar wear of
  sitting at a high charge, using the pack's own design voltage and measured AC hours. It can be
  negative, and the card says so.
- **Input Monitoring hint:** Settings › Hide icons says when hover, middle click and click-away cannot
  work without it, with a button that asks macOS.
- **Command palette:** Copy IP address.

### Windows and Linux (preview)

- The shared Rust core now builds for **Windows** (NSIS `setup.exe` and `msi`) and **Linux** (`deb`
  and `AppImage`). Each release publishes them next to the dmg.
- One tray icon whose tooltip carries the menu bar text; a click opens the same dashboard, settings,
  history, alerts, CLI and MCP bridge.
- CPU, memory, disk, network rates, battery, keep awake, ping and DNS work. Sensors, Wi-Fi details,
  per-app network, icon hiding, charge control and plugins (which need the macOS sandbox) stay
  macOS only; the dashboard hides what a
  platform cannot do.
- They are built and unit-tested in CI on every pull request, but not yet tried by hand on a
  desktop. See [docs/PLATFORMS.md](docs/PLATFORMS.md) and please report what you find.

### Fixed — dashboard and settings

- The Ping tile and the header use the healthiest target, like the menu bar (#87, #102).
- Actions that answer with nothing (Flush DNS, Quick Look reset, media keys, Pomodoro, Stop timer) no
  longer say "Failed" (#77, #84).
- **Use fastest** after a DNS benchmark sends the right argument and never offers the system resolver
  or one that did not answer (#76, #103).
- Network tools start with a host, so Check port and Look up work on first use (#110).
- Process actions sit behind a **⋯** button per row instead of wrapping every row; priority offers
  0–20 only, because raising priority needs an administrator (#91, #101, #108).
- Speed test: elapsed time instead of a guessed phase, missing upload or data shown as "—" / unknown,
  and malformed history can no longer blank the Network tab (#61–#66, #70, #92).
- The Power card shows voltage-, current- and GPU-clock-only sensors (#69).
- Quiet hours can end at 24:00 (#89). **Reset section** resets every control in Network and Appearance
  (#79).
- Plugin gallery themes install; plugin environment variables can be cleared (#82, #112).
- Settings search builds each section once instead of on every keystroke (#88).
- Closing Settings waits for the last change to save (#95).
- World clocks refresh while the dashboard is open; a failed read keeps the last list (#109, #122).
- Reopening the dashboard on a card focuses it after the fresh data, not under the old tab (#121).
- Appearance and dashboard preferences apply in every open window at once (#120).
- Tiles keep their tooltip and highlight, and do not rebuild after a drag (#80); a menu bar click on
  a module switches back to Overview (#81).
- MCP activity shows real times instead of 1970 (#78); System history shows its charts and the power
  icon (#97, #98); Network tools sub-headings use the app's style (#111).
- The palette's "Run a speed test" opens the Network tab, where the test lives.
- Mode: **Undo automatic switch** only appears after an automatic switch. Tab labels are readable.

### Fixed — menu bar, hiding, history

- **Show every icon** stays until you hide again; only a normal reveal hides again on its own (#113).
- A queued startup hide can no longer fire over a manual reveal, and it waits for Top Frame's own
  icons (#119, #74).
- Apps launched while icons are hidden are hidden too, and apps launched during a reveal stay
  visible (#73, #68). Folder apps stay in their folder on a normal reveal (#72).
- Open menus and panels at any window level are no longer mistaken for empty menu bar space; hover
  survives settings saves (#96, #90).
- Pause marks every menu bar value as paused instead of being painted over (#116).
- The ping graph shows a gap for lost probes instead of a drop to 0 ms (#117).
- `topframe doctor` reports the live status items and hide state, and "lost" for dead targets (#118).
- The menu bar order matches Settings in single-item mode (#85, #104).
- System history records High CPU, Thermal pressure and memory events between buckets (#115).
- Sensors keep their IOReport subscription between light reads (#94).

### Fixed — network

- DNS shows and benchmarks the real resolvers from `scutil --dns`, not the local 127.0.0.1 stub (#105).
- The DNS benchmark runs resolvers in parallel, deduplicated, with a real median (#99, #93).
- Top network names apps by their bundle and no longer counts a new socket's lifetime bytes as one
  burst (#83).
- Metered-network refusals say which network and where to change it (#107).

### Performance

- Process sampling never overlaps, and filtering reuses the last sample (#71).
- The derived settings are memoised instead of cloned every tick (#125); cheaper temperature summary,
  process top-N and template cloning (#100).
- Missed ping markers reuse one SVG path (#136, thanks @samckaplan).

### Known limits

- Always hidden icons can still flash during an ordinary reveal on macOS 27 (#67, #30); it needs a
  test on real hardware.
- The calendar-wear constants come from published Li-ion data, not your pack; the band is wide on
  purpose.

## 1.4.0

**Install an app by typing one word.** A top-bar-compatible app no longer needs a plugin file —
Top Frame writes the bridge itself, on your Mac.

### New

- **Type an app code** in Settings → Plugins and Top Frame writes the standard menu-bar bridge for it
  (`topframe plugin install kiosk`). Nothing is downloaded or fetched: the bridge is generated locally
  from the [top-bar convention](docs/TOP-BAR-COMPATIBLE.md) — find the binary, call `state`, offer
  `app://open`.
- **[docs/COMPATIBLE-APPS.md](docs/COMPATIBLE-APPS.md)**: the public list of apps that work, with the
  code to type. Adding an app is one row — there is no plugin to upload and no code to vet.
- Gallery installs are now explicit: `topframe plugin install gallery:ID`.

### Changed

- **The developer guides are rewritten** around the code path:
  [docs/MAKING-YOUR-APP-COMPATIBLE.md](docs/MAKING-YOUR-APP-COMPATIBLE.md) and
  [docs/TOP-BAR-COMPATIBLE.md](docs/TOP-BAR-COMPATIBLE.md). An app needs two things — a `state`
  command and a URL scheme — and the user types its name.
- The **paste**, **folder**, **gallery** and **code** paths now share one staging helper, so they
  cannot drift apart.
- `topframe plugin install` help now reads `SOURCE`: an app code, a folder, plugin JSON, or `gallery:ID`.

## 1.3.1

**A guide for app developers, reachable from the app.** Making a separate app show up in Top Frame
is now documented end to end, and you can print the guide straight from the CLI.

### New

- **[docs/MAKING-YOUR-APP-COMPATIBLE.md](docs/MAKING-YOUR-APP-COMPATIBLE.md)**: a step-by-step guide
  to wrapping your own app — the `state` command, the URL scheme, the wrapper plugin, testing,
  distribution — with shell and Swift examples, a manifest reference and a troubleshooting section.
- **`topframe guide`** prints that guide in the terminal, with or without the app running.
- **Settings → Plugins → App guide** opens it in your browser.

## 1.3.0

**Paste a plugin.** A plugin no longer needs a folder. Paste one JSON object — the manifest fields
plus its own script — and Top Frame writes the package itself.

### New

- **Paste a plugin** in Settings → Plugins. The blob carries the manifest and a `script` string that
  becomes the entry file, so there is nothing to prepare on disk. `topframe plugin install
  ~/Downloads/thing.json` installs the same way, and the UI and the CLI share one code path.
- **`urlScheme`**: a plugin may declare one custom URL scheme that its dropdown rows can open, so a
  wrapper can hand a click back to the app it drives. A row's `href` is still `http`/`https` only by
  default, and `file`, `data`, `javascript`, `blob`, `topframe` and `topframe-lid` can never be
  declared.
- **[docs/TOP-BAR-COMPATIBLE.md](docs/TOP-BAR-COMPATIBLE.md)**: the convention for wrapping a
  separate app in a menu-bar plugin — a `state` command, a `state --json` object, and the one scheme
  it opens — with a copy-pasteable example and a checklist.

### Changed

- **A pasted plugin gets the gallery's rules, not the local ones.** It cannot ask for network access
  (a paste is code that came from somewhere else), the blob, manifest and script are each capped at
  64 KiB, and the script must land as a fresh file at mode `0700` — no symlinks, no absolute paths,
  no `..`. Pasted plugins still install disabled and run only on an explicit click.

## 1.2.0

**Foundations for Windows and Linux.** No new macOS features and no behaviour change on the Mac: this
is the platform boundary, made explicit, plus the measurement of what the port still needs.

### New

- **`topframe platform`** prints what the build in front of you can do, feature by feature, and works
  even when the app is not running. `status` carries the same object, so scripts and the dashboard
  cannot disagree about it.
- **A Portable build card** on the dashboard of any platform that is not macOS, listing the features
  that are not there yet instead of offering switches that would do nothing.
- **[docs/PLATFORMS.md](docs/PLATFORMS.md)**: the status matrix, the boundary contract, the measured
  gap, and the order the port should go in.

### Changed

- **Platform-bound commands refuse cleanly.** Hiding icons, the charge limit, the lid action, Wi-Fi
  details, sensors and menu bar spacing are now gated on the platform contract, so a build that
  cannot do them says so instead of failing somewhere deeper.

### Notes

- The new **Platforms** workflow compiles the tree for Windows and Linux on a schedule and publishes
  the remaining error list as a build artifact. Today that is 161 errors across 18 files, all
  mechanical: Unix process control, resource limits, Unix-only std and tokio types, and Objective-C
  imports in files that are otherwise portable.
- The version moves to 2.0 with the release where Windows and Linux actually ship.

## 1.1.0

**Tools, sorted.** The Tools tab was a 16-card column where toggles, power controls and diagnostics
sat in whatever order they were written. It is now five labelled clusters, and the tab bar finally
divides its width by the number of tabs.

### New

- **Tools is grouped.** Mode, Focus, Power, Menu bar and Mac, Agents. Same cards, and on a wide
  window they flow two or three to a row instead of one long stack.

### Fixed

- **The tab bar reserved six columns.** With four tabs, the buttons packed into the left two thirds
  and the highlight pill was a sixth of the width, so the group looked lopsided with a gap on the
  right. The bar now divides evenly by the number of tabs it has, and the pill follows.

## 1.0.1

A small release with two changes people asked for.

### Changed

- **The lid action is off by default again, and stays off after a restart.** It used to re-arm itself
  at launch whenever the power helper was installed, even if you never asked for that. Arming is now a
  per-session choice: **Settings › Lid action ▸ Arm again every time Top Frame starts** is the switch
  that keeps it armed across restarts. Setups that already had it on keep behaving exactly as before.
- **System history and Plugins moved into Settings.** They were dashboard tabs, which made the
  dashboard six tabs wide for things you open once a month. The dashboard is back to four tabs
  (Overview, Network, Processes, Tools, ⌘1 to ⌘4), and both pages now live under **Settings › System
  history** and **Settings › Plugins**. Same content, same export, and ⌘K still finds them.

## 1.0.0

**The platform (0.18 – 0.20).** Menu bar folders, a plugin runtime and gallery, runtime modes, a local
MCP bridge, and a full docs and trust overhaul.

### New

- **Menu bar folders.** Drag icons into named folders ("AI", "Work", "VPN", "Media") with native
  menus; show a folder as an icon, a count or a dot; hover to peek.
- **Layout snapshots.** Save and restore the menu bar layout by hand, or apply one automatically when
  an external display connects.
- **Threshold markers.** Let a folder's icon show a threshold state, not just membership.
- **Plugins.** Install local xbar-style packages, or choose from the checksum-verified gallery.
  Scripts start disabled, run in a restricted process group, expose run health and per-plugin
  environment settings.
- **Ten new built-in themes**, on top of the existing set.
- **Modes.** Gaming, Work, Meeting, Battery Saver and Cooldown, each a named bundle of settings
  applied at runtime and restored on exit; optional automatic switching with an undo window. Power
  bank and an armed lid action take precedence.
- **Local history (DVR).** Opt in to a 24-hour record of CPU, GPU, memory, disk, network, battery and
  temperatures, with incident export, battery and disk history, and agent resource tracking.
- **MCP bridge.** A local MCP server with five read tools by default; writes need a separate toggle, a
  bearer token and approval on the Mac.
- **Network and processes.** Compare monitoring targets, inspect active connections, benchmark DNS,
  check certificate expiry on HTTPS targets, and manage the priority and signals of eligible
  processes. Metered Wi-Fi rules, per-app quotas and Bluetooth battery alerts.
- **Dashboard.** Keyboard navigation, sortable cards and tiles, settings diffs and section reset,
  configurable alerts, reduced motion, and timestamped chart scrubbing.
- **CLI groundwork.** `topframe status` returns a machine-readable JSON snapshot: CPU, memory, disk,
  network, battery, Wi-Fi, VPN, thermal and the first ping target.

### Fixes

- **The dashboard Ping tile used a hardcoded threshold.** It had a fixed 150 ms amber limit while the
  menu bar used `ping_warn_ms` (200 by default), so a 160-200 ms ping went amber on the dashboard but
  not in the menu bar. The tile now uses the configured threshold.
- **"Check for updates" failed behind GitHub's rate limit.** The check used the GitHub API, which
  allows 60 requests an hour per IP and returns 403 when they are spent; that was shown as "no public
  release found (or offline)" even when a release existed. The check now follows the
  `releases/latest` redirect, which is not rate-limited, and the installer builds the download URLs
  from the tag, so checking and installing both work while the API refuses.
- **Configured warning levels** were not always honoured; they are now.
- **Timer expiry** could leave a finished timer visible; it now clears correctly.
- **Midnight quiet hours** could end a minute early; fixed.
- **Battery and charge-limit edge cases** around the limit and "charge to full once" fixed.
- **Signed SMC readings** were decoded as unsigned for some types; fixed.
- **Outage caps** could hold one entry over the limit; fixed.
- **Version ordering** treated a beta and its final release as equal; fixed.
- **Menu-bar hit testing** was wrong on secondary displays; it is now display-aware.
- **Settings backups** now roll over before an import, and app updates keep the backup.
- **The changelog order** was fixed so releases read newest-first.

## Before 1.0

**1.2 · Themes and Christmas (0.16 – 0.17).** A full theme system, live modules, more tools and alerts, and
the Christmas lights.

#### New

- **18 themes** in Settings › Appearance, then follow-the-Mac or forced Light/Dark, an accent colour,
  text size (90-125%), a compact density and custom JSON themes. A `Theme: …` command for each.
- **Menu bar:** a **Pie** style and a PingBar-style **Status dot** for Ping (centre latency, ring
  loss); **Date**, **Today**, **Load average** and a **Privacy** indicator (● CAM / MIC only while in
  use); separator opacity, a 12-hour clock, three more chevron styles, and pickable menu rows,
  including a Ping graph and Loss.
- **Hiding icons:** middle click reveals everything; hide again after 1 s or 2 s; every global shortcut
  re-recordable or switchable off in Settings › Shortcuts.
- **Keep awake:** triggers for calls (camera or mic in use), audio playback, and a weekly schedule.
- **Alerts:** quiet hours, a daily data cap, swap above N GB, battery charged to N%, Wi-Fi network
  change, VPN connect/disconnect, thermal throttling, and a break reminder.
- **Tools:** Pomodoro, a Mac toolbox (Dark Mode, desktop icons, hidden files, Finder/Dock restart,
  screen saver, mute mic, eject disks, Time Machine), Now Playing (Music/Spotify), port check, DNS
  lookup, Wake-on-LAN, thermal state and Low Power Mode, a process filter, palette aliases, a `?`
  shortcut cheat sheet, CSV/JSON export, and a beta update channel.
- **CLI:** `topframe pomodoro`, `topframe search <text>`, `topframe separator add|remove`.
- **Four Christmas themes** (Candy Cane, Snowfall, Evergreen, Midnight Gold), then the **String
  Lights** theme with **twinkling, toggleable Christmas lights**, and every palette written out in
  `docs/THEMES.md`.

#### Fixes

- **The Welcome sheet closed when saving failed.** It now shows the error and stays open.
- **A saved theme that no longer exists** (or a mistyped id) left the gallery with nothing selected;
  it now falls back to System.
- **The dashboard's Pause button failed silently.** It now reports the settings error.
- **The UI requested a missing favicon** and logged a 404 on every load; removed.
- **The "time for a restart" alert never fired with the window closed.** It read an `uptime` that was
  only filled in while a dashboard was open, so it always saw 0. `uptime` is now read every tick.
- **The power bank heat limit had no lower bound.** 1-49 °C ended the session on its first tick; it now
  uses the same "off, or 50-110 °C" rule as the keep-awake limit.
- **The Wi-Fi band said "2 GHz".** It is now labelled **2.4 GHz** in the tile, the card and the speed
  test.
- **The battery estimate read "0h 47m".** It now reads `47m`.
- **The Wi-Fi tile went amber where the Wi-Fi card said "Weak".** It now uses the card's thresholds.
- **The usage chart read "Last 1 days"** on a fresh install; that row is now only shown when there is
  more than one day to total.
- **Exports were dated in UTC.** CSV and JSON exports now use the local date, so an evening export west
  of Greenwich is no longer dated tomorrow.
- **Changing Temperature or Network speed units did nothing until you reopened the window.** They are
  re-read every tick now.

**1.1 · Power bank (0.15).** Charge a phone from a Mac sitting lid-closed in a bag.

#### New

- **Power bank mode.** One switch keeps the Mac awake with the lid shut (the USB ports stay powered),
  lets the screen sleep, and turns on macOS Low Power Mode. It also quiets Top Frame: network probes,
  icon scans and process scans stop, its windows close, and the sampler reads only the battery and CPU
  temperature, so it adds as little heat as it can.
- **Safety stops.** It stops itself at a battery floor you choose (15% by default, 0 = never) or when
  the CPU reaches 85 °C (configurable, 0 = never), so the Mac is never run flat or cooked in a bag. It
  holds the lid action off while it runs, never changes your saved settings, and puts Low Power Mode
  back when it stops.
- **Where to switch it.** Settings › Power bank, the tray menu, the dashboard's Keep awake card, or
  `topframe powerbank on|off`. Low Power Mode needs the power helper; `topframe helper install` updates
  it once.

#### Fixes

- **The CPU-temperature cutoff was skipped while the mode was quiet**, so a closed Mac in a bag had no
  overheat guard. It now samples the CPU temperature even while quiet and stops at 85 °C by default.

**1.0 · The refined dashboard (0.14).** Rings, a command palette, a resizable window, and the new look.

#### New

- **Activity Rings.** An "At a glance" card shows CPU, memory, disk and battery (or GPU) as Apple
  Watch-style rings, with a one-word verdict such as "All good" or "CPU high".
- **Command palette (⌘K).** Jump to any tab or Settings section, pause, keep the Mac awake, start or
  stop a timer, hide or reveal icons, run a speed test, flush DNS, copy stats or quit.
- **A resizable dashboard** from any edge, up to the whole screen; wide windows lay cards out in
  columns, and the size is remembered.
- **Apple's system colours** for every module, and **spring motion** for the dashboard, cards, tabs and
  switches. Reduce Motion, Reduce Transparency and Increase Contrast are respected.
- **The Top Frame rename** landed: the repository is `github.com/OLLAMA123/top-frame`, the command is
  `topframe`, and links are `topframe://…`.
- **`topframe://` links now open the app.** The URL schemes were never registered
  with macOS before.

#### Fixes

- **Reveal could not bring third-party menu bar icons back** (#30). macOS 27 does not re-place an
  app's icon when a new hiding assertion allows it again; a reveal now releases the assertion and
  re-hides only the Always Hidden apps a moment later.
- **Battery health disagreed with macOS.** It now uses the raw maximum capacity and is capped at 100%
  (#17).
- **The login item went stale after an update or rename.** It is reloaded so launchd starts the new
  copy (#24).
- **Updates keep a rollback copy** (#23): the app being replaced is zipped to Application Support
  first, newest copy only.

**0.1 – 0.13.** One menu bar app that replaced Dimble, PingBar and Stats, then grew into a monitor.

#### New

- **0.1:** the first release merged icon hiding, system stats (CPU, memory, GPU, disks, network,
  battery, sensors, Bluetooth, clocks, top processes) and ping/DNS with captive-portal detection.
- **0.2:** compact menu bar widgets drawn natively, a redesigned dashboard, and a Settings sidebar.
- **0.3:** the Liquid Glass look and optional see-through material; keep awake with timers and
  triggers.
- **0.4:** the lid action (power off/restart on lid close) with a one-password root helper and a hook
  script.
- **0.5:** the helper became a LaunchDaemon (password once, ever); Dimble-parity layout editor,
  middle click, type-to-find; HTTP(S) probes; faster dashboard; physical-footprint memory.
- **0.6:** automatic updates; the Wi-Fi memory leak fixed; the keep awake menu bar module; data usage;
  shortcuts on every Mac.
- **0.7:** the app was renamed **Top Frame**.
- **0.8:** AI-agent keep-awake, more triggers, charge limit, per-app data usage, the speed test.
- **0.8.1:** ping over TCP 443 for VPNs that block ICMP.
- **0.9:** sensors like Stats (fans, power, voltages, currents, clocks), Dimble extras, and lid
  extras (cut power, Lid Page, preview, test, report).
- **0.10:** Simple view and Numbers only; keep awake password fixed; simpler settings and dashboard.
- **0.11:** about 40% less menu bar CPU; tiles open their details; compact tiles; copy; keep awake and
  the timer accept any length or a clock time.
- **0.12:** battery cycle care with avoided-cycle estimates.
- **0.13:** new icons; the dashboard opens about 6x faster; pin, Settings search, network reliability,
  the restart reminder, session extension, pause anywhere, and Copy Stats.

#### Fixes

- **0.13.0:** changing the Lid Action from the menu while the menu was updating could freeze the menu
  bar; a lid preview countdown could replace a real one and the Lid Page stayed open; a save from an
  open Settings window could switch Pause, Hide, text-only or lid options back to an old value, and
  closing Settings within a quarter second lost the last change; a corrupt settings file was silently
  replaced by defaults (now kept as `settings.json.bad`) and two saves could clobber each other; CPU
  and alerts could read 100% after a pause or sleep; Bluetooth devices disappeared four ticks out of
  five and the first Processes list showed lifetime totals; starting a timer said "Could not start"
  and a timed session said "process stopped"; the "agent finished" notification never fired for a
  quiet agent; custom DNS stayed queued and was not restored after portal → offline → online; a host
  like `httpbin.org` was treated as a web URL, one bad UTF-8 byte blanked a reading, and a failed
  `nettop` was booked as a burst; `topframe://` links could quit the app or point `layout` at device
  files; disk rows with the same name overwrote each other, a ping target with no answers showed
  "0.0 ms", and the Lid report copy and find-app row now say when they fail; the release workflow
  refuses a mismatched tag and the installer reports a missing asset.
- **0.13.1:** the Network card showed only the unit ("M/s"), never the number; the Settings sidebar
  icons sat in a corner and the sidebar scrolled sideways.
- **0.11.4:** a CPU or memory value could read "-0%"; latencies of 9.95-9.99 ms read "10.0ms" and a
  missing value read "NaNms"; a second outage inside the cooldown said "down" but never "back"; a TCP
  fallback host that went down was connected to twice per probe; the "Timer finished" notification
  could be lost; a process named "PID" dropped rows; the Processes list was rebuilt every 2 s and a
  click on Quit could miss.
- **0.11.1 security:** `topframe://` links could arm the lid action or change the charge limit (now
  refused); installing the power helper copied files from a temp folder while the password dialog
  waited (files now travel inside the admin command); quitting a process cast the pid through 32 bits
  (a crafted 4294967295 became -1, signalling every process you own); a host starting with `-` was
  passed to `traceroute` as an option.
- **0.11.1 fixes:** hiding or revealing from the dashboard flashed every hidden icon; the "Mac is
  running hot" alert never fired unless the Temperature module or the keep-awake heat limit was set;
  the dashboard's disk rates spiked on open; the timer said "0 minutes are up".
- **0.10.0:** menu bar icons could vanish because click-away fired on clicks inside another app's
  menu; keeping awake with the lid closed asked for a password every session; "Find a menu bar app"
  was blank; the tray now hands memory back right after a process or icon read.
- **0.9.1:** with Hide on, Top Frame looked like it never started; it now places its items first and
  hides two seconds later.
- **0.7.1:** the dashboard never loaded its data (it locked settings twice and froze); the Wi-Fi module
  only got data while the dashboard was open and showed 4 bars when disconnected; the Wi-Fi name
  needed Location Services and was never asked for; settings silently dropped later changes; a manual
  keep-awake stop restarted a second later; status chips were drawn with the wrong style; the
  dashboard always opened on the main display.
- **0.6.0:** every Wi-Fi reading leaked CoreWLAN request objects (82 in 24 s, then none) and the app
  kept growing.
- **0.4.0:** the Wi-Fi keep-awake trigger only worked while the dashboard was open.
- **0.3.0:** the dashboard waited for its first frame before showing; first-run welcome; the release
  pipeline builds a styled universal DMG.