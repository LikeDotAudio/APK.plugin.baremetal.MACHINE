# PLUGIN.MACHINE contracts

← [Standards and Protocols](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

Every contract that this code keeps. The command contract is `contracts/rust/src/machine_command.rs`, with a Python and a TypeScript twin in `contracts/`.

## MQTT topics

Under `APK.audio/System/BareMetal/MonitorProbes/{probe}/{host}`:

| Leaf | Direction | Retained | Payload |
|---|---|---|---|
| `outgoing/command` | subscribe (all hosts when `wake_relay`) | no | the command envelope |
| `incoming/state` | publish | yes | the answer |
| `incoming/detail` | publish, every `restate_s` | yes | power method, allow-list names, MACs, `clock` |

The module also has `APK.audio/System/Protocols/machine/…` (runner).

## Command envelope

Keys, and only these: `id`, `verb`, `action`, `name`, `session`, `operator`, `issued_at_ms`, `mac`, `dry_run`. An unknown key refuses the whole body.

| Field | Meaning |
|---|---|
| `verb` | `power`, `run` or `deploy` |
| `action` | `on`, `off` or `cycle` for `power` |
| `name` | allow-list entry for `run` and `deploy` |
| `session` | ID of the confirmation log line of the shell |
| `dry_run` | can make a live agent dry, never a dry agent live |

Answer statuses: `accepted`, `done`, `refused`, `error`.

## Broker identities

| User | Right | Variables |
|---|---|---|
| `apkaudio-operator` | the only writer of `outgoing/command` | held by the shell |
| `apkaudio-machine` | reads the command leaf | `APK_MACHINE_MQTT_USERNAME`, `APK_MACHINE_MQTT_PASSWORD` (`SRC/src/lib.rs:53`) |

## Environment variables

`APK_MACHINE_MQTT_USERNAME`, `APK_MACHINE_MQTT_PASSWORD`, `APK_MACHINE_BMC_USER`, `APK_MACHINE_BMC_PASSWORD` (`SRC/src/lib.rs:53`), `APK_PLUGIN_CONFIG` (replaces the file whole, `lib.rs:75`), `TZ` (`src/clock.rs:103`).

## Configuration (`SRC/config.ini`)

The 16 keys are in `SRC/src/settings.rs:53`; `raise` and `serves` belong to the runner (`:62`). An unknown key is refused by name. Sections `[machine.commands]` and `[machine.deploy]` hold `name = argv`.

## External interfaces

| Interface | Use | Kept by |
|---|---|---|
| Wake-on-LAN magic packet | UDP broadcast to `wol_target` | `SRC/src/wol.rs` |
| Redfish `ComputerSystem.Reset` (`On`, `ForceOff`, `ForceRestart`) | `curl`; credential on standard input | `SRC/src/plan.rs:72` |
| IPMI `chassis power` | `ipmitool -I lanplus -E`; password in `IPMI_PASSWORD` | `SRC/src/plan.rs` |
| `adjtimex` | read-only clock state; synchronised if maximum error is below 16 s | `SRC/src/clock.rs:29` |

## Host service

`SRC/host/apk-machine.service` runs `/usr/local/bin/apk-machine` with `EnvironmentFile=/etc/apk-machine/apk-machine.env`.

## Shared runner contracts

The binary is built on `apk-plugin-runner` (the `APK.plugin.SDK` repository). The runner keeps these contracts for this module. File paths are those of the monorepo engine tree.

| Contract | Value | Kept by |
|---|---|---|
| Broker | `MQTT_HOST`, `MQTT_PORT`, `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:363` (usage text), `Docker/plugin-base.yml` |
| Config, retained | `APK.audio/System/Protocols/machine/config` (the compiled-in `config.ini` as JSON), `/status` = `online`, `/host` on a broker the bench owns | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:181` |
| Last will, retained | `APK.audio/System/Protocols/machine/incoming/state` = `unavailable` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:36` |
| Tick | `APK.audio/System/Protocols/machine/incoming/telemetry`: `uptime_s`, `pid`, `last_tick_age_s`, `image_rev`, `counters` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:409` |
| API description | `APK.audio/System/Protocols/machine/incoming/api` (retained); asked again on `APK.audio/System/Protocols/machine/outgoing/api_get` | `DISCOVERY.Engine/SRC/RUNNER/src/api.rs:262`, `wire.rs:152` |
| Self test | `APK.audio/System/Protocols/machine/outgoing/selftest` and `/outgoing/selftest_run`; the result comes back in the `incoming/` family | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:159`, `wire.rs:337` |
| Override | `APK_PLUGIN_CONFIG` = a `config.ini` file that replaces the compiled-in one | `DISCOVERY.Engine/SRC/RUNNER/src/group.rs:34` |
| Watchdog | `APK_PLUGIN_STALL_SECS` (default 120), `APK_PLUGIN_DRAIN_SECS` (default 8), `APK_POD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:369` |
| Command line | no arguments runs; `--help`, `--version` print and exit; anything else exits 2 | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:355` |
| Disable | `enabled = false` in the module section: the process idles and reports `stub`, "disabled in config" | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:446` |
| Health check | `apk-plugin-health` reads the file the tick writes | `DISCOVERY.Engine/Docker/plugin-base.yml` |
| Loopback telemetry | `GET /status` and `GET /telemetry` on `127.0.0.1:8200`; `APK_TELEMETRY_PORT` moves it, `0` turns it off | `SRC` `agent.toml` `[telemetry]`, `DISCOVERY.Engine/SRC/RUNNER/src/loopback.rs:53` |

## Additions from the line-by-line audit

Paths follow the convention at the top of this page.

### Answers and detail

| Contract | Detail | Kept at |
|---|---|---|
| Answer | `incoming/state`, QoS 1, retained; `accepted`, then `done` or `error` | `src/lib.rs` |
| Detail fields | `hostname`, `agent` = `apkaudio-machine`, `version`, `dry_run`, `power_method`, `wake_relay`, `macs[{interface, mac}]`, `commands[]`, `deploys[]`, `power`, `max_age_s`, `clock` | `src/lib.rs:110-125` |
| `clock` | `synchronised`, `ntp_service`, `disciplined_by`, `timezone`, `boot_id`, `kernel{state, status, maxerror_us, esterror_us, offset_us}`, `at_ms` | `src/clock.rs:126-147` |
| Replay and age | the last 256 ids are refused again; a command older than `max_age` is refused | `src/lib.rs:60`, `:129`, `:263`, `:272` |
| Command output | the last 400 characters | `src/exec.rs:11` |
| Ear session | client role `ear`, QoS 1: the inbox of this host, or all inboxes when `wake_relay` | `src/lib.rs` |

### Configuration, host and wire

| Contract | Detail | Kept at |
|---|---|---|
| Parser | `;` and `#` comments, strict booleans, seconds not 0, `wol_target` = `addr:port`, process names at most 15 bytes, `power_method` = `none`, `os`, `redfish` or `ipmi` | `src/settings.rs:106-199` |
| Environment file | `MQTT_HOST`, `MQTT_PORT`, `APK_NODE` | `host/apk-machine.env.example:6-24` |
| Service | `APK_PLUGIN_HEALTH_FILE=/run/apk-machine/alive`, `SuccessExitStatus=143` | `host/apk-machine.service:39-44` |
| Compose | no profile, `x-apk-every-role`, environment passed through | `Docker/docker-compose.yml:48-51` |
| Wake-on-LAN | 6 bytes `0xFF`, then the MAC 16 times | `src/wol.rs:8` |
| Redfish call | `curl` arguments | `src/plan.rs:73-82` |

## Audit coverage

**Read line by line** (15 files): `.gitignore`, `Docker/docker-compose.yml`, `SRC/Cargo.toml`, `SRC/agent.toml`, `SRC/config.ini`, `SRC/host/apk-machine.env.example`, `SRC/host/apk-machine.service`, `SRC/src/bin/apk-machine.rs`, `SRC/src/clock.rs`, `SRC/src/exec.rs`, `SRC/src/lib.rs`, `SRC/src/plan.rs`, `SRC/src/self_test.rs`, `SRC/src/settings.rs`, `SRC/src/wol.rs`.

Limit of that reading: blank lines, comment-only `//` lines, lines that hold only a closing bracket, and inline `#[cfg(test)]` modules were left out. A line was cut at 300 characters.

**Not read:** `.github/workflows/ci.yml`, `SRC/tests/operator_acl.rs`.

*Part of APK.audio. MIT Licence.*
