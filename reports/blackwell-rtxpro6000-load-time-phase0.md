# Model-load time: phase 0 measurements (2026-12-05, stock 595.99.02)

Goal set by the user on 2026-12-05: load LLM and video-generation models **at least 20 % faster**,
by speeding up start-up.

**Conditions:**
- Host only. No module was loaded or swapped.
- The GPU was idle except for the desktop, Godot and comfy-cuda, which held about 0.6 GB and did no work.
- The CUDA runs were short (a few seconds each) and used a 1 GiB VRAM ring.

**Tools:**
- `tools/blackwell/host_read_bench.c`: file reads only, no GPU. Modes `resid`, `buf` and `direct`.
- `tools/blackwell/load_pipeline_bench.c`: file → pinned staging → VRAM, using the Driver API. It mimics the two engines' loaders. Cold runs drop the file's page cache with `POSIX_FADV_DONTNEED`.
- Raw results: `reports/blackwell-rtxpro6000-load-pipeline-gen1-20261205.jsonl`.

## Target: daraskDSH workloads (user, 2026-12-05: 「daraskDSHに最適化した最強のドライバー」)

What daraskDSH loads per job, with real timings from the `daraskdsh-comfy-cuda` journal on 2026-12-04 09:10–09:17 JST. The link was still Gen5 then.

| Job | Weights | Logged load |
|---|---|---|
| H3 video | DiT bf16 40.2 GB | 8.8 s (4.6 GB/s) |
| | Qwen3-VL TE 24.4 GB | 4.4 s (5.5 GB/s) |
| | video VAE 4.8 GB | 1.6 s |
| | audio VAE 0.26 GB | 0.1 s |
| | **Total** | **≈ 15 s** |
| P-H3 image | DiT int8 21.2 GB | 2.1 s (likely page-cache warm) |
| | TE 3.6 GB | 0.5 s |
| Anima | 4.2 GB | 0.45–0.97 s |
| Hy-MT3 | int8 pack 30.4 GB | 9.3–11.2 s (measured 12-02, Gen1) |

The 20 % target for an H3 job is about 3 s. With cold `O_DIRECT` at about 12 GB/s, 70 GB is about 6 s against today's about 15 s.

## How the engines load today

| Engine | Loader | Pattern |
|---|---|---|
| Hy-MT3 (`engine/src/model.cu` `load_packed`) | 1 thread, `fread` 256 MiB into 2 `cudaMallocHost` buffers, `cudaMemcpyAsync` | buffered, single reader |
| comfy-cuda (`src/models/h3/upload.cu`) | N threads, `pread` 16 MiB pieces into pooled pinned buffers | buffered, parallel |

Model files are cold in the page cache (0 % resident by `mincore`) for the 30 GB int8 and 60 GB bf16 Hy-MT3 packs and for the 7 GB SDXL checkpoint.

## Storage side (no GPU)

8 GiB read from the 3-NVMe LV `nvme6tb-data`:

| Read pattern | GB/s |
|---|---:|
| cold, buffered, 1 thread, 256 MiB (Hy-MT3 pattern) | **4.5** |
| cold, buffered, 8 threads, 16 MiB (comfy-cuda pattern) | 7.4 |
| cold, `O_DIRECT`, 1 / 4 / 16 threads | 10.3 / 12.3 / 12.3 |
| warm (page cache), buffered, 1 / 8 threads | 8.6 / 14.5 |

`O_DIRECT` into `cuMemHostAlloc` memory works on stock 595 (checked).

## Full pipeline: capped by the PCIe link

The full pipeline delivered 1.9–3.4 GB/s in every configuration (`buf` 1×256, `buf` 8×16, `direct` 4×32, 8×16 and 8×64). That is the **Gen1 x16 ceiling**, not storage.

`link_watch.sh` confirms that the GPU and root port `00:01.0` stay at **2.5 GT/s under sustained H2D**:
- every sample was 2.5 GT/s (nvidia-smi gen 1, host max 5);
- H2D measured 3.35–3.55 GB/s;
- `cooling_device0` (`PCIe_Port_Link_Speed_0000:00:01.0`) reads `cur_state=4`, with 0 transitions.

**Regression.** The same boot (2026-12-03 06:39 JST) measured Gen5 and 30–38 GB/s H2D after the BIOS/reboot fix (`blackwell-rtxpro6000-pcie-gen1-finding.md`). Between then and now:
- the VFIO bring-up sessions of 2026-12-04, which ran from 10:09 to 14:50 JST, put the GPU through many vfio-pci resets;
- the GPU was rebound to `nvidia` at 14:50.

No link or retrain message was logged. Leading explanation, not yet proven: a reset retrained the link and it fell back to Gen1, the same marginal-Gen5 training fallback suspected for the 12-02 boot.

## Where start-up time goes (this run)

| Step | Time |
|---|---|
| `cuInit` | 10–134 ms (the first in a while is the slow one) |
| primary context | 177–230 ms |
| pinned staging allocation | about 175 ms/GiB single-threaded (`llm_driver_bench`); 0.1–0.9 s summed across 8 threads for 0.25–1 GiB |
| weights, 30.4 GB int8 Hy-MT3 | ≈ 9 s at Gen1, PCIe-bound |

Estimates for the same 30.4 GB of weights:

| Condition | Rate | Load time |
|---|---:|---:|
| Gen5, today's Hy-MT3 loader (cold, 1 buffered reader) | 4.5 GB/s | ≈ 6.7 s |
| Gen5, parallel `O_DIRECT` (cold) | ≈ 12 GB/s | ≈ 2.5 s |
| Gen5, parallel buffered (warm) | ≈ 14.5 GB/s | ≈ 2.1 s |

## Ranking of levers (measured or bounded)

1. **Restore Gen5. Needs the operator; about 3× on cold loads, more on warm ones.** Either reboot, or `echo 0 > /sys/class/thermal/cooling_device0/cur_state` with no GPU jobs running (option B in the Gen1 finding). Until this is fixed, every other lever is hidden behind 3.5 GB/s.
2. **Loader read path. Engine code, no driver change.**
   - Hy-MT3: replace the single buffered `fread` with parallel `O_DIRECT` reads into pinned pieces (cold 4.5 → about 12 GB/s), with a page-cache-aware fallback when the file is already resident.
   - comfy-cuda: same idea; cold 7.4 → about 12 GB/s.
3. **Driver side. Owned by this project.**
   - Pinned-allocation cost: 5.7 GB/s single-threaded, slower than the link. Faster `nv_alloc_system_pages`, using higher-order pages and cheaper zeroing.
   - Context creation, about 0.2 s.
   - **Link guard:** at probe and after any reset, compare the link speed with `LnkCap` and retrain through `pcie_set_target_speed` when it is downgraded. Stock does not do this, and this machine has now lost Gen5 twice.
4. GPUDirect-Storage-style NVMe → BAR1 P2P: only worth it once storage exceeds the host path. It does not today, since `O_DIRECT` already DMAs straight into pinned memory.

## What was built (2026-12-05): dsh-gen, the daraskDSH native engine

The user narrowed the scope to five features: Anima image, H3 video (ref and I2V; t2v kept), P-H3 image and edit. They asked for C++/CUDA, speed first with reasonable quality, and deletion of comfy-cuda.
- Hy-MT3 is out of scope; its loader change was reverted.
- The model code moved from comfy-cuda into `daraskDSH/plugins/deepseek-gen/engine`.
  - It is now `dsh-gen`: one JSON job in, or `serve` with JSON lines.
  - SDXL, MAGI-2, training, and the ComfyUI server and graph layers were dropped.
- H3 ref mode (`MiniMaxH3ReferenceToVideo`, image refs) is new; comfy-cuda never had it.
- The automation gateway now runs one resident `dsh-gen serve` and listens on 8791 and 8789, so the studio.darask.me tunnel target is unchanged.
- comfy-cuda was removed; its unique files were only test LoRAs and the SDXL base.

**Start-up levers in dsh-gen:**
- Models stay resident across jobs, with LRU eviction against free VRAM.
- The H3 text encoder stays resident when VRAM allows. comfy-cuda unloaded the 24 GB TE after every job.
- The H3 keyframe and reference encoder stays resident. comfy-cuda reloaded the 5 GB VAE on every I2V job.
- Prompt encodings are cached.
- Large safetensors upload through parallel `O_DIRECT` into pinned buffers.

**Measured at Gen1** (link-bound, so cold loads are pessimistic):

| Job | Cold (first job) | Resident (later jobs) |
|---|---|---|
| Anima 832×1216 | 7.5 s (sample 3.9) | ≈ 5 s |
| P-H3 1024² | 11.7 s | 0.88 s |
| H3 i2v 39 frames | 38.7 s (DiT 13.9 s and TE 8.3 s loads at 3.4 GB/s) | — |
| H3 t2v | — | 4.5 s, including TE re-encode 0.25 s and sample 3.4 s |

For comparison, comfy-cuda on 12-04 (Gen5) loaded H3 in ≈ 15 s and reloaded the TE on every job.

`tools/blackwell/link_guard.sh` checks the link speed under H2D load (read-only). `sudo … --fix` asks bwctrl for Gen5 when no compute job runs. Measured now: capped at 2.5 GT/s.

## Next steps

- Operator: restore Gen5 (reboot, or the bwctrl write in an idle window).
- Then re-run the pipeline matrix and a cold end-to-end Hy-MT3 start, which is the baseline for the 20 % target.
- Then measure dsh-gen cold start at Gen5 (H3 and P-H3) against the 12-04 comfy-cuda numbers.

## Status at the 2026-12-05 pause (NVMe reset)

- **Driver:** round 47's M5 is fixed (round 49 fixes included). Level 9 is still gated. Still open: M2–M4, M6–M8, J5–J7, J9, J11.
- **daraskDSH:** the code is in the GitHub repo `daraskme/daraskDSH`, private.
  - `dsh-gen` covers Anima, P-H3 image and edit, and H3 video in t2v, i2v and ref.
  - H3 engines: full (50 steps with block cache and sparse attention), pi (pi-H3 1.5, 2 or 4 steps), turbo (10Eros).
- **LLM:**
  - Baseline (llama.cpp, Q4_K_M with MTP drafting): 140 / 137 / 106 tok/s.
  - basalt is built under `daraskDSH/harness/runtime/basalt`. The next step is to convert Ortenzya's BF16 checkpoint to FP8 with `tools/convert/convert.py --checkpoint --drafter`, then benchmark with `tools/blackwell/llm_api_bench.py`.
- **PCIe link:** still Gen1, pending the reboot.
