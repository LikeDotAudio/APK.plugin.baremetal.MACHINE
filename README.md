# APK:plugin:MACHINE

One line: what this plugin finds or does, and on which wire.

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: it runs a binary from the shared plugin image built by `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile`, extending `plugin-host` in `DISCOVERY.Engine/Docker/plugin-base.yml` |
| **Source** | `SRC/` — crate `apkaudio-machine`, a member of the `DISCOVERY.Engine/SRC` workspace (as `members/PLUGIN.MACHINE`) that also builds from this repository alone; bin `apk-machine` (`apk_plugin_runner::main!(token = "machine", run = [run_machine_agent])`) |
| **Container** | `Plugin-MACHINE`, command `apk-machine` |
| **Profile** | `baremetal` |
| **Network** | host |
| **Capability** | none (`cap_drop: ALL` from the base) |
| **Talks to** | the broker |
| **Bus token** | `machine` |
| **CI** | `.github/workflows/ci.yml` → `LikeDotAudio/APK.plugin.SDK` `plugin-ci.yml` (cargo test + clippy alone, api shape, compose config) |

## Made from the template

`PODS/POD.manager/MANAGER.Docktor/K8/new-plugin.sh MACHINE baremetal` copied
`PODS/POD.THICK/PLUGINS/_template` here (PLAN-3411.01). What it gives, Generation B from the first line:

* `SRC/src/bin/apk-machine.rs` — the whole `main`: the runner connects with a last will,
  publishes `config.ini` and `incoming/api` retained, answers `outgoing/selftest_run`, keeps the
  health file and stops on SIGTERM.
* `SRC/src/lib.rs` — `run_machine_agent`: says `listening` and restates it every `restate_s`.
  Replace its loop with the real work; keep `apk_plugin_runner::tick()` in it.
* `SRC/src/self_test.rs` — the self test every crate answers; add this plugin's own checks.
* `SRC/config.ini` — one key, `restate_s`. Declare a key only where a named function reads it.

Edit this README, the labels in the compose file and the three wiki pages before the first release.

<!-- wiki:smoke -->
**Smoke test** — ❌ FAIL 1/2 since 2026-10-30 18:07 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
