use std::collections::HashMap;
use std::io::Write;

use crate::ast::{BinOp, Expr, Program, Stmt, UnOp};
use crate::builtins;
use crate::env::Env;
use crate::error::{BrolangError, Result};
use crate::value::{Value, value_eq};

#[derive(Debug, Clone)]
enum Flow {
    Normal,
    Return(Value),
}

#[derive(Debug, Clone)]
pub struct Function {
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

const DEFAULT_MAX_STEPS: u64 = 100_000_000;

pub struct Interpreter<W: Write> {
    env: Env,
    functions: HashMap<String, Function>,
    out: W,
    steps: u64,
    max_steps: u64,
    last_value: Option<Value>,
}

impl<W: Write> Interpreter<W> {
    pub fn new(out: W) -> Self {
        Interpreter {
            env: Env::new(),
            functions: HashMap::new(),
            out,
            steps: 0,
            max_steps: DEFAULT_MAX_STEPS,
            last_value: None,
        }
    }

    pub fn with_max_steps(out: W, max_steps: u64) -> Self {
        Interpreter {
            max_steps,
            ..Self::new(out)
        }
    }

    fn runtime_err(
        &self,
        line: usize,
        col: usize,
        joke: &str,
        note: impl Into<String>,
    ) -> BrolangError {
        BrolangError::runtime(line, col, joke, note)
    }

    fn tick(&mut self, line: usize, col: usize) -> Result<()> {
        self.steps += 1;
        if self.steps > self.max_steps {
            return Err(self.runtime_err(
                line,
                col,
                "Bro got stuck in the skibidi.",
                format!(
                    "exceeded {} execution steps; your loop is infinite or your recursion is too deep",
                    self.max_steps
                ),
            ));
        }
        Ok(())
    }

    pub fn out_mut(&mut self) -> &mut W {
        &mut self.out
    }

    /// Parse and run a chunk of source, keeping this interpreter's state.
    pub fn run_source(&mut self, src: &str) -> Result<Value> {
        let program = crate::parser::parse_source(src)?;
        self.run_program(&program)
    }

    pub fn run_program(&mut self, program: &Program) -> Result<Value> {
        self.last_value = None;
        let flow = self.execute_block(&program.stmts)?;
        match flow {
            Flow::Normal => Ok(self.last_value.clone().unwrap_or(Value::Null)),
            Flow::Return(_) => Err(self.runtime_err(
                0,
                0,
                "Bro is gyatting where he shouldn't.",
                "a 'gyatt' (return) appeared at the top level of the program",
            )),
        }
    }

    fn execute_block(&mut self, stmts: &[Stmt]) -> Result<Flow> {
        for stmt in stmts {
            let flow = self.execute_stmt(stmt)?;
            if !matches!(flow, Flow::Normal) {
                return Ok(flow);
            }
        }
        Ok(Flow::Normal)
    }

    fn execute_stmt(&mut self, stmt: &Stmt) -> Result<Flow> {
        self.tick(stmt_line(stmt), stmt_col(stmt))?;
        match stmt {
            Stmt::VarDecl { name, value, .. } => {
                let v = self.eval(value)?;
                self.env.define(name, v);
                Ok(Flow::Normal)
            }
            Stmt::Assign {
                name,
                value,
                line,
                col,
            } => {
                let v = self.eval(value)?;
                self.env.assign(name, v, *line, *col)?;
                Ok(Flow::Normal)
            }
            Stmt::FuncDecl {
                name, params, body, ..
            } => {
                self.functions.insert(
                    name.clone(),
                    Function {
                        params: params.clone(),
                        body: body.clone(),
                    },
                );
                Ok(Flow::Normal)
            }
            Stmt::Return { value, .. } => {
                let v = match value {
                    Some(expr) => self.eval(expr)?,
                    None => Value::Null,
                };
                Ok(Flow::Return(v))
            }
            Stmt::If {
                cond,
                then_block,
                else_block,
                ..
            } => {
                let c = self.eval(cond)?;
                if c.is_truthy() {
                    self.execute_block(then_block)
                } else if let Some(eb) = else_block {
                    self.execute_block(eb)
                } else {
                    Ok(Flow::Normal)
                }
            }
            Stmt::While {
                cond,
                body,
                line,
                col,
            } => {
                loop {
                    self.tick(*line, *col)?;
                    let c = self.eval(cond)?;
                    if !c.is_truthy() {
                        break;
                    }
                    let flow = self.execute_block(body)?;
                    if !matches!(flow, Flow::Normal) {
                        return Ok(flow);
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::ExprStmt { expr, .. } => {
                let v = self.eval(expr)?;
                self.last_value = Some(v);
                Ok(Flow::Normal)
            }
        }
    }

    fn eval(&mut self, expr: &Expr) -> Result<Value> {
        match expr {
            Expr::Number(n, _, _) => Ok(Value::Number(*n)),
            Expr::Str(s, _, _) => Ok(Value::Str(s.clone())),
            Expr::Bool(b, _, _) => Ok(Value::Bool(*b)),
            Expr::Null(_, _) => Ok(Value::Null),
            Expr::Array(elems, _, _) => {
                let mut vals = Vec::with_capacity(elems.len());
                for e in elems {
                    vals.push(self.eval(e)?);
                }
                Ok(Value::array(vals))
            }
            Expr::Ident(name, line, col) => self.env.get(name, *line, *col),
            Expr::Unary {
                op,
                expr,
                line,
                col,
            } => {
                let v = self.eval(expr)?;
                match op {
                    UnOp::Neg => {
                        let n = v.as_number().ok_or_else(|| {
                            self.runtime_err(
                                *line,
                                *col,
                                "You cannot negate that.",
                                format!("expected a number for unary '-', got a {}", v.type_name()),
                            )
                        })?;
                        Ok(Value::Number(-n))
                    }
                    UnOp::Not => Ok(Value::Bool(!v.is_truthy())),
                }
            }
            Expr::Binary {
                left,
                op,
                right,
                line,
                col,
            } => {
                let l = self.eval(left)?;
                match op {
                    BinOp::And => {
                        if !l.is_truthy() {
                            return Ok(l);
                        }
                        let r = self.eval(right)?;
                        Ok(r)
                    }
                    BinOp::Or => {
                        if l.is_truthy() {
                            return Ok(l);
                        }
                        let r = self.eval(right)?;
                        Ok(r)
                    }
                    _ => {
                        let r = self.eval(right)?;
                        self.eval_binary(&l, *op, &r, *line, *col)
                    }
                }
            }
            Expr::Call {
                callee,
                args,
                line,
                col,
            } => self.eval_call(callee, args, *line, *col),
        }
    }

    fn eval_binary(
        &self,
        l: &Value,
        op: BinOp,
        r: &Value,
        line: usize,
        col: usize,
    ) -> Result<Value> {
        match op {
            BinOp::Add => {
                if let (Some(a), Some(b)) = (l.as_number(), r.as_number()) {
                    return Ok(Value::Number(a + b));
                }
                if matches!(l, Value::Str(_)) || matches!(r, Value::Str(_)) {
                    return Ok(Value::Str(format!(
                        "{}{}",
                        l.to_display_string(),
                        r.to_display_string()
                    )));
                }
                Err(self.runtime_err(
                    line,
                    col,
                    "You cannot add those bro.",
                    format!("cannot add {} and {}", l.type_name(), r.type_name()),
                ))
            }
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                let a = l.as_number().ok_or_else(|| {
                    self.runtime_err(
                        line,
                        col,
                        "That value is mid for math.",
                        format!(
                            "expected a number on the left of '{}', got a {}",
                            op,
                            l.type_name()
                        ),
                    )
                })?;
                let b = r.as_number().ok_or_else(|| {
                    self.runtime_err(
                        line,
                        col,
                        "That value is mid for math.",
                        format!(
                            "expected a number on the right of '{}', got a {}",
                            op,
                            r.type_name()
                        ),
                    )
                })?;
                match op {
                    BinOp::Sub => Ok(Value::Number(a - b)),
                    BinOp::Mul => Ok(Value::Number(a * b)),
                    BinOp::Div => {
                        if b == 0.0 {
                            return Err(self.runtime_err(
                                line,
                                col,
                                "Bro is cooked.",
                                "division by zero",
                            ));
                        }
                        Ok(Value::Number(a / b))
                    }
                    BinOp::Mod => {
                        if b == 0.0 {
                            return Err(self.runtime_err(
                                line,
                                col,
                                "Bro is cooked.",
                                "modulo by zero",
                            ));
                        }
                        Ok(Value::Number(a % b))
                    }
                    _ => unreachable!(),
                }
            }
            BinOp::Eq => Ok(Value::Bool(value_eq(l, r))),
            BinOp::NotEq => Ok(Value::Bool(!value_eq(l, r))),
            BinOp::Gt | BinOp::Gte | BinOp::Lt | BinOp::Lte => {
                let a = l.as_number().ok_or_else(|| {
                    self.runtime_err(
                        line,
                        col,
                        "You cannot mog that comparison.",
                        format!(
                            "expected numbers to compare, got {} and {}",
                            l.type_name(),
                            r.type_name()
                        ),
                    )
                })?;
                let b = r.as_number().ok_or_else(|| {
                    self.runtime_err(
                        line,
                        col,
                        "You cannot mog that comparison.",
                        format!(
                            "expected numbers to compare, got {} and {}",
                            l.type_name(),
                            r.type_name()
                        ),
                    )
                })?;
                let v = match op {
                    BinOp::Gt => a > b,
                    BinOp::Gte => a >= b,
                    BinOp::Lt => a < b,
                    BinOp::Lte => a <= b,
                    _ => unreachable!(),
                };
                Ok(Value::Bool(v))
            }
            BinOp::And | BinOp::Or => unreachable!("handled by short-circuit"),
        }
    }

    fn eval_call(&mut self, callee: &str, args: &[Expr], line: usize, col: usize) -> Result<Value> {
        if builtins::is_builtin(callee) {
            let mut vals = Vec::with_capacity(args.len());
            for a in args {
                vals.push(self.eval(a)?);
            }
            return builtins::call(callee, &vals, &mut self.out, line, col);
        }

        let func = self.functions.get(callee).cloned().ok_or_else(|| {
            self.runtime_err(
                line,
                col,
                "Who invited that function bro?",
                format!("function '{}' is not defined", callee),
            )
        })?;

        if func.params.len() != args.len() {
            return Err(self.runtime_err(
                line,
                col,
                "That call has a skill issue.",
                format!(
                    "{}() expects {} argument(s), got {}",
                    callee,
                    func.params.len(),
                    args.len()
                ),
            ));
        }

        let mut vals = Vec::with_capacity(args.len());
        for a in args {
            vals.push(self.eval(a)?);
        }

        self.env.push_scope();
        for (param, val) in func.params.iter().zip(vals) {
            self.env.define(param, val);
        }
        let flow = self.execute_block(&func.body);
        self.env.pop_scope();

        match flow? {
            Flow::Normal => Ok(Value::Null),
            Flow::Return(v) => Ok(v),
        }
    }
}

fn stmt_line(stmt: &Stmt) -> usize {
    match stmt {
        Stmt::VarDecl { line, .. }
        | Stmt::Assign { line, .. }
        | Stmt::FuncDecl { line, .. }
        | Stmt::Return { line, .. }
        | Stmt::If { line, .. }
        | Stmt::While { line, .. }
        | Stmt::ExprStmt { line, .. } => *line,
    }
}

fn stmt_col(stmt: &Stmt) -> usize {
    match stmt {
        Stmt::VarDecl { col, .. }
        | Stmt::Assign { col, .. }
        | Stmt::FuncDecl { col, .. }
        | Stmt::Return { col, .. }
        | Stmt::If { col, .. }
        | Stmt::While { col, .. }
        | Stmt::ExprStmt { col, .. } => *col,
    }
}

/// Run Brolang source and write program output to `out`. Returns the final
/// expression value (or null).
pub fn run_with_writer<W: Write>(src: &str, out: &mut W) -> Result<Value> {
    let mut interp = Interpreter::new(out);
    interp.run_source(src)
}

pub fn run_with_writer_limited<W: Write>(src: &str, out: &mut W, max_steps: u64) -> Result<Value> {
    let mut interp = Interpreter::with_max_steps(out, max_steps);
    interp.run_source(src)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> String {
        let mut buf = Vec::new();
        run_with_writer(src, &mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    }

    fn run_err(src: &str) -> BrolangError {
        let mut buf = Vec::new();
        run_with_writer(src, &mut buf).unwrap_err()
    }

    #[test]
    fn runs_arithmetic() {
        let out = run("print(1 + 2 * 3) bro");
        assert_eq!(out, "7\n");
    }

    #[test]
    fn runs_variables() {
        let out = run("sigma x = 10 bro sigma y = x + 5 bro print(y) bro");
        assert_eq!(out, "15\n");
    }

    #[test]
    fn assignment_mutates() {
        let out = run("sigma x = 1 bro x = x + 1 bro print(x) bro");
        assert_eq!(out, "2\n");
    }

    #[test]
    fn string_concat() {
        let out = run("print(\"skibidi \" + \"toilet\") bro");
        assert_eq!(out, "skibidi toilet\n");
    }

    #[test]
    fn if_else_flow() {
        let out = run("if 1 > 2 bro print(\"no\") bro else bro print(\"yes\") bro end bro");
        assert_eq!(out, "yes\n");
    }

    #[test]
    fn while_loop() {
        let out = run("sigma i = 3 bro skibidi i > 0 bro print(i) bro i = i - 1 bro end bro");
        assert_eq!(out, "3\n2\n1\n");
    }

    #[test]
    fn function_call_and_return() {
        let out = run("rizz add(a, b) bro gyatt a + b bro end bro print(add(2, 3)) bro");
        assert_eq!(out, "5\n");
    }

    #[test]
    fn function_without_return_is_null() {
        let out = run("rizz f() bro end bro print(f()) bro");
        assert_eq!(out, "null\n");
    }

    #[test]
    fn recursion_works() {
        let src = "rizz fib(n) bro
            if n <= 1 bro
                gyatt n bro
            end bro
            gyatt fib(n - 1) + fib(n - 2) bro
        end bro
        print(fib(10)) bro";
        assert_eq!(run(src), "55\n");
    }

    #[test]
    fn function_can_mutate_outer_var() {
        let out = run(
            "sigma aura = 0 bro rizz farm() bro aura = aura + 100 bro end bro farm() bro print(aura) bro",
        );
        assert_eq!(out, "100\n");
    }

    #[test]
    fn short_circuit_and_or() {
        let out = run("print(bruh true and bruh false) bro print(true or bruh true) bro");
        assert_eq!(out, "false\ntrue\n");
    }

    #[test]
    fn division_by_zero_errors() {
        let err = run_err("print(1 / 0) bro");
        assert!(err.joke.contains("cooked"));
        assert_eq!(err.line, 1);
    }

    #[test]
    fn undefined_variable_errors() {
        let err = run_err("print(ghost) bro");
        assert!(err.joke.contains("aura"));
    }

    #[test]
    fn unknown_function_errors() {
        let err = run_err("sigma_sigma() bro");
        assert!(err.joke.contains("Who invited"));
    }

    #[test]
    fn gyatt_at_top_level_errors() {
        let err = run_err("gyatt 5 bro");
        assert!(err.joke.contains("gyatting"));
    }

    #[test]
    fn arrays_work() {
        let out = run("sigma a = [1, 2, 3] bro push(a, 4) bro print(len(a)) bro print(pop(a)) bro");
        assert_eq!(out, "4\n4\n");
    }

    #[test]
    fn array_indexing_is_not_a_thing() {
        // No index operator; arrays are only accessed via builtins.
        let out = run("print([1, 2, 3]) bro");
        assert_eq!(out, "[1, 2, 3]\n");
    }

    #[test]
    fn modulo_works() {
        let out = run("print(10 % 3) bro");
        assert_eq!(out, "1\n");
    }

    #[test]
    fn bruh_not_works() {
        let out = run("print(bruh false) bro print(bruh 5) bro");
        assert_eq!(out, "true\nfalse\n");
    }

    #[test]
    fn nested_functions_and_scoping() {
        let out = run("sigma x = 1 bro
             rizz outer() bro
                 sigma x = 2 bro
                 rizz inner() bro gyatt x bro end bro
                 gyatt inner() bro
             end bro
             print(outer()) bro
             print(x) bro");
        assert_eq!(out, "2\n1\n");
    }

    #[test]
    fn infinite_loop_detection() {
        let err =
            run_with_writer_limited("skibidi true bro end bro", &mut Vec::new(), 1000).unwrap_err();
        assert!(err.joke.contains("skibidi"));
    }

    #[test]
    fn rizz_string_conversion_builtin() {
        let out = run("print(rizz(6_7)) bro");
        assert_eq!(out, "67\n");
    }

    #[test]
    fn null_and_truthiness() {
        let out = run("print(null) bro print(sus(null)) bro print(sus(\"\")) bro");
        assert_eq!(out, "null\nfalse\nfalse\n");
    }

    #[test]
    fn based_aliases_work() {
        let out = run("print(based) bro print(cap) bro print(W) bro print(L) bro");
        assert_eq!(out, "true\nfalse\ntrue\nfalse\n");
    }
}
