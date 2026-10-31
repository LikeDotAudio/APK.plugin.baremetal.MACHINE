# Delivery of PLUGIN.MACHINE

← [Publishing](INDEX.md) · [Repo README](../../README.md)

| | |
|---|---|
| **Image** | `apk-plugins:local`, built once for every plugin by `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile` (target `plugins`) |
| **Binary** | `/usr/local/bin/apk-machine` |
| **Started by** | the engine's `Docker/docker-compose.yml` `include:` list, every node role (`baremetal` … `desktop`; `clock` in `detail` must be said on every node) |
| **Repository** | `LikeDotAudio/APK.plugin.baremetal.MACHINE` (private), a submodule at `PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE` |
| **CI** | every push: `LikeDotAudio/APK.plugin.SDK` `plugin-ci.yml`. `SRC/Cargo.toml` pins SDK tag `sdk-v0.3` (`sdk-v0.2` was the first to carry `apkaudio_contracts::machine_command`); the monorepo build patches the contracts to the local tree. |
| **On a host** | `SRC/host/apk-machine.service` — the binary copied out of `apk-plugins:local` to `/usr/local/bin`, its settings in `/etc/apk-machine/`; installed by hand, never by a script here (README, "Running it for real") |

Build and start it on this node (dry, as shipped):

```sh
docker compose -f 'PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml' --profile build build
COMPOSE_PROFILES=baremetal docker compose -f 'PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml' up -d
```

Give it its ear once the broker has the operator role (`DATABUS.Broker.MQTT/Docker/docker-compose.operator.yml`):
set `APK_MACHINE_MQTT_USERNAME=apkaudio-machine` and `APK_MACHINE_MQTT_PASSWORD` in the environment
compose reads. Test it without the bench: `cargo test -p apkaudio-machine --manifest-path
PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml`.
