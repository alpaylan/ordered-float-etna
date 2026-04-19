# ordered-float — Injected Bugs

Total mutations: 4

All variants are patch-based; apply the listed patch to a clean HEAD to reproduce the buggy build. Each `etna/<variant>` branch is a pre-applied snapshot.

## Bug Index

| # | Name | Variant | File | Injection | Fix Commit |
|---|------|---------|------|-----------|------------|
| 1 | Hash/Eq consistency for signed zero | `hash_signed_zero_3aa8aa5_1` | `patches/hash_signed_zero_3aa8aa5_1.patch` | patch | `3aa8aa506b3231712958093ee513b37206a474da` |
| 2 | NotNan binop NaN-guard | `notnan_binop_skip_nan_check_8d56a3c_1` | `patches/notnan_binop_skip_nan_check_8d56a3c_1.patch` | patch | `8d56a3c35bde346cdc91c2736ab0e36ffde85b7f` |
| 3 | OrderedFloat PartialOrd/Ord consistency | `partial_cmp_delegates_to_inner_184a381_1` | `patches/partial_cmp_delegates_to_inner_184a381_1.patch` | patch | `184a3816e2702a89b68ceca3cb58c16cfe4fd0c6` |
| 4 | NotNan assign-op panic safety | `notnan_assign_not_panic_safe_c55cda3_1` | `patches/notnan_assign_not_panic_safe_c55cda3_1.patch` | patch | `c55cda301c943270b7eb2b4765bedbcce56edb90` |

## Property Mapping

| Variant | Property | Witness(es) |
|---------|----------|-------------|
| `hash_signed_zero_3aa8aa5_1` | `property_hash_matches_eq`, `property_hash_matches_eq_notnan` | `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero` |
| `notnan_binop_skip_nan_check_8d56a3c_1` | `property_notnan_binop_no_nan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero` |
| `partial_cmp_delegates_to_inner_184a381_1` | `property_partial_cmp_matches_cmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan` |
| `notnan_assign_not_panic_safe_c55cda3_1` | `property_assign_panic_safe` | `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero` |

## Framework Coverage

| Property | etna | proptest | quickcheck | crabcheck | hegel |
|----------|:----:|:--------:|:----------:|:---------:|:-----:|
| `property_hash_matches_eq` | ✓ | ✓ | ✓ | ✓ | ✓ |
| `property_hash_matches_eq_notnan` | ✓ | ✓ | ✓ | ✓ | ✓ |
| `property_notnan_binop_no_nan` | ✓ | ✓ | ✓ | ✓ | ✓ |
| `property_partial_cmp_matches_cmp` | ✓ | ✓ | ✓ | ✓ | ✓ |
| `property_assign_panic_safe` | ✓ | ✓ | ✓ | ✓ | ✓ |

## Bug Details

### 1. Hash/Eq consistency for signed zero

- **Variant**: `hash_signed_zero_3aa8aa5_1`
- **Location**: `patches/hash_signed_zero_3aa8aa5_1.patch` (applies to `src/lib.rs`)
- **Property**: `property_hash_matches_eq`, `property_hash_matches_eq_notnan`
- **Witness(es)**: `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero`
- **Fix commit**: `3aa8aa506b3231712958093ee513b37206a474da` — `Hash zero consistently`
- **Invariant violated**: If `a == b` then `hash(a) == hash(b)`.
- **How the mutation triggers**: `SealedTrait::canonical_bits` on `f32`/`f64` drops the `(self + 0.0)` canonicalization and returns `self.to_bits()` directly, so `+0.0` and `-0.0` hash to different bit patterns while still comparing equal.

### 2. NotNan binop NaN-guard

- **Variant**: `notnan_binop_skip_nan_check_8d56a3c_1`
- **Location**: `patches/notnan_binop_skip_nan_check_8d56a3c_1.patch` (applies to `src/lib.rs`)
- **Property**: `property_notnan_binop_no_nan`
- **Witness(es)**: `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero`
- **Fix commit**: `8d56a3c35bde346cdc91c2736ab0e36ffde85b7f` — `Check result of NotNan addition for NaN`
- **Invariant violated**: Arithmetic on `NotNan<T>` either panics or yields a `NotNan` whose inner value is not NaN.
- **How the mutation triggers**: `impl_not_nan_binop!` constructs `NotNan(self.0.$method(other.0))` directly instead of routing through `NotNan::new(...).expect(...)`, so `INF + (-INF)`, `0.0 * INF`, and `0.0 / 0.0` silently produce `NotNan(NaN)`.

### 3. OrderedFloat PartialOrd/Ord consistency

- **Variant**: `partial_cmp_delegates_to_inner_184a381_1`
- **Location**: `patches/partial_cmp_delegates_to_inner_184a381_1.patch` (applies to `src/lib.rs`)
- **Property**: `property_partial_cmp_matches_cmp`
- **Witness(es)**: `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan`
- **Fix commit**: `184a3816e2702a89b68ceca3cb58c16cfe4fd0c6` — `fix partialord implementation for orderedfloat`
- **Invariant violated**: `a.partial_cmp(&b) == Some(a.cmp(&b))` whenever both traits are implemented.
- **How the mutation triggers**: `<OrderedFloat<T> as PartialOrd>::partial_cmp` delegates to the inner float's `partial_cmp`, which returns `None` for NaN operands while `Ord::cmp` still produces a total order.

### 4. NotNan assign-op panic safety

- **Variant**: `notnan_assign_not_panic_safe_c55cda3_1`
- **Location**: `patches/notnan_assign_not_panic_safe_c55cda3_1.patch` (applies to `src/lib.rs`)
- **Property**: `property_assign_panic_safe`
- **Witness(es)**: `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero`
- **Fix commit**: `c55cda301c943270b7eb2b4765bedbcce56edb90` — `Make assignment operators panic safe`
- **Invariant violated**: If a `NotNan` assign operator panics, the receiver still holds a non-NaN value.
- **How the mutation triggers**: `impl_not_nan_binop!`'s assign impl mutates `self.0` first with the raw inner op and asserts afterwards, so when the assert fires the `NotNan` is already holding NaN and a `catch_unwind` caller observes the broken wrapper.
