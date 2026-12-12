# Launch kit

Copy for the places that can actually make Top Frame grow. Plain language, no em dashes, no
marketing-speak. Always say you are the developer.

**Positioning line (use everywhere):**
> Top Frame is a free, open-source macOS menu bar app: hide icons, see every stat, ping and DNS,
> keep the Mac awake. About 20 MB, no account, no telemetry.

**Links:** https://github.com/OLLAMA123/top-frame

---

## 0. Before you post anything

- [ ] **Install paths have no "damaged" dialog.** Homebrew and the one-line script clear the quarantine.
      Put those first everywhere; the DMG is secondary.
- [ ] **Repo settings:** description + topics (`macos`, `menubar`, `productivity`, `opensource`, `rust`,
      `tauri`), social preview image, and a README that loads fast.
- [ ] **Ask every early user to star the repo.** Stars are social proof and unlock r/macapps' Trust rule
      at 100.
- [ ] **Have the assets ready:** `Top-Frame-0.19-discord.mp4` / `Top-Frame-xcool-short.mp4`, the
      thumbnails, and 4-5 screenshots.
- [ ] **Pin a "Start here" issue** with install help and a screenshots section.

---

## 1. Product Hunt

**Tagline:** `The free, open-source macOS menu bar app`

**Description:**
> Hide menu bar icons, see CPU, memory, disk, network, battery and temperatures at a glance, ping and
> DNS, keep the Mac awake, cap the charge and act on lid close. One tiny native app instead of four.
> About 20 MB, GPL-3.0, no account, no telemetry.

**First comment (post immediately after launch):**
> Hi PH. I built Top Frame because I was paying for four menu bar apps that each did one thing, and none
> of them was light. Top Frame does the lot in one Rust app at about 20 MB, with no web view until you
> open the dashboard.
>
> It is free and open source (GPL-3.0). No account, no telemetry, no subscription. If it is useful,
> a star on GitHub helps more than you know. Happy to answer anything.

**Setup:** Free, topics Mac / Productivity / Developer Tools / Open Source. Launch Tuesday or Wednesday,
12:01am PT. Do not ask anyone to upvote: Product Hunt, Hacker News and AlternativeTo all penalise it. Reply to every comment.

---

## 2. Show HN

**Title:**
```
Show HN: Top Frame, a free open-source macOS menu bar app in Rust (20 MB)
```

**Body:**
```
I wanted one small app that hides menu bar icons, shows system stats, pings my hosts, keeps the Mac
awake and caps the battery, without paying for four separate apps or running a web view all day.

Top Frame is Rust plus native AppKit status items. The menu bar process never creates a web view;
the dashboard is a short-lived second process that exits when you close it. About 20 MB idle.

It is GPL-3.0, no account and no telemetry. macOS 12+ for monitoring, macOS 27 for icon hiding
(that part is experimental and uses a private API).

https://github.com/OLLAMA123/top-frame

I would like feedback on the memory claims, the icon hiding on macOS 27, and anything that feels
off on your Mac.
```

Post 8-10am ET on a weekday. Answer every comment for at least three hours. Do not argue with critics,
just give the data.

---

## 3. Reddit (different text per sub, never copy-paste)

**r/SideProject**
```
Title: I built a free, open-source macOS menu bar app that replaces 4 paid apps

Body:
I kept paying for Bartender, iStat Menus, Amphetamine and AlDente. I wanted one small app instead.

Top Frame hides menu bar icons, shows CPU/GPU/memory/disk/network/battery/temps, pings and does DNS,
keeps the Mac awake, and caps the charge. Rust + native AppKit, about 20 MB idle, no web view until
you open the dashboard.

GPL-3.0, no account, no telemetry.

Install: https://github.com/OLLAMA123/top-frame (Homebrew or the one-line script, both avoid the
Gatekeeper "damaged" dialog).

Feedback welcome, especially on memory and on the experimental icon hiding.
```

**r/macOS** and **r/apple**
```
Title: Free, open-source menu bar app: hide icons, stats, ping, keep awake (about 20 MB)

Body:
Sharing a free alternative for people who do not want to pay for Bartender or iStat. Top Frame does
icon hiding, a full system monitor, ping and DNS, keep awake, charge limit and a lid action in one
native app.

It is open source (GPL-3.0), no account and no telemetry. Homebrew or the one-line installer, so you
do not hit the "damaged" dialog.

https://github.com/OLLAMA123/top-frame
```

**r/rust**
```
Title: Top Frame: a 20 MB macOS menu bar app in Rust and Tauri

Body:
Two processes: a tray process in Rust with native AppKit status items and no web view, and a
short-lived Tauri dashboard that exits when you close it. 21 MB idle, about 2 percent of one core
with three live graphs. opt-level=s, fat LTO, panic=abort, stripped.

It also does icon hiding through a private macOS 27 API, ping over UDP and TCP, and SMC sensors.

Code and numbers: https://github.com/OLLAMA123/top-frame (docs/RAM.md has the measurements).
Feedback on the architecture welcome.
```

**r/opensource**
```
Title: Top Frame, a GPL-3.0 macOS menu bar app (hide icons, stats, ping, keep awake)

Body:
A free and open replacement for several paid menu bar apps. Rust + Tauri, about 20 MB idle.
No account, no telemetry.

https://github.com/OLLAMA123/top-frame
```

**r/macapps** - read this first. It needs a 60+ day account, 200+ karma and a pricing flair for the
main feed, or **post as a PCP comment in the monthly "App List" thread** with an attached screenshot.
The monthly thread is the safe place for a new account: one entry per dev per month, PCP format
(Problem in 30 words, name 1-3 competitors and what is better/worse, pricing, a website link, no
direct .dmg). It also warns that a link in your first comment can be auto-removed if the email is not
verified, so verify first and get 10 karma.

PCP comment (ready):
```
Top Frame

[screenshot attached]

Problem: A crowded Mac menu bar means running several apps just to see stats, ping, stay awake and limit charging.

Comparison: Versus Bartender and Ice for hiding icons, Top Frame is free and open source, but its hiding is experimental on macOS 27 and has no animations. Versus iStat Menus and Stats for monitoring, it runs around 21 MB with no web view at idle, but has fewer chart types and no fan control.

Pricing: Free. No paid tier, no account, no telemetry. GPL-3.0.

Link: https://github.com/OLLAMA123/top-frame
```

---

## 4. X / Twitter thread

1. Your menu bar is a mess. I built a free, open-source app to fix it. 20 MB, no account, no telemetry.
2. Hide menu bar icons on macOS 27. Visible, Hidden and Always hidden sections, hotkeys, hover reveal.
3. Every stat at a glance: CPU, GPU, memory, disk, network, Wi-Fi, battery, temperatures.
4. Ping and DNS with packet loss, jitter, captive portals, a speed test and per-app data.
5. Keep awake, charge limit and a lid action, without four other apps.
6. Free and open source (GPL-3.0). Homebrew or one line. macOS 12+.
7. Link: https://github.com/OLLAMA123/top-frame

Attach the 20-second cut to tweet 1. Tag @macstories, @9to5mac and @MacRumors when you post, not before.

---

## 5. Newsletters and creators

- **MacStories** (tips@macstories.net)
- **One Thing Well**
- **Dense Discovery**
- **macOS Weekly**
- **Hacker News** (the Show HN above)
- **Indie Hackers**

Pitch, short:
> Top Frame is a free, open-source macOS menu bar app that replaces Bartender, iStat Menus, Amphetamine
> and AlDente in about 20 MB, with no account or telemetry. Happy to send screenshots or a key.

---

## 6. Evergreen traffic

- PR into **awesome-mac**, **awesome-macOS**, **awesome-rust**, **awesome-open-source**.
- Add the app to **MacUpdate** and **AlternativeTo** (as a free alternative to Bartender / iStat Menus).
- Write one SEO page: "Free Bartender alternative for macOS" with real screenshots.

---

## 7. Measure

- Downloads: the snapshot script tracks GitHub asset counts every 6 hours
  (`~/AgentWorkspace/scratch/top-frame-downloads.json`).
- Stars, issues and referrers: GitHub Insights.
- After each launch, note which channel moved the number and double down next time.

---

## Style rules

- No em dashes. They read as machine-written, and r/macapps explicitly flags them.
- Disclose that you are the developer, every time.
- One link per post, to GitHub.
- Answer questions with facts (memory, macOS versions, the private API).
- Never spam the same text into several subs on the same day.