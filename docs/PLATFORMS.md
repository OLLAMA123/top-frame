# Platforms

Top Frame is a macOS app. This page is the honest state of the Windows and Linux work: what is
already portable, what the boundary looks like, and what is left.

**Windows and Linux are not supported yet.** A release for them would not run. What exists today is
the foundation the port is built on, and a measured list of what is missing.

## What is true today

| | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Builds from this tree | yes | no | no |
| Tray / menu bar item | yes | planned | planned |
| Dashboard, settings, plugins, history, alerts, CLI, MCP | yes | shared code, not yet building | shared code, not yet building |
| System stats, sensors, battery, Wi-Fi | yes | no | no |
| Hide menu bar icons | yes | not applicable | not applicable |
| Keep awake, charge limit, lid action | yes | no | no |

"Shared code, not yet building" is the important cell. The dashboard, settings, plugin runtime,
history, alerts, CLI and MCP layer are written to be platform-neutral, but they still reach for
macOS APIs in a few places, so the crate does not compile elsewhere yet.

## The boundary

`src-tauri/src/platform/` owns the contract:

- `platform::capabilities()` returns a `Capabilities` struct: one boolean per platform-bound feature
  plus the OS id. It is compiled from the target triple, not detected at runtime, so a portable
  build cannot claim a feature it does not have.
- `platform::unsupported_action()` maps a CLI action to the capability that gates it, and the CLI
  refuses it with a plain message rather than failing somewhere deeper.
- The dashboard reads `capabilities()` from the `dash` payload and shows a **Portable build** card
  listing exactly what is missing, instead of offering switches that do nothing.
- `topframe platform` prints the same contract, including when the app is not running:

  ```console
  $ topframe platform
  Full native support.

  { "os": "macos", "native": true, "system_stats": true, ... }
  ```

A `Capabilities` field flips to `true` on a platform **after** that feature works there. Until then
the UI says so.

Note the difference between two kinds of "supported": `Capabilities` is per platform (macOS has
sensors, Windows does not yet), while runtime checks inside a module are per machine (macOS 27 for
icon hiding, macOS 26.4 on a laptop for the charge limit, a lid for the lid action). The dashboard
shows both.

## The gap, measured

`cargo check --target x86_64-pc-windows-msvc` on 2.1.0 reports **161 errors across 18 files**. They
fall into four groups, all mechanical:

| Group | Examples | Roughly |
| --- | --- | --- |
| Unix process control | `libc::kill`, `setpgid`, `setpriority`, `getrusage`, `SIGSTOP` | ~30 sites |
| Resource limits and identity | `setrlimit`, `rlim_t`, `getuid`, `geteuid`, `getppid` | ~15 sites |
| Unix-only std and tokio | `std::os::unix::process::CommandExt`, `tokio::net::UnixListener` | ~10 sites |
| Objective-C in shared files | `objc2` imports in `widget`, `layouts`, `modes`, `bar` | ~20 sites |

The rest is fallout: modules the macOS shell owns and other files still import (`agents`, `iokit`,
`lid`, `system`, `extras`, `mach`), plus names that only exist on macOS (`localtime_r`).

The `Platforms` GitHub workflow compiles the tree for both targets on a schedule and publishes this
list as an artifact, so the number going down is visible.

## What 3.0 means

3.0 is the release where Windows and Linux actually run: tray item, dashboard, settings and system
stats on each, with `Capabilities` set truthfully per platform. The version only moves to 3.0 when
that is true, not when the work starts.

The order the port should go in, cheapest first:

1. **Shims for the Unix calls** (`kill`, limits, identity, local time). Mostly no-ops or
   `windows-sys` equivalents, and they unblock the shared core in one pass.
2. **The RPC transport**: replace the Unix socket with loopback TCP plus a token file on Windows.
   The protocol does not change.
3. **The shared core compiles** for Windows and Linux, checked in CI as a blocking job.
4. **System stats** through `sysinfo`, which already reports CPU, memory, disk and network on all
   three platforms. Windows then has a dashboard worth looking at.
5. **The tray and the tray menus**, the part that is genuinely different per platform.
6. **Windows and Linux specifics**: battery and power via `windows-sys` and `/sys`, keep-awake via
   `SetThreadExecutionState` and `systemd-inhibit`.

Icon hiding is macOS-only by nature: Windows and Linux do not have a menu bar to manage, so that
column stays empty rather than becoming a broken feature.

## Helping

If you want to take a slice, the first two items above need no design discussion and the workflow
artifact tells you exactly which files are involved. Open an issue naming the file you want and the
group you are taking.
