#!/usr/bin/env python3
"""Decode-speed and output check for any OpenAI-compatible chat server (llama-server, basalt serve).

Three requests in the shape of basalt's Gemma 4 table (thinking off): an explanation at temperature 0.6, a JSON list at
0, an essay at 0.6, each run twice (the second is reported). For each: completion tokens, time to first token, decode
tok/s (tokens after the first / time after the first), and the text, saved for side-by-side quality reading.

    python3 tools/blackwell/llm_api_bench.py --url http://127.0.0.1:8793 --label llamacpp-q4km --out reports/x.json
"""
import argparse
import json
import time
import urllib.request

PROMPTS = [
    ("explanation", 0.6, 600, "Explain how a transformer language model generates text, step by step, for a curious "
                               "high-school student."),
    ("json", 0.0, 600, "Return a JSON list of 12 objects describing fictional fantasy characters with the keys name, "
                       "race, class, level (1-20), and a one-sentence backstory. Output only the JSON."),
    ("essay", 0.6, 900, "Write a vivid short story (about 600 words) about a lighthouse keeper who finds a message in "
                        "a bottle written in her own handwriting."),
]


def run(url, model, prompt, temp, max_tokens):
    body = {
        "model": model, "messages": [{"role": "user", "content": prompt}], "temperature": temp,
        "max_tokens": max_tokens, "stream": True, "stream_options": {"include_usage": True},
        "chat_template_kwargs": {"enable_thinking": False}, "reasoning_effort": "none",
    }
    req = urllib.request.Request(url + "/v1/chat/completions", data=json.dumps(body).encode(),
                                 headers={"Content-Type": "application/json"})
    t0 = time.time()
    first = None
    text = []
    pieces = 0
    usage = None
    with urllib.request.urlopen(req, timeout=600) as r:
        for raw in r:
            line = raw.decode("utf-8", "replace").strip()
            if not line.startswith("data:"):
                continue
            data = line[5:].strip()
            if data == "[DONE]":
                break
            ev = json.loads(data)
            if ev.get("usage"):
                usage = ev["usage"]
            for ch in ev.get("choices") or []:
                d = (ch.get("delta") or {}).get("content")
                if d:
                    if first is None:
                        first = time.time()
                    text.append(d)
                    pieces += 1
    t1 = time.time()
    n = (usage or {}).get("completion_tokens") or pieces
    decode = (n - 1) / (t1 - first) if first and t1 > first and n > 1 else 0.0
    return {"tokens": n, "ttft_s": round((first or t1) - t0, 3), "total_s": round(t1 - t0, 3),
            "decode_tok_s": round(decode, 1), "text": "".join(text)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", required=True)
    ap.add_argument("--model", default="default")
    ap.add_argument("--label", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    res = {"label": a.label, "url": a.url, "date": time.strftime("%Y-%m-%dT%H:%M:%S%z"), "runs": {}}
    for name, temp, mx, prompt in PROMPTS:
        run(a.url, a.model, prompt, temp, mx)  # warm-up (first of two)
        r = run(a.url, a.model, prompt, temp, mx)
        res["runs"][name] = r
        print(f"{a.label:>16} {name:>12}: {r['tokens']:4d} tok, ttft {r['ttft_s']:.3f} s, {r['decode_tok_s']:6.1f} tok/s")
    if res["runs"]["json"]["text"]:
        t = res["runs"]["json"]["text"].strip().strip("`")
        t = t[t.find("["):t.rfind("]") + 1] if "[" in t else t
        try:
            res["json_valid"] = isinstance(json.loads(t), list)
        except ValueError:
            res["json_valid"] = False
    with open(a.out, "w") as f:
        json.dump(res, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
