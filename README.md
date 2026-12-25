# APK:plugin:MACHINE

**Documentation:** [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) · [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md) · [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md) · [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

The machine agent: power, a named command and a deploy on the machine it runs on — only as
the shell confirmed, logged and sent them (PLAN-3394.01). TRUNK-CASTER's ⏻ ›_ ⤒ buttons end here.

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: it runs a binary from the shared plugin image built by `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile`, extending `plugin-host` in `DISCOVERY.Engine/Docker/plugin-base.yml` |
| **Source** | `SRC/` — crate `apkaudio-machine`, a member of the `DISCOVERY.Engine/SRC` workspace (as `members/PLUGIN.MACHINE`); bin `apk-machine` |
| **Container** | `Plugin-MACHINE`, command `apk-machine` |
| **Profile** | none — every node role (`x-apk-every-role: true`, no `profiles:`) — its `detail` carries this machine's clock discipline, which WEB.OsApi's `/api/time` reads |
| **Network** | host |
| **Capability** | none (`cap_drop: ALL` from the base) |
| **Talks to** | the broker (two connections), and — when not dry — this machine's BMC, the LAN broadcast (Wake-on-LAN), and the programs its allow-lists name |
| **Bus token** | `machine` |
| **CI** | `.github/workflows/ci.yml` → `LikeDotAudio/APK.plugin.SDK` `plugin-ci.yml` |

## What it hears and says

```text
APK.audio/System/BareMetal/MonitorProbes/{any probe}/{this host}/outgoing/command   heard, as apkaudio-machine
APK.audio/System/BareMetal/MonitorProbes/{probe}/{host}/incoming/state              the answer, RETAINED
APK.audio/System/BareMetal/MonitorProbes/{probe}/{this host}/incoming/detail        what it can do + `clock`, RETAINED
```

The address is the one PLUGIN.DESKTOP_MONITOR already reports this host under, so a machine has
one place on the bus. The envelope is `apkaudio_contracts::machine_command` (Rust, Python and
TypeScript twins in `contracts/`, one vector file `contracts/vectors/machine_command.json`):

| verb | carries | does |
|---|---|---|
| `power` | `action` on / off / cycle (+ `mac` for on) | `power_method`: `os` (systemctl), `redfish` (this machine's BMC), `ipmi`, or `none` (refuses off/cycle). `on` for another, dead, machine is a wake relay's: a magic packet to `mac`. |
| `run` | `name` | the argv `[machine.commands]` gives that name — no shell |
| `deploy` | `name` | the argv `[machine.deploy]` gives that name — no shell |

Every command needs `session` (the shell's confirmation log id), `operator`, and an `issued_at_ms`
within `max_age_s`; an id is obeyed once. Anything else is answered `refused`, retained, with why.

## Who may command it

Only the broker user `apkaudio-operator`, which the shell (Portal-OsApi, `POST /api/machine/command`)
holds and uses after a person confirmed and the line was logged. The broker's ACL
(`DATABUS.Broker.MQTT/SRC/acl.local`) denies every other client — anonymous included — the
command leaf, read and write. So this agent hears commands as `apkaudio-machine`, a second
connection whose only right is to read that leaf; everything it says goes out anonymously, as
every plugin's does.

| Variable | For |
|---|---|
| `APK_MACHINE_MQTT_USERNAME` / `_PASSWORD` | the ear (`apkaudio-machine`, minted by `DATABUS.Broker.MQTT/SRC/mint_operator_credentials.sh`) |
| `APK_MACHINE_BMC_USER` / `_PASSWORD` | this machine's BMC, for `redfish` / `ipmi` (the password goes to curl on stdin and to ipmitool as `IPMI_PASSWORD`, never argv) |

## Shipped dry

`dry_run = true`: every verb is parsed, planned and answered with what it *would* run; nothing
runs and no packet leaves. A bench turns it live in its own `APK_PLUGIN_CONFIG` file.

## Running it for real

In the container it has no host PID, no docker socket and no capability, so only `redfish`,
`ipmi` and Wake-on-LAN (network calls) can be live there. `power_method = os`, a `run` that
should act on the host and a `deploy` need `apk-machine` on the host itself, under the systemd
unit in [`SRC/host/apk-machine.service`](SRC/host/apk-machine.service):

| On the host | From | What |
|---|---|---|
| `/usr/local/bin/apk-machine` | the plugin image (below), or `cargo build --release --manifest-path SRC/Cargo.toml` | the same binary the container runs |
| `/etc/apk-machine/config.ini` | a copy of [`SRC/config.ini`](SRC/config.ini), edited | this bench's `[machine]`: `power_method = os`, the allow-lists, and `dry_run = false` once rehearsed. It **replaces** the compiled-in file, so keep every key |
| `/etc/apk-machine/apk-machine.env` | [`SRC/host/apk-machine.env.example`](SRC/host/apk-machine.env.example), filled; root, mode 0600 | `MQTT_HOST`/`PORT`, `APK_PLUGIN_CONFIG`, the ear's `apkaudio-machine` password, the BMC's if any. Required: the unit will not start without it |
| `/etc/systemd/system/apk-machine.service` | `SRC/host/apk-machine.service` | runs it as root (poweroff, reboot and the docker socket are root's), restarts on failure, liveness file `/run/apk-machine/alive` |

```sh
M=PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE
id=$(docker create apk-plugins:local) && sudo docker cp "$id:/usr/local/bin/apk-machine" /usr/local/bin/apk-machine; docker rm "$id"
/usr/local/bin/apk-machine --help                                   # touches no broker
sudo install -d -m 0700 /etc/apk-machine
sudo install -m 0600 "$M/SRC/config.ini"                  /etc/apk-machine/config.ini        # then edit it
sudo install -m 0600 "$M/SRC/host/apk-machine.env.example" /etc/apk-machine/apk-machine.env  # then fill it
sudo install -m 0644 "$M/SRC/host/apk-machine.service"    /etc/systemd/system/apk-machine.service
sudo systemctl daemon-reload && sudo systemctl enable --now apk-machine
journalctl -u apk-machine -f
```

**One agent per host:** with the unit enabled, do not start `Plugin-MACHINE` (it is in every node role)
on the same host — two agents would hear and answer every command. Rehearse with `dry_run = true`
first: every verb is answered with the argv it *would* run. The unit is checked with
`systemd-analyze verify`; nothing in this repository installs or enables it.

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 2/2 since 2026-10-30 19:01 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
