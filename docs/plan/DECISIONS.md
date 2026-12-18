# Decisions

Newest at the bottom. Each entry records the decision and why it was made.

### 2026-12-06: Name: `pinch`
A crab's pinch, a nod to Ferris, Rust's crab mascot. Short and punchy.

### 2026-12-06: Write everything by hand, in Vim
The point of the project is to get back into writing code by hand. Claude teaches and reviews but doesn't write the implementations.

### 2026-12-06: Build with both Cargo and Bazel
Bazel is overkill for a single developer, but learning it is a goal in itself. Cargo stays the source of truth, so rust-analyzer and Rust tutorials keep working, and Bazel mirrors it. Bazel 9.3.3 and `rules_rust` 0.75.0 using bzlmod. Later, external crates come into Bazel through `crate_universe` reading `Cargo.toml` and `Cargo.lock`.

### 2026-12-06: Cargo workspace with one crate per directory
`crates/pinch_core` (library) and `crates/pinch` (binary). A Bazel target covers a whole crate, so Bazel packages map to crates. Logic lives in the library so it's easy to test and reuse, and the binary stays thin.

### 2026-12-06: Git identity is set per repo, not globally
It's a work laptop, so a personal identity must not leak into work repos. Set with `git config` (without `--global`) inside this repo.

### 2026-12-17: Goal: a from-scratch LLM → Ollama → Home Assistant
The goal is to build an LLM, modify it, train it on Hugging Face data, and run it on a Pi as a Home Assistant voice agent.

### 2026-12-17: Ollama is the runtime on the Pi, so the transformer is Llama-style
Ollama (llama.cpp) only loads architectures it knows. So stage 7 uses RMSNorm, RoPE and SwiGLU, and stage 10 writes a GGUF exporter. Experimental architecture variants run in `pinch`'s own inference code. Home Assistant and Ollama can be set up early with an off-the-shelf tiny model, then switched to `pinch` weights.

### 2026-12-17: Design for scale from day one
The user will move from Mac CPU to a single NVIDIA GPU machine, and later to bigger servers and corpora. See ROADMAP.md, "Design rules for scaling."

### 2026-12-17: NVIDIA → CUDA via `cudarc`, hand-written kernels first
Write about 10–15 small CUDA C kernels to learn how GPUs work. At scale, switch one op at a time behind the `Backend` trait: cuBLAS/cuBLASLt for matmul, cuDNN fused attention, and the project's own fused kernels for element-wise ops, norms and RoPE. The hand-written kernels stay as parity tests. **Open question:** GPU model and VRAM (check with `nvidia-smi` before stage 9).

### 2026-12-17: Test-driven development (red → green → refactor)
Every feature starts with a failing test.
