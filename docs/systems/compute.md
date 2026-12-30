---
title: Compute System
tier: Systems
audience: [evaluator, integrator, contributor]
sources:
  - src/deps/compute/ComputeDispatch.h
  - src/deps/compute/ComputeDispatch.cpp
  - src/deps/compute/EmbeddedKernels.h
  - src/deps/compute/EmbeddedKernels.cpp
verified: 0104cd5
nav:
  prev: systems/spirv.md
  next: systems/xr.md
---

# Compute System

`COMPUTE_DISPATCH` runs calculations on the GPU, separately from drawing. This page covers what it does and its status.

> **Status: built and tested, but not used.** The engine doesn't create one. Only the test suite runs it.

---

## Why it exists

Some of the engine's work is the same small sum repeated for thousands of objects, such as finding which are near the user. GPUs are good at that, but not every machine has one that can be used, so there must also be a way to get the answer without it.

---

## How it works

```mermaid
flowchart TD
  A["Dispatch (name, groups, buffers, push constants)"] --> B{"GPU available, and<br/>a kernel by that name?"}
  B -->|yes| C["Run on the GPU"]
  C -->|worked| D["true"]
  C -->|failed| E{"CPU version<br/>registered?"}
  B -->|no| E
  E -->|yes| F["Run on the CPU"] --> D
  E -->|no| G["false"]
```

The GPU side uses **Vox**, which tries Vulkan, then DirectX 12, then Metal. Kernels are written in GLSL, compiled to [SPIR-V](spirv.md) when the engine is built, and stored inside the program.

`Dispatch` copies the caller's buffers to the GPU, runs the kernel, waits, and copies the results back. `RegisterCpuKernel` supplies the CPU version of a kernel, and `SupportsNativeCompute ()` says whether a GPU was found.

One kernel comes with a CPU version: `TEST_PROXIMITY`, which measures the distance from one point to many.

---

## Threading

`Dispatch` blocks until the work is done. There is no locking, so use each object from one thread at a time.

---

## Current limitations

- **Not connected to the engine**, as noted above.
- **The constructor's `ANARIDevice` parameter is unused.**
- **Kernels aren't validated when they run.** The built-in ones are checked at build time.
- **The classes are in namespace `DEP`**, not `SNEEZE::DEP` like the other wrappers.

---

## See also

- [SPIR-V](spirv.md): checking shader code.
- [Viewport](viewport.md): the GPU's other job.

---

[Systems index](index.md) · Prev: [SPIR-V](spirv.md) · Next: [XR](xr.md)
