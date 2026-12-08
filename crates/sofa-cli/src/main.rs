//! `sofa`: the command-line interface of the harness.

use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    match sofa_cli::run(std::env::args_os(), &mut io::stdout().lock(), &mut io::stderr().lock()) {
        Ok(outcome) => ExitCode::from(outcome.exit_code()),
        // Standard output or error is gone, so there is nowhere left to report to.
        Err(_) => ExitCode::from(sofa_cli::Outcome::Failed.exit_code()),
    }
}
