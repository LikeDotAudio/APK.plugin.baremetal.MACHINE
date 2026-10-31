// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! THE OPERATOR BOUNDARY, END TO END (audit 2026-10-30).
//!
//! The agent's whole safety story is two connections and a broker ACL: it
//! HEARS commands as `apkaudio-machine`, the broker lets only
//! `apkaudio-operator` WRITE the command leaf, and it SAYS its answers on the
//! house connection. The unit tests hold the parts; this test holds the
//! assembly, against a real Mosquitto on a private loopback port (spawned and
//! killed here — never the bench broker), with the ACL the bench ships:
//!
//! * an anonymous command is never heard (no answer at all);
//! * an `apkaudio-operator` command for an allow-listed name is answered
//!   `done`, dry (the shipped config is dry);
//! * an `apkaudio-operator` command for a name not on the list is `refused`.
//!
//! Skipped, with a line saying so, on a machine without the `mosquitto`
//! binary (`mosquitto_passwd` too).

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use apkaudio_contracts::machine_command as mc;
use rumqttc::{Client, Event, MqttOptions, Packet, QoS};

/// The command-leaf lines of `POD.databus/DATABUS.Broker.MQTT/SRC/acl.local`
/// (the anonymous block, the operator and the machine ear), as shipped
/// 2026-10-30. A copy, not a path into another repository: this repo must
/// build and test on its own. If the bench ACL changes shape, change it here.
const ACL: &str = "\
topic readwrite #
topic read $SYS/#
topic deny APK.audio/System/BareMetal/+/outgoing/command
topic deny APK.audio/System/BareMetal/+/+/outgoing/command
topic deny APK.audio/System/BareMetal/+/+/+/outgoing/command
topic deny APK.audio/System/BareMetal/+/+/+/+/outgoing/command

user apkaudio-operator
topic readwrite #
topic read $SYS/#

user apkaudio-machine
topic read APK.audio/System/BareMetal/+/outgoing/command
topic read APK.audio/System/BareMetal/+/+/outgoing/command
topic read APK.audio/System/BareMetal/+/+/+/outgoing/command
topic read APK.audio/System/BareMetal/+/+/+/+/outgoing/command
";

const HOST: &str = "acltest";
const PROBE: &str = "LinuxDesktop";

fn binary(name: &str) -> Option<PathBuf> {
    for dir in std::env::var("PATH").unwrap_or_default().split(':').chain(["/usr/sbin", "/usr/local/sbin", "/sbin"]) {
        let candidate = Path::new(dir).join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// The broker, killed when the test ends however it ends.
struct Broker(Child);
impl Drop for Broker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn client(id: &str, port: u16, user: Option<(&str, &str)>) -> (Client, rumqttc::Connection) {
    let mut o = MqttOptions::new(id, "127.0.0.1", port);
    o.set_keep_alive(Duration::from_secs(5));
    if let Some((u, p)) = user {
        o.set_credentials(u, p);
    }
    Client::new(o, 16)
}

fn command(id: &str, name: &str) -> Vec<u8> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    serde_json::json!({
        "id": id, "verb": "run", "name": name,
        "session": "mlog-20261030-0001", "operator": "APK/Test", "issued_at_ms": now,
    })
    .to_string()
    .into_bytes()
}

/// The next answer for `id` within `within`, or `None`.
fn answer_for(rx: &mpsc::Receiver<serde_json::Value>, id: &str, within: Duration) -> Option<serde_json::Value> {
    let until = Instant::now() + within;
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(doc) if doc["id"] == id => return Some(doc),
            Ok(_) => continue,
            Err(_) => return None,
        }
    }
    None
}

#[test]
fn only_the_operator_is_heard_and_answered() {
    let (Some(mosquitto), Some(passwd)) = (binary("mosquitto"), binary("mosquitto_passwd")) else {
        eprintln!("SKIPPED: no mosquitto / mosquitto_passwd on this machine");
        return;
    };
    let dir = std::env::temp_dir().join(format!("apk-machine-acl-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pw = dir.join("passwd");
    std::fs::write(&pw, "").unwrap();
    for (u, p) in [("apkaudio-operator", "op-secret"), ("apkaudio-machine", "ear-secret")] {
        let ok = Command::new(&passwd).arg("-b").arg(&pw).arg(u).arg(p).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
        assert!(ok.success(), "mosquitto_passwd {u}");
    }
    std::fs::write(dir.join("acl"), ACL).unwrap();
    let port = free_port();
    let conf = dir.join("mosquitto.conf");
    let mut f = std::fs::File::create(&conf).unwrap();
    writeln!(f, "listener {port} 127.0.0.1\nallow_anonymous true\npassword_file {}\nacl_file {}\npersistence false\nlog_type error", pw.display(), dir.join("acl").display()).unwrap();
    drop(f);
    let _broker = Broker(Command::new(&mosquitto).arg("-c").arg(&conf).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
    let up = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(up.elapsed() < Duration::from_secs(5), "mosquitto never listened on {port}");
        std::thread::sleep(Duration::from_millis(50));
    }

    // The agent, as shipped (dry), answering for HOST, its ear as apkaudio-machine
    // and its house connection anonymous.
    let config = apkaudio_machine::CONFIG_INI.replace("\nhostname =\n", &format!("\nhostname = {HOST}\n"));
    assert!(config.contains(&format!("hostname = {HOST}")), "config.ini still has an empty `hostname =` line");
    let config_path = dir.join("config.ini");
    std::fs::write(&config_path, config).unwrap();
    // SAFETY: the only test in this binary; nothing else reads the environment concurrently.
    unsafe {
        std::env::set_var("APK_PLUGIN_CONFIG", &config_path);
        std::env::set_var(apkaudio_machine::EAR_USERNAME_VARIABLE, "apkaudio-machine");
        std::env::set_var(apkaudio_machine::EAR_PASSWORD_VARIABLE, "ear-secret");
        std::env::remove_var("APK_MQTT_USERNAME");
        std::env::remove_var("APK_MQTT_PASSWORD");
    }
    std::thread::spawn(move || apkaudio_machine::run_machine_agent("127.0.0.1", port));

    // The shell's side: the operator, reading every answer.
    let (state, _) = mc::state_topic(PROBE, HOST).unwrap();
    let (inbox, _) = mc::command_topic(PROBE, HOST).unwrap();
    let (operator, mut op_conn) = client("acltest-operator", port, Some(("apkaudio-operator", "op-secret")));
    operator.subscribe(&state, QoS::AtLeastOnce).unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for event in op_conn.iter() {
            match event {
                Ok(Event::Incoming(Packet::Publish(p))) => {
                    if let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&p.payload) {
                        let _ = tx.send(doc);
                    }
                }
                Ok(_) => {}
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    });
    let (anonymous, mut anon_conn) = client("acltest-anonymous", port, None);
    std::thread::spawn(move || for _ in anon_conn.iter() {});

    // Give the ear its CONNACK and subscription (the operator's answer below
    // waits up to 5 s anyway).
    std::thread::sleep(Duration::from_millis(1000));

    operator.publish(&inbox, QoS::AtLeastOnce, false, command("cmd-0902-oper", "uptime")).unwrap();
    let done = answer_for(&rx, "cmd-0902-oper", Duration::from_secs(5)).expect("the operator's command is answered");
    assert_eq!(done["status"], mc::STATUS_DONE, "{done}");
    assert_eq!(done["dry_run"], true, "shipped dry: {done}");
    assert_eq!(done["by"], HOST);

    // Only now — with the ear proven listening — does silence mean the ACL.
    anonymous.publish(&inbox, QoS::AtLeastOnce, false, command("cmd-0901-anon", "uptime")).unwrap();
    assert_eq!(answer_for(&rx, "cmd-0901-anon", Duration::from_secs(2)), None, "an anonymous command was heard");

    operator.publish(&inbox, QoS::AtLeastOnce, false, command("cmd-0903-oper", "nope")).unwrap();
    let refused = answer_for(&rx, "cmd-0903-oper", Duration::from_secs(5)).expect("an unknown name is answered");
    assert_eq!(refused["status"], mc::STATUS_REFUSED, "{refused}");

    let _ = std::fs::remove_dir_all(&dir);
}
