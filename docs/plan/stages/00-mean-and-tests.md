# Stage 0: `mean` + first tests

## Goal
Learn the red → green → refactor cycle in Rust and Bazel by test-driving `mean`, which linear regression in stage 1 needs.

## Spec
`pub fn mean(values: &[f64]) -> Option<f64>` in `crates/pinch_core/src/lib.rs`
- `mean(&[1.0, 2.0, 3.0, 4.0])` → `Some(2.5)`
- `mean(&[])` → `None` (design decision: an empty input has no mean, so return `None` instead of crashing or NaN)

## Checklist
- [ ] **Red 1:** write the `#[cfg(test)] mod tests` with the two tests → `cargo test` fails to compile (E0425)
- [ ] **Red 2:** add the stub with `todo!()` → it compiles, and both tests panic
- [ ] **Green:** implement it (the user writes this). Hints: return early when empty, use `.iter().sum::<f64>()`, and convert with `len() as f64`
- [ ] **Refactor:** tidy up the code, and the tests stay green
- [ ] **Bazel:** add `rust_test(name = "pinch_core_test", crate = ":pinch_core")` and add `"rust_test"` to the `load`; run `bazel test //...` twice and see **(cached)**
- [ ] Commit

## Concepts covered
`#[cfg(test)]`, `mod`, `use super::*`, `#[test]`, `assert_eq!`, slices `&[f64]`, `Option`/`Some`/`None`, `todo!()`, `pub`, `as` casts, Bazel `rust_test` and test caching

## Notes
