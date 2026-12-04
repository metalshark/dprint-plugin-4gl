//! Repository tool for `dprint-plugin-4gl`.
//!
//! ```text
//! cargo xtask write-dprint-fixtures --out <dir>
//! ```
//!
//! Exit codes: 0 ok, 1 the command found nothing to do, 2 usage or input error.

mod plugin;

use std::process::ExitCode;

const USAGE: &str = "usage: xtask write-dprint-fixtures --out <dir>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.split_first() {
        Some((command, rest)) if command == "write-dprint-fixtures" => plugin::write_fixtures(rest),
        Some((flag, _)) if matches!(flag.as_str(), "-h" | "--help" | "help") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some((other, _)) => Err(format!("unknown command `{other}`\n{USAGE}")),
        None => Err(USAGE.to_string()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::from(2)
        }
    }
}
