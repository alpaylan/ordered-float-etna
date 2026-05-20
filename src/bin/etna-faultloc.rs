use crabcheck::profiling::quickcheck;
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

// Crabcheck only has Mutate for `usize` among unsigned primitives; `pick_*`
// modulo the low byte so full-range usize inputs are fine.

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() < 3 {
        return;
    }
    let result = match (args[1].as_str(), args[2].as_str()) {
        ("crabcheck", "HashMatchesEq") => quickcheck(|(a, b): (usize, usize)| {
            {
                to_opt(property_hash_matches_eq(
                    pick_float(a as u8),
                    pick_float(b as u8),
                ))
            }
        }),
        ("crabcheck", "NotnanBinopNoNan") => quickcheck(|(op, a, b): (usize, usize, usize)| {
            {
                to_opt(property_notnan_binop_no_nan(
                    pick_op(op as u8),
                    pick_float(a as u8),
                    pick_float(b as u8),
                ))
            }
        }),
        ("crabcheck", "PartialCmpMatchesCmp") => quickcheck(|(a, b): (usize, usize)| {
            {
                to_opt(property_partial_cmp_matches_cmp(
                    pick_float(a as u8),
                    pick_float(b as u8),
                ))
            }
        }),
        ("crabcheck", "AssignPanicSafe") => quickcheck(|(op, a, b): (usize, usize, usize)| {
            {
                to_opt(property_assign_panic_safe(
                    pick_op(op as u8),
                    pick_float(a as u8),
                    pick_float(b as u8),
                ))
            }
        }),
        (a, b) => panic!("Unknown: {a} {b}"),
    };
    println!("Result: {:?}", result);
}
