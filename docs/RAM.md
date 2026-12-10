# Memory and CPU

Top Frame 1.0 release-candidate measurements on an M3 Max MacBook Pro (96 GB), macOS 27.2.1, with CPU, RAM and ping items, a loopback target and zero-second dashboard standby. "Footprint" is `footprint(1)`'s physical footprint, the number Activity Monitor calls Memory. `ps` RSS looks about four times larger because it counts shared framework pages.

| What | Footprint |
| --- | --- |
| Tray process at a fresh idle | **19 MB**, 9 threads |
| Tray process with Settings open | 23 MB |
| Settings process | 27 MB |
| Additional WebKit helpers | About 65 MB together |
| After closing Settings | **22 MB**, zero new WebKit helpers remaining |

The tray used about 0.30 CPU seconds over 33 seconds of idle sampling in this run. Measurements
vary with the Mac, enabled modules, sensors, and number of network targets.

## What keeps it small

1. No web view in the tray process (see ARCHITECTURE.md).
2. `opt-level = "s"`, fat LTO, `panic = "abort"`, stripped: 5.3 MB binary.
3. Tauri without default features (no brotli, no dynamic ACL), two tokio workers, a 1 MB sampler stack.
4. Selective refreshes. Heavy reads respond to visible modules, an open window, or enabled monitoring options.
5. `malloc_zone_pressure_relief` after start-up and after every UI close.

## Reproduce

```bash
cargo build --manifest-path src-tauri/Cargo.toml --release --features custom-protocol
scripts/measure-ram.sh src-tauri/target/release/barwatch
```
