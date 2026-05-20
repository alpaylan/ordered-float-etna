// ETNA workload runner for ordered-float.
//
// Usage: cargo run --release --bin etna -- <tool> <property>
//   tool:     etna | proptest | quickcheck | crabcheck | hegel
//   property: HashMatchesEq | HashMatchesEqNotNan | NotNanBinopNoNan
//             | PartialCmpMatchesCmp | AssignPanicSafe | All
//
// Each run emits `PASS/FAIL: <tool> <property> inputs=<N> elapsed=<us>us[: ...]`
// where `inputs` is the number of property-function invocations (including
// shrink steps for proptest/crabcheck).

use crabcheck::quickcheck as crabcheck_qc;
use hegel::{generators as hgen, Hegel, Settings as HegelSettings};
use ordered_float::etna::{
    property_assign_panic_safe, property_hash_matches_eq, property_hash_matches_eq_notnan,
    property_notnan_binop_no_nan, property_partial_cmp_matches_cmp, NotNanBinOp, PropertyResult,
};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestCaseError, TestRunner};
use quickcheck::{QuickCheck, ResultStatus, TestResult};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

#[derive(Default, Clone, Copy)]
struct Metrics {
    inputs: u64,
    elapsed_us: u128,
}

impl Metrics {
    fn combine(self, other: Metrics) -> Metrics {
        Metrics {
            inputs: self.inputs + other.inputs,
            elapsed_us: self.elapsed_us + other.elapsed_us,
        }
    }
}

type Outcome = (Result<(), String>, Metrics);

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

const ALL_PROPERTIES: &[&str] = &[
    "HashMatchesEq",
    "HashMatchesEqNotNan",
    "NotNanBinopNoNan",
    "PartialCmpMatchesCmp",
    "AssignPanicSafe",
];

fn run_all<F: FnMut(&str) -> Outcome>(mut f: F) -> Outcome {
    let mut total = Metrics::default();
    for p in ALL_PROPERTIES {
        let (r, m) = f(p);
        total = total.combine(m);
        if let Err(e) = r {
            return (Err(e), total);
        }
    }
    (Ok(()), total)
}

fn run_etna_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_etna_property);
    }
    let t0 = Instant::now();
    let result = match property {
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
        _ => return (Err(format!("Unknown property: {property}")), Metrics::default()),
    };
    let elapsed_us = t0.elapsed().as_micros();
    (result, Metrics { inputs: 1, elapsed_us })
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

fn run_proptest_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_proptest_property);
    }
    let counter = Arc::new(AtomicU64::new(0));
    let t0 = Instant::now();
    let mut runner = TestRunner::new(ProptestConfig::default());
    let c = counter.clone();
    let result: Result<(), String> = match property {
        "HashMatchesEq" => runner
            .run(&hash_matches_eq_strategy(), move |(a, b)| {
                c.fetch_add(1, Ordering::Relaxed);
                match property_hash_matches_eq(a, b) {
                    PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                    PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                }
            })
            .map_err(|e| e.to_string()),
        "HashMatchesEqNotNan" => runner
            .run(&hash_matches_eq_strategy(), move |(a, b)| {
                c.fetch_add(1, Ordering::Relaxed);
                match property_hash_matches_eq_notnan(a, b) {
                    PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                    PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                }
            })
            .map_err(|e| e.to_string()),
        "NotNanBinopNoNan" => {
            let strat = (0u8..5, hash_matches_eq_strategy());
            runner
                .run(&strat, move |(op_tag, (a, b))| {
                    c.fetch_add(1, Ordering::Relaxed);
                    match property_notnan_binop_no_nan(pick_op(op_tag), a, b) {
                        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                        PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                    }
                })
                .map_err(|e| e.to_string())
        }
        "PartialCmpMatchesCmp" => runner
            .run(&hash_matches_eq_strategy(), move |(a, b)| {
                c.fetch_add(1, Ordering::Relaxed);
                match property_partial_cmp_matches_cmp(a, b) {
                    PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                    PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                }
            })
            .map_err(|e| e.to_string()),
        "AssignPanicSafe" => {
            let strat = (0u8..5, hash_matches_eq_strategy());
            runner
                .run(&strat, move |(op_tag, (a, b))| {
                    c.fetch_add(1, Ordering::Relaxed);
                    match property_assign_panic_safe(pick_op(op_tag), a, b) {
                        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
                        PropertyResult::Fail(m) => Err(TestCaseError::fail(m)),
                    }
                })
                .map_err(|e| e.to_string())
        }
        _ => {
            return (
                Err(format!("Unknown property for proptest: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = counter.load(Ordering::Relaxed);
    (result, Metrics { inputs, elapsed_us })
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

static QC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn qc_hash_matches_eq(a: u8, b: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_hash_matches_eq(pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_hash_matches_eq_notnan(a: u8, b: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_hash_matches_eq_notnan(pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_notnan_binop_no_nan(op_tag: u8, a: u8, b: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_notnan_binop_no_nan(pick_op(op_tag), pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_partial_cmp_matches_cmp(a: u8, b: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_partial_cmp_matches_cmp(pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_assign_panic_safe(op_tag: u8, a: u8, b: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_assign_panic_safe(pick_op(op_tag), pick_float(a), pick_float(b)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn run_quickcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_quickcheck_property);
    }
    QC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let mut qc = QuickCheck::new().tests(200).max_tests(2000);
    let result = match property {
        "HashMatchesEq" => qc.quicktest(qc_hash_matches_eq as fn(u8, u8) -> TestResult),
        "HashMatchesEqNotNan" => qc.quicktest(qc_hash_matches_eq_notnan as fn(u8, u8) -> TestResult),
        "NotNanBinopNoNan" => qc.quicktest(qc_notnan_binop_no_nan as fn(u8, u8, u8) -> TestResult),
        "PartialCmpMatchesCmp" => {
            qc.quicktest(qc_partial_cmp_matches_cmp as fn(u8, u8) -> TestResult)
        }
        "AssignPanicSafe" => qc.quicktest(qc_assign_panic_safe as fn(u8, u8, u8) -> TestResult),
        _ => {
            return (
                Err(format!("Unknown property for quickcheck: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = QC_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match result.status {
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
    };
    (status, metrics)
}

static CC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn cc_hash_matches_eq((a, b): (usize, usize)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_hash_matches_eq(pick_float(a as u8), pick_float(b as u8)) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_hash_matches_eq_notnan((a, b): (usize, usize)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_hash_matches_eq_notnan(pick_float(a as u8), pick_float(b as u8)) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_notnan_binop_no_nan((op, a, b): (usize, usize, usize)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_notnan_binop_no_nan(pick_op(op as u8), pick_float(a as u8), pick_float(b as u8))
    {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_partial_cmp_matches_cmp((a, b): (usize, usize)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_partial_cmp_matches_cmp(pick_float(a as u8), pick_float(b as u8)) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_assign_panic_safe((op, a, b): (usize, usize, usize)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_assign_panic_safe(pick_op(op as u8), pick_float(a as u8), pick_float(b as u8)) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn run_crabcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_crabcheck_property);
    }
    CC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let result = match property {
        "HashMatchesEq" => crabcheck_qc::quickcheck(cc_hash_matches_eq),
        "HashMatchesEqNotNan" => crabcheck_qc::quickcheck(cc_hash_matches_eq_notnan),
        "NotNanBinopNoNan" => crabcheck_qc::quickcheck(cc_notnan_binop_no_nan),
        "PartialCmpMatchesCmp" => crabcheck_qc::quickcheck(cc_partial_cmp_matches_cmp),
        "AssignPanicSafe" => crabcheck_qc::quickcheck(cc_assign_panic_safe),
        _ => {
            return (
                Err(format!("Unknown property for crabcheck: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = CC_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match result.status {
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
    };
    (status, metrics)
}

static HG_COUNTER: AtomicU64 = AtomicU64::new(0);

fn hegel_settings() -> HegelSettings {
    HegelSettings::new().test_cases(200).seed(Some(0xF100_A7))
}

fn run_hegel_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_hegel_property);
    }
    HG_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let settings = hegel_settings();
    let run_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match property {
        "HashMatchesEq" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let a = tc.draw(hgen::integers::<u8>());
                let b = tc.draw(hgen::integers::<u8>());
                if let PropertyResult::Fail(m) =
                    property_hash_matches_eq(pick_float(a), pick_float(b))
                {
                    panic!("{m}");
                }
            })
            .settings(settings.clone())
            .run();
        }
        "HashMatchesEqNotNan" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let a = tc.draw(hgen::integers::<u8>());
                let b = tc.draw(hgen::integers::<u8>());
                if let PropertyResult::Fail(m) =
                    property_hash_matches_eq_notnan(pick_float(a), pick_float(b))
                {
                    panic!("{m}");
                }
            })
            .settings(settings.clone())
            .run();
        }
        "NotNanBinopNoNan" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let op = tc.draw(hgen::integers::<u8>());
                let a = tc.draw(hgen::integers::<u8>());
                let b = tc.draw(hgen::integers::<u8>());
                if let PropertyResult::Fail(m) =
                    property_notnan_binop_no_nan(pick_op(op), pick_float(a), pick_float(b))
                {
                    panic!("{m}");
                }
            })
            .settings(settings.clone())
            .run();
        }
        "PartialCmpMatchesCmp" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let a = tc.draw(hgen::integers::<u8>());
                let b = tc.draw(hgen::integers::<u8>());
                if let PropertyResult::Fail(m) =
                    property_partial_cmp_matches_cmp(pick_float(a), pick_float(b))
                {
                    panic!("{m}");
                }
            })
            .settings(settings.clone())
            .run();
        }
        "AssignPanicSafe" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let op = tc.draw(hgen::integers::<u8>());
                let a = tc.draw(hgen::integers::<u8>());
                let b = tc.draw(hgen::integers::<u8>());
                if let PropertyResult::Fail(m) =
                    property_assign_panic_safe(pick_op(op), pick_float(a), pick_float(b))
                {
                    panic!("{m}");
                }
            })
            .settings(settings.clone())
            .run();
        }
        _ => panic!("__unknown_property:{property}"),
    }));
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = HG_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match run_result {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "hegel panicked with non-string payload".to_string()
            };
            if let Some(rest) = msg.strip_prefix("__unknown_property:") {
                return (
                    Err(format!("Unknown property for hegel: {rest}")),
                    Metrics::default(),
                );
            }
            Err(format!("hegel found counterexample: {msg}"))
        }
    };
    (status, metrics)
}

fn run(tool: &str, property: &str) -> Outcome {
    match tool {
        "etna" => run_etna_property(property),
        "proptest" => run_proptest_property(property),
        "quickcheck" => run_quickcheck_property(property),
        "crabcheck" => run_crabcheck_property(property),
        "hegel" => run_hegel_property(property),
        _ => (Err(format!("Unknown tool: {tool}")), Metrics::default()),
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn emit_json(
    tool: &str,
    property: &str,
    status: &str,
    metrics: Metrics,
    counterexample: Option<&str>,
    error: Option<&str>,
) {
    let cex = counterexample.map_or("null".to_string(), json_str);
    let err = error.map_or("null".to_string(), json_str);
    println!(
        "{{\"status\":{},\"tests\":{},\"discards\":0,\"time\":{},\"counterexample\":{},\"error\":{},\"tool\":{},\"property\":{}}}",
        json_str(status),
        metrics.inputs,
        json_str(&format!("{}us", metrics.elapsed_us)),
        cex,
        err,
        json_str(tool),
        json_str(property),
    );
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

    // Silence library-under-test panic noise (frameworks catch panics internally
    // but the default hook still prints "thread 'main' panicked at ..." to stderr).
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(tool, property)));
    std::panic::set_hook(previous_hook);

    let (result, metrics) = match caught {
        Ok(outcome) => outcome,
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = payload.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "panic with non-string payload".to_string()
            };
            emit_json(
                tool,
                property,
                "aborted",
                Metrics::default(),
                None,
                Some(&format!("adapter panic: {msg}")),
            );
            return;
        }
    };

    match result {
        Ok(()) => emit_json(tool, property, "passed", metrics, None, None),
        Err(msg) => emit_json(tool, property, "failed", metrics, Some(&msg), None),
    }
}
