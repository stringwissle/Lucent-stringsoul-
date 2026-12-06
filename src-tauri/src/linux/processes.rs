//! Read-only Linux process discovery using procfs.
//!
//! This module deliberately exposes a small Linux-native data model. It does not
//! pretend that Windows process handles or access semantics exist on Linux.

use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub command: String,
    /// Resident memory in kibibytes, as reported by procfs.
    pub resident_memory_kib: u64,
}

fn read_process(pid_dir: &Path) -> Option<ProcessInfo> {
    let pid = pid_dir.file_name()?.to_str()?.parse::<u32>().ok()?;
    let name = std::fs::read_to_string(pid_dir.join("comm"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("PID {pid}"));

    let status = std::fs::read_to_string(pid_dir.join("status")).ok();
    let resident_memory_kib = status
        .as_deref()
        .and_then(|s| parse_status_kib(s, "VmRSS"))
        .unwrap_or(0);

    let command = std::fs::read(pid_dir.join("cmdline"))
        .ok()
        .map(|bytes| {
            String::from_utf8_lossy(&bytes)
                .split('\0')
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.clone());

    Some(ProcessInfo { pid, name, command, resident_memory_kib })
}

fn parse_status_kib(status: &str, key: &str) -> Option<u64> {
    status.lines().find_map(|line| {
        let (field, value) = line.split_once(':')?;
        if field != key { return None; }
        value.split_whitespace().next()?.parse().ok()
    })
}

/// Return processes visible to this user, ordered by resident memory (largest first).
///
/// Individual processes may disappear or become inaccessible while scanning; those
/// entries are skipped. The result is therefore a best-effort snapshot, not a lock
/// on process state. The limit is capped to avoid accidentally returning huge lists.
pub fn process_snapshot(limit: usize) -> Result<Vec<ProcessInfo>, String> {
    let entries = std::fs::read_dir("/proc")
        .map_err(|e| format!("read /proc process table: {e}"))?;
    let mut processes = entries
        .filter_map(Result::ok)
        .filter_map(|entry| read_process(&entry.path()))
        .collect::<Vec<_>>();
    processes.sort_unstable_by(|a, b| {
        b.resident_memory_kib.cmp(&a.resident_memory_kib)
            .then_with(|| a.pid.cmp(&b.pid))
    });
    processes.truncate(limit.min(500));
    Ok(processes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_resident_memory_from_status() {
        let status = "Name:\ttest\nVmPeak:\t900 kB\nVmRSS:\t1234 kB\n";
        assert_eq!(parse_status_kib(status, "VmRSS"), Some(1234));
        assert_eq!(parse_status_kib(status, "VmSize"), None);
    }

    #[test]
    fn command_line_uses_readable_arguments() {
        let args = b"/usr/bin/editor\\0notes.txt\\0";
        let command = String::from_utf8_lossy(args)
            .split('\\0')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(command, "/usr/bin/editor notes.txt");
    }
}
