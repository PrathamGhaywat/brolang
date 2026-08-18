use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Array(Rc<RefCell<Vec<Value>>>),
    Null,
}

impl Value {
    pub fn array(vals: Vec<Value>) -> Self {
        Value::Array(Rc::new(RefCell::new(vals)))
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Number(n) => *n != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Bool(b) => *b,
            Value::Array(a) => !a.borrow().is_empty(),
            Value::Null => false,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "number",
            Value::Str(_) => "string",
            Value::Bool(_) => "bool",
            Value::Array(_) => "array",
            Value::Null => "null",
        }
    }

    /// Human-readable rendering used by `print`.
    pub fn to_display_string(&self) -> String {
        match self {
            Value::Number(n) => format!("{}", n),
            Value::Str(s) => s.clone(),
            Value::Bool(b) => {
                if *b {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            }
            Value::Array(a) => {
                let inner: Vec<String> = a.borrow().iter().map(|v| v.to_repr()).collect();
                format!("[{}]", inner.join(", "))
            }
            Value::Null => "null".to_string(),
        }
    }

    /// Renders a string literal in a repr-like form, for nicer array output.
    pub fn to_repr(&self) -> String {
        match self {
            Value::Str(s) => format!("\"{}\"", s),
            other => other.to_display_string(),
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_display_string())
    }
}

/// Deep equality across values. Arrays are compared element-wise.
pub fn value_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        (Value::Array(x), Value::Array(y)) => {
            let x = x.borrow();
            let y = y.borrow();
            if x.len() != y.len() {
                return false;
            }
            x.iter().zip(y.iter()).all(|(a, b)| value_eq(a, b))
        }
        _ => false,
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        value_eq(self, other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truthiness() {
        assert!(Value::Number(1.0).is_truthy());
        assert!(!Value::Number(0.0).is_truthy());
        assert!(Value::Str("x".into()).is_truthy());
        assert!(!Value::Str("".into()).is_truthy());
        assert!(Value::Bool(true).is_truthy());
        assert!(!Value::Null.is_truthy());
        assert!(Value::array(vec![Value::Number(1.0)]).is_truthy());
        assert!(!Value::array(vec![]).is_truthy());
    }

    #[test]
    fn number_display_is_clean() {
        assert_eq!(Value::Number(10.0).to_display_string(), "10");
        assert_eq!(Value::Number(2.5).to_display_string(), "2.5");
        assert_eq!(Value::Number(67.0).to_display_string(), "67");
    }

    #[test]
    fn array_display() {
        let arr = Value::array(vec![
            Value::Number(1.0),
            Value::Str("two".into()),
            Value::Bool(true),
        ]);
        assert_eq!(arr.to_display_string(), "[1, \"two\", true]");
        assert_eq!(arr.to_repr(), "[1, \"two\", true]");
    }

    #[test]
    fn deep_equality() {
        let a = Value::array(vec![Value::Number(1.0), Value::Str("x".into())]);
        let b = Value::array(vec![Value::Number(1.0), Value::Str("x".into())]);
        let c = Value::array(vec![Value::Number(2.0)]);
        assert!(value_eq(&a, &b));
        assert!(!value_eq(&a, &c));
        assert!(value_eq(&Value::Null, &Value::Null));
        assert!(!value_eq(&Value::Number(1.0), &Value::Str("1".into())));
    }
}
