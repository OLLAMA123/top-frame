# Plugins

Use **Settings → Plugins** to install, enable, retry, or remove a plugin. Gallery installs accept
the gallery ID or exact asset URL. The app checks the index and script SHA-256 before saving either.
Run `topframe plugin gallery` to list verified entries and `topframe plugin install hello-world`
to install the example with execution disabled.

A local package is a folder containing `plugin.json` and an executable entry point. Use
`topframe plugin install /path/to/package` to make a managed copy.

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

## Pasting a plugin

The three install paths are a folder, a gallery entry, and **a blob you paste**. In
**Settings → Plugins**, press **Paste plugin** and paste one JSON object: the manifest fields above
plus a `script` string that becomes the entry file. Top Frame writes the package itself, so there is
nothing to prepare on disk.

```json
{
  "id": "kiosk",
  "name": "Kiosk",
  "entry": "kiosk.sh",
  "refreshSeconds": 60,
  "timeoutSeconds": 5,
  "render": "menu-bar",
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
`topframe plugin install ~/Downloads/kiosk-plugin.json`. The CLI and the UI share this path.

See [TOP-BAR-COMPATIBLE.md](TOP-BAR-COMPATIBLE.md) for the convention that lets a plugin wrap a
separate app — including a copy-pasteable example.

## Runtime

Each script runs in a separate process group under macOS sandbox rules, with a private cache
directory and no network permission by default. Environment values can be set only for the names
declared in the manifest. The health inspector shows elapsed time, exit status and recent stderr.
Time-limited plugins pause until you enable them again.

Print the menu bar text first. A line containing `---` begins the dropdown. Top Frame supports
dashboard output, native menu bar text and HTTP(S) links from xbar-style rows. You can retain
other xbar attributes in shared scripts. Top Frame does not launch arbitrary xbar terminal commands.

Built-in themes are available with `topframe theme install nord-light`. Theme URLs use a JSON
object with `id`, `name`, `scheme`, and a `vars` object of approved hex color tokens. The CLI
applies theme selections through the dashboard when it next reads the setting.
