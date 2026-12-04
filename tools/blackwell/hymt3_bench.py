#!/usr/bin/env python3
"""Hy-MT3 end-to-end inference benchmark against a running hy-server.

Same method as the 2026-12-02 stock-595 baseline
(reports/blackwell-rtxpro6000-hymt3-stock595-baseline.json):
  * decode: one warmup + 3 runs per prompt (prefix-cached prompt, temperature 0)
  * prefill: unique prompts (no prefix cache), 1 warmup + 3 runs, max_tokens 1
Usage: hymt3_bench.py [--port 8791] [--load-s X --ready-s Y] > out.json
"""
import argparse
import json
import random
import urllib.request

PARA = ("The committee reviewed the quarterly results of the regional water utility, noting that "
        "maintenance costs rose while consumption fell slightly after a wet spring. Engineers proposed "
        "replacing aging pipes in the northern district, and the finance team asked for a phased schedule. ")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=8791)
    ap.add_argument("--load-s", type=float)
    ap.add_argument("--ready-s", type=float)
    ap.add_argument("--note", default="")
    a = ap.parse_args()
    url = f"http://127.0.0.1:{a.port}/v1/completions"

    def call(prompt, maxt):
        b = json.dumps({"prompt": prompt, "max_tokens": maxt, "temperature": 0, "seed": 1}).encode()
        req = urllib.request.Request(url, b, {"Content-Type": "application/json"})
        return json.load(urllib.request.urlopen(req, timeout=300))

    out = {"note": a.note, "load": {"load_s": a.load_s, "process_start_to_health_s": a.ready_s}}
    short = "Translate the following text into Japanese:\n\n" + PARA + "\n\nJapanese:"
    long_ = "Translate the following text into Japanese:\n\n" + PARA * 40 + "\n\nJapanese:"
    for name, p, mt in [("short_prompt_decode256", short, 256), ("long_prompt_2k_decode128", long_, 128)]:
        call(p, 16)
        runs = [call(p, mt) for _ in range(3)]
        out[name] = {
            "prompt_tokens": runs[0]["usage"]["prompt_tokens"],
            "completion_tokens": [x["usage"]["completion_tokens"] for x in runs],
            "decode_tok_s": [round(x["timings"]["decode_tok_s"], 1) for x in runs],
        }
    for reps in (40, 160):
        rows = []
        for i in range(4):
            tag = f"Document {random.randrange(10**9)}-{i}.\n"
            x = call(tag + "Translate the following text into Japanese:\n\n" + PARA * reps + "\n\nJapanese:", 1)
            rows.append([x["usage"]["prompt_tokens"], x["usage"].get("cached_tokens"),
                         round(x["timings"]["prefill_s"], 4), round(x["timings"]["prefill_tok_s"], 0)])
        out[f"prefill_{rows[0][0]}tok"] = rows[1:]
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
