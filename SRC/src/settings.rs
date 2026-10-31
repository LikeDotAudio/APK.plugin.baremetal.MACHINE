// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! Every tunable the machine agent reads, out of config.ini — and nothing else.
//! A key this file does not read is refused by name: a key nothing reads is a
//! false statement on the bus, because the runner publishes the file retained.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::self_test::MODULE;

/// How THIS machine is powered off and cycled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowerMethod {
    None,
    Os { off: Vec<String>, cycle: Vec<String> },
    Redfish { url: String, system: String, insecure: bool },
    Ipmi { host: String },
}

impl PowerMethod {
    pub fn label(&self) -> &'static str {
        match self {
            PowerMethod::None => "none",
            PowerMethod::Os { .. } => "os",
            PowerMethod::Redfish { .. } => "redfish",
            PowerMethod::Ipmi { .. } => "ipmi",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub restate: Duration,
    pub probe: String,
    /// `None` = the kernel's hostname.
    pub hostname: Option<String>,
    pub dry_run: bool,
    pub max_age: Duration,
    pub command_timeout: Duration,
    pub wake_relay: bool,
    pub wol_target: String,
    pub power: PowerMethod,
    /// `run` allow-list: name -> argv.
    pub commands: BTreeMap<String, Vec<String>>,
    /// `deploy` allow-list: name -> argv.
    pub deploys: BTreeMap<String, Vec<String>>,
    /// /proc `comm` names that count as a clock discipliner
    /// (`clock_disciplining_programs`, whitespace or comma separated).
    pub disciplining_programs: Vec<String>,
}

const KEYS: [&str; 16] = [
    "restate_s", "probe", "hostname", "dry_run", "max_age_s", "command_timeout_s", "wake_relay",
    "wol_target", "power_method", "os_off", "os_cycle", "redfish_url", "redfish_system",
    "redfish_insecure", "ipmi_host", "clock_disciplining_programs",
];

/// Keys in `[machine]` that apk-plugin-runner reads, not this crate: how the
/// plugin is raised and which protocols it serves (contracts/
/// DISCOVERY-LIFECYCLE.md, stage 2). Read by something, so not refused.
const RUNNER_KEYS: [&str; 2] = ["raise", "serves"];

/// `section -> [(key, value)]`, comments and blanks dropped, order kept.
fn sections(text: &str) -> BTreeMap<String, Vec<(String, String)>> {
    let mut out: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut current = String::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current = line[1..line.len() - 1].trim().to_string();
            out.entry(current.clone()).or_default();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            out.entry(current.clone()).or_default().push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

fn argv(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

fn allow_list(section: Option<&Vec<(String, String)>>, what: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut out = BTreeMap::new();
    for (name, value) in section.into_iter().flatten() {
        if !apkaudio_contracts::machine_command::is_name(name) {
            return Err(format!("[{MODULE}.{what}] {name} is not a legal name (A-Z a-z 0-9 . _ -)"));
        }
        let a = argv(value);
        if a.is_empty() {
            return Err(format!("[{MODULE}.{what}] {name} has no command"));
        }
        out.insert(name.clone(), a);
    }
    Ok(out)
}

impl Settings {
    /// Parse config.ini. Every key in `[machine]` is required, so a key removed
    /// is an agent that names it and refuses to start, not one that guesses.
    pub fn from_ini(text: &str) -> Result<Settings, String> {
        let all = sections(text);
        let main = all.get(MODULE).ok_or(format!("config.ini has no [{MODULE}]"))?;
        let mut map: BTreeMap<&str, &str> = BTreeMap::new();
        for (k, v) in main {
            if RUNNER_KEYS.contains(&k.as_str()) {
                continue;
            }
            if !KEYS.contains(&k.as_str()) {
                return Err(format!("[{MODULE}] {k} is read by nothing"));
            }
            map.insert(k.as_str(), v.as_str());
        }
        let get = |k: &str| map.get(k).copied().ok_or(format!("config.ini declares no {k}"));
        let secs = |k: &str| -> Result<u64, String> {
            let v = get(k)?;
            let n = v.parse::<u64>().map_err(|_| format!("{k} = {v} is not whole seconds"))?;
            if n == 0 { Err(format!("{k} = 0")) } else { Ok(n) }
        };
        let flag = |k: &str| -> Result<bool, String> {
            match get(k)? {
                "true" => Ok(true),
                "false" => Ok(false),
                v => Err(format!("{k} = {v} is not true/false")),
            }
        };
        let probe = get("probe")?.to_string();
        if !apkaudio_contracts::topics::is_address(&probe) {
            return Err(format!("probe = {probe} is not a topic segment"));
        }
        let hostname = Some(get("hostname")?.to_string()).filter(|h| !h.is_empty());
        if let Some(h) = &hostname
            && !apkaudio_contracts::topics::is_address(h)
        {
            return Err(format!("hostname = {h} is not a topic segment"));
        }
        let power = match get("power_method")? {
            "none" => PowerMethod::None,
            "os" => {
                let (off, cycle) = (argv(get("os_off")?), argv(get("os_cycle")?));
                if off.is_empty() || cycle.is_empty() {
                    return Err("power_method = os needs os_off and os_cycle".into());
                }
                PowerMethod::Os { off, cycle }
            }
            "redfish" => {
                let url = get("redfish_url")?.trim_end_matches('/').to_string();
                if !(url.starts_with("https://") || url.starts_with("http://")) {
                    return Err("power_method = redfish needs redfish_url = https://…".into());
                }
                let system = get("redfish_system")?.to_string();
                if !apkaudio_contracts::machine_command::is_name(&system) {
                    return Err(format!("redfish_system = {system} is not a name"));
                }
                PowerMethod::Redfish { url, system, insecure: flag("redfish_insecure")? }
            }
            "ipmi" => {
                let host = get("ipmi_host")?.to_string();
                if host.is_empty() || host.starts_with('-') || host.contains(char::is_whitespace) {
                    return Err("power_method = ipmi needs ipmi_host".into());
                }
                PowerMethod::Ipmi { host }
            }
            other => return Err(format!("power_method = {other} is not none | os | redfish | ipmi")),
        };
        // Empty is legal and honest: no program is called a discipliner, so the
        // clock block says `ntp_service: false` on the host rather than guess.
        let disciplining_programs: Vec<String> = get("clock_disciplining_programs")?
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect();
        if let Some(p) = disciplining_programs.iter().find(|p| p.len() > 15) {
            return Err(format!(
                "clock_disciplining_programs: {p} is longer than /proc comm's 15 bytes and could never match"
            ));
        }
        let wol_target = get("wol_target")?.to_string();
        wol_target
            .parse::<std::net::SocketAddr>()
            .map_err(|_| format!("wol_target = {wol_target} is not address:port"))?;
        Ok(Settings {
            restate: Duration::from_secs(secs("restate_s")?),
            probe,
            hostname,
            dry_run: flag("dry_run")?,
            max_age: Duration::from_secs(secs("max_age_s")?),
            command_timeout: Duration::from_secs(secs("command_timeout_s")?),
            wake_relay: flag("wake_relay")?,
            wol_target,
            power,
            commands: allow_list(all.get(&format!("{MODULE}.commands")), "commands")?,
            deploys: allow_list(all.get(&format!("{MODULE}.deploy")), "deploy")?,
            disciplining_programs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CONFIG_INI;

    #[test]
    fn the_shipped_config_parses_and_is_dry() {
        let s = Settings::from_ini(CONFIG_INI).unwrap();
        assert!(s.dry_run, "shipped dry");
        assert!(!s.wake_relay);
        assert_eq!(s.power, PowerMethod::None);
        assert_eq!(s.commands["disk"], vec!["df", "-h"]);
        assert!(s.deploys.is_empty());
    }

    #[test]
    fn an_unread_key_is_named() {
        let text = CONFIG_INI.replace("restate_s = 30", "restate_s = 30\nshell = bash");
        assert!(Settings::from_ini(&text).unwrap_err().contains("shell"));
    }

    #[test]
    fn a_missing_key_is_named() {
        let text = CONFIG_INI.replace("max_age_s = 120\n", "");
        assert!(Settings::from_ini(&text).unwrap_err().contains("max_age_s"));
    }

    #[test]
    fn power_methods_parse() {
        let t = CONFIG_INI.replace("power_method = none", "power_method = redfish")
            .replace("redfish_url =", "redfish_url = https://bmc.local/");
        assert_eq!(Settings::from_ini(&t).unwrap().power,
            PowerMethod::Redfish { url: "https://bmc.local".into(), system: "1".into(), insecure: true });
        let t = CONFIG_INI.replace("power_method = none", "power_method = ipmi");
        assert!(Settings::from_ini(&t).unwrap_err().contains("ipmi_host"));
        let t = CONFIG_INI.replace("power_method = none", "power_method = os");
        assert!(matches!(Settings::from_ini(&t).unwrap().power, PowerMethod::Os { .. }));
    }

    #[test]
    fn the_disciplining_programs_come_from_config() {
        let s = Settings::from_ini(CONFIG_INI).unwrap();
        for p in ["chronyd", "ntpd", "systemd-timesyn", "ptp4l", "phc2sys", "openntpd"] {
            assert!(s.disciplining_programs.iter().any(|q| q == p), "{p} missing");
        }
        let t = CONFIG_INI.replace("clock_disciplining_programs = ", "clock_disciplining_programs = timemaster, ");
        assert_eq!(Settings::from_ini(&t).unwrap().disciplining_programs[0], "timemaster");
        let t = CONFIG_INI.replace("clock_disciplining_programs = ", "clock_disciplining_programs = systemd-timesyncd ");
        assert!(Settings::from_ini(&t).unwrap_err().contains("15 bytes"));
    }

    #[test]
    fn an_allow_list_name_must_be_a_name() {
        let t = CONFIG_INI.replace("uptime = uptime", "up;time = uptime");
        assert!(Settings::from_ini(&t).is_err());
    }
}
