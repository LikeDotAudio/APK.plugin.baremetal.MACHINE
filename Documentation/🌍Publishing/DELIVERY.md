# Delivery of PLUGIN.MACHINE

← [Publishing](INDEX.md) · [Repo README](../../README.md)

| | |
|---|---|
| **Image** | `apk-plugins:local`, built once for every plugin by `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile` (target `plugins`) |
| **Binary** | `/usr/local/bin/apk-machine` |
| **Started by** | the engine's `Docker/docker-compose.yml` `include:` list, every node role (`x-apk-every-role: true`, no `profiles:`; `clock` in `detail` must be said on every node) |
| **Repository** | `LikeDotAudio/APK.plugin.baremetal.MACHINE` (private), a submodule at `PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE` |
| **CI** | every push: `LikeDotAudio/APK.plugin.SDK` `plugin-ci.yml@sdk-v0.9` (the same tag as the code). `SRC/Cargo.toml` pins SDK tag `sdk-v0.9` (`sdk-v0.2` was the first to carry `apkaudio_contracts::machine_command`); the monorepo build patches the contracts to the local tree. |
| **On a host** | `SRC/host/apk-machine.service` — the binary copied out of `apk-plugins:local` to `/usr/local/bin`, its settings in `/etc/apk-machine/`; installed by hand, never by a script here (README, "Running it for real") |

Build and start it on this node (dry, as shipped):

```sh
docker compose -f 'PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml' --profile build build
COMPOSE_PROFILES=baremetal docker compose -f 'PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml' up -d
```

Give it its ear once the broker has the operator role (`DATABUS.Broker.MQTT/Docker/docker-compose.operator.yml`):
set `APK_MACHINE_MQTT_USERNAME=apkaudio-machine` and `APK_MACHINE_MQTT_PASSWORD` in the environment
compose reads. Test it without the bench: `cargo test -p apkaudio-machine --manifest-path
PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml` — 30 unit tests and `tests/operator_acl.rs`, which
spawns its own Mosquitto (2.x, `mosquitto` + `mosquitto_passwd` on PATH or in `/usr/sbin`; skipped
with a line without them) on a free loopback port with the bench ACL, and kills it after.

## Changelog

`detail.version` (`CARGO_PKG_VERSION`) is what the shell sees, so every behaviour change bumps it.

| Version | Date | Change |
|---|---|---|
| 0.2.0 | 2026-10-30 | Both broker sessions take the runner's client id (`apk-machine-{house,ear}-<node>-<pid>-<nonce>`, was `apkaudio-machine[-ear]-<host>-<pid>`); the house session is the runner's `Session`; the ear is paced by `session::paced`. No change to topics, verbs or payloads. |
| 0.1.0 | 2026-10 | First release (PLAN-3394.01): power / run / deploy, dry by default, two connections. |

## Delivered from the 2026-10-30 audit

Part of the shared plugin image (`apk-plugins:local`, container `Plugin-MACHINE`, every node role).

- **CI pinned** — `.github/workflows/ci.yml` → `plugin-ci.yml@sdk-v0.5`, the tag `SRC/Cargo.toml` pins (the table above said `sdk-v0.3`; corrected).
- **Operator ACL boundary test** — `SRC/tests/operator_acl.rs` runs `run_machine_agent` against a private Mosquitto with the bench ACL's command-leaf lines: an `apkaudio-operator` `run uptime` is answered `done`, dry, `by` this host; only then (ear proven listening) an anonymous command gets no answer at all; an unknown name is `refused`. `cargo test -p apkaudio-machine` 30 + 1 passed.
- **Ear connection via the runner** (this repo's side) — the house connection is `Session::new("machine", "house").spawn_drained()`; the ear is `ear_session`, built from the runner's `session::client_id` / `KEEP_ALIVE` and paced by `session::paced`, with the ear's credentials. A `Session` credentials override, so the ear becomes one line and other ACL'd agents reuse it, is still open (see IMPROVEMENTS).
- **Versioned on behaviour change** — crate 0.1.0 → 0.2.0 (client ids changed) and the changelog above. (DISCOVERY.Engine's `SRC/Cargo.lock` now records 0.2.0 — handoff filed.)
- **Compose volumes** — `include: ../../../DISCOVERY.Engine/Docker/plugin-volumes.yml` replaces the hand-copied block (`docker compose config` byte-identical); the relative `extends` is Kept by design (house plugin pattern, PRINCIPLES.md).

### Final round (2026-10-30)

- **The ear is a runner `Session`** (was IMPROVEMENTS #2, waiting on apk-plugin-runner — delivered by W02 464b00d, `Session::credentials`) — `ear_session` is `Session::new("machine", "ear").credentials(ear).connect()`; both connections now come from the one constructor. `cargo test -p apkaudio-machine` 30 + 1 passed (the operator-ACL test still answers the operator, ignores anonymous, refuses an unknown name).
- **No hand-copied role list** (was IMPROVEMENTS #1, waiting on MANAGER.Docktor — delivered by W06 a7762fe) — `Docker/docker-compose.yml` is marked `x-apk-every-role: true` and the service carries no `profiles:`; `plugin-includes.sh` passes (30 included, 38 members), `docker compose config` resolves the service with and without `COMPOSE_PROFILES`, and the engine aggregator still parses.
- **SDK tag `sdk-v0.7`** (959a16d → 89d2d34) — `SRC/Cargo.toml` (runner and contracts) and `.github/workflows/ci.yml` (`plugin-ci.yml@sdk-v0.7`). v0.7 carries the runner's `session`, `unkept` and `docker/plugin-volumes.yml`, so the standalone build the items above waited on now works. Verified 2026-10-31: `git archive HEAD`, extracted alone, `cd SRC && cargo test` 30 + 1 passed (the operator-ACL test against its private Mosquitto included).
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `.github/workflows/ci.yml` calls `plugin-ci.yml@sdk-v0.9`. Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC` — 31 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 (ROAD-3731: contracts 2.4.0 published) (`0348d76`)
- ROAD-3731: error/warn prints go through apk_plugin_runner::elog! (2 lines) so they reach System/Log/<token>/<level> (`a56ecab`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
