# UNIFIED OS — RAM Budget and Measurement Plan

- **Status:** Phase 0 planning estimates, corrected on 2026-12-26 per owner decisions. **No memory value in this document has been measured on UNIFIED OS.**
- **Owner-confirmed metric rules:**
  - The **200 MiB** target is an **idle desktop user-space PSS** stretch target and is **not a release blocker**.
  - User-space PSS, kernel memory, cache, and system-wide memory/working set are **measured and reported separately**.
  - The **2 GB device class** remains an important target; it is evaluated using system-wide idle working-set headroom while also reporting user-space PSS, kernel, and cache separately.
- **Related:** `docs/ARCHITECTURE.md`, `reports/PHASE0_FEASIBILITY.md`.
- **Rule:** Estimates in this document are never presented as measurements. A target is "met" only with recorded benchmark conditions, image version/artifact, and methodology.

## 1. Targets and metric ownership

| Target | Metric used for the target | Status |
|---|---|---|
| **200 MiB idle desktop stretch** | Desktop Lean `user_pss_mib` at idle ≤200 MiB (all user-space processes; excludes kernel, cache, and system-wide working-set accounting) | **Aspirational stretch; unmeasured; high risk; NOT a release blocker** |
| **2 GB device class** | `system_working_set_mib` (system-wide idle working set; proposed ceiling ≤512 MiB after baseline measurement) with user-space PSS, kernel, and cache reported separately | **Unverified**; important device target |
| **4 GB device class** | `system_working_set_mib` (proposed ceiling ≤768 MiB after baseline measurement) with the other metrics reported separately | **Unverified** |

The 200 MiB target applies only to the deliberately reduced **Desktop Lean** profile at idle after login, with no user applications, no XWayland, no PipeWire/WirePlumber, no Waydroid/Wine, and no portal/keyring daemons active. It is **not** a whole-product promise for Standard or compatibility modes, and it is not a system-wide RAM cap.

## 2. Measurement definitions (kept separate)

All values are reported in MiB (binary MiB, `/proc/meminfo` kB / 1024) with raw fields retained. Do not combine, subtract, or redefine these metrics after results are known.

### 2.1 `user_pss_mib` — target metric for the 200 MiB stretch

- Sum of `Pss:` for every **user-space process** (both root-owned system daemons and logged-in user processes) read from `/proc/<pid>/smaps_rollup`, or via `smem` with PSS accounting.
- PSS divides shared pages among processes that map them, avoiding double counting of shared libraries.
- Kernel threads are excluded. Kernel memory, page cache, buffers, GPU memory not represented in process PSS, and hardware/firmware memory are excluded.
- `horizon-shell`, GTK libraries' process mappings, systemd/udev/D-Bus/NetworkManager/iwd/Polkit/labwc/greetd and all other user-space processes **are included** because they are user-space processes. "Desktop Lean" controls which processes exist; it does not exclude system daemons from the metric.
- Reading every process may require root in the disposable test VM; the benchmark records that it did so and verifies no processes were omitted because of permissions.

### 2.2 Kernel memory — reported separately, never included in `user_pss_mib`

There is no single exact "kernel memory" total in `/proc/meminfo`. Report these raw fields individually (converted to MiB where appropriate):

- `Slab`, `SReclaimable`, `SUnreclaim`
- `KernelStack`
- `PageTables`
- `VmallocUsed`
- `CmaTotal`, `CmaFree` (when present)
- `Kernel/User page tables isolation` and other architecture-specific fields only if present

A **labelled subset** `kernel_nonreclaimable_subset_mib = SUnreclaim + KernelStack + PageTables` may be reported to aid comparison, but it is **not complete kernel memory** (it excludes drivers and other kernel allocations not represented by those fields). Do not call it "total kernel memory" and do not add it to `user_pss_mib` for the 200 MiB target.

### 2.3 `system_working_set_mib` — device-headroom metric, reported separately

- `MemTotal - MemAvailable` from `/proc/meminfo` at the sampling instant.
- This is a system-wide used-memory view and includes unreclaimable kernel/driver allocations, non-reclaimable caches, and the current user-space footprint. It is not the same as `user_pss_mib`; it is the primary metric for the 2 GB / 4 GB device-class ceilings.
- Also record `MemTotal`, `MemFree`, `MemAvailable`, swap and zram statistics so the difference is auditable.

### 2.4 Cache and reclaimable memory — reported separately

- Report `Buffers`, `Cached`, `SReclaimable`, and other cache-related fields from `/proc/meminfo` separately.
- Page cache/buffers are reclaimable and can vary with boot history and package/disk activity. Do not subtract them from `user_pss_mib` to lower that metric (they are already excluded by definition), and do not hide them inside a single "RAM used" claim.
- If `MemAvailable` already accounts for reclaimable cache, explain that in the report; still show raw cache fields.

### 2.5 Benchmark protocol (Phase 3, after a KVM/physical test environment exists)

- Boot a fresh image to the desktop, log in, open no user applications, keep the display on, network connected and idle. Do not use TCG for memory/timing acceptance; KVM or physical hardware only. TCG/llvmpipe functional runs may be recorded separately with that label.
- Record environment: image version/checksum, kernel, QEMU version/flags or hardware model, vCPU/RAM, resolution, renderer (GPU model vs llvmpipe), zram/swap configuration, compositor/shell/service package versions, and locale/font setup if relevant.
- Wait 10 minutes after login for startup activity to settle, then sample every 10 seconds for 20 minutes (30 minutes after login total). Run three fresh boots; report median and min/max across runs and within-run samples.
- At each sample capture: `/proc/<pid>/smaps_rollup` PSS per process (or `smem` snapshot), `/proc/meminfo` raw fields, `free -m`, zram/swap, `systemd-cgtop`, and process-presence assertions (GTK process count, XWayland, PipeWire/WirePlumber, portal/keyring daemons, Waydroid/LXC, Wine).
- Repeat for Desktop Standard and Desktop Lean; test zram off and on; measure compatibility layers before start, while active, and after stop to verify return toward baseline.
- Results go into `reports/PHASE3_MEMORY_RESULTS.md` with separate passed/failed/skipped/not-tested tables and separate columns for user-space PSS, kernel fields, cache, and system working set.

Tooling: `smem 1.5-3` is available in trixie; `/proc` parsing uses a small script. No benchmark script has been executed yet.

## 3. Estimated idle budget (not measured; estimates separated from measurements)

Planning **estimates** only, in MiB. Ranges reflect uncertainty in GTK4 resident size, libc/runtime sharing, daemon configuration, and measurement environment. They are deliberately wide, not measured vendor values.

### 3.1 Estimated user-space PSS (the 200 MiB target applies only to this table's total)

| Component / group (user-space processes only) | Desktop Lean estimate | Desktop Standard estimate | Notes |
|---|---:|---:|---|
| systemd, udev, journald, logind, system D-Bus and basic user-space helpers | 25–45 | 25–45 | Core Debian systemd userland. |
| greetd residual + session supervisor | 2–5 | 2–5 | Greeter compositor (`cage`) and greeter GTK process must be gone after login. |
| labwc + wlroots + libseat/libinput | 15–30 | 15–30 | Single compositor; XWayland excluded while idle. |
| `horizon-shell` (single GTK4 process) | 40–70 | 40–70 | Largest controllable first-party cost. A multi-process GTK design would multiply this and break the stretch case. |
| `horizon-core` (non-GTK Rust user service) | 5–12 | 5–12 | Could be merged into shell later if measurement requires. |
| Networking | 4–9 (`systemd-networkd` + iwd) | 10–20 (NetworkManager + iwd/wpa_supplicant) | Depends on Wi-Fi hardware and whether NetworkManager uses iwd backend vs wpa_supplicant. |
| Audio at idle | 0–2 (ALSA only) | 0–2 (ALSA; PipeWire socket activation not triggered) | PipeWire/WirePlumber active cost is additional and listed in Section 3.2. |
| Polkitd | 5–10 | 5–10 | Needed for principled privileged actions; not removed in Lean. |
| UPower, UDisks2, portals, keyring, other platform services | 0–8 (D-Bus activated/dormant where possible) | 8–18 | D-Bus activation may bring services up when queried; verify with process-presence assertions. |
| Misc (getty/login helpers, transient units, small resident processes) | 5–12 | 5–12 | Slack for small processes. |
| **Estimated idle user-space PSS** | **~100–205** | **~115–225** | **Estimate; not measured. This is the only column total compared to the 200 MiB target.** |

### 3.2 Kernel, cache, and active-feature estimates (kept separate from Section 3.1)

| Item | Desktop Lean estimate | Desktop Standard estimate | Accounting notes |
|---|---:|---:|---|
| Kernel/driver overhead estimate | 45–80 | 45–80 | **Not part of `user_pss_mib` or the 200 MiB target.** Very environment-dependent; report actual kernel fields separately per Section 2.2. |
| Combined planning estimate (Section 3.1 total + kernel estimate) | ~145–285 | ~160–305 | **Not the 200 MiB metric.** A rough planning total only; not a measured `system_working_set_mib` and not a substitute for Section 2.3. |
| Reclaimable cache | Not predicted; measure raw fields | Not predicted; measure raw fields | Buffers/Cached/SReclaimable vary with boot history; report separately. |
| PipeWire + WirePlumber while active | 0 at idle; +20–40 when active | 0 at idle; +20–40 when active | User-space PSS addition while running; Waydroid package requires PipeWire-Pulse or PulseAudio installed, not necessarily running at idle. |
| XWayland while active | +10–25 (estimate) | +10–25 (estimate) | Expected 0 at idle with lazy persistence; verify. |
| Wine application | Application-dependent; often hundreds of MiB | Same | Not part of idle budget; no full Windows VM. |
| Waydroid container | Not budgeted for 2 GB; expected to be large (hundreds of MiB to >1 GiB class) | Optional only | Not measured; must be on demand and measured in Phase 5. Do not claim it fits 2 GB without evidence. |

**Estimate vs measurement separation:** Section 3 values are pre-implementation estimates. Phase 3 results must appear in separate measured tables with their own environment and raw data; estimates are not repeated as results. Combined planning totals must never be presented as `user_pss_mib` or as a measured system working set.

## 4. 200 MiB stretch analysis

Under the corrected metric (`user_pss_mib` only), the Lean estimate is **~100–205 MiB**, so the 200 MiB stretch sits near the top of the estimated range rather than far below the combined system estimate. It is still **unmeasured and high risk**.

Reaching user-space PSS ≤200 MiB would require most of the following to be true simultaneously:

- `horizon-shell` is the **only** first-party GTK process and stays near the low end of its range (≤~45–50 MiB).
- No PipeWire/WirePlumber, no portal daemon, no keyring daemon, no UPower/udisks daemon if not D-Bus activated, and no XWayland at idle.
- NetworkManager is replaced by `systemd-networkd` + iwd in Lean.
- `horizon-core` and supervisor stay tiny or are merged into the shell.
- System user-space daemons (systemd, udev, journald, D-Bus, Polkit, labwc, etc.) stay lean; kernel/driver differences do not change this PSS metric but affect the separate 2 GB working-set target.
- No accessories (Bluetooth, printer, scanner, package update notifier) start background processes.

**Risk assessment:** high, primarily because `horizon-shell` GTK4 resident size and system userland overhead are not yet measured. Even if Lean meets 200 MiB on one machine, it may fail on another configuration; any result must be environment-specific and reported as such.

**If Phase 3 measures above 200 MiB:** report the miss and the measured value; keep the stretch target as unmet or ask the owner to revise it. Options include merging `horizon-core`/supervisor into the shell, removing optional services, or tightening Lean further, but the metric must not be redefined after seeing results. The 200 MiB target is **not a release blocker**.

## 5. Proposed release and regression thresholds

These become active only after a Phase 3 baseline exists on a defined reference VM/hardware; before that they are proposals. Thresholds are applied to each metric separately, not to a combined number.

| Gate | Proposed rule | Notes |
|---|---|---|
| Lean idle hard invariants | Exactly one first-party GTK process (`horizon-shell`); **0** XWayland processes; **0** PipeWire/WirePlumber processes; **0** Waydroid/LXC/Wine processes at idle | Functional check; failure blocks calling an image "Lean idle". |
| 200 MiB stretch | Lean `user_pss_mib` ≤200 MiB | **Stretch only; not a release blocker** (owner-confirmed). |
| Standard idle ceiling, 2 GB class | `system_working_set_mib` ≤512 MiB on the defined 2 GB reference environment; report `user_pss_mib`, kernel fields and cache separately | Proposed, to be confirmed after baseline; 2 GB class remains important. |
| Standard idle ceiling, 4 GB class | `system_working_set_mib` ≤768 MiB | Proposed; confirm baseline. |
| Regression trigger (each metric separately) | Investigate if `user_pss_mib` **or** `system_working_set_mib` increases by >10% **or** >25 MiB versus previous baseline | Same environment/configuration required; investigate cache/kernel anomalies separately rather than masking them. |
| Regression block (each metric separately) | Block release if `user_pss_mib` **or** `system_working_set_mib` increases by >15% **or** >40 MiB unless owner approves a documented exception | No combining metrics to hide an increase. |
| Shell GTK process count | Must remain 1; any new GTK daemon requires an ADR and memory evidence | Enforced in Lean and Standard. |
| Boot/unlock time | Measured only on KVM/physical hardware; baseline after Phase 2/3; TCG timings are functional-only | No numeric boot-time claim in Phase 0. |
| Compatibility cleanup | After stopping Wine/Waydroid/XWayland/PipeWire test workloads, user-space PSS and working set return within regression thresholds of baseline within a defined settling window | Measured in Phase 5. |

## 6. Current status

| Item | Status |
|---|---|
| Phase 0/1 RAM benchmark | **Not tested** — no image exists, no QEMU build run. |
| Desktop Standard idle | **Not measured**; estimated user-space PSS ~115–225 MiB, kernel estimate 45–80 MiB, combined planning estimate ~160–305 MiB. |
| Desktop Lean idle | **Not measured**; estimated user-space PSS ~100–205 MiB, kernel estimate 45–80 MiB, combined planning estimate ~145–285 MiB. |
| 200 MiB stretch (`user_pss_mib`) | **Not met / not claimed**; stretch only, not a release blocker; high risk. |
| 2 GB / 4 GB device classes | **Not validated**; system working-set ceilings are proposals. |
| Wine / Waydroid memory | **Not measured**; expected large, on demand only. |
| Physical ASUS X455LAB memory | **Not tested**. |

## 7. What would change these estimates

- Replacing networkd/iwd with NetworkManager in Lean, enabling PipeWire at login, or running a portal/keyring daemon continuously.
- Adding a second GTK process (bar, notification daemon, launcher, control center) — likely breaks the 200 MiB user-space PSS stretch.
- Starting the Waydroid container at boot or leaving it running after logout.
- Enabling Bluetooth, printing, indexing, update applets, or background sync services by default.
- Kernel/driver/firmware differences, high-DPI scaling, large icon/font caches, or software rendering under QEMU (which changes user-space llvmpipe memory and is not physical-GPU evidence).
- Merging `horizon-core`/supervisor into `horizon-shell` to reduce process overhead; evaluate against maintainability/security.

## 8. Next steps

- **Phase 1:** no memory claims; mark RAM as not measured. Include the benchmark environment fields in CI/artifact docs. The first minimal ISO excludes non-free firmware; do not infer memory from it.
- **Phase 2:** build single-process shell/session and verify the hard invariants functionally in QEMU; collect preliminary numbers labeled as QEMU/llvmpipe and not acceptance measurements.
- **Phase 3:** execute the full protocol on KVM/physical hardware for Standard and Lean; publish `reports/PHASE3_MEMORY_RESULTS.md`; decide whether the 200 MiB user-space PSS stretch is reachable; activate regression thresholds.
- **Phase 5:** measure compatibility layers before/during/after and verify cleanup.
