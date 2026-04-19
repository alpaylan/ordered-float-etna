# ordered-float — ETNA Tasks

Total tasks: 16

ETNA tasks are **mutation/property/witness triplets**. Each row below is one runnable task: the command executes the framework-specific adapter against the buggy variant branch and should report a counterexample.

Run against a variant by first checking out its branch (`git checkout etna/<variant>`) or applying its patch on a clean tree (`git apply patches/<variant>.patch`).

## Task Index

| Task | Variant | Framework | Property | Witness(es) | Command |
|------|---------|-----------|----------|-------------|---------|
| 001 | `hash_signed_zero_3aa8aa5_1` | proptest | `property_hash_matches_eq` | `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero` | `cargo run --release --bin etna -- proptest HashMatchesEq` |
| 002 | `hash_signed_zero_3aa8aa5_1` | quickcheck | `property_hash_matches_eq` | `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero` | `cargo run --release --bin etna -- quickcheck HashMatchesEq` |
| 003 | `hash_signed_zero_3aa8aa5_1` | crabcheck | `property_hash_matches_eq` | `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero` | `cargo run --release --bin etna -- crabcheck HashMatchesEq` |
| 004 | `hash_signed_zero_3aa8aa5_1` | hegel | `property_hash_matches_eq` | `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero` | `cargo run --release --bin etna -- hegel HashMatchesEq` |
| 005 | `notnan_binop_skip_nan_check_8d56a3c_1` | proptest | `property_notnan_binop_no_nan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero` | `cargo run --release --bin etna -- proptest NotNanBinopNoNan` |
| 006 | `notnan_binop_skip_nan_check_8d56a3c_1` | quickcheck | `property_notnan_binop_no_nan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero` | `cargo run --release --bin etna -- quickcheck NotNanBinopNoNan` |
| 007 | `notnan_binop_skip_nan_check_8d56a3c_1` | crabcheck | `property_notnan_binop_no_nan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero` | `cargo run --release --bin etna -- crabcheck NotNanBinopNoNan` |
| 008 | `notnan_binop_skip_nan_check_8d56a3c_1` | hegel | `property_notnan_binop_no_nan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero` | `cargo run --release --bin etna -- hegel NotNanBinopNoNan` |
| 009 | `partial_cmp_delegates_to_inner_184a381_1` | proptest | `property_partial_cmp_matches_cmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan` | `cargo run --release --bin etna -- proptest PartialCmpMatchesCmp` |
| 010 | `partial_cmp_delegates_to_inner_184a381_1` | quickcheck | `property_partial_cmp_matches_cmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan` | `cargo run --release --bin etna -- quickcheck PartialCmpMatchesCmp` |
| 011 | `partial_cmp_delegates_to_inner_184a381_1` | crabcheck | `property_partial_cmp_matches_cmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan` | `cargo run --release --bin etna -- crabcheck PartialCmpMatchesCmp` |
| 012 | `partial_cmp_delegates_to_inner_184a381_1` | hegel | `property_partial_cmp_matches_cmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan` | `cargo run --release --bin etna -- hegel PartialCmpMatchesCmp` |
| 013 | `notnan_assign_not_panic_safe_c55cda3_1` | proptest | `property_assign_panic_safe` | `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero` | `cargo run --release --bin etna -- proptest AssignPanicSafe` |
| 014 | `notnan_assign_not_panic_safe_c55cda3_1` | quickcheck | `property_assign_panic_safe` | `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero` | `cargo run --release --bin etna -- quickcheck AssignPanicSafe` |
| 015 | `notnan_assign_not_panic_safe_c55cda3_1` | crabcheck | `property_assign_panic_safe` | `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero` | `cargo run --release --bin etna -- crabcheck AssignPanicSafe` |
| 016 | `notnan_assign_not_panic_safe_c55cda3_1` | hegel | `property_assign_panic_safe` | `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero` | `cargo run --release --bin etna -- hegel AssignPanicSafe` |

## Witness catalog

Each witness is a deterministic concrete test in `tests/etna_witnesses.rs`. Base build: passes. Variant-active build: fails.

- `witness_hash_matches_eq_case_signed_zero` — `property_hash_matches_eq(0.0, -0.0)` → `Pass`. Under `hash_signed_zero_3aa8aa5_1` the two hashes diverge while `==` still holds, so the property returns `Fail`.
- `witness_hash_matches_eq_notnan_case_signed_zero` — `property_hash_matches_eq_notnan(0.0, -0.0)` → `Pass`. Same signed-zero bug observed through the `NotNan<f64>` wrapper.
- `witness_notnan_binop_no_nan_case_add_inf_minus_inf` — `property_notnan_binop_no_nan(Add, INFINITY, NEG_INFINITY)` → `Pass` (panic expected). Under `notnan_binop_skip_nan_check_8d56a3c_1` the op silently yields `NotNan(NaN)`.
- `witness_notnan_binop_no_nan_case_mul_zero_inf` — `property_notnan_binop_no_nan(Mul, 0.0, INFINITY)` → `Pass` (panic expected). Same bug via `Mul`.
- `witness_notnan_binop_no_nan_case_div_zero_zero` — `property_notnan_binop_no_nan(Div, 0.0, 0.0)` → `Pass` (panic expected). Same bug via `Div`.
- `witness_partial_cmp_matches_cmp_case_nan_vs_zero` — `property_partial_cmp_matches_cmp(NAN, 0.0)` → `Pass`. Under `partial_cmp_delegates_to_inner_184a381_1` `partial_cmp` returns `None` while `cmp` returns `Greater`.
- `witness_partial_cmp_matches_cmp_case_nan_vs_nan` — `property_partial_cmp_matches_cmp(NAN, NAN)` → `Pass`. Same bug, `partial_cmp` returns `None` while `cmp` returns `Equal`.
- `witness_assign_panic_safe_case_add_inf_minus_inf` — `property_assign_panic_safe(Add, INFINITY, NEG_INFINITY)` → `Pass`. Under `notnan_assign_not_panic_safe_c55cda3_1` a `catch_unwind` caller observes `NotNan` still holding `NaN` after the assert.
- `witness_assign_panic_safe_case_mul_zero_inf` — `property_assign_panic_safe(Mul, 0.0, INFINITY)` → `Pass`. Same bug via `MulAssign`.
- `witness_assign_panic_safe_case_div_zero_zero` — `property_assign_panic_safe(Div, 0.0, 0.0)` → `Pass`. Same bug via `DivAssign`.
