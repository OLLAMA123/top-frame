## What and why

<!-- One or two sentences: what changes, and the problem it solves. -->

## Type

<!-- Tick one. -->

- [ ] Bug fix
- [ ] New feature
- [ ] Performance / memory
- [ ] Documentation / presentation
- [ ] Build / CI

## Checks

- [ ] `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` pass
- [ ] Idle memory and CPU are not worse (`scripts/measure-ram.sh`), or the cost is explained
- [ ] README / `docs/` updated if behaviour or public surface changed
- [ ] `node --check ui/app.js` (and `ui/mock.js` if touched)
- [ ] UI changes checked in the mock (`python3 -m http.server -d ui 8000` → `/#mock`) and in the app

## Screenshots (UI changes)

<!-- Before / after, light and dark if the change affects both. -->

## Security

<!-- Does this touch the root helper, the Unix socket, osascript, a private API, or argv built from
     user input? If so, say what protects it and link docs/SECURITY_ARCHITECTURE.md. -->

- [ ] This PR does not change privileged behaviour, **or** the change is described above

## Compatibility

<!-- `barwatch` is still the on-disk executable name, the bundle id is io.github.ollama123.barwatch
     and the cask zap paths depend on it. Do not rename these in a normal change. -->

- [ ] Internal `barwatch` identifiers (binary name, bundle id, zap paths) are unchanged