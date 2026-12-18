# Roadmap

## End goal
Build an LLM from scratch in Rust that you can understand and modify, train it on open Hugging Face corpora, and run it locally on a Raspberry Pi as a Home Assistant voice assistant through Ollama.

Learning goals along the way: Rust, how AI works, Vim, Bazel, test-driven development, and later CUDA.

## Stages
Status: ⬜ not started · 🟨 in progress · ✅ done

| # | Build | AI concept | Rust / engineering concept | Status |
|---|---|---|---|---|
| 0 | first tests (red → green) | n/a | functions, `#[test]`, `assert_eq!`, return values | ✅ |
| 1 | Linear regression (incl. `mean`, MSE) | loss functions, gradient descent | `Option`, slices, iterators, loops, structs, `rust_test` | 🟨 |
| 2 | `Tensor` type + **`Backend` trait** (`CpuBackend`) | linear algebra | `impl`, traits, operator overloading | ⬜ |
| 3 | **Autograd** (automatic differentiation) | backpropagation, computation graphs | ownership/borrowing, `Rc`/`RefCell` or indices into an arena | ⬜ |
| 4 | Multi-layer network → XOR → MNIST | layers, activations, training on real data | file I/O, first external crate (`crate_universe`) | ⬜ |
| 5 | Character-level model + char tokenizer | text generation, sampling | `HashMap`, `String`/`char` | ⬜ |
| 6 | **BPE tokenizer** | why tokenization matters, vocabulary size trade-offs | UTF-8 bytes vs. characters, iterators, serialization | ⬜ |
| 7 | **Llama-style transformer** (RMSNorm, RoPE, SwiGLU, attention) | the architecture behind modern LLMs | model hyperparameters from config files | ⬜ |
| 8 | Train on a HF dataset (TinyStories first) | data pipelines, training at scale | sharded, memory-mapped data loading; resumable checkpoints | ⬜ |
| 9 | Speed: `rayon`, SIMD, quantization, **CUDA backend** | performance, mixed precision | hand-written CUDA C kernels via `cudarc`, behind a Cargo feature flag | ⬜ |
| 10 | GGUF export → Ollama on the Pi → Home Assistant | inference vs. training | file formats, deployment | ⬜ |
| 11 | Scale out: bigger configs, big corpus, cuBLAS/cuDNN | scaling laws | profiling, swapping in vendor libraries one op at a time | ⬜ |

Optional later: fine-tune on Home Assistant command data; compare against an off-the-shelf small model on the Pi.

## Design rules for scaling (apply from the start)
1. **Model size is configuration, not code.** Layers, dimensions, heads, context length and vocabulary size live in `configs/*.toml`.
2. **Stream data from disk.** Tokenize once into binary shards and memory-map them. The same code path works for 10 MB or 10 TB.
3. **Checkpoints are resumable and portable**: weights, optimizer state and data position. Train on the GPU machine, inspect on the Mac, export for the Pi.
4. **All math goes through the `Backend` trait.** `CpuBackend` is the reference implementation, and every `CudaBackend` op gets a CPU-parity test.
5. **Nothing is tied to a machine.** Paths and the backend choice come from config or CLI flags. CUDA sits behind `--features cuda`, so Mac builds never need it.

## Hardware path
```
Mac (CPU)                    NVIDIA GPU machine                 Raspberry Pi
code + tests + tiny runs ─git─▶ pinch train --backend cuda ─.gguf─▶ Ollama ◀─ Home Assistant ◀─ Voice PE
```

## Glossary
- **Architecture**: the network design (code). **Weights**: the learned numbers (file). Together they make "the model."
- **Training**: adjusting the weights (heavy work). **Inference**: running the weights on new input (light work).
- **Ollama**: an inference engine and HTTP server (built on llama.cpp) that loads GGUF weights. Home Assistant talks to it.
- **GGUF**: the weights file format Ollama and llama.cpp use.
