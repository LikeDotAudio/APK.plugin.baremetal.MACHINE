# Delivery of PLUGIN.MACHINE

← [Publishing](INDEX.md) · [Repo README](../../README.md)

| | |
|---|---|
| **Image** | `apk-plugins:local`, built once for every plugin by `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile` (target `plugins`) |
| **Binary** | `/usr/local/bin/apk-machine` |
| **Started by** | the engine's `Docker/docker-compose.yml` `include:` list, profile `baremetal` |
| **Repository** | `LikeDotAudio/APK.plugin.baremetal.MACHINE` (private), a submodule at `PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE` |
| **CI** | every push: `LikeDotAudio/APK.plugin.SDK` `plugin-ci.yml`. It needs an SDK tag that carries `apkaudio_contracts::machine_command` (added after `sdk-v0.1`); until one is published the standalone build cannot resolve it, while the monorepo build patches the contracts to the local tree. |

Build and start it on this node (dry, as shipped):

```sh
docker compose -f 'PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml' --profile build build
COMPOSE_PROFILES=baremetal docker compose -f 'PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml' up -d
```

Give it its ear once the broker has the operator role (`DATABUS.Broker.MQTT/Docker/docker-compose.operator.yml`):
set `APK_MACHINE_MQTT_USERNAME=apkaudio-machine` and `APK_MACHINE_MQTT_PASSWORD` in the environment
compose reads. Test it without the bench: `cargo test -p apkaudio-machine --manifest-path
PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml`.
