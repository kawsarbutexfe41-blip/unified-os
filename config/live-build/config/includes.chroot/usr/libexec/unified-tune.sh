#!/bin/bash
# UNIFIED OS 1.0 — Adaptive hardware tuning (runs once per boot as root, <40 ms,
# 0 MB resident). Applies MGLRU, THP madvise, CPU governor and a hardware tier.
# ZRAM itself is handled by zram-tools (zstd); nothing here stays in memory.
set -u

# Linux 6.12 MGLRU (Multi-Gen LRU) for better responsiveness under RAM pressure.
if [ -w /sys/kernel/mm/lru_gen/enabled ]; then
    echo 7 > /sys/kernel/mm/lru_gen/enabled 2>/dev/null || true
fi

# Transparent hugepages -> madvise (avoids micro-stutters on 2-4 GB systems).
if [ -w /sys/kernel/mm/transparent_hugepage/enabled ]; then
    echo madvise > /sys/kernel/mm/transparent_hugepage/enabled 2>/dev/null || true
fi

# CPU frequency governor: prefer schedutil, then ondemand.
for gov_file in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do
    [ -w "$gov_file" ] || continue
    avail="${gov_file%/*}/scaling_available_governors"
    if [ -r "$avail" ] && grep -qw schedutil "$avail"; then
        echo schedutil > "$gov_file" 2>/dev/null || true
    elif [ -r "$avail" ] && grep -qw ondemand "$avail"; then
        echo ondemand > "$gov_file" 2>/dev/null || true
    fi
done

# --- Portable quirks and memory tuning carried over from the LineageOS PC tree -
# Attribution: device/pc/pc_x86_64/rootdir/{pc-tablet.sh,pc-wakeup.sh} and
# init.pc.tuning.rc, Copyright 2026 Mateus Seiboth, Apache-2.0 (see
# THIRD_PARTY_NOTICES and docs/ANDROID_LINEAGE_PC_INTEGRATION.md).

# zram has no seek time, so reading several pages ahead for one swap-in only wastes RAM.
if [ -w /proc/sys/vm/page-cluster ]; then
    echo 0 > /proc/sys/vm/page-cluster 2>/dev/null || true
fi

# Room for software that maps many small memory regions; only a limit, no cost until used.
max_map="$(cat /proc/sys/vm/max_map_count 2>/dev/null || true)"
if [ -w /proc/sys/vm/max_map_count ] && [[ "$max_map" =~ ^[0-9]+$ ]] && [ "$max_map" -lt 1048576 ]; then
    echo 1048576 > /proc/sys/vm/max_map_count 2>/dev/null || true
fi

# The NMI watchdog and scheduler statistics wake idle CPUs or collect data nothing on a desktop
# reads; switch both off when the kernel exposes writable controls.
for sysctl_path in /proc/sys/kernel/nmi_watchdog /proc/sys/kernel/sched_schedstats; do
    if [ -w "$sysctl_path" ]; then
        echo 0 > "$sysctl_path" 2>/dev/null || true
    fi
done

# Opt-in TCP BBR via the kernel command line (`unified.tcp_bbr=1`); the default congestion
# control is left untouched unless explicitly requested.
for arg in $(cat /proc/cmdline 2>/dev/null || true); do
    case "$arg" in
        unified.tcp_bbr=1)
            if [ -w /proc/sys/net/ipv4/tcp_congestion_control ] && \
               grep -qw bbr /proc/sys/net/ipv4/tcp_available_congestion_control 2>/dev/null; then
                echo bbr > /proc/sys/net/ipv4/tcp_congestion_control 2>/dev/null || true
            fi
            ;;
    esac
done

# Prefer firmware-offered S3 ("deep") over s2idle, as s2idle can drain batteries when a driver
# does not reach a low state. `unified.mem_sleep=s2idle|deep` on the kernel command line overrides.
mem_sleep_mode="deep"
for arg in $(cat /proc/cmdline 2>/dev/null || true); do
    case "$arg" in
        unified.mem_sleep=deep|unified.mem_sleep=s2idle) mem_sleep_mode="${arg#unified.mem_sleep=}" ;;
    esac
done
if [ -w /sys/power/mem_sleep ]; then
    sleep_modes="$(tr -d '[]' < /sys/power/mem_sleep 2>/dev/null || true)"
    case " $sleep_modes " in
        *" $mem_sleep_mode "*) echo "$mem_sleep_mode" > /sys/power/mem_sleep 2>/dev/null || true ;;
    esac
fi

# Surface Go (1/2/3) firmware reports a PS/2 keyboard even without the Type Cover; release the
# phantom i8042 KBD port and keep it in manual bind mode so resume does not bind atkbd again.
# Only these exact DMI names are touched, because elsewhere the i8042 keyboard may be real.
if [ "$(cat /sys/class/dmi/id/sys_vendor 2>/dev/null)" = "Microsoft Corporation" ]; then
    case "$(cat /sys/class/dmi/id/product_name 2>/dev/null)" in
        "Surface Go"|"Surface Go 2"|"Surface Go 3")
            for port in /sys/devices/platform/i8042/serio*; do
                [ -d "$port" ] || continue
                [ "$(cat "$port/description" 2>/dev/null)" = "i8042 KBD port" ] || continue
                if [ -w "$port/bind_mode" ] && [ -w "$port/drvctl" ]; then
                    printf manual > "$port/bind_mode" 2>/dev/null || true
                    printf none > "$port/drvctl" 2>/dev/null || true
                fi
            done
            ;;
    esac
fi

# Hardware tier (also read by the Flex & Health card).
MEM_KB="$(awk '/^MemTotal:/ {print $2}' /proc/meminfo 2>/dev/null || echo 2000000)"
IS_VM=0
if command -v systemd-detect-virt >/dev/null 2>&1; then
    if systemd-detect-virt --vm --quiet 2>/dev/null; then
        IS_VM=1
    fi
fi
LEGACY_GPU=0
if command -v lspci >/dev/null 2>&1; then
    if lspci 2>/dev/null | grep -qiE 'Mobile 4 Series|GMA 4500|GeForce 8[0-9]{2}|GeForce 9[0-9]{2}|GeForce GT [0-9]{3}|NVS 3100|Tesla'; then
        LEGACY_GPU=1
        IS_VM=0
    fi
fi

if [ "$LEGACY_GPU" = "1" ]; then
    TIER="legacy-gpu"
elif [ "$IS_VM" = "1" ]; then
    TIER="vm-fast"
elif [ "$MEM_KB" -le 1700000 ]; then
    TIER="feather"
elif [ "$MEM_KB" -le 6500000 ]; then
    TIER="balanced"
else
    TIER="ultra"
fi

mkdir -p /run/unifiedos 2>/dev/null || true
printf '%s\n' "$TIER" > /run/unifiedos/tier 2>/dev/null || true

# Legacy GPUs boot straight into Ultra Lite so the desktop stays responsive.
if [ "$TIER" = "legacy-gpu" ] && [ -x /usr/bin/horizon-perf-set ]; then
    /usr/bin/horizon-perf-set ultra-lite >/dev/null 2>&1 || true
fi

# Feather tier (<= 1.6 GB): suggest ZRAM is active; zram-tools config provides it.
if command -v logger >/dev/null 2>&1; then
    logger -t unified-tune "tier=$TIER mem_kb=$MEM_KB vm=$IS_VM legacy_gpu=$LEGACY_GPU" 2>/dev/null || true
fi
exit 0
