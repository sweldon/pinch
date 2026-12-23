# Stage 1: Linear regression

## Goal
Write the smallest real learning algorithm by hand: fit a line `y = w·x + b` to data with gradient descent. It uses the same loop every neural network uses (predict → loss → gradients → update), including the LLM later.

## Spec (all in `crates/pinch_core/src/lib.rs`, until the refactor step)
| # | Function | Behavior | Example test |
|---|---|---|---|
| 1 | `predict(w: f64, b: f64, x: f64) -> f64` | `w·x + b` | `predict(2.0, 1.0, 3.0) == 7.0` |
| 2a | `mean(values: &[f64]) -> Option<f64>` | the average; `None` if empty | `[1,2,3,4] → Some(2.5)`, `[] → None` |
| 2b | `mse(preds: &[f64], targets: &[f64]) -> f64` | the mean of `(pred − target)²` | `mse(&[1.0, 2.0], &[1.0, 4.0]) == 2.0` |
| 3 | `gradients(w, b, xs, ys) -> (f64, f64)` | `(dL/dw, dL/db)` for the MSE loss | check by hand on 1–2 points |
| 4 | `train(xs, ys, lr, steps) -> (f64, f64)` | start at `w = 0, b = 0` and repeatedly update: `w -= lr·dw`, `b -= lr·db` | points from `y = 2x + 1` → `w ≈ 2`, `b ≈ 1` |
| 5 | Refactor into `struct LinearModel { w, b }` with methods | same behavior, nicer API | the existing tests keep passing |

## The math (reference)
Loss over n points: `L = (1/n) · Σ (w·xᵢ + b − yᵢ)²`

Gradients (optional challenge: derive them yourself with the chain rule first):
- `dL/dw = (2/n) · Σ (predᵢ − yᵢ) · xᵢ`
- `dL/db = (2/n) · Σ (predᵢ − yᵢ)`

A gradient points uphill, so you step against it to reduce the loss. `lr`, the learning rate, sets the step size: too big and training diverges, too small and it's slow. Try `0.01` to start.

## Checklist
- [x] 1 `predict`: red → green (refactor: drop the needless `return`)
- [x] 2a `mean`: red → green (early `return None`, `iter().sum::<f64>() / len() as f64`)
- [x] 2b `mse`: red → green with `zip`/`map`/`powi`/`collect` + `mean().expect()`. Refactor: needless return, clear expect message, guard mismatched lengths (`zip` truncates silently)
- [ ] 3 `gradients`: red → green
- [ ] 4 `train`: red → green (the "it learned!" moment)
- [ ] Experiment: try a huge `lr` and watch the loss explode; try a tiny `lr` and watch it crawl
- [ ] 5 Refactor into `LinearModel`
- [ ] Bazel: add `rust_test` to `crates/pinch_core/BUILD.bazel`; `bazel test //...` passes and caches
- [ ] `cargo clippy` clean; remove the practice function `hey_steve`
- [ ] Commit + push

## Concepts covered
Multiple parameters, iterators (`iter`, `zip`, `map`, `sum`), approximate float comparison, tuples, `mut` and loops, structs and `impl`, methods with `&self` / `&mut self`

## Notes
