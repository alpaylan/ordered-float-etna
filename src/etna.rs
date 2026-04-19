//! ETNA framework-neutral property functions for ordered-float.
//!
//! Each `property_<name>` is a pure function taking concrete, owned inputs and
//! returning `PropertyResult`. Framework adapters (proptest/quickcheck/crabcheck/hegel)
//! in `src/bin/etna.rs` and deterministic witness tests in `tests/etna_witnesses.rs`
//! both call these functions directly — there is no re-implementation of the
//! invariant inside any adapter.

#![allow(missing_docs)]

use crate::{NotNan, OrderedFloat};
use core::cmp::Ordering;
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

/// The operation to apply in `property_notnan_binop_no_nan` /
/// `property_assign_panic_safe`.
#[derive(Copy, Clone, Debug)]
pub enum NotNanBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

fn apply_op(op: NotNanBinOp, a: NotNan<f64>, b: NotNan<f64>) -> NotNan<f64> {
    match op {
        NotNanBinOp::Add => a + b,
        NotNanBinOp::Sub => a - b,
        NotNanBinOp::Mul => a * b,
        NotNanBinOp::Div => a / b,
        NotNanBinOp::Rem => a % b,
    }
}

/// `PartialOrd` / `Ord` consistency: whenever both traits are implemented,
/// `a.partial_cmp(&b)` must equal `Some(a.cmp(&b))`. Detects the 184a381 bug
/// where `OrderedFloat`'s derived `PartialOrd` delegated to `f64::partial_cmp`,
/// returning `None` for NaN inputs while `Ord::cmp` returned a total order.
pub fn property_partial_cmp_matches_cmp(a: f64, b: f64) -> PropertyResult {
    let oa = OrderedFloat(a);
    let ob = OrderedFloat(b);
    let pc: Option<Ordering> = oa.partial_cmp(&ob);
    let c: Ordering = oa.cmp(&ob);
    if pc == Some(c) {
        PropertyResult::Pass
    } else {
        PropertyResult::Fail(format!(
            "OrderedFloat({a}).partial_cmp(&OrderedFloat({b})) = {pc:?} but cmp = {c:?}"
        ))
    }
}

/// `NotNan` arithmetic must never yield a `NotNan` whose inner value is NaN.
/// Either the operation panics (the fix in 8d56a3c and the shared binop macro)
/// or the result is finite/well-defined. Catches `NotNan(NaN)` leakage when
/// e.g. `INF + (-INF)` silently constructs an invalid wrapper.
pub fn property_notnan_binop_no_nan(op: NotNanBinOp, a: f64, b: f64) -> PropertyResult {
    let (Ok(na), Ok(nb)) = (NotNan::new(a), NotNan::new(b)) else {
        return PropertyResult::Discard;
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| apply_op(op, na, nb))) {
        Ok(result) => {
            let inner = result.into_inner();
            if inner.is_nan() {
                PropertyResult::Fail(format!(
                    "NotNan arithmetic produced NotNan(NaN) from ({a}, {b}) without panicking"
                ))
            } else {
                PropertyResult::Pass
            }
        }
        Err(_) => PropertyResult::Pass,
    }
}

/// Panic-safety of `NotNan` assignment operators (`+=`, `-=`, `*=`, `/=`, `%=`).
/// When an assign op produces NaN and panics, the `NotNan` receiver must be
/// unchanged (still holds a non-NaN value). Detects the c55cda3 bug where the
/// assign impls mutated the inner field first and then asserted, leaving a
/// `NotNan(NaN)` visible to any `catch_unwind` caller.
pub fn property_assign_panic_safe(op: NotNanBinOp, a: f64, b: f64) -> PropertyResult {
    let (Ok(na), Ok(nb)) = (NotNan::new(a), NotNan::new(b)) else {
        return PropertyResult::Discard;
    };
    let cell = core::cell::RefCell::new(na);
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = cell.borrow_mut();
        match op {
            NotNanBinOp::Add => *g += nb,
            NotNanBinOp::Sub => *g -= nb,
            NotNanBinOp::Mul => *g *= nb,
            NotNanBinOp::Div => *g /= nb,
            NotNanBinOp::Rem => *g %= nb,
        }
    }));
    let final_inner = cell.into_inner().into_inner();
    if final_inner.is_nan() {
        PropertyResult::Fail(format!(
            "NotNan<f64> {op:?}= after ({a}, {b}) left inner NaN — not panic-safe"
        ))
    } else {
        PropertyResult::Pass
    }
}
