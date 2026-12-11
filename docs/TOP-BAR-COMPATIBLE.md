# Top-bar compatible apps

Top Frame shows a line in the menu bar and a small dropdown per plugin. That is enough to **drive a
separate app**: the plugin is a five-line script, the app does the work. This page is the convention
for that, so any app can be wrapped the same way.

It is not a way to embed another app. A plugin is a sandboxed script with no window and no network;
it cannot create a window or take over the screen. It can run a command and print a line, so the app
it wraps must expose a command-line interface.

## The contract

An app is **top-bar compatible** if it ships a binary that answers two questions and can be opened
by URL:

| Command | Must print | Example |
| --- | --- | --- |
| `app state` | exactly one short line for the menu bar (ASCII or one emoji) | `Kiosk idle` |
| `app state --json` | one JSON object, for the dropdown and for the dashboard | `{"locked":false}` |
| `app://open` | a URL scheme that opens the app | `kiosk://open` |

Rules that make a good citizen:

- **Keep the plain state line short** (about 24 characters). It sits next to the clock.
- **Exit 0 with a line even when idle.** A blank first line makes the menu bar item look empty.
- **Never print a password or a secret** in either mode. The plugin's output is visible in the menu
  bar and in the dashboard preview.
- **Never let the URL scheme perform a privileged action.** `open` opens; anything that changes state
  must be confirmed inside the app, with the app's own authentication.
- **Be fast.** The plugin's `timeoutSeconds` kills a slow command, so the state call should read a
  cached file, not start the app.

## The wrapper plugin

Paste this into **Settings → Plugins → Paste plugin**. Replace `kiosk` with your binary and `Kiosk`
with your name.

```json
{
  "id": "kiosk",
  "name": "Kiosk",
  "entry": "kiosk.sh",
  "refreshSeconds": 60,
  "timeoutSeconds": 5,
  "render": "menu-bar",
  "script": "#!/bin/sh\n# The app answers with one short line; the wrapper just prints it.\nline=$(/usr/local/bin/kiosk state 2>/dev/null)\nprintf '%s\\n' \"${line:-Kiosk unavailable}\"\nprintf -- '---\\n'\nprintf 'Open Kiosk | href=kiosk://open\\n'\nprintf 'Lock to a page... | href=kiosk://open\\n'\n"
}
```

What each part does:

- `render: "menu-bar"` keeps it out of the dashboard and puts the first line in the menu bar.
- `refreshSeconds: 60` re-runs the state line every minute. Set it to `15` if you want a countdown
  to tick faster; every plugin run costs a process, so do not go below `15`.
- The first `printf` is the menu bar line, `---` starts the dropdown, and each row after it is a
  title with an `href`, which Top Frame opens in the default browser (so a `kiosk://` link hands off
  to the app).
- No `environment` and no `permissions.network`: the wrapper needs neither, and a pasted plugin
  cannot request the network anyway.

Enable it, press **Run now** once, and the line appears. If it does not, the card shows the exit
status and the last stderr.

## Installing without pasting

Save the same JSON as a file and install it by path, which is the CLI's share of the same code path:

```console
$ topframe plugin install ~/Downloads/kiosk-plugin.json
$ topframe plugin enable kiosk
$ topframe plugin run kiosk
```

## Checklist

- [ ] `app state` prints one short line, exit 0, no secrets.
- [ ] `app state --json` prints one object.
- [ ] `app://open` opens the app and does nothing else.
- [ ] The state call reads a cached value and returns in well under the timeout.
- [ ] The wrapper is installed disabled, then enabled deliberately.
