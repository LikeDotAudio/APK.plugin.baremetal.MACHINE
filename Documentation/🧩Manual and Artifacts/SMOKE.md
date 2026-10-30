# Smoke test — PLUGIN.MACHINE

Is `PLUGIN.MACHINE` deployed? Written by `.apk.scripts/smoke.py` from the module's own shape; what each check means is in that script's header.

← [Wiki home](../README.md)

**✅ PASS** — 2/2 checks, since 2026-10-30 19:01 EDT

| Check | Target | Result | Detail |
|---|---|---|---|
| pushed | [APK.plugin.baremetal.MACHINE](https://github.com/LikeDotAudio/APK.plugin.baremetal.MACHINE) | ✅ | HEAD is on origin |
| container | `Plugin-MACHINE` | ✅ | running, healthy |

Re-run: `python3 .apk.scripts/smoke.py PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE`

<!-- smoke:sig d3f3b5cc7de1 since 2026-10-30 19:01 EDT -->
