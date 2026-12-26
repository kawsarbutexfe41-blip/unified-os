//! Read-only inspection of the running Linux system from /proc, /sys and /etc.
//! Used by System Information, Task Manager, Diagnostics, Settings, the shell and
//! the installer. All parsing functions are pure and unit-tested.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn read_trim(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

pub fn read_u64(path: &str) -> Option<u64> {
    read_trim(path).and_then(|s| s.parse::<u64>().ok())
}

/// Run a command and capture combined stdout+stderr as text. Returns `None` when
/// the program cannot be executed at all.
pub fn run_capture(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        if !err.trim().is_empty() {
            text.push_str(&err);
        }
    }
    Some(text)
}

// ---------------------------------------------------------------------------
// Memory
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemInfo {
    pub total_kb: u64,
    pub free_kb: u64,
    pub available_kb: u64,
    pub buffers_kb: u64,
    pub cached_kb: u64,
    pub sreclaimable_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
}

impl MemInfo {
    /// Memory in use as the kernel reports it: total - available.
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }
    /// Reclaimable file cache (Cached + SReclaimable + Buffers), kept separate from
    /// anonymous user-space memory.
    pub fn cache_kb(&self) -> u64 {
        self.cached_kb + self.sreclaimable_kb + self.buffers_kb
    }
    pub fn swap_used_kb(&self) -> u64 {
        self.swap_total_kb.saturating_sub(self.swap_free_kb)
    }
}

pub fn parse_meminfo(text: &str) -> MemInfo {
    let mut m = MemInfo::default();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let key = match parts.next() {
            Some(k) => k,
            None => continue,
        };
        let val: u64 = match parts.next().and_then(|v| v.parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        match key {
            "MemTotal:" => m.total_kb = val,
            "MemFree:" => m.free_kb = val,
            "MemAvailable:" => m.available_kb = val,
            "Buffers:" => m.buffers_kb = val,
            "Cached:" => m.cached_kb = val,
            "SReclaimable:" => m.sreclaimable_kb = val,
            "SwapTotal:" => m.swap_total_kb = val,
            "SwapFree:" => m.swap_free_kb = val,
            _ => {}
        }
    }
    if m.available_kb == 0 {
        // Very old kernels lack MemAvailable; fall back to free + cache.
        m.available_kb = m.free_kb + m.cached_kb + m.sreclaimable_kb + m.buffers_kb;
    }
    m
}

pub fn meminfo() -> MemInfo {
    parse_meminfo(&fs::read_to_string("/proc/meminfo").unwrap_or_default())
}

// ---------------------------------------------------------------------------
// Boot / OS identity
// ---------------------------------------------------------------------------

pub fn uptime_secs() -> u64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()))
        .map(|v| v as u64)
        .unwrap_or(0)
}

pub fn parse_loadavg(text: &str) -> (String, String, String) {
    let mut it = text.split_whitespace();
    (
        it.next().unwrap_or("0.00").to_string(),
        it.next().unwrap_or("0.00").to_string(),
        it.next().unwrap_or("0.00").to_string(),
    )
}

pub fn loadavg() -> (String, String, String) {
    parse_loadavg(&fs::read_to_string("/proc/loadavg").unwrap_or_default())
}

pub fn parse_os_release(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim().trim_matches('"').to_string();
            map.insert(k.trim().to_string(), v);
        }
    }
    map
}

pub fn pretty_name() -> String {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    parse_os_release(&text)
        .get("PRETTY_NAME")
        .cloned()
        .unwrap_or_else(|| "UNIFIED OS".to_string())
}

pub fn kernel_version() -> String {
    read_trim("/proc/sys/kernel/osrelease").unwrap_or_else(|| "unknown".to_string())
}

pub fn hostname() -> String {
    read_trim("/proc/sys/kernel/hostname").unwrap_or_else(|| "unified-os".to_string())
}

pub fn cpu_model() -> String {
    let text = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    parse_cpu_model(&text)
}

pub fn parse_cpu_model(cpuinfo: &str) -> String {
    for line in cpuinfo.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim() == "model name" || k.trim() == "Hardware" || k.trim() == "Model" {
                return v.trim().to_string();
            }
        }
    }
    "Unknown CPU".to_string()
}

pub fn cpu_cores() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// Parse the aggregate `cpu` line from /proc/stat into (total, idle) jiffies.
pub fn parse_cpu_times(stat: &str) -> Option<(u64, u64)> {
    for line in stat.lines() {
        if line.starts_with("cpu ") {
            let nums: Vec<u64> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|v| v.parse::<u64>().ok())
                .collect();
            if nums.len() < 4 {
                return None;
            }
            let total: u64 = nums.iter().take(8).sum();
            let idle = nums[3] + nums.get(4).copied().unwrap_or(0);
            return Some((total, idle));
        }
    }
    None
}

/// Compute CPU busy percentage between two (total, idle) samples.
pub fn cpu_busy_pct(prev: (u64, u64), next: (u64, u64)) -> f64 {
    let dt = next.0.saturating_sub(prev.0);
    let di = next.1.saturating_sub(prev.1);
    if dt == 0 {
        return 0.0;
    }
    let busy = dt.saturating_sub(di) as f64 / dt as f64 * 100.0;
    busy.clamp(0.0, 100.0)
}

pub fn cpu_times() -> (u64, u64) {
    parse_cpu_times(&fs::read_to_string("/proc/stat").unwrap_or_default()).unwrap_or((0, 0))
}

pub fn is_uefi() -> bool {
    Path::new("/sys/firmware/efi").exists()
}

pub fn firmware_mode() -> &'static str {
    if is_uefi() {
        "UEFI"
    } else {
        "BIOS (legacy)"
    }
}

// ---------------------------------------------------------------------------
// Processes (Task Manager)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub state: String,
    pub rss_kb: u64,
    pub pss_kb: u64,
    pub cmdline: String,
}

/// Parse /proc/<pid>/status. PSS is not present here (it lives in smaps_rollup) and
/// is filled in separately by the caller.
pub fn parse_proc_status(text: &str, pid: u32) -> Option<ProcessInfo> {
    let mut name = String::new();
    let mut state = String::new();
    let mut rss_kb = 0u64;
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            match k {
                "Name" => name = v.to_string(),
                "State" => state = v.split_whitespace().next().unwrap_or("?").to_string(),
                "VmRSS" => rss_kb = v.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0),
                _ => {}
            }
        }
    }
    if name.is_empty() {
        return None;
    }
    Some(ProcessInfo {
        pid,
        name,
        state,
        rss_kb,
        pss_kb: 0,
        cmdline: String::new(),
    })
}

/// Parse proportional set size from /proc/<pid>/smaps_rollup.
pub fn parse_smaps_rollup_pss(text: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Pss:") {
            return rest.split_whitespace().next().and_then(|n| n.parse().ok());
        }
    }
    None
}

pub fn state_label(state: &str) -> &'static str {
    match state.chars().next().unwrap_or('?') {
        'R' => "Running",
        'S' => "Sleeping",
        'D' => "Uninterruptible",
        'Z' => "Zombie",
        'T' | 't' => "Stopped",
        'I' => "Idle",
        _ => "Unknown",
    }
}

pub fn cmdline_of(pid: u32) -> String {
    fs::read(format!("/proc/{pid}/cmdline"))
        .ok()
        .map(|bytes| {
            bytes
                .split(|b| *b == 0)
                .filter(|s| !s.is_empty())
                .map(|s| String::from_utf8_lossy(s).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

pub fn read_process(pid: u32) -> Option<ProcessInfo> {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let mut p = parse_proc_status(&status, pid)?;
    if let Ok(smaps) = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")) {
        p.pss_kb = parse_smaps_rollup_pss(&smaps).unwrap_or(0);
    }
    p.cmdline = cmdline_of(pid);
    Some(p)
}

/// Read utime + stime (in clock ticks) for a process from /proc/<pid>/stat.
/// Fields after the parenthesised command name start at field 3 (state); utime is
/// field 14 and stime field 15, so indices 11 and 12 in the post-comm token list.
pub fn parse_proc_stat_ticks(stat: &str) -> Option<u64> {
    let close = stat.rfind(')')?;
    let rest = stat.get(close + 1..)?.trim();
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let utime: u64 = fields.get(11)?.parse().ok()?;
    let stime: u64 = fields.get(12)?.parse().ok()?;
    Some(utime + stime)
}

pub fn process_cpu_ticks(pid: u32) -> u64 {
    fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|s| parse_proc_stat_ticks(&s))
        .unwrap_or(0)
}

/// List processes sorted by PSS (then RSS) descending, limited to `limit` rows.
/// Kernel threads without user memory sort to the bottom.
pub fn list_processes(limit: usize) -> Vec<ProcessInfo> {
    let mut procs: Vec<ProcessInfo> = Vec::new();
    let rd = match fs::read_dir("/proc") {
        Ok(rd) => rd,
        Err(_) => return procs,
    };
    for entry in rd.flatten() {
        let name = entry.file_name();
        let pid: u32 = match name.to_string_lossy().parse() {
            Ok(p) => p,
            Err(_) => continue,
        };
        if let Some(p) = read_process(pid) {
            procs.push(p);
        }
    }
    procs.sort_by(|a, b| {
        b.pss_kb
            .cmp(&a.pss_kb)
            .then(b.rss_kb.cmp(&a.rss_kb))
            .then(a.pid.cmp(&b.pid))
    });
    procs.truncate(limit);
    procs
}

/// Sum of PSS and RSS across all currently visible processes (KiB).
pub fn process_totals() -> (u64, u64, usize) {
    let procs = list_processes(usize::MAX);
    let pss = procs.iter().map(|p| p.pss_kb).sum();
    let rss = procs.iter().map(|p| p.rss_kb).sum();
    (pss, rss, procs.len())
}

// ---------------------------------------------------------------------------
// Storage
// ---------------------------------------------------------------------------

pub fn fs_stats(path: &str) -> Option<(u64, u64)> {
    let c = std::ffi::CString::new(path).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    if rc != 0 {
        return None;
    }
    let total = (st.f_frsize as u64).saturating_mul(st.f_blocks as u64);
    let free = (st.f_frsize as u64).saturating_mul(st.f_bavail as u64);
    Some((total, free))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDevice {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub model: String,
    pub removable: bool,
    pub mounted: bool,
    pub optical: bool,
}

pub fn is_real_disk_name(name: &str) -> bool {
    let skip = ["loop", "ram", "zram", "dm-", "md", "sr", "fd", "nbd"];
    if name.is_empty() || skip.iter().any(|p| name.starts_with(p)) {
        return false;
    }
    // Whole disks: sd*, vd*, hd*, xvd*, nvme*n* (no partition suffix), mmcblk*
    name.starts_with("sd")
        || name.starts_with("vd")
        || name.starts_with("hd")
        || name.starts_with("xvd")
        || (name.starts_with("nvme") && name.contains('n') && !name.contains('p'))
        || (name.starts_with("mmcblk") && !name.contains('p'))
}

pub fn partition_path(disk: &str, part: u32) -> String {
    let ends_digit = disk.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false);
    if ends_digit {
        format!("{disk}p{part}")
    } else {
        format!("{disk}{part}")
    }
}

pub fn mounted_sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Ok(mounts) = fs::read_to_string("/proc/mounts") {
        for line in mounts.lines() {
            let mut it = line.split_whitespace();
            if let (Some(src), Some(mp)) = (it.next(), it.next()) {
                out.push((src.to_string(), mp.to_string()));
            }
        }
    }
    out
}

fn device_is_mounted(dev_path: &str) -> bool {
    let mounts = mounted_sources();
    // A partition of this disk (dev_path + optional "p" + digits) being mounted means
    // the disk is in use.
    mounts.iter().any(|(src, _)| {
        if src == dev_path {
            return true;
        }
        if let Some(rest) = src.strip_prefix(dev_path) {
            let rest = rest.strip_prefix('p').unwrap_or(rest);
            return !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
        }
        false
    })
}

/// Enumerate whole block disks visible in /sys/block. Includes optical drives (with
/// `optical = true`) so the installer can exclude them from target choices.
pub fn block_devices() -> Vec<BlockDevice> {
    let mut out = Vec::new();
    let rd = match fs::read_dir("/sys/block") {
        Ok(rd) => rd,
        Err(_) => return out,
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("loop") || name.starts_with("ram") || name.starts_with("zram") || name.starts_with("dm-") || name.starts_with("md") {
            continue;
        }
        let base = format!("/sys/block/{name}");
        let sectors = read_u64(&format!("{base}/size")).unwrap_or(0);
        let size_bytes = sectors.saturating_mul(512);
        if size_bytes == 0 {
            continue;
        }
        let model = read_trim(&format!("{base}/device/model"))
            .or_else(|| read_trim(&format!("{base}/device/name")))
            .unwrap_or_default();
        let removable = read_trim(&format!("{base}/removable")).as_deref() == Some("1");
        let optical = name.starts_with("sr");
        let dev_path = format!("/dev/{name}");
        let mounted = device_is_mounted(&dev_path);
        out.push(BlockDevice {
            name,
            path: dev_path,
            size_bytes,
            model,
            removable,
            mounted,
            optical,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Candidate install targets: non-optical disks. The live medium is normally
/// optical/removable in QEMU/VirtualBox and is additionally rejected by the engine.
pub fn install_targets() -> Vec<BlockDevice> {
    block_devices()
        .into_iter()
        .filter(|d| !d.optical && is_real_disk_name(&d.name))
        .collect()
}

// ---------------------------------------------------------------------------
// Network / battery / hardware
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetInterface {
    pub name: String,
    pub state: String,
    pub mac: String,
    pub wireless: bool,
}

pub fn network_interfaces() -> Vec<NetInterface> {
    let mut out = Vec::new();
    let rd = match fs::read_dir("/sys/class/net") {
        Ok(rd) => rd,
        Err(_) => return out,
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "lo" {
            continue;
        }
        let base = format!("/sys/class/net/{name}");
        let state = read_trim(&format!("{base}/operstate")).unwrap_or_else(|| "unknown".to_string());
        let mac = read_trim(&format!("{base}/address")).unwrap_or_default();
        let wireless = Path::new(&format!("{base}/wireless")).exists() || Path::new(&format!("{base}/phy80211")).exists();
        out.push(NetInterface {
            name,
            state,
            mac,
            wireless,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatteryInfo {
    pub name: String,
    pub capacity: u64,
    pub status: String,
}

pub fn batteries() -> Vec<BatteryInfo> {
    let mut out = Vec::new();
    let rd = match fs::read_dir("/sys/class/power_supply") {
        Ok(rd) => rd,
        Err(_) => return out,
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let base = format!("/sys/class/power_supply/{name}");
        let ty = read_trim(&format!("{base}/type")).unwrap_or_default();
        if ty != "Battery" {
            continue;
        }
        let capacity = read_u64(&format!("{base}/capacity")).unwrap_or(0);
        let status = read_trim(&format!("{base}/status")).unwrap_or_else(|| "Unknown".to_string());
        out.push(BatteryInfo {
            name,
            capacity,
            status,
        });
    }
    out
}

pub fn dmi_value(file: &str) -> Option<String> {
    let v = read_trim(&format!("/sys/class/dmi/id/{file}"))?;
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

pub fn graphics_summary() -> String {
    if let Some(text) = run_capture("lspci", &["-nn"]) {
        let gpus: Vec<String> = text
            .lines()
            .filter(|l| l.contains("VGA compatible controller") || l.contains("3D controller") || l.contains("Display controller"))
            .map(|l| l.splitn(2, ' ').nth(1).unwrap_or(l).trim().to_string())
            .collect();
        if !gpus.is_empty() {
            return gpus.join("\n");
        }
    }
    // Fallback: DRM drivers bound under /sys/class/drm.
    let mut drivers = Vec::new();
    if let Ok(rd) = fs::read_dir("/sys/class/drm") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("card") && !name.contains('-') {
                let link = fs::read_link(e.path()).ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()));
                drivers.push(format!("{name}: {}", link.unwrap_or_else(|| "unknown driver".into())));
            }
        }
    }
    if drivers.is_empty() {
        "No graphics adapter detected".to_string()
    } else {
        drivers.join("\n")
    }
}

/// Recent high-priority boot errors from the journal (read-only, never uploaded).
pub fn recent_errors(limit: u32) -> String {
    let n = limit.to_string();
    match run_capture("journalctl", &["-b", "-p", "3", "--no-pager", "-n", &n, "-o", "short-iso"]) {
        Some(text) if !text.trim().is_empty() => text,
        Some(_) => "No priority-3 (error) journal entries in this boot.".to_string(),
        None => "journalctl is not available in this environment.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meminfo_parsing_and_metrics() {
        let text = "MemTotal:        2048000 kB\nMemFree:          300000 kB\nMemAvailable:     900000 kB\nBuffers:           50000 kB\nCached:           400000 kB\nSReclaimable:      60000 kB\nSwapTotal:        524288 kB\nSwapFree:         524288 kB\n";
        let m = parse_meminfo(text);
        assert_eq!(m.total_kb, 2_048_000);
        assert_eq!(m.available_kb, 900_000);
        assert_eq!(m.used_kb(), 1_148_000);
        assert_eq!(m.cache_kb(), 510_000);
        assert_eq!(m.swap_used_kb(), 0);
    }

    #[test]
    fn meminfo_falls_back_when_available_missing() {
        let m = parse_meminfo("MemTotal: 1000 kB\nMemFree: 200 kB\nCached: 300 kB\nBuffers: 50 kB\n");
        assert_eq!(m.available_kb, 550);
        assert_eq!(m.used_kb(), 450);
    }

    #[test]
    fn proc_status_and_pss_parsing() {
        let status = "Name:\tfirefox-esr\nState:\tS (sleeping)\nPid:\t1234\nVmRSS:\t  204800 kB\n";
        let p = parse_proc_status(status, 1234).unwrap();
        assert_eq!(p.name, "firefox-esr");
        assert_eq!(p.state, "S");
        assert_eq!(p.rss_kb, 204800);
        assert_eq!(state_label("S"), "Sleeping");
        let rollup = "00400000-7fff0000 ---p 00000000 00:00 0\nRss:  200000 kB\nPss:  123456 kB\nPss_Anon: 100000 kB\n";
        assert_eq!(parse_smaps_rollup_pss(rollup), Some(123456));
        assert_eq!(parse_smaps_rollup_pss("Rss: 10 kB\n"), None);
    }

    #[test]
    fn proc_stat_ticks_handles_comm_with_spaces_and_parens() {
        let stat = "1234 (Web Content (x)) S 1 1234 1234 0 -1 4194304 100 0 0 0 55 7 0 0 20 0 8 0 1000 12345 999 18446744073709551615\n";
        assert_eq!(parse_proc_stat_ticks(stat), Some(62));
        assert_eq!(parse_proc_stat_ticks("garbage"), None);
    }

    #[test]
    fn cpu_time_math() {
        let stat = "cpu  100 0 50 800 50 0 0 0 0 0\ncpu0 1 2 3 4\n";
        let (total, idle) = parse_cpu_times(stat).unwrap();
        assert_eq!(total, 1000);
        assert_eq!(idle, 850);
        let pct = cpu_busy_pct((1000, 850), (1200, 1000));
        assert!((pct - 25.0).abs() < 0.01);
        assert_eq!(cpu_busy_pct((5, 5), (5, 5)), 0.0);
    }

    #[test]
    fn os_release_parsing() {
        let m = parse_os_release("PRETTY_NAME=\"UNIFIED OS 1.0 (Desktop Evaluation)\"\nID=unified-os\n#x\n");
        assert_eq!(m.get("ID").map(String::as_str), Some("unified-os"));
        assert_eq!(m.get("PRETTY_NAME").map(String::as_str), Some("UNIFIED OS 1.0 (Desktop Evaluation)"));
    }

    #[test]
    fn loadavg_and_cpu_model() {
        let (a, b, c) = parse_loadavg("0.42 0.31 0.25 1/312 4567\n");
        assert_eq!((a.as_str(), b.as_str(), c.as_str()), ("0.42", "0.31", "0.25"));
        assert_eq!(parse_cpu_model("processor\t: 0\nmodel name\t: QEMU Virtual CPU\n"), "QEMU Virtual CPU");
        assert_eq!(parse_cpu_model("processor\t: 0\n"), "Unknown CPU");
    }

    #[test]
    fn partition_paths_and_disk_filters() {
        assert_eq!(partition_path("/dev/vda", 1), "/dev/vda1");
        assert_eq!(partition_path("/dev/nvme0n1", 2), "/dev/nvme0n1p2");
        assert!(is_real_disk_name("vda"));
        assert!(is_real_disk_name("sda"));
        assert!(!is_real_disk_name("sr0"));
        assert!(!is_real_disk_name("loop0"));
        assert!(!is_real_disk_name("zram0"));
    }
}
