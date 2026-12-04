// Driver-sensitive LLM-inference microbenchmark (CUDA Driver API only).
//
// Measures the paths where the kernel driver, not the GPU, decides the time:
// process/context start, kernel launch and sync round trips under each
// scheduling mode (blocking sync waits on the driver's interrupt path), CUDA
// graph replay (decode loops), weight upload (pinned/pageable/registered H2D),
// large allocations, VMM map growth (paged KV caches), and VRAM streaming
// bandwidth (decode is a pass over all weights per token).
//
// Usage: llm_driver_bench <kernels.ptx> [--quick]
// Prints one JSON object on stdout. Uses at most ~6 GiB VRAM and ~2 GiB host RAM.
#define _GNU_SOURCE
#include <cuda.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define CK(x)                                                                   \
    do {                                                                        \
        CUresult r_ = (x);                                                      \
        if (r_ != CUDA_SUCCESS) {                                               \
            const char *s_ = "?";                                               \
            cuGetErrorString(r_, &s_);                                          \
            fprintf(stderr, "%s:%d %s -> %d (%s)\n", __FILE__, __LINE__, #x,     \
                    (int)r_, s_);                                               \
            exit(1);                                                            \
        }                                                                       \
    } while (0)

#define GiB (1024ull * 1024 * 1024)
#define MiB (1024ull * 1024)

static double now_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1e6 + t.tv_nsec / 1e3;
}
static int cmp_d(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}
static double median(double *v, int n) {
    qsort(v, n, sizeof *v, cmp_d);
    return n % 2 ? v[n / 2] : 0.5 * (v[n / 2 - 1] + v[n / 2]);
}
static double pct(double *v, int n, double p) { // v must already be sorted
    int i = (int)(p * (n - 1) + 0.5);
    return v[i];
}

static CUdevice dev;
static CUcontext ctx;
static CUmodule mod;
static CUfunction f_nop, f_read;
static const char *ptx_path;
static int quick;

static void open_ctx(unsigned flags) {
    CK(cuDevicePrimaryCtxSetFlags(dev, flags));
    CK(cuDevicePrimaryCtxRetain(&ctx, dev));
    CK(cuCtxSetCurrent(ctx));
    CK(cuModuleLoad(&mod, ptx_path));
    CK(cuModuleGetFunction(&f_nop, mod, "nop_kernel"));
    CK(cuModuleGetFunction(&f_read, mod, "stream_read"));
}
static void close_ctx(void) {
    CK(cuModuleUnload(mod));
    CK(cuDevicePrimaryCtxRelease(dev));
    CK(cuDevicePrimaryCtxReset(dev));
}

static void launch_nop(CUstream s) { CK(cuLaunchKernel(f_nop, 1, 1, 1, 32, 1, 1, 0, s, NULL, NULL)); }

// Launch one empty kernel and wait for it, n times. Returns median/p99 in us.
static void roundtrip(CUstream s, int n, double *med, double *p99) {
    double *v = malloc(n * sizeof *v);
    for (int i = 0; i < 50; i++) { launch_nop(s); CK(cuStreamSynchronize(s)); }
    for (int i = 0; i < n; i++) {
        double t = now_us();
        launch_nop(s);
        CK(cuStreamSynchronize(s));
        v[i] = now_us() - t;
    }
    *med = median(v, n);
    *p99 = pct(v, n, 0.99);
    free(v);
}

int main(int argc, char **argv) {
    if (argc < 2) { fprintf(stderr, "usage: %s kernels.ptx [--quick]\n", argv[0]); return 2; }
    ptx_path = argv[1];
    quick = argc > 2 && !strcmp(argv[2], "--quick");
    const int RT = quick ? 500 : 5000;

    double t0 = now_us();
    CK(cuInit(0));
    CK(cuDeviceGet(&dev, 0));
    double t_init = now_us() - t0;
    t0 = now_us();
    open_ctx(CU_CTX_SCHED_AUTO);
    double t_ctx = now_us() - t0;

    char name[128];
    int drv = 0, sms = 0, ccmaj = 0, ccmin = 0;
    CK(cuDeviceGetName(name, sizeof name, dev));
    CK(cuDriverGetVersion(&drv));
    CK(cuDeviceGetAttribute(&sms, CU_DEVICE_ATTRIBUTE_MULTIPROCESSOR_COUNT, dev));
    CK(cuDeviceGetAttribute(&ccmaj, CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR, dev));
    CK(cuDeviceGetAttribute(&ccmin, CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR, dev));
    size_t vfree = 0, vtotal = 0;
    CK(cuMemGetInfo(&vfree, &vtotal));
    close_ctx();

    printf("{\n  \"device\": \"%s\", \"cc\": \"%d.%d\", \"sms\": %d, \"cuda_driver_api\": %d,\n"
           "  \"vram_total_gib\": %.2f, \"vram_free_gib_at_start\": %.2f,\n"
           "  \"cuinit_ms\": %.3f, \"primary_ctx_and_ptx_jit_ms\": %.3f,\n",
           name, ccmaj, ccmin, sms, drv, vtotal / (double)GiB, vfree / (double)GiB, t_init / 1e3,
           t_ctx / 1e3);

    // --- Launch + sync round trip under each scheduling mode -------------------
    static const struct { unsigned f; const char *n; } modes[] = {
        {CU_CTX_SCHED_SPIN, "spin"}, {CU_CTX_SCHED_YIELD, "yield"},
        {CU_CTX_SCHED_BLOCKING_SYNC, "blocking_sync"}};
    for (unsigned m = 0; m < 3; m++) {
        open_ctx(modes[m].f);
        CUstream s;
        CK(cuStreamCreate(&s, CU_STREAM_NON_BLOCKING));
        double med, p99;
        roundtrip(s, RT, &med, &p99);
        printf("  \"launch_sync_roundtrip_us_%s\": {\"median\": %.2f, \"p99\": %.2f},\n", modes[m].n, med, p99);
        CK(cuStreamDestroy(s));
        close_ctx();
    }

    open_ctx(CU_CTX_SCHED_AUTO);
    CUstream s;
    CK(cuStreamCreate(&s, CU_STREAM_NON_BLOCKING));

    // --- Eager launch throughput (CPU submit cost per launch) ------------------
    {
        int n = quick ? 2000 : 20000;
        for (int i = 0; i < 100; i++) launch_nop(s);
        CK(cuStreamSynchronize(s));
        double t = now_us();
        for (int i = 0; i < n; i++) launch_nop(s);
        double submit = now_us() - t;
        CK(cuStreamSynchronize(s));
        double total = now_us() - t;
        printf("  \"eager_launch_submit_us_per_kernel\": %.3f, \"eager_launch_drain_us_per_kernel\": %.3f,\n",
               submit / n, total / n);
    }

    // --- CUDA graph replay of a 64-kernel "decode step" ------------------------
    {
        const int K = 64, n = quick ? 200 : 2000;
        CUgraph g;
        CUgraphExec ge;
        CK(cuStreamBeginCapture(s, CU_STREAM_CAPTURE_MODE_GLOBAL));
        for (int i = 0; i < K; i++) launch_nop(s);
        CK(cuStreamEndCapture(s, &g));
        double t = now_us();
        CK(cuGraphInstantiate(&ge, g, 0));
        double t_inst = now_us() - t;
        double *v = malloc(n * sizeof *v);
        for (int i = 0; i < 20; i++) { CK(cuGraphLaunch(ge, s)); CK(cuStreamSynchronize(s)); }
        for (int i = 0; i < n; i++) {
            t = now_us();
            CK(cuGraphLaunch(ge, s));
            CK(cuStreamSynchronize(s));
            v[i] = now_us() - t;
        }
        double med = median(v, n);
        printf("  \"graph64_instantiate_us\": %.1f, \"graph64_replay_sync_us\": {\"median\": %.2f, \"p99\": %.2f},\n",
               t_inst, med, pct(v, n, 0.99));
        free(v);
        CK(cuGraphExecDestroy(ge));
        CK(cuGraphDestroy(g));
    }

    // --- Event record + synchronize (token-boundary timing/streaming) ----------
    {
        int n = quick ? 500 : 5000;
        CUevent e;
        CK(cuEventCreate(&e, CU_EVENT_DISABLE_TIMING));
        double *v = malloc(n * sizeof *v);
        for (int i = 0; i < n; i++) {
            double t = now_us();
            launch_nop(s);
            CK(cuEventRecord(e, s));
            CK(cuEventSynchronize(e));
            v[i] = now_us() - t;
        }
        printf("  \"launch_event_sync_us_median\": %.2f,\n", median(v, n));
        free(v);
        CK(cuEventDestroy(e));
    }

    // --- Device allocations (weights, activations) -----------------------------
    {
        const int n = 10;
        double va[10], vf[10];
        for (int i = 0; i < n; i++) {
            CUdeviceptr p;
            double t = now_us();
            CK(cuMemAlloc(&p, 1 * GiB));
            va[i] = now_us() - t;
            t = now_us();
            CK(cuMemFree(p));
            vf[i] = now_us() - t;
        }
        CUdeviceptr p;
        double t = now_us();
        CK(cuMemAlloc(&p, 4 * GiB));
        double big = now_us() - t;
        CK(cuMemFree(p));
        printf("  \"memalloc_1gib_us_median\": %.1f, \"memfree_1gib_us_median\": %.1f, \"memalloc_4gib_us\": %.1f,\n",
               median(va, n), median(vf, n), big);
    }

    // --- Host<->device transfers (model load, KV offload) ----------------------
    {
        const size_t SZ = 1 * GiB;
        CUdeviceptr d;
        CK(cuMemAlloc(&d, SZ));
        void *h;
        double t = now_us();
        CK(cuMemAllocHost(&h, SZ));
        double t_pin = now_us() - t;
        memset(h, 0x5a, SZ);
        CUevent a, b;
        CK(cuEventCreate(&a, 0));
        CK(cuEventCreate(&b, 0));
        double h2d[5], d2h[5];
        for (int i = 0; i < 5; i++) {
            float ms;
            CK(cuEventRecord(a, s)); CK(cuMemcpyHtoDAsync(d, h, SZ, s)); CK(cuEventRecord(b, s));
            CK(cuEventSynchronize(b)); CK(cuEventElapsedTime(&ms, a, b)); h2d[i] = SZ / (ms * 1e6);
            CK(cuEventRecord(a, s)); CK(cuMemcpyDtoHAsync(h, d, SZ, s)); CK(cuEventRecord(b, s));
            CK(cuEventSynchronize(b)); CK(cuEventElapsedTime(&ms, a, b)); d2h[i] = SZ / (ms * 1e6);
        }
        CK(cuMemFreeHost(h));

        void *pg = aligned_alloc(4096, SZ);
        memset(pg, 0x33, SZ);
        double pgv[3];
        for (int i = 0; i < 3; i++) {
            t = now_us();
            CK(cuMemcpyHtoD(d, pg, SZ));
            pgv[i] = SZ / ((now_us() - t) * 1e3);
        }
        t = now_us();
        CK(cuMemHostRegister(pg, SZ, 0));
        double t_reg = now_us() - t;
        double regv[3];
        for (int i = 0; i < 3; i++) {
            float ms;
            CK(cuEventRecord(a, s)); CK(cuMemcpyHtoDAsync(d, pg, SZ, s)); CK(cuEventRecord(b, s));
            CK(cuEventSynchronize(b)); CK(cuEventElapsedTime(&ms, a, b)); regv[i] = SZ / (ms * 1e6);
        }
        t = now_us();
        CK(cuMemHostUnregister(pg));
        double t_unreg = now_us() - t;
        free(pg);
        printf("  \"pinned_alloc_1gib_ms\": %.2f, \"h2d_pinned_gbps\": %.2f, \"d2h_pinned_gbps\": %.2f,\n"
               "  \"h2d_pageable_gbps\": %.2f, \"host_register_1gib_ms\": %.2f, \"host_unregister_1gib_ms\": %.2f,"
               " \"h2d_registered_gbps\": %.2f,\n",
               t_pin / 1e3, median(h2d, 5), median(d2h, 5), median(pgv, 3), t_reg / 1e3, t_unreg / 1e3,
               median(regv, 3));
        CK(cuEventDestroy(a));
        CK(cuEventDestroy(b));
        CK(cuMemFree(d));
    }

    // --- VMM growth in 2 MiB chunks (paged KV cache, PyTorch expandable segs) ---
    {
        CUmemAllocationProp prop;
        memset(&prop, 0, sizeof prop);
        prop.type = CU_MEM_ALLOCATION_TYPE_PINNED;
        prop.location.type = CU_MEM_LOCATION_TYPE_DEVICE;
        prop.location.id = dev;
        size_t gran = 0;
        CK(cuMemGetAllocationGranularity(&gran, &prop, CU_MEM_ALLOC_GRANULARITY_MINIMUM));
        const int N = 512;
        const size_t chunk = gran > 2 * MiB ? gran : 2 * MiB;
        CUdeviceptr va;
        CK(cuMemAddressReserve(&va, chunk * N, 0, 0, 0));
        CUmemGenericAllocationHandle *hs = calloc(N, sizeof *hs);
        CUmemAccessDesc acc;
        memset(&acc, 0, sizeof acc);
        acc.location = prop.location;
        acc.flags = CU_MEM_ACCESS_FLAGS_PROT_READWRITE;
        double t = now_us();
        for (int i = 0; i < N; i++) {
            CK(cuMemCreate(&hs[i], chunk, &prop, 0));
            CK(cuMemMap(va + i * chunk, chunk, 0, hs[i], 0));
            CK(cuMemSetAccess(va + i * chunk, chunk, &acc, 1));
        }
        double t_map = now_us() - t;
        CK(cuMemsetD8Async(va, 0, chunk * N, s));
        CK(cuStreamSynchronize(s));
        t = now_us();
        for (int i = 0; i < N; i++) {
            CK(cuMemUnmap(va + i * chunk, chunk));
            CK(cuMemRelease(hs[i]));
        }
        double t_unmap = now_us() - t;
        CK(cuMemAddressFree(va, chunk * N));
        free(hs);
        printf("  \"vmm_granularity_kib\": %zu, \"vmm_create_map_access_us_per_2mib\": %.2f,"
               " \"vmm_unmap_release_us_per_2mib\": %.2f,\n",
               gran / 1024, t_map / N, t_unmap / N);
    }

    // --- VRAM bandwidth: D2D copy and a decode-like single streaming read ------
    {
        const size_t SZ = 4 * GiB;
        CUdeviceptr src, dst, out;
        CK(cuMemAlloc(&src, SZ));
        CK(cuMemAlloc(&dst, SZ / 2));
        CK(cuMemsetD32Async(src, 0x01020304, SZ / 4, s));
        int threads = 256, blocks = sms * 8;
        CK(cuMemAlloc(&out, (size_t)threads * blocks * 4));
        CUevent a, b;
        CK(cuEventCreate(&a, 0));
        CK(cuEventCreate(&b, 0));
        double d2d[5], rd[10];
        for (int i = 0; i < 5; i++) {
            float ms;
            CK(cuEventRecord(a, s)); CK(cuMemcpyDtoDAsync(dst, src, SZ / 2, s)); CK(cuEventRecord(b, s));
            CK(cuEventSynchronize(b)); CK(cuEventElapsedTime(&ms, a, b));
            d2d[i] = 2.0 * (SZ / 2) / (ms * 1e6); // read + write bytes
        }
        size_t nvec = SZ / 16;
        void *args[] = {&src, &nvec, &out};
        CK(cuLaunchKernel(f_read, blocks, 1, 1, threads, 1, 1, 0, s, args, NULL));
        for (int i = 0; i < 10; i++) {
            float ms;
            CK(cuEventRecord(a, s));
            CK(cuLaunchKernel(f_read, blocks, 1, 1, threads, 1, 1, 0, s, args, NULL));
            CK(cuEventRecord(b, s));
            CK(cuEventSynchronize(b)); CK(cuEventElapsedTime(&ms, a, b));
            rd[i] = SZ / (ms * 1e6);
        }
        printf("  \"vram_d2d_copy_gbps\": %.1f, \"vram_stream_read_4gib_gbps\": %.1f,\n", median(d2d, 5),
               median(rd, 10));
        CK(cuEventDestroy(a));
        CK(cuEventDestroy(b));
        CK(cuMemFree(src));
        CK(cuMemFree(dst));
        CK(cuMemFree(out));
    }

    CK(cuStreamDestroy(s));
    close_ctx();
    printf("  \"quick\": %s, \"passed\": true\n}\n", quick ? "true" : "false");
    return 0;
}
