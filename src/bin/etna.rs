// ETNA workload runner for ordered-float.
//
// Populated incrementally by the atomize + runner stages as properties are added.
// Usage: cargo run --release --bin etna -- <tool> <property>
//   tool:     etna | proptest | quickcheck | crabcheck | hegel
//   property: a property key (no `property_` prefix), or `All`

fn run(tool: &str, property: &str) -> Result<(), String> {
    match (tool, property) {
        ("etna" | "hegel" | "proptest" | "quickcheck" | "crabcheck", "All") => Ok(()),
        (t, p) => Err(format!("Unknown (tool, property): ({t}, {p})")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <tool> <property>", args[0]);
        eprintln!("Tools: etna | proptest | quickcheck | crabcheck | hegel");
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
