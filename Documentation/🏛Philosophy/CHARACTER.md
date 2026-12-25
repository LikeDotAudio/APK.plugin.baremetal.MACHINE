# The character of PLUGIN.MACHINE

← [Philosophy](INDEX.md) · [Wiki home](../README.md) · [Repo README](../../README.md)

## What it cares about

It cares that nothing acts without a confirmed, logged human press. It assumes that a message can be old, repeated or forged.

## Its voice

"SHIPPED DRY." (`SRC/src/lib.rs`).

A stale command gets this answer: "a replay is not a press" (`SRC/src/lib.rs`, the stale branch).

The contract says it in capitals: "NEVER A SHELL STRING." (`contracts/rust/src/machine_command.rs`).

On lists: "THERE IS NO LIST OF MACHINES." (`SRC/config.ini`).

## Odd choices, and the scars behind them

- **Two broker connections.** The agent listens as one user and talks as another. The broker ACL can then hide the commands from every other client.
- **A secret never goes in the config.** The runner publishes the config retained, so passwords come from the environment.
- **The BMC password is not in the process list.** It goes to `curl` on standard input, and to `ipmitool` in an environment variable (`src/plan.rs:80`).
- **An unknown key refuses the whole body.** "an `argv` riding along on a valid `run` is exactly the payload that must not be half-read".
- **The clock comes from the kernel.** `adjtimex` gives the host answer from inside a container with no capability (`src/clock.rs`).
- **Unknown is `null`.** When the agent cannot see the NTP daemon, it says nothing about it.

*Part of APK.audio. MIT Licence.*
