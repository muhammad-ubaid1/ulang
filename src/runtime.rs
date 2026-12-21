// Included verbatim in generated Rust programs.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_variables)]
use std::io::{self, Write};

fn output_error(error: io::Error) -> ! {
    eprintln!("cannot write stdout: {error}");
    std::process::exit(4)
}

fn flush() {
    if let Err(error) = io::stdout().flush() {
        output_error(error);
    }
}

fn print_value(value: impl std::fmt::Display) {
    if let Err(error) = writeln!(io::stdout().lock(), "{value}") {
        output_error(error);
    }
}

fn trap(line: usize, column: usize, message: &str) -> ! {
    flush();
    eprintln!("{FILE}:{line}:{column} {message}");
    std::process::exit(3)
}

fn checked(value: Option<i64>, line: usize, column: usize) -> i64 {
    match value {
        Some(n) => n,
        None => trap(line, column, "R001 overflow"),
    }
}

fn divisor(value: i64, line: usize, column: usize) -> i64 {
    if value == 0 {
        trap(line, column, "R002 zero divisor");
    }
    value
}

fn enter(depth: usize, line: usize, column: usize) -> usize {
    if depth >= CALL_LIMIT {
        trap(line, column, "R003 call depth limit exceeded");
    }
    depth + 1
}

fn start(entry: fn()) {
    let task = std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(entry);
    match task {
        Ok(handle) => {
            if handle.join().is_err() {
                eprintln!("native program thread failed");
                std::process::exit(4);
            }
        }
        Err(error) => {
            eprintln!("cannot start native program: {error}");
            std::process::exit(4);
        }
    }
    flush();
}
