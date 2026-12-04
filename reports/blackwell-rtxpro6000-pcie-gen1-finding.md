# RTX PRO 6000: PCIe link stuck at Gen1 x16 (2026-12-02 20:59–21:03 UTC, idle GPU)

Window granted by Muse; Godot closed, GPU at ~0.9 GB / 0 % before the run. Host booted
with `iommu=pt`. No module loaded or rebound; stock 595.99.02 throughout.

## Findings

1. **The link runs at 2.5 GT/s (Gen1) x16 under every condition measured**, at both the
   GPU (`0000:01:00.0`) and its CPU root port (`00:01.0`, max 32 GT/s), per sysfs and
   `nvidia-smi` (`pcie.link.gen.current` = `gpucurrent` = 1, `hostmax` = 5):
   - idle, during 15 s of back-to-back 1 GiB pinned H2D
     (`blackwell-rtxpro6000-link-watch-idle.log`, 59/59 samples Gen1, 3.4–3.5 GB/s);
   - during the 1 MiB–4 GiB sweep (137/137 samples Gen1);
   - with the GPU fully loaded by `gpu_busy` (P1, 2,880 MHz, ~310 W, 100 % util) while
     H2D streams (`blackwell-rtxpro6000-link-watch-busy.log`, 55/55 Gen1, 1.8–3.1 GB/s).
   So it is not dynamic power-saving link scaling; the link does not leave Gen1.
2. **Bandwidth is flat at the Gen1 x16 ceiling for every size and buffer type**
   (`blackwell-rtxpro6000-h2d-sweep-idle.json`): 1 MiB–4 GiB, pinned H2D 3.50–3.56,
   D2H 3.60–3.66, write-combined H2D 3.44–3.56, pageable H2D ~3.4–3.5 GB/s.
   Gen1 x16 is 4 GB/s raw, ~3.5 GB/s after encoding/protocol overhead. Gen5 x16 should
   give ~50+ GB/s.
3. Before the `iommu=pt` reboot, `nvidia-smi` once reported `pcie.link.gen.current = 5`
   at P0 (2026-12-02 ~01:50 UTC), and contended runs reached 8–16 GB/s — so the link has
   trained higher on an earlier boot. Even then H2D never exceeded 16 GB/s.
4. Kernel log of the current boot: no PCIe bandwidth/downgrade/AER messages for
   `01:00.0`/`00:01.0`; AER counters are zero. Only NVRM events: 5× Xid 31 (MMU fault,
   `FAULT_PDE`) from `comfy-cuda` on 2026-12-02 14:53–14:57 local — an application fault,
   unrelated to the link.

## Effect on LLM inference

Weight upload, KV-cache offload and any host↔GPU traffic run at ~3.5 GB/s instead of
~50 GB/s (≈14× slower). Decode/prefill themselves are VRAM-bound and unaffected
(Hy-MT3 within 1–3 % of baseline). Model load is PCIe-bound right now: the 30.4 GB
Hy-MT3 pack loaded from page cache in 9.3 s (3.3 GB/s), against a Gen1 floor of ~8.7 s;
at Gen5 the same upload is ~0.6 s of PCIe time, leaving host memory/page cache as the limit.

## Needs root / the operator (read-only first)

```sh
sudo lspci -vv -s 00:01.0 | grep -E 'LnkCap|LnkCtl|LnkSta|LnkCtl2|LnkSta2'
sudo lspci -vv -s 01:00.0 | grep -E 'LnkCap|LnkCtl|LnkSta|LnkCtl2|LnkSta2'
```
`LnkCtl2: Target Link Speed`, `LnkSta2: Equalization ... Successful`, and the root
port's `LnkCap` show whether the slot is capped (BIOS PCIe speed setting) or training
failed (equalization / riser / seating). Things to check physically or in BIOS: PEG slot
speed = Auto/Gen5, riser cable if any, card seating. Not tried by the agent: retraining
the link via `setpci` (AGENTS.md forbids bridge/link resets on the stock driver's GPU).

## Who set the root port to Gen1 (2026-12-03, read-only checks)

Operator's `lspci -vv` (2026-12-03): root port `00:01.0` LnkCap 32GT/s x16, LnkSta 2.5GT/s,
**LnkCtl2 Target Link Speed 2.5GT/s**; GPU `01:00.0` LnkCap 32GT/s x16, LnkSta 2.5GT/s
(downgraded), LnkCtl2 Target 32GT/s. The downstream port's target caps the link.

- Kernel 7.0 PCIe bandwidth controller exposes the port as thermal cooling device
  `cooling_device0` = `PCIe_Port_Link_Speed_0000:00:01.0`: `cur_state=4`, `max_state=4`
  (state = speed steps below Gen5; 4 = Gen1). `get_cur_state` derives this from the
  current target speed, it does not mean the thermal code chose it.
- Its stats show **0 transitions** this boot (`total_trans 0`, all time in state0
  bookkeeping), and no thermal zone is bound to it. thermald and power-profiles-daemon run,
  but a write through `cur_state` would have counted a transition. So neither the thermal
  framework nor a daemon set Gen1 through bwctrl.
- No `pcie_failed_link_retrain` quirk message for `00:01.0` this boot or the previous one
  (the quirk only fired on chipset ports `00:1c.0/1/3`: "removing 2.5GT/s downstream link
  speed restriction / retraining failed" — empty/unused ports, unrelated).
- Previous boot (`-1`, 2026-12-01 15:23 → 12-02 11:54 JST) reached Gen5
  (`nvidia-smi pcie.link.gen.current = 5` at ~10:50 JST 12-02).
- **Most likely: firmware (BIOS) left Target Link Speed = Gen1 on the PEG port at POST** —
  either a fixed PEG speed setting, or a training fallback after a failed/marginal Gen5
  equalization at boot (boot-to-boot variation fits the latter). Not yet proven.

## Options (none executed; each needs the operator's decision)

| # | Action | Effect | Risk |
|---|---|---|---|
| A | BIOS: PEG slot speed = Auto/Gen5; if Gen5 is marginal, fix Gen4 | permanent; Gen4 x16 ≈ 25 GB/s, Gen5 ≈ 50 GB/s | none at runtime; reboot needed |
| B | `echo 0 \| sudo tee /sys/class/thermal/cooling_device0/cur_state` (Gen5) or `1` (Gen4) | kernel's own `pcie_set_target_speed()`: writes LnkCtl2, retrains, waits, keeps bwctrl state coherent; lost on reboot | live retrain of the display GPU under stock nvidia: brief link down; if training fails the GPU can drop off the bus (Xid 79), desktop/jobs die, likely reboot. Do with no GPU jobs, desktop session saved, Gen4 first |
| C | `setpci` LnkCtl2 + LnkCtl Retrain Link on `00:01.0` | same retrain as B | strictly worse than B: bypasses kernel locking/bookkeeping; AGENTS.md forbids `setpci` on bridges of the stock driver's GPU. **Not recommended** |

Recommendation: A first (the reboot is happening anyway — check the BIOS PEG setting), then
verify read-only after boot. Use B only if the link still comes up Gen1, with an explicit go.

## After the next boot (read-only)

```sh
cat /sys/bus/pci/devices/0000:00:01.0/current_link_speed
cat /sys/class/thermal/cooling_device0/{type,cur_state,max_state}   # verify the index first
journalctl -k -b | grep -iE '00:01\.0|01:00\.0' | grep -iE 'GT/s|retrain|bandwidth'
```
then, in a Muse window: `bash tools/blackwell/link_watch.sh 15` (H2D under load) and
`target/blackwell/h2d_sweep sweep`.

## Re-measured after the operator's reboot (boot 2026-12-03 06:39 JST; run 21:42 UTC, idle GPU)

**Fixed: the link now trains to Gen5 under traffic.**
- `blackwell-rtxpro6000-link-watch-boot3.log`: 57/60 samples at 32.0 GT/s x16 on both the
  GPU and root port during 15 s of 1 GiB pinned H2D (`nvidia-smi` gen 5/5/5); the 3 samples
  at 2.5 GT/s are the idle ones before traffic (normal ASPM/link power scaling). H2D
  30.7–37.6 GB/s per second (was 3.4–3.5).
- `blackwell-rtxpro6000-h2d-sweep-boot3.json`, 1 MiB–4 GiB (25/26 link samples Gen5):

  | | Gen1 boot (12-02) | this boot |
  |---|---:|---:|
  | pinned H2D | 3.50–3.56 GB/s | **29.8–38.6 GB/s** |
  | pinned D2H | 3.60–3.66 | **29.3–46.2** |
  | write-combined H2D | 3.44–3.56 | **31.5–42.3** |
  | pageable H2D | ~3.4–3.5 | **10–20.6** (≥32 MiB ~10–13: host-copy bound) |

  ≈10× the Gen1 numbers. Still below a Gen5 x16 ceiling (~55 GB/s) and varying ±15 %
  between sizes; worth a later look (host memory/DMA side), not a link problem.

**Correction:** the earlier reading of `cooling_device0 cur_state` as "speed steps below
Gen5" was wrong. This boot it reads `3/4` while the link runs Gen5, so `cur_state` is not
a direct Gen indicator here; the operator's `lspci` LnkCtl2 / LnkSta remain the ground
truth for the Gen1 boot. Cause of the Gen1 boot is still unproven (firmware training at
POST is the leading guess); it can recur on any boot, so check link speed **under load**
after each boot: `bash tools/blackwell/link_watch.sh 15`.
