# Principles PLUGIN.MACHINE keeps

Each rule is pointed at the code that keeps it; where the code bends one, it says so. Ecosystem
rules live in the root: [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md),
[Dockers](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Dockers/readme.Dockers.md).

← [Philosophy](INDEX.md) · [Repo README](../../README.md)

| Principle | Kept by |
|---|---|
| **A frame may not write to hardware.** Nothing here obeys a command without the shell's confirmation log id (`session`), and the broker lets only `apkaudio-operator` — the shell — write one. | `apkaudio_contracts::machine_command::parse`; `DATABUS.Broker.MQTT/SRC/acl.local`. |
| **Never a shell string.** `run` and `deploy` carry a NAME; the argv is this machine's config.ini; it is executed without a shell; a body with an unknown key is refused whole. | [`plan.rs`](../../SRC/src/plan.rs), [`exec.rs`](../../SRC/src/exec.rs) `it_runs_without_a_shell`; contract vector `a command line riding along`. |
| **No list of machines.** An agent answers for the host it runs on; a wake relay answers `power on` for any host to the MAC the command carries. | `plan::plan` `mine`; test `another_machines_command_is_ignored_unless_relaying_a_wake`. |
| **Identity is a MAC or a hostname, never an IP.** Wake goes to a MAC; `detail` lists physical MACs. | `wol.rs` `not_a_mac_is_no_packet`; `macs()` in [`lib.rs`](../../SRC/src/lib.rs). |
| **Every write is answered, retained.** accepted / done / refused / error on `incoming/state`, carrying the id and session. A machine going down says `done` first. | `run_machine_agent` `say`. |
| **Shipped dry.** Real power needs a bench to say so in its own config. | `dry_run = true` in [`config.ini`](../../SRC/config.ini); test `the_shipped_config_parses_and_is_dry`. |
| **A replay is not a press.** Older than `max_age_s`, or an id already seen, is not obeyed. | `stale`; the `seen` ring in `run_machine_agent`. |
| **Secrets from the environment.** config.ini is published retained; BMC and broker credentials never go there, and never into argv. | test `redfish_keeps_the_password_out_of_argv`, `ipmi_passes_the_password_by_environment`. |
| **Tunables live in `config.ini`**, and a key nothing reads is refused by name. | `Settings::from_ini` in [`settings.rs`](../../SRC/src/settings.rs); test `an_unread_key_is_named`. |
| **Builds from its own repository.** No `../` path; the SDK by tag. | [`SRC/Cargo.toml`](../../SRC/Cargo.toml). |

## Where the code bends a rule

* **The compose file reaches into DISCOVERY.Engine by relative path (kept by design).** `extends:
  ../../../DISCOVERY.Engine/Docker/plugin-base.yml` is the house plugin pattern; the volume block that
  had to be copied to match the base is now one declaration, `include:`d from `plugin-volumes.yml`.
* **The ear is not a runner `Session` yet.** `Session` always takes the house credentials, and an ear
  that silently became the house user would hear with the wrong identity, so `ear_session` builds its
  options from the runner's `client_id` and `KEEP_ALIVE` with the ear's own credentials (handoff to
  the runner for a credentials override).
