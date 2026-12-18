# pinch

A from-scratch LLM in Rust, built by hand to learn Rust and AI. Named after a crab's pinch (Ferris 🦀).

## Plan files (read these first)
- `docs/plan/ROADMAP.md`: end goal, stages, design rules, hardware path
- `docs/plan/PROGRESS.md`: current stage, next step, dated log
- `docs/plan/DECISIONS.md`: decisions and the reasoning behind them
- `docs/plan/stages/NN-*.md`: detailed checklist for each stage (created when a stage starts)

**Keep them current:** after meaningful progress, a finished milestone, or a new decision, update PROGRESS.md (and DECISIONS.md / the stage file as needed) in the same session.

## How we work
- **The user writes the code by hand.** Claude teaches: concepts, line-by-line syntax explanations, hints from vague to specific, and code review on request. Don't write the implementation (the "green" step) unless asked. Test and boilerplate walkthroughs are fine when asked.
- **Red → green → refactor** test-driven development for everything.
- The user is new to Rust: explain syntax and why it works that way.
- Editing is done in Vim. Give Vim keystrokes where useful (`:e`, `:w`, `:!cargo test`).
- Use absolute paths in instructions. Make it clear which lines are **shell commands** and which are **file contents**; mixing them up has caused pasting mistakes before.
- Every change has to build with both `cargo` and `bazel`.

## Layout
- `Cargo.toml`: workspace root (`crates/*`, shared version and edition 2024)
- `crates/pinch_core/`: library with all the math and model code
- `crates/pinch/`: binary, a thin CLI over `pinch_core`
- `MODULE.bazel`: Bazel 9.3.3 (`.bazelversion`) with `rules_rust` 0.75.0 (bzlmod)
- `BUILD.bazel` (root): `alias //:pinch → //crates/pinch`
- `docs/plan/`: plan files (above)

## Commands
```sh
cargo run | cargo test
bazel run //:pinch | bazel test //... | bazel query //...
```
