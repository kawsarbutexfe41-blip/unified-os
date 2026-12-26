//! Diagnostics collection and redaction. The Diagnostics Center shows these
//! sections locally and exports a bundle only after the user reviews it. Nothing is
//! ever uploaded automatically.

use crate::sys;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default)]
pub struct BundleSections {
    pub system: String,
    pub boot: String,
    pub hardware: String,
    pub resources: String,
    pub errors: String,
    pub processes: String,
}

#[derive(Debug, Clone, Default)]
pub struct RedactionSummary {
    pub total: usize,
    pub serial_values: usize,
    pub ipv4: usize,
    pub mac: usize,
    pub home_paths: usize,
    pub emails: usize,
}

impl BundleSections {
    pub fn combined(&self) -> String {
        format!(
            "===== SYSTEM =====\n{}\n===== BOOT =====\n{}\n===== HARDWARE =====\n{}\n===== RESOURCES =====\n{}\n===== ERRORS =====\n{}\n===== PROCESSES =====\n{}\n",
            self.system, self.boot, self.hardware, self.resources, self.errors, self.processes
        )
    }
}

fn is_hex(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// True for dotted-quad IPv4-looking tokens with all octets <= 255.
pub fn looks_like_ipv4(token: &str) -> bool {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|p| {
        !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()) && p.parse::<u16>().map(|n| n <= 255).unwrap_or(false)
    })
}

/// True for 6 two-hex-digit groups joined by ':' or '-'.
pub fn looks_like_mac(token: &str) -> bool {
    let sep = if token.matches(':').count() == 5 {
        ':'
    } else if token.matches('-').count() == 5 {
        '-'
    } else {
        return false;
    };
    token.split(sep).all(|g| g.len() == 2 && is_hex(g))
}

fn looks_like_email(token: &str) -> bool {
    if token.starts_with('/') || token.ends_with('/') {
        return false;
    }
    match token.split_once('@') {
        Some((user, host)) => !user.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.'),
        None => false,
    }
}

/// Replace `/home/<name>` occurrences with `/home/[user]`, leaving the rest of the
/// text untouched.
pub fn redact_home_paths(line: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    let mut count = 0usize;
    while let Some(idx) = rest.find("/home/") {
        out.push_str(&rest[..idx + 6]);
        let after = &rest[idx + 6..];
        let end = after
            .find(|c: char| c == '/' || c.is_whitespace() || c == ',' || c == ';' || c == ')' || c == '"' || c == '\'')
            .unwrap_or(after.len());
        if end > 0 {
            out.push_str("[user]");
            count += 1;
            rest = &after[end..];
        } else {
            rest = after;
        }
    }
    out.push_str(rest);
    (out, count)
}

fn is_sensitive_key_line(line: &str) -> bool {
    let lower = line.trim_start().to_lowercase();
    if !lower.contains(':') {
        return false;
    }
    let key = lower.split(':').next().unwrap_or("").trim().to_string();
    let sensitive = [
        "serial",
        "serial number",
        "product serial",
        "board serial",
        "system serial",
        "uuid",
        "product uuid",
        "board uuid",
        "machine-id",
        "machine id",
    ];
    sensitive.iter().any(|s| key == *s || key.ends_with(s))
}

/// Redact sensitive values from diagnostic text. Returns the redacted text and a
/// summary of what was removed. This is best-effort pattern redaction, not a
/// guarantee: users are always asked to review before sharing a bundle.
pub fn redact_text(input: &str) -> (String, RedactionSummary) {
    let mut summary = RedactionSummary::default();
    let mut out_lines: Vec<String> = Vec::with_capacity(input.lines().count());

    for line in input.lines() {
        if is_sensitive_key_line(line) {
            if let Some((k, _)) = line.split_once(':') {
                out_lines.push(format!("{}: [redacted]", k.trim_end()));
                summary.serial_values += 1;
                summary.total += 1;
                continue;
            }
        }
        let (home_redacted, home_count) = redact_home_paths(line);
        summary.home_paths += home_count;
        let mut new_tokens: Vec<String> = Vec::new();
        for raw in home_redacted.split_whitespace() {
            // Keep surrounding punctuation out of the token test.
            let lead: String = raw.chars().take_while(|c| !c.is_ascii_alphanumeric() && *c != '/' && *c != '[').collect();
            let body_and_tail = &raw[lead.len()..];
            let trim_end = body_and_tail
                .char_indices()
                .rev()
                .take_while(|(_, c)| !c.is_ascii_alphanumeric() && *c != ']' && *c != '/')
                .map(|(i, _)| i)
                .last()
                .unwrap_or(body_and_tail.len());
            let (body, tail) = body_and_tail.split_at(trim_end);
            let replacement = if looks_like_mac(body) || (body.len() == 17 && looks_like_mac(&body.replace(':', "-"))) {
                summary.mac += 1;
                "[mac]".to_string()
            } else if looks_like_ipv4(body) {
                summary.ipv4 += 1;
                "[ipv4]".to_string()
            } else if looks_like_email(body) {
                summary.emails += 1;
                "[email]".to_string()
            } else {
                body.to_string()
            };
            new_tokens.push(format!("{lead}{replacement}{tail}"));
        }
        out_lines.push(new_tokens.join(" "));
    }
    summary.total = summary.serial_values + summary.ipv4 + summary.mac + summary.home_paths + summary.emails;
    let mut result = out_lines.join("\n");
    if input.ends_with('\n') {
        result.push('\n');
    }
    (result, summary)
}

fn top_processes_text(limit: usize) -> String {
    let procs = sys::list_processes(limit);
    let mut s = String::from("PID\tSTATE\tPSS_kB\tRSS_kB\tNAME\n");
    for p in &procs {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            p.pid,
            p.state,
            p.pss_kb,
            p.rss_kb,
            p.name
        ));
    }
    s
}

pub fn collect_sections() -> BundleSections {
    let mem = sys::meminfo();
    let (l1, l5, l15) = sys::loadavg();

    let system = format!(
        "os_pretty_name: {}\nhostname: {}\nkernel: {}\narchitecture: {}\nfirmware: {}\nuptime_seconds: {}\ntimezone: {}\nlocale: LANG={} LC_ALL={}\nsession_type: {}\ncurrent_desktop: {}\nperformance_mode: {}\ncontributing_os: Debian GNU/Linux 13 (trixie)\n",
        sys::pretty_name(),
        sys::hostname(),
        sys::kernel_version(),
        std::env::consts::ARCH,
        sys::firmware_mode(),
        sys::uptime_secs(),
        sys::read_trim("/etc/timezone").unwrap_or_else(|| "unknown".into()),
        std::env::var("LANG").unwrap_or_else(|_| "unset".into()),
        std::env::var("LC_ALL").unwrap_or_else(|_| "unset".into()),
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unset".into()),
        std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unset".into()),
        crate::perf::read_current().id(),
    );

    let failed = sys::run_capture("systemctl", &["--failed", "--no-pager", "--plain"])
        .unwrap_or_else(|| "systemctl not available\n".to_string());
    let boot = format!(
        "kernel_cmdline: {}\nfirmware_mode: {}\nuptime_seconds: {}\n\nfailed_units:\n{}\n",
        sys::read_trim("/proc/cmdline").unwrap_or_default(),
        sys::firmware_mode(),
        sys::uptime_secs(),
        failed.trim()
    );

    let mut hardware = String::new();
    hardware.push_str(&format!("cpu_model: {}\ncpu_cores: {}\n", sys::cpu_model(), sys::cpu_cores()));
    hardware.push_str(&format!("dmi_vendor: {}\n", sys::dmi_value("sys_vendor").unwrap_or_else(|| "unknown".into())));
    hardware.push_str(&format!("dmi_product: {}\n", sys::dmi_value("product_name").unwrap_or_else(|| "unknown".into())));
    hardware.push_str(&format!("dmi_bios: {}\n", sys::dmi_value("bios_version").unwrap_or_else(|| "unknown".into())));
    hardware.push_str(&format!("graphics:\n{}\n", sys::graphics_summary()));
    hardware.push_str("network_interfaces:\n");
    for n in sys::network_interfaces() {
        hardware.push_str(&format!(
            "  {}: state={} wireless={} mac={}\n",
            n.name, n.state, n.wireless, n.mac
        ));
    }
    hardware.push_str("block_devices:\n");
    for d in sys::block_devices() {
        hardware.push_str(&format!(
            "  {}: size_bytes={} removable={} optical={} mounted={} model={}\n",
            d.path, d.size_bytes, d.removable, d.optical, d.mounted, d.model
        ));
    }
    for b in sys::batteries() {
        hardware.push_str(&format!("battery {}: {}% ({})\n", b.name, b.capacity, b.status));
    }

    let (fpss, frss, fcount) = sys::process_totals();
    let resources = format!(
        "memory_total_kb: {}\nmemory_available_kb: {}\nmemory_used_kb(total-available): {}\nmemory_free_kb: {}\nmemory_buffers_kb: {}\nmemory_cached_kb: {}\nmemory_sreclaimable_kb: {}\nmemory_reclaimable_cache_kb(buffers+cached+sreclaimable): {}\nswap_total_kb: {}\nswap_used_kb: {}\nloadavg_1_5_15: {} {} {}\nprocess_count: {}\nprocess_pss_sum_kb: {}\nprocess_rss_sum_kb: {}\n",
        mem.total_kb,
        mem.available_kb,
        mem.used_kb(),
        mem.free_kb,
        mem.buffers_kb,
        mem.cached_kb,
        mem.sreclaimable_kb,
        mem.cache_kb(),
        mem.swap_total_kb,
        mem.swap_used_kb(),
        l1, l5, l15,
        fcount,
        fpss,
        frss
    );

    let errors = sys::recent_errors(80);
    let processes = top_processes_text(30);

    BundleSections {
        system,
        boot,
        hardware,
        resources,
        errors,
        processes,
    }
}

/// Redact every section, returning the redacted sections and per-section summaries.
pub fn redact_sections(sections: &BundleSections) -> (BundleSections, RedactionSummary) {
    let mut total = RedactionSummary::default();
    let mut add = |s: &mut RedactionSummary| {
        total.total += s.total;
        total.serial_values += s.serial_values;
        total.ipv4 += s.ipv4;
        total.mac += s.mac;
        total.home_paths += s.home_paths;
        total.emails += s.emails;
    };
    let (system, s1) = redact_text(&sections.system);
    add(&mut s1);
    let (boot, s2) = redact_text(&sections.boot);
    add(&mut s2);
    let (hardware, s3) = redact_text(&sections.hardware);
    add(&mut s3);
    let (resources, s4) = redact_text(&sections.resources);
    add(&mut s4);
    let (errors, s5) = redact_text(&sections.errors);
    add(&mut s5);
    let (processes, s6) = redact_text(&sections.processes);
    add(&mut s6);
    (
        BundleSections {
            system,
            boot,
            hardware,
            resources,
            errors,
            processes,
        },
        total,
    )
}

/// Collect and redact in one step.
pub fn collect_redacted() -> (BundleSections, RedactionSummary) {
    redact_sections(&collect_sections())
}

pub fn bundle_dir_name() -> String {
    let epoch = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("unified-os-diagnostics-{epoch}")
}

/// Write a redacted diagnostic bundle into `base_dir` and return its directory.
/// The bundle contains plain text files only and is never transmitted.
pub fn export_bundle(base_dir: &Path) -> Result<(PathBuf, RedactionSummary), String> {
    let (sections, summary) = collect_redacted();
    let dir = base_dir.join(bundle_dir_name());
    fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let files: [(&str, &str); 6] = [
        ("system.txt", &sections.system),
        ("boot.txt", &sections.boot),
        ("hardware.txt", &sections.hardware),
        ("resources.txt", &sections.resources),
        ("errors.txt", &sections.errors),
        ("processes.txt", &sections.processes),
    ];
    for (name, body) in files {
        fs::write(dir.join(name), body).map_err(|e| format!("write {name}: {e}"))?;
    }
    let readme = format!(
        "UNIFIED OS diagnostics bundle\n\nCreated locally by the Diagnostics Center. Nothing in this folder is uploaded\nautomatically. Please review all files before sharing them with anyone.\n\nRedaction pass summary (best-effort pattern redaction):\n  serial/UUID/machine-id values: {}\n  IPv4 addresses: {}\n  MAC addresses: {}\n  home directory usernames: {}\n  email-like tokens: {}\n  total: {}\n\nNote: redaction is pattern-based and may miss identifying information (for example\nhostnames, device names or data inside command output). Always review manually.\n",
        summary.serial_values, summary.ipv4, summary.mac, summary.home_paths, summary.emails, summary.total
    );
    fs::write(dir.join("README.txt"), readme).map_err(|e| format!("write README: {e}"))?;
    fs::write(dir.join("redaction-summary.txt"), format!("total={}\nserial_values={}\nipv4={}\nmac={}\nhome_paths={}\nemails={}\n", summary.total, summary.serial_values, summary.ipv4, summary.mac, summary.home_paths, summary.emails))
        .map_err(|e| format!("write redaction summary: {e}"))?;
    Ok((dir, summary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_ipv4_mac_home_and_email() {
        let input = "gateway 192.168.1.20 link aa:bb:cc:dd:ee:ff user /home/alice/notes.txt mail alice@example.org\n";
        let (out, s) = redact_text(input);
        assert!(out.contains("[ipv4]"));
        assert!(out.contains("[mac]"));
        assert!(out.contains("/home/[user]/notes.txt"));
        assert!(out.contains("[email]"));
        assert_eq!(s.ipv4, 1);
        assert_eq!(s.mac, 1);
        assert_eq!(s.home_paths, 1);
        assert_eq!(s.emails, 1);
        assert!(!out.contains("alice"));
    }

    #[test]
    fn redacts_serial_and_uuid_lines() {
        let input = "dmi_serial: ABC12345\nboard uuid: 1234-5678\nversion: 1.0\n";
        let (out, s) = redact_text(input);
        assert!(out.contains("dmi_serial: [redacted]"));
        assert!(out.contains("board uuid: [redacted]"));
        assert!(out.contains("version: 1.0"));
        assert_eq!(s.serial_values, 2);
        assert!(!out.contains("ABC12345"));
    }

    #[test]
    fn leaves_versions_and_identifiers_alone() {
        let input = "kernel 6.12.117-1 version 1.0.0 pid 1234 uid 1000 time 12:34:56\n";
        let (out, s) = redact_text(input);
        assert_eq!(s.total, 0);
        assert_eq!(out.trim(), input.trim());
    }

    #[test]
    fn hex_mac_with_dashes_redacted() {
        let (out, s) = redact_text("addr aa-bb-cc-dd-ee-ff\n");
        assert!(out.contains("[mac]"));
        assert_eq!(s.mac, 1);
    }

    #[test]
    fn redaction_sections_aggregate() {
        let sections = BundleSections {
            system: "gateway 10.0.0.1\n".into(),
            hardware: "serial: XYZ\n".into(),
            ..BundleSections::default()
        };
        let (red, summary) = redact_sections(&sections);
        assert!(red.system.contains("[ipv4]"));
        assert!(red.hardware.contains("[redacted]"));
        assert_eq!(summary.ipv4, 1);
        assert_eq!(summary.serial_values, 1);
        assert_eq!(summary.total, 2);
    }
}
