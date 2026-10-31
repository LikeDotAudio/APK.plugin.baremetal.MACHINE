// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! This machine's clock discipline — what `timedatectl show` told WEB.OsApi,
//! said on the bus instead (LOOSE-web-osapi-server, owner's pick 2026-10-30).
//!
//! WHY THE KERNEL AND NOT `timedatectl`. `NTPSynchronized` in timedatectl is
//! systemd asking the kernel `adjtimex()` and calling the clock synchronised
//! when the kernel's maximum error is under 16 s. The kernel's time status is
//! not namespaced, so the same read-only call (modes = 0, which needs no
//! capability) gives the HOST's answer from inside a container with
//! `cap_drop: ALL` and no D-Bus. That is the one field that answers "can the
//! number be trusted", and it is true everywhere this agent runs.
//!
//! WHAT IS ONLY KNOWN ON THE HOST. Whether an NTP daemon is running and which
//! time zone is set are facts of the host's userland. In a container /proc
//! shows only the container and /etc/localtime is the image's — so both are
//! said only when this process can see the host (PID 1 is systemd or init),
//! or the zone comes from `TZ`. Otherwise they are `null`: unknown, never a
//! confident answer about the wrong machine.
//!
//! `boot_id` is what a reader matches on: every process on one kernel reads
//! the same /proc/sys/kernel/random/boot_id, container or not, and one kernel
//! is one clock. So WEB.OsApi in its bridge-networked container finds the
//! document about its own clock without knowing the host's name.

use serde_json::{Value, json};

/// systemd's `ntp_synced()` threshold: maxerror under 16 s (in µs).
pub const SYNCED_MAXERROR_US: i64 = 16_000_000;

// THE PROGRAMS THAT STEER A CLOCK ARE NOT LISTED HERE. They are config.ini's
// `clock_disciplining_programs` (Settings::disciplining_programs), so a new
// discipliner (timemaster, a vendor PTP daemon) is an edit, not a rebuild —
// a known-names list in source is the kind no-hardcoded-discovery-lists
// forbids (RP-14, LOOSE-sdk-plugin-machine).

/// What the kernel says, read-only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kernel {
    /// adjtimex's return: TIME_OK 0 … TIME_ERROR 5.
    pub state: i32,
    pub status: i32,
    pub maxerror_us: i64,
    pub esterror_us: i64,
    pub offset_us: i64,
}

#[cfg(target_os = "linux")]
pub fn kernel() -> Option<Kernel> {
    // SAFETY: a zeroed timex with modes = 0 is a pure read; the kernel fills it.
    let mut tx: libc::timex = unsafe { std::mem::zeroed() };
    let state = unsafe { libc::adjtimex(&mut tx) };
    if state < 0 {
        return None;
    }
    // STA_NANO: `offset` is in ns rather than µs.
    let offset_us = if tx.status & libc::STA_NANO != 0 { tx.offset as i64 / 1000 } else { tx.offset as i64 };
    Some(Kernel {
        state,
        status: tx.status,
        maxerror_us: tx.maxerror as i64,
        esterror_us: tx.esterror as i64,
        offset_us,
    })
}

#[cfg(not(target_os = "linux"))]
pub fn kernel() -> Option<Kernel> {
    None
}

/// Whether this process sees the host's userland rather than a container's.
pub fn on_host() -> bool {
    std::fs::read_to_string("/proc/1/comm").map(|c| matches!(c.trim(), "systemd" | "init")).unwrap_or(false)
}

/// The discipliner running on this host, if any — `None` when it cannot tell.
/// `programs` are the /proc `comm` names that count as one (config.ini's
/// `clock_disciplining_programs`; `comm` is cut at 15 bytes, hence
/// `systemd-timesyn`).
pub fn ntp_service(on_host: bool, programs: &[String]) -> Option<Value> {
    if !on_host {
        return None;
    }
    let mut found: Vec<String> = vec![];
    if let Ok(dir) = std::fs::read_dir("/proc") {
        for entry in dir.flatten() {
            if let Ok(comm) = std::fs::read_to_string(entry.path().join("comm")) {
                let comm = comm.trim();
                if programs.iter().any(|p| p == comm) && !found.iter().any(|f| f == comm) {
                    found.push(comm.to_string());
                }
            }
        }
    }
    found.sort();
    Some(if found.is_empty() { json!(false) } else { json!({ "running": true, "by": found }) })
}

/// The IANA zone name: `TZ` when set, else (on the host) /etc/localtime's
/// link target or /etc/timezone.
pub fn timezone(on_host: bool) -> Option<String> {
    if let Ok(tz) = std::env::var("TZ") {
        let tz = tz.trim().trim_start_matches(':').to_string();
        if !tz.is_empty() {
            return Some(tz);
        }
    }
    if !on_host {
        return None;
    }
    if let Ok(target) = std::fs::read_link("/etc/localtime") {
        let t = target.to_string_lossy().to_string();
        if let Some((_, zone)) = t.split_once("zoneinfo/") {
            return Some(zone.to_string());
        }
    }
    std::fs::read_to_string("/etc/timezone").ok().map(|z| z.trim().to_string()).filter(|z| !z.is_empty())
}

pub fn boot_id() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok().map(|b| b.trim().to_string()).filter(|b| !b.is_empty())
}

/// The `clock` block of `detail`, from its parts — pure, so it is tested.
pub fn document(kernel: Option<Kernel>, ntp_service: Option<Value>, timezone: Option<String>, boot_id: Option<String>, at_ms: u64) -> Value {
    let synchronised = kernel.map(|k| k.maxerror_us < SYNCED_MAXERROR_US);
    // timedatectl's `NTP=yes` is "a discipliner is enabled": true/false here.
    let ntp = match &ntp_service {
        Some(Value::Bool(b)) => json!(b),
        Some(_) => json!(true),
        None => Value::Null,
    };
    json!({
        "synchronised": synchronised,
        "ntp_service": ntp,
        "disciplined_by": ntp_service.as_ref().and_then(|v| v.get("by")).cloned().unwrap_or(Value::Null),
        "timezone": timezone,
        "boot_id": boot_id,
        "kernel": kernel.map(|k| json!({
            "state": k.state,
            "status": k.status,
            "maxerror_us": k.maxerror_us,
            "esterror_us": k.esterror_us,
            "offset_us": k.offset_us,
        })),
        "at_ms": at_ms,
    })
}

/// This machine's clock, now. `programs` as in [`ntp_service`].
pub fn read(at_ms: u64, programs: &[String]) -> Value {
    let host = on_host();
    document(kernel(), ntp_service(host, programs), timezone(host), boot_id(), at_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(maxerror_us: i64) -> Kernel {
        Kernel { state: 0, status: 0, maxerror_us, esterror_us: 0, offset_us: 0 }
    }

    #[test]
    fn synchronised_is_systemds_rule() {
        assert_eq!(document(Some(k(15_999_999)), None, None, None, 1)["synchronised"], true);
        assert_eq!(document(Some(k(16_000_000)), None, None, None, 1)["synchronised"], false);
    }

    #[test]
    fn what_cannot_be_seen_is_null_not_false() {
        let d = document(None, None, None, None, 1);
        assert!(d["synchronised"].is_null());
        assert!(d["ntp_service"].is_null());
        assert!(d["timezone"].is_null());
        assert!(d["kernel"].is_null());
    }

    #[test]
    fn a_running_discipliner_is_named() {
        let d = document(Some(k(1)), Some(json!({"running": true, "by": ["chronyd"]})), Some("America/Toronto".into()), Some("b".into()), 1);
        assert_eq!(d["ntp_service"], true);
        assert_eq!(d["disciplined_by"], json!(["chronyd"]));
        assert_eq!(d["timezone"], "America/Toronto");
        let none = document(Some(k(1)), Some(json!(false)), None, None, 1);
        assert_eq!(none["ntp_service"], false);
    }

    #[test]
    fn off_the_host_no_discipliner_is_claimed() {
        assert!(ntp_service(false, &["chronyd".to_string()]).is_none());
    }

    #[test]
    fn the_kernel_answers_here() {
        // Read-only adjtimex needs no capability: it answers on any Linux.
        #[cfg(target_os = "linux")]
        assert!(kernel().is_some());
        assert!(read(1, &[])["boot_id"].is_string() || cfg!(not(target_os = "linux")));
    }
}
