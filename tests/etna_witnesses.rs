// Deterministic witness tests for ETNA variants.
//
// Each `witness_<name>_case_<tag>` passes on the base commit and fails under the
// corresponding `etna/<variant>` branch. Witnesses call `property_<name>` directly
// with frozen inputs; they do not touch framework machinery (no proptest, no
// quickcheck, no RNG, no clocks).

use ordered_float::etna::{
    property_hash_matches_eq, property_hash_matches_eq_notnan, property_notnan_binop_no_nan,
    NotNanBinOp, PropertyResult,
};

fn expect_pass(r: PropertyResult, what: &str) {
    match r {
        PropertyResult::Pass => (),
        PropertyResult::Fail(m) => panic!("{what}: property failed: {m}"),
        PropertyResult::Discard => panic!("{what}: unexpected discard"),
    }
}

// Variant: hash_signed_zero_3aa8aa5_1
//
// Mutation reverts `canonical_bits` to use `self.to_bits()` directly, so +0.0
// and -0.0 hash to distinct bit patterns even though they compare equal.
#[test]
fn witness_hash_matches_eq_case_signed_zero() {
    expect_pass(property_hash_matches_eq(0.0, -0.0), "signed-zero OrderedFloat");
}

#[test]
fn witness_hash_matches_eq_notnan_case_signed_zero() {
    expect_pass(
        property_hash_matches_eq_notnan(0.0, -0.0),
        "signed-zero NotNan",
    );
}

// Variant: notnan_binop_skip_nan_check_8d56a3c_1
//
// Mutation drops the `NotNan::new(...).expect(...)` guard inside
// `impl_not_nan_binop!`, allowing `INF + (-INF)` (and the other four binops on
// NaN-producing operand pairs) to construct `NotNan(NaN)` without panicking.
#[test]
fn witness_notnan_binop_no_nan_case_add_inf_minus_inf() {
    expect_pass(
        property_notnan_binop_no_nan(NotNanBinOp::Add, f64::INFINITY, f64::NEG_INFINITY),
        "INF + (-INF)",
    );
}

#[test]
fn witness_notnan_binop_no_nan_case_mul_zero_inf() {
    expect_pass(
        property_notnan_binop_no_nan(NotNanBinOp::Mul, 0.0, f64::INFINITY),
        "0.0 * INF",
    );
}

#[test]
fn witness_notnan_binop_no_nan_case_div_zero_zero() {
    expect_pass(
        property_notnan_binop_no_nan(NotNanBinOp::Div, 0.0, 0.0),
        "0.0 / 0.0",
    );
}
