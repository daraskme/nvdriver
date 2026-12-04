#!/usr/bin/env python3
"""Extracts BINDATA blobs from NVIDIA open-gpu-kernel-modules generated
`g_bindata_*.c` files (MIT, Copyright NVIDIA CORPORATION & AFFILIATES).

Each label has a byte array plus a storage record with the uncompressed size, the
stored size and an `is pData compressed?` flag; compressed blobs are raw DEFLATE.

Usage:
  extract_bindata_595.py <g_bindata_file.c> <LABEL> <out.bin>   # one blob
  extract_bindata_595.py --list <g_bindata_file.c>              # labels and sizes
"""
import re
import sys
import zlib


def parse(path):
    text = open(path, encoding="utf-8").read()
    blobs = {}
    for m in re.finditer(r'// FUNCTION: \w+\("(\w+)"\)', text):
        label = m.group(1)
        arr = re.search(r"_%s_data\[\]\s*=\s*\{(.*?)\};" % label, text[m.end():], re.S)
        # `{ uncompressed size, stored size, <name>_data, is-compressed, ... }`
        rec = re.search(
            r"\{\s*(\d+),[^\n]*\n\s*(\d+),[^\n]*\n\s*\w*_%s_data,[^\n]*\n\s*(NV_TRUE|NV_FALSE)"
            % label, text)
        if not arr or not rec:
            raise SystemExit(f"{path}: cannot parse label {label}")
        data = bytes(int(x, 16) for x in re.findall(r"0x([0-9a-fA-F]{2})", arr.group(1)))
        size, stored, compressed = int(rec.group(1)), int(rec.group(2)), rec.group(3) == "NV_TRUE"
        if len(data) < stored:
            raise SystemExit(f"{label}: array has {len(data)} bytes, record says {stored}")
        data = data[:stored]
        if compressed:
            data = zlib.decompress(data, -15)
        if len(data) != size:
            raise SystemExit(f"{label}: {len(data)} bytes after decode, expected {size}")
        blobs[label] = (data, compressed)
    return blobs


def main():
    if sys.argv[1] == "--list":
        for label, (data, comp) in parse(sys.argv[2]).items():
            print(f"{label}\t{len(data)}\t{'deflate' if comp else 'raw'}")
        return
    path, label, out = sys.argv[1:4]
    data, _ = parse(path)[label]
    open(out, "wb").write(data)
    print(f"{label}: {len(data)} bytes -> {out}")


if __name__ == "__main__":
    main()
