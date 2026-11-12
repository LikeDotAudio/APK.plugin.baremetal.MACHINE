// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! apkaudio-machine — the machine agent (PLAN-3394.01). It carries out what
//! TRUNK-CASTER's ⏻ ›_ ⤒ buttons ask, after the shell has confirmed and logged
//! them and published them as `apkaudio-operator`:
//!
//! ```text
//!   …/BareMetal/MonitorProbes/{any probe}/{this host}/outgoing/command   heard (as apkaudio-machine)
//!   …/BareMetal/MonitorProbes/{probe}/{host}/incoming/state              the answer, RETAINED
//!   …/BareMetal/MonitorProbes/{probe}/{this host}/incoming/detail        what it can do, RETAINED
//! ```
//!
//! WHAT IT OBEYS. A body `apkaudio_contracts::machine_command::parse` accepts
//! (which needs the shell's confirmation log id as `session`), issued within
//! `max_age_s`, never seen before, and then only what `plan` makes of it:
//! power by the method config.ini names, a `run` or `deploy` NAME from the
//! allow-lists in config.ini. Everything else is answered `refused`, retained,
//! so the shell sees why.
//!
//! TWO CONNECTIONS. The ear subscribes as `apkaudio-machine` (APK_MACHINE_MQTT_*),
//! the one identity besides the operator that the broker lets hear a machine
//! command. Everything the agent says goes out on the house connection, as
//! every other plugin's does. With the ear's variables unset it listens
//! anonymously, which works only on a broker without the operator ACL.
//!
//! SHIPPED DRY. `dry_run = true` in config.ini: every verb is checked and
//! answered with what it WOULD run, and nothing runs and no packet is sent.

use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use apkaudio_contracts::machine_command::{
    self as mc, Command, STATUS_ACCEPTED, STATUS_DONE, STATUS_ERROR, STATUS_REFUSED,
};
use rumqttc::{Event, Packet, QoS};
use serde_json::json;

pub mod clock;
pub mod exec;
pub mod plan;
pub mod self_test;
pub mod settings;
pub mod wol;

pub use settings::Settings;
use plan::{Bmc, Plan};

/// The compiled-in config.ini — a self test and the agent read the same text.
pub const CONFIG_INI: &str = include_str!("../config.ini");

/// The ear's broker identity, from the environment (never config.ini).
pub const EAR_USERNAME_VARIABLE: &str = "APK_MACHINE_MQTT_USERNAME";
pub const EAR_PASSWORD_VARIABLE: &str = "APK_MACHINE_MQTT_PASSWORD";
/// This machine's BMC credential, for power_method = redfish | ipmi.
pub const BMC_USER_VARIABLE: &str = "APK_MACHINE_BMC_USER";
pub const BMC_PASSWORD_VARIABLE: &str = "APK_MACHINE_BMC_PASSWORD";

/// How many command ids are remembered, so a redelivery is not run twice.
const SEEN: usize = 256;

fn env_pair(user: &str, pass: &str) -> Option<(String, String)> {
    let u = std::env::var(user).ok().filter(|u| !u.trim().is_empty())?;
    let p = std::env::var(pass).ok().filter(|p| !p.is_empty())?;
    Some((u, p))
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// The config this run uses: `APK_PLUGIN_CONFIG`'s file instead of the
/// compiled-in one when it names one, as the runner does.
pub fn config_text() -> String {
    std::env::var("APK_PLUGIN_CONFIG").ok().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_else(|| CONFIG_INI.to_string())
}

/// This host's name as DESKTOP_MONITOR reads it, unless config.ini names one.
pub fn hostname(s: &Settings) -> String {
    s.hostname.clone().unwrap_or_else(|| {
        std::fs::read_to_string("/proc/sys/kernel/hostname").map(|h| h.trim().to_string()).unwrap_or_default()
    })
}

/// This host's MACs, from sysfs: every interface but loopback and all-zero.
/// Published in `detail` so the shell can wake this machine once it is off.
pub fn macs() -> Vec<(String, String)> {
    let mut out = vec![];
    if let Ok(dir) = std::fs::read_dir("/sys/class/net") {
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Ok(mac) = std::fs::read_to_string(entry.path().join("address")) else { continue };
            let mac = mac.trim().to_lowercase();
            if name == "lo" || mac == "00:00:00:00:00:00" || !mc::is_mac(&mac) {
                continue;
            }
            // A physical port has a `device` link; bridges, veths and tunnels do not.
            if entry.path().join("device").exists() {
                out.push((name, mac));
            }
        }
    }
    out.sort();
    out
}

/// The retained `detail`: who this agent is, what it will do, and how far
/// this machine's clock can be trusted (`clock`, see clock.rs) — restated
/// every `restate_s`, so a reader can tell a stale word by `clock.at_ms`.
pub fn detail(s: &Settings, host: &str, macs: &[(String, String)], clock: &serde_json::Value) -> String {
    json!({
        "hostname": host,
        "agent": "apkaudio-machine",
        "version": env!("CARGO_PKG_VERSION"),
        "dry_run": s.dry_run,
        "power_method": s.power.label(),
        "wake_relay": s.wake_relay,
        "macs": macs.iter().map(|(i, m)| json!({"interface": i, "mac": m})).collect::<Vec<_>>(),
        "commands": s.commands.keys().collect::<Vec<_>>(),
        "deploys": s.deploys.keys().collect::<Vec<_>>(),
        "power": mc::POWER_ACTIONS,
        "max_age_s": s.max_age.as_secs(),
        "clock": clock,
    })
    .to_string()
}

/// Whether a command is too old (or from too far in the future) to obey.
pub fn stale(issued_at_ms: u64, now_ms: u64, max_age: Duration) -> bool {
    issued_at_ms.abs_diff(now_ms) > max_age.as_millis() as u64
}

/// The ear's session: the runner's `Session` (client id
/// `apk-machine-ear-<node>-<pid>-<nonce>`, keep-alive) with the EAR's
/// credentials — or none (anonymous) — never the house's
/// `broker_auth::credentials()`: an anonymous ear that silently became the
/// house user would hear with the wrong identity.
pub fn ear_session(mqtt_host: &str, mqtt_port: u16, identity: Option<&(String, String)>) -> (rumqttc::Client, rumqttc::Connection) {
    apk_plugin_runner::session::Session::new(self_test::MODULE, "ear")
        .to(mqtt_host, mqtt_port)
        .capacity(64)
        .credentials(identity.cloned())
        .connect()
}

/// The agent: blocking, run on its own thread by the runner.
pub fn run_machine_agent(mqtt_host: &str, mqtt_port: u16) {
    let settings = match Settings::from_ini(&config_text()) {
        Ok(s) => s,
        Err(why) => {
            apk_plugin_runner::elog!(error, "🛑 [machine] {why}");
            apk_plugin_runner::loopback::fatal(why);
            return;
        }
    };
    let host = hostname(&settings);
    if !apkaudio_contracts::topics::is_address(&host) {
        apk_plugin_runner::elog!(error, "🛑 [machine] hostname {host:?} is not a topic segment; set hostname in config.ini");
        apk_plugin_runner::loopback::fatal(format!("hostname {host:?} is not a topic segment"));
        return;
    }
    let bmc: Bmc = env_pair(BMC_USER_VARIABLE, BMC_PASSWORD_VARIABLE);

    // The house connection: everything this agent SAYS — the runner's
    // `Session` (client id `apk-machine-house-<node>-<pid>-<nonce>`, the house
    // credentials, keep-alive, backoff-paced drain).
    let client = apk_plugin_runner::session::Session::new(self_test::MODULE, "house")
        .to(mqtt_host, mqtt_port)
        .capacity(64)
        .spawn_drained();

    // The ear: what this agent HEARS, as apkaudio-machine.
    let ear_identity = env_pair(EAR_USERNAME_VARIABLE, EAR_PASSWORD_VARIABLE);
    let (ear, mut ear_connection) = ear_session(mqtt_host, mqtt_port, ear_identity.as_ref());
    let mut filters = vec![mc::inbox(&host)];
    if settings.wake_relay {
        filters = vec![mc::all_inboxes()];
    }
    let (tx, rx) = mpsc::channel::<(String, Vec<u8>)>();
    let ear_for_events = ear.clone();
    let filters_for_events = filters.clone();
    std::thread::spawn(move || {
        for event in apk_plugin_runner::session::paced("machine:ear", &mut ear_connection) {
            match event {
                // Subscribed again on every connect: a clean session forgets.
                Event::Incoming(Packet::ConnAck(_)) => {
                    for f in &filters_for_events {
                        let _ = ear_for_events.try_subscribe(f.clone(), QoS::AtLeastOnce);
                    }
                }
                Event::Incoming(Packet::Publish(p)) => {
                    // TRAFFIC, counted for the loopback telemetry (ROAD-3472):
                    // a command on the inbox is what this agent listens for.
                    apk_plugin_runner::loopback::packet_received();
                    let _ = tx.send((p.topic.clone(), p.payload.to_vec()));
                }
                _ => {}
            }
        }
    });

    println!(
        "🚀 [machine] {host} → {mqtt_host}:{mqtt_port} · ear {} · {} · power {} · relay {} · {} commands, {} deploys",
        ear_identity.as_ref().map(|(u, _)| u.as_str()).unwrap_or("anonymous"),
        if settings.dry_run { "DRY RUN" } else { "LIVE" },
        settings.power.label(),
        settings.wake_relay,
        settings.commands.len(),
        settings.deploys.len(),
    );

    let macs = macs();
    let detail_topic = mc::detail_topic(&settings.probe, &host).map(|t| t.0);
    let agent_state = apkaudio_contracts::agent_state::AgentReport::listening(
        self_test::MODULE,
        &format!("{host}: {} · power {}", if settings.dry_run { "dry run" } else { "live" }, settings.power.label()),
    )
    .and_then(|r| r.publications())
    .unwrap_or_default();
    let restate = |client: &rumqttc::Client| {
        for (topic, payload, retain) in &agent_state {
            apk_plugin_runner::loopback::published(client.publish(topic.clone(), QoS::AtMostOnce, *retain, payload.clone()).is_ok());
        }
        if let Ok(t) = &detail_topic {
            apk_plugin_runner::loopback::published(
                client.publish(t.clone(), QoS::AtLeastOnce, true, detail(&settings, &host, &macs, &clock::read(now_ms(), &settings.disciplining_programs))).is_ok(),
            );
        }
    };
    restate(&client);
    let mut last_restate = std::time::Instant::now();
    let mut seen: VecDeque<String> = VecDeque::new();

    loop {
        apk_plugin_runner::tick();
        if last_restate.elapsed() >= settings.restate {
            restate(&client);
            last_restate = std::time::Instant::now();
        }
        let Ok((topic, payload)) = rx.recv_timeout(Duration::from_secs(1)) else { continue };
        let Some((probe, target)) = mc::address_of(&topic) else { continue };
        let mine = target == host;
        let state = match mc::state_topic(&probe, &target) {
            Ok((t, _)) => t,
            Err(_) => continue,
        };
        let say = |command: Option<&Command>, id: Option<&str>, status: &str, text: &str, dry: bool| {
            let body = mc::answer(command, id, status, text, &host, dry, now_ms());
            println!("📣 [machine] {target} {status}: {text}");
            apk_plugin_runner::loopback::published(client.publish(state.clone(), QoS::AtLeastOnce, true, body).is_ok());
        };
        let command = match mc::parse(&payload) {
            Ok(c) => c,
            Err(r) => {
                // Only the addressee answers a body it cannot read; a relay
                // would otherwise answer every bad command on the bench.
                if mine {
                    say(None, r.id.as_deref(), STATUS_REFUSED, &r.reason, settings.dry_run);
                }
                continue;
            }
        };
        if seen.contains(&command.id) {
            continue;
        }
        seen.push_back(command.id.clone());
        if seen.len() > SEEN {
            seen.pop_front();
        }
        let Some(plan) = plan::plan(&command, &settings, mine, &bmc) else { continue };
        let dry = settings.dry_run || command.dry_run;
        if stale(command.issued_at_ms, now_ms(), settings.max_age) {
            say(Some(&command), None, STATUS_REFUSED, &format!("issued more than {} s ago — a replay is not a press", settings.max_age.as_secs()), dry);
            continue;
        }
        println!("📝 [machine] {} for {target} — session {} by {}", command.describe(), command.session, command.operator);
        match plan {
            Plan::Refuse(why) => say(Some(&command), None, STATUS_REFUSED, &why, dry),
            Plan::Already(why) => say(Some(&command), None, STATUS_DONE, &why, dry),
            Plan::Wake { mac } if dry => say(Some(&command), None, STATUS_DONE, &format!("dry run: would send a magic packet to {mac} via {}", settings.wol_target), true),
            Plan::Wake { mac } => match wol::send(&mac, &settings.wol_target) {
                Ok(()) => say(Some(&command), None, STATUS_DONE, &format!("magic packet sent to {mac} by relay {host}; watch for it to come back alive"), false),
                Err(e) => say(Some(&command), None, STATUS_ERROR, &e, false),
            },
            Plan::Exec { shown, .. } if dry => say(Some(&command), None, STATUS_DONE, &format!("dry run: would run `{shown}`"), true),
            Plan::Exec { argv, stdin, env, shown, goes_down } => {
                if goes_down {
                    // The machine may not live to say `done`: say it first.
                    say(Some(&command), None, STATUS_DONE, &format!("`{shown}` — going down now"), false);
                    std::thread::sleep(Duration::from_secs(1));
                } else {
                    say(Some(&command), None, STATUS_ACCEPTED, &format!("running `{shown}`"), false);
                }
                match exec::run(&argv, stdin.as_deref(), &env, settings.command_timeout, apk_plugin_runner::tick) {
                    Ok((0, out)) if !goes_down => say(Some(&command), None, STATUS_DONE, &format!("`{shown}` exit 0: {out}"), false),
                    Ok((0, _)) => {}
                    Ok((code, out)) => say(Some(&command), None, STATUS_ERROR, &format!("`{shown}` exit {code}: {out}"), false),
                    Err(e) => say(Some(&command), None, STATUS_ERROR, &e, false),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest the binary compiles in parses, declares the loopback port
    /// and lists every key of config.ini's [machine] as read (ROAD-3472).
    #[test]
    fn the_compiled_in_manifest_parses_and_reads_every_config_key() {
        let manifest = apkaudio_contracts::embedded_manifest!().expect("agent.toml parses");
        assert_eq!(manifest.name, "machine");
        assert_eq!(manifest.telemetry_port, 8200);
        let config = apk_plugin_runner::ini_to_json(include_str!("../config.ini"));
        let keys: Vec<&str> = config["machine"].as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(manifest.unread_config_keys(keys), Some(0), "a [machine] key nothing reads");
    }

    #[test]
    fn a_replay_is_stale_and_a_press_is_not() {
        let max = Duration::from_secs(120);
        assert!(!stale(1_000_000, 1_000_000 + 119_000, max));
        assert!(stale(1_000_000, 1_000_000 + 121_000, max));
        assert!(stale(1_000_000 + 121_000, 1_000_000, max), "from the future is no better");
    }

    #[test]
    fn detail_says_what_it_will_do_and_nothing_secret() {
        let s = Settings::from_ini(CONFIG_INI).unwrap();
        let d: serde_json::Value = serde_json::from_str(&detail(&s, "bench1", &[("eth0".into(), "aa:bb:cc:00:11:22".into())], &clock::document(None, None, None, Some("b".into()), 7))).unwrap();
        assert_eq!(d["hostname"], "bench1");
        assert_eq!(d["dry_run"], true);
        assert_eq!(d["commands"], json!(["disk", "uptime"]));
        assert_eq!(d["macs"][0]["mac"], "aa:bb:cc:00:11:22");
        assert_eq!(d["clock"]["boot_id"], "b");
        assert!(d["clock"]["synchronised"].is_null(), "unknown is null, never false");
    }
}
