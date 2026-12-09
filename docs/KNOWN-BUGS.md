# Known bugs — the 1.0 bug backlog

Status as of **0.19.0**. These are real, reproducible issues found while shipping 0.17 → 0.19.
**They are deliberately NOT fixed in 0.19** — they are the bug list to clear during 1.0. Each entry
says where it lives, what goes wrong, and a suggested fix.

Legend: 🔴 confirmed · 🟡 confirmed, cost or edge only · 🟢 review / cosmetic

---

## 🔴 1. The dashboard Ping tile and header pill ignore the configured ping thresholds

- **Where:** `ui/app.js:350` (simple-view Ping tile), `ui/app.js:1273` (header ping pill)
- **Symptom:** both hardcode `loss > 5`, and the tile also hardcoded `last > 150` before 0.18. The menu
  bar item and the Status dot use `ping_warn_ms` (**default 200 ms**, 10–5000) and `loss_warn_pct`
  (**default 3 %**, 1–100). At defaults, a 160–200 ms ping or 3–5 % loss turns the dashboard amber but
  leaves the menu bar calm, and the dashboard number cannot be changed.
- **Fix:** send `ping_warn_ms` (0.19 already does) and `loss_warn_pct` on the `Dash` payload, and use
  `d.ping_warn_ms` / `d.loss_warn_pct` in both spots.

## 🔴 2. The dashboard timer shows "60:00" for a one-hour timer

- **Where:** `ui/app.js:162` — `const mmss = (s) => ...` (minutes:seconds only)
- **Symptom:** 3 600 s renders `60:00`, 7 200 s `120:00`, up to the 24 h the timer allows.
- **Fix:** print hours when `s >= 3600` — `1:00:00`, `1:01:01`.

## 🟡 3. The free-space read runs every 150 ticks even when no disk surface is shown

- **Where:** `src-tauri/src/stats.rs:465`
- **Symptom:** `let space = … || self.n % 150 == 1;` is unconditional. Free space asks macOS's
  purgeable-space service (CacheDelete). It contradicts the `Want::disk` doc comment. It is a **cost**,
  not a wrong value (the menu's disk row and the free-space alert do need it).
- **Fix:** gate on `want.disk` plus the menu/alert need, or document the 150-tick fallback as intended.

## 🟡 4. Quiet hours cannot end past 23:00

- **Where:** `src-tauri/src/settings.rs:673-674` (`quiet_from.min(23)`, `quiet_to.min(23)`)
- **Symptom:** "quiet until midnight / 24:00" cannot be expressed; overnight windows only work if the
  end hour is below 23.
- **Fix:** allow 24 (or treat 0 as midnight) and make the interval wrap correctly; add a unit test.

## 🟢 5. The battery tile uses hardcoded 10 % / 20 % levels

- **Where:** `ui/app.js:349`
- **Symptom:** the tile's amber/red cut-offs are fixed, while the app has configurable low-battery
  levels (`awake.low_battery`, alert `battery_low`, default 0 = never). Possibly intended — review
  whether the tile should follow the configured level.

## 🟢 6. The Ping tile prints the hostname instead of "0% loss"

- **Where:** `ui/app.js:350` (`t.loss >= 1 ? \`${loss}% loss\` : t.host`)
- **Symptom:** under 1 % loss the detail line is the hostname, so a clean target shows a name rather than
  `0% loss`. Cosmetic.

---

## Already fixed (for context — do not re-fix)

- **0.18.0** — the Ping tile's **latency** half of bug 1 (it now uses `ping_warn_ms`).
- **0.17.1** — the restart alert never firing; the power-bank heat floor; "2 GHz" → "2.4 GHz";
  "0h 47m"; the Wi-Fi tile level; "Last 1 days"; UTC export names; unit changes not applying live.
- **0.17.0** — the Welcome sheet on a failed save; a removed theme falls back to System; the Pause
  button reporting an error; the favicon 404.

## Deliberately not changed (verified, judged intended — leave unless you disagree)

- The Ping tile's fixed latency/loss numbers are the open bug above; everything else in the ping path
  follows the settings.
- `stats.rs` free-space cadence (bug 3) is a cost trade-off, already documented inline.