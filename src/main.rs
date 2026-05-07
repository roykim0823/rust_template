//! Sample CLI demonstrating the project template.
//!
//! Invoked as `myproject [N]` — prints `N! = ...`. Defaults to N=10.

use std::process::ExitCode;

use clap::Parser;

use myproject::factorial;

/// Sample CLI demonstrating the project template.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None, allow_negative_numbers = true)]
struct Args {
    /// Compute factorial of N.
    #[arg(default_value_t = 10)]
    n: i64,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match factorial(args.n) {
        Ok(result) => {
            println!("{}! = {}", args.n, result);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}
