pub mod ast;
pub mod builtins;
pub mod env;
pub mod error;
pub mod interpreter;
pub mod lexer;
pub mod parser;
pub mod repl;
pub mod token;
pub mod value;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

use std::io::{self, Write};

use error::{BrolangError, Result};
use interpreter::run_with_writer;

/// Run Brolang source, writing program output to stdout.
pub fn run(src: &str) -> Result<value::Value> {
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    run_with_writer(src, &mut lock)
}

/// Run Brolang source into a caller-supplied writer.
pub fn run_into<W: Write>(src: &str, out: &mut W) -> Result<value::Value> {
    run_with_writer(src, out)
}

/// Tokenize + parse without executing. Useful for tooling and tests.
pub fn compile(src: &str) -> Result<ast::Program> {
    parser::parse_source(src)
}

/// A slice of error Display that can be printed in a REPL.
pub fn format_error(err: &BrolangError) -> String {
    format!("{}", err)
}
