# 🛣 Improvements — PLUGIN.MACHINE (from the 2026-10-30 architecture audit)

What this repo should change to meet the standard, most valuable first. Source: [🔍Audits/ARCHITECTURE-AUDIT.md](../%F0%9F%94%8DAudits/ARCHITECTURE-AUDIT.md).
← [Roadmap](INDEX.md)

| # | Improvement | Category | Effort (S/M/L) | Evidence |
|---|---|---|---|---|
| 1 | Replace the hand-copied `profiles:` list with a single "every role" marker that `plugin-includes.sh` expands (or have the SDK/DockTor own the list). **Waiting on MANAGER.Docktor (handoff filed)** — the check that refuses a profile-less service is DockTor's. | Coupling & Cohesion | M | `Docker/docker-compose.yml` `profiles:` |
| 2 | Make the ear a runner `Session` once it takes a credentials override (`.credentials(Option<(user, pass)>)`), so other ACL'd agents reuse it. This repo's side is done (`ear_session` uses the runner's id, keep-alive and pacing). **Waiting on apk-plugin-runner (handoff filed)**. | Duplication Control | S | `SRC/src/lib.rs` `ear_session` |

Everything else is delivered — see [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).
