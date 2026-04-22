# ordered-float — ETNA Tasks

Total tasks: 16

## Task Index

| Task | Variant | Framework | Property | Witness |
|------|---------|-----------|----------|---------|
| 001 | `hash_signed_zero_3aa8aa5_1` | proptest | `HashMatchesEq` | `witness_hash_matches_eq_case_signed_zero` |
| 002 | `hash_signed_zero_3aa8aa5_1` | quickcheck | `HashMatchesEq` | `witness_hash_matches_eq_case_signed_zero` |
| 003 | `hash_signed_zero_3aa8aa5_1` | crabcheck | `HashMatchesEq` | `witness_hash_matches_eq_case_signed_zero` |
| 004 | `hash_signed_zero_3aa8aa5_1` | hegel | `HashMatchesEq` | `witness_hash_matches_eq_case_signed_zero` |
| 005 | `notnan_assign_not_panic_safe_c55cda3_1` | proptest | `AssignPanicSafe` | `witness_assign_panic_safe_case_add_inf_minus_inf` |
| 006 | `notnan_assign_not_panic_safe_c55cda3_1` | quickcheck | `AssignPanicSafe` | `witness_assign_panic_safe_case_add_inf_minus_inf` |
| 007 | `notnan_assign_not_panic_safe_c55cda3_1` | crabcheck | `AssignPanicSafe` | `witness_assign_panic_safe_case_add_inf_minus_inf` |
| 008 | `notnan_assign_not_panic_safe_c55cda3_1` | hegel | `AssignPanicSafe` | `witness_assign_panic_safe_case_add_inf_minus_inf` |
| 009 | `notnan_binop_skip_nan_check_8d56a3c_1` | proptest | `NotnanBinopNoNan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf` |
| 010 | `notnan_binop_skip_nan_check_8d56a3c_1` | quickcheck | `NotnanBinopNoNan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf` |
| 011 | `notnan_binop_skip_nan_check_8d56a3c_1` | crabcheck | `NotnanBinopNoNan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf` |
| 012 | `notnan_binop_skip_nan_check_8d56a3c_1` | hegel | `NotnanBinopNoNan` | `witness_notnan_binop_no_nan_case_add_inf_minus_inf` |
| 013 | `partial_cmp_delegates_to_inner_184a381_1` | proptest | `PartialCmpMatchesCmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero` |
| 014 | `partial_cmp_delegates_to_inner_184a381_1` | quickcheck | `PartialCmpMatchesCmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero` |
| 015 | `partial_cmp_delegates_to_inner_184a381_1` | crabcheck | `PartialCmpMatchesCmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero` |
| 016 | `partial_cmp_delegates_to_inner_184a381_1` | hegel | `PartialCmpMatchesCmp` | `witness_partial_cmp_matches_cmp_case_nan_vs_zero` |

## Witness Catalog

- `witness_hash_matches_eq_case_signed_zero` — base passes, variant fails
- `witness_hash_matches_eq_notnan_case_signed_zero` — base passes, variant fails
- `witness_assign_panic_safe_case_add_inf_minus_inf` — base passes, variant fails
- `witness_assign_panic_safe_case_mul_zero_inf` — base passes, variant fails
- `witness_assign_panic_safe_case_div_zero_zero` — base passes, variant fails
- `witness_notnan_binop_no_nan_case_add_inf_minus_inf` — base passes, variant fails
- `witness_notnan_binop_no_nan_case_mul_zero_inf` — base passes, variant fails
- `witness_notnan_binop_no_nan_case_div_zero_zero` — base passes, variant fails
- `witness_partial_cmp_matches_cmp_case_nan_vs_zero` — base passes, variant fails
- `witness_partial_cmp_matches_cmp_case_nan_vs_nan` — base passes, variant fails
