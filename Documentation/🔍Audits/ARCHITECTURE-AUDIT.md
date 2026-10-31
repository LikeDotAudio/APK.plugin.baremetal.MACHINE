# 🔍 Architecture audit — PLUGIN.MACHINE (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
The machine agent. It carries out confirmed operator commands for power (os / Redfish / IPMI / Wake-on-LAN relay), named `run` commands and `deploy`s on the host it runs on, and it publishes that host's clock discipline. Rust crate `apkaudio-machine` (about 1,270 lines, 28 `#[test]`s), shipped dry. 27 tracked files. All source, `Cargo.toml`, `config.ini`, compose and CI were read.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| APK.plugin.SDK (`apk-plugin-runner`, `apkaudio-contracts`) | git deps at tag `sdk-v0.5` (`SRC/Cargo.toml`). The envelope, topics and verbs come from `apkaudio_contracts::machine_command`, and `self_test` / `agent_state` / `broker_backoff` from the SDK too | Shared Kernel (versioned) |
| Portal-OsApi (`POST /api/machine/command`) as `apkaudio-operator` | `…/MonitorProbes/{probe}/{host}/outgoing/command` heard on a second, ACL'd connection | Customer–Supplier. The shell is the only commander |
| TRUNK-CASTER (shell UI) | reads retained `incoming/state` and `incoming/detail` | Published Language |
| WEB.OsApi `/api/time` | reads `detail.clock` (`src/clock.rs`) | Customer–Supplier |
| PLUGIN.DESKTOP_MONITOR | shares the host address `MonitorProbes/{probe}/{host}` (`probe = LinuxDesktop` in `config.ini`) | Partnership on one topic tree |
| DATABUS.Broker.MQTT | ACL `acl.local`, credentials from `mint_operator_credentials.sh` (README) | Conformist |
| DISCOVERY.Engine | compose `extends: ../../../DISCOVERY.Engine/Docker/plugin-base.yml`, binary built into the shared plugin image, crate listed as workspace `members/PLUGIN.MACHINE` | Conformist to the pod's base |
| BMC / LAN | `curl` (Redfish), `ipmitool`, UDP magic packet (`src/plan.rs`, `src/wol.rs`) | External, behind `plan.rs` / `exec.rs` |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 2 | The crate builds from its own repo (SDK by tag); compose `extends:` and the volume include are the recorded house pattern; the `profiles:` list is still copied by hand (handoff to DockTor) |
| Boundary Integrity | 3 | Vendor protocols sit behind `plan.rs` (argv only, no shell; secrets on stdin/env, never argv), `exec.rs`, `wol.rs` and `clock.rs`. Payloads are the SDK's `machine_command` envelope, not internal structs |
| Duplication Control | 3 | Topics, verbs, status words, name validation, backoff, the house session and both client ids come from the SDK/runner; the ear awaits a runner credentials override |
| Testing & Contracts | 3 | 30 unit tests, contract twins and vectors in the SDK, a self test, CI pinned to `@sdk-v0.5`, and an end-to-end operator-ACL test against a private Mosquitto |
| Change management | 3 | SDK and CI by tag; dry by default; crate versioned on behaviour change (0.2.0) with a changelog in DELIVERY.md |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good: the contract lives in the SDK, not here.** `src/lib.rs` imports `machine_command::{Command, STATUS_*}`. Topics are derived with `mc::detail_topic` / `mc::state_topic` / `mc::address_of`. Names and host segments are validated with `apkaudio_contracts::topics::is_address` (`src/settings.rs`). Rust, Python and TS twins share one vector file.
2. **Good: a safe-by-construction executor.** `src/plan.rs` builds argv for `curl` and `ipmitool`, with the BMC password passed on stdin or `IPMI_PASSWORD`. `[machine.commands]`/`[machine.deploy]` are allow-lists run without a shell (`config.ini`). Replay protection uses `max_age_s` and once-only ids.
3. **Good: secrets stay off the published config.** `config.ini` says it is published retained, and the compose file takes `APK_MACHINE_*` from the environment, never the INI (`Docker/docker-compose.yml`, `environment:`). With no credentials set, the ear goes dark rather than open.
4. **Good: identity.** There is no machine list. The agent answers for its own hostname, and the wake relay targets the MAC the shell sends (`config.ini` header). This follows identity = MAC, never IP.
5. **The profile list is copied by hand.** `profiles: [baremetal, discovery, l2, sound, aes67, …, desktop]` must be edited whenever a role is added (the compose comment says so) — hidden temporal coupling with the pod's role list; the fix is DockTor's `plugin-includes.sh` (handoff filed).
6. **The ear is not yet a runner `Session`.** `ear_session` uses the runner's id, keep-alive and pacing but builds its own options, because `Session` cannot yet take other credentials (handoff filed).

Findings 5–7 of the 2026-10-30 audit (compose cross-repo reference, CI `@main`, hand-rolled clients) are delivered or recorded as kept by design — see [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).
