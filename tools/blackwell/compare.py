#!/usr/bin/env python3
"""Compare two llm_driver_bench JSONs and two hymt3_bench JSONs (before -> after).
Usage: compare.py BENCH_BEFORE BENCH_AFTER HY_BEFORE HY_AFTER
       compare.py --merge OUT.json RUN1.json RUN2.json ...
"""
import json
import statistics as st
import sys


def merge(out, paths):
    """Per-key median over several llm_driver_bench runs (nested dicts included)."""
    runs = [json.load(open(p)) for p in paths]

    def m(vals):
        if all(isinstance(v, dict) for v in vals):
            return {k: m([v[k] for v in vals]) for k in vals[0] if all(k in v for v in vals)}
        if all(isinstance(v, (int, float)) and not isinstance(v, bool) for v in vals):
            return st.median(vals)
        return vals[0]

    d = m(runs)
    d["merged_from"] = paths
    d["per_run_h2d_pinned_gbps"] = [r["h2d_pinned_gbps"] for r in runs]
    d["per_run_pinned_alloc_1gib_ms"] = [r["pinned_alloc_1gib_ms"] for r in runs]
    json.dump(d, open(out, "w"), indent=1)


if sys.argv[1] == "--merge":
    merge(sys.argv[2], sys.argv[3:])
    sys.exit(0)

bb, ba, hb, ha = (json.load(open(p)) for p in sys.argv[1:5])

ROWS = [
    ("launch+sync spin median us", lambda d: d["launch_sync_roundtrip_us_spin"]["median"], -1),
    ("launch+sync blocking median us", lambda d: d["launch_sync_roundtrip_us_blocking_sync"]["median"], -1),
    ("launch+sync blocking p99 us", lambda d: d["launch_sync_roundtrip_us_blocking_sync"]["p99"], -1),
    ("eager launch us/kernel", lambda d: d["eager_launch_submit_us_per_kernel"], -1),
    ("graph64 replay+sync median us", lambda d: d["graph64_replay_sync_us"]["median"], -1),
    ("memalloc 1GiB us", lambda d: d["memalloc_1gib_us_median"], -1),
    ("vmm map us/2MiB", lambda d: d["vmm_create_map_access_us_per_2mib"], -1),
    ("pinned alloc 1GiB ms", lambda d: d["pinned_alloc_1gib_ms"], -1),
    ("host register 1GiB ms", lambda d: d["host_register_1gib_ms"], -1),
    ("H2D pinned GB/s", lambda d: d["h2d_pinned_gbps"], 1),
    ("D2H pinned GB/s", lambda d: d["d2h_pinned_gbps"], 1),
    ("H2D pageable GB/s", lambda d: d["h2d_pageable_gbps"], 1),
    ("H2D registered GB/s", lambda d: d["h2d_registered_gbps"], 1),
    ("VRAM D2D GB/s", lambda d: d["vram_d2d_copy_gbps"], 1),
    ("VRAM stream read GB/s", lambda d: d["vram_stream_read_4gib_gbps"], 1),
]


def prefill(d, approx):
    k = next(k for k in d if k.startswith("prefill_") and abs(int(k[8:-3]) - approx) < 200)
    return st.median(r[3] for r in d[k])


HY = [
    ("Hy-MT3 weight load s", lambda d: d["load"]["load_s"], -1),
    ("Hy-MT3 start->healthy s", lambda d: d["load"]["process_start_to_health_s"], -1),
    ("decode tok/s (short prompt)", lambda d: st.median(d["short_prompt_decode256"]["decode_tok_s"]), 1),
    ("decode tok/s (1.85k prompt)", lambda d: st.median(d["long_prompt_2k_decode128"]["decode_tok_s"]), 1),
    ("prefill tok/s (~1.86k)", lambda d: prefill(d, 1858), 1),
    ("prefill tok/s (~7.4k)", lambda d: prefill(d, 7378), 1),
]

print(f"| metric | before | after | change |\n|---|---:|---:|---:|")
for rows, b, a in ((ROWS, bb, ba), (HY, hb, ha)):
    for name, f, better in rows:
        try:
            x, y = f(b), f(a)
            if x is None or y is None:
                raise TypeError(name)
            ch = (y - x) / x * 100 if x else float("nan")
        except (KeyError, TypeError, StopIteration):
            print(f"| {name} | n/a | n/a | |")
            continue
        mark = "better" if ch * better > 1 else ("worse" if ch * better < -1 else "same")
        print(f"| {name} | {x:,.2f} | {y:,.2f} | {ch:+.1f}% ({mark}) |")
