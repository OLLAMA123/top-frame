# Known bugs — the 1.0 bug backlog

Status as of **0.19.0**. Two deep passes over the tray process (`src-tauri/src/`) and the dashboard UI
(`ui/`), 31 issues in all. **Nothing here is fixed in 0.19 on purpose** — fix it during 1.0. Each entry gives the
location, the symptom, a suggested fix, and a confidence mark.

Legend: 🔴 confirmed · 🟡 confirmed but minor / cost · 🟠 edge or robustness · 🟢 needs review / cosmetic

---

## Dashboard vs the configured settings

### 🔴 1. The Ping tile ignores the packet-loss threshold — `ui/app.js:350`
The tile hardcodes `t.loss > 5`, but the Status dot and menu bar use `loss_warn_pct` (**default 3**,
1–100). So 3–5 % loss warns in the menu bar but not on the dashboard, and the number can't be changed.
**Fix:** send `loss_warn_pct` on the `Dash` payload (like `ping_warn_ms` already is) and compare to it.

### 🔴 2. The header ping pill ignores it too — `ui/app.js:1273`
`cls = first.loss > 5 ? "warn" : ""` — the same hardcoded 5 in the dashboard header. Same fix.

### 🔴 3. The dashboard timer shows `60:00` for a one-hour timer — `ui/app.js:162`
`mmss` is minutes:seconds only, so 3 600 s → `60:00`, 7 200 s → `120:00`, up to the 24 h the timer
allows. **Fix:** print hours when `s >= 3600` (`1:00:00`).

### 🔴 4. The Wi-Fi tile's thresholds don't match the Wi-Fi card — `ui/app.js:354` vs `wifi.rs:35-41`
The card derives "Weak/Fair/Good" from `bars()` (`-55/-65/-75/-85`). The tile uses its own `-85` / `-75`.
At −80 dBm the **card says Weak (red)** but the **tile says amber**; at −70 the card says Fair (amber)
but the tile says nothing. **Fix:** drive the tile from the same `bars()` thresholds (or send a level
from Rust).

### 🔴 5. The battery tile uses hardcoded 10 % / 20 % levels — `ui/app.js:349`
The amber/red cut-offs are fixed, while the app has configurable low-battery levels (`awake.low_battery`,
alert `battery_low`). **Fix:** use the configured level, or document that the tile is fixed.

### 🔴 6. Quiet hours can't end at midnight — `src-tauri/src/settings.rs:674`
`a.quiet_to = a.quiet_to.min(23)` (and `quiet_from` likewise) means "quiet until 24:00" is impossible;
an overnight window must end below 23. **Fix:** allow 24 (or 0 = midnight) and wrap correctly; add a test.

---

## Cost / performance

### 🟡 7. Free-space is read every 150 ticks even with no disk surface — `src-tauri/src/stats.rs:465`
`… || self.n % 150 == 1` is unconditional. Reading free space asks macOS's purgeable-space service
(CacheDelete). It contradicts the `Want::disk` doc. Cost, not a wrong value. **Fix:** gate it on
`want.disk` + the menu/alert need, or document the fallback as intended.

---

## Formatting / units (dashboard vs menu bar)

### 🟡 8. `ms()` prints `10.0 ms` at 9.96 — `ui/app.js:157`
Below 10 it uses one decimal, so `9.96` → `10.0 ms` (wider than intended). Rust's `fmt::ms` switches at
`9.95` to avoid exactly this. **Fix:** mirror the Rust boundary.

### 🟡 9. `rate()` and `fmt::rate` disagree at the unit boundary — `ui/app.js:148-151`
The UI switches at `v >= base` (1024 for bytes), so 1023.9 B/s shows `1024B`; the menu bar uses a
`999.5` threshold and shows `1.0K`. Bits use a 1000 base in the UI but 1024 in Rust. **Fix:** one shared
rule.

### 🟡 10. `dur()` keeps zero units — `ui/app.js:163`
`dur(3600)` → `1h 0m`, `dur(120)` → `2m 0s`. **Fix:** drop the `0m` / `0s`.

### 🟡 11. `uptime()` prints `1d 0h` / `1h 0m` — `ui/app.js:161`
Same zero-unit issue for whole days / hours. **Fix:** drop the trailing zero unit.

### 🟡 12. `gbn()` uses a magic 1.07e11 cutoff — `ui/app.js:156`
The decimal places switch at an unexplained 1.07e11 bytes (~100 GB) to fit a width. **Fix:** name the
constant and comment it, or derive it from the container width.

---

## Edge cases / robustness

### 🟠 13. Battery time reads `0m left` — `src-tauri/src/iokit.rs:121`
`TimeRemaining` is kept when it is `0`, which some firmware reports transiently, so the UI can show
`0m to full` / `0m left`. **Fix:** drop `0` (and the `65535` unknown) like the filter already drops
`65535`.

### 🟠 14. `on_ac`'s `-100 mA` threshold is duplicated — `src-tauri/src/iokit.rs:145`, `cycles.rs:131`
Both compute `plugged && ma > -100` independently. If one changes, they drift. **Fix:** one helper.

### 🟠 15. `full_sent` never resets while plugged — `src-tauri/src/alerts.rs:104-112`
After a "battery full" notification, a charge-limited discharge and a later recharge to full stays
silent until the Mac is unplugged. **Fix:** reset when the level falls well below full even while
plugged.

### 🟠 16. Charge-limit read-back races macOS — `src-tauri/src/charge.rs:110-114`
`set()` reads the limit back immediately; macOS may apply it a moment later, so it can report
`macOS kept the limit at X%` for a change that did take effect. **Fix:** retry briefly before failing.

### 🟠 17. Outage log can hold 51 entries — `src-tauri/src/history.rs:174`
The trim runs only when an outage *ends* (`len() > MAX_OUTAGES`), so the log is transiently one over the
50 cap. **Fix:** trim right after a push, or use `>=`.

### 🟠 18. `Procs::new` panics if sysinfo fails — `src-tauri/src/stats.rs:699`
`.expect("sysinfo System")` aborts the app. **Fix:** fall back to an empty table and surface an error.

### 🟠 19. A charge-limited Mac draining shows "Plugged in", no low warning — `ui/app.js:349`
`low` and the detail text key off `b.plugged`, but a Mac at its charge limit can be plugged **and**
discharging (`on_ac` false). At 5 % it shows "Plugged in" with no red state. **Fix:** key the low state
off `on_ac`/`charging`, not `plugged`.

---

## Needs review / cosmetic

### 🟢 20. Ping tile shows the hostname instead of "0% loss" — `ui/app.js:350`
`t.loss >= 1 ? … : t.host` — under 1 % loss the detail line is a name, not `0% loss`. Cosmetic.

### 🟢 21. Memory figure is 20 in one place, 21 in another
The README badge and `docs/RAM.md` say ~21 MB; `ROADMAP.md` says "about 20 MB". Pick one.

### 🟢 22. `topframe status` reports only the first ping target — `src-tauri/src/app.rs` (`ping_json`)
`targets.first()` means a dead first host hides a healthy second in the JSON. **Fix:** report the best
target, or include all.

---

## Second audit pass (same rules, lower in the stack)

### 🟠 23. "VPN connected" can fire with no VPN — `src-tauri/src/system.rs:142-148`
`vpn()` reports the first interface whose name starts with `utun`/`ppp`/`ipsec`/`tun`/`tap`/`wg` **and**
has an IPv4 address. macOS creates `utun*` for non-VPN tunnels too (iCloud Private Relay, Handoff, Back
to My Mac), so the Network tab and the "VPN connected/disconnected" alert can report a tunnel that is
not a VPN. **Fix:** cross-check `scutil --nc list` (a connected VPN service), or exclude the known
system utuns / require the tunnel to own the default route.

### 🟠 24. SMC signed fixed-point decoded unsigned — `src-tauri/src/sensors.rs:134-141`
`sp78`, `sp87`, `sp96`, `spb4` decode as `be16 as i16 / …` (signed), but `sp5a`, `sp4b`, `sp3c`, `sp1e`
decode as `be16 as f32 / …` (unsigned). SMC `sp*` types are signed, so a negative reading of one of
those types (a current, a sub-zero value) becomes a huge positive. **Fix:** `be16 as i16` for every
`sp*` type.

### 🟡 25. A beta and its final release compare equal — `src-tauri/src/tools.rs:287-291`
`is_newer` strips `-beta`/`+…`, so `0.20.0-beta` and `0.20.0` both parse to `[0,20,0]` → `newer` is
false, and a user on a `0.20.0` beta is never offered the `0.20.0` final. It also treats `1.2` as
*older* than `1.2.0` (lexicographic vec compare). **Fix:** compare the pre-release suffix and pad the
shorter version with zeros.

### 🟢 26. Time Machine percent guessed by value — `src-tauri/src/system.rs:220`
`if p <= 1.0 { p * 100 }` decides "fraction vs percent" by the number: a real 1 % backup reads
`0.01 → 1 %` (good), but a line that reports `1.0` is ambiguous. **Fix:** read the unit `tmutil` prints,
or require a decimal fraction.

### 🟢 27. Now Playing splits on tab — `src-tauri/src/system.rs:247-248`
The AppleScript joins fields with a tab and the parser splits on `\t`; a track or artist containing a
tab misaligns every field after it, and `f.len() >= 4` silently drops the extras. **Fix:** a safer
separator, or JSON from the script.

### 🟢 28. Empty-space reveal is blocked by any open menu — `src-tauri/src/mouse.rs:56`
`empty_space` returns false if **any** layer-101 popup window exists anywhere, so a menu open on a
second display stops "click empty menu bar space" from working. **Fix:** scope the popup check to the
bar's screen.

### 🟢 29. Secondary-display clicks use the main screen's height — `src-tauri/src/mouse.rs:162,165`
`Event::BarClick` / `ClickAway` compute `main_h() - p.1` with the **main** display's height; on a
display above or below it the converted Quartz point is wrong, so click-away / hit-testing can land in
the wrong place. **Fix:** use the `Zone` the click fell in.

### 🟢 30. The timer disappears for up to a second before it is cleared — `src-tauri/src/app.rs:257-261`
`timer_left_of` returns `None` as soon as `left == 0`, but the timer entry is cleared by the finishing
task a tick later, so the menu/dashboard can show no timer for ~1 s. Cosmetic.

### 🟢 31. Jitter ignores lost probes — `src-tauri/src/ping.rs:128-130`
`summarize` computes jitter over `ok` (successful samples only), so two probes separated by a lost one
are compared as if adjacent; a lossy line reads a *lower* jitter than it should. **Fix:** treat a lost
probe as a gap.

---

## Already fixed (for context — do not re-fix)

- **0.18.0** — the Ping tile's **latency** half (now uses `ping_warn_ms`).
- **0.17.1** — restart alert never firing; power-bank heat floor; "2 GHz" → "2.4 GHz"; "0h 47m";
  "Last 1 days"; UTC export names; unit changes not applying live; Wi-Fi tile *level*.
- **0.17.0** — Welcome sheet on a failed save; removed-theme fallback; Pause error; favicon 404.