# Plugins

Use **Settings → Plugins** to install, enable, retry, or remove a plugin. There are four install
paths, and they share one code path in the app:

| You type | What happens |
| --- | --- |
| an **app code**, e.g. `kiosk` | Top Frame writes the standard menu-bar bridge for that app, **locally** |
| a **folder** | a local package with `plugin.json` and an executable entry point |
| **pasted JSON** | one object carrying the manifest and its own `script` |
| `gallery:ID` or an allowlisted URL | a curated, SHA-256-pinned entry |

The **code** path is the shortest and the one most apps want: nothing is downloaded or fetched,
because Top Frame generates the script itself from the [top-bar convention](TOP-BAR-COMPATIBLE.md).
See [COMPATIBLE-APPS.md](COMPATIBLE-APPS.md) for the codes that already work.

A local package is a folder containing `plugin.json` and an executable entry point. Use
`topframe plugin install /path/to/package` to make a managed copy. `refreshSeconds` must be 15–86400
(default 60) and `timeoutSeconds` 1–30 (default 10); anything else is refused at install time.

```json
{
  "id": "build-status",
  "name": "Build status",
  "entry": "status.sh",
  "refreshSeconds": 60,
  "timeoutSeconds": 5,
  "environment": ["BUILD_LABEL"],
  "permissions": { "network": false },
  "render": "both"
}
```

`render` is `menu-bar`, `dashboard` or `both`. The optional `urlScheme` names one custom URL scheme
that this plugin's dropdown rows may open, which is how a wrapper hands a click back to the app it
drives; `http` and `https` rows always work and dangerous schemes can never be declared. See
[TOP-BAR-COMPATIBLE.md](TOP-BAR-COMPATIBLE.md).

## An app code

Type the app's name and press **Install**. Top Frame writes a short bridge — find the binary, call
`state`, offer `app://open` — and installs it **disabled**. Its manifest is fixed at refresh 30 s,
timeout 8 s and `render: menu-bar`. There is no file to prepare and
nothing to download. It works for any app that follows the convention in
[MAKING-YOUR-APP-COMPATIBLE.md](MAKING-YOUR-APP-COMPATIBLE.md).

```console
$ topframe plugin install kiosk
$ topframe plugin enable kiosk
$ topframe plugin run kiosk
```

The generated bridge is fixed, so a code can't do custom dropdown rows. If an app needs a richer
menu, install it as a folder or pasted JSON instead (below).

## Pasting a plugin

Press **Paste plugin** and paste one JSON object: the manifest fields above plus a `script` string
that becomes the entry file. Top Frame writes the package itself, so there is nothing to prepare on
disk.

```json
{
  "id": "kiosk-custom",
  "name": "Kiosk",
  "entry": "kiosk.sh",
  "refreshSeconds": 60,
  "timeoutSeconds": 5,
  "render": "menu-bar",
  "urlScheme": "kiosk",
  "script": "#!/bin/sh\nkiosk state --json\n"
}
```

Rules, because a pasted blob is code that came from somewhere else:

- **No network permission.** A paste with `"permissions": { "network": true }` is refused, the same
  as the gallery. Install a folder if you need it.
- The blob is capped at 64 KiB, the manifest at 64 KiB, and the script at 64 KiB.
- `entry` may name a subfolder (`lib/run.sh`); absolute paths and `..` are refused.
- The package is written at mode `0700`, the script at `0700`, and the script must be a fresh file —
  symlinks are not allowed anywhere in a package.
- The plugin still installs **disabled**. Nothing runs until you enable it and press **Run now**.

You can also save the same JSON as a file and install by path:
`topframe plugin install ~/Downloads/plugin.json`. The CLI and the UI share this path.

## The gallery

Curated entries are pinned by SHA-256: the app checks the index and the script hash before saving
either. Run `topframe plugin gallery` to list them and install one by its id:

```console
$ topframe plugin gallery
$ topframe plugin install gallery:hello-world
```

## Runtime

Each script runs in a separate process group under macOS sandbox rules, with a private cache
directory and no network permission by default. Environment values can be set only for the names
declared in the manifest. The health inspector shows elapsed time, exit status and recent stderr.
Time-limited plugins pause until you enable them again.

What the sandbox allows, so a script can be written against it:

- reads of the system paths a shell tool needs (`/usr`, `/bin`, `/sbin`, `/System`, `/dev`, the
  Homebrew prefixes, the plugin's own folder, `/private/etc/ssl` and the resolver and hosts files)
- writes only to the plugin's cache directory and to `/dev/null`, so `2>/dev/null` is fine but
  nothing outside the cache is — that includes your home folder and `/tmp`
- sockets only when the manifest asks for `permissions.network`, and that covers loopback too; a
  bridge that talks to its own local service still has to declare it

On Linux and Windows there is no `sandbox-exec`, so plugins refuse to run there rather than running
unsandboxed; `topframe plugin run` says so.

Print the menu bar text first — it is drawn as-is, clipped at 24 characters. A line that is exactly
`---` begins the dropdown; every other line is a row, and at most 250 rows are drawn. Top Frame supports
dashboard output, native menu bar text and HTTP(S) links from xbar-style rows. You can retain
other xbar attributes in shared scripts. Top Frame does not launch arbitrary xbar terminal commands.

Built-in themes are available with `topframe theme install nord-light`. Theme URLs use a JSON
object with `id`, `name`, `scheme`, and a `vars` object of approved hex color tokens. The CLI
applies theme selections through the dashboard when it next reads the setting.
