| metric | before | after | change |
|---|---:|---:|---:|
| launch+sync spin median us | 5.11 | 5.61 | +9.8% (worse) |
| launch+sync blocking median us | 9.12 | 43.83 | +380.6% (worse) |
| launch+sync blocking p99 us | 44.27 | 1,039.41 | +2247.9% (worse) |
| eager launch us/kernel | 3.02 | 1.54 | -48.8% (better) |
| graph64 replay+sync median us | 29.04 | 29.69 | +2.2% (worse) |
| memalloc 1GiB us | 1,811.80 | 1,818.60 | +0.4% (same) |
| vmm map us/2MiB | 46.53 | 33.08 | -28.9% (better) |
| pinned alloc 1GiB ms | 1,433.44 | 403.55 | -71.8% (better) |
| host register 1GiB ms | 415.92 | 89.94 | -78.4% (better) |
| H2D pinned GB/s | 8.33 | 6.84 | -17.9% (worse) |
| D2H pinned GB/s | 7.95 | 7.17 | -9.8% (worse) |
| H2D pageable GB/s | 3.95 | 6.47 | +63.8% (better) |
| H2D registered GB/s | 7.92 | 6.79 | -14.3% (worse) |
| VRAM D2D GB/s | 1,441.40 | 1,469.10 | +1.9% (better) |
| VRAM stream read GB/s | 1,615.20 | 1,639.80 | +1.5% (better) |
| Hy-MT3 weight load s | 11.20 | 13.40 | +19.6% (worse) |
| Hy-MT3 start->healthy s | 11.92 | 14.65 | +22.9% (worse) |
| decode tok/s (short prompt) | 311.20 | 247.10 | -20.6% (worse) |
| decode tok/s (1.85k prompt) | 267.10 | 221.80 | -17.0% (worse) |
| prefill tok/s (~1.86k) | 22,323.00 | 20,136.00 | -9.8% (worse) |
| prefill tok/s (~7.4k) | 19,552.00 | 16,950.00 | -13.3% (worse) |

## Reading (2026-12-02, run 04:24:33–04:25:34 UTC, window from Muse)

- **Contended run.** Three Godot processes and a comfy venv held the GPU (4.1 GB at start,
  62 % util right after). Evidence: Hy-MT3 per-run spread decode 134–256 tok/s and
  prefill 12.5k–20.2k tok/s (baseline spread ±0.1 %), blocking-sync p99 207–2000 µs.
  GPU-bound rows (decode, prefill, blocking sync, Hy-MT3 load) are **not** comparable;
  `iommu=pt` cannot slow decode.
- **Host pinning got cheaper, consistently in all 3 runs:** 1 GiB pinned alloc
  297/476/404 ms (baseline 1,433), host register 139/90/65 ms (baseline 416). Consistent
  with no IOMMU mappings being built, but the earlier contended quick run under translated
  mode also saw 216/55 ms, so the baseline itself may have been a slow outlier.
- **DMA bandwidth did not improve:** pinned H2D 6.84 (runs 6.84/4.20/6.96) vs 8.33 GB/s,
  D2H 7.17 vs 7.95. So the IOMMU is **not** what holds H2D at ~7–8 GB/s on this
  Gen5 x16 link. Link path checked read-only: GPU sits on the CPU PEG root port
  `00:01.0` (Gen5 x16 capable, trains down to Gen2 when idle), zero AER errors.
- Next (needs another idle window): watch link speed during a long H2D transfer,
  sweep transfer sizes 1 MiB–4 GiB, and repeat on a truly idle GPU (Godot closed).
