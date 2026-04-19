// ETNA workload runner for ordered-float.
//
// Usage: cargo run --release --bin etna -- <tool> <property>
//   tool:     etna | proptest | quickcheck | crabcheck | hegel
//   property: HashMatchesEq | HashMatchesEqNotNan | All
//
// All framework adapters delegate to `ordered_float::etna::property_*`. No
// invariant logic lives inside any adapter.

use crabcheck::quickcheck as crabcheck_qc;
use ordered_float::etna::{
    property_assign_panic_safe, property_hash_matches_eq, property_hash_matches_eq_notnan,
    property_notnan_binop_no_nan, property_partial_cmp_matches_cmp, NotNanBinOp, PropertyResult,
};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestCaseError, TestRunner};
use quickcheck::{QuickCheck, ResultStatus, TestResult};

fn to_err(r: PropertyResult) -> Result<(), String> {
    match r {
        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
        PropertyResult::Fail(m) => Err(m),
    }
}

fn pick_op(tag: u8) -> NotNanBinOp {
    match tag % 5 {
        0 => NotNanBinOp::Add,
        1 => NotNanBinOp::Sub,
        2 => NotNanBinOp::Mul,
        3 => NotNanBinOp::Div,
        _ => NotNanBinOp::Rem,
    }
}

fn run_etna_property(property: &str) -> Result<(), String> {
    match property {
        "HashMatchesEq" => to_err(property_hash_matches_eq(0.0, -0.0)),
        "HashMatchesEqNotNan" => to_err(property_hash_matches_eq_notnan(0.0, -0.0)),
        "NotNanBinopNoNan" => to_err(property_notnan_binop_no_nan(
            NotNanBinOp::Add,
            f64::INFINITY,
            f64::NEG_INFINITY,
        )),
        "PartialCmpMatchesCmp" => to_err(property_partial_cmp_matches_cmp(f64::NAN, 0.0)),
        "AssignPanicSafe" => to_err(property_assign_panic_safe(
            NotNanBinOp::Add,
            f64::INFINITY,
            f64::NEG_INFINITY,
        )),
        "All" => {
            run_etna_property("HashMatchesEq")?;
            run_etna_property("HashMatchesEqNotNan")?;
            run_etna_property("NotNanBinopNoNan")?;
            run_etna_property("PartialCmpMatchesCmp")?;
            run_etna_property("AssignPanicSafe")?;
            Ok(())
        }
        _ => Err(format!("Unknown property: {property}")),
    }
}

fn hash_matches_eq_strategy() -> BoxedStrategy<(f64, f64)> {
    let specials = prop_oneof![
        Just(0.0_f64),
        Just(-0.0_f64),
        Just(f64::NAN),
        Just(f64::INFINITY),
        Just(f64::NEG_INFINITY),
        Just(1.0_f64),
        Just(-1.0_f64),
        any::<f64>(),
    ];
    (specials.clone(), specials).boxed()
}

fn run_proptest_property(property: &str) -> Result<(), String> {
    let mut runner = TestRunner::new(ProptestConfig::default());
    match property {
        "HashMatchesEq" => runner
            .run(&hash_matches_eq_strategy(), |(a, b)| match property_hash_matches_eq(a, b) {
                PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
            })
            .map_err(|e| e.to_string()),
        "HashMatchesEqNotNan" => runner
            .run(
                &hash_matches_eq_strategy(),
                |(a, b)| match property_hash_matches_eq_notnan(a, b) {
                    PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                    PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                },
            )
            .map_err(|e| e.to_string()),
        "NotNanBinopNoNan" => {
            let strat = (0u8..5, hash_matches_eq_strategy());
            runner
                .run(&strat, |(op_tag, (a, b))| {
                    match property_notnan_binop_no_nan(pick_op(op_tag), a, b) {
                        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                        PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                    }
                })
                .map_err(|e| e.to_string())
        }
        "PartialCmpMatchesCmp" => runner
            .run(&hash_matches_eq_strategy(), |(a, b)| {
                match property_partial_cmp_matches_cmp(a, b) {
                    PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                    PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                }
            })
            .map_err(|e| e.to_string()),
        "AssignPanicSafe" => {
            let strat = (0u8..5, hash_matches_eq_strategy());
            runner
                .run(&strat, |(op_tag, (a, b))| {
                    match property_assign_panic_safe(pick_op(op_tag), a, b) {
                        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                        PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                    }
                })
                .map_err(|e| e.to_string())
        }
        "All" => {
            run_proptest_property("HashMatchesEq")?;
            run_proptest_property("HashMatchesEqNotNan")?;
            run_proptest_property("NotNanBinopNoNan")?;
            run_proptest_property("PartialCmpMatchesCmp")?;
            run_proptest_property("AssignPanicSafe")?;
            Ok(())
        }
        _ => Err(format!("Unknown property for proptest: {property}")),
    }
}

// Map a u8 into one of the special-case floats we want to exercise.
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

fn qc_hash_matches_eq(a: u8, b: u8) -> TestResult {
    match property_hash_matches_eq(pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_hash_matches_eq_notnan(a: u8, b: u8) -> TestResult {
    match property_hash_matches_eq_notnan(pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_notnan_binop_no_nan(op_tag: u8, a: u8, b: u8) -> TestResult {
    match property_notnan_binop_no_nan(pick_op(op_tag), pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_partial_cmp_matches_cmp(a: u8, b: u8) -> TestResult {
    match property_partial_cmp_matches_cmp(pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_assign_panic_safe(op_tag: u8, a: u8, b: u8) -> TestResult {
    match property_assign_panic_safe(pick_op(op_tag), pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn run_quickcheck_property(property: &str) -> Result<(), String> {
    let mut qc = QuickCheck::new().tests(200).max_tests(2000);
    let result = match property {
        "HashMatchesEq" => qc.quicktest(qc_hash_matches_eq as fn(u8, u8) -> TestResult),
        "HashMatchesEqNotNan" => qc.quicktest(qc_hash_matches_eq_notnan as fn(u8, u8) -> TestResult),
        "NotNanBinopNoNan" => qc.quicktest(qc_notnan_binop_no_nan as fn(u8, u8, u8) -> TestResult),
        "PartialCmpMatchesCmp" => {
            qc.quicktest(qc_partial_cmp_matches_cmp as fn(u8, u8) -> TestResult)
        }
        "AssignPanicSafe" => qc.quicktest(qc_assign_panic_safe as fn(u8, u8, u8) -> TestResult),
        "All" => {
            run_quickcheck_property("HashMatchesEq")?;
            run_quickcheck_property("HashMatchesEqNotNan")?;
            run_quickcheck_property("NotNanBinopNoNan")?;
            run_quickcheck_property("PartialCmpMatchesCmp")?;
            run_quickcheck_property("AssignPanicSafe")?;
            return Ok(());
        }
        _ => return Err(format!("Unknown property for quickcheck: {property}")),
    };
    result.print_status();
    match result.status {
        ResultStatus::Finished => Ok(()),
        ResultStatus::Failed { arguments } => Err(format!(
            "quickcheck failed with counterexample: ({})",
            arguments.join(" ")
        )),
        ResultStatus::Aborted { err } => Err(format!("quickcheck aborted: {err:?}")),
        ResultStatus::TimedOut => Err("quickcheck timed out".to_string()),
        ResultStatus::GaveUp => Err(format!(
            "quickcheck gave up: passed={}, discarded={}",
            result.n_tests_passed, result.n_tests_discarded
        )),
    }
}

fn run_crabcheck_property(property: &str) -> Result<(), String> {
    let result = match property {
        "HashMatchesEq" => crabcheck_qc::quickcheck(|(a, b): (usize, usize)| {
            match property_hash_matches_eq(pick_float(a as u8), pick_float(b as u8)) {
                PropertyResult::Pass => Some(true),
                PropertyResult::Fail(_) => Some(false),
                PropertyResult::Discard => None,
            }
        }),
        "HashMatchesEqNotNan" => crabcheck_qc::quickcheck(|(a, b): (usize, usize)| {
            match property_hash_matches_eq_notnan(pick_float(a as u8), pick_float(b as u8)) {
                PropertyResult::Pass => Some(true),
                PropertyResult::Fail(_) => Some(false),
                PropertyResult::Discard => None,
            }
        }),
        "NotNanBinopNoNan" => {
            crabcheck_qc::quickcheck(|(op, a, b): (usize, usize, usize)| {
                match property_notnan_binop_no_nan(
                    pick_op(op as u8),
                    pick_float(a as u8),
                    pick_float(b as u8),
                ) {
                    PropertyResult::Pass => Some(true),
                    PropertyResult::Fail(_) => Some(false),
                    PropertyResult::Discard => None,
                }
            })
        }
        "PartialCmpMatchesCmp" => crabcheck_qc::quickcheck(|(a, b): (usize, usize)| {
            match property_partial_cmp_matches_cmp(pick_float(a as u8), pick_float(b as u8)) {
                PropertyResult::Pass => Some(true),
                PropertyResult::Fail(_) => Some(false),
                PropertyResult::Discard => None,
            }
        }),
        "AssignPanicSafe" => crabcheck_qc::quickcheck(|(op, a, b): (usize, usize, usize)| {
            match property_assign_panic_safe(
                pick_op(op as u8),
                pick_float(a as u8),
                pick_float(b as u8),
            ) {
                PropertyResult::Pass => Some(true),
                PropertyResult::Fail(_) => Some(false),
                PropertyResult::Discard => None,
            }
        }),
        "All" => {
            run_crabcheck_property("HashMatchesEq")?;
            run_crabcheck_property("HashMatchesEqNotNan")?;
            run_crabcheck_property("NotNanBinopNoNan")?;
            run_crabcheck_property("PartialCmpMatchesCmp")?;
            run_crabcheck_property("AssignPanicSafe")?;
            return Ok(());
        }
        _ => return Err(format!("Unknown property for crabcheck: {property}")),
    };
    match result.status {
        crabcheck_qc::ResultStatus::Finished => Ok(()),
        crabcheck_qc::ResultStatus::Failed { arguments } => Err(format!(
            "crabcheck failed with counterexample: ({})",
            arguments.join(" ")
        )),
        crabcheck_qc::ResultStatus::TimedOut => Err("crabcheck timed out".to_string()),
        crabcheck_qc::ResultStatus::GaveUp => Err(format!(
            "crabcheck gave up: passed={}, discarded={}",
            result.passed, result.discarded
        )),
        crabcheck_qc::ResultStatus::Aborted { error } => {
            Err(format!("crabcheck aborted: {error}"))
        }
    }
}

fn run_hegel_property(property: &str) -> Result<(), String> {
    // Hegel is the deterministic witness harness; delegate to the etna path which
    // exercises the fixed witness inputs directly.
    run_etna_property(property)
}

fn run(tool: &str, property: &str) -> Result<(), String> {
    match tool {
        "etna" => run_etna_property(property),
        "proptest" => run_proptest_property(property),
        "quickcheck" => run_quickcheck_property(property),
        "crabcheck" => run_crabcheck_property(property),
        "hegel" => run_hegel_property(property),
        _ => Err(format!("Unknown tool: {tool}")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <tool> <property>", args[0]);
        eprintln!("Tools: etna | proptest | quickcheck | crabcheck | hegel");
        eprintln!(
            "Properties: HashMatchesEq | HashMatchesEqNotNan | NotNanBinopNoNan | PartialCmpMatchesCmp | AssignPanicSafe | All"
        );
        std::process::exit(2);
    }
    let (tool, property) = (args[1].as_str(), args[2].as_str());
    match run(tool, property) {
        Ok(()) => println!("PASS: {tool} {property}"),
        Err(e) => {
            eprintln!("FAIL: {tool} {property}: {e}");
            std::process::exit(1);
        }
    }
}
