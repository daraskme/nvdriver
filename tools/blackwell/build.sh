#!/bin/sh
# Builds the Blackwell LLM driver benchmark into target/blackwell/.
# Needs a C compiler, cuda.h and libcuda; nvcc only to regenerate the PTX.
#   CUDA_HOME  toolkit with include/cuda.h and bin/nvcc (default /usr/local/cuda)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
out="$root/target/blackwell"
CUDA_HOME=${CUDA_HOME:-/usr/local/cuda}
mkdir -p "$out"
"$CUDA_HOME/bin/nvcc" -ptx -arch=compute_90 -O3 -o "$out/llm_kernels.ptx" "$here/llm_kernels.cu"
${CC:-cc} -O2 -Wall -Wextra -I"$CUDA_HOME/include" -o "$out/llm_driver_bench" \
    "$here/llm_driver_bench.c" -lcuda
${CC:-cc} -O2 -Wall -Wextra -I"$CUDA_HOME/include" -o "$out/h2d_sweep" "$here/h2d_sweep.c" -lcuda
echo "$out/llm_driver_bench $out/llm_kernels.ptx $out/h2d_sweep"
