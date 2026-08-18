use std::collections::HashMap;

use crate::error::{BrolangError, Result};
use crate::value::Value;

/// A stack of scopes. Index 0 is always the global scope.
#[derive(Debug, Clone)]
pub struct Env {
    scopes: Vec<HashMap<String, Value>>,
}

impl Env {
    pub fn new() -> Self {
        Env {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    pub fn define(&mut self, name: &str, value: Value) {
        self.scopes
            .last_mut()
            .expect("env always has at least the global scope")
            .insert(name.to_string(), value);
    }

    pub fn get(&self, name: &str, line: usize, col: usize) -> Result<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Ok(v.clone());
            }
        }
        Err(BrolangError::runtime(
            line,
            col,
            "That variable has negative aura.",
            format!("variable '{}' is not defined", name),
        ))
    }

    pub fn assign(&mut self, name: &str, value: Value, line: usize, col: usize) -> Result<()> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                *slot = value;
                return Ok(());
            }
        }
        Err(BrolangError::runtime(
            line,
            col,
            "That variable has negative aura.",
            format!("cannot assign to '{}': it is not defined", name),
        ))
    }
}

impl Default for Env {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn define_and_get() {
        let mut env = Env::new();
        env.define("x", Value::Number(1.0));
        assert_eq!(env.get("x", 1, 1).unwrap(), Value::Number(1.0));
    }

    #[test]
    fn undefined_variable_errors() {
        let env = Env::new();
        let err = env.get("ghost", 1, 1).unwrap_err();
        assert!(err.joke.contains("aura"));
    }

    #[test]
    fn scopes_shadow() {
        let mut env = Env::new();
        env.define("x", Value::Number(1.0));
        env.push_scope();
        env.define("x", Value::Number(2.0));
        assert_eq!(env.get("x", 1, 1).unwrap(), Value::Number(2.0));
        env.pop_scope();
        assert_eq!(env.get("x", 1, 1).unwrap(), Value::Number(1.0));
    }

    #[test]
    fn assign_finds_outer_scope() {
        let mut env = Env::new();
        env.define("x", Value::Number(1.0));
        env.push_scope();
        env.assign("x", Value::Number(99.0), 1, 1).unwrap();
        env.pop_scope();
        assert_eq!(env.get("x", 1, 1).unwrap(), Value::Number(99.0));
    }

    #[test]
    fn assign_undefined_errors() {
        let mut env = Env::new();
        let err = env.assign("nope", Value::Number(1.0), 1, 1).unwrap_err();
        assert!(err.joke.contains("aura"));
    }
}
