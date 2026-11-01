// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! `apk-machine` — this plugin as its own container. The runner connects with
//! a last will, publishes config.ini and `incoming/api` retained, answers
//! `outgoing/selftest_run` through `self_test::self_test_json`, keeps the health
//! file and stops cleanly on SIGTERM; `run_machine_agent` is the rest.
//!
//! `manifest = "agent.toml"` (ROAD-3472): the manifest is compiled in, and the
//! runner serves `GET /status` / `GET /telemetry` on 127.0.0.1:8200 — `running`
//! until the first command reaches the ear, `serving` after.

apk_plugin_runner::main!(token = "machine", lib = apkaudio_machine, run = [run_machine_agent], manifest = "agent.toml");
