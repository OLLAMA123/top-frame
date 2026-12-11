# Making your app compatible with Top Frame

Top Frame lives in the menu bar. Your app does not have to. Instead, you give your app a small
command-line face and a URL scheme, and Top Frame shows your app's state in the menu bar and hands
clicks back to you.

This is the developer guide. If you only want to install a plugin somebody else wrote, read
[PLUGINS.md](PLUGINS.md) instead. If you want the one-page summary of the contract, read
[TOP-BAR-COMPATIBLE.md](TOP-BAR-COMPATIBLE.md).

Run `topframe guide` at any time to print this document in your terminal.

## Contents

1. [What "compatible" means](#1-what-compatible-means)
2. [The menu bar surface](#2-the-menu-bar-surface)
3. [Step 1 — add a `state` command](#3-step-1--add-a-state-command)
4. [Step 2 — register a URL scheme](#4-step-2--register-a-url-scheme)
5. [Step 3 — write the wrapper plugin](#5-step-3--write-the-wrapper-plugin)
6. [Step 4 — install and test](#6-step-4--install-and-test)
7. [Step 5 — distribute](#7-step-5--distribute)
8. [Reference](#8-reference)
9. [Worked example: a kiosk app](#9-worked-example-a-kiosk-app)
10. [Checklist](#10-checklist)
11. [Troubleshooting](#11-troubleshooting)

## 1. What "compatible" means

A Top Frame **plugin** is a sandboxed script. It runs on a timer and on demand, prints a little text,
and has that text shown in the menu bar and a dropdown. It **cannot** create a window, draw custom
UI, or — by default — reach the network. That is deliberate: the whole point of Top Frame is that
nothing unvetted is running loose next to your clock.

So you do not port your app into Top Frame. You give your app three things:

| # | Your app must … | Because |
| --- | --- | --- |
| 1 | print **one short line** for `state` | that line becomes the menu bar text |
| 2 | print **one JSON object** for `state --json` | scripts and the dashboard read it |
| 3 | register a **URL scheme** | a dropdown click opens your app |

Everything else — the timer, the dropdown, the tray icon — is the wrapper plugin's job, and the
wrapper is five lines of shell you paste in. The rest of this guide builds it.

## 2. The menu bar surface

Top Frame renders your script's output the way [xbar](https://xbarapp.com) does:

```
Build passing            ← first line: the menu bar text (keep it ≤ 24 characters)
---                      ← a line that is exactly three dashes is a separator
Open dashboard | href=https://ci.example.com
Docs | href=https://docs.example.com
```

Rules of the surface:

- **The first line is the menu bar text.** It is rendered into a small image and clipped at 24
  characters. Emoji and ASCII only; no colour, no font, no size — the menu bar is plain.
- **`---` is a separator.** Use it once, between the header rows and the actions.
- **Every other line is a dropdown row**, in the form `Title | key=value | key=value`.
- Rows with an `href` are clickable; rows without one are shown disabled (greyed out).

Only two things affect the native menu bar and dropdown:

| Attribute | Effect |
| --- | --- |
| `href=…` | makes the row clickable and opens the URL |
| anything else (`color`, `size`, `sfimage`, `image`, `font`, `refresh`, …) | accepted and kept for the dashboard preview, but ignored by the menu bar itself |

So: build the menu bar out of plain text and `href` rows. Do not depend on per-row styling.

## 3. Step 1 — add a `state` command

Teach your binary to answer two questions and exit:

```console
$ yourapp state            # one short line, exit 0
Kiosk idle
$ yourapp state --json     # one JSON object, exit 0
{"locked":false,"page":"news"}
```

Rules that keep you a good citizen:

- **Read a cached value; never start the GUI.** The plugin's `timeoutSeconds` kills a slow call
  (default 10 s, maximum 30 s), so the state call must read a small file, not launch the app.
- **Print a line even when idle.** A blank first line makes the menu bar item look empty and broken.
- **Exit 0.** Non-zero output still shows, but the plugin card flags the run in red.
- **Never print a password, token or secret** in either mode. The line is visible next to the clock,
  and the JSON is shown in the dashboard preview.

### Example, POSIX shell

```sh
#!/bin/sh
# yourapp state [--json]
case "$1" in
  state)
    locked=$(cat "$HOME/.yourapp/locked" 2>/dev/null || echo false)
    page=$(cat "$HOME/.yourapp/page" 2>/dev/null || echo none)
    if [ "$2" = "--json" ]; then
      printf '{"locked":%s,"page":"%s"}\n' "$locked" "$page"
    elif [ "$locked" = "true" ]; then
      printf 'Locked: %s\n' "$page"
    else
      printf 'Idle\n'
    fi
    ;;
esac
```

### Example, Swift

A single entry point checks for the `state` verb **before** the GUI starts:

```swift
import Foundation

// Answer the command line first, so `yourapp state` never opens a window.
if CommandLine.arguments.dropFirst().first == "state" {
    let asJSON = CommandLine.arguments.contains("--json")
    let state = AppState.loadCached()   // reads ~/.yourapp/*.json — no UI, fast
    print(asJSON ? state.json : state.shortLine)
    exit(0)
}

// ... otherwise start the app as usual ...
```

Keep the cache file small and world-unreadable (`chmod 600`). Write it whenever the state changes,
and read it in the state command.

## 4. Step 2 — register a URL scheme

A dropdown row can only *open* a URL, so give your app a scheme it answers to — then a click hands
off to your app.

> **The open verb must be harmless.** `yourapp://open` brings the app forward and does nothing else.
> Anything that changes state (locking, clearing, deleting) must be confirmed **inside** the app,
> with the app's own authentication. A URL scheme is world-callable by any page or process.

### macOS — `Info.plist`

```xml
<key>CFBundleURLTypes</key>
<array>
  <dict>
    <key>CFBundleURLName</key>
    <string>com.example.yourapp</string>
    <key>CFBundleURLSchemes</key>
    <array><string>yourapp</string></array>
  </dict>
</array>
```

Handle it in your app delegate:

```swift
func application(_ app: NSApplication, open urls: [URL]) {
    for url in urls where url.scheme == "yourapp" {
        NSApp.activate(ignoringOtherApps: true)
        // do nothing else — opening is the whole contract
    }
}
```

### Windows — registry

```
HKEY_CLASSES_ROOT\yourapp
  (Default) = "URL:yourapp protocol"
  "URL Protocol" = ""
HKEY_CLASSES_ROOT\yourapp\shell\open\command
  (Default) = "\"C:\Path\to\yourapp.exe\" \"%1\""
```

### Linux — desktop entry

```ini
[Desktop Entry]
Exec=yourapp %u
MimeType=x-scheme-handler/yourapp;
```

Pick a scheme that is obviously yours. Top Frame refuses to let a plugin declare `http`, `https`,
`file`, `data`, `javascript`, `blob`, `topframe` or `topframe-lid`.

## 5. Step 3 — write the wrapper plugin

A plugin is one JSON object: the manifest fields plus a `script` string. Paste it into
**Settings → Plugins → Paste plugin**, and Top Frame writes the package for you.

```json
{
  "id": "yourapp",
  "name": "Your App",
  "entry": "yourapp.sh",
  "refreshSeconds": 30,
  "timeoutSeconds": 5,
  "render": "menu-bar",
  "urlScheme": "yourapp",
  "script": "#!/bin/sh\n# Find the binary, print one line, then a dropdown.\nBIN=\"\"\nfor p in /usr/local/bin/yourapp /opt/homebrew/bin/yourapp \"$HOME/.local/bin/yourapp\"; do\n  [ -x \"$p\" ] && BIN=\"$p\" && break\ndone\nif [ -z \"$BIN\" ]; then\n  printf '%s\\n' 'Your App not installed'\nelse\n  line=$(\"$BIN\" state 2>/dev/null)\n  printf '%s\\n' \"${line:-Your App unavailable}\"\nfi\nprintf -- '---\\n'\nprintf 'Open Your App | href=yourapp://open\\n'\n"
}
```

What each part does:

- **`render: "menu-bar"`** keeps it out of the dashboard and puts the first line in the menu bar.
  Use `"dashboard"` or `"both"` if you would rather show a panel.
- **`refreshSeconds: 30`** re-runs the state line every half minute. Every run costs a process, so do
  not go below `15`.
- **The script prints the menu bar line first**, then `---`, then each row as `Title | href=…`.
- **`urlScheme: "yourapp"`** is what makes the `yourapp://open` row clickable. **Without it, Top
  Frame drops the custom-scheme href and the row is greyed out.** Declare exactly the one scheme you
  registered, with no trailing `://`.
- No `environment` and no `permissions.network`: the wrapper needs neither, and a pasted plugin
  cannot request the network anyway.

## 6. Step 4 — install and test

From the UI: paste the JSON, press **Install pasted plugin**, then toggle **Enabled** on the card and
press **Run now**.

From the CLI:

```console
$ topframe plugin install ~/Downloads/yourapp-plugin.json
$ topframe plugin enable yourapp
$ topframe plugin run yourapp
{"id":"yourapp","name":"Your App","exitCode":0,"items":[{"title":"Kiosk idle","options":{}},{"separator":true},{"title":"Open Your App","options":{"href":"yourapp://open"}}]}
```

What to look for:

- `exitCode` is `0`, and `items[0].title` is your menu bar line.
- The `href` survived. If a row shows no `options.href`, either the scheme is not declared in
  `urlScheme` or it is a scheme Top Frame refuses — the card and the run output will say so.
- `durationMs` is well under `timeoutSeconds`. If it is not, the state command is doing too much.

If something is wrong, the plugin card shows the exit code, the elapsed time and the **last stderr**
under a "Last stderr" disclosure. `topframe plugin list` prints the same record as JSON.

## 7. Step 5 — distribute

There are three install paths, and they share one code path in the app:

| Path | How |
| --- | --- |
| **Paste** | drop the JSON blob into Settings → Plugins → Paste plugin |
| **File** | `topframe plugin install ~/Downloads/yourapp-plugin.json` |
| **Folder** | a directory with `plugin.json` and an executable entry point |

A **pasted or file** plugin gets the strict rules (no network permission, 64 KiB caps, script written
at mode `0700`). A **folder** plugin may ask for the network if you need it, because you supplied it
locally. The curated gallery is a fourth path, pinned by SHA-256.

Publish the paste JSON in your README, or ship a `.json` file next to your binary. Either way, the
user never has to create a folder by hand.

## 8. Reference

### Manifest fields

| Field | Type | Default | Notes |
| --- | --- | --- | --- |
| `id` | string | — | lowercase letters, digits, `-`; unique; the install folder name |
| `name` | string | — | shown on the card and as the tooltip |
| `entry` | string | — | relative path to the script, e.g. `yourapp.sh` or `lib/run.sh` |
| `refreshSeconds` | number | `60` | 15–86400 |
| `timeoutSeconds` | number | `10` | 1–30; the run is killed after this |
| `environment` | string[] | `[]` | names of environment variables the user may set (≤ 32, safe keys only) |
| `permissions.network` | bool | `false` | refused for pasted and gallery installs |
| `render` | string | `both` | `menu-bar`, `dashboard` or `both` |
| `urlScheme` | string | — | one custom scheme this plugin's rows may open |

### Output format

```
menu bar line
---
Row title | href=https://example.com
Another row | href=yourapp://open
```

- Up to 500 lines, the dropdown shows up to 250 non-separator rows.
- A line that is exactly `---` is a separator.
- Rows are `Title | key=value | key=value`; `href` is the only attribute the menu bar acts on.
- `http` and `https` always work; a custom scheme works only if the manifest declares it in
  `urlScheme`.

### urlScheme rules

- Lowercase, 2–32 characters, letters/digits/`+`/`-`/`.`, starting with a letter.
- The dangerous set — `http`, `https`, `file`, `data`, `javascript`, `blob`, `topframe`,
  `topframe-lid` — can never be declared.
- The open action must be side-effect-free (see Step 2).

### Environment and sandbox

Each script runs in its own process group under a macOS sandbox profile, with a private cache
directory (`$TOPFRAME_CACHE`) and no network by default. Half a dozen `PATH`/`HOME`-style variables
are set; names like `PATH`, `DYLD_*` and `LD_*` cannot be declared as environment fields. Prefer
passing options as arguments over environment when you can.

## 9. Worked example: a kiosk app

A kiosk app that can lock a Mac to one web page. It ships a `kiosk` binary with `kiosk start`,
`kiosk stop` and `kiosk state`, and registers `kiosk://`.

First, the state command (this is all Top Frame needs from the app):

```sh
#!/bin/sh
# kiosk state [--json]
case "$1" in
  state)
    locked=$(cat "$HOME/Library/Application Support/Kiosk/state" 2>/dev/null || echo idle)
    if [ "$2" = "--json" ]; then
      printf '{"locked":%s,"mode":"%s"}\n' \
        "$([ "$locked" = idle ] && echo false || echo true)" "$locked"
    elif [ "$locked" = idle ]; then
      printf 'Kiosk idle\n'
    else
      printf 'Kiosk: %s\n' "$locked"
    fi
    ;;
esac
```

Then the wrapper, pasted into Top Frame:

```json
{
  "id": "kiosk",
  "name": "Kiosk",
  "entry": "kiosk.sh",
  "refreshSeconds": 30,
  "timeoutSeconds": 5,
  "render": "menu-bar",
  "urlScheme": "kiosk",
  "script": "#!/bin/sh\nBIN=\"\"\nfor p in /usr/local/bin/kiosk /opt/homebrew/bin/kiosk \"$HOME/.local/bin/kiosk\"; do\n  [ -x \"$p\" ] && BIN=\"$p\" && break\ndone\nif [ -z \"$BIN\" ]; then\n  printf '%s\\n' 'Kiosk not installed'\nelse\n  line=$(\"$BIN\" state 2>/dev/null)\n  printf '%s\\n' \"${line:-Kiosk unavailable}\"\nfi\nprintf -- '---\\n'\nprintf 'Open Kiosk | href=kiosk://open\\n'\n"
}
```

Installed and run, this produces:

```
Kiosk idle
---
Open Kiosk            (opens kiosk://open)
```

The app owns start/stop and its own confirmation; Top Frame owns the one line and the click.

## 10. Checklist

- [ ] `yourapp state` prints one short line (≤ 24 chars), exits 0, prints nothing secret.
- [ ] `yourapp state --json` prints one JSON object.
- [ ] The state call reads a cache file and returns in well under `timeoutSeconds`.
- [ ] `yourapp://open` brings the app forward and does nothing else.
- [ ] The wrapper sets `urlScheme` to that exact scheme.
- [ ] `topframe plugin run yourapp` shows `exitCode: 0` and the `href` in `items`.
- [ ] The wrapper is installed disabled, then enabled deliberately.

## 11. Troubleshooting

**The menu bar item is empty.** The first line was blank. Print a line even when idle.

**A row is greyed out.** Its `href` was dropped. `http`/`https` always work; a custom scheme needs
`urlScheme` in the manifest, spelled exactly.

**`exitCode` is not 0 / the card is red.** Your script failed or was killed. Check "Last stderr" on
the card, and that the entry script is executable and uses `#!/bin/sh` (or another absolute
interpreter).

**The run times out.** The state command is starting the GUI or doing slow I/O. Read a cache file
instead; raise `timeoutSeconds` only as a last resort (max 30).

**Nothing runs at all.** Plugins install **disabled**. Enable it, then press **Run now**.

**The state is stale.** It refreshes on `refreshSeconds`; press **Run now** to force it.

---

Printed from Top Frame with `topframe guide`. The one-page contract is
[docs/TOP-BAR-COMPATIBLE.md](TOP-BAR-COMPATIBLE.md); the plugin format is
[docs/PLUGINS.md](PLUGINS.md).
