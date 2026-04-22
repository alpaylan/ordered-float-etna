# ordered-float — Injected Bugs

Total mutations: 4

## Bug Index

| # | Variant | Name | Location | Injection | Fix Commit |
|---|---------|------|----------|-----------|------------|
| 1 | `hash_signed_zero_3aa8aa5_1` | `hash_signed_zero` | `src/lib.rs` | `patch` | `3aa8aa506b3231712958093ee513b37206a474da` |
| 2 | `notnan_assign_not_panic_safe_c55cda3_1` | `notnan_assign_not_panic_safe` | `src/lib.rs` | `patch` | `c55cda301c943270b7eb2b4765bedbcce56edb90` |
| 3 | `notnan_binop_skip_nan_check_8d56a3c_1` | `notnan_binop_skip_nan_check` | `src/lib.rs` | `patch` | `8d56a3c35bde346cdc91c2736ab0e36ffde85b7f` |
| 4 | `partial_cmp_delegates_to_inner_184a381_1` | `partial_cmp_delegates_to_inner` | `src/lib.rs` | `patch` | `184a3816e2702a89b68ceca3cb58c16cfe4fd0c6` |

## Property Mapping

| Variant | Property | Witness(es) |
|---------|----------|-------------|
| `hash_signed_zero_3aa8aa5_1` | `HashMatchesEq` | `witness_hash_matches_eq_case_signed_zero`, `witness_hash_matches_eq_notnan_case_signed_zero` |
| `notnan_assign_not_panic_safe_c55cda3_1` | `AssignPanicSafe` | `witness_assign_panic_safe_case_add_inf_minus_inf`, `witness_assign_panic_safe_case_mul_zero_inf`, `witness_assign_panic_safe_case_div_zero_zero` |
| `notnan_binop_skip_nan_check_8d56a3c_1` | `NotnanBinopNoNan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf`, `witness_notnan_binop_no_nan_case_mul_zero_inf`, `witness_notnan_binop_no_nan_case_div_zero_zero` |
| `partial_cmp_delegates_to_inner_184a381_1` | `PartialCmpMatchesCmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero`, `witness_partial_cmp_matches_cmp_case_nan_vs_nan` |

## Framework Coverage

| Property | proptest | quickcheck | crabcheck | hegel |
|----------|---------:|-----------:|----------:|------:|
| `HashMatchesEq` | ✓ | ✓ | ✓ | ✓ |
| `AssignPanicSafe` | ✓ | ✓ | ✓ | ✓ |
| `NotnanBinopNoNan` | ✓ | ✓ | ✓ | ✓ |
| `PartialCmpMatchesCmp` | ✓ | ✓ | ✓ | ✓ |

## Bug Details

### 1. hash_signed_zero

- **Variant**: `hash_signed_zero_3aa8aa5_1`
- **Location**: `src/lib.rs`
- **Property**: `HashMatchesEq`
- **Witness(es)**:
  - `witness_hash_matches_eq_case_signed_zero`
  - `witness_hash_matches_eq_notnan_case_signed_zero`
- **Source**: Hash zero consistently
  > `OrderedFloat`'s `Hash` impl hashed the raw `to_bits()`, so `+0.0` and `-0.0` — which compare equal — hashed to different bit patterns, violating the Hash/Eq contract; the fix canonicalizes zero by adding `0.0` before hashing.
- **Fix commit**: `3aa8aa506b3231712958093ee513b37206a474da` — Hash zero consistently
- **Invariant violated**: If `a == b` then `hash(a) == hash(b)`.
- **How the mutation triggers**: `SealedTrait::canonical_bits` on `f32`/`f64` drops the `(self + 0.0)` canonicalization and returns `self.to_bits()` directly, so `+0.0` and `-0.0` hash to different bit patterns while still comparing equal.

### 2. notnan_assign_not_panic_safe

- **Variant**: `notnan_assign_not_panic_safe_c55cda3_1`
- **Location**: `src/lib.rs`
- **Property**: `AssignPanicSafe`
- **Witness(es)**:
  - `witness_assign_panic_safe_case_add_inf_minus_inf`
  - `witness_assign_panic_safe_case_mul_zero_inf`
  - `witness_assign_panic_safe_case_div_zero_zero`
- **Source**: Make assignment operators panic safe
  > `NotNan`'s `AddAssign`/`MulAssign`/… performed the inner op in place and asserted afterwards, so when the result was NaN the panic left the receiver holding NaN — a `catch_unwind` caller could then observe a broken wrapper; the fix computes the result first and only commits once it's known to be non-NaN.
- **Fix commit**: `c55cda301c943270b7eb2b4765bedbcce56edb90` — Make assignment operators panic safe
- **Invariant violated**: If a `NotNan` assign operator panics, the receiver still holds a non-NaN value.
- **How the mutation triggers**: `impl_not_nan_binop!`'s assign impl mutates `self.0` first with the raw inner op and asserts afterwards, so when the assert fires the `NotNan` is already holding NaN and a `catch_unwind` caller observes the broken wrapper.

### 3. notnan_binop_skip_nan_check

- **Variant**: `notnan_binop_skip_nan_check_8d56a3c_1`
- **Location**: `src/lib.rs`
- **Property**: `NotnanBinopNoNan`
- **Witness(es)**:
  - `witness_notnan_binop_no_nan_case_add_inf_minus_inf`
  - `witness_notnan_binop_no_nan_case_mul_zero_inf`
  - `witness_notnan_binop_no_nan_case_div_zero_zero`
- **Source**: Check result of NotNan addition for NaN
  > `NotNan`'s arithmetic impls returned `NotNan(self.0 + other.0)` directly, so `INF + (-INF)`, `0.0 * INF`, and `0.0 / 0.0` silently produced a `NotNan` wrapping NaN; the fix re-enters `NotNan::new` on the result so the constructor can panic on NaN.
- **Fix commit**: `8d56a3c35bde346cdc91c2736ab0e36ffde85b7f` — Check result of NotNan addition for NaN
- **Invariant violated**: Arithmetic on `NotNan<T>` either panics or yields a `NotNan` whose inner value is not NaN.
- **How the mutation triggers**: `impl_not_nan_binop!` constructs `NotNan(self.0.$method(other.0))` directly instead of routing through `NotNan::new(...).expect(...)`, so `INF + (-INF)`, `0.0 * INF`, and `0.0 / 0.0` silently produce `NotNan(NaN)`.

### 4. partial_cmp_delegates_to_inner

- **Variant**: `partial_cmp_delegates_to_inner_184a381_1`
- **Location**: `src/lib.rs`
- **Property**: `PartialCmpMatchesCmp`
- **Witness(es)**:
  - `witness_partial_cmp_matches_cmp_case_nan_vs_zero`
  - `witness_partial_cmp_matches_cmp_case_nan_vs_nan`
- **Source**: fix partialord implementation for orderedfloat
  > `OrderedFloat::partial_cmp` delegated to the inner float's `partial_cmp`, which returns `None` when either operand is NaN; that disagrees with `Ord::cmp`'s total order (`NaN == NaN`) and breaks the `partial_cmp == Some(cmp)` invariant.
- **Fix commit**: `184a3816e2702a89b68ceca3cb58c16cfe4fd0c6` — fix partialord implementation for orderedfloat
- **Invariant violated**: `a.partial_cmp(&b) == Some(a.cmp(&b))` whenever both traits are implemented.
- **How the mutation triggers**: `<OrderedFloat<T> as PartialOrd>::partial_cmp` delegates to the inner float's `partial_cmp`, which returns `None` for NaN operands while `Ord::cmp` still produces a total order.
