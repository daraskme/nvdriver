| metric | before | after | change |
|---|---:|---:|---:|
| launch+sync spin median us | 5.11 | 6.43 | +25.8% (worse) |
| launch+sync blocking median us | 9.12 | 10.58 | +16.0% (worse) |
| launch+sync blocking p99 us | 44.27 | 124.26 | +180.7% (worse) |
| eager launch us/kernel | 3.02 | 1.13 | -62.5% (better) |
| graph64 replay+sync median us | 29.04 | 30.50 | +5.0% (worse) |
| memalloc 1GiB us | 1,811.80 | 1,681.50 | -7.2% (better) |
| vmm map us/2MiB | 46.53 | 28.75 | -38.2% (better) |
| pinned alloc 1GiB ms | 1,433.44 | 178.69 | -87.5% (better) |
| host register 1GiB ms | 415.92 | 49.43 | -88.1% (better) |
| H2D pinned GB/s | 8.33 | 3.50 | -58.0% (worse) |
| D2H pinned GB/s | 7.95 | 3.63 | -54.3% (worse) |
| H2D pageable GB/s | 3.95 | 3.45 | -12.7% (worse) |
| H2D registered GB/s | 7.92 | 3.51 | -55.7% (worse) |
| VRAM D2D GB/s | 1,441.40 | 1,455.70 | +1.0% (same) |
| VRAM stream read GB/s | 1,615.20 | 1,633.80 | +1.2% (better) |
| Hy-MT3 weight load s | 11.20 | 9.30 | -17.0% (better) |
| Hy-MT3 start->healthy s | 11.92 | 10.24 | -14.1% (better) |
| decode tok/s (short prompt) | 311.20 | 303.30 | -2.5% (worse) |
| decode tok/s (1.85k prompt) | 267.10 | 263.80 | -1.2% (worse) |
| prefill tok/s (~1.86k) | 22,323.00 | 21,818.00 | -2.3% (worse) |
| prefill tok/s (~7.4k) | 19,552.00 | 19,217.00 | -1.7% (worse) |
