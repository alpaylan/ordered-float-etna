// Deterministic witness tests for ETNA variants.
//
// Each `witness_<name>_case_<tag>` passes on the base commit and fails under the
// corresponding `etna/<variant>` branch. Witnesses call `property_<name>` directly
// with frozen inputs; they do not touch framework machinery (no proptest, no
// quickcheck, no RNG, no clocks).

use ordered_float::etna::{
    property_hash_matches_eq, property_hash_matches_eq_notnan, PropertyResult,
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
