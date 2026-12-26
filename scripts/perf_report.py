#!/usr/bin/env python3
"""Parse UNIFIED_PERF_* serial-console probe output and write the performance
results JSON and PERFORMANCE_REPORT.md. Values reported are measured inside the
VM unless explicitly labelled otherwise."""
import argparse
import json
import os
import re
import sys

STRETCH_PSS_KB = 200 * 1024
HEADROOM_MIN_KB = 100 * 1024


def to_int(v, default=0):
    try:
        return int(str(v).strip())
    except Exception:
        return default


def mib(kb):
    return round(kb / 1024.0, 1)


def parse_log(path):
    info = {
        "meta": {}, "idle": {}, "post": {}, "apps": [], "procs_idle": [], "procs_post": [],
        "begin": False, "end": False, "apps_skipped": None,
    }
    if not path or not os.path.exists(path):
        return info
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            line = raw.strip("\r\n")
            if line.startswith("UNIFIED_PERF_BEGIN"):
                info["begin"] = True
                continue
            if line.startswith("UNIFIED_PERF_END"):
                info["end"] = True
                continue
            m = re.match(r"^UNIFIED_PERF_APP\s+(\S+)\s+(\d+)\s+(\d+)\s+(\S+)(.*)$", line)
            if m:
                info["apps"].append({
                    "app": m.group(1), "pss_kb": to_int(m.group(2)), "rss_kb": to_int(m.group(3)),
                    "status": m.group(4), "detail": m.group(5).strip(),
                })
                continue
            m = re.match(r"^UNIFIED_PERF_(IDLE|POST)_PROC\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(.*)$", line)
            if m:
                tag = m.group(1).lower()
                info["procs_" + tag].append({
                    "pid": to_int(m.group(2)), "uid": to_int(m.group(3)),
                    "pss_kb": to_int(m.group(4)), "rss_kb": to_int(m.group(5)),
                    "comm": m.group(6).strip(),
                })
                continue
            m = re.match(r"^UNIFIED_PERF_(IDLE|POST)_([A-Z0-9_]+)=(.*)$", line)
            if m:
                tag, key, val = m.group(1).lower(), m.group(2), m.group(3).strip()
                info[tag][key] = to_int(val) if re.fullmatch(r"-?\d+", val) else val
                continue
            m = re.match(r"^UNIFIED_PERF_([A-Z0-9_]+)=(.*)$", line)
            if m:
                key, val = m.group(1), m.group(2).strip()
                info["meta"][key] = to_int(val) if re.fullmatch(r"-?\d+", val) else val
                continue
            if "UNIFIED_PERF_APPS=SKIPPED" in line:
                info["apps_skipped"] = line
    return info


def vm_result(mem_mb, run, info):
    boot_ok = bool(to_int(run.get("boot_ok", 0)))
    session_ok = bool(to_int(run.get("session_ok", 0)))
    probe_end = bool(info["end"])
    probe_ok = session_ok and probe_end and info["begin"]
    idle = info["idle"]
    checks = {}
    if not session_ok:
        checks["desktop_session"] = "FAILED"
    else:
        checks["desktop_session"] = "PASSED"
    if idle:
        pss = to_int(idle.get("USERSPACE_PSS_KB", 0))
        if not session_ok:
            checks["idle_userspace_pss_stretch_200mib"] = "NOT TESTED"
        else:
            checks["idle_userspace_pss_stretch_200mib"] = "MET (stretch target)" if pss <= STRETCH_PSS_KB else "NOT MET (stretch target; not a release blocker)"
        avail = to_int(idle.get("MEMAVAILABLE_KB", 0))
        if not session_ok:
            checks["idle_memavailable_at_least_100mib"] = "NOT TESTED"
        else:
            checks["idle_memavailable_at_least_100mib"] = "PASSED" if avail >= HEADROOM_MIN_KB else "FAILED"
    else:
        checks["idle_measurements"] = "NOT TESTED"
    result = "PASSED" if probe_ok else ("NOT TESTED" if not session_ok and not info["begin"] else "FAILED")
    return {
        "memory_mb": mem_mb,
        "result": result,
        "boot_ok": boot_ok,
        "session_ok": session_ok,
        "probe_started": info["begin"],
        "probe_complete": probe_end,
        "elapsed_seconds": to_int(run.get("elapsed_s", 0)),
        "note": run.get("note", ""),
        "mode": info["meta"].get("MODE", "unknown"),
        "kernel": info["meta"].get("KERNEL", "unknown"),
        "kernel_cmdline": info["meta"].get("KERNEL_CMDLINE", ""),
        "zram": info["meta"].get("ZRAM", "unknown"),
        "idle": idle,
        "post": info["post"],
        "apps": info["apps"],
        "apps_skipped": info["apps_skipped"],
        "top_processes_idle": info["procs_idle"][:12],
        "checks": checks,
    }


def fmt_row(cols):
    return "| " + " | ".join(str(c) for c in cols) + " |\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tsv", required=True)
    ap.add_argument("--out-json", required=True)
    ap.add_argument("--out-md", required=True)
    ap.add_argument("--generated", required=True)
    ap.add_argument("--accel", required=True)
    ap.add_argument("--accel-note", required=True)
    args = ap.parse_args()

    vms = {}
    for line in open(args.tsv, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line:
            continue
        p = line.split("|")
        while len(p) < 7:
            p.append("")
        mem = p[0]
        run = {"boot_ok": p[1], "session_ok": p[2], "probe_end": p[3], "elapsed_s": p[4], "log": p[5], "note": p[6]}
        info = parse_log(run["log"])
        vms[mem] = vm_result(to_int(mem), run, info)

    if not vms:
        overall = "NOT TESTED"
    elif all(v["result"] == "PASSED" for v in vms.values()):
        overall = "PASSED"
    elif all(v["result"] == "NOT TESTED" for v in vms.values()):
        overall = "NOT TESTED"
    else:
        overall = "FAILED"

    data = {
        "generated_utc": args.generated,
        "result": overall,
        "accel": args.accel,
        "accel_note": args.accel_note,
        "units": "KiB unless stated otherwise (1 MiB = 1024 KiB)",
        "stretch_target_idle_userspace_pss_kb": STRETCH_PSS_KB,
        "vms": vms,
    }
    os.makedirs(os.path.dirname(args.out_json), exist_ok=True)
    os.makedirs(os.path.dirname(args.out_md), exist_ok=True)
    with open(args.out_json, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2)

    w = []
    w.append("# UNIFIED OS Performance Report\n\n")
    w.append(f"Generated: {args.generated}\n\n")
    w.append(f"**Overall probe result: {overall}**\n\n")
    w.append(f"- Acceleration: **{args.accel.upper()}** — {args.accel_note}\n")
    w.append("- Source of every number below: **MEASURED** inside the running live VM (`/proc/meminfo`, `/proc/<pid>/smaps_rollup` Pss/Rss via the in-guest probe `unified-perf-probe.sh`) unless a row explicitly says NOT TESTED.\n")
    w.append("- Separate accounting is reported for: PSS (proportional set size), RSS, kernel components (Slab, KernelStack, PageTables), reclaimable cache (Buffers+Cached+SReclaimable), Shmem, and Used = MemTotal − MemAvailable.\n")
    w.append("- PSS sums are additive across processes; RSS double-counts shared pages and is shown only as a secondary figure.\n\n")

    w.append("## VM configurations tested\n\n")
    w.append(fmt_row(["VM RAM", "Acceleration", "Probe result", "Desktop session", "Probe complete", "Elapsed", "Performance mode", "Kernel", "Notes"]))
    w.append("|---|---|---|---|---|---|---|---|---|\n")
    for mem in sorted(vms):
        v = vms[mem]
        w.append(fmt_row([
            f"{mem} MiB", args.accel.upper(), v["result"],
            "PASSED" if v["session_ok"] else "FAILED", "PASSED" if v["probe_complete"] else "FAILED",
            f"{v['elapsed_seconds']}s", v["mode"], v["kernel"], v["note"] or "—",
        ]))
    w.append("\n")

    w.append("## Idle desktop memory (measured, signed-in session, no user applications launched)\n\n")
    keys = [
        ("MEMTOTAL_KB", "MemTotal"), ("MEMAVAILABLE_KB", "MemAvailable"),
        ("USED_KB", "Used (MemTotal − MemAvailable)"),
        ("BUFFERS_KB", "Buffers"), ("CACHED_KB", "Cached"), ("SRECLAIMABLE_KB", "SReclaimable"),
        ("KERNEL_CACHE_KB", "Reclaimable cache (Buffers+Cached+SReclaimable)"),
        ("SHMEM_KB", "Shmem"), ("SWAPTOTAL_KB", "SwapTotal"), ("SWAPFREE_KB", "SwapFree"),
        ("KERNEL_SLAB_KB", "Kernel Slab"), ("KERNELSTACK_KB", "KernelStack"), ("PAGETABLES_KB", "PageTables"),
        ("TOTAL_PSS_KB", "Sum of PSS, all processes"),
        ("USERSPACE_PSS_KB", "User-space PSS (all non-root processes)"),
        ("USERSPACE_RSS_KB", "User-space RSS (all non-root processes)"),
        ("SESSION_CGROUP_PSS_KB", "Session cgroup PSS (/user.slice)"),
    ]
    w.append(fmt_row(["Component"] + [f"{m} MiB VM (KiB)" for m in sorted(vms)] + ["Notes"]))
    w.append("|---|" + "---|" * len(vms) + "---|\n")
    for k, label in keys:
        vals = []
        for mem in sorted(vms):
            idle = vms[mem]["idle"]
            vals.append(idle.get(k, "NOT TESTED") if idle else "NOT TESTED")
        note = ""
        if k == "USERSPACE_PSS_KB":
            note = "includes shell, desktop apps, portals, polkit agent, notification daemon"
        if k == "SESSION_CGROUP_PSS_KB":
            note = "processes in systemd user session cgroups (shell + session services)"
        if k == "SWAPTOTAL_KB":
            note = "swap/zram optional; 0 = no swap configured"
        w.append(fmt_row([label] + vals + [note]))
    w.append("\n")

    w.append("## Per-application memory (measured one app at a time after idle)\n\n")
    for mem in sorted(vms):
        v = vms[mem]
        w.append(f"### {mem} MiB VM\n\n")
        if v["apps_skipped"]:
            w.append(f"NOT TESTED: {v['apps_skipped']}\n\n")
            continue
        if not v["apps"]:
            w.append("NOT TESTED: no per-application samples were captured.\n\n")
            continue
        w.append(fmt_row(["Application", "PSS (KiB)", "PSS (MiB)", "RSS (KiB)", "RSS (MiB)", "Status"]))
        w.append("|---|---|---|---|---|---|\n")
        for a in v["apps"]:
            w.append(fmt_row([
                a["app"], a["pss_kb"], mib(a["pss_kb"]), a["rss_kb"], mib(a["rss_kb"]), a["status"] + (" " + a["detail"] if a["detail"] and a["status"] == "ok" else ""),
            ]))
        w.append("\n")
        w.append("Values are the application's own process PSS/RSS after a 10 s settle time; launcher/shell and shared GTK libraries are attributed proportionally in PSS. Method: MEASURED.\n\n")

    w.append("## Top processes at idle (by PSS)\n\n")
    for mem in sorted(vms):
        v = vms[mem]
        w.append(f"### {mem} MiB VM\n\n")
        if not v["top_processes_idle"]:
            w.append("NOT TESTED: no idle process samples.\n\n")
            continue
        w.append(fmt_row(["PID", "UID", "PSS (KiB)", "RSS (KiB)", "Process"]))
        w.append("|---|---|---|---|---|\n")
        for p in v["top_processes_idle"]:
            w.append(fmt_row([p["pid"], p["uid"], p["pss_kb"], p["rss_kb"], p["comm"]]))
        w.append("\n")

    w.append("## Targets and checks\n\n")
    w.append(fmt_row(["Check", "Target", "Result by VM"]))
    w.append("|---|---|---|\n")
    for k, label, target in [
        ("desktop_session", "Desktop session reaches a signed-in horizon-shell", "2 GB and 4 GB VMs"),
        ("idle_userspace_pss_stretch_200mib", "Idle desktop user-space PSS ≤ 200 MiB — **stretch target only, not a release blocker**", "2 GB and 4 GB VMs"),
        ("idle_memavailable_at_least_100mib", "Idle MemAvailable ≥ 100 MiB (headroom heuristic for 2 GB usability)", "2 GB and 4 GB VMs"),
    ]:
        vals = []
        for mem in sorted(vms):
            vals.append(f"{mem} MiB: {vms[mem]['checks'].get(k, 'NOT TESTED')}")
        w.append(fmt_row([label, target, "; ".join(vals)]))
    w.append("\n")

    w.append("## Measured vs estimated\n\n")
    w.append("- **MEASURED**: every memory figure in the idle table, top-process table, and per-application table; whether the desktop session started; boot-to-probe elapsed time.\n")
    w.append("- **NOT MEASURED / NOT TESTED**: other performance modes (Ultra Lite, Desktop Standard, Compatibility Mode) in this run; VirtualBox (VMSVGA) memory use; physical hardware; GPU-accelerated rendering; WiFi/Bluetooth stacks. No seventh-mode figures are estimated or extrapolated in this report.\n")
    w.append("- Under TCG software emulation, elapsed times are slow and are not CPU performance measurements; the memory counters come from the guest kernel and do not depend on CPU emulation speed.\n")

    with open(args.out_md, "w", encoding="utf-8") as f:
        f.writelines(w)
    print("RESULT=" + overall)
    return 0 if overall == "PASSED" else 1


if __name__ == "__main__":
    sys.exit(main())
