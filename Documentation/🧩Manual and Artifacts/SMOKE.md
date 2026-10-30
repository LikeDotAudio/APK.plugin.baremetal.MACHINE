# Smoke test — PLUGIN.MACHINE

Is `PLUGIN.MACHINE` deployed? Written by `.apk.scripts/smoke.py` from the module's own shape; what each check means is in that script's header.

← [Wiki home](../README.md)

**❌ FAIL** — 1/2 checks, since 2026-10-30 18:07 EDT

| Check | Target | Result | Detail |
|---|---|---|---|
| pushed | [APK.plugin.baremetal.MACHINE](https://github.com/LikeDotAudio/APK.plugin.baremetal.MACHINE) | ✅ | HEAD is on origin |
| container | `Plugin-MACHINE` | ❌ | not on this machine |

Re-run: `python3 .apk.scripts/smoke.py PODS/POD.THICK/PLUGINS/PLUGIN.MACHINE`

<!-- smoke:sig 622b2a3e6ef2 since 2026-10-30 18:07 EDT -->
