//! End-to-end fault-localization tests for `ordered-float` properties.
//!
//! Each `#[test]` runs `crabcheck::quickcheck_with_locate!` on one property
//! from `etna-faultloc.rs`. Tests never panic — they print the LocateResult
//! and emit one `@@LOCATE@@ <json>` line per property so a harness can
//! collect machine-readable suspect summaries.

use ordered_float::etna::{
    property_assign_panic_safe, property_hash_matches_eq, property_notnan_binop_no_nan,
    property_partial_cmp_matches_cmp, NotNanBinOp, PropertyResult,
};

fn pick_op(tag: u8) -> NotNanBinOp {
    match tag % 5 {
        0 => NotNanBinOp::Add,
        1 => NotNanBinOp::Sub,
        2 => NotNanBinOp::Mul,
        3 => NotNanBinOp::Div,
        _ => NotNanBinOp::Rem,
    }
}

fn pick_float(tag: u8) -> f64 {
    match tag % 8 {
        0 => 0.0,
        1 => -0.0,
        2 => f64::NAN,
        3 => f64::INFINITY,
        4 => f64::NEG_INFINITY,
        5 => 1.0,
        6 => -1.0,
        _ => f64::from_bits(tag as u64),
    }
}

fn to_opt(r: PropertyResult) -> Option<bool> {
    match r {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn hash_matches_eq_wrapper((a, b): (usize, usize)) -> Option<bool> {
    to_opt(property_hash_matches_eq(pick_float(a as u8), pick_float(b as u8)))
}

fn notnan_binop_no_nan_wrapper((op, a, b): (usize, usize, usize)) -> Option<bool> {
    to_opt(property_notnan_binop_no_nan(
        pick_op(op as u8),
        pick_float(a as u8),
        pick_float(b as u8),
    ))
}

fn partial_cmp_matches_cmp_wrapper((a, b): (usize, usize)) -> Option<bool> {
    to_opt(property_partial_cmp_matches_cmp(pick_float(a as u8), pick_float(b as u8)))
}

fn assign_panic_safe_wrapper((op, a, b): (usize, usize, usize)) -> Option<bool> {
    to_opt(property_assign_panic_safe(
        pick_op(op as u8),
        pick_float(a as u8),
        pick_float(b as u8),
    ))
}

fn emit_locate_json(r: &crabcheck::profiling::LocateResult) {
    use crabcheck::quickcheck::ResultStatus;
    let status = match &r.run.status {
        ResultStatus::Failed { .. } => "Failed",
        ResultStatus::Finished => "Finished",
        ResultStatus::GaveUp => "GaveUp",
        ResultStatus::TimedOut => "TimedOut",
        ResultStatus::Aborted { .. } => "Aborted",
    };
    let top = if let Some(s) = r.top() {
        serde_json::json!({
            "rank": s.rank,
            "file": s.region.file,
            "function": s.region.function,
            "start_line": s.region.start_line,
            "end_line": s.region.end_line,
            "ochiai": s.region.suspiciousness.ochiai,
            "delta": s.region.delta,
            "panic_overlap": s.panic_overlap,
            "confidence": format!("{}", s.confidence),
            "confidence_rule": s.confidence_rule,
        })
    } else {
        serde_json::Value::Null
    };
    let top_5: Vec<_> = r
        .suspects
        .iter()
        .take(5)
        .map(|s| {
            serde_json::json!({
                "rank": s.rank,
                "file": s.region.file,
                "function": s.region.function,
                "start_line": s.region.start_line,
                "end_line": s.region.end_line,
                "confidence": format!("{}", s.confidence),
                "confidence_rule": s.confidence_rule,
                "panic_overlap": s.panic_overlap,
            })
        })
        .collect();
    let diags: Vec<_> = r.diagnostics.iter().map(|d| d.tag()).collect();
    let out = serde_json::json!({
        "status": status,
        "passed": r.run.passed,
        "discarded": r.run.discarded,
        "n_panics": r.n_panics,
        "n_suspects": r.suspects.len(),
        "top": top,
        "top_5": top_5,
        "diagnostics": diags,
    });
    println!("@@LOCATE@@ {}", out);
}

#[test]
fn locate_hash_matches_eq() {
    let report = crabcheck::quickcheck_with_locate!(hash_matches_eq_wrapper, "ordered_float");
    eprintln!("{report}");
    emit_locate_json(&report);
}

#[test]
fn locate_notnan_binop_no_nan() {
    let report = crabcheck::quickcheck_with_locate!(notnan_binop_no_nan_wrapper, "ordered_float");
    eprintln!("{report}");
    emit_locate_json(&report);
}

#[test]
fn locate_partial_cmp_matches_cmp() {
    let report =
        crabcheck::quickcheck_with_locate!(partial_cmp_matches_cmp_wrapper, "ordered_float");
    eprintln!("{report}");
    emit_locate_json(&report);
}

#[test]
fn locate_assign_panic_safe() {
    let report = crabcheck::quickcheck_with_locate!(assign_panic_safe_wrapper, "ordered_float");
    eprintln!("{report}");
    emit_locate_json(&report);
}
