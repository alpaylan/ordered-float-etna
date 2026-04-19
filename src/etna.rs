//! ETNA framework-neutral property functions for ordered-float.
//!
//! Each `property_<name>` is a pure function taking concrete, owned inputs and
//! returning `PropertyResult`. Framework adapters (proptest/quickcheck/crabcheck/hegel)
//! in `src/bin/etna.rs` and deterministic witness tests in `tests/etna_witnesses.rs`
//! both call these functions directly — there is no re-implementation of the
//! invariant inside any adapter.

#![allow(missing_docs)]

use crate::{NotNan, OrderedFloat};
use std::collections::hash_map::DefaultHasher;
use std::format;
use std::hash::{Hash, Hasher};
use std::string::String;

pub enum PropertyResult {
    Pass,
    Fail(String),
    Discard,
}

fn hash64<T: Hash>(v: &T) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// Hash/Eq consistency: if `OrderedFloat(a) == OrderedFloat(b)` then their hashes
/// must match. Detects the signed-zero hash bug (3aa8aa5) where `+0.0` and `-0.0`
/// compare equal but hash to distinct bit patterns.
pub fn property_hash_matches_eq(a: f64, b: f64) -> PropertyResult {
    let oa = OrderedFloat(a);
    let ob = OrderedFloat(b);
    if oa != ob {
        return PropertyResult::Discard;
    }
    let ha = hash64(&oa);
    let hb = hash64(&ob);
    if ha == hb {
        PropertyResult::Pass
    } else {
        PropertyResult::Fail(format!(
            "OrderedFloat({a}) == OrderedFloat({b}) but hash differs: {ha} vs {hb}"
        ))
    }
}

/// Same invariant for `NotNan<f64>`. Returns `Discard` when either input is NaN
/// (`NotNan::new` would reject it) or the pair is not equal.
pub fn property_hash_matches_eq_notnan(a: f64, b: f64) -> PropertyResult {
    let (Ok(na), Ok(nb)) = (NotNan::new(a), NotNan::new(b)) else {
        return PropertyResult::Discard;
    };
    if na != nb {
        return PropertyResult::Discard;
    }
    let ha = hash64(&na);
    let hb = hash64(&nb);
    if ha == hb {
        PropertyResult::Pass
    } else {
        PropertyResult::Fail(format!(
            "NotNan({a}) == NotNan({b}) but hash differs: {ha} vs {hb}"
        ))
    }
}
