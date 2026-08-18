use std::io::{BufRead, Write};

use crate::error::{BrolangError, ErrorKind};
use crate::interpreter::Interpreter;
use crate::value::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum ReplStatus {
    Complete,
    More,
    Error(BrolangError),
}

/// Decide whether an accumulated REPL buffer is a complete program, needs more
/// lines, or is a genuine error.
pub fn check_input(src: &str) -> ReplStatus {
    match crate::parser::parse_source(src) {
        Ok(_) => ReplStatus::Complete,
        Err(e) if e.note.contains("end of file") => ReplStatus::More,
        Err(e)
            if e.kind == ErrorKind::Lex
                && (e.note.contains("hanging") || e.note.contains("escape")) =>
        {
            ReplStatus::More
        }
        Err(e) => ReplStatus::Error(e),
    }
}

pub fn banner() -> String {
    format!(
        "Brolang v{} — a sigma-certified programming language for the terminally online.\ntype 'exit' to leave, 'help' for a vibe check.",
        crate::VERSION
    )
}

pub fn help() -> &'static str {
    "sigma x = 10 bro              declare a variable\n\
     x = x + 1 bro                 reassign a variable\n\
     rizz add(a, b) bro ... end bro   declare a function\n\
     gyatt a + b bro               return a value\n\
     if cond bro ... end bro       conditional\n\
     skibidi cond bro ... end bro  loop forever-ish\n\
     print(\"hello\") bro           print stuff\n\
     brainrot this is a comment    comment\n\
     exit                          leave the matrix"
}

pub fn repl(out: &mut dyn Write, input: &mut dyn BufRead) -> Result<(), std::io::Error> {
    let mut interp = Interpreter::new(out);
    let mut buffer = String::new();
    let mut continuation = false;

    writeln!(interp.out_mut(), "{}", banner())?;
    interp.out_mut().flush()?;

    loop {
        let prompt = if continuation { "bro:  " } else { "bro> " };
        interp.out_mut().write_all(prompt.as_bytes())?;
        interp.out_mut().flush()?;

        let mut line = String::new();
        let n = input.read_line(&mut line)?;
        if n == 0 {
            writeln!(interp.out_mut(), "later bro")?;
            interp.out_mut().flush()?;
            break;
        }

        let trimmed = line.trim_end();
        if !continuation {
            let cmd = trimmed.trim();
            if cmd == "exit" || cmd == "exit bro" || cmd == "quit" {
                writeln!(interp.out_mut(), "later bro")?;
                interp.out_mut().flush()?;
                break;
            }
            if cmd == "help" {
                writeln!(interp.out_mut(), "{}", help())?;
                continue;
            }
            if cmd.is_empty() {
                continue;
            }
        }

        buffer.push_str(trimmed);
        buffer.push('\n');

        match check_input(&buffer) {
            ReplStatus::More => {
                continuation = true;
            }
            ReplStatus::Error(e) => {
                writeln!(interp.out_mut(), "{}", e)?;
                buffer.clear();
                continuation = false;
            }
            ReplStatus::Complete => {
                match interp.run_source(&buffer) {
                    Ok(v) if !matches!(v, Value::Null) => {
                        writeln!(interp.out_mut(), "{}", v.to_display_string())?;
                    }
                    Ok(_) => {}
                    Err(e) => {
                        writeln!(interp.out_mut(), "{}", e)?;
                    }
                }
                buffer.clear();
                continuation = false;
            }
        }
        interp.out_mut().flush()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn run_repl(input: &str) -> String {
        let mut out = Vec::new();
        let mut cursor = Cursor::new(input.to_string());
        repl(&mut out, &mut cursor).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn check_input_detects_incomplete_blocks() {
        assert_eq!(check_input("sigma x = 1 bro"), ReplStatus::Complete);
        assert_eq!(check_input("rizz f() bro\n  gyatt 1 bro"), ReplStatus::More);
        assert_eq!(
            check_input("rizz f() bro\n  gyatt 1 bro\nend bro"),
            ReplStatus::Complete
        );
        assert_eq!(check_input("sigma x = "), ReplStatus::More);
        assert!(matches!(
            check_input("sigma = 10 bro"),
            ReplStatus::Error(_)
        ));
    }

    #[test]
    fn repl_evaluates_expression_value() {
        let out = run_repl("5 + 5 bro\nexit\n");
        assert!(out.contains("bro> 10\n"), "out was: {}", out);
    }

    #[test]
    fn repl_persists_variables() {
        let out = run_repl("sigma x = 10 bro\nprint(x) bro\nexit\n");
        assert!(out.contains("10\n"), "out was: {}", out);
    }

    #[test]
    fn repl_supports_multiline_functions() {
        let input = "rizz add(a, b) bro\n  gyatt a + b bro\nend bro\nprint(add(2, 3)) bro\nexit\n";
        let out = run_repl(input);
        assert!(out.contains("5\n"), "out was: {}", out);
    }

    #[test]
    fn repl_exits_on_eof() {
        let out = run_repl("sigma x = 1 bro");
        assert!(out.contains("later bro"), "out was: {}", out);
    }

    #[test]
    fn repl_exits_on_exit() {
        let out = run_repl("exit\n");
        assert!(out.contains("later bro"), "out was: {}", out);
    }

    #[test]
    fn repl_shows_errors_and_recovers() {
        let out = run_repl("print(ghost) bro\nprint(1 + 1) bro\nexit\n");
        assert!(out.contains("negative aura"), "out was: {}", out);
        assert!(out.contains("2\n"), "out was: {}", out);
    }

    #[test]
    fn repl_shows_banner() {
        let out = run_repl("exit\n");
        assert!(out.contains("Brolang v"), "out was: {}", out);
    }
}
