mod contract;
mod stats;
mod stub;

use std::process::ExitCode;

/// Minimal hand-rolled argument parsing. A dependency such as clap is not
/// justified for three flags; revisit in plan 1 if the flag set grows.
fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let set = match arg_value(&args, "--set") {
        Some(s) => s,
        None => {
            eprintln!("error: --set <code> is required");
            return ExitCode::from(2);
        }
    };
    let samples: u64 = match arg_value(&args, "--samples").map(|s| s.parse()) {
        Some(Ok(n)) if n > 0 => n,
        _ => {
            eprintln!("error: --samples <positive integer> is required");
            return ExitCode::from(2);
        }
    };
    if arg_value(&args, "--format").as_deref() != Some("json") {
        eprintln!("error: --format json is required (it is the only supported format)");
        return ExitCode::from(2);
    }

    let doc = stub::stub_matrix(&set, samples);
    match serde_json::to_writer(std::io::stdout(), &doc) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: failed to serialise matrix: {e}");
            ExitCode::FAILURE
        }
    }
}
