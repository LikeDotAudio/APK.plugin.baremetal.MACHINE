// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! What a confirmed command becomes on this machine — decided here, with no
//! I/O, so every verb and every refusal is a unit test and no test powers
//! anything. `lib.rs` carries the plan out (or, dry, only says it).

use apkaudio_contracts::machine_command::{Command, VERB_DEPLOY, VERB_POWER, VERB_RUN};

use crate::settings::{PowerMethod, Settings};

/// One thing to do, or the reason not to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Run `argv` directly (no shell). `stdin` and `env` carry a secret and are
    /// never shown; `shown` is what the answer and the log may say.
    Exec { argv: Vec<String>, stdin: Option<String>, env: Vec<(String, String)>, shown: String, goes_down: bool },
    /// Send a Wake-on-LAN magic packet to `mac`.
    Wake { mac: String },
    /// Nothing to do, and that is the answer (power on of a machine that is on).
    Already(String),
    /// Not done, and why.
    Refuse(String),
}

/// The BMC credential, from the environment — never from config.ini.
pub type Bmc = Option<(String, String)>;

/// `mine`: the command is addressed to this agent's own host. A command for
/// another host is this agent's only when it is a wake relay and the command is
/// `power on` with a MAC; anything else for another host is `None`, ignored.
pub fn plan(cmd: &Command, s: &Settings, mine: bool, bmc: &Bmc) -> Option<Plan> {
    if !mine {
        return match (cmd.verb.as_str(), cmd.action.as_deref(), &cmd.mac) {
            (VERB_POWER, Some("on"), Some(mac)) if s.wake_relay => Some(Plan::Wake { mac: mac.clone() }),
            _ => None,
        };
    }
    Some(match cmd.verb.as_str() {
        VERB_POWER => power(cmd.action.as_deref().unwrap_or(""), s, bmc),
        VERB_RUN => allowed(&s.commands, cmd.name.as_deref(), "run"),
        VERB_DEPLOY => allowed(&s.deploys, cmd.name.as_deref(), "deploy"),
        other => Plan::Refuse(format!("unknown verb {other}")),
    })
}

fn allowed(list: &std::collections::BTreeMap<String, Vec<String>>, name: Option<&str>, verb: &str) -> Plan {
    match name.and_then(|n| list.get(n)) {
        Some(argv) => Plan::Exec { argv: argv.clone(), stdin: None, env: vec![], shown: argv.join(" "), goes_down: false },
        None => Plan::Refuse(format!(
            "`{}` is not in this machine's {verb} allow-list ({})",
            name.unwrap_or(""),
            if list.is_empty() { "empty".to_string() } else { list.keys().cloned().collect::<Vec<_>>().join(", ") }
        )),
    }
}

fn power(action: &str, s: &Settings, bmc: &Bmc) -> Plan {
    let goes_down = action != "on";
    match &s.power {
        PowerMethod::None if action == "on" => Plan::Already("already on — this machine's own agent answered".into()),
        PowerMethod::None => Plan::Refuse("this machine has no power_method (config.ini)".into()),
        PowerMethod::Os { .. } if action == "on" => Plan::Already("already on — this machine's own agent answered".into()),
        PowerMethod::Os { off, cycle } => {
            let argv = if action == "off" { off.clone() } else { cycle.clone() };
            Plan::Exec { shown: argv.join(" "), argv, stdin: None, env: vec![], goes_down }
        }
        PowerMethod::Redfish { url, system, insecure } => {
            let Some((user, pass)) = bmc else {
                return Plan::Refuse("APK_MACHINE_BMC_USER / APK_MACHINE_BMC_PASSWORD are not set".into());
            };
            let reset = match action { "on" => "On", "off" => "ForceOff", _ => "ForceRestart" };
            let endpoint = format!("{url}/redfish/v1/Systems/{system}/Actions/ComputerSystem.Reset");
            let mut argv: Vec<String> = ["curl", "-sS", "--fail-with-body", "-m", "30"].map(String::from).to_vec();
            if *insecure {
                argv.push("-k".into());
            }
            argv.extend(["-X", "POST", "-H", "Content-Type: application/json", "-d"].map(String::from));
            argv.push(format!("{{\"ResetType\":\"{reset}\"}}"));
            // The credential goes in on stdin as a curl config line, so it is
            // never in argv, where `ps` and /proc would show it.
            argv.extend(["--config", "-"].map(String::from));
            argv.push(endpoint.clone());
            let esc = |t: &str| t.replace('\\', "\\\\").replace('"', "\\\"");
            Plan::Exec {
                argv,
                stdin: Some(format!("user = \"{}:{}\"\n", esc(user), esc(pass))),
                env: vec![],
                shown: format!("redfish POST {endpoint} ResetType={reset}"),
                goes_down,
            }
        }
        PowerMethod::Ipmi { host } => {
            let Some((user, pass)) = bmc else {
                return Plan::Refuse("APK_MACHINE_BMC_USER / APK_MACHINE_BMC_PASSWORD are not set".into());
            };
            let argv: Vec<String> = ["ipmitool", "-I", "lanplus", "-H", host, "-U", user, "-E", "chassis", "power", action]
                .map(String::from)
                .to_vec();
            Plan::Exec {
                shown: format!("ipmitool -H {host} chassis power {action}"),
                argv,
                stdin: None,
                // -E: ipmitool reads the password from IPMI_PASSWORD, not argv.
                env: vec![("IPMI_PASSWORD".into(), pass.clone())],
                goes_down,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apkaudio_contracts::machine_command::parse;

    fn settings(edit: &[(&str, &str)]) -> Settings {
        let mut t = crate::CONFIG_INI.to_string();
        for (a, b) in edit {
            assert!(t.contains(a), "{a}");
            t = t.replace(a, b);
        }
        Settings::from_ini(&t).unwrap()
    }

    fn cmd(body: &str) -> Command {
        let base = r#""id":"cmd-0001-abcd","session":"mlog-0001-abcd","operator":"APK/Anthony","issued_at_ms":1"#;
        parse(format!("{{{base},{body}}}").as_bytes()).unwrap()
    }

    #[test]
    fn a_machine_with_no_power_method_refuses_off_and_is_already_on() {
        let s = settings(&[]);
        assert!(matches!(plan(&cmd(r#""verb":"power","action":"cycle""#), &s, true, &None), Some(Plan::Refuse(_))));
        assert!(matches!(plan(&cmd(r#""verb":"power","action":"on""#), &s, true, &None), Some(Plan::Already(_))));
    }

    #[test]
    fn os_reboot_runs_the_configured_argv_and_goes_down() {
        let s = settings(&[("power_method = none", "power_method = os")]);
        match plan(&cmd(r#""verb":"power","action":"cycle""#), &s, true, &None) {
            Some(Plan::Exec { argv, goes_down, .. }) => {
                assert_eq!(argv, vec!["systemctl", "reboot"]);
                assert!(goes_down);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn redfish_keeps_the_password_out_of_argv() {
        let s = settings(&[("power_method = none", "power_method = redfish"), ("redfish_url =", "redfish_url = https://bmc.lan")]);
        let bmc = Some(("admin".to_string(), "s3cret\"x".to_string()));
        match plan(&cmd(r#""verb":"power","action":"off""#), &s, true, &bmc) {
            Some(Plan::Exec { argv, stdin, shown, .. }) => {
                assert!(!argv.iter().any(|a| a.contains("s3cret")), "{argv:?}");
                assert!(stdin.unwrap().contains("admin:s3cret\\\"x"));
                assert!(argv.contains(&"{\"ResetType\":\"ForceOff\"}".to_string()));
                assert!(argv.last().unwrap().ends_with("/redfish/v1/Systems/1/Actions/ComputerSystem.Reset"));
                assert!(!shown.contains("s3cret"));
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(plan(&cmd(r#""verb":"power","action":"off""#), &s, true, &None), Some(Plan::Refuse(_))));
    }

    #[test]
    fn ipmi_passes_the_password_by_environment() {
        let s = settings(&[("power_method = none", "power_method = ipmi"), ("ipmi_host =", "ipmi_host = 10.0.0.9")]);
        let bmc = Some(("admin".to_string(), "pw".to_string()));
        match plan(&cmd(r#""verb":"power","action":"cycle""#), &s, true, &bmc) {
            Some(Plan::Exec { argv, env, .. }) => {
                assert_eq!(argv[argv.len() - 3..], ["chassis", "power", "cycle"]);
                assert!(!argv.contains(&"pw".to_string()));
                assert_eq!(env, vec![("IPMI_PASSWORD".to_string(), "pw".to_string())]);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn run_and_deploy_only_from_the_allow_list() {
        let s = settings(&[]);
        assert!(matches!(plan(&cmd(r#""verb":"run","name":"uptime""#), &s, true, &None),
            Some(Plan::Exec { ref argv, .. }) if argv == &vec!["uptime".to_string()]));
        assert!(matches!(plan(&cmd(r#""verb":"run","name":"reboot""#), &s, true, &None), Some(Plan::Refuse(_))));
        assert!(matches!(plan(&cmd(r#""verb":"deploy","name":"plugins""#), &s, true, &None), Some(Plan::Refuse(_))));
    }

    #[test]
    fn another_machines_command_is_ignored_unless_relaying_a_wake() {
        let wake = cmd(r#""verb":"power","action":"on","mac":"aa:bb:cc:00:11:22""#);
        assert_eq!(plan(&wake, &settings(&[]), false, &None), None, "not a relay");
        let relay = settings(&[("wake_relay = false", "wake_relay = true")]);
        assert_eq!(plan(&wake, &relay, false, &None), Some(Plan::Wake { mac: "aa:bb:cc:00:11:22".into() }));
        assert_eq!(plan(&cmd(r#""verb":"power","action":"cycle""#), &relay, false, &None), None);
        assert_eq!(plan(&cmd(r#""verb":"run","name":"uptime""#), &relay, false, &None), None);
    }
}
