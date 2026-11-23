# The GPU backend (deferred on this line)

The GPU layer (wgpu kernels, the `gpu` feature of `eidos-daedalus` and
`eidos-benches`, `gpu.invert`, the GPU paths of `dense.map`, the GPU columns of
the backend conformance tests and the GPU lane of `scripts/ci-accel.sh`) is not
part of this line. It lives on `dev` at 66b14d66, where this page has its full
text, and is to be ported onto the Daedalus next backend crates
(`daedalus-wgpu`, `daedalus-wgpu-author`, `daedalus-dmabuf`).

Here every node runs on the CPU. A config that still asks for `backend: gpu`
parses, runs on the CPU and logs once that the build has no GPU
(`cpu_no_gpu_build`).
