use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use ansistrip_core::strip;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let path = match args.next() {
        Some(value) => value,
        None => {
            eprintln!("usage: ansistrip <path|->");
            return ExitCode::from(2);
        }
    };
    if args.next().is_some() {
        eprintln!("usage: ansistrip <path|->");
        return ExitCode::from(2);
    }

    let input = match read_input(&path) {
        Ok(value) => value,
        Err(message) => {
            eprintln!("ansistrip: {message}");
            return ExitCode::from(2);
        }
    };

    let report = strip(&input);
    print!("{}", report.clean);
    eprintln!("stripped {} sequence(s)", report.total);
    let mut kinds: Vec<_> = report.counts.iter().collect();
    kinds.sort_by(|left, right| left.0.cmp(right.0));
    for (kind, count) in kinds {
        eprintln!("  {kind}: {count}");
    }
    ExitCode::SUCCESS
}

fn read_input(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut buffer = String::new();
        io::stdin()
            .read_to_string(&mut buffer)
            .map_err(|error| error.to_string())?;
        Ok(buffer)
    } else {
        fs::read_to_string(path).map_err(|error| error.to_string())
    }
}
