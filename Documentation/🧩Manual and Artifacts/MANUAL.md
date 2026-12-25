# PLUGIN.MACHINE operator manual

← [Manual and Artifacts](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

This manual is in ASD-STE100 Simplified Technical English.

## Purpose

This agent does power, a named command and a deploy on the computer that it runs on. It can also wake another computer. It acts only on a command that a person confirmed in the shell.

## Before you start

- The broker must run on the node.
- The broker ACL must let only `apkaudio-operator` write the command topic.
- You must know which commands you want to permit.
- The plugin ships dry. It shows you each command, but it does not run the command.

WARNING: With `dry_run = false`, a command can power off or restart the computer. Rehearse first.

## Start the agent in its container

1. Open a terminal in the APK.audio monorepo.
2. Start the container:

```sh
docker compose -f 'PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE/Docker/docker-compose.yml' up -d
```

The container cannot power the host. It can use Redfish, IPMI and Wake-on-LAN.

## Run the agent on the host

Use this method for `power_method = os`, host commands and deploys.

CAUTION: Do not run the container and the host service on one computer. Each command gets two answers.

1. Copy the binary `apk-machine` to `/usr/local/bin/`.
2. Copy `SRC/config.ini` to `/etc/apk-machine/config.ini`. Keep every key.
3. Copy `SRC/host/apk-machine.env.example` to `/etc/apk-machine/apk-machine.env`. Set the mode to 0600.
4. Install `SRC/host/apk-machine.service` in `/etc/systemd/system/`.
5. Run `systemctl daemon-reload`, then `systemctl enable --now apk-machine`.
6. Read the log with `journalctl -u apk-machine -f`.

## Screen description

The agent has no screen of its own. TRUNK-CASTER shows its answers. The picture shows the shipped settings and allow-lists.

![The shipped settings of the agent, with dry_run true](../%F0%9F%93%B8Shots/config.png)

The picture is the output of a `grep` command on `SRC/config.ini`.

## Operate

1. Push the power, command or deploy button in TRUNK-CASTER.
2. Confirm the action in the shell dialog.
3. Read the answer on the row of the computer.

The answer status is `accepted`, `done`, `refused` or `error`.

### Permit a command

1. Add a line `name = argv` to `[machine.commands]` or `[machine.deploy]`.
2. Restart the agent.

The agent splits the line on spaces and runs it without a shell. Pipes and `;` do not work.

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| No answer at all | The command came from a user without the operator role, or the ear is anonymous | Set `APK_MACHINE_MQTT_USERNAME` and the password |
| `refused: ... allow-list` | The name is not in the list | Add the name |
| `refused: issued more than 120 s ago` | The command is old or the clocks differ | Check the clocks, then push again |
| `refused: ... power_method` | The computer has no power method | Set `power_method` |
| `refused: APK_MACHINE_BMC_USER ...` | The BMC credential is missing | Set both variables |
| The agent does not start | A key is missing or unknown in the config | Read the log. It names the key |

## Limits

- The agent keeps the last 256 command IDs and ignores a repeat.
- The plugin stops a command after 60 seconds.
- The agent keeps the last 400 characters of the output.
- There is no list of machines. Each agent answers for its own host.

*Part of APK.audio. MIT Licence.*
