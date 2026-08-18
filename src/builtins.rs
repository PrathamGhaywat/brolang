use std::io::Write;

use crate::error::{BrolangError, Result};
use crate::value::Value;

pub fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "print"
            | "yap"
            | "rizz"
            | "aura"
            | "mog"
            | "fanum_tax"
            | "diff"
            | "sus"
            | "cooked"
            | "delulu"
            | "mew"
            | "looksmax"
            | "glaze"
            | "touch_grass"
            | "lock_in"
            | "let_him_cook"
            | "sigma_grindset"
            | "six_seven"
            | "ratio"
            | "crashout"
            | "abs"
            | "len"
            | "push"
            | "pop"
            | "input"
            | "rng"
    )
}

fn arity_err(name: &str, expected: usize, actual: usize, line: usize, col: usize) -> BrolangError {
    BrolangError::runtime(
        line,
        col,
        "That call has a skill issue.",
        format!(
            "{}() expects {} argument(s), got {}",
            name, expected, actual
        ),
    )
}

fn expect_arg<'a>(
    name: &str,
    args: &'a [Value],
    idx: usize,
    line: usize,
    col: usize,
) -> Result<&'a Value> {
    args.get(idx)
        .ok_or_else(|| arity_err(name, idx + 1, args.len(), line, col))
}

fn expect_number(name: &str, value: &Value, line: usize, col: usize) -> Result<f64> {
    value.as_number().ok_or_else(|| {
        BrolangError::runtime(
            line,
            col,
            "That value is mid.",
            format!("{}() expected a number, got a {}", name, value.type_name()),
        )
    })
}

fn write_line<W: Write>(out: &mut W, text: &str) {
    let _ = writeln!(out, "{}", text);
    let _ = out.flush();
}

/// Calls a builtin. Returns the resulting value.
pub fn call<W: Write>(
    name: &str,
    args: &[Value],
    out: &mut W,
    line: usize,
    col: usize,
) -> Result<Value> {
    match name {
        "print" | "yap" => {
            let text = args
                .iter()
                .map(|v| v.to_display_string())
                .collect::<Vec<_>>()
                .join(" ");
            write_line(out, &text);
            Ok(Value::Null)
        }
        "rizz" => {
            let v = expect_arg(name, args, 0, line, col)?;
            Ok(Value::Str(v.to_display_string()))
        }
        "aura" => {
            let v = expect_arg(name, args, 0, line, col)?;
            let n = match v {
                Value::Number(n) => *n,
                Value::Bool(b) => {
                    if *b {
                        1.0
                    } else {
                        0.0
                    }
                }
                Value::Null => 0.0,
                Value::Str(s) => s.trim().parse::<f64>().unwrap_or(0.0),
                Value::Array(_) => {
                    return Err(BrolangError::runtime(
                        line,
                        col,
                        "You cannot aura an array.",
                        "aura() expects a number, string, bool, or null",
                    ));
                }
            };
            Ok(Value::Number(n))
        }
        "mog" | "diff" => {
            let a = expect_number(name, expect_arg(name, args, 0, line, col)?, line, col)?;
            let b = expect_number(name, expect_arg(name, args, 1, line, col)?, line, col)?;
            if name == "mog" {
                Ok(Value::Number(a.max(b)))
            } else {
                Ok(Value::Number((a - b).abs()))
            }
        }
        "fanum_tax" => {
            let a = expect_number(name, expect_arg(name, args, 0, line, col)?, line, col)?;
            let b = expect_number(name, expect_arg(name, args, 1, line, col)?, line, col)?;
            Ok(Value::Number(a - b))
        }
        "sus" => {
            let v = expect_arg(name, args, 0, line, col)?;
            Ok(Value::Bool(v.is_truthy()))
        }
        "cooked" | "delulu" => {
            let v = expect_arg(name, args, 0, line, col)?;
            Ok(Value::Bool(!v.is_truthy()))
        }
        "mew" | "looksmax" | "glaze" => {
            let v = expect_arg(name, args, 0, line, col)?;
            Ok(v.clone())
        }
        "touch_grass" => {
            write_line(out, "go outside bro");
            Ok(Value::Null)
        }
        "lock_in" => Ok(Value::Null),
        "let_him_cook" => {
            write_line(out, "LET HIM COOK.");
            Ok(Value::Null)
        }
        "sigma_grindset" => {
            write_line(out, "aura farming in progress. stay locked in.");
            Ok(Value::Null)
        }
        "six_seven" => {
            write_line(out, "bro is 6'7 and this function serves no purpose");
            Ok(Value::Null)
        }
        "ratio" => {
            let v = expect_arg(name, args, 0, line, col)?;
            if v.is_truthy() {
                write_line(out, "L + ratio");
            } else {
                write_line(out, "W");
            }
            Ok(Value::Null)
        }
        "crashout" => Err(BrolangError::runtime(
            line,
            col,
            "Bro crashed out.",
            "the crashout() builtin was executed; there is no recovery",
        )),
        "abs" => {
            let n = expect_number(name, expect_arg(name, args, 0, line, col)?, line, col)?;
            Ok(Value::Number(n.abs()))
        }
        "len" => {
            let v = expect_arg(name, args, 0, line, col)?;
            let n = match v {
                Value::Str(s) => s.chars().count(),
                Value::Array(a) => a.borrow().len(),
                other => {
                    return Err(BrolangError::runtime(
                        line,
                        col,
                        "That value has no length.",
                        format!(
                            "len() expects a string or array, got a {}",
                            other.type_name()
                        ),
                    ));
                }
            };
            Ok(Value::Number(n as f64))
        }
        "push" => {
            let arr = expect_arg(name, args, 0, line, col)?;
            let item = expect_arg(name, args, 1, line, col)?;
            match arr {
                Value::Array(a) => {
                    a.borrow_mut().push(item.clone());
                    Ok(Value::Null)
                }
                other => Err(BrolangError::runtime(
                    line,
                    col,
                    "You cannot push to that.",
                    format!("push() expects an array, got a {}", other.type_name()),
                )),
            }
        }
        "pop" => {
            let arr = expect_arg(name, args, 0, line, col)?;
            match arr {
                Value::Array(a) => {
                    let popped = a.borrow_mut().pop().ok_or_else(|| {
                        BrolangError::runtime(
                            line,
                            col,
                            "Bro popped the void.",
                            "pop() called on an empty array",
                        )
                    })?;
                    Ok(popped)
                }
                other => Err(BrolangError::runtime(
                    line,
                    col,
                    "You cannot pop that.",
                    format!("pop() expects an array, got a {}", other.type_name()),
                )),
            }
        }
        "input" => {
            let mut buf = String::new();
            let _ = std::io::stdin().read_line(&mut buf);
            while buf.ends_with('\n') || buf.ends_with('\r') {
                buf.pop();
            }
            Ok(Value::Str(buf))
        }
        "rng" => {
            let x = xorshift();
            Ok(Value::Number(x))
        }
        other => Err(BrolangError::runtime(
            line,
            col,
            "Who invited that function bro?",
            format!("unknown builtin '{}'", other),
        )),
    }
}

/// A tiny zero-dependency xorshift PRNG. Good enough for aura farming.
fn xorshift() -> f64 {
    use std::cell::Cell;
    use std::time::{SystemTime, UNIX_EPOCH};

    thread_local! {
        static STATE: Cell<u64> = const { Cell::new(0) };
    }

    STATE.with(|state| {
        let mut x = state.get();
        if x == 0 {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0x9e3779b97f4a7c15);
            x = nanos | 1;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        state.set(x);
        (x as f64) / (u64::MAX as f64)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_call(name: &str, args: Vec<Value>) -> (Value, String) {
        let mut buf = Vec::new();
        let res = call(name, &args, &mut buf, 1, 1).unwrap();
        (res, String::from_utf8(buf).unwrap())
    }

    #[test]
    fn print_outputs_joined_args() {
        let (v, out) = run_call("print", vec![Value::Number(10.0), Value::Str("bro".into())]);
        assert_eq!(v, Value::Null);
        assert_eq!(out, "10 bro\n");
    }

    #[test]
    fn yap_is_print() {
        let (_, out) = run_call("yap", vec![Value::Str("hello".into())]);
        assert_eq!(out, "hello\n");
    }

    #[test]
    fn rizz_converts_to_string() {
        let (v, _) = run_call("rizz", vec![Value::Number(6.7)]);
        assert_eq!(v, Value::Str("6.7".into()));
    }

    #[test]
    fn aura_converts() {
        let (v, _) = run_call("aura", vec![Value::Str("42".into())]);
        assert_eq!(v, Value::Number(42.0));
        let (v, _) = run_call("aura", vec![Value::Bool(true)]);
        assert_eq!(v, Value::Number(1.0));
    }

    #[test]
    fn mog_returns_max() {
        let (v, _) = run_call("mog", vec![Value::Number(10.0), Value::Number(20.0)]);
        assert_eq!(v, Value::Number(20.0));
    }

    #[test]
    fn fanum_tax_subtracts() {
        let (v, _) = run_call("fanum_tax", vec![Value::Number(10.0), Value::Number(3.0)]);
        assert_eq!(v, Value::Number(7.0));
    }

    #[test]
    fn sus_and_cooked() {
        let (v, _) = run_call("sus", vec![Value::Number(1.0)]);
        assert_eq!(v, Value::Bool(true));
        let (v, _) = run_call("cooked", vec![Value::Number(0.0)]);
        assert_eq!(v, Value::Bool(true));
    }

    #[test]
    fn touch_grass_tells_you_to_go_outside() {
        let (_, out) = run_call("touch_grass", vec![]);
        assert_eq!(out, "go outside bro\n");
    }

    #[test]
    fn six_seven_serves_no_purpose() {
        let (_, out) = run_call("six_seven", vec![]);
        assert!(out.contains("6'7"));
    }

    #[test]
    fn crashout_errors() {
        let mut buf = Vec::new();
        let err = call("crashout", &[], &mut buf, 3, 7).unwrap_err();
        assert_eq!(err.line, 3);
        assert!(err.joke.contains("crashed out"));
    }

    #[test]
    fn push_and_pop_mutate_array() {
        let arr = Value::array(vec![Value::Number(1.0)]);
        run_call("push", vec![arr.clone(), Value::Number(2.0)]);
        let (popped, _) = run_call("pop", vec![arr.clone()]);
        assert_eq!(popped, Value::Number(2.0));
        match &arr {
            Value::Array(a) => assert_eq!(a.borrow().len(), 1),
            _ => panic!("expected array"),
        }
    }

    #[test]
    fn pop_empty_errors() {
        let arr = Value::array(vec![]);
        let mut buf = Vec::new();
        let err = call("pop", &[arr], &mut buf, 1, 1).unwrap_err();
        assert!(err.joke.contains("void"));
    }

    #[test]
    fn len_counts_strings_and_arrays() {
        let (v, _) = run_call("len", vec![Value::Str("skibidi".into())]);
        assert_eq!(v, Value::Number(7.0));
        let (v, _) = run_call("len", vec![Value::array(vec![Value::Null, Value::Null])]);
        assert_eq!(v, Value::Number(2.0));
    }

    #[test]
    fn abs_and_diff() {
        let (v, _) = run_call("abs", vec![Value::Number(-5.0)]);
        assert_eq!(v, Value::Number(5.0));
        let (v, _) = run_call("diff", vec![Value::Number(3.0), Value::Number(10.0)]);
        assert_eq!(v, Value::Number(7.0));
    }

    #[test]
    fn unknown_builtin_errors() {
        let mut buf = Vec::new();
        let err = call("not_a_real_builtin", &[], &mut buf, 1, 1).unwrap_err();
        assert!(err.joke.contains("Who invited"));
    }

    #[test]
    fn wrong_arity_errors() {
        let mut buf = Vec::new();
        let err = call("mog", &[Value::Number(1.0)], &mut buf, 1, 1).unwrap_err();
        assert!(err.joke.contains("skill issue"));
    }

    #[test]
    fn value_eq_shared_arrays() {
        use crate::value::value_eq;
        let a = Value::array(vec![Value::Number(1.0)]);
        let b = Value::array(vec![Value::Number(1.0)]);
        assert!(value_eq(&a, &b));
        let mut buf = Vec::new();
        call("push", &[a.clone(), Value::Number(2.0)], &mut buf, 1, 1).unwrap();
        assert!(!value_eq(&a, &b));
    }
}
