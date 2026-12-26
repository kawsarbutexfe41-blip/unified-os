# UNIFIED OS Performance Report

- **Report date:** 2026-12-26
- **Overall result: NOT TESTED / NOT MEASURED** — no ISO exists yet and no VM memory measurement has been executed.
- **Note:** this file is a placeholder. `scripts/test-performance.sh` + `scripts/perf_report.py` regenerate it from the real run (and write `artifacts/performance-results.json`). The generated report is authoritative once CI has run.

## 1. Method (implemented, not yet executed)

- Live ISO booted in QEMU (BIOS, `-vga std`) with `-m 2048` and `-m 4096` (`PERF_VMS`), default **Desktop Lite** performance mode.
- Sign-in as `user` / `live` through the real greeter via QEMU monitor `sendkey`.
- `unified-desktop-marker.service` sees a FAT disk labelled `UNIFIEDPERF` and runs the read-only in-guest probe `/usr/libexec/unified-perf-probe.sh`.
- The probe closes the auto-opened installer, samples idle memory, then launches each catalog application one at a time and records its **PSS** and **RSS**.
- Counters are read from the guest kernel (`/proc/meminfo`, `/proc/<pid>/smaps_rollup`, session cgroup memory) and reported separately: MemTotal, MemAvailable, Used, Buffers, Cached, SReclaimable, Kernel cache, Shmem, Swap, Slab, KernelStack, PageTables, total PSS, user-space PSS, user-space RSS, session cgroup PSS, top-20 processes by PSS.
- `scripts/perf_report.py` parses `UNIFIED_PERF_*` serial lines into JSON + Markdown.

## 2. VM configurations tested

| VM | RAM | vCPU | Firmware | Acceleration | Status |
|---|---|---|---|---|---|
| 2048 MiB | 2048 MiB | 2 | BIOS (SeaBIOS) | KVM if available, else TCG (labelled) | **NOT TESTED** |
| 4096 MiB | 4096 MiB | 2 | BIOS (SeaBIOS) | KVM if available, else TCG (labelled) | **NOT TESTED** |

## 3. Idle desktop memory (measured, signed-in session, no user applications launched)

**NOT MEASURED.** No values are reported until the probe runs.

## 4. Per-application memory (measured one app at a time after idle)

**NOT MEASURED.** The probe covers the 13 catalog applications: Files, Settings, Task Manager, Terminal, Text Editor, Image Viewer, Browser, Archive Manager, System Information, Application Center, Compatibility Center, Diagnostics Center, Installer.

## 5. Targets and checks

| Target | Value | Kind | Status |
|---|---|---|---|
| Idle desktop user-space PSS | ≤ 200 MiB | **Stretch target only — not a release blocker** | NOT MEASURED |
| MemAvailable headroom at idle | ≥ 100 MiB | Heuristic check reported by `perf_report.py` | NOT MEASURED |
| 2 GB VM usability | Desktop Lite default boots and signs in within 2048 MiB | Important target | NOT TESTED |
| 4 GB VM | Secondary measurement point | Informational | NOT TESTED |

## 6. Measured vs estimated

- **MEASURED:** nothing yet.
- **ESTIMATED / DESIGN TARGETS (not measurements):** `docs/RAM_BUDGET.md` contains design budgets (for example the 200 MiB idle user-space PSS stretch target). They are planning figures, not results.
- **TCG caveat:** on GitHub-hosted runners without `/dev/kvm`, QEMU uses TCG software emulation. Boot and launch timings are slow and are **not** performance measurements; memory counters come from the guest kernel and are unaffected by CPU emulation speed. The report labels the acceleration mode used.
- **Not measured in this release:** non-default performance modes (Ultra Lite, Desktop Standard, Compatibility Mode), VirtualBox memory use, physical hardware, swap/zram behaviour, CPU usage benchmarks.

## 7. Evidence logs (produced by CI)

- `artifacts/logs/perf-2048.log`, `artifacts/logs/perf-4096.log`
- `artifacts/performance-results.json`
