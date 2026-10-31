# Architecture of PLUGIN.MACHINE

← [Manual and Artifacts](INDEX.md) · [Repo README](../../README.md)

```text
TRUNK-CASTER (frame) ── declares ──► shell OS.machineCommand ── confirm dialog ──► POST /api/machine/command
                                                                                  (Portal-OsApi: roster check, log line,
                                                                                   publish as apkaudio-operator)
   broker ACL: only apkaudio-operator writes …/outgoing/command; only it and apkaudio-machine read it
                                                                                          │
apk-machine ear (apkaudio-machine) ◄──────────────────────────────────────────────────────┘
   parse → stale? seen? → plan → (dry: say) / exec / wake → incoming/state (retained) ──► machine-bus ──► TRUNK-CASTER row
```

| Part | File | What |
|---|---|---|
| Entry point | `SRC/src/bin/apk-machine.rs` | `apk_plugin_runner::main!` — session, will, `config`, `incoming/api`, self test, health file. |
| Agent | `SRC/src/lib.rs` `run_machine_agent` | Two connections: house = the runner's `Session` (`apk-machine-house-…`), ear = `ear_session` = the runner's `Session` with `.credentials(ear identity)` (the ear's own credentials or none, never the house's; paced by `session::paced`); restates agent state and `detail`; answers each command. The assembly is tested end to end against a private Mosquitto with the bench ACL (`SRC/tests/operator_acl.rs`). |
| Plan | `SRC/src/plan.rs` | Command + settings → Exec / Wake / Already / Refuse. Pure; every verb is a unit test. |
| Exec | `SRC/src/exec.rs` | argv without a shell, a timeout, the tail of the output. |
| Wake | `SRC/src/wol.rs` | the magic packet and its broadcast. |
| Clock | `SRC/src/clock.rs` | this machine's clock discipline for `detail.clock`: kernel `adjtimex` (read-only, no capability; synchronised = maxerror < 16 s, systemd's rule), the running NTP/PTP daemon and time zone (host only, else null), `boot_id` for readers to match their own kernel. WEB.OsApi's `/api/time` reads it instead of timedatectl. |
| Settings | `SRC/config.ini`, `SRC/src/settings.rs` | `[machine]`, `[machine.commands]`, `[machine.deploy]`; `APK_PLUGIN_CONFIG` replaces the file. |
| Self test | `SRC/src/self_test.rs` | mailbox, config section, config parses. |
| Contract | `contracts/{rust,python}/…/machine_command`, `contracts/src/machine-command.ts` | envelope, answer, topics, the ACL deny list; one vector file pins all three. |
| Container | `Docker/docker-compose.yml` | `extends: plugin-host`, every node role (so every node says its clock), the four environment variables. |
| Host unit | `SRC/host/apk-machine.service`, `SRC/host/apk-machine.env.example` | the same binary under systemd on the host, for `power_method = os`, host commands and deploys (not installed by anything here). |

## Bus

| Topic | Dir | Retained |
|---|---|---|
| `APK.audio/System/BareMetal/MonitorProbes/+/{host}/outgoing/command` (all hosts when `wake_relay`) | heard | no |
| `APK.audio/System/BareMetal/MonitorProbes/{probe}/{host}/incoming/state` | said | yes |
| `APK.audio/System/BareMetal/MonitorProbes/{probe}/{this host}/incoming/detail` (with `clock`, restated every `restate_s`) | said | yes |
| `APK.audio/System/Protocols/machine/…` (agent state, config, api) | said | per runner |
