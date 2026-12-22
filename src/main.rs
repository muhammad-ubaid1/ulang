#![forbid(unsafe_code)]
mod ast;
mod cli;
mod data;
mod diagnostic;
mod emit_data;
mod emitter;
mod front;
mod input;
mod interpreter;
mod ir;
mod lexer;
mod literal;
mod native;
mod parser;
mod project;
mod tooling;
mod resolver;
mod source;
mod span;
mod tagged;
mod token;
mod typecheck;
mod values;

fn main() -> std::process::ExitCode {
    let code =
        cli::dispatch(std::env::args_os().skip(1).collect()).unwrap_or_else(|(code, message)| {
            eprintln!("{message}");
            code
        });
    std::process::ExitCode::from(code as u8)
}
