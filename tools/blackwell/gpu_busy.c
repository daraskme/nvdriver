// Keeps the GPU busy with VRAM-streaming kernels for N seconds (to raise its performance
// state) so link_watch can compare PCIe link speed / H2D bandwidth under compute load.
// Usage: gpu_busy <kernels.ptx> <secs>     Uses 1 GiB VRAM.
#include <cuda.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

#define CK(x) do { CUresult r_ = (x); if (r_ != CUDA_SUCCESS) { \
    fprintf(stderr, "%s:%d %s -> %d\n", __FILE__, __LINE__, #x, (int)r_); exit(1); } } while (0)

static double now_s(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec + t.tv_nsec / 1e9;
}

int main(int argc, char **argv) {
    if (argc < 3) { fprintf(stderr, "usage: %s kernels.ptx secs\n", argv[0]); return 2; }
    double secs = atof(argv[2]);
    CUdevice dev; CUcontext ctx; CUmodule mod; CUfunction f; CUstream s;
    CK(cuInit(0)); CK(cuDeviceGet(&dev, 0));
    CK(cuDevicePrimaryCtxRetain(&ctx, dev)); CK(cuCtxSetCurrent(ctx));
    CK(cuModuleLoad(&mod, argv[1])); CK(cuModuleGetFunction(&f, mod, "stream_read"));
    CK(cuStreamCreate(&s, CU_STREAM_NON_BLOCKING));
    int sms; CK(cuDeviceGetAttribute(&sms, CU_DEVICE_ATTRIBUTE_MULTIPROCESSOR_COUNT, dev));
    size_t sz = 1ull << 30, nvec = sz / 16;
    int threads = 256, blocks = sms * 8;
    CUdeviceptr src, out;
    CK(cuMemAlloc(&src, sz)); CK(cuMemAlloc(&out, (size_t)threads * blocks * 4));
    CK(cuMemsetD32(src, 1, sz / 4));
    void *args[] = {&src, &nvec, &out};
    double t0 = now_s(); long n = 0;
    while (now_s() - t0 < secs) {
        for (int i = 0; i < 16; i++) CK(cuLaunchKernel(f, blocks, 1, 1, threads, 1, 1, 0, s, args, NULL));
        CK(cuStreamSynchronize(s));
        n += 16;
    }
    printf("{\"busy_kernels\": %ld, \"secs\": %.1f}\n", n, now_s() - t0);
    CK(cuMemFree(src)); CK(cuMemFree(out)); CK(cuDevicePrimaryCtxRelease(dev));
    return 0;
}
