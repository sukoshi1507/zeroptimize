// SPDX-License-Identifier: MIT
//! What the device is doing right now: memory, load, temperature, CPU clock. Read from /proc and /sys under an injectable
//! root so the tests use a fake tree. Used for the "before / after" comparison of a tweak.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Metrics {
    pub mem_total_mb: u32,
    pub mem_available_mb: u32,
    pub swap_used_mb: u32,
    pub load1: f32,
    pub temp_c: Option<f32>,
    pub cpu_mhz: Option<u32>,
}

impl Metrics {
    pub fn mem_used_mb(&self) -> u32 {
        self.mem_total_mb.saturating_sub(self.mem_available_mb)
    }
}

/// Value in kB of a `Key:   123 kB` line of /proc/meminfo.
fn meminfo_kb(text: &str, key: &str) -> Option<u64> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')?.split_whitespace().next()?.parse().ok())
}

fn read(root: &Path, rel: &str) -> Option<String> {
    fs::read_to_string(root.join(rel.trim_start_matches('/'))).ok()
}

/// Reads the metrics from `root` ("/" on the device). Missing files give zeros / None, never an error.
pub fn read_metrics(root: &Path) -> Metrics {
    let mem = read(root, "proc/meminfo").unwrap_or_default();
    let mb = |k: &str| (meminfo_kb(&mem, k).unwrap_or(0) / 1024) as u32;
    let swap_total = meminfo_kb(&mem, "SwapTotal").unwrap_or(0);
    let swap_free = meminfo_kb(&mem, "SwapFree").unwrap_or(0);
    Metrics {
        mem_total_mb: mb("MemTotal"),
        mem_available_mb: mb("MemAvailable"),
        swap_used_mb: (swap_total.saturating_sub(swap_free) / 1024) as u32,
        load1: read(root, "proc/loadavg").and_then(|t| t.split_whitespace().next()?.parse().ok()).unwrap_or(0.0),
        temp_c: read(root, "sys/class/thermal/thermal_zone0/temp").and_then(|t| t.trim().parse::<f32>().ok()).map(|m| m / 1000.0),
        cpu_mhz: read(root, "sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")
            .and_then(|t| t.trim().parse::<u32>().ok())
            .map(|k| k / 1000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    #[test]
    fn reads_every_field() {
        let d = tempfile::tempdir().unwrap();
        put(d.path(), "proc/meminfo", "MemTotal:  361472 kB\nMemFree: 1 kB\nMemAvailable:  204800 kB\nSwapTotal: 524288 kB\nSwapFree: 491520 kB\n");
        put(d.path(), "proc/loadavg", "0.42 0.30 0.20 1/100 999\n");
        put(d.path(), "sys/class/thermal/thermal_zone0/temp", "48312\n");
        put(d.path(), "sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq", "1000000\n");
        let m = read_metrics(d.path());
        assert_eq!((m.mem_total_mb, m.mem_available_mb, m.swap_used_mb), (353, 200, 32));
        assert_eq!(m.mem_used_mb(), 153);
        assert!((m.load1 - 0.42).abs() < 1e-6);
        assert!((m.temp_c.unwrap() - 48.312).abs() < 1e-3);
        assert_eq!(m.cpu_mhz, Some(1000));
    }

    #[test]
    fn a_missing_tree_gives_zeros() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(read_metrics(d.path()), Metrics::default());
    }
}
