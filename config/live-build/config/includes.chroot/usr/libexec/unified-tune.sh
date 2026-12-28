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
