# Progress

## Now
**Stage 1: Linear regression.** See `stages/01-linear-regression.md`.
**Next step:** test-drive `gradients(w, b, xs, ys) -> (f64, f64)`. First test: x=1, y=3, w=0, b=0 → `(-6.0, -6.0)`.

## Done so far
- ✅ Toolchain: rustup/Cargo, Bazelisk (`~/.local/bin/bazel`), ripgrep (`cargo install`), fzf
- ✅ Vim set up (`~/.vimrc`): `Space f` find files, `Space b` buffers, `Space e` file tree, `Space g` git (fugitive), `Space h` clear search highlights, `:make` runs Cargo, rustfmt + background clippy on save
- ✅ Project created, with Bazel 9.3.3 and `rules_rust` 0.75.0 working
- ✅ Stage 0: learned red → green with a practice `hey_steve` test in `pinch_core`; `mean` moved into stage 1, where MSE needs it
- ✅ On GitHub: `sweldon/pinch` (private)
- ✅ Restructured into a Cargo workspace (`pinch_core` lib + `pinch` bin) with a BUILD file per crate; `cargo run` and `bazel run //:pinch` both print `Hello, Rust!`

## Log
- **2026-12-06**: Installed tools, set up Vim, created `pinch`, added Bazel. Commit `66192ef`: Cargo workspace.
- **2026-12-06**: Commit `e96138c`: Bazel BUILD files for the workspace crates. Lesson learned: targets are private by default, so the root alias needed `visibility` on the binary.
- **2026-12-17**: Settled the full roadmap (LLM → Ollama → Home Assistant), the scaling design rules, and the CUDA plan. Created these plan files.
- **2026-12-17**: Pushed to GitHub as a **private** repo: `git@github.com:sweldon/pinch.git`. SSH uses a dedicated personal key (`~/.ssh/id_ed25519_github_personal`), set in `~/.ssh/config` outside the WSSH-managed block with `IdentitiesOnly yes`, so work keys are never offered.
- **2026-12-17**: Stage 0 done (first red → green cycle: `hey_steve`). Fixed rustfmt-on-save (Vim 9.1's bundled plugin passes the removed `--write-mode` flag; now a custom BufWritePre hook reads the edition from Cargo.toml). Started stage 1.
- **2026-12-22**: Stage 1 progress: `predict`, `mean`, and `mse` (with a `panic!` length guard and a `#[should_panic]` test) done, 6 tests passing. Learned `Option` vs. panic (Option for expected absence, panic for bugs), iterators (`zip`/`map`/`collect`), approximate float comparison, and `///`/`//!` doc comments. Commits `5a131e4`, `f2e4d48`, `994ece9`.
