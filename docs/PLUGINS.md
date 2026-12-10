# Plugins

Use **Dashboard → Plugins** to install, enable, retry, or remove a plugin. Gallery installs accept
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
