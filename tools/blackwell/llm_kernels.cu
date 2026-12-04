// Kernels for llm_driver_bench.c. Compiled to PTX (compute_90) by build.sh and
// JIT-compiled by libcuda for the running GPU, so the same .ptx works on sm_120.
extern "C" __global__ void nop_kernel() {}

// Decode-step proxy: stream a weight buffer once (like a GEMV over all layers)
// and fold it so the loads cannot be eliminated.
extern "C" __global__ void stream_read(const uint4 *__restrict__ src, size_t n_vec,
                                       unsigned *__restrict__ out) {
    unsigned acc = 0;
    size_t stride = (size_t)gridDim.x * blockDim.x;
    for (size_t i = (size_t)blockIdx.x * blockDim.x + threadIdx.x; i < n_vec; i += stride) {
        uint4 v = src[i];
        acc ^= v.x ^ v.y ^ v.z ^ v.w;
    }
    out[(size_t)blockIdx.x * blockDim.x + threadIdx.x] = acc;
}
