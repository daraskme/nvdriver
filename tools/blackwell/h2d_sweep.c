// Host<->device copy bandwidth by transfer size, and a sustained-H2D mode for watching
// the PCIe link while traffic flows. CUDA Driver API only.
//
//   h2d_sweep sweep             sizes 1 MiB .. 4 GiB: pinned H2D/D2H, pageable H2D,
//                               write-combined H2D (median of several reps, GB/s = 1e9 B/s)
//   h2d_sweep sustain <secs>    back-to-back 1 GiB pinned H2D; one line per second
//
// Output: one JSON object (sweep) or JSON lines (sustain) on stdout.
// Uses 4 GiB VRAM + up to 12 GiB host memory (sweep), 1 GiB + 1 GiB (sustain).
#define _GNU_SOURCE
#include <cuda.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define CK(x)                                                                          \
    do {                                                                               \
        CUresult r_ = (x);                                                             \
        if (r_ != CUDA_SUCCESS) {                                                      \
            const char *s_ = "?";                                                      \
            cuGetErrorString(r_, &s_);                                                 \
            fprintf(stderr, "%s:%d %s -> %d (%s)\n", __FILE__, __LINE__, #x, (int)r_, s_); \
            exit(1);                                                                   \
        }                                                                              \
    } while (0)

#define MiB (1024ull * 1024)
#define GiB (1024ull * MiB)

static double now_s(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec + t.tv_nsec / 1e9;
}
static int cmp_d(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}
static double median(double *v, int n) {
    qsort(v, n, sizeof *v, cmp_d);
    return n % 2 ? v[n / 2] : 0.5 * (v[n / 2 - 1] + v[n / 2]);
}

typedef enum { H2D, D2H } dir_t;

// Event-timed async copy, median GB/s over reps.
static double bw(CUstream s, CUevent a, CUevent b, dir_t d, CUdeviceptr dev, void *host, size_t sz, int reps) {
    double v[64];
    for (int i = -1; i < reps; i++) { // i == -1 is a warmup
        float ms;
        CK(cuEventRecord(a, s));
        if (d == H2D) CK(cuMemcpyHtoDAsync(dev, host, sz, s));
        else CK(cuMemcpyDtoHAsync(host, dev, sz, s));
        CK(cuEventRecord(b, s));
        CK(cuEventSynchronize(b));
        CK(cuEventElapsedTime(&ms, a, b));
        if (i >= 0) v[i] = sz / (ms * 1e6);
    }
    return median(v, reps);
}

// Synchronous pageable H2D, wall-clock timed.
static double bw_pageable(CUdeviceptr dev, void *host, size_t sz, int reps) {
    double v[64];
    for (int i = -1; i < reps; i++) {
        double t = now_s();
        CK(cuMemcpyHtoD(dev, host, sz));
        if (i >= 0) v[i] = sz / ((now_s() - t) * 1e9);
    }
    return median(v, reps);
}

int main(int argc, char **argv) {
    if (argc < 2) { fprintf(stderr, "usage: %s sweep | sustain <secs>\n", argv[0]); return 2; }
    CUdevice dev;
    CUcontext ctx;
    CK(cuInit(0));
    CK(cuDeviceGet(&dev, 0));
    CK(cuDevicePrimaryCtxRetain(&ctx, dev));
    CK(cuCtxSetCurrent(ctx));
    CUstream s;
    CK(cuStreamCreate(&s, CU_STREAM_NON_BLOCKING));
    CUevent a, b;
    CK(cuEventCreate(&a, 0));
    CK(cuEventCreate(&b, 0));

    if (!strcmp(argv[1], "sustain")) {
        double secs = argc > 2 ? atof(argv[2]) : 10;
        CUdeviceptr d;
        void *h;
        CK(cuMemAlloc(&d, GiB));
        CK(cuMemAllocHost(&h, GiB));
        memset(h, 0x5a, GiB);
        double t0 = now_s(), tick = t0;
        size_t bytes = 0;
        while (now_s() - t0 < secs) {
            CK(cuMemcpyHtoDAsync(d, h, GiB, s));
            CK(cuStreamSynchronize(s));
            bytes += GiB;
            double t = now_s();
            if (t - tick >= 1.0) {
                printf("{\"t\": %.2f, \"h2d_gbps\": %.2f}\n", t - t0, bytes / ((t - tick) * 1e9));
                fflush(stdout);
                bytes = 0;
                tick = t;
            }
        }
        CK(cuMemFreeHost(h));
        CK(cuMemFree(d));
    } else {
        const size_t MAX = 4 * GiB;
        CUdeviceptr d;
        void *pin, *wc, *pg;
        CK(cuMemAlloc(&d, MAX));
        CK(cuMemAllocHost(&pin, MAX));
        CK(cuMemHostAlloc(&wc, MAX, CU_MEMHOSTALLOC_WRITECOMBINED));
        pg = aligned_alloc(4096, MAX);
        if (!pg) return 3;
        memset(pin, 0x11, MAX);
        memset(wc, 0x22, MAX);
        memset(pg, 0x33, MAX);
        printf("{\n  \"unit\": \"GB/s (1e9 B/s)\",\n  \"rows\": [\n");
        for (size_t sz = MiB; sz <= MAX; sz *= 2) {
            int reps = sz <= 64 * MiB ? 21 : (sz <= 512 * MiB ? 9 : 5);
            double h2d = bw(s, a, b, H2D, d, pin, sz, reps);
            double d2h = bw(s, a, b, D2H, d, pin, sz, reps);
            double wch = bw(s, a, b, H2D, d, wc, sz, reps);
            double pgh = bw_pageable(d, pg, sz, reps < 9 ? reps : 9);
            printf("    {\"size_mib\": %llu, \"h2d_pinned\": %.2f, \"d2h_pinned\": %.2f, "
                   "\"h2d_writecombined\": %.2f, \"h2d_pageable\": %.2f}%s\n",
                   sz / MiB, h2d, d2h, wch, pgh, sz == MAX ? "" : ",");
            fflush(stdout);
        }
        printf("  ]\n}\n");
        free(pg);
        CK(cuMemFreeHost(wc));
        CK(cuMemFreeHost(pin));
        CK(cuMemFree(d));
    }
    CK(cuEventDestroy(a));
    CK(cuEventDestroy(b));
    CK(cuStreamDestroy(s));
    CK(cuDevicePrimaryCtxRelease(dev));
    return 0;
}
